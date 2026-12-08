//! Per-step structure-of-arrays snapshot of the people and a uniform spatial hash for the pair
//! loops of perception (performance only; docs/05-performance.md §10).
//!
//! The vision pass used to visit every (observer, target) pair and branch on side, presence and
//! range per pair. It now visits, per observer: the present men of the other sides (one list per
//! side, ascending), and his comrades within the friend ranges, found by scanning his side's list
//! or, for a large side, by a uniform spatial hash. Candidates always come in ascending person
//! index, so the order of percepts, cache updates, random draws and float accumulation is the
//! one of the full loop: results are identical bit for bit.

/// Above this many present men on a side, comrades are found with the spatial hash; below it a
/// scan of the side's list is cheaper (no gathering and sorting of candidates).
pub(crate) const HASH_MIN_SIDE: usize = 96;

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
    /// Scratch for a hash query.
    cand: Vec<u32>,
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

    /// Rebuild for this step. `present`, `pos`, `side` and `lim2` per person; `cell` at least the
    /// largest friend range.
    pub fn build(&mut self, people: impl Iterator<Item = (bool, f64, f64, u8, f64)>, cell: f64) {
        self.x.clear(); self.y.clear(); self.side.clear(); self.lim2.clear(); self.absent.clear();
        for v in self.by_side.iter_mut() { v.clear(); }
        for (i, (present, x, y, side, lim2)) in people.enumerate() {
            self.x.push(x); self.y.push(y); self.side.push(side); self.lim2.push(lim2);
            if !present { self.absent.push(i as u32); continue }
            let s = side as usize;
            if self.by_side.len() <= s { self.by_side.resize_with(s + 1, Vec::new); }
            self.by_side[s].push(i as u32);
        }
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

    /// Comrades of `o` within their friend range (`r² <= lim2[t]`), with r², ascending: what the
    /// full pair loop pushed to `fnear`.
    pub fn friends_near(&mut self, o: usize, out: &mut Vec<(u32, f64)>) {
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
        let mut cand = std::mem::take(&mut self.cand);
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
        for &t in &cand { test(t, out); }
        self.cand = cand;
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
            let people: Vec<(bool, f64, f64, u8, f64)> = (0..n).map(|i| {
                let lim: f64 = if i % 3 == 0 { 150.0 } else { 60.0 };
                (i % 17 != 5, rng.range(-900.0, 900.0), rng.range(-300.0, 2500.0), (i % 2) as u8, lim * lim)
            }).collect();
            let mut pi = PairIndex::default();
            pi.build(people.iter().copied(), 150.0 * (1.0 + 1e-6) + 1e-3);
            let mut got = Vec::new();
            for o in 0..n {
                pi.friends_near(o, &mut got);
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
}
