//! Sparse per-observer pair state (docs/09 WP 1.3).
//!
//! Perception keeps, per ordered (observer, target) pair, a visual track, a cached sight line,
//! the friend in-view time and last cue reading, the cached smoke transmittance and the step at
//! which the friend was last within range. These were six dense n x n tables (~200 B a pair: a
//! division of 3 321 men needed 2 GB). They are now one `Pair` per pair that was ever written,
//! in a small open-addressing table per observer (`Row`). A pair never written reads as the
//! defaults the dense tables were filled with (`Pair::default`), so every read sees the value
//! it saw before: results are identical bit for bit.
//!
//! Only men who look (due and able to act) write their row; carried Element members (INACTIVE)
//! and men who never perceive cost nothing. A dead observer's row is dropped (he never looks
//! again). Rows of men who were fine and went coarse are kept as they were (a cold copy), so a
//! man refined later finds exactly the state the dense tables held for him.
use crate::{FriendCue, PairSmoke, SightEntry, Track};

/// The state of one (observer, target) pair but its track (`Row::track`); the defaults are
/// those of the former dense tables.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pair {
    pub sight: Option<SightEntry>,
    /// Since when the observer has had this friend continuously in view (NaN: not in view).
    pub fdwell: f64,
    pub fcue: FriendCue,
    pub esmoke: PairSmoke,
    /// Observer's step at which the friend was last within the friend range.
    pub fseen: u32,
}

impl Default for Pair {
    fn default() -> Self { Pair { sight: None, fdwell: f64::NAN, fcue: FriendCue::default(), esmoke: PairSmoke::default(), fseen: u32::MAX } }
}

/// One observer's pairs. Sparse: an open-addressing hash (linear probing, Fibonacci hashing)
/// from target index to the position of its entry in `tgt`/`data` (insertion order, never used
/// for anything order-sensitive). Dense, once the row holds more than a quarter of the targets
/// up to the highest it has seen (`DENSE_SHARE`; a man in a battle sees most of the other side):
/// `data` indexed by target, as the former tables, so the pair loop walks it in order without
/// hashing. A dense row costs at most about four times its sparse form. Entries are never
/// removed singly; in a dense row an entry never written holds the defaults.
#[derive(Clone, Debug, Default)]
pub(crate) struct Row {
    /// 0: empty; else 1 + position in `data`. Length a power of two (or 0). Empty when dense.
    slots: Vec<u32>,
    shift: u32,
    tgt: Vec<u32>,
    data: Vec<Pair>,
    /// The visual tracks, parallel to `data` (apart: the pair loop tests every enemy in range
    /// for a track, and a 32-byte stride keeps that walk in cache).
    trk: Vec<Option<Track>>,
    dense: bool,
}

/// A row goes dense when it holds more than 1/DENSE_SHARE of the targets 0..=its highest.
const DENSE_SHARE: usize = 4;

impl Row {
    #[inline]
    fn home(&self, t: u32) -> usize { ((t as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> self.shift) as usize }

    #[inline]
    fn find(&self, t: u32) -> Option<usize> {
        if self.slots.is_empty() { return None }
        let mask = self.slots.len() - 1;
        let mut h = self.home(t);
        loop {
            let s = self.slots[h];
            if s == 0 { return None }
            let i = s as usize - 1;
            if self.tgt[i] == t { return Some(i) }
            h = (h + 1) & mask;
        }
    }

    /// The pair with target `t` (None, or the defaults in a dense row, if never written).
    #[inline]
    pub fn get(&self, t: usize) -> Option<&Pair> {
        if self.dense { return self.data.get(t) }
        self.find(t as u32).map(|i| &self.data[i])
    }

    #[inline]
    pub fn get_mut(&mut self, t: usize) -> Option<&mut Pair> {
        if self.dense { return self.data.get_mut(t) }
        self.find(t as u32).map(|i| &mut self.data[i])
    }

    /// The pair with target `t`, inserted with the defaults if absent.
    #[inline]
    pub fn entry(&mut self, t: usize) -> &mut Pair { let i = self.slot(t); &mut self.data[i] }

    /// The track on target `t`.
    #[inline]
    pub fn track(&self, t: usize) -> Option<Track> {
        if self.dense { return self.trk.get(t).copied().flatten() }
        self.find(t as u32).and_then(|i| self.trk[i])
    }

    /// End the track on target `t` (nothing is stored for a pair never written).
    #[inline]
    pub fn drop_track(&mut self, t: usize) {
        let i = if self.dense { (t < self.trk.len()).then_some(t) } else { self.find(t as u32) };
        if let Some(i) = i { self.trk[i] = None; }
    }

    #[inline]
    pub fn set_track(&mut self, t: usize, tr: Track) { let i = self.slot(t); self.trk[i] = Some(tr); }

    /// End every track.
    pub fn clear_tracks(&mut self) { self.trk.iter_mut().for_each(|x| *x = None) }

    /// Position of target `t`'s entry in `data`/`trk`, inserted with the defaults if absent.
    #[inline]
    fn slot(&mut self, t: usize) -> usize {
        if self.dense {
            if t >= self.data.len() { self.data.resize(t + 1, Pair::default()); self.trk.resize(t + 1, None); }
            return t
        }
        if let Some(i) = self.find(t as u32) { return i }
        if 4 * (self.data.len() + 1) > 3 * self.slots.len() {
            let top = self.tgt.iter().copied().max().unwrap_or(0).max(t as u32) as usize;
            if DENSE_SHARE * (self.data.len() + 1) > top + 1 {
                self.densify(top + 1);
                return self.slot(t)
            }
            self.grow();
        }
        let mask = self.slots.len() - 1;
        let mut h = self.home(t as u32);
        while self.slots[h] != 0 { h = (h + 1) & mask; }
        self.tgt.push(t as u32);
        self.data.push(Pair::default());
        self.trk.push(None);
        self.slots[h] = self.data.len() as u32;
        self.data.len() - 1
    }

    fn grow(&mut self) {
        let cap = (self.slots.len() * 2).max(8);
        self.slots.clear();
        self.slots.resize(cap, 0);
        self.shift = 64 - cap.trailing_zeros();
        let mask = cap - 1;
        for (i, &t) in self.tgt.iter().enumerate() {
            let mut h = self.home(t);
            while self.slots[h] != 0 { h = (h + 1) & mask; }
            self.slots[h] = i as u32 + 1;
        }
    }

    /// Switch to the dense form over targets 0..len.
    fn densify(&mut self, len: usize) {
        let (mut data, mut trk) = (vec![Pair::default(); len], vec![None; len]);
        for (k, &t) in self.tgt.iter().enumerate() { data[t as usize] = self.data[k]; trk[t as usize] = self.trk[k]; }
        *self = Row { data, trk, dense: true, ..Row::default() };
    }

    /// Apply `f` to every pair held (in a dense row, also to those never written).
    pub fn for_each_mut(&mut self, f: impl FnMut(&mut Pair)) { self.data.iter_mut().for_each(f) }

    /// Targets of the pairs with a track, ascending.
    pub fn tracked(&self, out: &mut Vec<u32>) {
        out.clear();
        if self.dense {
            out.extend(self.trk.iter().enumerate().filter(|(_, x)| x.is_some()).map(|(t, _)| t as u32));
            return
        }
        out.extend(self.tgt.iter().zip(&self.trk).filter(|(_, x)| x.is_some()).map(|(&t, _)| t));
        out.sort_unstable();
    }

    /// Drop the pairs whose target is `n` or above (the roster shrank).
    pub fn truncate_targets(&mut self, n: usize) {
        if self.dense { self.data.truncate(n); self.trk.truncate(n); return }
        if self.tgt.iter().all(|&t| (t as usize) < n) { return }
        let old = std::mem::take(self);
        for ((t, p), x) in old.tgt.into_iter().zip(old.data).zip(old.trk) {
            if (t as usize) < n { let i = self.slot(t as usize); self.data[i] = p; self.trk[i] = x; }
        }
    }

    /// Approximate heap bytes held.
    pub fn bytes(&self) -> usize { self.slots.capacity() * 4 + self.tgt.capacity() * 4 + self.data.capacity() * std::mem::size_of::<Pair>() + self.trk.capacity() * std::mem::size_of::<Option<Track>>() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_matches_dense() {
        let n = 500;
        let mut dense = vec![u32::MAX; n];
        let mut row = Row::default();
        let mut rng = rb_core::Rng::stream(5, &[9]);
        for k in 0..60u32 {
            let t = (rng.f64() * n as f64) as usize;
            if rng.f64() < 0.5 { row.entry(t).fseen = k; dense[t] = k; }
            for t in 0..n { assert_eq!(row.get(t).map_or(u32::MAX, |p| p.fseen), dense[t]); }
        }
        // Dense from here on (most targets written): same contents.
        for t in 0..n { if dense[t] == u32::MAX { row.entry(t).fseen = 9999; dense[t] = 9999; } }
        assert!(row.dense);
        for t in 0..n { assert_eq!(row.get(t).map_or(u32::MAX, |p| p.fseen), dense[t]); }
        let mut row = Row::default();
        let mut v = Vec::new();
        row.tracked(&mut v);
        assert!(v.is_empty());
        row.set_track(7, Track { since: 1.0, bias: (0.0, 0.0) });
        row.set_track(3, Track { since: 1.0, bias: (0.0, 0.0) });
        row.tracked(&mut v);
        assert_eq!(v, vec![3, 7]);
        row.truncate_targets(5);
        assert!(row.get(7).is_none() && row.get(3).is_some());
    }
}
