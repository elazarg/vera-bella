//! Vehicles and towed guns as obstacles to men on foot (docs/18 §9, "Men walk through vehicles").
//!
//! Each platform's footprint is a capsule (a disc of half its narrower dimension swept along the
//! longer one: the `cap()` shape vehicles keep apart by in `platform`), grown by `HULL_CLEAR_M`
//! for the man's own body. A towed gun's is its carriage box (the hull box of its type; the trail
//! legs are not a body, platforms.toml). A man on foot whose way runs into one within `LOOK_M`
//! turns along the tangent of its silhouette (grown by `STEER_M`), round the end that makes the
//! shorter way to his goal; touching it, he slides along its side; a step that would take him
//! deeper into it is turned along it, or held for the tick only when he is wedged between two.
//! A destination inside a footprint (a man sent to the vehicle itself) is the spot at its side
//! nearest it: there he has arrived.
//!
//! Exceptions, all by mechanism rather than flags: men aboard (crews, riders on the deck) are
//! carried by the vehicle and never walk here; boarding (`platform::board`, reach 0.5 diagonal
//! + 2 m), talking from the hull (reach 0.5 L + 2 m) and the bail-out spot behind the hull
//! (4 m, docs/15) all lie outside the footprint, so the men reach them from its side; dismounted
//! men are put down 1.2 m beyond the hull's side. A towed gun's own detachment are exempt from
//! its footprint (their posts are inside the carriage box: the breech and trail). A knocked-out
//! or destroyed vehicle still blocks; men sheltering behind it stop at its side.
//!
//! Cost: only hulls within `NEAR_M` of a man (beyond the footprint's half-length and clearance)
//! are looked at, a distance test per platform; the 1944 scenarios have at most a few dozen
//! platforms, so no spatial index is needed (measured with `rb run --profile`, docs/18 §9).
use super::*;
use rb_core::geom::{point_segment, seg_intersect};

/// Room a man keeps from a hull's side, m: about his own half-width (grade D: a man's shoulder
/// width is ~0.45-0.5 m; docs/18 §9 asks for ~0.3 m).
pub const HULL_CLEAR_M: f64 = 0.3;
/// Extra room he steers by round it, beyond `HULL_CLEAR_M`, m (grade T: he does not graze it).
const STEER_M: f64 = 0.4;
/// How far ahead along his way he looks for a hull to go round, m (grade T: a few paces).
const LOOK_M: f64 = 6.0;
/// Hulls farther than this beyond their footprint are not tested, m (docs/18 §9: ~10 m).
const NEAR_M: f64 = 10.0;
/// A man sent to a spot inside a footprint has arrived within this of its side, m.
const AT_HULL_M: f64 = 0.4;

/// The footprint of one platform as men on foot meet it this tick.
#[derive(Clone, Copy, Debug)]
pub(super) struct HullObstacle {
    /// Ends of the capsule's axis.
    a: V2,
    b: V2,
    /// Radius with the man's clearance, m.
    r: f64,
    c: V2,
    /// Within this of `c` a man tests it, m.
    near: f64,
    /// A towed gun's detachment (exempt: they serve it at posts inside the carriage box).
    serving: Option<UnitId>,
}

/// What a man on foot does this tick about the hulls near him.
pub(super) enum HullStep {
    /// Walk this way (unit vector).
    Go(V2),
    /// Wedged: no step this tick (his destination kept).
    Hold,
    /// His destination is at a hull and he is at its side: arrived.
    Arrived,
}

/// The footprints of every platform this tick.
pub(super) fn obstacles(w: &World) -> Vec<HullObstacle> {
    w.platforms.iter().map(|pl| {
        let ty = w.catalogue.platform(pl.ty);
        let (l, wd) = (ty.hull.length_m, ty.hull.width_m);
        let fwd = V2::from_angle(pl.heading);
        // Axis along the longer dimension (a towed gun's carriage is wider than it is long).
        let (ax, rad) = if l >= wd { (fwd * (0.5 * (l - wd)), 0.5 * wd) } else { (fwd.perp() * (0.5 * (wd - l)), 0.5 * l) };
        let r = rad + HULL_CLEAR_M;
        HullObstacle { a: pl.pos - ax, b: pl.pos + ax, r, c: pl.pos, near: ax.len() + r + NEAR_M, serving: pl.gun.as_ref().and(pl.unit) }
    }).collect()
}

fn seg_seg(a0: V2, a1: V2, b0: V2, b1: V2) -> f64 {
    if seg_intersect(a0, a1, b0, b1).is_some() { return 0.0 }
    point_segment(a0, b0, b1).0.min(point_segment(a1, b0, b1).0).min(point_segment(b0, a0, a1).0).min(point_segment(b1, a0, a1).0)
}

/// Nearest point of the axis to `p`, and the unit normal from it toward `p` (`toward` breaks the
/// tie for a point on the axis).
fn normal(h: &HullObstacle, p: V2, toward: V2) -> (f64, f64, V2) {
    let (d, t) = point_segment(p, h.a, h.b);
    let q = h.a + (h.b - h.a) * t;
    let n = if d > 1e-9 { (p - q) * (1.0 / d) } else {
        let ax = (h.b - h.a).norm();
        let n = if ax.len2() > 0.0 { ax.perp() } else { V2::new(1.0, 0.0) };
        if (toward - q).dot(n) >= 0.0 { n } else { V2::ZERO - n }
    };
    (d, t, n)
}

/// Path length from `pos` to `goal` round the end `e` of the axis (the shorter way round).
fn via(pos: V2, e: V2, goal: V2) -> f64 { pos.dist(e) + e.dist(goal) }

/// Along the side of the hull he touches: the tangent toward the shorter way round (by the end
/// it leads to, so the choice holds as he goes), pushed out if he is inside the clearance.
fn slide(h: &HullObstacle, pos: V2, dir: V2, goal: V2) -> V2 {
    let (d, t, n) = normal(h, pos, goal);
    if dir.dot(n) >= 0.0 { return dir }
    let tg = n.perp();
    let s = if t > 1e-9 && t < 1.0 - 1e-9 {
        let e = if via(pos, h.a, goal) <= via(pos, h.b, goal) { h.a } else { h.b };
        let x = (e - pos).dot(tg);
        if x.abs() > 1e-9 { x.signum() } else { 1.0 }
    } else {
        // At an end: round it the way the goal lies.
        let x = (goal - pos).dot(tg);
        if x.abs() > 1e-6 { x.signum() } else { 1.0 }
    };
    let o = tg * s;
    if d < h.r { (o + n * 0.5).norm() } else { o }
}

/// Round a hull across his way, seen from `pos` at `d` from its axis: along the edge of its
/// silhouette (grown by `STEER_M`) on the side of the shorter way.
fn round(h: &HullObstacle, pos: V2, dir: V2, goal: V2, d: f64) -> V2 {
    let rr = h.r + STEER_M;
    if d <= rr { return slide(h, pos, dir, goal) }
    let base = dir.angle();
    let (mut lo, mut hi) = ((0.0f64, h.a), (0.0f64, h.a));
    for e in [h.a, h.b] {
        let v = e - pos;
        let dc = v.len();
        if dc <= rr { return slide(h, pos, dir, goal) }
        let al = (rr / dc).asin();
        let rel = rb_core::geom::angle_diff(v.angle(), base);
        if rel - al < lo.0 { lo = (rel - al, e); }
        if rel + al > hi.0 { hi = (rel + al, e); }
    }
    let turn = if lo.1.dist(hi.1) < 1e-9 || (via(pos, lo.1, goal) - via(pos, hi.1, goal)).abs() < 1e-9 {
        if hi.0 <= -lo.0 { hi.0 } else { lo.0 }
    } else if via(pos, hi.1, goal) < via(pos, lo.1, goal) { hi.0 } else { lo.0 };
    V2::from_angle(base + turn)
}

impl Sim {
    /// Man `i` on foot heading for `goal` (his destination when `at_dest`, else a waypoint round
    /// a wall), at most `step` m this tick: None when no hull is near (his way unchanged).
    pub(super) fn hull_step(&self, hulls: &[HullObstacle], i: usize, goal: V2, at_dest: bool, step: f64) -> Option<HullStep> {
        let p = &self.w.persons[i];
        let pos = p.pos;
        if self.w.aboard_of(p.id).is_some() { return None }
        let unit = p.unit;
        let near = |h: &&HullObstacle| h.serving != Some(unit) && pos.dist_le(h.c, h.near);
        if !hulls.iter().any(|h| near(&h)) { return None }
        // A destination at the hull itself: the spot at its side nearest it.
        let (mut goal, mut at_hull) = (goal, false);
        if at_dest {
            if let Some(h) = hulls.iter().filter(near).find(|h| point_segment(goal, h.a, h.b).0 < h.r) {
                let (_, t, n) = normal(h, goal, pos);
                goal = h.a + (h.b - h.a) * t + n * (h.r + 0.05);
                at_hull = true;
            }
        }
        let to = goal - pos;
        let dist = to.len();
        if at_hull && dist < AT_HULL_M { return Some(HullStep::Arrived) }
        if dist < 1e-9 { return None }
        let dir = to * (1.0 / dist);
        // The nearest hull across his way within a few paces: round it.
        let probe = pos + dir * dist.min(LOOK_M);
        let block = hulls.iter().filter(near).filter(|h| seg_seg(pos, probe, h.a, h.b) < h.r)
            .map(|h| (point_segment(pos, h.a, h.b).0, h)).min_by(|x, y| x.0.total_cmp(&y.0));
        let mut out = match block { Some((d, h)) => round(h, pos, dir, goal, d), None => dir };
        // The step itself never takes him deeper into a footprint: turned along it, or held.
        let next = pos + out * step;
        for h in hulls.iter().filter(near) {
            let dn = point_segment(next, h.a, h.b).0;
            if dn >= h.r { continue }
            let d0 = point_segment(pos, h.a, h.b).0;
            if dn >= d0 { continue }
            let s = slide(h, pos, out, goal);
            let ds = point_segment(pos + s * step, h.a, h.b).0;
            if ds < h.r && ds < d0 - 1e-9 { return Some(HullStep::Hold) }
            out = s;
        }
        Some(HullStep::Go(out))
    }
}
