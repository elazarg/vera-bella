//! Walls as obstacles to movement (docs/09 WP 3.2), on maps with `TerrainRules::walls_block`
//! (off by default: every path here is skipped and men walk through walls as before).
//!
//! A man on his way to a point walks it straight if no wall is in the way; otherwise he follows
//! the cheapest route of `rb_core::nav` (to a gap, or over the wall where climbing is cheaper),
//! replanned when his destination moves, the walls change (not the rest of the map: a trench
//! dug elsewhere changes no route; docs/67 §67.14), or every `REPLAN_S`. A destination
//! just beyond a wall (within `NEAR_M`) that would take more than `SHORT_M` of extra going to
//! reach he takes to mean "at the wall": he stops on his own side of it (a formation slot that
//! falls across a hedge, a cover spot on the far side of a bank with no gap near). A runner
//! carrying a message never stops short: he must reach his man. On a wall's
//! footprint he goes no faster than `Terrain::climb_cap` (the climbing time) when heading into
//! it, and he cannot step onto a wall that cannot be climbed. This is the body finding its way round what is in front
//! of it; controllers keep choosing destinations as before and need not know about walls.
//!
//! On a map with walls a man cannot climb (docs/36): a destination inside such a wall's
//! footprint (a formation place that falls on a rock or in a house) is taken to mean the nearest
//! point outside it, where he stops; while he follows a route he goes straight for the waypoint
//! after the next as soon as the way to it is clear (no wall crossed, no footprint entered), and
//! he replans at once when the leg in front of him is blocked (pushed off his line by a comrade,
//! a vehicle, or his own overshoot at a corner).
use super::Sim;
use rb_core::geom::{point_segment, seg_intersect};
use rb_core::nav::{crosses_wall, leg_blocked, outside, walk_cost, NavGraph};
use rb_core::terrain::Terrain;
use rb_core::{Time, V2};

/// A route is replanned at least this often, s (he may have been held up or turned aside).
const REPLAN_S: f64 = 2.0;
/// A route whose next leg is blocked is replanned, but not more often than this, s.
const REPLAN_BLOCKED_S: f64 = 0.5;
/// A destination that moved more than this replans the route, m.
const REPLAN_MOVE_M: f64 = 1.0;
/// A waypoint within this distance is reached, m (over a step at a rush, 0.42 m).
const WAYPOINT_M: f64 = 0.5;
/// Speed of a man who finds himself on a wall he could not climb (placed there): he gets off.
const OFF_WALL_MPS: f64 = 0.3;
/// A destination this close beyond a wall may be taken to mean "at the wall", m (grade T).
const NEAR_M: f64 = 5.0;
/// ... when reaching it would cost more than this beyond the straight distance, m of walking
/// (grade T, tuned on hedgerow: a squad advancing astride the flank hedge).
const SHORT_M: f64 = 20.0;
/// Stand-off from the wall line of the near-side spot, beyond the footprint, m.
const NEAR_STANDOFF_M: f64 = 0.3;

#[derive(Clone, Debug)]
struct Route { dest: V2, version: u64, at: Time, wps: Vec<V2>, short: bool }

/// Route state per person and the route graph of the current map (empty until a man meets a
/// wall on a map where walls block).
#[derive(Clone, Debug, Default)]
pub struct WallNav {
    graph: Option<NavGraph>,
    routes: Vec<Option<Route>>,
    /// Are all the map's walls the edges of deep water (rb-core `Material::Water`, K6), at the
    /// terrain version given? Then a man whose straight walk meets none walks it (no route).
    water_only: Option<(u64, bool)>,
}

impl Sim {
    /// Is movement subject to walls on this map?
    pub(super) fn walls_block(&self) -> bool { self.w.terrain.rules.walls_block && !self.w.terrain.walls.is_empty() }

    /// The point man `i` at `pos` steers for on his way to `dest`: `dest`, or the next waypoint
    /// of his route round or over the walls; None when he has stopped short at a wall.
    pub(super) fn wall_waypoint(&mut self, i: usize, pos: V2, dest: V2) -> Option<V2> {
        let (t, now) = (&self.w.terrain, self.w.t);
        let may_stop_short = self.w.persons[i].carrying.is_none();
        let solid = t.has_unclimbable();
        let nav = &mut self.walls;
        // A map whose only walls are deep water's edges (docs/11 §2.6): far from the water a man
        // walks straight, as on a map with no walls (no route graph over the whole map).
        // (keyed by the walls' index, `walls_gen`: a trench dug does not change it)
        let wv = if t.walls_gen() != 0 { t.walls_gen() } else { t.version };
        if nav.water_only.is_none_or(|(v, _)| v != wv) {
            nav.water_only = Some((wv, t.walls.iter().all(|w| w.material == rb_core::terrain::Material::Water)));
        }
        if nav.water_only.is_some_and(|(_, w)| w) && !crosses_wall(t, pos, dest) && !leg_blocked(t, pos, dest) {
            if let Some(r) = nav.routes.get_mut(i) { *r = None; }
            return Some(dest)
        }
        if nav.graph.as_ref().is_none_or(|g| !g.current(t)) {
            nav.graph = Some(NavGraph::new(t));
            nav.routes.iter_mut().for_each(|r| *r = None);
        }
        if nav.routes.len() <= i { nav.routes.resize(i + 1, None); }
        let mut stale = match &nav.routes[i] {
            None => true,
            Some(r) => r.dest.dist(dest) > REPLAN_MOVE_M || r.version != wv || now - r.at >= REPLAN_S || (r.short && !may_stop_short),
        };
        // The leg in front of him blocked by a wall he cannot climb: replan now.
        if !stale && solid {
            let r = nav.routes[i].as_ref().unwrap();
            if now - r.at >= REPLAN_BLOCKED_S && pos.dist(r.wps[0]) >= WAYPOINT_M && leg_blocked(t, pos, r.wps[0]) { stale = true; }
        }
        if stale {
            // A destination inside a wall he cannot climb: the nearest point outside it.
            let inner = if solid { outside(t, dest) } else { None };
            let goal = inner.unwrap_or(dest);
            let g = nav.graph.as_mut().unwrap();
            // With walls he cannot climb, a place he cannot reach is approached as near as he can.
            let (route, nearest) = if solid {
                let (wps, c, reached) = g.route_near(t, pos, goal);
                if reached { (Some((wps, c)), None) } else { (None, Some(wps)) }
            } else { (g.route(t, pos, goal), None) };
            let extra = route.as_ref().map_or(f64::INFINITY, |r| r.1 - pos.dist(goal));
            let near = if may_stop_short && extra > SHORT_M { near_side(t, pos, dest, rb_doctrine::cavalry::switch_on(&rb_doctrine::I10_WALL_PLACE)) } else { None };
            let (wps, short) = match (near, route, nearest) {
                (Some(p), _, _) => (vec![p], true),
                (None, Some(r), _) => (r.0, inner.is_some()),
                (None, None, Some(w)) if !w.is_empty() => (w, true),
                (None, None, Some(_)) => (vec![pos], true),
                (None, None, None) => (vec![goal], false),
            };
            nav.routes[i] = Some(Route { dest, version: wv, at: now, wps, short });
        }
        let r = nav.routes[i].as_mut().unwrap();
        // (with walls he cannot climb, only if the way on from here is clear: not round a corner)
        while r.wps.len() > 1 && pos.dist(r.wps[0]) < WAYPOINT_M && !(solid && leg_blocked(t, pos, r.wps[1])) { r.wps.remove(0); }
        // Straight for the next waypoint but one when the way to it is clear.
        if solid {
            while r.wps.len() > 1 && walk_cost(t, pos, r.wps[1]) <= pos.dist(r.wps[1]) { r.wps.remove(0); }
        }
        if r.short && pos.dist(r.wps[0]) < WAYPOINT_M { return None }
        Some(r.wps[0])
    }
}

/// The spot on `pos`'s side of the wall just short of `dest`: `dest` reflected back across the
/// line of the wall nearest `dest` that the straight walk crosses, at least clear of its
/// footprint. None if `dest` is not within `NEAR_M` of such a wall, or the spot is itself across
/// a wall.
///
/// With `I10_WALL_PLACE` on (docs/36 §15, docs/31 §14), a wall no man can climb (`Wall::climb_s`
/// none: the edge of deep water, a building's wall, a stone wall above reach) is not one to stop
/// at: "at the wall" is a place along something he could cross and chooses not to (a slot across
/// a hedge, a field wall); a wall nobody crosses divides two places, and a point beyond it is a
/// place on the other side, reached by the way round (a bridge, a gap, a door), as his leader
/// reached it. Before it, a half-squad rushing to a point a few metres beyond such a wall stopped
/// on the near side at every rush and lay there (Bénouville seed 1: 2 and 3 Sections for ten
/// minutes; drill-kit-ground: a file stopped on the near bank of the canal, K7; a scout stopped
/// inside the store whose north wall his place lay beyond, K7).
fn near_side(t: &Terrain, pos: V2, dest: V2, places: bool) -> Option<V2> {
    let mut best: Option<(f64, V2)> = None;
    t.for_walls_crossing(pos, dest, |_, w| {
        if (places && w.climb_s().is_none()) || seg_intersect(pos, dest, w.a, w.b).is_none() { return }
        let (d, _) = point_segment(dest, w.a, w.b);
        if d > NEAR_M || best.is_some_and(|(bd, _)| bd <= d) { return }
        let n = (w.b - w.a).norm().perp();
        let (sd, sp) = ((dest - w.a).dot(n), (pos - w.a).dot(n));
        if sp == 0.0 { return }
        let off = sd.abs().max(w.foot_half_m() + NEAR_STANDOFF_M);
        best = Some((d, dest - n * sd + n * (sp.signum() * off)));
    });
    let (_, p) = best?;
    (t.contains(p) && !crosses_wall(t, pos, p)).then_some(p)
}

/// The speed limit walls put on a step heading `dir` from `pos` to `next`, m/s (None: no wall
/// holds him).
pub(super) fn wall_cap(t: &Terrain, pos: V2, next: V2, dir: V2) -> Option<f64> {
    let (a, b) = (t.climb_cap(pos, Some(dir)), t.climb_cap(next, Some(dir)));
    if a == Some(0.0) { return Some(OFF_WALL_MPS) }
    if b == Some(0.0) { return Some(0.0) }
    [a, b].into_iter().flatten().reduce(f64::min)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::terrain::{Material, Wall};

    /// A place just beyond a wall he could climb, a long way round, is "at the wall" (a slot
    /// across a hedge); just beyond a wall nobody crosses (deep water's edge, a high stone wall,
    /// a building's wall) it is a place on the other side, with `I10_WALL_PLACE` (docs/31 §14.1).
    /// Without the switch every one of them was "at the wall".
    #[test]
    fn a_man_stops_short_at_a_wall_he_could_cross_not_at_one_nobody_crosses() {
        let (pos, dest) = (V2::new(50.0, 90.0), V2::new(50.0, 103.0));
        for (m, h, th, stops) in [(Material::Hedge, 1.8, 1.5, true), (Material::Stone, 1.0, 0.6, true), (Material::Stone, 3.0, 1.0, false), (Material::Water, 0.0, 0.3, false)] {
            let mut t = Terrain::flat(200.0, 200.0, 4.0);
            t.walls.push(Wall { a: V2::new(0.0, 100.0), b: V2::new(200.0, 100.0), height_m: h, thickness_m: th, material: m });
            t.index_walls();
            assert_eq!(near_side(&t, pos, dest, true).is_some(), stops, "{m:?} {h} m");
            assert!(near_side(&t, pos, dest, false).is_some(), "switch off: {m:?} {h} m is at the wall");
        }
    }
}
