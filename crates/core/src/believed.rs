//! With `TerrainRules::believed_maps` everyone starts with the same map.
//! A reader learns each subsequent edit on its own evidence. The observer
//! alone knows the whole edit log. A reported route is a separate belief.
//! Share one map per set of observations, including after the latest edit.
use crate::geom::V2;
use crate::person::Person;
use crate::terrain::Terrain;
use std::collections::{BTreeMap, BTreeSet};

/// A change within this distance is perceived regardless of sight (heard, felt), m. Grade T.
pub const LEARN_NEAR_M: f64 = 15.0;
/// A change in clear view within this distance is perceived, m. Grade T.
pub const LEARN_SEE_M: f64 = 200.0;
/// Least transmittance of a clear view, 0..1. Grade T.
const LEARN_TRANSMITTANCE: f64 = 0.3;

/// Private to the observer. Hidden edits never extend a key. The number
/// of words therefore depends only on the last edit the reader learned.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct Known {
    words: Vec<u64>,
    count: usize,
}
impl Known {
    fn contains(&self, i: usize) -> bool {
        self.words.get(i / 64).is_some_and(|word| word & (1 << (i % 64)) != 0)
    }
    fn insert(&mut self, i: usize) {
        if self.words.len() <= i / 64 { self.words.resize(i / 64 + 1, 0); }
        let word = &mut self.words[i / 64];
        let bit = 1 << (i % 64);
        if *word & bit == 0 { *word |= bit; self.count += 1; }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BelievedMaps {
    known: Vec<Known>,
    maps: BTreeMap<Known, Terrain>,
}

impl BelievedMaps {
    /// Called before any controller reads its map. Keep checking formerly
    /// unseen edits, since a person can move or get a better view.
    pub fn update(&mut self, truth: &Terrain, persons: &[Person]) {
        if truth.changes.is_empty() && truth.wall_damage.is_empty() {
            self.maps.clear();
            self.known.clear();
            return
        }
        let mut changed = self.known.len() != persons.len() || self.maps.is_empty();
        self.known.resize_with(persons.len(), Known::default);
        for (known, p) in self.known.iter_mut().zip(persons) {
            if known.count == truth.changes.len() || !p.can_act() { continue }
            for (i, change) in truth.changes.iter().enumerate() {
                if !known.contains(i) && perceives(truth, p, change.at) {
                    known.insert(i);
                    changed = true;
                }
            }
        }
        if !changed { return }
        let active: BTreeSet<_> = self.known.iter().collect();
        self.maps.retain(|k, _| active.contains(k));
        for k in active {
            if !self.maps.contains_key(k) {
                self.maps.insert(k.clone(), truth.personal_map(|i| k.contains(i)));
            }
        }
    }

    /// Observer diagnostic. Two people with equal counts can know different edits.
    pub fn known(&self, i: usize) -> usize { self.known.get(i).map_or(0, |k| k.count) }

    /// No cache miss may silently expose the world to a controller.
    pub fn map_for<'a>(&'a self, i: usize, truth: &'a Terrain) -> &'a Terrain {
        if truth.changes.is_empty() && truth.wall_damage.is_empty() { return truth }
        &self.maps[&self.known[i]]
    }
}

fn perceives(t: &Terrain, p: &Person, at: V2) -> bool {
    let d = p.pos.dist(at);
    if d <= LEARN_NEAR_M { return true }
    if d > LEARN_SEE_M { return false }
    let s = t.sight(p.eye(t.ground(p.pos)), at.with_z(t.ground(at) + 0.5));
    !s.blocked && s.transmittance >= LEARN_TRANSMITTANCE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learning_in_different_orders_gives_the_same_cache_key_across_word_boundaries() {
        let mut a = Known::default();
        let mut b = Known::default();
        for i in [0, 63, 64, 65, 170] { a.insert(i); }
        for i in [170, 65, 64, 0, 63, 64] { b.insert(i); }
        assert_eq!(a, b);
        assert_eq!(a.count, 5);
        for i in 0..256 { assert_eq!(a.contains(i), matches!(i, 0 | 63 | 64 | 65 | 170)); }
    }
}
