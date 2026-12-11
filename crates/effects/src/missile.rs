//! Slow and arcing missiles (docs/49): when a projectile is spent, the launch angle that carries
//! it to a range on a high arc, the height of that arc over the men in front, and the angle at
//! which it arrives. Stated by a projectile's mass, speed, frontal area and drag and by the
//! weapon's way of aiming (`rb_core::data::Aim`), never by a weapon's name.
//!
//! - **Spent** (`spent_speed`). Behind the pack switch `SPENT_BY_ENERGY` (0 = the rifle bullet's
//!   floor of 90 m/s, `params::SPENT_SPEED`, for every small arm as before, bit for bit;
//!   1 = this rule): a projectile is spent when its kinetic energy over its frontal area falls
//!   below the energy density that perforates skin, `SKIN_ENERGY_DENSITY` (0.1 J/mm^2, Sellier &
//!   Kneubuehl). A round that cannot break the skin of the least protected body can wound nobody;
//!   one that can is followed. A rifle bullet of 7.9 mm and 10-13 g is spent at 28-32 m/s, a
//!   musket ball of 17.5 mm and 31 g at 39 m/s, a war arrow of 12 mm and 80 g at 17 m/s. A
//!   missile with form drag (`Drag::Form`: arrows, bolts, javelins) takes this rule whatever the
//!   switch: it never had the bullet's floor.
//!   A vehicle's or an anti-tank weapon's round keeps its own rule (a third of its muzzle
//!   velocity, at most 90 m/s): what it does is its warhead's or its armour law's.
//! - **The arc** (`ArcTable`). For a weapon aimed by elevation, the range in free air to the
//!   launch height at every launch angle up to that of the greatest range, from one flight each
//!   (the same point-mass law as `ballistics`, `Drag::Form` for a slow missile); inverted on the
//!   low branch: the launch angle for a range, the time of flight, the angle of descent and the
//!   speed there; and the greatest range.
//! - **Over the men in front** (`height_at`): the height of the arc above the launch point at a
//!   horizontal distance, for the kernel's "friend in line of fire".
use std::sync::{Arc, Mutex};

use rb_core::data::{Aim, Drag, Grade, Param, Tunable, WeaponClass, WeaponType};
use rb_core::geom::V3;

use crate::ballistics::Proj;
use crate::params as P;

/// The switch (pack `[params]`): 1 = spent by energy density, 0 = the 90 m/s floor.
pub static SPENT_BY_ENERGY: Tunable = Tunable::new("SPENT_BY_ENERGY", 0.0, "1", Grade::T,
    "switch (docs/49 §1): a projectile is spent when its energy over its frontal area falls below SKIN_ENERGY_DENSITY; off = every small-arms round below SPENT_SPEED (90 m/s)");

/// The parameters of this module an era pack may override (`[params]`, rb-sim `pack`).
pub fn tunables() -> Vec<&'static Tunable> { vec![&SPENT_BY_ENERGY] }

/// Is the energy rule for spent rounds on in this process?
#[inline]
pub fn spent_by_energy() -> bool { SPENT_BY_ENERGY.v() > 0.5 }

pub const SKIN_ENERGY_DENSITY: Param = Param::new(0.1, "J/mm^2", Grade::B,
    "threshold energy density for a projectile to perforate human skin, ~0.1 J/mm^2 of frontal area (Sellier & Kneubuehl, Wundballistik 2001; Kneubuehl et al., Wound Ballistics 2011, ch. 3: the threshold of skin as energy density; as recalled from the literature, page not re-read: verify)");

/// Frontal diameter of a weapon's projectile, m: the ball's, the form-drag diameter, else its
/// `calibre_mm`, else 8 mm: a jacketed bullet (rifle and pistol calibres are 6.5-9 mm; the 1944
/// and 1916 packs give 8 mm for all in `[defaults.weapon]`). Also the width it strikes a stem in
/// a hedge or a wood with (rb-effects `ballistics`).
pub fn frontal_diameter_m(wt: &WeaponType) -> f64 {
    match wt.extra.drag {
        Drag::Sphere { diameter_m } | Drag::Form { diameter_m, .. } => diameter_m,
        Drag::G1 => wt.extra.calibre_mm.map_or(0.008, |c| c.v() / 1000.0),
    }
}

/// Speed below which a round of this weapon is spent, m/s (see the module documentation).
pub fn spent_speed(wt: &WeaponType) -> f64 {
    if wt.class == WeaponClass::AntiTank || wt.class == WeaponClass::Cannon { return (wt.muzzle_v.v() / 3.0).min(P::SPENT_SPEED.v()) }
    // (A slow missile, `Drag::Form`, never had the rifle bullet's floor: the rule is its own
    // whatever the switch.)
    if !spent_by_energy() && !matches!(wt.extra.drag, Drag::Form { .. }) { return P::SPENT_SPEED.v() }
    skin_speed(wt)
}

/// Speed at which a weapon's projectile has `SKIN_ENERGY_DENSITY` over its frontal area, m/s.
pub fn skin_speed(wt: &WeaponType) -> f64 {
    let d_mm = frontal_diameter_m(wt) * 1000.0;
    let area_mm2 = std::f64::consts::FRAC_PI_4 * d_mm * d_mm;
    (2.0 * SKIN_ENERGY_DENSITY.v() * area_mm2 / wt.bullet_kg.v().max(1e-6)).sqrt()
}

/// Does this weapon's man aim by elevation (an arc), not by a sight?
#[inline]
pub fn by_elevation(wt: &WeaponType) -> bool { wt.extra.aim == Aim::Elevation }

/// The arc of a weapon aimed by elevation: the low branch, launch angle 0 up to the angle of the
/// greatest range, landing at the launch height in free air.
#[derive(Debug)]
pub struct ArcTable {
    /// Rows (range m, launch angle rad, time of flight s, angle of descent rad, speed m/s), range
    /// increasing.
    rows: Vec<[f64; 5]>,
}

/// Launch-angle step of the table, rad (0.1 deg; numerical).
const ARC_STEP_RAD: f64 = 0.1 * std::f64::consts::PI / 180.0;
/// Integration step along the path for the table and `height_at`, m (numerical; 1 m against the
/// 7.5 m of `fly`: the ranges agree within 0.2 %, tests).
const ARC_PATH_STEP_M: f64 = 1.0;

impl ArcTable {
    pub fn build(wt: &WeaponType) -> ArcTable {
        let pr = Proj::of(wt);
        let mut rows: Vec<[f64; 5]> = Vec::new();
        // Every angle to 60 deg, then the low branch: up to the angle of the greatest range, and
        // only rows farther than every row before (a launch close to the horizontal lands within
        // its first step).
        let n = (60f64.to_radians() / ARC_STEP_RAD) as usize;
        let all: Vec<[f64; 5]> = (0..=n).map(|k| { let th = k as f64 * ARC_STEP_RAD; let r = land(&pr, wt.muzzle_v.v(), th); [r[0], th, r[1], r[2], r[3]] }).collect();
        let top = all.iter().enumerate().max_by(|a, b| a.1[0].total_cmp(&b.1[0])).map_or(0, |x| x.0);
        for r in &all[..=top] { if rows.last().is_none_or(|l: &[f64; 5]| r[0] > l[0]) { rows.push(*r) } }
        ArcTable { rows }
    }
    fn at(&self, r: f64, col: usize) -> f64 {
        let rows = &self.rows;
        if rows.is_empty() { return 0.0 }
        let i = rows.partition_point(|x| x[0] < r);
        if i == 0 { return rows[0][col] }
        if i >= rows.len() { return rows[rows.len() - 1][col] }
        let (a, b) = (&rows[i - 1], &rows[i]);
        let f = ((r - a[0]) / (b[0] - a[0]).max(1e-9)).clamp(0.0, 1.0);
        a[col] + (b[col] - a[col]) * f
    }
    /// The greatest range in free air, m.
    pub fn max_range_m(&self) -> f64 { self.rows.last().map_or(0.0, |x| x[0]) }
    /// Launch angle above the horizontal that carries it `r` m (the angle of the greatest range
    /// beyond it), rad.
    pub fn el(&self, r: f64) -> f64 { self.at(r, 1) }
    pub fn tof(&self, r: f64) -> f64 { self.at(r, 2) }
    /// Angle of descent below the horizontal at `r`, rad.
    pub fn descent(&self, r: f64) -> f64 { self.at(r, 3) }
    pub fn speed(&self, r: f64) -> f64 { self.at(r, 4) }
}

/// Fly from the origin at angle `th` back to the launch height: (range, time, descent, speed).
fn land(pr: &Proj, v0: f64, th: f64) -> [f64; 4] {
    let mut p = V3::new(0.0, 0.0, 0.0);
    let mut v = V3::new(th.cos(), 0.0, th.sin()) * v0;
    let mut t = 0.0;
    loop {
        let s = v.len().max(1e-6);
        let dt = ARC_PATH_STEP_M / s;
        let (p1, v1) = pr.step(p, v, dt);
        if p1.z < 0.0 && t > 0.0 || t > 120.0 || s < 1e-3 {
            let f = if p1.z < 0.0 { (p.z / (p.z - p1.z).max(1e-12)).clamp(0.0, 1.0) } else { 1.0 };
            let vf = v + (v1 - v) * f;
            return [p.x + (p1.x - p.x) * f, t + dt * f, (-vf.z).atan2(vf.x), vf.len()];
        }
        if p1.z < 0.0 { // the first step of a launch at or below the horizontal
            let vf = v1;
            return [p1.x, t + dt, (-vf.z).atan2(vf.x), vf.len()];
        }
        p = p1; v = v1; t += dt;
    }
}

/// Height of the path above the launch point, m, at horizontal distance `s` m, launched at
/// `el` rad above the horizontal (free air).
pub fn height_at(wt: &WeaponType, el: f64, s: f64) -> f64 {
    let pr = Proj::of(wt);
    let mut p = V3::new(0.0, 0.0, 0.0);
    let mut v = V3::new(el.cos(), 0.0, el.sin()) * wt.muzzle_v.v();
    while p.x < s {
        let sp = v.len().max(1e-6);
        let dt = ARC_PATH_STEP_M / sp;
        let (p1, v1) = pr.step(p, v, dt);
        if p1.x >= s {
            let f = ((s - p.x) / (p1.x - p.x).max(1e-9)).clamp(0.0, 1.0);
            return p.z + (p1.z - p.z) * f;
        }
        if v1.x <= 1e-6 { return p1.z }
        p = p1; v = v1;
    }
    p.z
}

type ArcEntry = (&'static str, u64, u64, u64, Arc<ArcTable>);
static ARCS: Mutex<Vec<ArcEntry>> = Mutex::new(Vec::new());

/// The arc table of a weapon (built once per process for its name, launch speed, mass and drag).
pub fn arc_table(wt: &WeaponType) -> Arc<ArcTable> {
    let drag = match wt.extra.drag { Drag::G1 => wt.bc_g1.v().to_bits(), Drag::Sphere { diameter_m } => diameter_m.to_bits() ^ 1, Drag::Form { cd, diameter_m } => cd.to_bits() ^ diameter_m.to_bits().rotate_left(17) };
    let key = (wt.name, wt.muzzle_v.v().to_bits(), wt.bullet_kg.v().to_bits(), drag);
    let mut g = ARCS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(e) = g.iter().find(|e| (e.0, e.1, e.2, e.3) == key) { return e.4.clone() }
    let t = Arc::new(ArcTable::build(wt));
    g.push((key.0, key.1, key.2, key.3, t.clone()));
    t
}

/// The launch angle (rad) a man aiming by elevation gives his weapon to reach a mark `r` m away
/// whose height differs from the muzzle's by `dz` m: the arc's angle for the range and the angle
/// of the line to the mark (small heights against the range).
pub fn launch_el(wt: &WeaponType, r: f64, dz: f64) -> f64 { arc_table(wt).el(r) + dz.atan2(r.max(1.0)) }

// ---- Arrival against a rigid surface (docs/49 §4) -------------------------------------------

pub const GLANCE_ONSET_DEG: Param = Param::new(35.0, "deg", Grade::C,
    "obliquity from the plate's normal below which a missile never glances off rigid armour: the sheet's rule 'a ricochet cut-off near 35-50 deg' (docs/42 §11.1); Stretton's brigandine perforated by a 102 g arrow up to 40 deg from normal (as cited, C)");
pub const GLANCE_FULL_DEG: Param = Param::new(50.0, "deg", Grade::C,
    "obliquity beyond which every missile glances off rigid armour: docs/42 §11.1 rule (35-50 deg); Magier et al. 2017 pp. 81-82: every head ricochets from 2 mm plate at 52.6 deg (model, B); linear between onset and full (D)");

/// Chance that a missile arriving at `obliquity` rad from a rigid surface's normal glances off
/// (no perforation, nothing through): 0 below `GLANCE_ONSET_DEG`, 1 beyond `GLANCE_FULL_DEG`,
/// linear between (D).
pub fn glance_p(obliquity: f64) -> f64 {
    let d = obliquity.abs().to_degrees();
    ((d - GLANCE_ONSET_DEG.v()) / (GLANCE_FULL_DEG.v() - GLANCE_ONSET_DEG.v())).clamp(0.0, 1.0)
}

/// Every parameter of this module, for the harness's list.
pub fn params() -> Vec<(&'static str, Param)> {
    vec![("SKIN_ENERGY_DENSITY", SKIN_ENERGY_DENSITY), ("GLANCE_ONSET_DEG", GLANCE_ONSET_DEG), ("GLANCE_FULL_DEG", GLANCE_FULL_DEG), ("SPENT_BY_ENERGY", SPENT_BY_ENERGY.param())]
}
