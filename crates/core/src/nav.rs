//! Routes on foot round and over walls (docs/09 WP 3.2), for maps with
//! `TerrainRules::walls_block`.
//!
//! The graph's nodes stand at the ends of every wall segment, on both sides, just clear of its
//! footprint: an end is a gap (gates and ports are cut by splitting walls) or the end of a wall
//! one can walk round. An edge is the straight line between two points; its cost is its length
//! plus `CLIMB_COST_M_PER_S` for each second of climbing over the walls it crosses (infinite
//! for a wall that cannot be climbed). A* from the man to his destination over these nodes gives
//! the cheapest mix of walking to a gap and climbing. Edge costs are computed when first needed
//! and kept while the map is unchanged (`Terrain::version`).
use crate::geom::{seg_intersect, V2};
use crate::terrain::Terrain;

/// Metres of walking one second of climbing is worth to a man choosing between a gap and the
/// wall in front of him: twice his walking pace, for the effort and for being stuck on top of a
/// bank in view (grade T, tuned by feel on bocage: a hedge on a bank, ~18 s to cross, sends a
/// man to a gap within ~55 m).
pub const CLIMB_COST_M_PER_S: f64 = 3.0;
/// Node clearance beyond a wall's footprint, m.
const NODE_OUT_M: f64 = 0.25;
/// Node offset past the end of a wall, m (inside a gap: ports are 1.2 m, so under half of that).
const NODE_ALONG_M: f64 = 0.3;

/// Cost of the straight walk a→b: length plus the climbing it needs (infinite if a wall on the
/// way cannot be climbed).
pub fn walk_cost(t: &Terrain, a: V2, b: V2) -> f64 {
    let mut climb = 0.0;
    t.for_walls_crossing(a, b, |_, w| {
        if seg_intersect(a, b, w.a, w.b).is_some() { climb += w.climb_s().unwrap_or(f64::INFINITY); }
    });
    a.dist(b) + CLIMB_COST_M_PER_S * climb
}

/// Does the straight walk a→b cross any wall?
pub fn crosses_wall(t: &Terrain, a: V2, b: V2) -> bool {
    t.any_wall_crossing(a, b, |_, w| seg_intersect(a, b, w.a, w.b).is_some())
}

/// The route graph of one version of a map.
#[derive(Clone, Debug)]
pub struct NavGraph {
    version: u64,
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
        NavGraph { version: t.version, n_walls: t.walls.len(), nodes, memo: vec![f32::NAN; n * n] }
    }
    /// Is this the graph of the map as it is now?
    pub fn current(&self, t: &Terrain) -> bool { self.version == t.version && self.n_walls == t.walls.len() }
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
        let direct = walk_cost(t, from, to);
        if direct == from.dist(to) { return Some((vec![to], direct)) }
        let n = self.nodes.len();
        // A* over nodes 0..n, with the goal as node n; heuristic: straight distance (admissible).
        let goal_cost: Vec<f64> = self.nodes.iter().map(|&p| walk_cost(t, p, to)).collect();
        let mut g = vec![f64::INFINITY; n + 1];
        let mut prev = vec![usize::MAX; n + 1];
        let mut done = vec![false; n + 1];
        g[n] = direct;
        for (i, &p) in self.nodes.iter().enumerate() {
            let c = walk_cost(t, from, p);
            if c.is_finite() { g[i] = c; }
        }
        loop {
            // the open node with the least g + h (linear scan: a few hundred nodes)
            let mut best = (f64::INFINITY, usize::MAX);
            for k in 0..=n {
                if done[k] || !g[k].is_finite() { continue }
                let f = g[k] + if k == n { 0.0 } else { self.nodes[k].dist(to) };
                if f < best.0 { best = (f, k); }
            }
            let k = best.1;
            if k == usize::MAX { return None }
            if k == n { break }
            done[k] = true;
            if goal_cost[k].is_finite() && g[k] + goal_cost[k] < g[n] { g[n] = g[k] + goal_cost[k]; prev[n] = k; }
            for j in 0..n {
                if done[j] { continue }
                let c = g[k] + self.edge(t, k, j);
                if c < g[j] { g[j] = c; prev[j] = k; }
            }
        }
        let mut wps = vec![to];
        let mut k = prev[n];
        while k != usize::MAX { wps.push(self.nodes[k]); k = prev[k]; }
        wps.reverse();
        Some((wps, g[n]))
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
}
