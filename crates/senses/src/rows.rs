//! Sparse per-observer pair state (docs/09 WP 1.3).
//!
//! Perception keeps, per ordered (observer, target) pair, a visual track, a cached sight line,
//! the friend in-view time and last cue reading, the cached smoke transmittance and the step at
//! which the friend was last within range. These were six dense n x n tables (~200 B a pair: a
//! division of 3 321 men needed 2 GB). They are now one entry per pair that was ever written,
//! per observer (`Row`: sparse, or dense once crowded). A pair never written reads as the
//! defaults the dense tables were filled with, so every read sees the value it saw before:
//! results are identical bit for bit.
//!
//! Only men who look (due and able to act) write their row; carried Element members (INACTIVE)
//! and men who never perceive cost nothing. A dead observer's row is dropped (he never looks
//! again). Rows of men who were fine and went coarse are kept as they were (a cold copy), so a
//! man refined later finds exactly the state the dense tables held for him.
use crate::{FriendCue, PairSmoke, SightEntry, Track};

/// A dense row may hold thousands of sight lines but just a handful of active
/// tracks. A friend's last cue reading is irrelevant to every enemy. Keep only
/// the slot number in the row and recycle the storage as tracks end. Slots
/// are never used for ordering, so a row can be rebuilt in any insertion order.
#[derive(Clone, Debug)]
pub(super) struct SparseColumn<T> {
    index: Vec<u32>,
    values: Vec<T>,
    free: Vec<u32>,
}

const ABSENT: u32 = u32::MAX;

impl<T> Default for SparseColumn<T> {
    fn default() -> Self { Self { index: Vec::new(), values: Vec::new(), free: Vec::new() } }
}

impl<T> SparseColumn<T> {
    fn occupied(&self) -> impl Iterator<Item = usize> + '_ {
        self.index.iter().enumerate().filter_map(|(i, &v)| (v != ABSENT).then_some(i))
    }

    #[inline]
    pub fn has(&self, i: usize) -> bool { self.index[i] != ABSENT }

    #[inline]
    pub fn get(&self, i: usize) -> Option<&T> { self.values.get(self.index[i] as usize) }

    #[inline]
    pub fn store(&mut self, i: usize, x: T) {
        let k = &mut self.index[i];
        if *k == ABSENT {
            if let Some(j) = self.free.pop() { *k = j; }
            else {
                // At most one reading per target, which is itself a u32 ID.
                *k = self.values.len() as u32;
                self.values.push(x);
                return
            }
        }
        self.values[*k as usize] = x;
    }

    #[inline]
    pub fn remove(&mut self, i: usize) {
        if self.has(i) {
            self.free.push(self.index[i]);
            self.index[i] = ABSENT;
        }
    }

    fn resize(&mut self, len: usize) {
        for i in len..self.index.len() { self.remove(i); }
        self.index.resize(len, ABSENT);
    }

    fn clear(&mut self) {
        self.index.fill(ABSENT);
        self.values.clear();
        self.free.clear();
    }

    fn bytes(&self) -> usize {
        (self.index.capacity() + self.free.capacity()) * 4 + self.values.capacity() * std::mem::size_of::<T>()
    }
}

/// One observer's pairs, as parallel arrays (the layout of the former tables, which the hot
/// loops walk: the enemy loop tests every enemy in range for a track, the friend loop every
/// friend's last-in-range step and cue reading): `trk` (visual track), `fseen` (his step at
/// which the friend was last within the friend range; u32::MAX never), `fcue` (friend cues as
/// last read), `sight` (cached sight line), `esmoke` (pair smoke), `fdwell` (since when the
/// friend has been continuously in view; NaN not). Entry `i` of each is one pair; `ix`/`slot`
/// find it.
///
/// Sparse: an open-addressing hash (linear probing, Fibonacci hashing) from target index to the
/// entry (insertion order, never used for anything order-sensitive). Dense, once the row holds
/// more than an eighth of the targets up to the highest it has seen (`DENSE_SHARE`; a man in a
/// battle sees most of the other side): entry = target, as the former tables, so the pair loop
/// walks it in order without hashing; an entry never written holds the defaults. A dense row
/// costs at most about eight times its sparse form. The hash is kept at most half full (a
/// target with no entry, the common case in the enemy loop, then costs about 2.5 probes). Entries are never removed singly.
#[derive(Clone, Debug, Default)]
pub(crate) struct Row {
    /// 0: empty; else 1 + entry. Length a power of two (or 0). Empty when dense.
    slots: Vec<u32>,
    shift: u32,
    /// Target of each entry (sparse only).
    tgt: Vec<u32>,
    dense: bool,
    /// Dense only: which entries were ever written (`slot`), and how many. A write far beyond
    /// the row's length that would break the space bound turns the row sparse again.
    written: Vec<bool>,
    filled: usize,
    pub trk: SparseColumn<Track>,
    pub fseen: Vec<u32>,
    pub fcue: SparseColumn<FriendCue>,
    pub sight: Vec<Option<SightEntry>>,
    pub esmoke: Vec<PairSmoke>,
    pub fdwell: Vec<f64>,
}

/// A row goes dense when it holds more than 1/DENSE_SHARE of the targets 0..=its highest.
const DENSE_SHARE: usize = 8;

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

    fn len(&self) -> usize { self.fseen.len() }

    /// Entry of target `t`, if any (in a dense row, every target below its length).
    #[inline]
    pub fn ix(&self, t: usize) -> Option<usize> {
        if self.dense { return (t < self.len()).then_some(t) }
        self.find(t as u32)
    }

    /// Entry of target `t`, inserted with the defaults if absent.
    #[inline]
    pub fn slot(&mut self, t: usize) -> usize {
        if self.dense {
            if t >= self.len() {
                // Growing to t + 1 entries must keep the dense row within DENSE_SHARE times its
                // sparse form (target 0 then 5 000 would otherwise make six 5 001-entry arrays).
                if DENSE_SHARE * (self.filled + 1) <= t + 1 { self.sparsify(); return self.insert(t, false) }
                self.resize(t + 1);
            }
            if !self.written[t] { self.written[t] = true; self.filled += 1; }
            return t
        }
        if let Some(i) = self.find(t as u32) { return i }
        self.insert(t, true)
    }

    /// Insert target `t` (absent) into a sparse row; `may_densify`: switch to the dense form if
    /// the row is crowded.
    fn insert(&mut self, t: usize, may_densify: bool) -> usize {
        if 2 * (self.len() + 1) > self.slots.len() {
            let top = self.tgt.iter().copied().max().unwrap_or(0).max(t as u32) as usize;
            if may_densify && DENSE_SHARE * (self.len() + 1) > top + 1 {
                self.densify(top + 1);
                return self.slot(t)
            }
            self.grow();
        }
        let mask = self.slots.len() - 1;
        let mut h = self.home(t as u32);
        while self.slots[h] != 0 { h = (h + 1) & mask; }
        self.tgt.push(t as u32);
        let i = self.len();
        self.resize(i + 1);
        self.slots[h] = i as u32 + 1;
        i
    }

    fn resize(&mut self, len: usize) {
        self.trk.resize(len);
        self.fseen.resize(len, u32::MAX);
        self.fcue.resize(len);
        self.sight.resize(len, None);
        self.esmoke.resize(len, PairSmoke::default());
        self.fdwell.resize(len, f64::NAN);
        if self.dense { self.written.resize(len, false); }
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
        let mut d = Row { dense: true, ..Row::default() };
        d.resize(len);
        for (i, &t) in self.tgt.iter().enumerate() {
            let t = t as usize;
            d.copy_from(t, self, i);
            d.written[t] = true;
        }
        d.filled = self.tgt.len();
        *self = d;
    }

    /// Switch back to the sparse form, keeping every entry ever written (an entry never
    /// written holds the defaults, which a sparse row reads for an absent pair).
    fn sparsify(&mut self) {
        let old = std::mem::take(self);
        for t in (0..old.len()).filter(|&t| old.written[t]) {
            let i = self.insert(t, false);
            self.copy_from(i, &old, t);
        }
    }

    /// Entry `i` := entry `k` of `o`.
    fn copy_from(&mut self, i: usize, o: &Row, k: usize) {
        if let Some(&track) = o.trk.get(k) { self.trk.store(i, track); }
        if let Some(&cue) = o.fcue.get(k) { self.fcue.store(i, cue); }
        self.fseen[i] = o.fseen[k];
        self.sight[i] = o.sight[k]; self.esmoke[i] = o.esmoke[k]; self.fdwell[i] = o.fdwell[k];
    }

    /// The track on target `t`.
    #[inline]
    pub fn track(&self, t: usize) -> Option<Track> { self.ix(t).and_then(|i| self.trk.get(i)).copied() }

    /// End the track on target `t` (nothing is stored for a pair never written).
    #[inline]
    pub fn drop_track(&mut self, t: usize) { if let Some(i) = self.ix(t) { self.trk.remove(i); } }

    #[cfg(test)]
    pub fn set_track(&mut self, t: usize, tr: Track) { let i = self.slot(t); self.trk.store(i, tr); }

    /// End every track.
    pub fn clear_tracks(&mut self) { self.trk.clear() }

    /// Targets of the pairs with a track, ascending.
    pub fn tracked(&self, out: &mut Vec<u32>) {
        out.clear();
        if self.dense {
            out.extend(self.trk.occupied().map(|t| t as u32));
            return
        }
        out.extend(self.trk.occupied().map(|i| self.tgt[i]));
        out.sort_unstable();
    }

    /// Drop the pairs whose target is `n` or above (the roster shrank).
    pub fn truncate_targets(&mut self, n: usize) {
        if self.dense { if self.len() > n { self.resize(n); self.filled = self.written.iter().filter(|&&w| w).count(); } return }
        if self.tgt.iter().all(|&t| (t as usize) < n) { return }
        let old = std::mem::take(self);
        for (k, &t) in old.tgt.iter().enumerate() {
            if (t as usize) >= n { continue }
            let i = self.slot(t as usize);
            self.copy_from(i, &old, k);
        }
    }

    /// Approximate heap bytes held.
    pub fn bytes(&self) -> usize {
        use std::mem::size_of;
        self.slots.capacity() * 4 + self.tgt.capacity() * 4 + self.trk.bytes() + self.written.capacity()
            + self.fseen.capacity() * 4 + self.fcue.bytes() + self.sight.capacity() * size_of::<Option<SightEntry>>()
            + self.esmoke.capacity() * size_of::<PairSmoke>() + self.fdwell.capacity() * 8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sparse_columns_recycle_only_vacant_slots() {
        let mut r = Row::default();
        let track = |t| Track { since: t as f64, bias: (0., 0.) };
        for t in 0..500 {
            r.set_track(t, track(t));
            assert_eq!(r.track(t).unwrap().since, t as f64);
            r.drop_track(t);
            r.drop_track(t);
        }
        assert!(r.dense);
        assert_eq!(r.trk.values.len(), 1);
        assert!(r.fcue.values.is_empty());
        for t in [3, 77, 316] {
            r.set_track(t, track(t));
            let i = r.slot(t);
            r.fcue.store(i, FriendCue { at: t as f64, ..Default::default() });
        }
        r.truncate_targets(100);
        r.set_track(110, track(110));
        r.set_track(316, track(500));
        let cue = |r: &Row, t| r.ix(t).and_then(|i| r.fcue.get(i)).map(|c| c.at);
        assert_eq!(cue(&r, 316), None);
        assert_eq!(cue(&r, 77), Some(77.));
        assert_eq!(r.track(110).unwrap().since, 110.);
        assert_eq!(r.track(316).unwrap().since, 500.);
        r.clear_tracks();
        assert!(r.track(77).is_none());
        assert_eq!(cue(&r, 77), Some(77.));
    }

    #[test]
    fn tracks_and_readings_survive_reindexing_like_dense_tables() {
        let mut rng = rb_core::Rng::stream(42, &[5]);
        let mut row = Row::default();
        let mut tracks = vec![None; 2048];
        let mut cues = tracks.clone();
        let mut seen = Vec::new();
        for step in 1..=1200 {
            let t = (rng.f64() * 96.) as usize + if step % 31 == 0 { 1800 } else { 0 };
            let time = step as f64;
            match step % 7 {
                0 | 1 => { row.drop_track(t); tracks[t] = None; }
                2 if step % 3 == 0 => {
                    row.truncate_targets(t);
                    cues[t..].fill(None);
                    tracks[t..].fill(None);
                }
                3 | 4 => {
                    let i = row.slot(t);
                    row.fcue.store(i, FriendCue { at: time, ..Default::default() });
                    cues[t] = Some(time);
                }
                _ => { row.set_track(t, Track { since: time, bias: (0., 0.) }); tracks[t] = Some(time); }
            }
            if step % 10 != 0 { continue }
            row.tracked(&mut seen);
            let expected: Vec<_> = tracks.iter().enumerate().filter_map(|(i,t)| t.map(|_| i as u32)).collect();
            assert_eq!(seen, expected);
            for i in 0..tracks.len() {
                assert_eq!(row.track(i).map(|tr| tr.since), tracks[i]);
                assert_eq!(row.ix(i).and_then(|k| row.fcue.get(k)).map(|c| c.at), cues[i]);
            }
        }
    }

    #[test]
    fn row_matches_dense() {
        let n = 500;
        let mut dense = vec![u32::MAX; n];
        let mut row = Row::default();
        let mut rng = rb_core::Rng::stream(5, &[9]);
        let seen = |row: &Row, t: usize| row.ix(t).map_or(u32::MAX, |i| row.fseen[i]);
        for k in 0..60u32 {
            let t = (rng.f64() * n as f64) as usize;
            if rng.f64() < 0.5 { let i = row.slot(t); row.fseen[i] = k; dense[t] = k; }
            for t in 0..n { assert_eq!(seen(&row, t), dense[t]); }
        }
        // Dense from here on (most targets written): same contents.
        for t in 0..n { if dense[t] == u32::MAX { let i = row.slot(t); row.fseen[i] = 9999; dense[t] = 9999; } }
        assert!(row.dense);
        for t in 0..n { assert_eq!(seen(&row, t), dense[t]); }
        let mut row = Row::default();
        let mut v = Vec::new();
        row.tracked(&mut v);
        assert!(v.is_empty());
        row.set_track(7, Track { since: 1.0, bias: (0.0, 0.0) });
        row.set_track(3, Track { since: 1.0, bias: (0.0, 0.0) });
        row.tracked(&mut v);
        assert_eq!(v, vec![3, 7]);
        row.truncate_targets(5);
        assert!(row.track(7).is_none() && row.track(3).is_some());
    }

    /// Review 50ae3f9 §5: two contacts, 0 and 5 000, in either order, stay small and read the
    /// same (the first write made the row dense; the second used to grow it to 5 001 entries).
    #[test]
    fn far_write_keeps_row_small() {
        let mut rows = [Row::default(), Row::default()];
        for (row, order) in rows.iter_mut().zip([[0usize, 5000], [5000, 0]]) {
            for (k, &t) in order.iter().enumerate() { let i = row.slot(t); row.fseen[i] = k as u32 + 1; }
        }
        for row in &rows {
            assert!(row.bytes() < 4096, "{} bytes", row.bytes());
            assert!(!row.dense);
        }
        for t in [0, 1, 4999, 5000, 5001] {
            let a = rows[0].ix(t).map(|i| rows[0].fseen[i]);
            let b = rows[1].ix(t).map(|i| rows[1].fseen[i]);
            assert_eq!(a.is_some(), b.is_some(), "target {t}");
        }
        // Values written survive the switch back to sparse.
        assert_eq!(rows[0].ix(0).map(|i| rows[0].fseen[i]), Some(1));
        assert_eq!(rows[0].ix(5000).map(|i| rows[0].fseen[i]), Some(2));
        // A row dense from many writes and then written far away keeps every value.
        let mut row = Row::default();
        for t in 0..40 { let i = row.slot(t); row.fseen[i] = t as u32; }
        assert!(row.dense);
        let i = row.slot(100_000); row.fseen[i] = 7;
        assert!(!row.dense);
        for t in 0..40 { assert_eq!(row.ix(t).map(|i| row.fseen[i]), Some(t as u32)); }
        assert_eq!(row.ix(100_000).map(|i| row.fseen[i]), Some(7));
        assert!(row.ix(41).is_none());
    }
}
