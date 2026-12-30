//! Vehicles' routes (docs/14 §11): what a wall is to a hull (climbed, pushed or cut through, or
//! a stop), the speed of a hull over the ground (going, slope), and a least-time route on a
//! coarse grid round costly going and walls it cannot cross, straightened where a straight leg
//! costs no more. The route is planned when a vehicle is sent somewhere new; the reactive detour
//! round a wall (`detour_round`) stays as the fallback.
use super::*;
use super::platform::CLIMB_MAX_M;
use rb_core::platform::*;
use rb_core::terrain::{Excavation, Material, Terrain, Wall};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// Grid of the route planner, m.
pub const ROUTE_CELL_M: f64 = 8.0;
/// A destination moved less than this keeps the route, m.
pub const REPLAN_M: f64 = 10.0;
/// Searched beyond the box of start and destination, m (at least; half the distance if more).
pub const ROUTE_MARGIN_M: f64 = 300.0;
/// Pushing through a masonry wall it can: seconds at the limit of what it pushes (grade D),
/// scaled down for smaller walls from 5 s.
pub const PUSH_WALL_S: f64 = 25.0;
/// Least speed a hull keeps getting out of ground it cannot cross (it started there), m/s.
pub const CREEP_MPS: f64 = 0.3;

/// What a wall is to a vehicle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WallPass { Climb, Cut(f64), Push(f64), Block }

pub fn wall_pass(ty: &PlatformType, w: &Wall) -> WallPass {
    // Water too deep to wade refuses a hull too (no platform states a fording depth yet: K6).
    if w.material == Material::Water { return WallPass::Block }
    if w.height_m <= step_m(ty) { return WallPass::Climb }
    if let Some(&(_, s)) = ty.mobility.breach.iter().find(|b| b.0 == w.material) { return WallPass::Cut(s) }
    // What it pushes is given for ordinary masonry (brick); stronger material counts for more
    // (the breaching law's material factor: stone or concrete 0.45 against brick's 0.35).
    let push = ty.mobility.push_wall_m2;
    let area = w.thickness_m * w.height_m * rb_effects::structures::material_k(w.material).unwrap_or(1.0) / 0.35;
    if push > 0.0 && matches!(w.material, Material::Stone | Material::Brick | Material::Timber) && area <= push {
        return WallPass::Push(5.0 + (PUSH_WALL_S - 5.0) * area / push)
    }
    WallPass::Block
}

/// The highest step a hull of type `ty` climbs, m: its `mobility.step_m`, else `CLIMB_MAX_M`.
pub fn step_m(ty: &PlatformType) -> f64 { ty.mobility.step_m.as_ref().map_or(CLIMB_MAX_M, |p| p.v()) }

/// The first cut (a trench or ditch: an excavation along a trace) wider than a hull of type
/// `ty` spans (`mobility.trench_m`) that the straight way a→b crosses: the fraction along a→b
/// where it crosses the cut's centre line. None with no `trench_m` (every cut is crossed, as
/// before), or none in the way (docs/33 §8). Width at the top against the span: a Mark I
/// spans about 3 m, a Sherman about 2.3 m, a T-55 2.7 m; a 1944 fire trench is 1.2 m wide.
pub fn wide_cut(t: &Terrain, ty: &PlatformType, a: V2, b: V2) -> Option<f64> {
    first_crossing(wide_cuts(t, ty), a, b)
}

fn wide_cuts<'a>(t: &'a Terrain, ty: &PlatformType) -> impl Iterator<Item = &'a Excavation> {
    let span = ty.mobility.trench_m.as_ref().map(|p| p.v());
    span.into_iter().flat_map(move |span| t.excavations.iter()
        .filter(move |e| !(e.width_m <= span || e.trace().len() < 2)))
}

fn first_crossing<'a>(cuts: impl Iterator<Item = &'a Excavation>, a: V2, b: V2) -> Option<f64> {
    let mut best: Option<f64> = None;
    for e in cuts {
        let (lo, hi) = e.bbox();
        if a.x.max(b.x) < lo.x || a.x.min(b.x) > hi.x || a.y.max(b.y) < lo.y || a.y.min(b.y) > hi.y { continue }
        for w in e.trace().windows(2) {
            if let Some((u, _)) = rb_core::geom::seg_intersect(a, b, w[0], w[1]) { if best.is_none_or(|x| u < x) { best = Some(u); } }
        }
    }
    best
}

/// Speed of a hull of type `ty` at `p` heading `dir` from the ground alone: going and slope
/// (0 on a slope steeper than it climbs or in going it cannot cross).
pub fn ground_speed(t: &rb_core::terrain::Terrain, ty: &PlatformType, p: V2, dir: V2) -> f64 {
    let g = t.going_at(p);
    let v = vehicle_going_mps(ty, &g);
    let slope = t.slope(p, dir);
    let max = ty.mobility.max_slope.v().tan();
    let sl = if slope > max { 0.0 } else if slope > 0.0 { 1.0 - 0.6 * slope / max } else { 1.0 };
    v * sl
}

/// Time to drive the straight leg a→b, s, sampled every 4 m, with the walls on it; None if it
/// cannot be driven. `lenient_from`: the start may be in ground it cannot cross (creeps out).
pub fn leg_time(t: &Terrain, ty: &PlatformType, a: V2, b: V2, lenient_from: bool) -> Option<f64> {
    leg_time_with_cuts(t, ty, a, b, lenient_from, wide_cuts(t, ty))
}

fn leg_time_with_cuts<'a>(t: &Terrain, ty: &PlatformType, a: V2, b: V2, lenient_from: bool, cuts: impl Iterator<Item = &'a Excavation>) -> Option<f64> {
    let d = b - a;
    let len = d.len();
    if len < 1e-6 { return Some(0.0) }
    let dir = d * (1.0 / len);
    let n = (len / 4.0).ceil().max(1.0) as usize;
    let step = len / n as f64;
    let mut secs = 0.0;
    let mut leaving = lenient_from;
    for k in 0..n {
        let p = a + dir * (step * (k as f64 + 0.5));
        let mut v = ground_speed(t, ty, p, dir);
        if v <= 0.0 { if leaving { v = CREEP_MPS } else { return None } } else { leaving = false; }
        secs += step / v;
    }
    // A cut wider than it spans: the leg cannot be driven.
    if first_crossing(cuts, a, b).is_some() { return None }
    let mut extra = 0.0;
    let mut ok = true;
    if !t.walls.is_empty() {
        t.for_walls_crossing(a, b, |_, w| {
            if !ok || rb_core::geom::seg_intersect(a, b, w.a, w.b).is_none() { return }
            match wall_pass(ty, w) { WallPass::Climb => extra += 2.0, WallPass::Cut(s) | WallPass::Push(s) => extra += s, WallPass::Block => ok = false }
        });
    }
    ok.then_some(secs + extra)
}

#[derive(Clone, Copy, PartialEq)]
struct Open { f: f64, node: u32 }
impl Eq for Open {}
impl Ord for Open { fn cmp(&self, o: &Self) -> Ordering { o.f.total_cmp(&self.f).then_with(|| o.node.cmp(&self.node)) } }
impl PartialOrd for Open { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }

/// A least-time route for a hull of type `ty` from `from` to `to`: waypoints after `from`, the
/// last `to` (or the nearest reachable point to it, if it cannot get there). Empty when the
/// straight leg is as good (within 5 %) or nothing better is found.
pub fn plan(t: &rb_core::terrain::Terrain, ty: &PlatformType, from: V2, to: V2) -> Vec<V2> {
    let direct = leg_time(t, ty, from, to, true);
    // The open-ground case: the straight leg at full cross-country speed over level ground.
    let free = from.dist(to) / ty.mobility.cross_mps.v().max(0.1);
    if direct.is_some_and(|d| d <= free * 1.02 + 1.0) { return vec![] }
    // A field of foxholes may have no trenches at all. Filter once per
    // plan, keeping the terrain order for every grid leg and shortcut.
    let cuts: Vec<_> = wide_cuts(t, ty).collect();
    let leg = |a, b, leaving| leg_time_with_cuts(t, ty, a, b, leaving, cuts.iter().copied());
    let c = ROUTE_CELL_M;
    let margin = ROUTE_MARGIN_M.max(0.5 * from.dist(to));
    let lo = t.clamp(V2::new(from.x.min(to.x) - margin, from.y.min(to.y) - margin));
    let hi = t.clamp(V2::new(from.x.max(to.x) + margin, from.y.max(to.y) + margin));
    let nx = ((hi.x - lo.x) / c).floor() as usize + 1;
    let ny = ((hi.y - lo.y) / c).floor() as usize + 1;
    if nx < 2 || ny < 2 { return vec![] }
    let at = |i: usize, j: usize| t.clamp(V2::new(lo.x + i as f64 * c, lo.y + j as f64 * c));
    let node_of = |p: V2| { let i = (((p.x - lo.x) / c).round().max(0.0) as usize).min(nx - 1); let j = (((p.y - lo.y) / c).round().max(0.0) as usize).min(ny - 1); (i, j) };
    let (si, sj) = node_of(from);
    let (gi, gj) = node_of(to);
    let start = sj * nx + si;
    let goal = gj * nx + gi;
    let vmax = ty.mobility.road_mps.v().max(ty.mobility.cross_mps.v()).max(0.1);
    let h = |k: usize| at(k % nx, k / nx).dist(to) / vmax;
    let mut g = vec![f64::INFINITY; nx * ny];
    let mut prev = vec![u32::MAX; nx * ny];
    let mut heap = BinaryHeap::new();
    g[start] = 0.0;
    heap.push(Open { f: h(start), node: start as u32 });
    let mut best = (h(start), start);
    const STEPS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
    while let Some(Open { f, node }) = heap.pop() {
        let k = node as usize;
        if k == goal { best = (0.0, goal); break }
        let hk = h(k);
        // A cheaper arrival put this same node on the heap again. The old
        // entry cannot improve any leg, even when reopening nodes is needed.
        if f > g[k] + hk { continue }
        if hk < best.0 { best = (hk, k); }
        let (i, j) = ((k % nx) as i32, (k / nx) as i32);
        let p = if k == start { from } else { at(i as usize, j as usize) };
        for (di, dj) in STEPS {
            let (ni, nj) = (i + di, j + dj);
            if ni < 0 || nj < 0 || ni >= nx as i32 || nj >= ny as i32 { continue }
            let n = nj as usize * nx + ni as usize;
            // Travel, climbing and breaching take non-negative time. Skip
            // the terrain and wall queries if even a free leg cannot help.
            if g[n] <= g[k] { continue }
            let q = at(ni as usize, nj as usize);
            let Some(dt) = leg(p, q, k == start) else { continue };
            let gn = g[k] + dt;
            if gn < g[n] { g[n] = gn; prev[n] = k as u32; heap.push(Open { f: gn + h(n), node: n as u32 }); }
        }
    }
    let end = best.1;
    if end == start { return vec![] }
    // The path back from the end, then straightened: from each point, the farthest later point
    // a straight leg reaches in no more time than the path (plus 5 %).
    let mut path = vec![end];
    while path.last().is_some_and(|&k| prev[k] != u32::MAX) { path.push(prev[*path.last().unwrap()] as usize); }
    path.reverse();
    let mut pts: Vec<(V2, f64)> = path.iter().map(|&k| (if k == start { from } else { at(k % nx, k / nx) }, g[k])).collect();
    if end == goal { if let Some(l) = pts.last_mut() { l.0 = to; } }
    let mut out = vec![];
    let mut i = 0;
    while i + 1 < pts.len() {
        let mut j = i + 1;
        while j + 1 < pts.len() {
            match leg(pts[i].0, pts[j + 1].0, i == 0) { Some(s) if s <= (pts[j + 1].1 - pts[i].1) * 1.05 + 0.5 => j += 1, _ => break }
        }
        out.push(pts[j].0);
        i = j;
    }
    // As good as the straight leg after all: drive straight.
    if let (Some(d), Some(l)) = (direct, pts.last()) { if end == goal && d <= l.1 * 1.05 { return vec![] } }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::data::{Grade, Param};

    #[test]
    fn route_checks_only_traced_cuts_wider_than_this_hull_spans() {
        let mut ty = crate::pack::current().catalogue.platforms.iter().find(|p| p.class.armoured()).unwrap().clone();
        let mut t = Terrain::flat(128., 96., 4.);
        let (a, b) = (V2::new(8., 48.), V2::new(120., 48.));
        let trench = |x| Excavation::trench(vec![V2::new(x, 20.), V2::new(x, 76.)]);
        t.excavations.extend([trench(68.), trench(52.)]);
        ty.mobility.trench_m = Some(Param::new(1.0, "m", Grade::T, "test"));
        assert_eq!(wide_cut(&t, &ty, a, b), Some(44. / 112.));
        let detour = plan(&t, &ty, a, b);
        assert_eq!(detour.last(), Some(&b));
        for (start, end) in std::iter::once(&a).chain(&detour).zip(&detour) {
            assert!(leg_time(&t, &ty, *start, *end, false).is_some());
        }
        t.excavations.push(Excavation::gun_pit(V2::new(32., 48.)));
        assert_eq!(plan(&t, &ty, a, b), detour);
        ty.mobility.trench_m = Some(Param::new(t.excavations[0].width_m, "m", Grade::T, "test"));
        assert!(wide_cuts(&t, &ty).next().is_none());
        assert!(plan(&t, &ty, a, b).is_empty());
        ty.mobility.trench_m = None;
        assert!(wide_cut(&t, &ty, a, b).is_none());
    }
}
