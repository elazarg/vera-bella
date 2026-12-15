//! The observer owns one starting feature set and the edits since then. An
//! individual map is the result of replaying only the edits its reader knows.
//! The original order matters when the reader discovers an older edit later.
use super::{Features, Obstacle, Terrain, Touch};
use crate::V2;
use std::{fmt, sync::Arc};

type Replay = Arc<dyn Fn(&mut Terrain) + Send + Sync>;

#[derive(Clone)]
pub struct Change {
    pub version: u64,
    pub sight_version_before: u64,
    pub at: V2,
    touch: Touch,
    // Only the first entry retains the starting state.
    start: Option<Box<Features>>,
    replay: Replay,
}

impl fmt::Debug for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Change").field("version", &self.version).field("at", &self.at)
            .field("touch", &self.touch).finish_non_exhaustive()
    }
}

// Index-based edits need to find the old feature again. The same array index
// can mean something else on a map missing an earlier insertion or deletion.
struct Patch<T> {
    offset: usize,
    append: bool,
    old: Vec<T>,
    new: Vec<T>,
}

impl<T: Clone + PartialEq> Patch<T> {
    fn between(before: &[T], after: &[T]) -> Self {
        let offset = before.iter().zip(after).take_while(|(a, b)| a == b).count();
        let (left, right) = (&before[offset..], &after[offset..]);
        let suffix = left.iter().rev().zip(right.iter().rev()).take_while(|(a, b)| a == b).count();
        Self {
            offset, append: offset == before.len(),
            old: left[..left.len() - suffix].to_vec(),
            new: right[..right.len() - suffix].to_vec(),
        }
    }

    fn apply(&self, rows: &mut Vec<T>) {
        if self.append { rows.extend_from_slice(&self.new); return }
        let n = self.old.len();
        let i = if rows.get(self.offset..self.offset + n) == Some(self.old.as_slice()) {
            self.offset
        } else if n > 0 {
            // A missing prerequisite on this very feature defers the replacement.
            // It will be retried when its reader learns more.
            let Some(i) = rows.windows(n).position(|w| w == self.old) else { return };
            i
        } else { return };
        rows.splice(i..i + n, self.new.iter().cloned());
    }
}

fn obstacle_edit(before: &[Obstacle], after: &[Obstacle]) -> Replay {
    let patch = Patch::between(before, after);
    // A long feature can have independent changes at distant places. Retain
    // only new openings, never the world's complete list for that feature.
    if let ([old], [new]) = (&patch.old[..], &patch.new[..]) {
        let same_feature = |o: &Obstacle| (o.a, o.b, o.depth_m, o.pass_speed_mps, o.wire);
        let target = same_feature(old);
        if new.gaps.starts_with(&old.gaps) && same_feature(new) == target {
            let offset = patch.offset;
            let extra = new.gaps[old.gaps.len()..].to_vec();
            return Arc::new(move |t| {
                let same = |o: &Obstacle| same_feature(o) == target;
                let index = if t.obstacles.get(offset).is_some_and(same) {
                    offset
                } else {
                    let Some(i) = t.obstacles.iter().position(same) else { return };
                    i
                };
                t.obstacles[index].gaps.extend_from_slice(&extra);
            });
        }
    }
    Arc::new(move |t| patch.apply(&mut t.obstacles))
}

impl Terrain {
    fn record(&mut self, at: V2, touch: Touch, start: Option<Box<Features>>, replay: Replay) {
        self.changes.push(Change {
            at, touch, start, replay, version: self.version + 1, sight_version_before: self.sight_version,
        });
    }

    fn finish_edit(&mut self, touch: Touch) {
        self.version += 1;
        if touch != Touch::Obstacles { self.sight_version += 1; }
        if touch == Touch::Walls { self.reindex_walls(); }
    }

    /// Appends have no positional dependency. Avoid comparing the entire
    /// list on every insertion, and move the value directly on ordinary maps.
    pub(super) fn append_feature<T: Clone + Send + Sync + 'static>(
        &mut self, at: V2, touch: Touch, list: fn(&mut Terrain) -> &mut Vec<T>, item: T,
    ) -> usize {
        let i = list(self).len();
        if self.rules.believed_maps {
            self.edit_at(at, touch, move |map| list(map).push(item.clone()));
        } else {
            list(self).push(item);
            self.finish_edit(touch);
        }
        i
    }

    /// An operation defined entirely by its location and parameters. Reuse
    /// that operation on the reader's own geometry, including long features.
    /// These closures must be pure apart from edits to the given feature list.
    pub(super) fn edit_at(&mut self, at: V2, touch: Touch, edit: impl Fn(&mut Terrain) + Send + Sync + 'static) {
        if self.rules.believed_maps {
            let start = self.changes.is_empty().then(|| Box::new(self.features()));
            let replay: Replay = Arc::new(edit);
            replay(self);
            self.record(at, touch, start, replay);
        } else {
            edit(self);
        }
        self.finish_edit(touch);
    }

    /// Edit the list identified by `touch` once. Store data, never an
    /// arbitrary caller's callback, for reconstruction on personal maps.
    pub fn mutate(&mut self, at: V2, touch: Touch, f: impl FnOnce(&mut Terrain)) {
        if self.rules.believed_maps {
            let start = self.changes.is_empty().then(|| Box::new(self.features()));
            let replay: Replay = match touch {
                Touch::Walls => {
                    let before = self.walls.clone();
                    f(self);
                    let patch = Patch::between(&before, &self.walls);
                    Arc::new(move |t| patch.apply(&mut t.walls))
                }
                Touch::Excavations => {
                    let before = self.excavations.clone();
                    f(self);
                    let patch = Patch::between(&before, &self.excavations);
                    Arc::new(move |t| patch.apply(&mut t.excavations))
                }
                Touch::Obstacles => {
                    let before = self.obstacles.clone();
                    f(self);
                    obstacle_edit(&before, &self.obstacles)
                }
            };
            self.record(at, touch, start, replay);
        } else {
            f(self);
        }
        self.finish_edit(touch);
    }

    /// Historical prefix lookup for observers. None means the current world.
    pub fn as_known(&self, known: usize) -> Option<Terrain> {
        (known < self.changes.len()).then(|| self.personal_map(|i| i < known))
    }

    /// Reconstruct without the log, counting selected edits for historical
    /// queries. Before exposure to controllers, `View` counts visible changes.
    pub(crate) fn personal_map(&self, knows: impl Fn(usize) -> bool) -> Terrain {
        let mut map = self.clone_rasters();
        if let Some(first) = self.changes.first() {
            let start = first.start.as_ref().expect("first terrain edit has a starting map");
            map.walls = start.walls.clone();
            map.excavations = start.excavations.clone();
            map.obstacles = start.obstacles.clone();
            map.version = first.version - 1;
            map.sight_version = first.sight_version_before;
            for (i, change) in self.changes.iter().enumerate() {
                if !knows(i) { continue }
                (change.replay)(&mut map);
                map.version += 1;
                if change.touch != Touch::Obstacles { map.sight_version += 1; }
            }
        } else {
            map.walls = self.walls.clone();
            map.excavations = self.excavations.clone();
            map.obstacles = self.obstacles.clone();
        }
        map.index_personal_walls(self);
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{Excavation, ExcavationKind, Material, Wall};

    fn floor() -> Terrain {
        let mut t = Terrain::flat(400.0, 50.0, 2.0);
        t.rules.believed_maps = true;
        t.index_walls();
        t
    }

    fn partition(y: f64) -> Wall {
        Wall { a: V2::new(0.0, y), b: V2::new(400.0, y), height_m: 1.0, thickness_m: 0.1, material: Material::Timber }
    }

    #[test]
    fn seeing_the_second_door_does_not_reveal_the_first_on_the_same_partition() {
        let mut t = floor();
        t.walls.push(partition(20.0));
        let a = V2::new(50.0, 20.0);
        let b = V2::new(350.0, 20.0);
        t.cut_gaps(Material::Timber, &[a, b], 2.0);
        let reader = t.personal_map(|i| i == 1);
        let mut expected = floor();
        expected.walls.push(partition(20.0));
        expected.cut_gaps(Material::Timber, &[b], 2.0);
        assert_eq!(reader.walls, expected.walls);
        assert_eq!((reader.version, reader.sight_version), (1, 1));
        assert_eq!(t.personal_map(|_| true).walls, t.walls);
        assert_eq!(t.as_known(1).unwrap().walls[0].b.x, 49.0);
    }

    #[test]
    fn an_edit_follows_its_feature_after_an_unobserved_removal() {
        let mut t = floor();
        t.walls.extend([partition(10.0), partition(20.0), partition(30.0)]);
        t.remove_wall(0);
        t.alter_wall(0, |w| w.height_m = 2.0);
        t.remove_wall(1);
        let reader = t.personal_map(|i| i != 0);
        assert_eq!(reader.walls, [partition(10.0), Wall { height_m: 2.0, ..partition(20.0) }]);
        assert_eq!(t.personal_map(|_| true).walls, t.walls);
        assert_eq!(t.changes.iter().filter(|c| c.start.is_some()).count(), 1);
    }

    #[test]
    fn a_partial_view_keeps_only_local_additions_to_a_long_feature() {
        let mut t = floor();
        let path = Obstacle { a: V2::new(0.0, 5.0), b: V2::new(400.0, 5.0),
            depth_m: 1.0, pass_speed_mps: 0.1, gaps: vec![], wire: None };
        t.obstacles.extend([path.clone(), path]);
        t.alter_obstacle(1, V2::new(20.0, 5.0), |o| o.gaps.push((20.0, 1.0)));
        t.alter_obstacle(1, V2::new(320.0, 5.0), |o| o.gaps.push((320.0, 1.0)));
        let reader = t.personal_map(|i| i == 1);
        assert_eq!(reader.obstacles[1].gaps, [(320.0, 1.0)]);
        assert_eq!((reader.version, reader.sight_version), (1, 0));
        assert_eq!(t.personal_map(|_| true).obstacles, t.obstacles);
    }

    #[test]
    fn an_unresolved_replacement_is_retried_without_revealing_other_features() {
        let mut t = floor();
        t.add_excavation(Excavation::new(ExcavationKind::Trench, vec![V2::new(20.0, 5.0), V2::new(25.0, 5.0)], 1.0, 0.3, 0.0, false, 0.0));
        t.alter_excavation(0, |e| e.depth_m = 0.5);
        t.add_wall(partition(20.0));
        let partial = t.personal_map(|i| i > 0);
        assert!(partial.excavations.is_empty());
        assert_eq!(partial.walls, t.walls);
        assert_eq!(t.personal_map(|_| true).excavations, t.excavations);
        t.remove_excavation(0);
        assert!(t.personal_map(|_| true).excavations.is_empty());
    }
}
