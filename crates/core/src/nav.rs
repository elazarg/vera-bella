//! Routes on foot round and over walls (docs/09 WP 3.2, docs/36), for maps with
//! `TerrainRules::walls_block`.
//!
//! A wall is a rectangle on the ground, its footprint (`Wall::on_foot`: the segment, the
//! thickness plus `FOOT_MARGIN_M` either side, square ends). A wall a man can climb is crossed
//! where a route crosses its line, at the cost of climbing it. A wall he cannot climb is an
//! obstacle with area: no leg of a route may enter its footprint (`leg_blocked`), so a thick
//! wall met end-on, the corners of a closed outline and the junctions of walls are honoured,
//! and a man following a leg does not snag on a corner.
//!
//! The graph's nodes stand just clear of the corners of every wall's footprint (on both sides
//! of each end): an end is a gap (gates and ports are cut by splitting walls) or the end of a
//! wall one can walk round. An edge is the straight line between two points; its cost is its
//! length plus `CLIMB_COST_M_PER_S` for each second of climbing over the walls it crosses
//! (infinite if it enters the footprint of a wall that cannot be climbed). A* from the man to
//! his destination over these nodes (a visibility graph) gives the cheapest mix of walking to a
//! gap and climbing. Edge costs are computed when first needed and kept while the map is
//! unchanged (`Terrain::version`).
use crate::geom::{seg_intersect, V2};
use crate::terrain::{Terrain, Wall, FOOT_MARGIN_M};

/// Metres of walking one second of climbing is worth to a man choosing between a gap and the
/// wall in front of him: twice his walking pace, for the effort and for being stuck on top of a
/// bank in view (grade T, tuned by feel on bocage: a hedge on a bank, ~18 s to cross, sends a
/// man to a gap within ~55 m).
pub const CLIMB_COST_M_PER_S: f64 = 3.0;
/// Node clearance beyond a wall's footprint, m.
const NODE_OUT_M: f64 = 0.25;
/// Node offset past the end of a wall, m (inside a gap: ports are 1.2 m, so under half of that).
const NODE_ALONG_M: f64 = 0.3;

/// The parameter interval [t0, t1] of the segment p→q inside the rectangle of wall `w` with
/// half width `half` (along the segment only, square ends), or None. With `half` the wall's
/// half thickness plus half a hull's width it is the test for a vehicle's leg (docs/36 §8).
pub fn rect_span(w: &Wall, p: V2, q: V2, half: f64) -> Option<(f64, f64)> {
    let d = w.b - w.a;
    let len = d.len();
    if len < 1e-6 { return None }
    let u = d * (1.0 / len);
    let n = u.perp();
    let (ps, pd) = ((p - w.a).dot(u), (p - w.a).dot(n));
    let (vs, vd) = ((q - p).dot(u), (q - p).dot(n));
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (x0, v, lo, hi) in [(ps, vs, 0.0, len), (pd, vd, -half, half)] {
        if v.abs() < 1e-12 {
            if x0 <= lo || x0 >= hi { return None }
        } else {
            let (a, b) = ((lo - x0) / v, (hi - x0) / v);
            let (a, b) = if a < b { (a, b) } else { (b, a) };
            t0 = t0.max(a);
            t1 = t1.min(b);
            if t0 >= t1 { return None }
        }
    }
    Some((t0, t1))
}

/// Does the leg p→q enter the footprint of wall `w`, which he cannot climb? A leg that starts
/// in the margin beside it (he walks along it, or away) is blocked only if it reaches its
/// thickness; one that starts in its thickness (placed there) is not: he gets off.
fn enters(w: &Wall, p: V2, q: V2) -> bool {
    let Some((t0, _)) = rect_span(w, p, q, w.foot_half_m()) else { return false };
    if t0 > 1e-9 { return true }
    let core = 0.5 * w.thickness_m;
    match rect_span(w, p, q, core) {
        None => false,
        Some((c0, _)) => c0 > 1e-9,
    }
}

/// Does the straight walk p→q enter the footprint of a wall that cannot be climbed?
pub fn leg_blocked(t: &Terrain, p: V2, q: V2) -> bool {
    let r = t.max_wall_half_thickness() + FOOT_MARGIN_M;
    t.any_wall_near_segment(p, q, r, |_, w| w.climb_s().is_none() && enters(w, p, q))
}

/// Cost of the straight walk a→b: length plus the climbing it needs (infinite if it enters the
/// footprint of a wall that cannot be climbed).
pub fn walk_cost(t: &Terrain, a: V2, b: V2) -> f64 {
    // (blocked first: then the climbing does not matter)
    if t.has_unclimbable() && leg_blocked(t, a, b) { return f64::INFINITY }
    let mut climb = 0.0;
    t.for_walls_crossing(a, b, |_, w| {
        if let Some(s) = w.climb_s() { if seg_intersect(a, b, w.a, w.b).is_some() { climb += s; } }
    });
    a.dist(b) + CLIMB_COST_M_PER_S * climb
}

/// Does the straight walk a→b cross any wall?
pub fn crosses_wall(t: &Terrain, a: V2, b: V2) -> bool {
    t.any_wall_crossing(a, b, |_, w| seg_intersect(a, b, w.a, w.b).is_some())
}

/// The nearest point to `p` outside the footprint of every wall that cannot be climbed, if `p`
/// is in one (a destination in a rock or a house): out across the nearer face, or past the
/// nearer end, whichever is shorter, `NODE_OUT_M` clear. None if `p` is in none.
pub fn outside(t: &Terrain, p: V2) -> Option<V2> {
    let r = t.max_wall_half_thickness() + FOOT_MARGIN_M;
    let mut q = p;
    let mut moved = false;
    for _ in 0..4 {
        let mut hit: Option<Wall> = None;
        t.for_walls_near(q, r, |_, w| { if hit.is_none() && w.climb_s().is_none() && w.on_foot(q) { hit = Some(w.clone()); } });
        let Some(w) = hit else { break };
        let len = w.a.dist(w.b);
        let u = (w.b - w.a) * (1.0 / len);
        let n = u.perp();
        let (s, d) = ((q - w.a).dot(u), (q - w.a).dot(n));
        let h = w.foot_half_m() + NODE_OUT_M;
        let opts = [(h - d.abs(), q + n * ((if d >= 0.0 { 1.0 } else { -1.0 }) * h - d)), (s + NODE_ALONG_M, q - u * (s + NODE_ALONG_M)), (len - s + NODE_ALONG_M, q + u * (len - s + NODE_ALONG_M))];
        let best = opts.iter().filter(|o| t.contains(o.1)).fold(None::<(f64, V2)>, |b, o| if b.is_none_or(|b| o.0 < b.0) { Some(*o) } else { b });
        let Some((_, nq)) = best else { break };
        q = nq;
        moved = true;
    }
    moved.then_some(q)
}

/// The route graph of one version of a map.
#[derive(Clone, Debug)]
pub struct NavGraph {
    version: u64,
    /// The wall index it was built under (`Terrain::walls_gen`; 0: none).
    walls_gen: u64,
    n_walls: usize,
    nodes: Vec<V2>,
    /// Edge costs between nodes, row-major; NaN: not computed yet.
    memo: Vec<f32>,
}

impl NavGraph {
    pub fn new(t: &Terrain) -> NavGraph {
        let mut nodes: Vec<V2> = Vec::new();
        for w in &t.walls {
            let len = w.a.dist(w.b);
            if len < 1e-6 { continue }
            let u = (w.b - w.a) * (1.0 / len);
            let off = u.perp() * (w.foot_half_m() + NODE_OUT_M);
            for (end, out) in [(w.a, u * -NODE_ALONG_M), (w.b, u * NODE_ALONG_M)] {
                for side in [off, off * -1.0] {
                    let p = end + out + side;
                    if !t.contains(p) || t.climb_cap(p, None) == Some(0.0) { continue }
                    if nodes.iter().any(|q| q.dist(p) < 0.3) { continue }
                    nodes.push(p);
                }
            }
        }
        let n = nodes.len();
        NavGraph { version: t.version, walls_gen: t.walls_gen(), n_walls: t.walls.len(), nodes, memo: vec![f32::NAN; n * n] }
    }
    /// Is this the graph of the map as it is now? The graph and its edge costs depend on the
    /// walls alone: a map changed elsewhere (a trench dug, wire laid) keeps it. Before, every
    /// change rebuilt it, and on a town of 7,063 building walls with pioneers digging the
    /// rebuild (its n x n memo filled anew) ran every tick (Montcornet 1940, docs/67 §67.14).
    pub fn current(&self, t: &Terrain) -> bool {
        (self.version == t.version || (self.walls_gen != 0 && self.walls_gen == t.walls_gen())) && self.n_walls == t.walls.len()
    }
    pub fn nodes(&self) -> &[V2] { &self.nodes }

    fn edge(&mut self, t: &Terrain, i: usize, j: usize) -> f64 {
        let n = self.nodes.len();
        let m = self.memo[i * n + j];
        if !m.is_nan() { return m as f64 }
        let c = walk_cost(t, self.nodes[i], self.nodes[j]);
        self.memo[i * n + j] = c as f32;
        self.memo[j * n + i] = c as f32;
        c
    }

    /// The cheapest route from `from` to `to`: its waypoints after `from`, ending with `to`, and
    /// its cost. `[to]` when the straight walk is the cheapest; None when no route exists.
    pub fn route(&mut self, t: &Terrain, from: V2, to: V2) -> Option<(Vec<V2>, f64)> {
        let (wps, cost, reached) = self.route_near(t, from, to);
        reached.then_some((wps, cost))
    }

    /// As `route`, and when `to` cannot be reached (inside a closed outline, beyond walls he
    /// cannot climb with no way round on the map), the route to the reachable node nearest it
    /// (empty if none is nearer than `from`) with `false`.
    pub fn route_near(&mut self, t: &Terrain, from: V2, to: V2) -> (Vec<V2>, f64, bool) {
        let direct = walk_cost(t, from, to);
        if direct == from.dist(to) { return (vec![to], direct, true) }
        let n = self.nodes.len();
        // A* over nodes 0..n, with the goal as node n; heuristic: straight distance (admissible).
        // The walk from `from` to a node is costed only when it could matter: when the least
        // it could cost (its length, so g + h at least `lb`) does not exceed the best open node's
        // g + h; the walk from a node to `to` when the node is taken. The same nodes are taken
        // in the same order, ties included, as when every one was costed first (a town of
        // thousands of walls: 2 n long walks a route, docs/67 §67.14).
        let mut g = vec![f64::INFINITY; n + 1];
        let mut prev = vec![usize::MAX; n + 1];
        let mut done = vec![false; n + 1];
        g[n] = direct;
        let mut lb: Vec<(f64, usize)> = self.nodes.iter().enumerate().map(|(i, &p)| (from.dist(p) + p.dist(to), i)).collect();
        lb.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut next_lb = 0;
        loop {
            // the open node with the least g + h (linear scan)
            let pick = |g: &[f64], done: &[bool]| {
                let mut best = (f64::INFINITY, usize::MAX);
                for k in 0..=n {
                    if done[k] || !g[k].is_finite() { continue }
                    let f = g[k] + if k == n { 0.0 } else { self.nodes[k].dist(to) };
                    if f < best.0 { best = (f, k); }
                }
                best
            };
            let mut best = pick(&g, &done);
            // the walks from `from` that could give a node as good: costed now. A walk is never
            // shorter than its length; a node reached from `from` keeps the direct walk unless
            // a route through another node was strictly cheaper (as when the walk came first).
            if next_lb < lb.len() && lb[next_lb].0 <= best.0 {
                while next_lb < lb.len() && lb[next_lb].0 <= best.0 {
                    let i = lb[next_lb].1;
                    next_lb += 1;
                    let c = walk_cost(t, from, self.nodes[i]);
                    if c.is_finite() && c <= g[i] { g[i] = c; prev[i] = usize::MAX; }
                }
                best = pick(&g, &done);
            }
            let k = best.1;
            if k == usize::MAX {
                // Unreachable: the reached node nearest the goal, if nearer than where he is.
                let mut near = (from.dist(to), usize::MAX);
                for j in 0..n { if done[j] && self.nodes[j].dist(to) < near.0 { near = (self.nodes[j].dist(to), j); } }
                let mut wps = vec![];
                let mut j = near.1;
                while j != usize::MAX { wps.push(self.nodes[j]); j = prev[j]; }
                wps.reverse();
                let c = if near.1 == usize::MAX { 0.0 } else { g[near.1] };
                return (wps, c, false)
            }
            if k == n { break }
            done[k] = true;
            let goal_cost = walk_cost(t, self.nodes[k], to);
            if goal_cost.is_finite() && g[k] + goal_cost < g[n] { g[n] = g[k] + goal_cost; prev[n] = k; }
            // An edge is costed only if it could matter: a walk is never shorter than its length,
            // so one that could not beat the node's g, or would put it beyond the best route to
            // the goal known, is skipped (1e-6 of slack for the memo's f32).
            let pk = self.nodes[k];
            for j in 0..n {
                if done[j] { continue }
                let low = g[k] + pk.dist(self.nodes[j]) * (1.0 - 1e-6);
                if low >= g[j] || low + self.nodes[j].dist(to) > g[n] * (1.0 + 1e-9) { continue }
                let c = g[k] + self.edge(t, k, j);
                if c < g[j] { g[j] = c; prev[j] = k; }
            }
        }
        let mut wps = vec![to];
        let mut k = prev[n];
        while k != usize::MAX { wps.push(self.nodes[k]); k = prev[k]; }
        wps.reverse();
        (wps, g[n], true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{Material, Wall};

    fn field() -> Terrain { Terrain::flat(200.0, 200.0, 4.0) }

    #[test]
    fn a_man_goes_through_the_gap_in_a_wall_he_cannot_climb() {
        let mut t = field();
        t.walls.push(Wall { a: V2::new(0.0, 100.0), b: V2::new(200.0, 100.0), height_m: 3.0, thickness_m: 0.5, material: Material::Stone });
        t.cut_gaps(Material::Stone, &[V2::new(150.0, 100.0)], 2.0);
        let mut g = NavGraph::new(&t);
        let (wps, cost) = g.route(&t, V2::new(50.0, 80.0), V2::new(50.0, 120.0)).unwrap();
        assert!(wps.iter().any(|p| (p.x - 150.0).abs() < 1.5), "{wps:?}");
        assert!(cost > 200.0 && cost.is_finite());
        // every leg is free of the wall
        let mut at = V2::new(50.0, 80.0);
        for &p in &wps { assert!(!crosses_wall(&t, at, p), "{at:?} -> {p:?}"); at = p; }
    }

    #[test]
    fn a_low_wall_is_climbed_and_a_hedge_on_a_bank_sends_him_to_a_near_gap() {
        let mut t = field();
        t.walls.push(Wall { a: V2::new(0.0, 100.0), b: V2::new(200.0, 100.0), height_m: 0.8, thickness_m: 0.5, material: Material::Stone });
        t.cut_gaps(Material::Stone, &[V2::new(150.0, 100.0)], 2.0);
        let mut g = NavGraph::new(&t);
        let (wps, _) = g.route(&t, V2::new(50.0, 80.0), V2::new(50.0, 120.0)).unwrap();
        assert_eq!(wps.len(), 1, "climbs: {wps:?}");
        let mut t = field();
        for (h, th, m) in [(1.0, 1.8, Material::Earth), (2.8, 1.5, Material::Hedge)] {
            t.walls.push(Wall { a: V2::new(0.0, 100.0), b: V2::new(200.0, 100.0), height_m: h, thickness_m: th, material: m });
        }
        t.cut_gaps(Material::Hedge, &[V2::new(80.0, 100.0)], 1.2); // a port 30 m along
        t.index_walls();
        let mut g = NavGraph::new(&t);
        let (wps, _) = g.route(&t, V2::new(50.0, 80.0), V2::new(50.0, 120.0)).unwrap();
        assert!(wps.iter().any(|p| (p.x - 80.0).abs() < 1.0), "through the port: {wps:?}");
        let (wps, _) = g.route(&t, V2::new(170.0, 80.0), V2::new(170.0, 120.0)).unwrap();
        assert_eq!(wps.len(), 1, "90 m from the port: over the hedge: {wps:?}");
    }

    /// Every leg of the route from `a` stays out of the footprint of every wall he cannot climb.
    fn legs_clear(t: &Terrain, a: V2, wps: &[V2]) {
        let mut at = a;
        for &p in wps { assert!(!leg_blocked(t, at, p), "{at:?} -> {p:?} enters a wall: {wps:?}"); at = p; }
    }

    #[test]
    fn a_thick_wall_met_end_on_and_a_closed_outline_are_walked_round() {
        // A rock 3 m thick drawn as a segment along the way (docs/29 §6): the straight walk
        // crosses no wall line but runs into its footprint.
        let mut t = field();
        t.walls.push(Wall { a: V2::new(100.0, 92.0), b: V2::new(100.0, 108.0), height_m: 2.5, thickness_m: 3.0, material: Material::Stone });
        t.index_walls();
        let (a, b) = (V2::new(100.5, 80.0), V2::new(100.5, 120.0));
        assert!(!crosses_wall(&t, a, b) && leg_blocked(&t, a, b));
        let mut g = NavGraph::new(&t);
        let (wps, cost) = g.route(&t, a, b).unwrap();
        assert!(wps.len() >= 2 && cost < 50.0, "{wps:?} {cost}");
        legs_clear(&t, a, &wps);
        // A house, four walls meeting at the corners.
        let mut t = field();
        let c = [(94.0, 96.0), (106.0, 96.0), (106.0, 104.0), (94.0, 104.0)];
        for k in 0..4 {
            let (p, q) = (c[k], c[(k + 1) % 4]);
            t.walls.push(Wall { a: V2::new(p.0, p.1), b: V2::new(q.0, q.1), height_m: 6.0, thickness_m: 0.6, material: Material::Stone });
        }
        t.index_walls();
        let mut g = NavGraph::new(&t);
        for x in [95.0, 100.0, 105.5] {
            let (a, b) = (V2::new(x, 80.0), V2::new(x, 120.0));
            let (wps, cost) = g.route(&t, a, b).unwrap();
            assert!(cost < 60.0, "{wps:?} {cost}");
            legs_clear(&t, a, &wps);
        }
        // A destination inside the house is taken out of it.
        let p = outside(&t, V2::new(100.0, 95.9)).unwrap();
        assert!(t.climb_cap(p, None).is_none() && p.y < 96.0, "{p:?}");
    }
}
