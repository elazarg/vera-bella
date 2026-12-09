//! Walls as obstacles to movement (docs/09 WP 3.2), on maps with `TerrainRules::walls_block`
//! (off by default: every path here is skipped and men walk through walls as before).
//!
//! A man on his way to a point walks it straight if no wall is in the way; otherwise he follows
//! the cheapest route of `rb_core::nav` (to a gap, or over the wall where climbing is cheaper),
//! replanned when his destination moves, the map changes, or every `REPLAN_S`. On a wall's
//! footprint he goes no faster than `Terrain::climb_cap` (the climbing time), and he cannot step
//! onto a wall that cannot be climbed. This is the body finding its way round what is in front
//! of it; controllers keep choosing destinations as before and need not know about walls.
use super::Sim;
use rb_core::nav::NavGraph;
use rb_core::terrain::Terrain;
use rb_core::{Time, V2};

/// A route is replanned at least this often, s (he may have been held up or turned aside).
const REPLAN_S: f64 = 2.0;
/// A destination that moved more than this replans the route, m.
const REPLAN_MOVE_M: f64 = 1.0;
/// A waypoint within this distance is reached, m (over a step at a rush, 0.42 m).
const WAYPOINT_M: f64 = 0.5;
/// Speed of a man who finds himself on a wall he could not climb (placed there): he gets off.
const OFF_WALL_MPS: f64 = 0.3;

#[derive(Clone, Debug)]
struct Route { dest: V2, version: u64, at: Time, wps: Vec<V2> }

/// Route state per person and the route graph of the current map (empty until a man meets a
/// wall on a map where walls block).
#[derive(Clone, Debug, Default)]
pub struct WallNav {
    graph: Option<NavGraph>,
    routes: Vec<Option<Route>>,
}

impl Sim {
    /// Is movement subject to walls on this map?
    pub(super) fn walls_block(&self) -> bool { self.w.terrain.rules.walls_block && !self.w.terrain.walls.is_empty() }

    /// The point man `i` at `pos` steers for on his way to `dest`: `dest`, or the next waypoint
    /// of his route round or over the walls.
    pub(super) fn wall_waypoint(&mut self, i: usize, pos: V2, dest: V2) -> V2 {
        let (t, now) = (&self.w.terrain, self.w.t);
        let nav = &mut self.walls;
        if nav.graph.as_ref().is_none_or(|g| !g.current(t)) {
            nav.graph = Some(NavGraph::new(t));
            nav.routes.iter_mut().for_each(|r| *r = None);
        }
        if nav.routes.len() <= i { nav.routes.resize(i + 1, None); }
        let stale = match &nav.routes[i] {
            None => true,
            Some(r) => r.dest.dist(dest) > REPLAN_MOVE_M || r.version != t.version || now - r.at >= REPLAN_S,
        };
        if stale {
            let g = nav.graph.as_mut().unwrap();
            let wps = g.route(t, pos, dest).map_or_else(|| vec![dest], |r| r.0);
            nav.routes[i] = Some(Route { dest, version: t.version, at: now, wps });
        }
        let r = nav.routes[i].as_mut().unwrap();
        while r.wps.len() > 1 && pos.dist(r.wps[0]) < WAYPOINT_M { r.wps.remove(0); }
        r.wps[0]
    }
}

/// The speed limit walls put on a step from `pos` to `next`, m/s (None: no wall there).
pub(super) fn wall_cap(t: &Terrain, pos: V2, next: V2) -> Option<f64> {
    let (a, b) = (t.climb_cap(pos), t.climb_cap(next));
    if a == Some(0.0) { return Some(OFF_WALL_MPS) }
    if b == Some(0.0) { return Some(0.0) }
    [a, b].into_iter().flatten().reduce(f64::min)
}
