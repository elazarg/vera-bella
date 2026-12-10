//! Terrain analysis for the platoon leader's hasty plan (FM 7-10 1944, "estimate of the
//! situation": observation and fields of fire, cover and concealment, avenues of approach).
//!
//! Run once at planning on a coarse grid (25 m): which ground the enemy on the objective can
//! see, where a base of fire can see the objective from cover or a crest, and which approach
//! keeps the assault out of sight (dead ground, hedgerows, wood edges) even if longer.
//! Uses only the map every man carries (`Observation::map`), never the enemy's true positions.
use rb_core::geom::point_segment;
use rb_core::terrain::Terrain;
use rb_core::V2;

use crate::util::wall_behind;

/// Grid spacing of the analysis, m.
pub(crate) const GRID_M: f64 = 25.0;
/// Eye height of a defender on the objective (kneeling behind a wall), m.
const DEFENDER_EYE_M: f64 = 1.0;
/// Height of a man moving across the ground (crouched run), as a target, m.
const MOVER_M: f64 = 1.4;
/// Height of the aim point on the objective (heads and shoulders over a wall), m.
const OBJ_TARGET_M: f64 = 1.0;
/// A sight line with less transmittance than this does not count as seeing.
const MIN_T: f64 = 0.3;
/// Support positions are searched at this distance band from the objective, m.
pub(crate) const SUPPORT_MIN_M: f64 = 200.0;
pub(crate) const SUPPORT_MAX_M: f64 = 600.0;

pub(crate) fn sees(map: &Terrain, a: V2, ha: f64, b: V2, hb: f64) -> bool {
    let s = map.sight(a.with_z(map.ground(a) + ha), b.with_z(map.ground(b) + hb));
    !s.blocked && s.transmittance >= MIN_T
}

/// Coarse exposure map: how much each cell is seen from the objective.
pub(crate) struct Ground<'a> {
    map: &'a Terrain,
    obj: V2,
    origin: V2,
    nx: usize,
    ny: usize,
    /// 0 = dead ground (not seen from the objective), 1 = open and seen, 0.4 = seen but along
    /// a hedgerow, wall or wood edge (concealment, a covered bound away).
    expo: Vec<f32>,
}

impl<'a> Ground<'a> {
    /// Survey the ground around `obj` and `points` (where the platoon is), with a margin to the
    /// flanks of `flank_m`.
    pub fn survey(map: &'a Terrain, obj: V2, points: &[V2], flank_m: f64) -> Ground<'a> {
        let mut lo = obj;
        let mut hi = obj;
        for p in points {
            lo = V2::new(lo.x.min(p.x), lo.y.min(p.y));
            hi = V2::new(hi.x.max(p.x), hi.y.max(p.y));
        }
        let lo = map.clamp(lo - V2::new(flank_m, flank_m));
        let hi = map.clamp(hi + V2::new(flank_m, flank_m));
        let nx = ((hi.x - lo.x) / GRID_M).floor() as usize + 1;
        let ny = ((hi.y - lo.y) / GRID_M).floor() as usize + 1;
        let mut g = Ground { map, obj, origin: lo, nx, ny, expo: vec![1.0; nx * ny] };
        for j in 0..ny {
            for i in 0..nx {
                let c = g.centre(i, j);
                let w = if !sees(map, obj, DEFENDER_EYE_M, c, MOVER_M) {
                    0.0
                } else if Self::along_edge(map, c) {
                    0.4
                } else {
                    1.0
                };
                g.expo[j * nx + i] = w;
            }
        }
        g
    }

    fn centre(&self, i: usize, j: usize) -> V2 { self.origin + V2::new(i as f64 * GRID_M, j as f64 * GRID_M) }

    /// Cell centres of the grid.
    pub fn cells(&self) -> impl Iterator<Item = V2> + '_ { (0..self.ny).flat_map(move |j| (0..self.nx).map(move |i| self.centre(i, j))) }

    /// Next to a wall or hedge, or at the edge of a wood or copse (vegetation over 1.5 m).
    fn along_edge(map: &Terrain, p: V2) -> bool {
        if map.walls.iter().any(|w| point_segment(p, w.a, w.b).0 <= 12.0) {
            return true;
        }
        let tall = |q: V2| map.contains(q) && map.veg_at(q).0 >= 1.5;
        [V2::new(12.0, 0.0), V2::new(-12.0, 0.0), V2::new(0.0, 12.0), V2::new(0.0, -12.0)].iter().any(|d| tall(p + *d))
    }

    /// Exposure weight at p (1 outside the surveyed area).
    pub fn exposure_at(&self, p: V2) -> f64 {
        let fi = ((p.x - self.origin.x) / GRID_M).round();
        let fj = ((p.y - self.origin.y) / GRID_M).round();
        if fi < 0.0 || fj < 0.0 || fi as usize >= self.nx || fj as usize >= self.ny {
            return 1.0;
        }
        self.expo[fj as usize * self.nx + fi as usize] as f64
    }

    /// Metres of a straight leg a→b exposed to view from the objective (weighted).
    pub fn exposure(&self, a: V2, b: V2) -> f64 {
        let len = a.dist(b);
        let n = ((len / 10.0).ceil() as usize).max(1);
        let step = len / n as f64;
        (0..n).map(|k| self.exposure_at(a.lerp(b, (k as f64 + 0.5) / n as f64)) * step).sum()
    }

    /// Base of fire position for a squad now at `squad`, the attack coming from `start`:
    /// a point 200–600 m from the objective that sees it from a prone or kneeling eye, preferably
    /// on a crest or behind a wall or hedge (worth ~400 m of extra move), reached without long
    /// exposure, nearest the squad.
    /// Returns the position and whether it is behind cover.
    pub fn support_position(&self, squad: V2, start: V2) -> Option<(V2, bool)> {
        let map = self.map;
        let obj = self.obj;
        let axis = (obj - start).norm();
        let back_limit = squad.dist(obj).max(start.dist(obj)) + 100.0;
        let mut best: Option<(f64, V2, bool)> = None;
        for p in self.cells() {
            let d = p.dist(obj);
            if !(SUPPORT_MIN_M..=SUPPORT_MAX_M).contains(&d) || d > back_limit || !map.contains(p) {
                continue;
            }
            let lat = (obj - p).norm().perp();
            let targets = [obj, obj + lat * 20.0, obj - lat * 20.0];
            let seen = |q: V2, eye: f64| targets.iter().filter(|tg| sees(map, q, eye, **tg, OBJ_TARGET_M)).count() >= 2;
            let prone = seen(p, 0.3);
            if !prone && !seen(p, 1.0) {
                continue;
            }
            // a wall or hedge facing the objective within a few metres, from behind which the
            // objective is still in view (kneeling over the wall)
            let cover = map
                .cover_near(p, obj, 12.0)
                .filter(|c| wall_behind(map, *c, (obj - *c).norm()).is_some() && seen(*c, 1.0));
            let pos = cover.unwrap_or(p);
            let crest = {
                let g = map.ground(p);
                g + 0.2 >= map.ground(p - axis * GRID_M) && g + 0.2 >= map.ground(p + axis * GRID_M) && g > map.ground(p - axis * 2.0 * GRID_M) + 0.5
            };
            let off_axis = (p - start).cross(axis).abs();
            // nearest wins, but a position behind cover or on a crest is worth a longer move
            let mut cost = squad.dist(pos) + 0.5 * self.exposure(squad, pos);
            if cover.is_none() && !crest {
                cost += 400.0;
            }
            if cover.is_some() {
                cost -= 20.0;
            }
            if prone {
                cost -= 25.0;
            }
            if off_axis < 40.0 {
                cost += 50.0; // not straight behind the assault: it would mask the fire
            }
            if best.is_none_or(|(bc, _, _)| cost < bc) {
                best = Some((cost, pos, cover.is_some()));
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// Covered approach for a squad at `from` assaulting `obj`: up to two waypoints (an attack
    /// position and an assault position) that keep the approach in dead ground or along a
    /// hedgerow or wood edge, even if longer. Empty if the straight approach is about as good.
    /// Least-cost path on the survey grid (cost = metres × (1 + 3 × exposure)) to the ring
    /// `stop_m` short of the objective, simplified to its turning points.
    pub fn assault_route(&self, from: V2, obj: V2, stop_m: f64) -> Vec<V2> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        const K: f64 = 3.0;
        let leg = |a: V2, b: V2| a.dist(b) + K * self.exposure(a, b);
        let direct = leg(from, obj - (obj - from).norm() * stop_m);
        let n = self.nx * self.ny;
        let idx_of = |p: V2| -> Option<usize> {
            let fi = ((p.x - self.origin.x) / GRID_M).round();
            let fj = ((p.y - self.origin.y) / GRID_M).round();
            (fi >= 0.0 && fj >= 0.0 && (fi as usize) < self.nx && (fj as usize) < self.ny).then(|| fj as usize * self.nx + fi as usize)
        };
        let Some(s) = idx_of(from) else { return Vec::new() };
        let mut dist = vec![f64::INFINITY; n];
        let mut prev = vec![usize::MAX; n];
        let mut heap = BinaryHeap::new();
        dist[s] = from.dist(self.centre(s % self.nx, s / self.nx)) * (1.0 + K * self.expo[s] as f64);
        heap.push(Reverse((dist[s].to_bits(), s)));
        let mut goal = None;
        while let Some(Reverse((bits, u))) = heap.pop() {
            let du = f64::from_bits(bits);
            if du > dist[u] {
                continue;
            }
            let (ui, uj) = (u % self.nx, u / self.nx);
            let pu = self.centre(ui, uj);
            if pu.dist(obj) <= stop_m + GRID_M * 0.75 {
                goal = Some(u);
                break;
            }
            for (di, dj) in [(-1i64, 0i64), (1, 0), (0, -1), (0, 1), (-1, -1), (-1, 1), (1, -1), (1, 1)] {
                let (vi, vj) = (ui as i64 + di, uj as i64 + dj);
                if vi < 0 || vj < 0 || vi as usize >= self.nx || vj as usize >= self.ny {
                    continue;
                }
                let v = vj as usize * self.nx + vi as usize;
                let len = GRID_M * ((di * di + dj * dj) as f64).sqrt();
                let c = du + len * (1.0 + K * 0.5 * (self.expo[u] + self.expo[v]) as f64);
                if c < dist[v] {
                    dist[v] = c;
                    prev[v] = u;
                    heap.push(Reverse((c.to_bits(), v)));
                }
            }
        }
        let Some(g) = goal else { return Vec::new() };
        if dist[g] >= 0.85 * direct {
            return Vec::new();
        }
        let mut path = vec![self.centre(g % self.nx, g / self.nx)];
        let mut u = g;
        while prev[u] != usize::MAX {
            u = prev[u];
            path.push(self.centre(u % self.nx, u / self.nx));
        }
        path.push(from);
        path.reverse();
        // turning points (Ramer-Douglas-Peucker), the two largest kept, none in the last 100 m
        let mut keep = vec![false; path.len()];
        rdp(&path, 0, path.len() - 1, 30.0, &mut keep);
        let mut pts: Vec<(f64, usize)> = (1..path.len() - 1)
            .filter(|&i| keep[i] && path[i].dist(obj) >= 100.0)
            .map(|i| (point_segment(path[i], from, path[path.len() - 1]).0, i))
            .collect();
        pts.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut chosen: Vec<usize> = pts.into_iter().take(2).map(|x| x.1).collect();
        chosen.sort();
        chosen.into_iter().map(|i| path[i]).collect()
    }
}

// ------------------------------------------------------------------ linear works

/// A linear field work that infantry clear by rolling along it (FM 7-10, 1944, and FM 21-100,
/// 1941: a trench is cleared from one end by bounds, grenades thrown ahead; grade C): a trench,
/// or a hedgerow bank with the enemy strung along it. `a`..`b` is the line the clearing party
/// moves along (the axis of the trench, or the foot of the bank). A trench is a dug excavation
/// (core `Excavation`); `traversed` if its trace zig-zags (traverses), so that a stretch ahead
/// is out of the line of sight and fire of the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LinearWork {
    pub a: V2,
    pub b: V2,
    pub trench: bool,
    pub traversed: bool,
}

impl LinearWork {
    pub fn len(&self) -> f64 { self.a.dist(self.b) }
    pub fn dir(&self) -> V2 { (self.b - self.a).norm() }
    /// Distance along the work from `a` (unclamped).
    pub fn along(&self, p: V2) -> f64 { (p - self.a).dot(self.dir()) }
    /// Distance from the line of the work.
    pub fn lateral(&self, p: V2) -> f64 { (p - self.a).cross(self.dir()).abs() }
    /// Point on the line at distance `s` from `a`, kept within the work.
    pub fn point(&self, s: f64) -> V2 { self.a + self.dir() * s.clamp(0.0, self.len()) }
    /// Is `p` on the work: within `lat` m of its line and between its ends (± `slack` m)?
    pub fn holds(&self, p: V2, lat: f64, slack: f64) -> bool {
        let s = self.along(p);
        self.lateral(p) <= lat && s >= -slack && s <= self.len() + slack
    }
    /// The same work traversed the other way.
    pub fn flipped(&self) -> LinearWork { LinearWork { a: self.b, b: self.a, ..*self } }
    /// Point at distance `s` along the work where a man stands in it: on a trench, on the centre
    /// line of the cut nearest the axis (its trace zig-zags about the axis); else on the line.
    /// (Before 2026-12-10 the nearest place inside the cut: 0.1 m inside its edge, so a man
    /// coming from the other side stopped at his destination's 0.3 m arrival margin still on the
    /// lip, outside the trench, and never got in: Brécourt seed 4, the lead pair "rushing" for
    /// 10 s on the spot at the trench end while the Gruppe grenaded it.)
    pub fn point_in(&self, map: &Terrain, s: f64) -> V2 {
        let p = self.point(s);
        if !self.trench {
            return p;
        }
        let Some(q) = map.snap_into_cut(p, 4.0) else { return p };
        // the cut's centre there: midway between its two edges, found by snapping from either
        // side of the axis (each snap lies just inside the edge nearest it)
        let n = self.dir().perp() * 4.0;
        match (map.snap_into_cut(q + n, 4.5), map.snap_into_cut(q - n, 4.5)) {
            (Some(e1), Some(e2)) if map.excavation_at(e1.lerp(e2, 0.5)).is_some() => e1.lerp(e2, 0.5),
            _ => q,
        }
    }
}

/// Where a man at `from` gets into the nearest cut within `reach` m: a place a full half-width
/// inside its near edge (about its centre line), not the nearest point of it. `snap_into_cut`
/// gives a point 0.1 m inside the edge, and a man walks to within 0.3 m of his destination: he
/// stopped 0.2 m short, on the lip, and was "in" the trench only as far as his orders went
/// (Brécourt 2026-12-10: most of the assault team lay on the lip at the trench end, where they
/// could not see into the bay and the Gruppe leader in it, on his fire step, shot them).
pub(crate) fn step_into_cut(map: &Terrain, from: V2, reach: f64) -> Option<V2> {
    let q = map.snap_into_cut(from, reach)?;
    if q.dist(from) < 1e-6 {
        return Some(q);
    }
    let half = map.excavation_at(q).map_or(0.0, |e| (0.5 * e.width_m - 0.1).max(0.0));
    let c = q + (q - from).norm() * half;
    Some(if map.excavation_at(c).is_some() { c } else { q })
}

/// A trench shorter than this is not cleared as a linear work, m.
const TRENCH_MIN_LEN_M: f64 = 10.0;

/// Every trench on the map: the dug trenches (core `Excavation` of kind Trench), each as the
/// line from the first to the last point of its trace. Uses only the map every man carries.
pub(crate) fn trenches(map: &Terrain) -> Vec<LinearWork> {
    map.excavations
        .iter()
        .filter(|e| e.kind == rb_core::terrain::ExcavationKind::Trench)
        .filter_map(|e| {
            let tr = e.trace();
            let (a, b) = (*tr.first()?, *tr.last()?);
            if a.dist(b) < TRENCH_MIN_LEN_M {
                return None;
            }
            // the axis: the line through the ends, moved to the mean of the zig-zag
            let n = (b - a).norm().perp();
            let off = tr.iter().map(|p| (*p - a).dot(n)).sum::<f64>() / tr.len() as f64;
            Some(LinearWork { a: a + n * off, b: b + n * off, trench: true, traversed: tr.len() > 2 })
        })
        .collect()
}

/// A hedgerow bank (an earth wall at least 20 m long and 0.5 m high) passing within `r` m of
/// `p`; the clearing line runs along its foot on the side of `side`.
pub(crate) fn bank_near(map: &Terrain, p: V2, r: f64, side: V2) -> Option<LinearWork> {
    map.walls
        .iter()
        .filter(|w| w.material == rb_core::terrain::Material::Earth && w.height_m >= 0.5 && w.a.dist(w.b) >= 20.0)
        .filter(|w| point_segment(p, w.a, w.b).0 <= r)
        .min_by(|x, y| point_segment(p, x.a, x.b).0.total_cmp(&point_segment(p, y.a, y.b).0))
        .map(|w| {
            let d = (w.b - w.a).norm();
            let n = d.perp();
            let n = if (side - w.a).dot(n) >= 0.0 { n } else { -n };
            let off = n * (w.thickness_m * 0.5 + 1.0);
            LinearWork { a: w.a + off, b: w.b + off, trench: false, traversed: false }
        })
}

fn rdp(path: &[V2], a: usize, b: usize, tol: f64, keep: &mut [bool]) {
    if b <= a + 1 {
        return;
    }
    let (mut best, mut bi) = (0.0, a);
    for (i, p) in path.iter().enumerate().take(b).skip(a + 1) {
        let d = point_segment(*p, path[a], path[b]).0;
        if d > best {
            best = d;
            bi = i;
        }
    }
    if best > tol {
        keep[bi] = true;
        rdp(path, a, bi, tol, keep);
        rdp(path, bi, b, tol, keep);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::terrain::{Material, Wall};

    /// 600 × 1200 m; objective at (300, 1000) looking south.
    fn base() -> Terrain { Terrain::flat(600.0, 1200.0, 4.0) }

    #[test]
    fn trench_found_from_an_excavation() {
        // the Brécourt trench: a zig-zag fire trench; a hedgerow bank beside it; a gun pit (not
        // a trench) and two parallel low walls (no longer read as a trench)
        let mut t = base();
        let trace: Vec<V2> = (0..=30).map(|k| V2::new(120.0 + 10.0 * k as f64, 296.0 + if k % 2 == 0 { 1.0 } else { -1.0 })).collect();
        t.excavations.push(rb_core::terrain::Excavation::trench(trace));
        t.excavations.push(rb_core::terrain::Excavation::gun_pit(V2::new(215.0, 291.0)));
        for y in [195.0, 197.5] {
            t.walls.push(Wall { a: V2::new(120.0, y), b: V2::new(420.0, y), height_m: 0.8, thickness_m: 0.8, material: Material::Earth });
        }
        t.walls.push(Wall { a: V2::new(10.0, 300.0), b: V2::new(430.0, 300.0), height_m: 1.0, thickness_m: 1.8, material: Material::Earth });
        t.walls.push(Wall { a: V2::new(10.0, 300.0), b: V2::new(430.0, 300.0), height_m: 2.8, thickness_m: 1.5, material: Material::Hedge });
        t.cut_gaps(Material::Hedge, &[V2::new(60.0, 300.0)], 4.0);
        let tr = trenches(&t);
        assert_eq!(tr.len(), 1, "{tr:?}");
        let w = tr[0];
        assert!(w.trench && w.traversed);
        assert!((w.len() - 300.0).abs() < 1e-6);
        assert!(w.holds(V2::new(200.0, 296.0), 1.5, 0.0));
        // a point along the work is inside the cut, wherever the zig-zag runs
        for s in [3.0, 10.0, 47.0, 155.0] {
            assert!(t.excavation_at(w.point_in(&t, s)).is_some(), "s = {s}");
        }
        let b = bank_near(&t, V2::new(200.0, 299.0), 6.0, V2::new(200.0, 250.0)).unwrap();
        assert!(!b.trench && b.a.y < 300.0, "{b:?}");
    }

    #[test]
    fn support_position_prefers_a_wall_facing_the_objective() {
        let mut map = base();
        map.walls.push(Wall { a: V2::new(380.0, 640.0), b: V2::new(460.0, 640.0), height_m: 0.9, thickness_m: 0.5, material: Material::Stone });
        let obj = V2::new(300.0, 1000.0);
        let start = V2::new(300.0, 300.0);
        let squad = V2::new(330.0, 310.0);
        let g = Ground::survey(&map, obj, &[start, squad], 250.0);
        let (pos, covered) = g.support_position(squad, start).expect("a support position");
        assert!(covered, "{pos:?}");
        assert!(pos.y < 640.0 && pos.y > 638.0 && (380.0..=460.0).contains(&pos.x), "behind the wall on the near side: {pos:?}");
        let d = pos.dist(obj);
        assert!((SUPPORT_MIN_M..=SUPPORT_MAX_M + 20.0).contains(&d), "{d}");
    }

    #[test]
    fn support_position_on_the_crest_that_sees_the_objective() {
        let mut map = base();
        // a ridge across the axis at y = 600 (8 m high); ground behind it is masked
        for j in 0..map.ny {
            for i in 0..map.nx {
                let y = j as f64 * map.cell_m;
                map.height_m[j * map.nx + i] = (8.0 * (-((y - 600.0) / 60.0).powi(2)).exp()) as f32;
            }
        }
        let obj = V2::new(300.0, 1000.0);
        let start = V2::new(300.0, 300.0);
        let g = Ground::survey(&map, obj, &[start], 250.0);
        assert_eq!(g.exposure_at(V2::new(300.0, 450.0)), 0.0, "behind the ridge is dead ground");
        let (pos, _) = g.support_position(start, start).expect("a support position");
        assert!((560.0..=650.0).contains(&pos.y), "on or just over the crest: {pos:?}");
    }

    #[test]
    fn assault_route_follows_the_dead_ground_behind_a_flank_wall() {
        let mut map = base();
        // a 2.5 m stone wall on the west flank, from y = 350 to y = 880 along x = 120: the
        // ground west of it is hidden from the objective
        map.walls.push(Wall { a: V2::new(120.0, 350.0), b: V2::new(120.0, 880.0), height_m: 2.5, thickness_m: 0.6, material: Material::Stone });
        let obj = V2::new(300.0, 1000.0);
        let from = V2::new(250.0, 300.0);
        let g = Ground::survey(&map, obj, &[from], 250.0);
        // west of the wall is dead ground from the objective
        assert_eq!(g.exposure_at(V2::new(100.0, 600.0)), 0.0);
        let route = g.assault_route(from, obj, 40.0);
        assert!(!route.is_empty() && route.len() <= 2, "{route:?}");
        assert!(route.iter().all(|w| w.x < 125.0 && w.dist(obj) >= 100.0), "waypoints behind the flank wall: {route:?}");
        // open flat ground everywhere: no detour
        let flat = base();
        let g2 = Ground::survey(&flat, obj, &[from], 250.0);
        assert!(g2.assault_route(from, obj, 40.0).is_empty());
    }
}
