//! Armour: what a round does to a vehicle (docs/14-platforms.md §3). Pure functions of the
//! world and a seeded stream; the kernel applies the results (P7).
//!
//! **Penetration law** (start simple and honest): each round has a table of penetration of
//! rolled homogeneous plate against range at a reference plate angle (rb-core `RoundType`).
//! The plate the round strikes is turned into line-of-sight thickness by its obliquity θ to
//! the plate's normal: t_eff = t / cos(θ)^n, n the round's `obliquity_exp` (the reference angle
//! of the table is undone the same way). It perforates when its penetration is at least t_eff.
//! Full-calibre shot glances off beyond `RICOCHET_DEG`. Shaped charges do not lose penetration
//! with range. A bullet with no table is stopped by any armour.
//!
//! **Behind the armour**: a perforating round throws spall in a cone along its line (fragment
//! count from its calibre and the margin by which it perforated), the shot body (or the jet)
//! carries on along the line, and a filler bursts a metre inside. Each fragment is followed to
//! the first crew seat or component it meets; crew are wounded through the body model, a
//! component is disabled with its `p_kill` and may catch fire with its `p_fire`. A round that
//! does not perforate can still disable an external component it strikes (tracks, optics).
use rb_core::body::{Mechanism, Region};
use rb_core::platform::*;
use rb_core::ports::{Hit, PlatformStrike};
use rb_core::{PersonId, Rng, World, V3};

/// Beyond this obliquity full-calibre shot glances off when its round gives no figure (grade D:
/// 60-70° for capped AP, docs/13 §2.2).
pub const RICOCHET_DEG: f64 = 65.0;
/// Chance that a large-calibre hit that does not perforate still throws spall off the inside
/// of the plate (grade D: 5-10 %, docs/13 §4).
pub const INNER_SPALL_P: f64 = 0.07;
/// Half angle of the spall cone, degrees (grade D: behind-armour debris cones of 30-45°).
pub const SPALL_HALF_DEG: f64 = 35.0;
/// Radius of a crewman's body as a target of spall, m (torso seen from any side; grade D).
pub const CREW_RADIUS_M: f64 = 0.28;
/// Median energy of a spall fragment, J (grade T placeholder: enough to wound gravely).
/// Fragments of a filler bursting inside, per kg of filler (grade T).
pub const FILLER_FRAGS_PER_KG: f64 = 300.0;
/// Spall fragments behind a perforated plate per mm of calibre, scaled by 0.3 + the margin of
/// penetration (grade T: fit to ~1 crew casualty per tank lost, docs/13 §4.2).
pub const SPALL_PER_MM: f64 = 0.1;
/// Energy at which a fragment surely disables a part it strikes (its p_kill), J; less in
/// proportion (grade T).
pub const COMP_E_J: f64 = 1500.0;
pub const SPALL_E_J: f64 = 250.0;

/// The armour met and what the round could do against it.
#[derive(Clone, Debug)]
pub struct Defeat {
    pub plate_mm: f64,
    pub obliquity: f64,
    pub los_mm: f64,
    pub pen_mm: f64,
    pub perforated: bool,
    pub ricochet: bool,
    /// Margin of the perforation, 0..1 (0 just through, 1 the plate was nothing to it).
    pub margin: f64,
}

/// Line-of-sight armour and penetration for a strike (no randomness).
pub fn defeat(w: &World, s: &PlatformStrike) -> Defeat {
    let pl = w.platform(s.platform);
    let ty = w.catalogue.platform(pl.ty);
    let plate = ty.plate_at(s.part, s.face, s.local.z);
    let (t, slope, q) = plate.map_or((10.0, 0.0, 1.0), |p| (p.thickness_mm.v(), p.slope_deg, p.quality));
    let n = plate_normal(s.face, slope, s.local.y);
    let cos = (-s.dir_local.dot(n)).clamp(0.0, 1.0).max(0.05);
    let obl = cos.acos();
    let round = s.round.map(|r| w.catalogue.round(r));
    // n below 45°, the steeper law above (docs/13 §2.2).
    let k = round.map_or(1.0, |r| if obl.to_degrees() > 45.0 && r.kind != RoundKind::Heat { r.obliquity_exp_high } else { r.obliquity_exp });
    let los = t * q / cos.powf(k);
    let pen = match round {
        None => 0.0,
        Some(r) => {
            // The table's angle undone: penetration of a plate at 0°.
            let at_ref = r.pen_at(if r.kind == RoundKind::Heat { 0.0 } else { s.range_m });
            at_ref / r.pen_ref_deg.to_radians().cos().powf(r.obliquity_exp)
        }
    };
    let ricochet = round.is_some_and(|r| matches!(r.kind, RoundKind::Ap | RoundKind::Apcr | RoundKind::Bullet)) && obl.to_degrees() > round.map_or(RICOCHET_DEG, |r| r.ricochet_deg);
    let perforated = !ricochet && pen >= los && pen > 0.0;
    let margin = if perforated { ((pen - los) / pen.max(1e-9)).clamp(0.0, 1.0) } else { 0.0 };
    Defeat { plate_mm: t, obliquity: obl, los_mm: los, pen_mm: pen, perforated, ricochet, margin }
}

/// What the kernel applies after a strike: wounds on crew, components disabled (index, fire).
#[derive(Clone, Debug, Default)]
pub struct Aftermath {
    pub wounds: Vec<Hit>,
    pub components: Vec<(usize, bool)>,
    pub notes: Vec<String>,
    /// Index of the component nearest the point struck.
    pub nearest: Option<u8>,
}

/// A point of a part's frame in the hull frame.
fn to_hull(pl: &Platform, ty: &PlatformType, part: Part, p: V3) -> V3 {
    if part == Part::Hull { return p }
    let w = pl.to_world(ty, part, p);
    pl.to_local(ty, Part::Hull, w)
}
fn dir_to_hull(pl: &Platform, part: Part, d: V3) -> V3 {
    if part == Part::Hull { return d }
    let xy = d.xy().rotate(pl.turret_az);
    xy.with_z(d.z)
}

fn region(rng: &mut Rng) -> Region {
    let u = rng.f64();
    let r = [(0.12, Region::Head), (0.03, Region::Neck), (0.27, Region::Thorax), (0.13, Region::Abdomen), (0.08, Region::Pelvis), (0.09, Region::ArmL), (0.09, Region::ArmR), (0.095, Region::LegL), (0.095, Region::LegR)];
    let mut acc = 0.0;
    for (p, g) in r { acc += p; if u < acc { return g } }
    Region::LegR
}

/// Distance from point c to the ray o + d s (s >= 0, |d| = 1), and s.
fn ray_point(o: V3, d: V3, c: V3) -> (f64, f64) {
    let s = (c - o).dot(d).max(0.0);
    ((o + d * s).dist(c), s)
}

/// Behind-armour effects of a strike (or the outside effects of one that did not perforate).
pub fn aftermath(w: &World, s: &PlatformStrike, d: &Defeat, rng: &mut Rng) -> Aftermath {
    let pl = w.platform(s.platform);
    let ty = w.catalogue.platform(pl.ty);
    let round = s.round.map(|r| w.catalogue.round(r));
    let entry = to_hull(pl, ty, s.part, s.local);
    let dir = dir_to_hull(pl, s.part, s.dir_local).norm();
    let mut out = Aftermath::default();
    // Seats and components in the hull frame.
    let seats: Vec<(usize, PersonId, V3)> = ty.slots.iter().enumerate().filter_map(|(i, sl)| {
        let who = pl.crew[i]?;
        if w.person(who).body.dead { return None }
        Some((i, who, to_hull(pl, ty, sl.part, sl.seat)))
    }).collect();
    let comps: Vec<(usize, V3, f64)> = ty.components.iter().enumerate().map(|(i, c)| (i, to_hull(pl, ty, c.part, c.at), c.radius_m)).collect();
    out.nearest = comps.iter().min_by(|a, b| (a.1.dist(entry) - a.2).total_cmp(&(b.1.dist(entry) - b.2))).map(|c| c.0 as u8);
    let shooter = s.shooter;
    let wound = |who: PersonId, e: f64, mech: Mechanism, rng: &mut Rng| Hit { shooter, victim: who, region: region(rng), mechanism: mech, energy_j: e, velocity: 0.0, range_m: s.range_m };
    if !d.perforated {
        // Outside: an external component at the point struck (a track link, a periscope head).
        for (i, c, r) in &comps {
            let ct = &ty.components[*i];
            if !ct.external || c.dist(entry) > r + 0.25 { continue }
            let big = round.is_some_and(|r| r.calibre_mm >= 20.0);
            let p = if big { ct.p_kill.v() } else { ct.p_kill.v() * 0.1 };
            if pl.components[*i] != CompState::Destroyed && rng.chance(p) { out.components.push((*i, false)); out.notes.push(format!("{} hit outside", ct.name)); }
        }
        if d.ricochet { out.notes.push("ricochet".into()); }
        if !d.ricochet && round.is_some_and(|r| r.calibre_mm >= 37.0 && r.kind != RoundKind::Heat) && rng.chance(INNER_SPALL_P) {
            // A scab off the inside of the plate: a few fragments into the compartment.
            let entry = to_hull(pl, ty, s.part, s.local);
            let dir = dir_to_hull(pl, s.part, s.dir_local).norm();
            out.notes.push("inner spall".into());
            for (_, who, c) in &seats {
                let (dist, along) = ray_point(entry, dir, *c);
                if along < 2.0 && dist < 0.8 && rng.chance(0.5) { out.wounds.push(wound(*who, SPALL_E_J, Mechanism::Fragment, rng)); }
            }
        }
        return out;
    }
    let (calibre, kind, filler) = round.map_or((7.9, RoundKind::Bullet, 0.0), |r| (r.calibre_mm, r.kind, r.filler_kg));
    // Fragments behind the plate: (origin, axis, half angle, count, median energy).
    let mut showers: Vec<(V3, V3, f64, u32, f64)> = vec![];
    let spall_n = match kind { RoundKind::Bullet => 2.0, RoundKind::Heat => 12.0 + 25.0 * d.margin, _ => SPALL_PER_MM * calibre * (0.3 + d.margin) };
    showers.push((entry, dir, SPALL_HALF_DEG.to_radians(), poisson(spall_n, rng), SPALL_E_J));
    if filler > 0.0 && kind != RoundKind::Heat {
        // A filler bursting about a metre in (APHE delay fuze; an HE shell through thin plate).
        let at = entry + dir * 1.0;
        showers.push((at, dir, std::f64::consts::PI, poisson(filler * FILLER_FRAGS_PER_KG, rng), 150.0));
        out.notes.push("filler burst inside".into());
    }
    // The shot (or the jet) along its line: everything within reach of the line is struck.
    let core_e = match kind { RoundKind::Bullet => 300.0, RoundKind::Heat => 2000.0, _ => 20000.0 * (0.3 + d.margin) };
    let reach = if kind == RoundKind::Heat { 0.15 } else { 0.05 + calibre * 1e-3 };
    for (slot, who, c) in &seats {
        let (dist, along) = ray_point(entry, dir, *c);
        // Through his body (the line within his radius): struck by the shot or the jet itself
        // (body AIS_SHOT); within `reach` outside it, grazed by what flies with it (a heavy
        // fragment, as before; docs/65 §65.18.2).
        if along < ty.hull.length_m && dist < CREW_RADIUS_M + reach {
            let mech = if dist < CREW_RADIUS_M { Mechanism::Shot } else { Mechanism::Fragment };
            out.wounds.push(wound(*who, core_e, mech, rng)); out.notes.push(format!("shot struck {}", ty.slots[*slot].role.name()));
        }
    }
    for (i, c, r) in &comps {
        let (dist, along) = ray_point(entry, dir, *c);
        if along < ty.hull.length_m && dist < r + reach && pl.components[*i] != CompState::Destroyed && rng.chance((ty.components[*i].p_kill.v() * 1.5).min(1.0)) {
            let fire = rng.chance(ty.components[*i].p_fire.v());
            out.components.push((*i, fire));
            out.notes.push(format!("shot through {}", ty.components[*i].name));
        }
    }
    for (o, axis, half, n, e_med) in showers {
        for _ in 0..n {
            // A direction in the cone about the axis (uniform in solid angle).
            let cz = 1.0 - rng.f64() * (1.0 - half.cos());
            let sz = (1.0 - cz * cz).max(0.0).sqrt();
            let phi = rng.f64() * std::f64::consts::TAU;
            let (u, v) = basis(axis);
            let fd = (axis * cz + u * (sz * phi.cos()) + v * (sz * phi.sin())).norm();
            // First thing on its line: a man or a component.
            let mut best: Option<(f64, bool, usize)> = None;
            for (k, (_, _, c)) in seats.iter().enumerate() {
                let (dist, along) = ray_point(o, fd, *c);
                if along > 0.0 && dist < CREW_RADIUS_M && best.is_none_or(|b| along < b.0) { best = Some((along, true, k)); }
            }
            for (k, (i, c, r)) in comps.iter().enumerate() {
                if ty.components[*i].external { continue }
                let (dist, along) = ray_point(o, fd, *c);
                if along > 0.0 && dist < *r && best.is_none_or(|b| along < b.0) { best = Some((along, false, k)); }
            }
            let Some((along, crew, k)) = best else { continue };
            if along > ty.hull.length_m { continue }
            let e = e_med * rng.gauss(0.0, 0.6).exp();
            if crew { out.wounds.push(wound(seats[k].1, e, Mechanism::Fragment, rng)); } else {
                let (i, _, _) = comps[k];
                let ct = &ty.components[i];
                // A fragment disables a part in proportion to its energy (a heavy one at COMP_E_J).
                if pl.components[i] != CompState::Destroyed && !out.components.iter().any(|x| x.0 == i) && rng.chance(ct.p_kill.v() * (e / COMP_E_J).min(1.0)) {
                    let fire = rng.chance(ct.p_fire.v());
                    out.components.push((i, fire));
                    out.notes.push(format!("spall in {}", ct.name));
                }
            }
        }
    }
    out
}

/// Two unit vectors perpendicular to `a` and to each other.
fn basis(a: V3) -> (V3, V3) {
    let t = if a.z.abs() < 0.9 { V3::new(0.0, 0.0, 1.0) } else { V3::new(1.0, 0.0, 0.0) };
    let u = cross(a, t).norm();
    (u, cross(a, u).norm())
}
fn cross(a: V3, b: V3) -> V3 { V3::new(a.y * b.z - a.z * b.y, a.z * b.x - a.x * b.z, a.x * b.y - a.y * b.x) }

fn poisson(lambda: f64, rng: &mut Rng) -> u32 {
    if lambda <= 0.0 { return 0 }
    if lambda > 40.0 { return rng.gauss(lambda, lambda.sqrt()).round().max(0.0) as u32 }
    let l = (-lambda).exp();
    let (mut k, mut p) = (0u32, 1.0);
    loop { p *= rng.f64(); if p <= l { return k } k += 1; }
}

/// A burst (an HE shell, a grenade) at `at` close to a vehicle: external components within
/// reach of it may be disabled (tracks by a shell under them). `filler_kg` of explosive.
pub fn blast_outside(w: &World, pi: usize, at: V3, filler_kg: f64, rng: &mut Rng) -> Vec<usize> {
    let pl = &w.platforms[pi];
    let ty = w.catalogue.platform(pl.ty);
    let g = w.ground_at(pl.pos);
    let reach = 0.8 * filler_kg.max(0.0).cbrt() + 0.3;
    let mut out = vec![];
    for (i, c) in ty.components.iter().enumerate() {
        if !c.external || pl.components[i] == CompState::Destroyed { continue }
        let p = pl.to_world(ty, c.part, c.at);
        let d = V3::new(p.x, p.y, p.z + g).dist(at) - c.radius_m;
        if d < reach && rng.chance(c.p_kill.v() * (1.0 - d / reach).clamp(0.0, 1.0)) { out.push(i); }
    }
    out
}
