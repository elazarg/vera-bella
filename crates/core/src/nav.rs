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
//! unchanged (`Terrain::walls_gen`).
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

/// Do unclimbable walls form a closed boundary between these points?
/// A gap, even a narrow one, or an inconclusive search leaves the decision
/// to ordinary route finding. Use the observer's map, including any breaches.
///
/// Along a walk between wall ends, count crossings of both eastward rays
/// (from the person and from the proposed spot), modulo two. Two walks to
/// the same end with different counts form a closed walk separating the
/// points, by the even-odd rule. An open wall cannot close such a walk.
pub(crate) fn sealed_apart(t: &Terrain, from: V2, to: V2) -> bool {
    if !t.rules.walls_block || !t.has_unclimbable() { return false }
    fn crosses(w: &Wall, p: V2) -> bool {
        let (a, b) = if w.a.y < w.b.y { (w.a, w.b) } else { (w.b, w.a) };
        a.y <= p.y && p.y < b.y && (b - a).cross(p - a) > 0.0
    }
    // A separating boundary has to cross the direct leg. Follow exact
    // shared ends from such crossings, bounding the work on long river
    // banks or street networks. Only completed loops can rule out a spot.
    const MAX_ENDS: usize = 64;
    let mut ends: Vec<(V2, bool)> = Vec::new();
    t.any_wall_crossing(from, to, |_, first| {
        if first.climb_s().is_some() || seg_intersect(from, to, first.a, first.b).is_none()
            || ends.len() >= MAX_ENDS || ends.iter().any(|e| e.0 == first.a) { return false }
        let mut head = ends.len();
        ends.push((first.a, false));
        while head < ends.len() {
            let (at, odd) = ends[head];
            head += 1;
            let mut closed = false;
            t.for_walls_near(at, 0.0, |_, w| {
                let next = if w.a == at { w.b } else if w.b == at { w.a } else { return };
                // A person placed in a wall can step off it (enters).
                // A goal on a wall can be projected outside (outside).
                if w.climb_s().is_some() || at.dist(next) < 1e-6
                    || crate::geom::point_segment(from, w.a, w.b).0 <= 0.5 * w.thickness_m
                    || crate::geom::point_segment(to, w.a, w.b).0 <= w.foot_half_m() { return }
                let parity = odd ^ crosses(w, from) ^ crosses(w, to);
                if let Some(&(_, seen)) = ends.iter().find(|e| e.0 == next) {
                    closed |= seen != parity;
                } else if ends.len() < MAX_ENDS {
                    ends.push((next, parity));
                }
            });
            if closed { return true }
        }
        false
    })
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
    /// Only expanded nodes need a row. Each edge lives in the row of the
    /// first end we expanded. NaN means neither end has costed it yet.
    memo: Vec<Vec<f32>>,
    /// Neighbours of corners in small enclosures, on demand.
    neighbours: Vec<Option<Vec<usize>>>,
    /// Exact repeat requests from a stationary walker with nowhere closer to go.
    stalled: Vec<(V2, V2)>,
}

/// A partial result of exploring the destination's connected component.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fallback {
    Unknown, // a path to the destination may still exist
    Start,   // unreachable, and no reachable corner could be nearer
    Corner(usize), // unreachable, but this corner may be reachable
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
                    if nodes.iter().any(|q| q.dist_lt(p, 0.3)) { continue }
                    nodes.push(p);
                }
            }
        }
        let n = nodes.len();
        NavGraph { version: t.version, walls_gen: t.walls_gen(), n_walls: t.walls.len(), nodes, memo: vec![Vec::new(); n], neighbours: vec![None; n], stalled: Vec::new() }
    }
    /// Is this the graph of the map as it is now? The graph and its edge costs depend on the
    /// walls alone: a map changed elsewhere (a trench dug, wire laid) keeps it. Before, every
    /// change rebuilt it, and on a town of 7,063 building walls with pioneers digging the
    /// rebuild (its n x n memo filled anew) ran every tick (Montcornet 1940, docs/67 §67.14).
    pub fn current(&self, t: &Terrain) -> bool {
        self.n_walls == t.walls.len() && self.walls_gen == t.walls_gen()
            && (self.walls_gen != 0 || self.version == t.version)
    }
    pub fn nodes(&self) -> &[V2] { &self.nodes }

    fn edge(&mut self, t: &Terrain, i: usize, j: usize) -> f64 {
        let m = self.memo[i][j];
        if !m.is_nan() { return m as f64 }
        // A previous expansion in the other direction may already know it.
        if let Some(&m) = self.memo[j].get(i) {
            if !m.is_nan() { return m as f64 }
        }
        let c = walk_cost(t, self.nodes[i], self.nodes[j]);
        self.memo[i][j] = c as f32;
        c
    }

    /// Try to prove that the goal is in a small, disconnected enclosure. Flood
    /// backwards from it over every possible incoming walk. An edge between
    /// corners can be memoized from either end, so exclude it only if blocked
    /// in both directions. The walks from the start and to the goal are directed.
    /// Climbing is possible wherever no unscalable wall intervenes.
    ///
    /// After proving the goal unreachable, try the remaining corners in order
    /// of distance to it. A second house can contain the nearest one. Return
    /// the first candidate we cannot rule out, or Start if none is closer.
    /// The budget limits this proof only. Unknown means ordinary A* must continue.
    fn outside_pocket(&mut self, t: &Terrain, from: V2, to: V2) -> Fallback {
        const MAX_CORNERS: usize = 32;
        let mut excluded = vec![false; self.nodes.len()];
        let mut queue = Vec::new();
        for (i, &p) in self.nodes.iter().enumerate() {
            if leg_blocked(t, p, to) { continue }
            if queue.len() == MAX_CORNERS || !leg_blocked(t, from, p) { return Fallback::Unknown }
            excluded[i] = true;
            queue.push(i);
        }

        let mut head = 0;
        let mut candidate = Fallback::Unknown;
        loop {
            while head < queue.len() {
                let i = queue[head];
                head += 1;
                let q = self.nodes[i];
                if !leg_blocked(t, from, q) { return candidate }
                if self.neighbours[i].is_none() {
                    let mut adjacent = Vec::new();
                    for (j, &p) in self.nodes.iter().enumerate() {
                        if i == j || (leg_blocked(t, q, p) && leg_blocked(t, p, q)) { continue }
                        if adjacent.len() == MAX_CORNERS { return candidate }
                        adjacent.push(j);
                    }
                    self.neighbours[i] = Some(adjacent);
                }
                for &j in self.neighbours[i].as_ref().unwrap() {
                    if excluded[j] { continue }
                    if queue.len() == MAX_CORNERS { return candidate }
                    excluded[j] = true;
                    queue.push(j);
                }
            }
            // Nothing in the completed flood can be reached. Equal distances
            // favour the start, then the first corner in the original order.
            let mut distance = from.dist(to);
            let mut nearest = None;
            for (i, p) in self.nodes.iter().enumerate() {
                if excluded[i] { continue }
                let d = p.dist(to);
                if d < distance { distance = d; nearest = Some(i); }
            }
            let Some(i) = nearest else { return Fallback::Start };
            candidate = Fallback::Corner(i);
            if queue.len() == MAX_CORNERS { return candidate }
            queue.push(i);
            excluded[i] = true;
        }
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
        if self.stalled.contains(&(from, to)) { return (vec![], 0.0, false) }
        let n = self.nodes.len();
        // A* over corners 0..n with the goal at n. Restrict the work to
        // progressively larger ellipses. No path below the current cost limit
        // can leave its ellipse: a walk costs at least its straight length
        // (allow 1e-6 for rounding edges to f32). A blocked walk has no
        // initial upper bound, so start locally and grow until settled.
        let mut g = vec![f64::INFINITY; n + 1];
        let mut prev = vec![usize::MAX; n + 1];
        let mut done = vec![false; n];
        let mut settled = Vec::new();
        g[n] = direct;
        let h: Vec<_> = self.nodes.iter().map(|p| p.dist(to)).collect();
        let mut order: Vec<_> = self.nodes.iter().enumerate()
            .map(|(i, p)| ((from.dist(*p) + h[i]) * (1.0 - 1e-6), i)).collect();
        order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let mut limit = if n < 256 { direct } else { direct.min(from.dist(to) * 1.25 + 20.0) };
        let mut active = 0;
        let mut nearest = Fallback::Unknown;
        let mut tried = false;

        let relax = |graph: &mut Self, k: usize, j: usize, g: &mut [f64], prev: &mut [usize]| {
            let low = g[k] + graph.nodes[k].dist(graph.nodes[j]) * (1.0 - 1e-6);
            if low >= g[j] || low + h[j] > g[n] * (1.0 + 1e-9) { return }
            let c = g[k] + graph.edge(t, k, j);
            if c < g[j] { g[j] = c; prev[j] = k; }
        };
        loop {
            // Newly admitted corners get all earlier relaxations in their
            // original order, preserving direct walks and equal-cost ties.
            while active < n && order[active].0 <= limit {
                let j = order[active].1;
                active += 1;
                g[j] = walk_cost(t, from, self.nodes[j]);
                for &k in &settled { relax(self, k, j, &mut g, &mut prev); }
            }
            let mut best = (g[n], n);
            for &(_, j) in &order[..active] {
                if done[j] { continue }
                let f = g[j] + h[j];
                if (f, j) < best { best = (f, j); }
            }

            if active < n && best.0 > limit {
                if !tried && !g[n].is_finite() {
                    nearest = self.outside_pocket(t, from, to);
                    tried = true;
                    if nearest == Fallback::Start || matches!(nearest, Fallback::Corner(i) if done[i]) { break }
                }
                limit = (2.0 * limit).max(order[active].0);
                continue
            }
            if !best.0.is_finite() || best.1 == n { break }
            let k = best.1;
            done[k] = true;
            if nearest == Fallback::Corner(k) { break }
            settled.push(k);
            let cost = g[k] + walk_cost(t, self.nodes[k], to);
            if cost < g[n] { g[n] = cost; prev[n] = k; }
            if self.memo[k].is_empty() { self.memo[k].resize(n, f32::NAN); }
            for &(_, j) in &order[..active] {
                if !done[j] { relax(self, k, j, &mut g, &mut prev); }
            }
        }

        let reached = g[n].is_finite();
        let mut end = n;
        if !reached {
            // Nearest settled corner, with ties in original node order.
            let mut distance = from.dist(to);
            for i in 0..n {
                if done[i] && h[i] < distance { end = i; distance = h[i]; }
            }
            if end == n {
                // The simulation asks again every two seconds. Only reuse an
                // empty answer with identical endpoints and unchanged walls.
                if self.stalled.len() == 32 { self.stalled.remove(0); }
                self.stalled.push((from, to));
                return (vec![], 0.0, false)
            }
        }
        let mut wps = vec![];
        let mut k = end;
        while k != usize::MAX {
            wps.push(if k == n { to } else { self.nodes[k] });
            k = prev[k];
        }
        wps.reverse();
        (wps, g[end], reached)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::{Material, Wall};

    fn field() -> Terrain { Terrain::flat(200.0, 200.0, 4.0) }

    fn block(a: V2, b: V2) -> Wall {
        Wall { a, b, height_m: 5.0, thickness_m: 0.6, material: Material::Stone }
    }

    fn house(t: &mut Terrain, left: f64, right: f64) {
        let corners = [(left,70.), (right,70.), (right,90.), (left,90.)].map(|(x,y)| V2::new(x,y));
        for i in 0..4 { t.walls.push(block(corners[i], corners[(i + 1) % 4])); }
    }

    #[test]
    fn a_local_rush_does_not_choose_a_sealed_room() {
        let mut t = field();
        t.rules.walls_block = true;
        house(&mut t, 80., 120.);
        let here = V2::new(100., 98.);
        let threat = V2::new(100., 120.);
        let room = t.cover_near(here, threat, 12.).unwrap();
        assert!(room.y < 90.);
        for index in [false, true] {
            if index { t.index_walls(); }
            assert!(sealed_apart(&t, here, room));
            assert!(sealed_apart(&t, room, here));
            assert!(!sealed_apart(&t, here, V2::new(100., 60.)));
            assert!(!sealed_apart(&t, room, V2::new(90., 75.)));
            assert_eq!(t.cover_from_here(here, threat, 12.), None);
            assert_eq!(t.cover_from_here(here, V2::new(100.,20.), 12.),
                       t.cover_near(here, V2::new(100.,20.), 12.));
        }
        // Still consider a second, reachable wall once the nearest was excluded.
        t.add_wall(block(V2::new(80.,109.), V2::new(120.,109.)));
        assert!(t.cover_from_here(here, threat, 12.).unwrap().y > here.y);
        assert_eq!(t.cover_near(here, threat, 12.), Some(room));
        t.rules.walls_block = false;
        assert_eq!(t.cover_from_here(here, threat, 12.), Some(room));
    }

    #[test]
    fn leaving_a_gap_or_lowering_a_wall_reopens_the_room() {
        let mut t = field();
        t.rules.walls_block = true;
        house(&mut t, 80., 120.);
        t.walls[1] = block(t.walls[1].b,t.walls[1].a);
        t.index_walls();
        let p = V2::new(100., 98.);
        let threat = V2::new(100.,120.);
        let room = t.cover_near(p, threat, 12.).unwrap();
        assert_eq!(t.cover_from_here(p, threat, 12.), None);
        t.alter_wall(0, |w| w.height_m = 1.);
        assert_eq!(t.cover_from_here(p, threat, 12.), Some(room));
        t.alter_wall(0, |w| w.height_m = 5.);
        assert_eq!(t.cover_from_here(p, threat, 12.), None);
        t.remove_wall(0);
        t.add_wall(block(V2::new(80.,70.),V2::new(99.,70.)));
        t.add_wall(block(V2::new(101.,70.),V2::new(120.,70.)));
        assert_eq!(t.cover_from_here(p, threat, 12.), Some(room));
        let mut graph = NavGraph::new(&t);
        assert!(graph.route(&t,p,room).is_some());
    }

    #[test]
    fn rings_with_junctions_and_shared_vertices_use_crossing_parity() {
        let mut t = field();
        t.rules.walls_block = true;
        let a = V2::new(85.,100.);
        let b = V2::new(100.,115.);
        let c = V2::new(115.,100.);
        let d = V2::new(100.,85.);
        let mid = V2::new(100.,100.);
        let above = V2::new(100.,120.);
        let left = V2::new(68.,100.);
        let right = V2::new(132.,100.);
        let walls = [(b,above),(a,b),(b,c),(d,c),(a,d)];
        for order in [walls, [walls[4],walls[2],walls[0],walls[1],walls[3]]] {
            t.walls = order.iter().map(|&(x,y)| block(x,y)).collect();
            t.index_walls();
            assert!(sealed_apart(&t,left,mid));
            assert!(sealed_apart(&t,mid,right));
            assert!(!sealed_apart(&t,left,right));
            assert!(!sealed_apart(&t,V2::new(98.,116.),V2::new(102.,116.)));
        }
    }

    #[test]
    fn a_wall_placement_or_an_incomplete_search_is_not_proof() {
        let mut t = field();
        t.rules.walls_block = true;
        house(&mut t, 80., 120.);
        let goal = V2::new(100., 85.);
        let placed = V2::new(100., 90.1);
        assert!(!leg_blocked(&t, placed, goal));
        assert!(!sealed_apart(&t, placed, goal));
        assert!(!sealed_apart(&t, goal, placed));
        let mid = V2::new(100., 100.);
        let circle = |i: usize| mid + V2::from_angle(std::f64::consts::TAU * (i % 80) as f64 / 80.) * 20.;
        t.walls = (0..80).map(|i| block(circle(i), circle(i + 1))).collect();
        t.index_walls();
        assert!(!sealed_apart(&t, V2::new(60., 100.), mid));
    }

    // An independent shortest-path check: every straight leg is priced in
    // full, including the approaches to both ends. No memo or A* pruning.
    fn reference(g: &NavGraph, t: &Terrain, start: V2, goal: V2) -> (V2, f64, bool) {
        let n = g.nodes.len();
        let mut d: Vec<_> = g.nodes.iter().map(|&p| walk_cost(t, start, p)).collect();
        let mut done = vec![false; n];
        let mut cost = walk_cost(t, start, goal);
        while let Some(i) = (0..n).filter(|&i| !done[i] && d[i].is_finite())
            .min_by(|&i, &j| d[i].total_cmp(&d[j])) {
            done[i] = true;
            let p = g.nodes[i];
            cost = cost.min(d[i] + walk_cost(t, p, goal));
            for j in 0..n {
                if !done[j] { d[j] = d[j].min(d[i] + walk_cost(t, p, g.nodes[j])); }
            }
        }
        if cost.is_finite() { return (goal, cost, true) }
        let mut nearest = (start, 0.0, false);
        for (j, &p) in g.nodes.iter().enumerate() {
            if done[j] && p.dist(goal) < nearest.0.dist(goal) { nearest = (p, d[j], false); }
        }
        nearest
    }

    #[test]
    fn enclosed_goals_match_exhaustive_routes_without_filling_the_town_cache() {
        let mut t = field();
        for x in (12..190).step_by(20) {
            for y in (14..190).step_by(20) {
                let p = V2::new(x as f64, y as f64);
                t.walls.push(block(p, p + V2::new(0.0, 5.0)));
            }
        }
        // Some corners inside the enclosure are visible from the goal.
        house(&mut t, 70., 90.);
        t.walls.push(block(V2::new(80.,75.), V2::new(80.,85.)));
        t.index_walls();
        let mut g = NavGraph::new(&t);
        assert!(g.nodes.len() >= 256);
        assert!(g.memo.iter().all(Vec::is_empty));
        let outside = V2::new(64.0, 79.0);
        let inside = V2::new(82.0, 79.0);
        assert_ne!(g.outside_pocket(&t, outside, inside), Fallback::Unknown);
        for (a, b, reachable) in [
            (outside, inside, false),
            (V2::new(69.,80.), inside, false), // already nearer than any accessible corner
            (V2::new(78.,80.), inside, true),  // same enclosure
            (inside, outside, false),
            (outside, V2::new(98.,81.), true), // detour outside the enclosure
        ] {
            let expected = reference(&g, &t, a, b);
            assert_eq!(expected.2, reachable);
            for _ in 0..2 {
                let (path, cost, reached) = g.route_near(&t, a, b);
                legs_clear(&t, a, &path);
                assert_eq!(reached, expected.2);
                assert_eq!(path.last().copied().unwrap_or(a), expected.0);
                assert!((cost - expected.1).abs() < 1e-5, "{cost} vs {expected:?}");
            }
        }
        assert!(g.memo.iter().filter(|r| !r.is_empty()).count() < g.nodes.len() / 4);
    }

    #[test]
    fn the_nearest_corner_can_be_in_a_second_closed_building() {
        let mut t = field();
        house(&mut t, 70., 90.);
        house(&mut t, 92., 112.);
        // Corners inside each house, closer than any outside.
        for x in [83., 96.] { t.walls.push(block(V2::new(x, 80.), V2::new(x, 85.))); }
        for x in (10..195).step_by(10) {
            for y in [12., 32., 150., 180.] {
                t.walls.push(block(V2::new(x as f64, y), V2::new(x as f64, y + 5.)));
            }
        }
        t.index_walls();
        let mut g = NavGraph::new(&t);
        let goal = V2::new(88., 80.);
        let start = V2::new(60., 80.);
        let expected = reference(&g, &t, start, goal);
        assert!(!expected.2 && expected.0.dist(goal) > 9.);
        let Fallback::Corner(corner) = g.outside_pocket(&t, start, goal) else { panic!("expected a corner") };
        assert_eq!(g.nodes[corner], expected.0);
        for a in [start, V2::new(100., 80.), expected.0] {
            let (near, cost, reached) = reference(&g, &t, a, goal);
            let (path, actual, ok) = g.route_near(&t, a, goal);
            legs_clear(&t, a, &path);
            assert_eq!((ok, path.last().copied().unwrap_or(a)), (reached, near));
            assert!((actual - cost).abs() < 1e-5);
        }
        assert!(g.memo.iter().filter(|r| !r.is_empty()).count() < g.nodes.len() / 4);
    }

    #[test]
    fn progressive_search_keeps_long_detours_climbs_and_directed_first_legs() {
        let mut t = field();
        // More than 256 corners. Going east across the tall wall requires
        // leaving several successive search ellipses through the north gap.
        t.walls.push(block(V2::new(100., 0.), V2::new(100., 176.)));
        for x in (10..195).step_by(20) {
            for y in (10..190).step_by(20) {
                let a = V2::new(x as f64, y as f64);
                let mut w = block(a, a + V2::new(4., 6.));
                match (x + 2*y) % 3 {
                    0 => w.height_m = 0.6,
                    1 => w.material = Material::Hedge,
                    _ => {}
                }
                t.walls.push(w);
            }
        }
        t.index_walls();
        let mut g = NavGraph::new(&t);
        assert!(g.nodes.len() >= 256);
        for (a, b) in [
            (V2::new(95., 12.), V2::new(105., 12.)),
            (V2::new(105., 12.), V2::new(95., 12.)),
            (V2::new(100., 70.), V2::new(85., 78.)), // walk off the wall
            (V2::new(85., 78.), V2::new(100., 70.)), // cannot enter it
            (V2::new(4., 47.), V2::new(95., 138.)),
            (V2::new(115., 182.), V2::new(189., 28.)),
        ] {
            let expected = reference(&g, &t, a, b);
            for _ in 0..2 {
                let (path, actual, ok) = g.route_near(&t, a, b);
                legs_clear(&t, a, &path);
                assert_eq!((ok, path.last().copied().unwrap_or(a)), (expected.2, expected.0));
                assert!((actual - expected.1).abs() < 1e-6 * expected.1.max(1.),
                        "{a:?} to {b:?}: {actual} vs {expected:?}");
            }
        }
    }

    #[test]
    fn reindexing_same_count_walls_invalidates_the_graph_but_digging_does_not() {
        let mut t = field();
        t.walls.push(block(V2::new(10.,10.), V2::new(20.,10.)));
        t.index_walls();
        let g = NavGraph::new(&t);
        t.version += 1;
        assert!(g.current(&t));
        let g = NavGraph::new(&t);
        t.walls[0].b.x = 100.;
        t.index_walls();
        assert!(!g.current(&t));
    }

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
