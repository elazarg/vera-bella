//! The person records and smoke keys of `frames2` (render/SCHEMA.md "frames2"), gathered sample
//! by sample and written at the end of the run.
//!
//! Unkeyed (no `--thin`): a person's record is written whenever it changed since his last one,
//! and a reader holds it until the next; smoke keys as the caller gives them. The output is the
//! format as it always was, byte for byte.
//!
//! Keyed (`--thin S`, the gallery; `meta.track_err_m`): a person's records are *keys* and a
//! reader interpolates linearly in time between his consecutive keys (and holds after his last).
//! A sample's record is left out when the line between the keys either side of it passes
//! within `TRACK_ERR_M` of his recorded position at that sample, gives his quantised facing when
//! rounded, and his packed state and ammunition are those of the key before (so every change of
//! state, ammunition or heading is a key at the sample it happens). Smoke clouds are keyed the
//! same way against `CLOUD_TOL` (a reader always interpolated between a cloud's keys). Keys are
//! chosen greedily, each as late as the bound allows, at most `WINDOW` samples apart while the
//! man moves.
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The keyed tracks' bound on a person's position, m: at every sample time, his position by
/// interpolation between keys is within this of his recorded (0.1 m) position. A man at the
/// viewer's closest zoom is about 0.5 m across: 0.3 m is under his own width (render/SCHEMA.md).
pub const TRACK_ERR_M: f64 = 0.3;
/// The keyed smoke clouds' bounds: centre x, y, spread sigma, height (m), centre optical depth;
/// the centre and spread also within `CLOUD_REL` of the spread (a dust cloud 20 m across drawn
/// 1 m off is not to be seen).
const CLOUD_TOL: [f64; 5] = [0.5, 0.5, 0.5, 0.5, 0.1];
const CLOUD_REL: f64 = 0.05;
/// Most samples between two keys of a moving man or a cloud (bounds the work per sample).
const WINDOW: usize = 120;
/// Near misses farther than this from the man are not drawn by the viewer (render/js/frame.js),
/// and keyed files leave them out.
pub const NEAR_DRAWN_M: f64 = 6.0;
/// Keyed files (V5): a man's suppression (0-3.75) is held from his key until it is more than
/// this far from the key's value (a key is written then), instead of a key at every 0.25 step:
/// a reader that holds the key before (every reader) is within this of the simulation's value.
/// Suppression shows only as the inspector's number.
pub const SUP_ERR: f64 = 0.5;
/// Suppression is bits 13-16 of the packed state, in quarters.
const SUP_SHIFT: i64 = 13;
const SUP_MASK: i64 = 15 << SUP_SHIFT;
/// Keyed files (V5): dust clouds (kind 4, raised behind vehicles) are keyed within this share of
/// their spread (centre and spread) and this optical depth, instead of `CLOUD_REL` and 0.1.
pub const DUST_REL: f64 = 0.15;
pub const DUST_DEPTH: f64 = 0.25;
const DUST_KIND: u8 = 4;

/// Whether packed states `a` and `b` are the same for a keyed file: equal but for the bits in
/// `ignore` and a suppression within `SUP_ERR`.
pub fn same_state(a: i64, b: i64, ignore: i64) -> bool {
    (a ^ b) & !(ignore | SUP_MASK) == 0 && (((a & SUP_MASK) >> SUP_SHIFT) - ((b & SUP_MASK) >> SUP_SHIFT)).abs() as f64 <= SUP_ERR * 4.0 + 1e-9
}

/// Keyed files' near misses (V5): of each man's near misses within `NEAR_DRAWN_M` between two
/// samples, only the nearest is written (its time and distance): the viewer draws a near miss as
/// a puff of dust at the man for about a second, so at 1 Hz the drawing is the same but for the
/// number of puffs in one second.
#[derive(Clone)]
pub struct Near { best: Vec<Option<(f64, f64)>>, who: Vec<usize> }

impl Near {
    pub fn new(np: usize) -> Near { Near { best: vec![None; np], who: vec![] } }
    pub fn add(&mut self, t: f64, victim: usize, miss_m: f64) {
        match &mut self.best[victim] {
            Some(b) => if miss_m < b.1 { *b = (t, miss_m) },
            b => { *b = Some((t, miss_m)); self.who.push(victim) }
        }
    }
    /// The kept near misses since the last flush, in time order, as `t,victim,miss` records.
    pub fn flush(&mut self, _now: f64, out: &mut Vec<String>) {
        let mut v: Vec<(f64, usize, f64)> = self.who.drain(..).filter_map(|i| self.best[i].take().map(|(t, m)| (t, i, m))).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        out.extend(v.into_iter().map(|(t, i, m)| format!("{t:.2},{i},{m:.1}")));
    }
}

/// A person's quantised record: x, y (dm), facing (1/64 turn), packed state, ammunition.
pub type Rec = [i64; 5];

#[derive(Default, Clone)]
struct Keyer<R> { key: Option<(usize, R)>, pend: Vec<(usize, R)> }

#[derive(Clone)]
pub struct Frames {
    keyed: bool,
    t: Vec<f64>,
    /// Each sample's effects and leader changes (`,"s":[...]` ...), written after `p`.
    rest: Vec<String>,
    p: Vec<Vec<(usize, Rec)>>,
    k: Vec<Vec<String>>,
    kx: Vec<Vec<i64>>,
    last: Vec<Option<Rec>>,
    /// Men not on the field (waiting to arrive, docs/11 §2.7): left out of the samples.
    absent: Vec<bool>,
    men: Vec<Keyer<Rec>>,
    clouds: BTreeMap<i64, (u8, Keyer<[f64; 5]>)>,
}

impl Frames {
    pub fn new(np: usize, keyed: bool) -> Frames {
        Frames { keyed, t: vec![], rest: vec![], p: vec![], k: vec![], kx: vec![], last: vec![None; np], absent: vec![false; np],
            men: (0..np).map(|_| Keyer { key: None, pend: vec![] }).collect(), clouds: BTreeMap::new() }
    }

    pub fn keyed(&self) -> bool { self.keyed }

    /// Roughly the bytes held so far (`replay::Recorder::held`).
    pub fn held(&self) -> usize {
        self.rest.iter().map(String::len).sum::<usize>() + 24 * self.p.iter().map(Vec::len).sum::<usize>() + self.k.iter().flatten().map(String::len).sum::<usize>()
    }

    /// A new sample at `t` with every person's record; returns its index.
    pub fn sample(&mut self, t: f64, recs: &[Rec]) -> usize {
        let s = self.t.len();
        self.t.push(t); self.rest.push(String::new()); self.p.push(vec![]); self.k.push(vec![]); self.kx.push(vec![]);
        for (i, &r) in recs.iter().enumerate() {
            if self.absent[i] { continue }
            if !self.keyed {
                if self.last[i] != Some(r) { self.p[s].push((i, r)); self.last[i] = Some(r); }
                continue;
            }
            let m = &mut self.men[i];
            let Some((ka, ra)) = m.key else { m.key = Some((s, r)); self.p[s].push((i, r)); continue };
            // Standing still since the key: only the latest such sample can be the farthest off
            // any later line (its error grows with the time since the key), so it stands for all.
            if r == ra && m.pend.iter().all(|q| q.1 == ra) { m.pend.clear(); m.pend.push((s, r)); continue; }
            let (ta, tb) = (self.t[ka], t);
            let ok = m.pend.len() < WINDOW && m.pend.iter().all(|&(j, rj)| man_fits(&ra, &r, (self.t[j] - ta) / (tb - ta), &rj));
            if ok { m.pend.push((s, r)); continue; }
            let (j, rj) = m.pend.pop().expect("a sample after the key");
            self.p[j].push((i, rj));
            m.key = Some((j, rj));
            m.pend.clear(); m.pend.push((s, r));
        }
        s
    }

    /// Person `i` is not on the field (a unit waiting to arrive, rb-core `arrival`): his records
    /// are left out until he is; his first record then is absolute (render/SCHEMA.md frames2).
    pub fn absent(&mut self, i: usize, absent: bool) { self.absent[i] = absent; }

    /// Unkeyed: a smoke key as the caller made it (`id,x,y,sigma,height,depth,kind`).
    pub fn cloud_key(&mut self, s: usize, rec: String) { self.k[s].push(rec); }

    /// Keyed: cloud `id`'s state at sample `s` ([x, y, sigma, height, depth], 0.1 quantised).
    pub fn cloud(&mut self, s: usize, id: i64, v: [f64; 5], kind: u8) {
        let ts = &self.t;
        let (_, c) = self.clouds.entry(id).or_insert((kind, Keyer { key: None, pend: vec![] }));
        let Some((ka, va)) = c.key else { c.key = Some((s, v)); self.k[s].push(cloud_rec(id, &v, kind)); return };
        let (ta, tb) = (ts[ka], ts[s]);
        let ok = c.pend.len() < WINDOW && c.pend.iter().all(|(j, vj)| {
            let u = (ts[*j] - ta) / (tb - ta);
            let (rel, depth) = if kind == DUST_KIND { (DUST_REL, DUST_DEPTH) } else { (CLOUD_REL, CLOUD_TOL[4]) };
            (0..5).all(|d| (va[d] + (v[d] - va[d]) * u - vj[d]).abs() <= if d < 3 { CLOUD_TOL[d].max(rel * vj[2]) } else if d == 4 { depth } else { CLOUD_TOL[d] } + 1e-9)
        });
        if ok { c.pend.push((s, v)); return }
        let (j, vj) = c.pend.pop().expect("a sample after the key");
        self.k[j].push(cloud_rec(id, &vj, kind));
        c.key = Some((j, vj));
        c.pend.clear(); c.pend.push((s, v));
    }

    /// Cloud `id` is gone at sample `s` (`kx`); keyed: its last state is keyed first.
    pub fn cloud_gone(&mut self, s: usize, id: i64) {
        if let Some((kind, c)) = self.clouds.remove(&id) {
            if let Some((j, vj)) = c.pend.last() { self.k[*j].push(cloud_rec(id, vj, kind)); }
        }
        self.kx[s].push(id);
    }

    /// The sample's effects and leader changes, written after its `p`.
    pub fn rest(&mut self, s: usize) -> &mut String { &mut self.rest[s] }

    /// Cumulative path lengths where a live display window closes. Match
    /// the viewer's distances between keys, including the final pending key.
    /// The next window can keep stride phase without retaining past frames.
    pub(super) fn end_distances(&self, initial: &[f64]) -> Vec<f64> {
        let mut metres = initial.to_vec();
        metres.resize(self.last.len(), 0.0);
        let mut prev = vec![None; self.last.len()];
        let mut add = |i: usize, row: Rec| {
            if let Some((x, y)) = prev[i].replace((row[0], row[1])) {
                metres[i] += ((row[0] - x) as f64).hypot((row[1] - y) as f64) / 10.0;
            }
        };
        for &(i, r) in self.p.iter().flatten() { add(i, r); }
        for (i, m) in self.men.iter().enumerate() {
            if let Some(&(_, r)) = m.pend.last() { add(i, r); }
        }
        metres
    }

    /// Keep the previous six seconds of motion, including the segment
    /// entering that interval. A turn uses up to 3 s of support changes
    /// and checks adjacent glances. Keep the last key before the interval
    /// per person at its original time, even if it was many minutes ago.
    /// This is animation context only. No duplicated events or effects.
    pub(super) fn motion_history(&self) -> String {
        let Some(&end) = self.t.last() else { return String::new() };
        let first = self.t.partition_point(|&t| t < end - 6.0);
        let n = self.last.len();
        let mut anchor = vec![None; n];
        for (s, keys) in self.p[..first].iter().enumerate() {
            for &(i, r) in keys { anchor[i] = Some((s, r)); }
        }
        let mut early = BTreeMap::<usize, Vec<(usize, Rec)>>::new();
        for (i, row) in anchor.into_iter().enumerate() {
            if let Some((s, r)) = row { early.entry(s).or_default().push((i, r)); }
        }
        let mut tail = Self::new(n, self.keyed);
        for (s, keys) in early.into_iter().chain((first..self.t.len()).map(|s| (s, self.p[s].clone()))) {
            tail.t.push(self.t[s]);
            tail.p.push(keys);
            tail.k.push(vec![]);
            tail.kx.push(vec![]);
            tail.rest.push(String::new());
        }
        // Use the same pending end key as flush(), including its facing.
        for (i, m) in self.men.iter().enumerate() {
            if let Some((_, ra)) = m.key {
                if let Some(&(_, r)) = m.pend.last().filter(|_| m.pend.iter().any(|q| q.1 != ra)) {
                    tail.p.last_mut().unwrap().push((i, r));
                }
            }
        }
        tail.assemble()
    }

    /// `frames2`'s elements, comma-separated (without the brackets).
    pub fn finish(mut self) -> String {
        self.flush();
        self.assemble()
    }

    /// Keyed: each man's and cloud's last state is a key unless holding the key before gives it.
    fn flush(&mut self) {
        for (i, m) in self.men.iter().enumerate() {
            if let (Some((_, ra)), Some(&(j, rj))) = (m.key, m.pend.last()) {
                if m.pend.iter().any(|q| q.1 != ra) { self.p[j].push((i, rj)); }
            }
        }
        for (id, (kind, c)) in std::mem::take(&mut self.clouds) {
            if let Some((j, vj)) = c.pend.last() { self.k[*j].push(cloud_rec(id, vj, kind)); }
        }
    }

    fn assemble(&mut self) -> String {
        let mut out = String::new();
        let mut prev: Vec<Option<(i64, i64)>> = vec![None; self.last.len()];
        for s in 0..self.t.len() {
            write!(out, "{{\"t\":{:.2},\"p\":[", self.t[s]).unwrap();
            let p = &mut self.p[s];
            if self.keyed { p.sort_by_key(|x| x.0); }
            for (n, (i, r)) in p.iter().enumerate() {
                // x, y are deltas from this person's previous record (absolute on the first).
                let (px, py) = prev[*i].unwrap_or((0, 0));
                write!(out, "{}{},{},{},{},{},{}", if n > 0 { "," } else { "" }, i, r[0] - px, r[1] - py, r[2], r[3], r[4]).unwrap();
                prev[*i] = Some((r[0], r[1]));
            }
            out.push(']');
            out.push_str(&self.rest[s]);
            if !self.k[s].is_empty() { write!(out, ",\"k\":[{}]", self.k[s].join(",")).unwrap(); }
            if !self.kx[s].is_empty() { write!(out, ",\"kx\":[{}]", self.kx[s].iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")).unwrap(); }
            out.push_str("},");
        }
        out.pop();
        out
    }
}

/// Whether the record `rj` at fraction `u` between keys `ra` and `rb` is what a reader gets by
/// interpolation: state and ammunition as at `ra`, position within the bound, facing to the step.
fn man_fits(ra: &Rec, rb: &Rec, u: f64, rj: &Rec) -> bool {
    if !same_state(rj[3], ra[3], 0) || rj[4] != ra[4] { return false }
    let x = ra[0] as f64 + (rb[0] - ra[0]) as f64 * u - rj[0] as f64;
    let y = ra[1] as f64 + (rb[1] - ra[1]) as f64 * u - rj[1] as f64;
    if x.hypot(y) > TRACK_ERR_M * 10.0 + 1e-9 { return false }
    let df = (rb[2] - ra[2] + 32).rem_euclid(64) - 32;
    ((ra[2] as f64 + df as f64 * u).round() as i64).rem_euclid(64) == rj[2]
}

fn cloud_rec(id: i64, v: &[f64; 5], kind: u8) -> String {
    compact(&format!("{},{:.1},{:.1},{:.1},{:.1},{:.1},{}", id, v[0], v[1], v[2], v[3], v[4], kind))
}

/// A comma-separated list of numbers with the trailing zeros of each decimal fraction dropped
/// ("12.50,3.0" -> "12.5,3"): the same numbers to a JSON reader, fewer bytes.
pub fn compact(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for (n, tok) in s.split(',').enumerate() {
        if n > 0 { o.push(','); }
        if tok.contains('.') && !tok.contains(['e', 'E', '"']) {
            let t = tok.trim_end_matches('0').trim_end_matches('.');
            o.push_str(if t.is_empty() || t == "-" { "0" } else { t });
        } else { o.push_str(tok); }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stride_continues_across_a_window_cut() {
        for keyed in [true, false] {
            let mut f = Frames::new(2, keyed);
            for (i, x, y) in [(0, 0, 0), (1, 3, 4), (2, 6, 8), (3, 16, 8)] {
                f.sample(i as f64, &[[x, y, 0, 0, 0], [60, 60, 0, 0, 0]]);
            }
            assert_eq!(f.end_distances(&[]), [2.0, 0.0]);
            assert_eq!(f.end_distances(&[3.0, 1.0]), [5.0, 1.0]);
        }
    }

    #[test]
    fn turn_history_preserves_early_anchors_and_last_facing() {
        for keyed in [true, false] {
            let mut f = Frames::new(2, keyed);
            for i in 0..=60 {
                f.sample(i as f64, &[[80, 70, if i == 60 { 15 } else { 4 }, 2, 0], [60, 60, 0, 0, 0]]);
            }
            let tail = f.motion_history();
            assert!(tail.starts_with(r#"{"t":0.00,"p":[0,80,70,4,2,0,1,60,60,0,0,0]}"#));
            assert!(!tail.contains(r#""t":52.00"#));
            assert!(tail.ends_with(r#"{"t":60.00,"p":[0,0,0,15,2,0]}"#));
            assert_eq!(tail, f.motion_history());
        }
    }

    /// Suppression drifting by quarters is held within SUP_ERR of the key before; any other
    /// change of state is still a key at its sample.
    #[test]
    fn suppression_is_held_within_its_bound() {
        let mut f = Frames::new(1, true);
        let mut truth = vec![];
        for s in 0..40i64 {
            let sup = (s / 2).min(15);
            let r: Rec = [0, 0, 0, sup << SUP_SHIFT | if s >= 30 { 2 } else { 0 }, 10];
            truth.push(r);
            f.sample(s as f64, &[r]);
        }
        f.flush();
        let keys: Vec<(usize, Rec)> = f.p.iter().enumerate().flat_map(|(s, v)| v.iter().map(move |x| (s, x.1))).collect();
        assert!(keys.iter().any(|k| k.0 == 30), "the posture change is a key: {keys:?}");
        assert!(keys.len() < 12, "fewer keys than quarter steps (16): {keys:?}");
        for (s, r) in truth.iter().enumerate() {
            let a = keys.iter().rev().find(|k| k.0 <= s).unwrap();
            assert_eq!(a.1[3] & !SUP_MASK, r[3] & !SUP_MASK, "sample {s}");
            assert!((((a.1[3] & SUP_MASK) >> SUP_SHIFT) - ((r[3] & SUP_MASK) >> SUP_SHIFT)).abs() <= 2, "sample {s}: {keys:?}");
        }
    }

    #[test]
    fn nearest_near_miss_per_man_per_sample() {
        let mut n = Near::new(3);
        n.add(1.1, 2, 4.0); n.add(1.2, 0, 3.0); n.add(1.3, 2, 1.5); n.add(1.4, 0, 5.0);
        let mut out = vec![];
        n.flush(2.0, &mut out);
        assert_eq!(out, vec!["1.20,0,3.0", "1.30,2,1.5"]);
        n.add(2.5, 2, 2.0);
        out.clear(); n.flush(3.0, &mut out);
        assert_eq!(out, vec!["2.50,2,2.0"]);
    }

    /// A man waiting to arrive (docs/11 §2.7) is in no sample before he is on the field; his
    /// first record is absolute, keyed or not.
    #[test]
    fn a_man_not_yet_arrived_is_left_out() {
        for keyed in [false, true] {
            let mut f = Frames::new(2, keyed);
            for s in 0..10i64 {
                f.absent(1, s < 5);
                let held: Rec = [500_000 + s, 500_000, 0, 0, 10];
                let here: Rec = [1000 + s * 5, 2000, 0, 0, 10];
                f.sample(s as f64, &[[s * 7, 0, 0, 0, 10], if s < 5 { held } else { here }]);
            }
            let out = f.finish();
            let mut first = None;
            for (s, smp) in out.split("{\"t\":").skip(1).enumerate() {
                let p = &smp[smp.find("\"p\":[").unwrap() + 5..];
                let p: Vec<i64> = p[..p.find(']').unwrap()].split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
                for r in p.chunks(6) {
                    if r[0] == 1 {
                        assert!(s >= 5, "keyed {keyed}: man 1 in sample {s} before he arrived");
                        if first.is_none() { first = Some((r[1], r[2])); }
                    }
                }
            }
            assert_eq!(first, Some((1025, 2000)), "keyed {keyed}: his first record, absolute, where he arrived");
        }
    }

    #[test]
    fn compact_keeps_the_numbers() {
        assert_eq!(compact("12.50,3.0,-0.0,7,100.25,0.10"), "12.5,3,-0,7,100.25,0.1");
    }

    /// A man walking a straight line at a steady pace is two keys; a turn adds one; a change of
    /// state is a key at its sample; every sample interpolates within the bound.
    #[test]
    fn keys_hold_the_bound() {
        let mut f = Frames::new(1, true);
        let mut truth = vec![];
        for s in 0..100i64 {
            let (x, y) = if s < 50 { (s * 13, 0) } else { (49 * 13, (s - 49) * 13) };
            let st = if s >= 70 { 1 } else { 0 };
            let r: Rec = [x, y + (s % 3 == 0) as i64, 16, st, 30];
            truth.push(r);
            f.sample(s as f64, &[r]);
        }
        f.flush();
        let keys: Vec<(usize, Rec)> = f.p.iter().enumerate().flat_map(|(s, v)| v.iter().map(move |x| (s, x.1))).collect();
        assert!(keys.len() <= 6, "{keys:?}");
        assert!(keys.iter().any(|k| k.0 == 70), "the change of state is a key: {keys:?}");
        assert_eq!(keys.last().unwrap().0, 99, "the last sample is a key");
        for (s, r) in truth.iter().enumerate() {
            let a = keys.iter().rev().find(|k| k.0 <= s).unwrap();
            if a.0 == s { assert_eq!(&a.1, r); continue }
            let b = keys.iter().find(|k| k.0 > s).unwrap();
            assert!(man_fits(&a.1, &b.1, (s - a.0) as f64 / (b.0 - a.0) as f64, r), "sample {s}: {keys:?}");
        }
    }
}
