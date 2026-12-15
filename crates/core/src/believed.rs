//! With `TerrainRules::believed_maps` everyone starts with the same map.
//! A reader learns each subsequent edit on its own evidence. The observer
//! alone knows the whole edit log. A reported route is a separate belief.
//! Readers share a map when both the observations and visible versions match.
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

/// A witness can remember a partition coming and going. A newcomer who
/// sees the empty site must not learn that history from a cache counter.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
struct View {
    known: Known,
    feature_steps: u64,
    sight_steps: u64,
}

impl View {
    fn advance(&self, known: Known, old: &Terrain, new: &mut Terrain) -> Self {
        let sight = old.walls != new.walls || old.excavations != new.excavations;
        let features = sight || old.obstacles != new.obstacles;
        new.version = old.version + features as u64;
        new.sight_version = old.sight_version + sight as u64;
        Self {
            known,
            feature_steps: self.feature_steps + features as u64,
            sight_steps: self.sight_steps + sight as u64,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct BelievedMaps {
    views: Vec<View>,
    maps: BTreeMap<View, Terrain>,
}

impl BelievedMaps {
    /// Called before any controller reads its map. Keep checking formerly
    /// unseen edits, since a person can move or get a better view.
    pub fn update(&mut self, truth: &Terrain, persons: &[Person]) {
        if truth.changes.is_empty() && truth.wall_damage.is_empty() {
            self.maps.clear();
            self.views.clear();
            return
        }
        let resized = self.views.len() != persons.len();
        if resized || self.maps.is_empty() {
            self.views.resize_with(persons.len(), View::default);
            self.maps.entry(View::default()).or_insert_with(|| truth.personal_map(|_| false));
        }
        // Reconstruct once per distinct transition, even for a large group.
        let mut transitions: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        for (reader, (view, p)) in self.views.iter().zip(persons).enumerate() {
            let known = &view.known;
            if known.count == truth.changes.len() || !p.can_act() { continue }
            let mut next = None;
            for (i, change) in truth.changes.iter().enumerate() {
                if !known.contains(i) && perceives(truth, p, change.at) {
                    next.get_or_insert_with(|| known.clone()).insert(i);
                }
            }
            if let Some(next) = next {
                transitions.entry((view.clone(), next)).or_default().push(reader);
            }
        }
        if !resized && transitions.is_empty() { return }
        for ((from, known), readers) in transitions {
            let mut map = truth.personal_map(|i| known.contains(i));
            let to = from.advance(known, &self.maps[&from], &mut map);
            for reader in readers { self.views[reader] = to.clone(); }
            self.maps.entry(to).or_insert(map);
        }
        let active: BTreeSet<_> = self.views.iter().collect();
        self.maps.retain(|k, _| active.contains(k));
    }

    /// Observer diagnostic. Two people with equal counts can know different edits.
    pub fn known(&self, i: usize) -> usize { self.views.get(i).map_or(0, |v| v.known.count) }

    /// No cache miss may silently expose the world to a controller.
    pub fn map_for<'a>(&'a self, i: usize, truth: &'a Terrain) -> &'a Terrain {
        if truth.changes.is_empty() && truth.wall_damage.is_empty() { return truth }
        &self.maps[&self.views[i]]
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

    #[test]
    fn only_a_change_to_visible_geometry_advances_the_corresponding_counter() {
        use crate::terrain::Obstacle;
        let mut old = Terrain::flat(40.0, 40.0, 1.0);
        old.rules.believed_maps = true;
        old.version = 7;
        old.sight_version = 3;
        let mut world = old.clone();
        for y in [10.0, 20.0] {
            world.add_obstacle(Obstacle { a: V2::new(0.0, y), b: V2::new(40.0, y),
                depth_m: 1.0, pass_speed_mps: 0.5, gaps: vec![], wire: None });
        }
        let mut known = Known::default();
        known.insert(0);
        known.insert(1);
        let mut seen = world.personal_map(|_| true);
        let view = View::default().advance(known.clone(), &old, &mut seen);
        assert_eq!((seen.version, seen.sight_version), (8, 3));
        let mut again = world.personal_map(|_| true);
        assert_eq!(view.advance(known, &seen, &mut again), view);
        assert_eq!((again.version, again.sight_version), (8, 3));
        assert_eq!((world.version, world.sight_version), (9, 3));
    }
}
