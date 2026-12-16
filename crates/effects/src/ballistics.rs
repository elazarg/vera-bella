//! Point-mass ballistics with G1 drag, aim error, bodies, walls, near misses, hand grenades.
//!
//! The horizontal path of a round is a straight ray (crosswind drift is applied as a turn of the
//! whole path at the aim range; no spin drift at M1), so people
//! are pre-filtered once per ray by their perpendicular distance to it; only those within the
//! near-miss radius are tested segment by segment. A ray is re-cast only when a wall
//! perforation deflects the round.
use std::sync::{Arc, Mutex};

use rb_core::body::{Consciousness, Mechanism, Region};
use rb_core::data::{Drag, WeaponType, WeaponTypeId};
use rb_core::geom::V3;
use rb_core::person::{NerveState, Person, Posture};
use rb_core::ports::{BallisticsModel, Hit, RoundOutcome, ShotRequest};
use rb_core::terrain::{Crossing, CrossingKind, Material};
use rb_core::{PersonId, Rng, World, V2};

use crate::params as P;

/// G1 standard drag coefficient against Mach number (the Ingalls/G1 standard projectile table
/// as tabulated in common exterior-ballistics software). Grade A as a standard.
static G1: [(f64, f64); 79] = [
    (0.00, 0.2629), (0.05, 0.2558), (0.10, 0.2487), (0.15, 0.2413), (0.20, 0.2344), (0.25, 0.2278),
    (0.30, 0.2214), (0.35, 0.2155), (0.40, 0.2104), (0.45, 0.2061), (0.50, 0.2032), (0.55, 0.2020),
    (0.60, 0.2034), (0.70, 0.2165), (0.725, 0.2230), (0.75, 0.2313), (0.775, 0.2417), (0.80, 0.2546),
    (0.825, 0.2706), (0.85, 0.2901), (0.875, 0.3136), (0.90, 0.3415), (0.925, 0.3734), (0.95, 0.4084),
    (0.975, 0.4448), (1.00, 0.4805), (1.025, 0.5136), (1.05, 0.5427), (1.075, 0.5677), (1.10, 0.5883),
    (1.125, 0.6053), (1.15, 0.6191), (1.20, 0.6393), (1.25, 0.6518), (1.30, 0.6589), (1.35, 0.6621),
    (1.40, 0.6625), (1.45, 0.6607), (1.50, 0.6573), (1.55, 0.6528), (1.60, 0.6474), (1.65, 0.6413),
    (1.70, 0.6347), (1.75, 0.6280), (1.80, 0.6210), (1.85, 0.6141), (1.90, 0.6072), (1.95, 0.6003),
    (2.00, 0.5934), (2.05, 0.5867), (2.10, 0.5804), (2.15, 0.5743), (2.20, 0.5685), (2.25, 0.5630),
    (2.30, 0.5577), (2.35, 0.5527), (2.40, 0.5481), (2.45, 0.5438), (2.50, 0.5397), (2.60, 0.5325),
    (2.70, 0.5264), (2.80, 0.5211), (2.90, 0.5168), (3.00, 0.5133), (3.10, 0.5105), (3.20, 0.5084),
    (3.30, 0.5067), (3.40, 0.5054), (3.50, 0.5040), (3.60, 0.5030), (3.70, 0.5022), (3.80, 0.5016),
    (3.90, 0.5010), (4.00, 0.5006), (4.20, 0.4998), (4.40, 0.4995), (4.60, 0.4992), (4.80, 0.4990),
    (5.00, 0.4988),
];

/// G1 drag coefficient at a Mach number (linear interpolation).
pub fn g1_cd(mach: f64) -> f64 {
    let i = G1.partition_point(|e| e.0 < mach);
    if i == 0 { return G1[0].1 }
    if i >= G1.len() { return G1[G1.len() - 1].1 }
    let (m0, c0) = G1[i - 1];
    let (m1, c1) = G1[i];
    c0 + (c1 - c0) * (mach - m0) / (m1 - m0)
}

/// G1 Cd resampled on a uniform Mach grid (step 0.01, Mach 0..5) for fast lookup.
fn cd_fast(mach: f64) -> f64 {
    use std::sync::OnceLock;
    static TAB: OnceLock<Vec<f64>> = OnceLock::new();
    let tab = TAB.get_or_init(|| (0..=500).map(|i| g1_cd(i as f64 * 0.01)).collect());
    let x = (mach * 100.0).clamp(0.0, 499.999);
    let i = x as usize;
    let f = x - i as f64;
    tab[i] + (tab[i + 1] - tab[i]) * f
}

/// Drag coefficient of a sphere against Mach number, at the Reynolds numbers of musket balls
/// in flight (1e4-1e5, below the drag crisis): ~0.47 subsonic, rising through the transonic
/// range to ~1.0 at Mach 1.2-1.5, slowly falling beyond. Grade B: the shape of the sphere data
/// of Bailey & Hiatt (1972) and the review by Miller & Bailey (1979) as commonly reproduced,
/// entered from secondary tables (verify against the papers). Checked against the Graz
/// deceleration of round balls near the muzzle (docs/07 §1.1: ~2.5 m/s per metre at 454 m/s).
static SPHERE: [(f64, f64); 15] = [
    (0.0, 0.47), (0.4, 0.48), (0.5, 0.50), (0.6, 0.53), (0.7, 0.58), (0.8, 0.66), (0.9, 0.78), (1.0, 0.90),
    (1.1, 0.97), (1.2, 1.00), (1.3, 1.01), (1.5, 1.00), (2.0, 0.97), (3.0, 0.93), (5.0, 0.92),
];

/// Sphere drag coefficient at a Mach number (linear interpolation).
pub fn sphere_cd(mach: f64) -> f64 {
    let i = SPHERE.partition_point(|e| e.0 < mach);
    if i == 0 { return SPHERE[0].1 }
    if i >= SPHERE.len() { return SPHERE[SPHERE.len() - 1].1 }
    let (m0, c0) = SPHERE[i - 1];
    let (m1, c1) = SPHERE[i];
    c0 + (c1 - c0) * (mach - m0) / (m1 - m0)
}

// (The width a bullet strikes a stem in a hedge with: rb-effects `missile::frontal_diameter_m`.)

/// Projectile constants for integration. `sphere`: pi d^2 / (8 m) of a round ball or a form-drag
/// missile, 1/m (0: the G1 law with `bc_si`); `cd`: the form-drag missile's constant coefficient
/// (0: the sphere's against Mach).
#[derive(Clone, Copy)]
pub(crate) struct Proj { bc_si: f64, mass: f64, sphere: f64, cd: f64 }
impl Proj {
    pub(crate) fn of(w: &WeaponType) -> Proj {
        match w.extra.drag {
            Drag::G1 => Proj { bc_si: w.bc_g1.v().max(0.01) * P::BC_LB_IN2_TO_KG_M2.v(), mass: w.bullet_kg.v(), sphere: 0.0, cd: 0.0 },
            Drag::Sphere { diameter_m: d } => Proj { bc_si: 1.0, mass: w.bullet_kg.v(), sphere: std::f64::consts::PI * d * d / (8.0 * w.bullet_kg.v()), cd: 0.0 },
            Drag::Form { cd, diameter_m: d } => Proj { bc_si: 1.0, mass: w.bullet_kg.v(), sphere: std::f64::consts::PI * d * d / (8.0 * w.bullet_kg.v()), cd },
        }
    }
    /// Acceleration (drag + gravity) at velocity v. Drag: a = rho pi Cd(M) / (8 BC) |v| v,
    /// BC in kg/m^2 (the G1 reference projectile has sectional density 1 lb/in^2, d = 1 in);
    /// for a sphere a = rho Cd_sphere(M) pi d^2 / (8 m) |v| v; for a form-drag missile the same
    /// with its constant Cd (docs/49 §2).
    #[inline]
    fn acc(&self, v: V3) -> V3 {
        let s = v.len();
        let k = if self.cd > 0.0 { P::AIR_DENSITY.v() * self.sphere * self.cd * s } else if self.sphere > 0.0 { P::AIR_DENSITY.v() * self.sphere * sphere_cd(s / P::SOUND_SPEED.v()) * s } else {
            P::AIR_DENSITY.v() * std::f64::consts::PI * cd_fast(s / P::SOUND_SPEED.v()) / (8.0 * self.bc_si) * s };
        V3::new(-k * v.x, -k * v.y, -k * v.z - P::GRAVITY.v())
    }
    /// One RK2 (midpoint) step of length dt.
    #[inline]
    pub(crate) fn step(&self, p: V3, v: V3, dt: f64) -> (V3, V3) {
        let a1 = self.acc(v);
        let vm = v + a1 * (0.5 * dt);
        let a2 = self.acc(vm);
        (p + vm * dt, v + a2 * dt)
    }
}

/// State of a horizontally launched round at a horizontal range (no terrain).
#[derive(Clone, Copy, Debug)]
pub struct FlightPoint {
    pub range_m: f64,
    pub tof_s: f64,
    /// Drop below the bore line, m (positive down).
    pub drop_m: f64,
    pub velocity: f64,
}

/// Fly a round launched horizontally in free air out to `range_m` (firing-table check).
pub fn flat_fire(w: &WeaponType, range_m: f64) -> FlightPoint {
    flat_fire_step(w, range_m, P::FLIGHT_STEP.v())
}

/// As [`flat_fire`] with an explicit step length (for convergence checks).
pub fn flat_fire_step(w: &WeaponType, range_m: f64, step_m: f64) -> FlightPoint {
    let pr = Proj::of(w);
    let mut p = V3::new(0.0, 0.0, 0.0);
    let mut v = V3::new(w.muzzle_v.v(), 0.0, 0.0);
    let mut t = 0.0;
    loop {
        let s = v.len();
        let dt = step_m / s.max(1.0);
        let (p1, v1) = pr.step(p, v, dt);
        if p1.x >= range_m || s < 1.0 {
            let f = ((range_m - p.x) / (p1.x - p.x).max(1e-9)).clamp(0.0, 1.0);
            return FlightPoint { range_m, tof_s: t + f * dt, drop_m: -(p.z + (p1.z - p.z) * f), velocity: (v + (v1 - v) * f).len() };
        }
        p = p1; v = v1; t += dt;
    }
}

/// Speed in clean air of a gun's round at a horizontal range, m/s (flat fire, G1 drag from its
/// `bc_g1`). For the armour model to scale penetration by the speed a round kept after cover
/// (rb-effects `cover`, docs/40 §5): the ratio of its striking speed to this is what the cover
/// took from it.
pub fn round_speed_at(r: &rb_core::platform::RoundType, range_m: f64) -> f64 {
    let pr = Proj { bc_si: r.bc_g1.v().max(0.01) * P::BC_LB_IN2_TO_KG_M2.v(), mass: r.mass_kg.v(), sphere: 0.0, cd: 0.0 };
    let (mut x, mut v) = (0.0, r.muzzle_v.v());
    while x < range_m && v > 1.0 {
        let step = P::FLIGHT_STEP.v().min(range_m - x).max(0.01);
        // horizontal drag only: the drop over a gun's ranges changes the speed by well under 1 %
        let (_, v1) = pr.step(V3::new(0.0, 0.0, 0.0), V3::new(v, 0.0, 0.0), step / v);
        v = v1.x; x += step;
    }
    v
}

/// Superelevation (rad) and time of flight against range, from one flat flight.
struct ZeroTable { step: f64, el: Vec<f64>, tof: Vec<f64> }
impl ZeroTable {
    fn build(w: &WeaponType) -> ZeroTable {
        let step = 10.0;
        // (a gun's round to `MAX_RANGE_GUN`; the entries within `MAX_RANGE` are the same)
        let max = if w.class == rb_core::data::WeaponClass::Cannon { P::MAX_RANGE_GUN.v() } else { P::MAX_RANGE.v() };
        let n = (max / step) as usize + 1;
        let pr = Proj::of(w);
        let mut el = vec![0.0; n];
        let mut tof = vec![0.0; n];
        let (mut p, mut v, mut t) = (V3::new(0.0, 0.0, 0.0), V3::new(w.muzzle_v.v(), 0.0, 0.0), 0.0);
        let mut i = 1;
        while i < n {
            let dt = P::FLIGHT_STEP.v() * 0.5 / v.len().max(1.0);
            let (p1, v1) = pr.step(p, v, dt);
            while i < n && p1.x >= i as f64 * step {
                let r = i as f64 * step;
                let f = ((r - p.x) / (p1.x - p.x).max(1e-9)).clamp(0.0, 1.0);
                let drop = -(p.z + (p1.z - p.z) * f);
                el[i] = (drop / r).atan();
                tof[i] = t + f * dt;
                i += 1;
            }
            if v1.len() < 1.0 || t > 30.0 {
                // spent before max range: extend the last value
                for j in i..n { el[j] = el[i - 1]; tof[j] = tof[i - 1]; }
                break;
            }
            p = p1; v = v1; t += dt;
        }
        ZeroTable { step, el, tof }
    }
    fn interp(tab: &[f64], step: f64, r: f64) -> f64 {
        let x = (r / step).clamp(0.0, (tab.len() - 1) as f64);
        let i = (x.floor() as usize).min(tab.len() - 2);
        let f = x - i as f64;
        tab[i] * (1.0 - f) + tab[i + 1] * f
    }
    fn el(&self, r: f64) -> f64 { Self::interp(&self.el, self.step, r) }
    fn tof(&self, r: f64) -> f64 { Self::interp(&self.tof, self.step, r) }
}

/// A person close enough to the current ray to matter.
#[derive(Clone, Copy)]
struct Cand {
    idx: usize,
    /// Along-ray coordinate of the body centre, m (from ray origin).
    s: f64,
    /// Ray interval inside the body's footprint (s_in > s_out if the ray misses it).
    s_in: f64,
    s_out: f64,
    ground: f64,
    top: f64,
    /// Height of the micro-relief fold in front of the body, m above `ground`
    /// (`Terrain::relief_mask_m`; 0 in an excavation or on terrain without micro-relief).
    relief: f64,
    /// Body reference point for near-miss distance (centre of the silhouette).
    centre: V3,
    /// The horse under the man `idx` (docs/22): its body box, not the man.
    horse: bool,
}

/// Re-used buffers for one `fire` call.
#[derive(Default)]
struct Scratch {
    cands: Vec<Cand>,
    /// (person index, closest approach m, velocity there m/s)
    near: Vec<(usize, f64, f64)>,
    /// (along-ray position, wall index) where the current ray crosses a wall's line (any height).
    walls: Vec<(f64, usize)>,
    /// Vehicles near the current ray: (platform index, along-ray position of its centre, radius
    /// of its footprint), docs/14; and a vehicle the round cannot strike (the one firing it).
    plats: Vec<(usize, f64, f64)>,
    skip_platform: Option<usize>,
    /// How far the round is followed, m (None: `P::MAX_RANGE`; a gun's round: `fire_mount`).
    max_range: Option<f64>,
    /// Below this speed a round is spent, m/s (`P::SPENT_SPEED`; slower for rockets).
    spent: f64,
    /// A shell with an impact fuze (a vehicle's HE): it bursts on the first wall it meets
    /// instead of going through (docs/14 §2).
    impact_fuze: bool,
    /// Men struck earlier in this burst who have had time to drop (`P::FALL_S`): later rounds
    /// of the burst meet them lying, whatever the world says yet.
    fallen: Vec<usize>,
}

/// Rounds of one burst or string of shots, in order, at `dt` s apart: a man struck by one of
/// them drops, and the rounds that come `P::FALL_S` or more after the one that struck him meet
/// him lying (lower and shorter along the line of fire), as in `fly`. Before 2026-12-09 every
/// round of a burst met the man standing as at the first (docs/17 §2-3). It matters for the
/// slower guns: a 1200 rounds/min burst of 15 has gone by before he is down.
struct Burst { dt: f64, struck: Vec<(usize, f64)> }
impl Burst {
    fn new(dt: f64) -> Self { Burst { dt: dt.max(0.0), struck: Vec::new() } }
    /// Set `sc.fallen` for round `k`.
    fn before(&self, k: u32, sc: &mut Scratch) {
        let t = k as f64 * self.dt;
        sc.fallen.clear();
        sc.fallen.extend(self.struck.iter().filter(|s| t - s.1 >= P::FALL_S.v()).map(|s| s.0));
    }
    /// Record the man round `k` struck.
    fn after(&mut self, k: u32, o: &RoundOutcome) {
        if let Some(h) = &o.hit {
            let v = h.victim.0 as usize;
            if !self.struck.iter().any(|s| s.0 == v) { self.struck.push((v, k as f64 * self.dt)) }
        }
    }
}
/// Interval between rounds of an automatic burst, s.
fn round_interval(wt: &WeaponType) -> f64 {
    let rpm = wt.cyclic_rpm.v();
    if rpm.is_finite() && rpm > 0.0 { 60.0 / rpm } else { wt.min_interval_s.v() }
}

/// Vehicles near a ray (origin o, unit dir d, length s_max): those whose footprint comes within
/// the near-miss radius of it.
fn build_plats(w: &World, skip: Option<usize>, o: V2, d: V2, s_max: f64, out: &mut Vec<(usize, f64, f64)>) {
    out.clear();
    if w.platforms.is_empty() { return }
    for (i, p) in w.platforms.iter().enumerate() {
        if Some(i) == skip { continue }
        let ty = w.catalogue.platform(p.ty);
        let r = 0.5 * ty.hull.length_m.hypot(ty.hull.width_m);
        let rel = p.pos - o;
        let s = rel.dot(d);
        if s < -r || s > s_max + r || d.cross(rel).abs() > r { continue }
        out.push((i, s, r));
    }
}

/// A man aboard a vehicle as a target of fire: None if he is not aboard; Some(None) enclosed
/// (the vehicle is struck, not he); Some(Some((base, height))) the part of him out of his hatch.
fn aboard_span(w: &World, p: &Person) -> Option<Option<(f64, f64)>> {
    if w.aboard.is_empty() { return None }
    w.aboard_of(p.id)?;
    let (lo, hi) = w.exposed_span(p);
    Some((hi > lo + 1e-6).then_some((lo, hi - lo)))
}

fn lying(p: &Person) -> bool {
    p.posture == Posture::Prone || p.body.dead || p.body.consciousness == Consciousness::Unconscious
}
fn body_top(p: &Person) -> f64 { if lying(p) { P::LYING_HEIGHT.v() } else { p.posture.top_m() } }
/// Height of the body's lowest point, m above datum: the ground, or the floor (fire step when
/// standing) of the excavation he is in (core `World::body_base`; a man lying is on the floor).
fn body_base(w: &World, p: &Person) -> f64 {
    if lying(p) { w.terrain.base_z(p.pos, Posture::Prone) } else { w.body_base(p) }
}
/// Is the man standing to fire from a dug position (on its fire step or floor, weapon rested
/// on the parapet)?
fn in_fire_position(w: &World, p: &Person) -> bool {
    p.posture == Posture::Standing && w.terrain.excavation_at(p.pos).is_some()
}
fn body_radius(p: &Person) -> f64 { if p.posture == Posture::Kneeling { P::BODY_RADIUS_KNEELING.v() } else { P::BODY_RADIUS_STANDING.v() } }

/// 2D ray (origin o, unit dir d) against the lying-body box: entry and exit s.
fn ray_box(o: V2, d: V2, centre: V2, facing: f64) -> (f64, f64) { ray_box_dims(o, d, centre, facing, P::LYING_LENGTH.v() * 0.5, P::LYING_WIDTH.v() * 0.5) }

/// 2D ray against a box of half length `hl` (along `facing`) and half width `hw`.
fn ray_box_dims(o: V2, d: V2, centre: V2, facing: f64, hl: f64, hw: f64) -> (f64, f64) {
    let a = V2::from_angle(facing);
    let b = a.perp();
    let rel = o - centre;
    let (ou, ow) = (rel.dot(a), rel.dot(b));
    let (du, dw) = (d.dot(a), d.dot(b));
    let mut tin = f64::NEG_INFINITY;
    let mut tout = f64::INFINITY;
    for (oo, dd, h) in [(ou, du, hl), (ow, dw, hw)] {
        if dd.abs() < 1e-12 {
            if oo.abs() > h { return (1.0, 0.0) }
        } else {
            let t1 = (-h - oo) / dd;
            let t2 = (h - oo) / dd;
            tin = tin.max(t1.min(t2));
            tout = tout.min(t1.max(t2));
        }
    }
    (tin, tout)
}

pub(crate) fn build_walls(w: &World, o: V2, d: V2, s_max: f64, out: &mut Vec<(f64, usize)>) {
    out.clear();
    let far = o + d * s_max;
    for (i, wl) in w.terrain.walls.iter().enumerate() {
        if let Some((t, _)) = rb_core::geom::seg_intersect(o, far, wl.a, wl.b) { out.push((t * s_max, i)) }
    }
}

/// First obstacle on the segment a→b of the current ray: the same answer as
/// `Terrain::crossings(a, b).first()` (ground found by the same stepping, ties to ground, then
/// to the lower wall index), without allocating and testing only the walls whose line the
/// ray crosses near this segment (`walls`, from `build_walls`; `s0..s1` is the segment's
/// along-ray extent).
pub(crate) fn first_crossing(w: &World, a: V3, b: V3, walls: &[(f64, usize)], s0: f64, s1: f64) -> Option<Crossing> {
    let tr = &w.terrain;
    let mut best: Option<Crossing> = None;
    let len = a.xy().dist(b.xy());
    let step = (tr.cell_m * 0.5).max(0.5);
    let n = ((len / step).ceil() as usize).max(1);
    for s in 1..=n {
        let t = s as f64 / n as f64;
        let p = a.lerp(b, t);
        if p.z < tr.ground(p.xy()) && !tr.cut_air(p) { best = Some(Crossing { t, kind: CrossingKind::Ground }); break }
    }
    // excavations: the walls, floor, parapet and roof of a cut (exact, not sampled)
    if let Some(t) = tr.cut_block(a, b) {
        if best.is_none_or(|c| t < c.t) { best = Some(Crossing { t, kind: CrossingKind::Ground }) }
    }
    let dir = (b.xy() - a.xy()).norm();
    for &(sw, index) in walls {
        if sw < s0 - 0.01 || sw > s1 + 0.01 { continue }
        let wl = &tr.walls[index];
        let Some((t, u)) = rb_core::geom::seg_intersect(a.xy(), b.xy(), wl.a, wl.b) else { continue };
        if best.is_some_and(|c| c.t < t || (c.t == t && !matches!(c.kind, CrossingKind::Wall { index: j, .. } if j > index))) { continue }
        let z = a.z + (b.z - a.z) * t;
        let g = tr.ground(wl.a.lerp(wl.b, u));
        let top = g + wl.height_m;
        // A round through a loophole passes the wall (docs/36 §10; as Terrain::crossings).
        if z < top && !(!tr.loopholes.is_empty() && tr.loopholes.iter().any(|l| l.passes(wl, a.xy(), b.xy(), u, z, g))) {
            let wn = (wl.b - wl.a).norm().perp();
            let cos = dir.dot(wn).abs().max(0.2);
            best = Some(Crossing { t, kind: CrossingKind::Wall { index, path_thickness_m: wl.thickness_m / cos } });
        }
    }
    best
}

fn build_cands(w: &World, shooter: Option<usize>, o: V2, d: V2, s_max: f64, nm: f64, fallen: &[usize], out: &mut Vec<Cand>) {
    out.clear();
    for (idx, p) in w.persons.iter().enumerate() {
        if Some(idx) == shooter { continue }
        let rel = p.pos - o;
        let s = rel.dot(d);
        if s < -nm || s > s_max + nm { continue }
        let lat = d.cross(rel);
        if lat.abs() >= nm { continue }
        let dropped = fallen.contains(&idx);
        let (ground, top) = match aboard_span(w, p) {
            None if dropped => (w.terrain.base_z(p.pos, Posture::Prone), P::LYING_HEIGHT.v()),
            None => (body_base(w, p), body_top(p)),
            Some(None) => continue,
            Some(Some(x)) => x,
        };
        let (s_in, s_out) = if (lying(p) || dropped) && aboard_span(w, p).is_none() {
            ray_box(o, d, p.pos, p.facing)
        } else {
            let r = body_radius(p);
            if lat.abs() < r { let h = (r * r - lat * lat).sqrt(); (s - h, s + h) } else { (1.0, 0.0) }
        };
        let relief = w.terrain.relief_mask_m(p.pos);
        out.push(Cand { idx, s, s_in, s_out, ground, top, relief, centre: p.pos.with_z(ground + top * 0.5), horse: false });
        // His horse (docs/22): a box of the horse's length and width along its heading, from
        // the belly to above the withers, centred under him.
        if !w.riders.is_empty() {
            if let Some(r) = w.mounted(p.id) {
                let ty = &r.horse.ty;
                let (s_in, s_out) = ray_box_dims(o, d, p.pos, r.horse.heading, 0.5 * ty.length_m, 0.5 * ty.width_m);
                let g = w.terrain.ground(p.pos);
                let (lo, hi) = (rb_core::mount::horse_belly_m(ty), rb_core::mount::horse_top_m(ty));
                out.push(Cand { idx, s, s_in, s_out, ground: g + lo, top: hi - lo, relief: 0.0, centre: p.pos.with_z(g + 0.5 * (lo + hi)), horse: true });
            }
        }
    }
}

/// Closest distance from point c to segment ab, and the parameter along ab.
#[inline]
fn seg_point(a: V3, b: V3, c: V3) -> (f64, f64) {
    let ab = b - a;
    let l2 = ab.dot(ab);
    let t = if l2 < 1e-12 { 0.0 } else { ((c - a).dot(ab) / l2).clamp(0.0, 1.0) };
    ((a + ab * t).dist(c), t)
}

/// Pick the struck region of an upright body from hit height fraction and lateral offset.
fn region_upright(frac: f64, lat_frac: f64, right: bool, kneeling: bool, rng: &mut Rng) -> Region {
    // Band tops as a fraction of silhouette height: [legs, pelvis, abdomen, thorax, neck] (estimate).
    let bands: [f64; 5] = if kneeling { [0.30, 0.38, 0.50, 0.75, 0.80] } else { [0.45, 0.52, 0.62, 0.82, 0.87] };
    let arm_base = if kneeling { 0.25 } else { 0.12 };
    let (arm, leg) = if right { (Region::ArmR, Region::LegR) } else { (Region::ArmL, Region::LegL) };
    let torso_level = frac >= bands[0] && frac < bands[3];
    if torso_level {
        let p_arm = arm_base + 0.6 * ((lat_frac - 0.6) / 0.4).clamp(0.0, 1.0);
        if rng.chance(p_arm) { return arm }
    }
    if frac < bands[0] { leg }
    else if frac < bands[1] { Region::Pelvis }
    else if frac < bands[2] { Region::Abdomen }
    else if frac < bands[3] { Region::Thorax }
    else if frac < bands[4] { Region::Neck }
    else { Region::Head }
}

/// Region of a lying body from the along-body coordinate u (0 = crown, 1 = feet).
/// `lat` is the absolute lateral offset of the strike from the body axis, m.
fn region_lying(u: f64, lat: f64, right: bool, rng: &mut Rng) -> Region {
    let (arm, leg) = if right { (Region::ArmR, Region::LegR) } else { (Region::ArmL, Region::LegL) };
    if u < 0.13 {
        // Head end of the box: only the central strip is head (helmeted head ~0.28 m wide);
        // either side are the shoulders and the arms of a man firing or lying with elbows out.
        // Before this split every head-end strike outside the 30 % arm draw was a head hit,
        // which made head ~27 % of all hits (vs ~20 % derived from Reister 1973). Grade D.
        if lat > P::LYING_HEAD_HALF_WIDTH.v() { return if rng.chance(0.6) { arm } else { Region::Thorax } }
        return Region::Head;
    }
    if u < 0.40 && rng.chance(0.3) { return arm }
    if u < 0.17 { Region::Neck }
    else if u < 0.40 { Region::Thorax }
    else if u < 0.50 { Region::Abdomen }
    else if u < 0.60 { Region::Pelvis }
    else { leg }
}

/// How much a man's fire departs from aimed fire, 0 (aimed) .. 1 (unaimed).
fn unaimedness(p: &Person) -> f64 {
    let s = p.nerve.suppression.max(0.0);
    let mut u = (s / (s + P::SUPPRESSION_HALF.v()) + P::STRESS_UNAIMED.v() * p.nerve.stress).clamp(0.0, 1.0);
    match p.nerve.state {
        NerveState::Steady => {}
        NerveState::Pinned => u = u.max(P::PINNED_UNAIMED.v()),
        NerveState::Shaken | NerveState::FallingBack => u = u.max(P::SHAKEN_UNAIMED.v()),
        NerveState::Broken => u = 1.0,
    }
    u
}

/// Hold error of a shooter, mrad (1 sd per axis), including the unaimed component.
/// `rested`: standing in a dug fire position with the weapon rested on the parapet.
fn sigma_hold_mrad(p: &Person, wt: &WeaponType, aim_time_s: f64, u: f64, rested: bool) -> f64 {
    let mut f = if rested {
        if wt.bipod || wt.mass_kg.v() > 8.0 { P::POSTURE_PRONE_BIPOD.v() } else { P::POSTURE_RESTED.v() }
    } else {
        match p.posture {
            Posture::Prone => if wt.bipod { P::POSTURE_PRONE_BIPOD.v() } else { 1.0 },
            Posture::Kneeling => P::POSTURE_KNEELING.v(),
            Posture::Standing => P::POSTURE_STANDING.v(),
        }
    };
    if !rested && p.posture != Posture::Prone && wt.mass_kg.v() > 8.0 { f *= P::HEAVY_WEAPON_UPRIGHT.v() }
    if p.vel.len() > P::REST_SPEED.v() { f *= P::MOVING_FACTOR.v() }
    f *= 1.0 + P::AIM_TIME_EXCESS.v() * (-aim_time_s.max(0.0) / P::AIM_TIME_TAU.v()).exp();
    f *= 1.0 + P::FATIGUE_FACTOR.v() * p.physio.fatigue.clamp(0.0, 1.0);
    f *= 1.0 + P::ARM_FACTOR.v() * (1.0 - p.body.capacities.weapon_handling());
    if p.body.consciousness != Consciousness::Alert { f *= P::IMPAIRED_FACTOR.v() }
    f *= 1.0 + P::STRESS_HOLD_FACTOR.v() * p.nerve.stress.clamp(0.0, 1.0);
    let aimed = p.skills.hold_mrad.max(0.05) * f;
    let unaimed = P::UNAIMED_MRAD.v() * u;
    (aimed * aimed + unaimed * unaimed).sqrt()
}

fn burst_step_mrad(p: &Person, wt: &WeaponType, rested: bool) -> f64 {
    if rested { return if wt.bipod { P::BURST_STEP_BIPOD.v() } else { P::BURST_STEP_PRONE.v() } }
    match p.posture {
        Posture::Prone => if wt.bipod { P::BURST_STEP_BIPOD.v() } else { P::BURST_STEP_PRONE.v() },
        Posture::Kneeling => P::BURST_STEP_KNEELING.v(),
        Posture::Standing => P::BURST_STEP_STANDING.v(),
    }
}

/// The first ballistics model: point mass with G1 drag. See the crate documentation.
/// Cached superelevation/TOF table keyed by (weapon id, muzzle velocity bits, BC bits).
type TableEntry = (WeaponTypeId, u64, u64, Arc<ZeroTable>);

pub struct PointMassBallistics {
    tables: Mutex<Vec<TableEntry>>,
}

impl Default for PointMassBallistics { fn default() -> Self { Self::new() } }

impl PointMassBallistics {
    pub fn new() -> Self { PointMassBallistics { tables: Mutex::new(Vec::new()) } }

    fn table(&self, id: WeaponTypeId, wt: &WeaponType) -> Arc<ZeroTable> {
        let (mv, bc) = (wt.muzzle_v.v().to_bits(), wt.bc_g1.v().to_bits());
        let mut g = self.tables.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = g.iter().find(|t| t.0 == id && t.1 == mv && t.2 == bc) { return t.3.clone() }
        let t = Arc::new(ZeroTable::build(wt));
        g.push((id, mv, bc, t.clone()));
        t
    }

    /// Fly one round from `muzzle` along (azimuth, elevation) and resolve what it meets.
    #[allow(clippy::too_many_arguments)]
    fn fly(&self, w: &World, shooter: usize, wt: &WeaponType, muzzle: V3, az: f64, el: f64, rng: &mut Rng, sc: &mut Scratch) -> RoundOutcome {
        let pr = Proj::of(wt);
        let nm = P::NEAR_MISS_RADIUS.v();
        // Men are searched out to the reach of this round's cue when the suppression law is on
        // (`suppress`, docs/50); the flight step still goes by `nm`.
        let far = if crate::suppress::on() { nm.max(crate::suppress::Cue::of_weapon(wt).reach_m()) } else { nm };
        let max_range = sc.max_range.unwrap_or(P::MAX_RANGE.v());
        let mut pos = muzzle;
        let mut vel = V3::new(el.cos() * az.cos(), el.cos() * az.sin(), el.sin()) * wt.muzzle_v.v();
        let mut o = pos.xy();
        let mut d = V2::from_angle(az);
        let mut s_ray = 0.0; // along current ray
        let mut s_done = 0.0; // horizontal distance flown before the current ray
        build_cands(w, Some(shooter), o, d, max_range, far, &sc.fallen, &mut sc.cands);
        build_walls(w, o, d, max_range, &mut sc.walls);
        build_plats(w, sc.skip_platform, o, d, max_range, &mut sc.plats);
        sc.near.clear();
        let mut struck: Option<rb_core::ports::PlatformStrike> = None;
        let mut hit: Option<Hit> = None;
        let mut horse: Option<rb_core::mount::HorseStrike> = None;
        // The round as cover sees it (rb-effects `cover`), found at the first wall it meets.
        let mut pen: Option<crate::cover::Penetrator> = None;
        let end: V3;
        loop {
            let speed = vel.len();
            if speed < sc.spent || s_done + s_ray > max_range || !w.terrain.contains(pos.xy()) { end = pos; break }
            let s0 = s_ray;
            // Past everyone: nothing left to hit or pass close to. Only find where the round
            // comes down (ground at segment ends, 4x longer steps; walls ignored), which is cheap.
            let clear = sc.cands.iter().all(|c| c.s + nm < s0) && sc.plats.iter().all(|c| c.1 + c.2 < s0);
            let dt = P::FLIGHT_STEP.v() / speed * if clear { 4.0 } else { 1.0 };
            let (mut p1, mut v1) = pr.step(pos, vel, dt);
            let ds = (p1.xy() - pos.xy()).len().max(1e-9);
            if clear {
                let g1 = w.ground_at(p1.xy());
                if p1.z < g1 {
                    let g0 = w.ground_at(pos.xy());
                    let f = ((pos.z - g0) / ((pos.z - g0) - (p1.z - g1)).max(1e-9)).clamp(0.0, 1.0);
                    end = pos.lerp(p1, f);
                    break;
                }
                pos = p1; vel = v1; s_ray = s0 + ds;
                continue;
            }
            // The trunks of a wood (rb-core `Terrain::stems_at`, the stems of the cell's going as
            // the scenario describes it): struck as the stems of a hedge are (`HedgeWood::draw`)
            // over this segment's path below the crowns; the segment then ends at the first
            // strike, which the round meets after anything nearer (bodies, walls) in it.
            let mut trunk: Option<(f64, u32)> = None;
            if !sc.impact_fuze {
                let mid = pos.lerp(p1, 0.5);
                if let Some((n, dm, h)) = w.terrain.stems_at(mid.xy()) {
                    let above = mid.z - w.ground_at(mid.xy());
                    if above > 0.0 && above < h {
                        let calibre = crate::missile::frontal_diameter_m(wt);
                        let field = rb_core::terrain::HedgeWood { stems_per_m2: n, stem_diam_m: dm, trunks_per_m2: 0.0, trunk_diam_m: 0.0 };
                        let (wood, strikes) = field.draw(ds, calibre, rng);
                        if strikes > 0 {
                            let f = rng.f64().max(1e-3);
                            p1 = pos.lerp(p1, f);
                            v1 = vel + (v1 - vel) * f;
                            trunk = Some((wood, strikes));
                        }
                    }
                }
            }
            let ds = (p1.xy() - pos.xy()).len().max(1e-9);
            let mut s1 = s0 + ds;
            let zat = |s: f64| pos.z + (p1.z - pos.z) * ((s - s0) / ds);

            // Earliest body struck in this segment.
            let mut body: Option<(f64, usize)> = None;
            for (ci, c) in sc.cands.iter().enumerate() {
                if c.s_in > c.s_out || c.s_out < s0 || c.s_in > s1 { continue }
                let a = c.s_in.max(s0);
                let b = c.s_out.min(s1);
                let (za, zb) = (zat(a), zat(b));
                let top = c.ground + c.top;
                let sh = if za <= top && za >= c.ground {
                    Some(a)
                } else if za > top && zb <= top {
                    Some(a + (b - a) * (za - top) / (za - zb).max(1e-12))
                } else if za < c.ground && zb >= c.ground {
                    Some(a + (b - a) * (c.ground - za) / (zb - za).max(1e-12))
                } else { None };
                if let Some(sh) = sh { if body.is_none_or(|(bs, _)| sh < bs) { body = Some((sh, ci)) } }
            }
            // A round that would strike the body below the crest of the fold of ground in front of
            // it goes into the fold instead. A round coming down steeply (close range, shooter
            // above the target) clears a fold standing RELIEF_FOLD_DIST in front of the body by
            // its descent over that distance.
            let mut fold: Option<f64> = None;
            if let Some((bs, ci)) = body {
                let c = sc.cands[ci];
                if c.relief > 0.0 {
                    let descent = ((pos.z - p1.z) / ds).max(0.0);
                    let crest = c.ground + (c.relief - descent * P::RELIEF_FOLD_DIST.v()).max(0.0);
                    if zat(bs) < crest { fold = Some(bs); body = None; }
                }
            }

            // A vehicle struck in this segment before the body (docs/14): the round ends on it.
            let mut plat: Option<(f64, rb_core::ports::PlatformStrike)> = None;
            for &(pi, ps, pr_) in &sc.plats {
                if ps + pr_ < s0 || ps - pr_ > s1 { continue }
                let pl = &w.platforms[pi];
                let ty = w.catalogue.platform(pl.ty);
                let g = w.ground_at(pl.pos);
                if let Some((f, part, face, local, dir)) = rb_core::platform::segment_hit(pl, ty, g, pos, p1) {
                    let sh = s0 + f * ds;
                    if plat.as_ref().is_none_or(|x| sh < x.0) {
                        let v_here = (vel + (v1 - vel) * f).len();
                        plat = Some((sh, rb_core::ports::PlatformStrike { platform: pl.id, shooter: PersonId(shooter as u32), part, face, local, dir_local: dir, velocity: v_here, range_m: s_done + sh, round: sc_round(w, wt), mass_kg: pr.mass, weapon: wt.name }));
                    }
                }
            }
            if let Some((ps, _)) = &plat {
                if body.is_some_and(|(bs, _)| *ps < bs) { body = None; }
                if fold.is_some_and(|f| *ps < f) { fold = None; }
                if body.is_some() { plat = None; }
            }

            // Terrain and walls before that.
            let mut stop: Option<V3> = None;
            let mut redirect = false;
            // Ask the terrain for exact crossings only if a wall line is in this segment or the
            // round is at or below ground at either end or the middle (3-point pre-check).
            let near_ground = {
                let mid = pos.lerp(p1, 0.5);
                pos.z <= w.ground_at(pos.xy()) || mid.z <= w.ground_at(mid.xy()) || p1.z <= w.ground_at(p1.xy())
                    || w.terrain.near_cut(pos.xy(), p1.xy())
            };
            let wall_here = sc.walls.iter().any(|&(sw, _)| sw >= s0 - 0.01 && sw <= s1 + 0.01);
            // Only the first crossing matters: it stops the round, or a perforation truncates
            // this segment there and the ray is re-cast from the far side.
            let first = if near_ground || wall_here { first_crossing(w, pos, p1, &sc.walls, s0, s1) } else { None };
            let first = first.filter(|cr| body.or(fold.map(|f| (f, 0))).or(plat.as_ref().map(|x| (x.0, 0))).is_none_or(|(bs, _)| s0 + cr.t * ds < bs));
            if first.is_none() { if let Some(f) = fold { stop = Some(pos.lerp(p1, (f - s0) / ds)); } }
            if first.is_none() { if let Some((ps, st)) = plat.take() { stop = Some(pos.lerp(p1, (ps - s0) / ds)); struck = Some(st); } }
            if let Some(cr) = first {
                let s_cr = s0 + cr.t * ds;
                let at = pos.lerp(p1, cr.t);
                match cr.kind {
                    CrossingKind::Ground => stop = Some(at),
                    CrossingKind::Wall { index, path_thickness_m } if crate::cover::on() => {
                        // Young's law (rb-effects `cover`, docs/40): the depth this round would
                        // reach in the material; through with the speed the law leaves it, or
                        // stopped. A hedge: its leaves as before, its stems and trunks as timber.
                        let v_here = vel + (v1 - vel) * cr.t;
                        let speed = v_here.len();
                        let material = w.terrain.walls[index].material;
                        let pen = *pen.get_or_insert_with(|| crate::cover::Penetrator::of(wt, sc_round(w, wt).map(|r| w.catalogue.round(r))));
                        let passage = if material == Material::Hedge {
                            let e = 0.5 * pr.mass * speed * speed;
                            let mut f = path_thickness_m / (material.stop_thickness_m() * e / P::STOP_REF_ENERGY.v());
                            let mut extra = 0.0;
                            if f < 1.0 && pen.kind != crate::cover::Kind::Shell {
                                let (wood, strikes) = w.terrain.hedge.draw(path_thickness_m, pen.diam_m, rng);
                                if strikes > 0 {
                                    f += wood / crate::cover::depth_m(Material::Timber, &pen, speed).max(1e-9);
                                    extra = strikes as f64 * rb_core::terrain::STEM_DEFLECT.v().powi(2);
                                }
                            }
                            match crate::cover::pass_share(Material::Timber, &pen, speed, if pen.kind == crate::cover::Kind::Shell { 1.0 } else { f }) {
                                crate::cover::Passage::Through { v, yaw_sd } => crate::cover::Passage::Through { v, yaw_sd: (yaw_sd * yaw_sd + extra).sqrt() },
                                x => x,
                            }
                        } else { crate::cover::pass(material, &pen, speed, path_thickness_m) };
                        match passage {
                            crate::cover::Passage::Through { v: sp, yaw_sd: sd } if !sc.impact_fuze => {
                                let h0 = v_here.xy().len();
                                let az2 = v_here.y.atan2(v_here.x) + rng.gauss(0.0, sd);
                                let el2 = v_here.z.atan2(h0) + rng.gauss(0.0, sd);
                                v1 = V3::new(el2.cos() * az2.cos(), el2.cos() * az2.sin(), el2.sin()) * sp;
                                p1 = at + v1 * (0.01 / sp.max(1e-9));
                                s1 = s_cr;
                                body = None;
                                let _ = plat.take();
                                redirect = true;
                            }
                            _ => stop = Some(at),
                        }
                    }
                    CrossingKind::Wall { index, path_thickness_m } => {
                        let v_here = vel + (v1 - vel) * cr.t;
                        let e = 0.5 * pr.mass * v_here.dot(v_here);
                        let material = w.terrain.walls[index].material;
                        let stop_m = material.stop_thickness_m() * e / P::STOP_REF_ENERGY.v();
                        let mut lost = path_thickness_m / stop_m;
                        let mut sd = P::PEN_DEFLECT_MRAD.v() * 1e-3 * lost;
                        // A hedge: the stems and trunks the round strikes on its way through
                        // (rb-core `HedgeWood`), each costing it the wood it goes through and
                        // turning it.
                        if material == Material::Hedge && lost < 1.0 && !sc.impact_fuze {
                            let calibre = crate::missile::frontal_diameter_m(wt);
                            let (wood, strikes) = w.terrain.hedge.draw(path_thickness_m, calibre, rng);
                            if strikes > 0 {
                                lost += wood / (Material::Timber.stop_thickness_m() * e / P::STOP_REF_ENERGY.v());
                                let turn = rb_core::terrain::STEM_DEFLECT.v();
                                sd = (sd * sd + strikes as f64 * turn * turn).sqrt();
                            }
                        }
                        let stopped = if material == Material::Hedge { lost >= 1.0 } else { path_thickness_m >= stop_m };
                        if stopped || sc.impact_fuze { stop = Some(at) } else {
                        let k = (1.0 - lost).max(0.0).sqrt();
                        // Deflect the residual velocity and restart the ray from the far face.
                        let (h0, sp) = (v_here.xy().len(), v_here.len() * k);
                        let az2 = v_here.y.atan2(v_here.x) + rng.gauss(0.0, sd);
                        let el2 = v_here.z.atan2(h0) + rng.gauss(0.0, sd);
                        v1 = V3::new(el2.cos() * az2.cos(), el2.cos() * az2.sin(), el2.sin()) * sp;
                        // Restart just past the wall's centre line so it is not crossed again.
                        p1 = at + v1 * (0.01 / sp.max(1e-9));
                        s1 = s_cr;
                        body = None;
                        let _ = plat.take();
                        redirect = true;
                        }
                    }
                }
            }

            let s_end = if let Some(st) = stop { s0 + (st.xy() - pos.xy()).len() } else if let Some((bs, _)) = body { bs } else { s1 };
            let seg_end = if let Some(st) = stop { st } else if let Some((bs, _)) = body { let f = (bs - s0) / ds; pos.lerp(p1, f) } else { p1 };

            // Near misses along [pos, seg_end] (felt by men; a horse's are its rider's).
            for c in &sc.cands {
                if c.horse || c.s < s0 - far || c.s > s_end + far { continue }
                let (dist, t) = seg_point(pos, seg_end, c.centre);
                if dist >= far { continue }
                let vh = (vel + (v1 - vel) * (t * (s_end - s0) / ds).clamp(0.0, 1.0)).len();
                match sc.near.iter_mut().find(|n| n.0 == c.idx) {
                    Some(n) => if dist < n.1 { n.1 = dist; n.2 = vh },
                    None => sc.near.push((c.idx, dist, vh)),
                }
            }

            if let Some(st) = stop { end = st; break }
            if let Some((bs, ci)) = body {
                let c = sc.cands[ci];
                let f = (bs - s0) / ds;
                let at = pos.lerp(p1, f);
                let v_hit = (vel + (v1 - vel) * f).len();
                let victim = &w.persons[c.idx];
                // A horse struck (docs/22): where along it and how high; the kernel draws the wound.
                if c.horse {
                    if let Some(r) = w.rider(victim.id) {
                        let along = 0.5 + (at.xy() - victim.pos).dot(V2::from_angle(r.horse.heading)) / r.horse.ty.length_m.max(0.1);
                        horse = Some(rb_core::mount::HorseStrike { rider: victim.id, shooter: PersonId(shooter as u32), along: along.clamp(0.0, 1.0),
                            height: ((at.z - c.ground) / c.top.max(0.1)).clamp(0.0, 1.0), energy_j: 0.5 * pr.mass * v_hit * v_hit, range_m: s_done + bs });
                    }
                    end = at;
                    break;
                }
                let rel = at.xy() - victim.pos;
                let right_v = V2::from_angle(victim.facing - std::f64::consts::FRAC_PI_2);
                let right = rel.dot(right_v) > 0.0;
                let region = if lying(victim) || (sc.fallen.contains(&c.idx) && aboard_span(w, victim).is_none()) {
                    let half = P::LYING_LENGTH.v() * 0.5;
                    let u = ((half - rel.dot(V2::from_angle(victim.facing))) / (2.0 * half)).clamp(0.0, 1.0);
                    region_lying(u, rel.dot(right_v).abs(), right, rng)
                } else {
                    let frac = ((at.z - c.ground) / c.top).clamp(0.0, 1.0);
                    let lat_frac = (rel.len() / body_radius(victim)).clamp(0.0, 1.0);
                    region_upright(frac, lat_frac, right, victim.posture == Posture::Kneeling, rng)
                };
                // A dead body stops the round but is no longer a man hit: nothing is reported or
                // counted, and the corpse gathers no wounds (a burst or a shell among the fallen
                // used to log "X hits Y" on a man minutes dead).
                if !victim.body.dead {
                    hit = Some(Hit {
                        shooter: PersonId(shooter as u32),
                        victim: victim.id,
                        region,
                        mechanism: Mechanism::Bullet,
                        energy_j: 0.5 * pr.mass * v_hit * v_hit,
                        velocity: v_hit,
                        range_m: s_done + bs,
                    });
                }
                end = at;
                break;
            }
            // A trunk struck at the end of the segment: stopped in it, or through it (or glancing
            // off it) with the energy left and turned.
            if let Some((wood, strikes)) = trunk.filter(|_| !redirect && crate::cover::on()) {
                // The trunk as timber by Young's law (rb-effects `cover`, docs/40).
                let speed = v1.len();
                let pen = *pen.get_or_insert_with(|| crate::cover::Penetrator::of(wt, sc_round(w, wt).map(|r| w.catalogue.round(r))));
                let f = wood / crate::cover::depth_m(Material::Timber, &pen, speed).max(1e-9);
                let crate::cover::Passage::Through { v: sp, yaw_sd } = crate::cover::pass_share(Material::Timber, &pen, speed, f) else { end = p1; break };
                let sd = (yaw_sd * yaw_sd + strikes as f64 * rb_core::terrain::STEM_DEFLECT.v().powi(2)).sqrt();
                let h0 = v1.xy().len();
                let az2 = v1.y.atan2(v1.x) + rng.gauss(0.0, sd);
                let el2 = v1.z.atan2(h0) + rng.gauss(0.0, sd);
                v1 = V3::new(el2.cos() * az2.cos(), el2.cos() * az2.sin(), el2.sin()) * sp;
                redirect = true;
            } else if let Some((wood, strikes)) = trunk.filter(|_| !redirect) {
                let e = 0.5 * pr.mass * v1.dot(v1);
                let lost = wood / (Material::Timber.stop_thickness_m() * e / P::STOP_REF_ENERGY.v());
                if lost >= 1.0 { end = p1; break }
                let k = (1.0 - lost).max(0.0).sqrt();
                let sd = (strikes as f64).sqrt() * rb_core::terrain::STEM_DEFLECT.v();
                let (h0, sp) = (v1.xy().len(), v1.len() * k);
                let az2 = v1.y.atan2(v1.x) + rng.gauss(0.0, sd);
                let el2 = v1.z.atan2(h0) + rng.gauss(0.0, sd);
                v1 = V3::new(el2.cos() * az2.cos(), el2.cos() * az2.sin(), el2.sin()) * sp;
                redirect = true;
            }
            pos = p1;
            vel = v1;
            if redirect {
                s_done += s1;
                s_ray = 0.0;
                o = pos.xy();
                d = vel.xy().norm();
                build_cands(w, Some(shooter), o, d, (max_range - s_done).max(0.0), far, &sc.fallen, &mut sc.cands);
                build_walls(w, o, d, (max_range - s_done).max(0.0), &mut sc.walls);
                build_plats(w, sc.skip_platform, o, d, (max_range - s_done).max(0.0), &mut sc.plats);
            } else {
                s_ray = s1;
            }
        }
        let victim = hit.as_ref().map(|h| h.victim.0 as usize);
        let near = sc.near.iter()
            .filter(|n| Some(n.0) != victim && n.1 < far)
            .map(|n| (PersonId(n.0 as u32), n.1, n.2 > P::SOUND_SPEED.v()))
            .collect();
        RoundOutcome { hit, end: Some(end), near, platform: struck, horse }
    }

    /// Fragments of a grenade bursting at `at` (ground point). Public for tests and for
    /// other explosive sources of similar size.
    pub fn detonate(&self, w: &World, thrower: PersonId, at: V2, rng: &mut Rng) -> Vec<RoundOutcome> {
        self.detonate_with(w, thrower, at, &grenade_frag(), rng)
    }

    /// Fragments of a burst of `frag` at `at` (ground point): a grenade (`detonate`), or a
    /// shell of area fire (a munition's `FragSpec`, rb-core `Munition`). `thrower` is the man who
    /// answers for it (the hits are his side's).
    pub fn detonate_with(&self, w: &World, thrower: PersonId, at: V2, frag: &rb_core::data::FragSpec, rng: &mut Rng) -> Vec<RoundOutcome> {
        // A grenade that lands in an open cut falls to its floor and bursts there, its fragments
        // contained by the walls; one landing on log cover bursts on top of it (FM 5-15, 1944:
        // overhead cover against grenades and shell splinters; grade C/D).
        let floor = w.ground_at(at) - w.terrain.burst_base(at);
        let burst = at.with_z(w.terrain.burst_base(at) + frag.burst_height_m.v());
        let mut summary = RoundOutcome { hit: None, end: Some(burst), near: Vec::new(), platform: None, horse: None };
        let mut out = Vec::new();
        let rmax = frag.radius_m.v();
        for p in &w.persons {
            if p.pos.dist(at) > rmax { continue }
            let (g, top) = match aboard_span(w, p) { None => (body_base(w, p), body_top(p)), Some(None) => continue, Some(Some(x)) => x };
            let mut centre = p.pos.with_z(g + top * 0.5);
            let mut sight = w.terrain.sight(burst, centre);
            // A man in a cut, or a burst in one: the walls may hide part of him. Test four heights
            // up his body; he takes fragments on the visible fraction of his presented area, the
            // top of him (the walls hide the bottom).
            let mut shown = 1.0;
            let cut = floor > 0.0 || w.terrain.excavation_at(p.pos).is_some();
            if cut {
                let (mut n, mut tau, mut zsum) = (0, 0.0, 0.0);
                for f in [0.2, 0.45, 0.7, 0.92] {
                    let q = p.pos.with_z(g + top * f);
                    let s = w.terrain.sight(burst, q);
                    if !s.blocked { n += 1; tau += s.transmittance; zsum += q.z; }
                }
                shown = n as f64 / 4.0;
                if n > 0 { centre = p.pos.with_z(zsum / n as f64); sight = rb_core::terrain::Sight { blocked: false, transmittance: tau / n as f64 }; }
                else { sight = rb_core::terrain::Sight { blocked: true, transmittance: 0.0 }; }
            }
            // On open ground the micro-relief masks the lowest part of him (`relief_masked_m`).
            let masked = if cut { 0.0 } else { relief_masked_m(w, at, p.pos, frag.burst_height_m.v()) };
            if masked > 0.0 {
                shown *= ((top - masked) / top).clamp(0.0, 1.0);
                if shown <= 0.0 { sight = rb_core::terrain::Sight { blocked: true, transmittance: 0.0 }; }
            }
            let r = burst.dist(centre).max(0.5);
            if r > rmax { continue }
            let mut hits = 0;
            if !sight.blocked {
                let to_burst = at - p.pos;
                let cos_d = if to_burst.len() > 1e-6 { to_burst.norm().dot(V2::from_angle(p.facing)) } else { 0.0 };
                let area = if lying(p) {
                    let sin_d = (1.0 - cos_d * cos_d).max(0.0).sqrt();
                    (P::LYING_LENGTH.v() * sin_d + P::LYING_WIDTH.v() * cos_d.abs()) * P::LYING_HEIGHT.v() * 0.9
                } else { p.posture.frontal_area_m2() } * shown;
                let lambda = (frag.count.v() * area / (4.0 * std::f64::consts::PI * r * r) * sight.transmittance).min(50.0);
                hits = poisson(lambda, rng);
                // lowest visible point, as a fraction of his height
                let low = if cut { 1.0 - shown } else { masked / top }.clamp(0.0, 0.95);
                // (fragments into a dead body are absorbed, not reported: as for bullets)
                for _ in 0..if p.body.dead { 0 } else { hits } {
                    let m = frag.mass_median_kg.v() * rng.gauss(0.0, frag.mass_logsd.v()).exp();
                    let decay = frag.decay_m.v() * (m / frag.mass_median_kg.v()).cbrt();
                    let v = frag.v0_mps.v() * (-r / decay).exp();
                    let e = (0.5 * m * v * v).clamp(1.0, frag.e_max_j.v());
                    out.push(RoundOutcome {
                        hit: Some(Hit {
                            shooter: thrower, victim: p.id, region: frag_region(p, at, low, rng), mechanism: Mechanism::Fragment,
                            energy_j: e, velocity: (2.0 * e / m).sqrt(), range_m: r,
                        }),
                        end: Some(centre),
                        near: Vec::new(),
                        platform: None,
                        horse: None,
                    });
                }
            }
            if hits == 0 && r <= P::BLAST_NEAR.v() { summary.near.push((p.id, r, false)) }
        }
        out.insert(0, summary);
        out
    }
}

/// Height up a man at `p` (m above his ground) below which a grenade lying at `at` cannot
/// reach him for the micro-relief of open ground (core `Terrain::relief_mask_m`).
///
/// A grenade bursts where it lies, its centre a few centimetres up (BURST_HEIGHT), so its
/// fragments reach a man only along lines that clear every fold of ground between: the fold
/// the grenade lies in, and the fold in front of the man (the one that masks him from grazing
/// rifle fire, RELIEF_FOLD_DIST in front of him; at under twice that distance both stand
/// halfway). Each crest of height c at distance x from the burst, r to the man, hides him up
/// to z = h + (c - h) r / x above his ground, h the burst height (level ground). This is why a
/// man lying flat is the classic protection against a ground burst (FM 23-30, 1944, and FM 21-100:
/// hit the ground at "Grenade!"; the shift to air bursts and proximity fuzes was made because
/// ground bursts spend their side spray on the ground's irregularities; grade C/D for the
/// effect, D for the fold heights).
fn relief_masked_m(w: &World, at: V2, p: V2, h: f64) -> f64 {
    let r = at.dist(p);
    if r < 1e-6 { return 0.0 }
    let x = P::RELIEF_FOLD_DIST.v().min(0.5 * r);
    let at_burst = if w.terrain.excavation_at(at).is_some() { 0.0 } else { w.terrain.relief_mask_m(at) };
    let at_man = w.terrain.relief_mask_m(p);
    let hide = |c: f64, x: f64| if c > h { h + (c - h) * r / x } else { 0.0 };
    hide(at_burst, x).max(hide(at_man, r - x)).max(0.0)
}

/// The fragment data of the hand grenade (the FRAG_* and BURST_HEIGHT parameters).
pub fn grenade_frag() -> rb_core::data::FragSpec {
    rb_core::data::FragSpec { count: P::FRAG_COUNT, mass_median_kg: P::FRAG_MASS_MEDIAN, mass_logsd: P::FRAG_MASS_LOGSD, v0_mps: P::FRAG_V0, decay_m: P::FRAG_DECAY_M, e_max_j: P::FRAG_E_MAX, burst_height_m: P::BURST_HEIGHT, radius_m: P::FRAG_RADIUS }
}

/// Knuth's Poisson sampler (lambda is capped at 50 by the caller).
fn poisson(lambda: f64, rng: &mut Rng) -> u32 {
    if lambda <= 0.0 { return 0 }
    let l = (-lambda).exp();
    let mut k = 0;
    let mut p = 1.0;
    loop {
        p *= rng.f64();
        if p <= l || k >= 200 { return k }
        k += 1;
    }
}

/// Region struck by a fragment from a grenade lying at `at`: a point drawn uniformly on the
/// part of him that the burst sees, resolved by the same body geometry as a bullet's strike
/// (`region_upright`, `region_lying`). Fragments from a grenade on the ground arrive nearly level,
/// so on an upright man the point is uniform in height above `low` (the lowest visible point, a
/// fraction of his height: micro-relief or the wall of a cut below it) and across his width; on
/// a man lying it is where a level line from the burst, uniform across the width he presents,
/// enters his body box (his head and shoulders when the burst is ahead of him, his feet when it
/// is behind). Hit location follows exposure, not the weapon: bullet and fragment hits fall
/// alike over the exposed body (ORO-T-160 pp. 7-8, docs/03 §4 row 17, grade C). Before
/// 2026-12-08 fixed region weights by posture were used (grade D), with thorax 0.20-0.25 of hits
/// for every posture.
fn frag_region(p: &Person, at: V2, low: f64, rng: &mut Rng) -> Region {
    if !lying(p) {
        let right = rng.chance(0.5);
        let frac = low + (1.0 - low) * rng.f64();
        return region_upright(frac, rng.f64(), right, p.posture == Posture::Kneeling, rng);
    }
    let rel0 = p.pos - at;
    let d = if rel0.len() > 1e-6 { rel0.norm() } else { V2::from_angle(rng.f64() * std::f64::consts::TAU) };
    let axis = V2::from_angle(p.facing);
    let (c, sn) = (d.dot(axis).abs(), d.cross(axis).abs());
    let hw = 0.5 * (P::LYING_LENGTH.v() * sn + P::LYING_WIDTH.v() * c);
    let o = p.pos - d * 10.0 + d.perp() * (hw * (2.0 * rng.f64() - 1.0));
    let (tin, tout) = ray_box(o, d, p.pos, p.facing);
    let e = if tin <= tout { o + d * tin } else { p.pos };
    let rel = e - p.pos;
    let half = P::LYING_LENGTH.v() * 0.5;
    let u = ((half - rel.dot(axis)) / (2.0 * half)).clamp(0.0, 1.0);
    let right_v = V2::from_angle(p.facing - std::f64::consts::FRAC_PI_2);
    region_lying(u, rel.dot(right_v).abs(), rel.dot(right_v) > 0.0, rng)
}

/// Where a hand-thrown object aimed at `at` lands: range limited by posture and arm
/// capacity, Gaussian error per axis growing with distance, skill and unaimedness, stopped by a
/// tall wall in the way. Shared by fragmentation and smoke grenades.
pub fn throw_landing(w: &World, thrower: PersonId, at: V2, rng: &mut Rng) -> V2 {
    let p = w.person(thrower);
    let caps = &p.body.capacities;
    let posture_f = match p.posture { Posture::Standing => 1.0, Posture::Kneeling => P::GRENADE_KNEELING.v(), Posture::Prone => P::GRENADE_PRONE.v() };
    let max = P::GRENADE_MAX_RANGE.v() * posture_f * (0.3 + 0.7 * caps.arm_left.max(caps.arm_right).clamp(0.0, 1.0));
    let d = at - p.pos;
    let target = if d.len() > max { p.pos + d.norm() * max } else { at };
    let dist = target.dist(p.pos);
    let u = unaimedness(p);
    let skill = (0.5 + 0.5 * p.skills.hold_mrad).clamp(0.5, 3.0);
    let sd = P::GRENADE_ERR_FRAC.v() * dist + P::GRENADE_ERR_BASE.v() * skill + P::GRENADE_ERR_UNAIMED.v() * u;
    let mut land = target + V2::new(rng.gauss(0.0, sd), rng.gauss(0.0, sd));
    // A tall wall in the way stops the throw; the grenade drops on the thrower's side.
    let g0 = w.ground_at(p.pos);
    let mut first: Option<f64> = None;
    for wl in &w.terrain.walls {
        if let Some((t, uu)) = rb_core::geom::seg_intersect(p.pos, land, wl.a, wl.b) {
            let top = w.ground_at(wl.a.lerp(wl.b, uu)) + wl.height_m;
            if top - g0 > P::GRENADE_WALL_BLOCK.v() && first.is_none_or(|f| t < f) { first = Some(t) }
        }
    }
    if let Some(t) = first {
        let full = land - p.pos;
        let back = (full.len() * t - 1.0).max(0.0);
        land = p.pos + full.norm() * back;
    }
    w.terrain.clamp(land)
}

/// Speed below which a round of this weapon is spent: `P::SPENT_SPEED`, or for a slow
/// anti-tank projectile (a rocket, a recoilless bomb) a third of its muzzle velocity (docs/14);
/// with the pack switch `SPENT_BY_ENERGY`, by energy over frontal area (rb-effects `missile`,
/// docs/49 §1).
fn spent_speed(wt: &WeaponType) -> f64 { crate::missile::spent_speed(wt) }

/// The round with terminal data a weapon fires (a gun's round is found by its synthetic id).
fn sc_round(w: &World, wt: &WeaponType) -> Option<rb_core::platform::RoundTypeId> {
    if let Some(i) = w.catalogue.rounds.iter().position(|r| r.name == wt.name) { return Some(rb_core::platform::RoundTypeId(i as u16)) }
    let id = w.catalogue.find(wt.name)?;
    w.catalogue.round_of_weapon(id)
}

/// Battle-sight zero of a weapon: its catalogue value, or the crate default if the catalogue
/// gives none (zero, negative or not finite).
pub fn battle_zero_m(wt: &WeaponType) -> f64 {
    let z = wt.battle_zero_m.v();
    if z.is_finite() && z > 0.0 { z } else { P::BATTLE_SIGHT_ZERO.v() }
}

impl BallisticsModel for PointMassBallistics {
    fn fire_mount(&self, w: &World, req: &rb_core::ports::MountShot, rng: &mut Rng) -> Vec<RoundOutcome> {
        if req.rounds == 0 { return Vec::new() }
        let wt = &req.weapon;
        let zt = self.table(req.weapon_id, wt);
        let dxy = req.aim.xy() - req.muzzle.xy();
        let range = dxy.len().max(1.0);
        let az0 = dxy.y.atan2(dxy.x);
        let el_los = (req.aim.z - req.muzzle.z).atan2(range);
        // The layer sets the sight for the range he estimates; the error of that estimate puts
        // the round short or over (docs/14 §4).
        let sight_el = zt.el(req.range_est_m.max(1.0));
        let sd = (req.sd_mrad.powi(2) + wt.dispersion_mrad.v().powi(2)).sqrt() * 1e-3;
        let max_range = (range + 500.0).max(P::MAX_RANGE.v()).min(P::MAX_RANGE_GUN.v().max(P::MAX_RANGE.v()));
        let mut sc = Scratch { spent: spent_speed(wt), skip_platform: Some(req.platform.0 as usize), impact_fuze: req.impact_fuze, max_range: Some(max_range), ..Default::default() };
        let (bh, bv) = (rng.gauss(0.0, sd), rng.gauss(0.0, sd));
        let (mut wh, mut wv) = (0.0, 0.0);
        let mut out = Vec::with_capacity(req.rounds as usize);
        let mut burst = Burst::new(round_interval(wt));
        for k in 0..req.rounds {
            if k > 0 { wh += rng.gauss(0.0, req.burst_step_mrad * 1e-3); wv += rng.gauss(0.0, req.burst_step_mrad * 1e-3); }
            let d = wt.dispersion_mrad.v() * 1e-3;
            let az = az0 + bh + wh + rng.gauss(0.0, d);
            let el = el_los + sight_el + bv + wv + rng.gauss(0.0, d);
            burst.before(k, &mut sc);
            let o = self.fly(w, req.shooter.0 as usize, wt, req.muzzle, az, el, rng, &mut sc);
            burst.after(k, &o);
            out.push(o);
        }
        out
    }

    fn fire(&self, w: &World, req: &ShotRequest, rng: &mut Rng) -> Vec<RoundOutcome> {
        let si = req.shooter.0 as usize;
        let Some(shooter) = w.persons.get(si) else { return Vec::new() };
        let Some(ws) = shooter.kit.weapon.as_ref() else { return Vec::new() };
        if req.rounds == 0 { return Vec::new() }
        let wt = w.catalogue.weapon(ws.ty);
        let zt = self.table(ws.ty, wt);
        // Feet on the ground, or on the floor / fire step of his excavation.
        let g0 = w.body_base(shooter);
        let rested = in_fire_position(w, shooter);
        // The muzzle is ~0.7 m in front of the eye (rifle length plus arm), so a body lying beside or
        // behind the shooter cannot be "hit" at the start of the path (grade D geometry).
        let fwd = (req.aim.xy() - shooter.pos).norm();
        // (A musket's muzzle reaches farther: `WeaponExtra::muzzle_ahead_m`.)
        let muzzle = (shooter.pos + fwd * wt.extra.muzzle_ahead_m.map_or(0.7, |m| m.v())).with_z(g0 + (shooter.posture.eye_height_m() - P::MUZZLE_BELOW_EYE.v()).max(0.2));
        let dxy = req.aim.xy() - muzzle.xy();
        let range = dxy.len().max(1.0);
        // Crosswind drift (Didion's lag rule, exact for a point mass in a uniform crosswind:
        // drift = crosswind x (time of flight - range / muzzle velocity); grade A). The shooter
        // makes no allowance: battle sight is held on the target in the fire fight (grade D).
        // Taken at the aim range, as a turn of the whole path.
        // A weapon aimed by elevation flies the arc of its launch angle (rb-effects `missile`).
        let arc = crate::missile::by_elevation(wt).then(|| crate::missile::arc_table(wt));
        let tof = |r: f64| arc.as_ref().map_or_else(|| zt.tof(r), |a| a.tof(r));
        let lag = (tof(range) - range / wt.muzzle_v.v().max(1.0)).max(0.0);
        let az0 = dxy.y.atan2(dxy.x) + w.wind.dot(V2::from_angle(dxy.y.atan2(dxy.x)).perp()) * lag / range;
        let el_los = (req.aim.z - muzzle.z).atan2(range);
        // In a fight (under fire, or knowing of an enemy; P::COMBAT_UNAIMED): never range-standard aimed fire.
        let combat = shooter.belief.under_fire_at.is_some_and(|t0| w.t - t0 <= P::COMBAT_WINDOW_S.v())
            || shooter.belief.contacts.iter().any(|c| c.side.is_some_and(|s| s != shooter.side) && !c.down);
        let u = if combat { unaimedness(shooter).max(P::COMBAT_UNAIMED.v()) } else { unaimedness(shooter) };

        // Range estimate -> sight setting / holdover (vertical error growing with range).
        let sd_re = (P::RANGE_EST_BASE.v() - P::RANGE_EST_SKILL.v() * shooter.skills.fieldcraft.clamp(0.0, 1.0)) * (1.0 + u);
        let r_est = range * rng.gauss(0.0, sd_re).exp();
        let zero = battle_zero_m(wt);
        let keep_battle_sight = r_est <= P::BATTLE_SIGHT_MAX.v().max(zero + P::BATTLE_SIGHT_MARGIN.v());
        // By elevation: the launch angle for the range he judges, whatever his state (he has no
        // battle sight to hold); the error of his judgment puts the missile short or over, along
        // the line of fire, by the arc's own geometry (docs/49 §3).
        // A sight kept set (docs/42 §29.4; rb-core `WeaponState::sight_m`, set by order or by the
        // man, rb-doctrine `fire_order`): the path of that setting, whatever the range now; the
        // judgment drawn above is not used (drawn still, so that the draws that follow are the
        // same). None: sighted from the judgment, as before.
        let sight_el = if let Some(a) = &arc { a.el(r_est) } else if let Some(s) = ws.sight_m.filter(|s| *s > 0.0) { zt.el(s) } else if !keep_battle_sight && u < 0.5 { zt.el(r_est) } else { zt.el(zero) };

        // Lead error against a moving target near the aim point.
        let mut sd_lead = 0.0;
        if req.aimed_at_contact {
            let tgt = w.persons.iter().enumerate()
                .filter(|(i, p)| *i != si && p.pos.dist(req.aim.xy()) < P::LEAD_MATCH_RADIUS.v())
                .min_by(|a, b| a.1.pos.dist(req.aim.xy()).total_cmp(&b.1.pos.dist(req.aim.xy())));
            if let Some((_, t)) = tgt {
                let v_perp = dxy.norm().cross(t.vel).abs();
                sd_lead = P::LEAD_ERROR_FRAC.v() * v_perp * (tof(range) + P::VISUOMOTOR_DELAY_S.v()) / range;
            }
        }
        let sd_w = wt.dispersion_mrad.v() * 1e-3;
        // Scatter left from swinging onto this point (P::SWING_ERR_FRAC), settling as the hold.
        let swing = |t_on: f64| P::SWING_ERR_FRAC.v() * req.swing_rad.abs() * (-t_on.max(0.0) / P::AIM_TIME_TAU.v()).exp();
        let mut sc = Scratch { spent: spent_speed(wt), ..Default::default() };
        let mut out = Vec::with_capacity(req.rounds as usize);
        if wt.automatic && req.rounds > 1 {
            // One aim error for the burst, a random walk per round, weapon dispersion per round.
            let sd_aim = ((sigma_hold_mrad(shooter, wt, req.aim_time_s, u, rested) * 1e-3).powi(2) + sd_lead * sd_lead + swing(req.swing_age_s).powi(2)).sqrt();
            let (bh, bv) = (rng.gauss(0.0, sd_aim), rng.gauss(0.0, sd_aim));
            let step = burst_step_mrad(shooter, wt, rested) * 1e-3 * (1.0 + u);
            // Climb per round: small on a bipod or rest; from the shoulder or hip, by the recoil
            // (P::BURST_CLIMB_RECOIL, ORO-T-160: only the first round of a burst is directed).
            // A gun with a bipod that is not on the move is fired from it, set on the ground, a
            // bank, a wall or the hedge in front of the gunner (grade D: the light MG and the BAR
            // are fired from the hip or shoulder in the assault, otherwise from the bipod).
            let supported = rested || (wt.bipod && (shooter.posture == Posture::Prone || shooter.vel.len() <= P::REST_SPEED.v()));
            let climb = if supported { P::BURST_CLIMB.v() * step } else {
                P::BURST_CLIMB_RECOIL.v() * 1e-3 * wt.bullet_kg.v() * wt.muzzle_v.v() / wt.mass_kg.v().max(1.0)
            };
            let (mut wh, mut wv) = (0.0, 0.0);
            let mut burst = Burst::new(round_interval(wt));
            for k in 0..req.rounds {
                if k > 0 {
                    wh += rng.gauss(0.0, step);
                    wv += rng.gauss(climb, step);
                }
                let az = az0 + bh + wh + rng.gauss(0.0, sd_w);
                let el = el_los + sight_el + bv + wv + rng.gauss(0.0, sd_w);
                burst.before(k, &mut sc);
                let o = self.fly(w, si, wt, muzzle, az, el, rng, &mut sc);
                burst.after(k, &o);
                out.push(o);
            }
        } else {
            let mut burst = Burst::new(wt.min_interval_s.v());
            for k in 0..req.rounds {
                let t_aim = if k == 0 { req.aim_time_s } else { wt.min_interval_s.v() };
                let sd_h = sigma_hold_mrad(shooter, wt, t_aim, u, rested) * 1e-3;
                let sw = swing(req.swing_age_s + k as f64 * wt.min_interval_s.v());
                let sd = (sd_h * sd_h + sd_w * sd_w + sd_lead * sd_lead + sw * sw).sqrt();
                let az = az0 + rng.gauss(0.0, sd);
                let el = el_los + sight_el + rng.gauss(0.0, sd);
                burst.before(k, &mut sc);
                let o = self.fly(w, si, wt, muzzle, az, el, rng, &mut sc);
                burst.after(k, &o);
                out.push(o);
            }
        }
        out
    }

    fn grenade(&self, w: &World, thrower: PersonId, at: V2, rng: &mut Rng) -> (V2, Vec<RoundOutcome>) {
        let land = throw_landing(w, thrower, at, rng);
        (land, self.detonate(w, thrower, land, rng))
    }
    fn land(&self, w: &World, thrower: PersonId, at: V2, rng: &mut Rng) -> V2 { throw_landing(w, thrower, at, rng) }
    fn burst(&self, w: &World, thrower: PersonId, land: V2, rng: &mut Rng) -> Vec<RoundOutcome> { self.detonate(w, thrower, land, rng) }
    fn shell(&self, w: &World, by: PersonId, at: V2, frag: &rb_core::data::FragSpec, rng: &mut Rng) -> Vec<RoundOutcome> { self.detonate_with(w, by, at, frag, rng) }
}

