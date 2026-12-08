//! Per-step structure-of-arrays snapshot of the people and a uniform spatial hash for the pair
//! loops of perception (performance only; docs/05-performance.md §10).
//!
//! The vision pass used to visit every (observer, target) pair and branch on side, presence and
//! range per pair. It now visits, per observer: the present men of the other sides (one list per
//! side, ascending), and his comrades within the friend ranges, found by scanning his side's list
//! or, for a large side, by a uniform spatial hash. Candidates always come in ascending person
//! index, so the order of percepts, cache updates, random draws and float accumulation is the
//! one of the full loop: results are identical bit for bit.
//!
//! Members of an Element unit who are carried by it (the kernel's INACTIVE persons, P9) are kept
//! out of the side lists and the hash: they are grouped per unit with a bounding circle
//! (`Elem`), so a pass that does not need them man by man pays one test per unit
//! (docs/05-performance.md §12). Without such men every list is what it was.

/// Above this many present men on a side, comrades are found with the spatial hash; below it a
/// scan of the side's list is cheaper (no gathering and sorting of candidates).
pub(crate) const HASH_MIN_SIDE: usize = 96;

/// An observer's enemies are gathered from the enemy grid only when his side's list of enemies
/// has at least this many men (and the grid then holds fewer than half of them near him).
pub(crate) const EGRID_MIN: usize = 256;

/// Offset that makes cell coordinates positive, so truncation is floor (no libm call).
const CELL_BIAS: f64 = 1_048_576.0;

#[derive(Debug, Default)]
pub(crate) struct PairIndex {
    /// Position and side of every person (index = person), and the friend range² within which
    /// he is seen as a comrade (`Tgt::friend_lim2`).
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub side: Vec<u8>,
    pub lim2: Vec<f64>,
    /// Present men per side, ascending.
    pub by_side: Vec<Vec<u32>>,
    /// Present men of every side but this one, ascending (per side).
    pub enemies: Vec<Vec<u32>>,
    /// Men out of action (never a target).
    pub absent: Vec<u32>,
    /// Spatial hash: cell size (>= the largest friend range), bucket count - 1, bucket starts
    /// and the persons in each bucket (ascending), for sides of HASH_MIN_SIDE or more.
    cell: f64,
    mask: u64,
    start: Vec<u32>,
    items: Vec<u32>,
    /// Per person: 1 + index in `elems` of the Element group he is carried in, 0 if he is not.
    pub elem_of: Vec<u32>,
    /// Element groups, by ascending key (the caller's unit index + 1), and their members
    /// (`emembers[e.start..e.end]`, ascending).
    pub elems: Vec<Elem>,
    pub emembers: Vec<u32>,
    key_ix: Vec<u32>,
    /// Per person: in a side list (present and not carried by an Element), i.e. in the enemy
    /// list of every other side.
    pub listed: Vec<bool>,
    /// Enemy grid (`build_enemy_grid`): (side, cell x, cell y, person), sorted; cell side.
    egrid: Vec<(u8, i64, i64, u32)>,
    ecell: f64,
}

/// Per-thread scratch of the queries (the index itself is read-only during the observer loop,
/// so one index serves every thread).
#[derive(Debug, Default, Clone)]
pub(crate) struct Scratch {
    /// The men of the other sides when an Element group of theirs is within range.
    pub escratch: Vec<u32>,
    /// The candidates of the last `enemies_near` query, ascending.
    pub ecand: Vec<u32>,
    /// A hash query's candidates.
    cand: Vec<u32>,
}

/// The carried members of one Element unit: key, side, centre, radius about it, members.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Elem {
    pub key: u32,
    pub side: u8,
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
    pub start: u32,
    pub end: u32,
}

/// Who an observer reads man by man among the men carried by Elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Carried {
    /// Every one within his friend range (a man at Entity fidelity).
    All,
    /// Only those of the group with this key (the leader of that Element: his own men).
    Own(u32),
}

#[inline]
fn bucket(cx: i64, cy: i64, side: u8, mask: u64) -> usize {
    let h = (cx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (cy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ (side as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    ((h ^ (h >> 29)) & mask) as usize
}

impl PairIndex {
    #[inline]
    fn cell_of(&self, x: f64, y: f64) -> (i64, i64) {
        ((x / self.cell + CELL_BIAS) as i64, (y / self.cell + CELL_BIAS) as i64)
    }

    /// Rebuild for this step. `present`, `pos`, `side`, `lim2` and the key of the Element group
    /// he is carried in (0: none) per person; `cell` at least the largest friend range.
    pub fn build(&mut self, people: impl Iterator<Item = (bool, f64, f64, u8, f64, u32)>, cell: f64) {
        self.x.clear(); self.y.clear(); self.side.clear(); self.lim2.clear(); self.absent.clear();
        self.elem_of.clear(); self.elems.clear(); self.emembers.clear(); self.listed.clear(); self.egrid.clear();
        for v in self.by_side.iter_mut() { v.clear(); }
        let mut grouped = false;
        for (i, (present, x, y, side, lim2, key)) in people.enumerate() {
            self.x.push(x); self.y.push(y); self.side.push(side); self.lim2.push(lim2);
            self.elem_of.push(key);
            self.listed.push(false);
            if !present { self.absent.push(i as u32); self.elem_of[i] = 0; continue }
            if key != 0 { grouped = true; continue }
            self.listed[i] = true;
            let s = side as usize;
            if self.by_side.len() <= s { self.by_side.resize_with(s + 1, Vec::new); }
            self.by_side[s].push(i as u32);
        }
        if grouped { self.group(); }
        let ns = self.by_side.len();
        self.enemies.resize_with(ns, Vec::new);
        for s in 0..ns {
            let mut e = std::mem::take(&mut self.enemies[s]);
            e.clear();
            for (s2, l) in self.by_side.iter().enumerate() { if s2 != s { e.extend_from_slice(l); } }
            // Ascending person index across the other sides (a no-op with two sides).
            if ns > 2 { e.sort_unstable(); }
            self.enemies[s] = e;
        }
        // Spatial hash over the men of the large sides.
        self.cell = cell;
        let hashed: usize = self.by_side.iter().filter(|l| l.len() >= HASH_MIN_SIDE).map(|l| l.len()).sum();
        self.start.clear(); self.items.clear();
        if hashed == 0 { return }
        let nb = (2 * hashed).next_power_of_two();
        self.mask = nb as u64 - 1;
        self.start.resize(nb + 1, 0);
        for l in self.by_side.iter().filter(|l| l.len() >= HASH_MIN_SIDE) {
            for &i in l {
                let (cx, cy) = self.cell_of(self.x[i as usize], self.y[i as usize]);
                self.start[bucket(cx, cy, self.side[i as usize], self.mask) + 1] += 1;
            }
        }
        for b in 0..nb { self.start[b + 1] += self.start[b]; }
        self.items.resize(hashed, 0);
        let mut fill: Vec<u32> = self.start[..nb].to_vec();
        // Persons inserted in ascending index (side lists are ascending, sides in turn): each
        // bucket's run is ascending within a side.
        for l in self.by_side.iter().filter(|l| l.len() >= HASH_MIN_SIDE) {
            for &i in l {
                let (cx, cy) = self.cell_of(self.x[i as usize], self.y[i as usize]);
                let b = bucket(cx, cy, self.side[i as usize], self.mask);
                self.items[fill[b] as usize] = i;
                fill[b] += 1;
            }
        }
    }

    /// Group the carried men (`elem_of` holds their keys) into `elems`, by ascending key, and
    /// replace the keys by 1 + group index.
    fn group(&mut self) {
        let n = self.elem_of.len();
        let kmax = self.elem_of.iter().copied().max().unwrap_or(0) as usize;
        self.key_ix.clear(); self.key_ix.resize(kmax + 1, 0);
        for i in 0..n { let k = self.elem_of[i] as usize; if k != 0 { self.key_ix[k] += 1; } }
        // Counts to starts, groups in key order.
        let mut at = 0u32;
        for k in 1..=kmax {
            let c = self.key_ix[k];
            if c == 0 { continue }
            self.elems.push(Elem { key: k as u32, side: 0, cx: 0.0, cy: 0.0, r: 0.0, start: at, end: at });
            self.key_ix[k] = self.elems.len() as u32;
            at += c;
        }
        self.emembers.resize(at as usize, 0);
        for i in 0..n {
            let k = self.elem_of[i] as usize;
            if k == 0 { continue }
            let g = self.key_ix[k];
            let e = &mut self.elems[g as usize - 1];
            self.emembers[e.end as usize] = i as u32;
            e.end += 1;
            self.elem_of[i] = g;
        }
        for e in self.elems.iter_mut() {
            let m = &self.emembers[e.start as usize..e.end as usize];
            let inv = 1.0 / m.len() as f64;
            let (sx, sy) = m.iter().fold((0.0, 0.0), |a, &i| (a.0 + self.x[i as usize], a.1 + self.y[i as usize]));
            e.cx = sx * inv; e.cy = sy * inv;
            e.side = self.side[m[0] as usize];
            e.r = m.iter().map(|&i| { let (dx, dy) = (self.x[i as usize] - e.cx, self.y[i as usize] - e.cy); dx * dx + dy * dy }).fold(0.0, f64::max).sqrt() * (1.0 + 1e-9) + 1e-6;
        }
    }

    /// Is any man of group `e` possibly within `range` of `o` (bounding circle)?
    #[inline]
    pub fn elem_within(&self, e: &Elem, o: usize, range: f64) -> bool {
        let (dx, dy) = (e.cx - self.x[o], e.cy - self.y[o]);
        let lim = range + e.r;
        lim >= 0.0 && dx * dx + dy * dy <= lim * lim
    }

    /// The men of the other sides `o` may see (the list `enemies` of his side, with the members
    /// of any other side's Element group within `range` merged in, ascending). Writes
    /// `sc.escratch` and returns true when it is needed; otherwise the side list stands.
    pub fn enemies_with_groups(&self, o: usize, range: f64, sc: &mut Scratch) -> bool {
        let side = self.side[o];
        if !self.elems.iter().any(|e| e.side != side && self.elem_within(e, o, range)) { return false }
        let v = &mut sc.escratch;
        v.clear();
        if let Some(l) = self.enemies.get(side as usize) { v.extend_from_slice(l); }
        for e in self.elems.iter().filter(|e| e.side != side && self.elem_within(e, o, range)) {
            v.extend_from_slice(&self.emembers[e.start as usize..e.end as usize]);
        }
        v.sort_unstable();
        true
    }

    /// Bucket the men of the side lists in square cells a little wider than `range` (the
    /// visual range), when some side has at least EGRID_MIN enemies. Call after `build`.
    pub fn build_enemy_grid(&mut self, range: f64) {
        self.egrid.clear();
        if !(range.is_finite() && range > 0.0) || !self.enemies.iter().any(|l| l.len() >= EGRID_MIN) { return }
        // The margin keeps float rounding of the caller's range test inside the 3 x 3 cells.
        self.ecell = range * 1.001;
        for (s, l) in self.by_side.iter().enumerate() {
            for &i in l {
                let (x, y) = (self.x[i as usize], self.y[i as usize]);
                if !(x.is_finite() && y.is_finite()) { self.egrid.clear(); return }
                self.egrid.push((s as u8, (x / self.ecell).floor() as i64, (y / self.ecell).floor() as i64, i));
            }
        }
        self.egrid.sort_unstable();
    }

    /// The men of the other sides in the 3 x 3 grid cells round `o`, ascending, into `sc.ecand`:
    /// a superset of those of `all` (his side's enemy list, of length `all_len`) within the
    /// grid's range of him, and a subset of `all`. Done only when they are fewer than half of
    /// the list (else gathering and sorting costs more than the plain list); false: use `all`.
    pub fn enemies_near(&self, o: usize, all_len: usize, sc: &mut Scratch) -> bool {
        if self.egrid.is_empty() || all_len < EGRID_MIN { return false }
        let (x, y, side) = (self.x[o], self.y[o], self.side[o]);
        if !(x.is_finite() && y.is_finite()) { return false }
        let (cx, cy) = ((x / self.ecell).floor() as i64, (y / self.ecell).floor() as i64);
        let mut runs = [(0usize, 0usize); 3 * 8];
        let (mut nr, mut total) = (0usize, 0usize);
        for s in 0..self.by_side.len() {
            if s == side as usize { continue }
            for gx in cx - 1..=cx + 1 {
                let lo = self.egrid.partition_point(|e| (e.0, e.1, e.2) < (s as u8, gx, cy - 1));
                let hi = lo + self.egrid[lo..].partition_point(|e| (e.0, e.1, e.2) <= (s as u8, gx, cy + 1));
                if hi == lo { continue }
                if nr == runs.len() { return false }
                runs[nr] = (lo, hi); nr += 1;
                total += hi - lo;
            }
        }
        if 2 * total >= all_len { return false }
        sc.ecand.clear();
        for &(lo, hi) in &runs[..nr] { sc.ecand.extend(self.egrid[lo..hi].iter().map(|e| e.3)); }
        sc.ecand.sort_unstable();
        true
    }

    /// Comrades of `o` within their friend range (`r² <= lim2[t]`), with r², ascending: what the
    /// full pair loop pushed to `fnear`. Men carried by Elements are included as `carried` says.
    pub fn friends_near(&self, o: usize, out: &mut Vec<(u32, f64)>, carried: Carried, sc: &mut Scratch) {
        self.friends_near_listed(o, out, sc);
        if self.elems.is_empty() { return }
        let (ox, oy, side) = (self.x[o], self.y[o], self.side[o]);
        let n0 = out.len();
        for e in &self.elems {
            if e.side != side { continue }
            match carried {
                Carried::Own(k) => if e.key != k { continue },
                Carried::All => if !self.elem_within(e, o, self.cell) { continue },
            }
            for &t in &self.emembers[e.start as usize..e.end as usize] {
                let t = t as usize;
                if t == o { continue }
                let (dx, dy) = (self.x[t] - ox, self.y[t] - oy);
                let r2 = dx * dx + dy * dy;
                if r2 <= self.lim2[t] { out.push((t as u32, r2)); }
            }
        }
        if out.len() > n0 { out.sort_unstable_by_key(|x| x.0); }
    }

    /// `friends_near` over the side lists and the hash (men not carried by an Element).
    fn friends_near_listed(&self, o: usize, out: &mut Vec<(u32, f64)>, sc: &mut Scratch) {
        out.clear();
        let (ox, oy, side) = (self.x[o], self.y[o], self.side[o]);
        let s = side as usize;
        let Some(list) = self.by_side.get(s) else { return };
        let test = |t: u32, out: &mut Vec<(u32, f64)>| {
            let t = t as usize;
            if t == o { return }
            // Same arithmetic as (tgt.pos - obs.pos).len2().
            let (dx, dy) = (self.x[t] - ox, self.y[t] - oy);
            let r2 = dx * dx + dy * dy;
            if r2 <= self.lim2[t] { out.push((t as u32, r2)); }
        };
        if list.len() < HASH_MIN_SIDE || self.start.is_empty() {
            for &t in list { test(t, out); }
            return
        }
        let cand = &mut sc.cand;
        cand.clear();
        let (cx, cy) = self.cell_of(ox, oy);
        let mut seen = [usize::MAX; 9];
        let mut k = 0;
        for dy in -1..=1 { for dx in -1..=1 {
            let b = bucket(cx + dx, cy + dy, side, self.mask);
            // Neighbouring cells may share a bucket: gather each bucket once.
            if seen[..k].contains(&b) { continue }
            seen[k] = b; k += 1;
            for &t in &self.items[self.start[b] as usize..self.start[b + 1] as usize] {
                if self.side[t as usize] == side { cand.push(t); }
            }
        } }
        cand.sort_unstable();
        for &t in cand.iter() { test(t, out); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The hash and the list scan give exactly the brute-force friend set, in ascending order.
    #[test]
    fn friends_near_matches_brute_force() {
        let mut rng = rb_core::Rng::stream(7, &[1]);
        for &n in &[20usize, 150, 400] {
            let people: Vec<(bool, f64, f64, u8, f64, u32)> = (0..n).map(|i| {
                let lim: f64 = if i % 3 == 0 { 150.0 } else { 60.0 };
                (i % 17 != 5, rng.range(-900.0, 900.0), rng.range(-300.0, 2500.0), (i % 2) as u8, lim * lim, 0)
            }).collect();
            let mut pi = PairIndex::default();
            let mut sc = Scratch::default();
            pi.build(people.iter().copied(), 150.0 * (1.0 + 1e-6) + 1e-3);
            let mut got = Vec::new();
            for o in 0..n {
                pi.friends_near(o, &mut got, Carried::All, &mut sc);
                let want: Vec<(u32, f64)> = (0..n).filter(|&t| t != o && people[t].0 && people[t].3 == people[o].3).filter_map(|t| {
                    let (dx, dy) = (people[t].1 - people[o].1, people[t].2 - people[o].2);
                    let r2 = dx * dx + dy * dy;
                    (r2 <= people[t].4).then_some((t as u32, r2))
                }).collect();
                assert_eq!(got, want, "observer {o} of {n}");
            }
            let e: Vec<u32> = (0..n as u32).filter(|&t| people[t as usize].0 && people[t as usize].3 == 1).collect();
            assert_eq!(pi.enemies[0], e);
        }
    }

    /// The enemy grid's candidates are ascending, a subset of the side's enemy list, and hold
    /// every enemy within range; it declines when most enemies are near.
    #[test]
    fn enemy_grid_candidates() {
        let mut rng = rb_core::Rng::stream(11, &[3]);
        let n = 1500usize;
        let range = 1200.0;
        let people: Vec<(bool, f64, f64, u8, f64, u32)> = (0..n).map(|i| {
            (i % 23 != 4, rng.range(-6000.0, 6000.0), rng.range(-2000.0, 2000.0), (i % 3 % 2) as u8, 100.0 * 100.0, 0)
        }).collect();
        let mut pi = PairIndex::default();
        let mut sc = Scratch::default();
        pi.build(people.iter().copied(), 150.0);
        pi.build_enemy_grid(range);
        let mut used = 0;
        for o in 0..n {
            let all = pi.enemies[people[o].3 as usize].clone();
            if !pi.enemies_near(o, all.len(), &mut sc) { continue }
            used += 1;
            let c = &sc.ecand;
            assert!(c.windows(2).all(|w| w[0] < w[1]));
            assert!(c.iter().all(|t| all.binary_search(t).is_ok()));
            for &t in &all {
                let (dx, dy) = (people[t as usize].1 - people[o].1, people[t as usize].2 - people[o].2);
                if dx * dx + dy * dy <= range * range { assert!(c.binary_search(&t).is_ok(), "observer {o} misses {t}"); }
            }
        }
        assert!(used > n / 2);
        // Everyone close together: the plain list is used.
        let packed: Vec<_> = people.iter().map(|p| (p.0, p.1 * 0.05, p.2 * 0.05, p.3, p.4, 0)).collect();
        pi.build(packed.iter().copied(), 150.0);
        pi.build_enemy_grid(range);
        assert!((0..n).all(|o| !pi.enemies_near(o, pi.enemies[packed[o].3 as usize].len(), &mut sc)));
    }

    /// Men carried by Element groups: a man at Entity fidelity finds them as before; the leader
    /// of a group finds only his own among them; the other sides' list leaves them out unless a
    /// group is within range, and then holds exactly what it did without groups.
    #[test]
    fn element_groups() {
        let mut rng = rb_core::Rng::stream(9, &[2]);
        let n = 300usize;
        let people: Vec<(bool, f64, f64, u8, f64, u32)> = (0..n).map(|i| {
            let key = if i % 5 == 0 { 0 } else { 1 + (i % 7) as u32 + 7 * (i % 2) as u32 };
            (true, rng.range(0.0, 600.0), rng.range(0.0, 600.0), (i % 2) as u8, 150.0 * 150.0, key)
        }).collect();
        let flat: Vec<_> = people.iter().map(|p| (p.0, p.1, p.2, p.3, p.4, 0)).collect();
        let (mut pi, mut pf) = (PairIndex::default(), PairIndex::default());
        let mut sc = Scratch::default();
        let cell = 150.0 * (1.0 + 1e-6) + 1e-3;
        pi.build(people.iter().copied(), cell);
        pf.build(flat.iter().copied(), cell);
        let (mut got, mut want) = (Vec::new(), Vec::new());
        for o in 0..n {
            if people[o].5 != 0 { continue }
            pi.friends_near(o, &mut got, Carried::All, &mut sc);
            pf.friends_near(o, &mut want, Carried::All, &mut sc);
            assert_eq!(got, want, "observer {o}");
            let own = 3 + 7 * (o % 2) as u32;
            pi.friends_near(o, &mut got, Carried::Own(own), &mut sc);
            let w2: Vec<(u32, f64)> = want.iter().copied().filter(|&(t, _)| people[t as usize].5 == 0 || people[t as usize].5 == own).collect();
            assert_eq!(got, w2, "observer {o}, own group");
            assert!(pi.enemies_with_groups(o, 1200.0, &mut sc));
            assert_eq!(sc.escratch, pf.enemies[people[o].3 as usize]);
            assert!(!pi.enemies_with_groups(o, -1000.0, &mut sc));
        }
    }
}
