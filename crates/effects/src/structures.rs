//! Structures (docs/09 WP 3.9, first slice; docs/14 §12): walls take damage. A wall is struck at
//! spots; each spot accumulates an equivalent contact charge (kg TNT) from the HE bursts near it,
//! the shot that goes through it and the vehicle that pushes it down. From the charge the
//! breaching law gives how deep the damage reaches; once through the wall, the hole's width at the
//! far face decides the spot's state:
//!
//! - **cratered**: not through; nothing changes but the record;
//! - **holed**: through, narrower than a man (`MAN_HOLE_M`): sight and fire pass above its sill;
//! - **breached**: a man can get through; the sill is what remains below the hole;
//! - **collapsed**: the opening is wider than the wall above can bridge: a span twice its width
//!   comes down to a heap of rubble (lower, wider: cover still, climbable, a hull crosses it).
//!
//! The geometry goes through the terrain's mutation API (`Terrain::lower_span`), so the version
//! counters move and sight, cover and route caches see the change. Only with
//! `TerrainRules::walls_damage`; nothing here runs otherwise.
//!
//! **The law.** The US Army breaching formula, P = R³ K C (FM 5-25 *Explosives and Demolitions*,
//! 1945; the same in FM 5-250), P lb TNT, R the breaching radius in ft (all material within R of
//! the charge is displaced), K the material factor, C the tamping factor. K (grade C/D, from the
//! manual's table as remembered, values for R under ~1.5 m): earth 0.07, timber and earth
//! construction 0.23, ordinary masonry (brick) 0.35, first-class masonry (stone) 0.45; C = 3.5 for
//! an untamped charge against the face (grade D). A shell bursting on the face is not a placed
//! charge: its case takes much of the energy and an instantaneous fuze bursts it partly outside,
//! so `SHELL_COUPLING` of its filler counts (grade T/D). Stand-off r from the face shortens the
//! reach: R(r) = R₀ − r; the equivalent contact charge of a burst at r is P (1 − r/R₀)³. A shot
//! through the wall (AP) counts as the charge that would make a hole of its own calibre at the
//! far face.
use rb_core::geom::{V2, V3};
use rb_core::terrain::{Material, Terrain, Wall, WallDamage};

/// Untamped charge against the face (FM 5-25 tamping factor C; grade D).
pub const TAMPING_C: f64 = 3.5;
/// Share of an HE shell's filler that works on a wall as a placed charge would (grade T/D: one
/// 75 mm HE round does not hole a 0.5 m stone wall; several on one spot of a brick house wall
/// make a man-sized hole, as the street-fighting accounts say).
pub const SHELL_COUPLING: f64 = 0.5;
/// A burst this close to the face counts as on it (an impact fuze functions on the face; the
/// kernel puts the fragments' burst point just in front of it), m.
pub const CONTACT_M: f64 = 0.3;
/// Narrowest opening a man gets through, m (grade D).
pub const MAN_HOLE_M: f64 = 0.6;
/// Spots closer than this (plus the opening's half width) along a wall are one spot, m.
pub const SPOT_MERGE_M: f64 = 1.0;

/// FM 5-25 material factor K (see above); None: not damaged by this law (hedges).
pub fn material_k(m: Material) -> Option<f64> {
    match m { Material::Earth => Some(0.07), Material::Timber => Some(0.23), Material::Brick => Some(0.35), Material::Stone => Some(0.45), Material::Hedge | Material::Water => None }
}

/// Breaching radius of a contact charge of `kg` TNT in material factor `k`, m.
pub fn breach_radius_m(kg: f64, k: f64) -> f64 { 0.3048 * (2.2046 * kg.max(0.0) / (k * TAMPING_C)).cbrt() }
/// The contact charge whose breaching radius is `r_m`, kg TNT.
pub fn charge_for_radius(r_m: f64, k: f64) -> f64 { (r_m / 0.3048).powi(3) * k * TAMPING_C / 2.2046 }

/// What was done, for the log and the replay: (where, state, opening m, wall height there m).
#[derive(Clone, Debug)]
pub struct Damage { pub at: V2, pub state: u8, pub open_m: f64, pub height_m: f64 }

pub use rb_core::terrain::wall_state_name as state_name;

/// An HE burst at `at` (z above datum) of `filler_kg` TNT: every wall within its reach takes
/// the equivalent contact charge at the spot nearest the burst. Returns the spots whose state or
/// opening changed.
pub fn blast(t: &mut Terrain, at: V3, filler_kg: f64) -> Vec<Damage> {
    if !t.rules.walls_damage || t.walls.is_empty() || filler_kg <= 0.0 { return vec![] }
    let p = filler_kg * SHELL_COUPLING;
    let reach = breach_radius_m(p, 0.07) + 1.0;
    // Each piece of wall in reach: its nearest point to the burst, the height struck there, and
    // the stand-off (horizontal beyond contact, vertical above its top or below its foot).
    let mut near: Vec<(Wall, V2, f64, f64)> = vec![];
    t.for_walls_near(at.xy(), reach, |_, w| {
        if material_k(w.material).is_none() { return }
        let (d, u) = rb_core::geom::point_segment(at.xy(), w.a, w.b);
        let foot = w.a.lerp(w.b, u);
        let z = at.z - t.ground(foot);
        let vert = if z > w.height_m { z - w.height_m } else if z < 0.0 { -z } else { 0.0 };
        near.push((w.clone(), foot, z, (d - 0.5 * w.thickness_m - CONTACT_M).max(0.0).hypot(vert)));
    });
    // The nearest piece of each wall line takes the burst, once.
    near.sort_by(|a, b| a.3.total_cmp(&b.3));
    let mut out = vec![];
    let mut done: Vec<(Wall, V2)> = vec![];
    for (w, foot, z, r) in near {
        if done.iter().any(|h| same_line(&h.0, &w) && h.1.dist(foot) < SPOT_MERGE_M + 1.0) { continue }
        done.push((w.clone(), foot));
        let r0 = breach_radius_m(p, material_k(w.material).unwrap());
        if r >= r0 { continue }
        let eq = p * (1.0 - r / r0).powi(3);
        if let Some(d) = add(t, &w, foot, z.clamp(0.0, w.height_m), eq) { out.push(d); }
    }
    out
}

/// A shot of `calibre_mm` through the line a→b (an AP round, which passes through masonry):
/// each wall it crosses is holed about its calibre at the far face.
pub fn shot_through(t: &mut Terrain, a: V3, b: V3, calibre_mm: f64) -> Vec<Damage> {
    if !t.rules.walls_damage || t.walls.is_empty() { return vec![] }
    let mut hits: Vec<(Wall, V2, f64)> = vec![];
    for cr in t.crossings(a, b) {
        let rb_core::terrain::CrossingKind::Wall { index, .. } = cr.kind else { continue };
        let w = &t.walls[index];
        if material_k(w.material).is_none() { continue }
        let p = a.lerp(b, cr.t);
        let z = p.z - t.ground(p.xy());
        if z < 0.0 || z > w.height_m { continue }
        hits.push((w.clone(), p.xy(), z));
    }
    let mut out = vec![];
    for (w, at, z) in hits {
        let k = material_k(w.material).unwrap();
        let rf = 0.5 * calibre_mm * 1e-3;
        // The charge that would just make a hole of the calibre's width at the far face, alone.
        let eq = charge_for_radius((w.thickness_m * w.thickness_m + rf * rf).sqrt(), k);
        if let Some(d) = add(t, &w, at, z, eq) { out.push(d); }
    }
    out
}

/// A vehicle pushed through wall `w` at `at`, a span `width_m` wide: it comes down (collapsed).
pub fn pushed_through(t: &mut Terrain, w: &Wall, at: V2, width_m: f64) {
    let along = (w.b - w.a).norm();
    let (h, spread) = rubble(w);
    t.rubble_span(at, along, 0.5 * width_m, h, spread);
    t.wall_damage.push(WallDamage { at, along, z_m: 0.0, material: w.material, thickness_m: w.thickness_m, height_m: w.height_m, charge_kg: 0.0, state: 3, open_m: width_m });
}

/// Rubble of a fallen wall: (height, extra thickness), m (grade D: a heap about a quarter of the
/// wall's height, at most 1.2 m, spread over 0.3 of its height).
fn rubble(w: &Wall) -> (f64, f64) { ((0.25 * w.height_m + 0.2).min(1.2).min(w.height_m), 0.3 * w.height_m) }

fn same_line(a: &Wall, b: &Wall) -> bool {
    let (da, db) = ((a.b - a.a).norm(), (b.b - b.a).norm());
    da.cross(db).abs() < 0.2 && (b.a - a.a).dot(da.perp()).abs() < 0.5 * (a.thickness_m + b.thickness_m) + 0.3
}

/// Add `eq` kg at the spot of wall `w` at `at` (height `z`), then reshape the wall if the spot's
/// state or opening grew.
fn add(t: &mut Terrain, w: &Wall, at: V2, z: f64, eq: f64) -> Option<Damage> {
    let along = (w.b - w.a).norm();
    let k = material_k(w.material)?;
    // Rubble where a span came down is not brought down again (a heap: blast moves it about).
    if t.wall_damage.iter().any(|d| d.state == 3 && d.along.cross(along).abs() < 0.2 && (at - d.at).dot(d.along).abs() <= 0.5 * d.open_m + 0.3 && (at - d.at).dot(d.along.perp()).abs() < d.thickness_m + 0.5) { return None }
    let i = t.wall_damage.iter().position(|d| d.state < 3 && d.along.cross(along).abs() < 0.2 && (at - d.at).dot(along.perp()).abs() < 0.5 * d.thickness_m + 0.5
        && d.at.dist(at) < SPOT_MERGE_M + 0.5 * d.open_m)
        .unwrap_or_else(|| { t.wall_damage.push(WallDamage { at, along, z_m: z, material: w.material, thickness_m: w.thickness_m, height_m: w.height_m, charge_kg: 0.0, state: 0, open_m: 0.0 }); t.wall_damage.len() - 1 });
    let d = &mut t.wall_damage[i];
    d.charge_kg += eq;
    let r = breach_radius_m(d.charge_kg, k);
    if r <= d.thickness_m { return None }
    let far = (r * r - d.thickness_m * d.thickness_m).sqrt();
    let open = 2.0 * far;
    let h = d.height_m;
    let state = if open >= (1.2f64).max(0.4 * h) { 3 } else if open >= MAN_HOLE_M { 2 } else { 1 };
    if state == d.state && open < d.open_m + 0.1 { return None }
    d.state = state; d.open_m = open;
    let (spot, zs) = (d.at, d.z_m);
    let wall = Wall { height_m: h, thickness_m: d.thickness_m, ..w.clone() };
    if state == 3 {
        // The span that comes down: twice the opening, at least 3 m.
        let half = open.max(1.5);
        t.wall_damage[i].open_m = 2.0 * half;
        let (rh, spread) = rubble(&wall);
        t.rubble_span(spot, along, half, rh, spread);
    } else {
        // The hole's sill: what is left below it (a hole low down opens to the ground).
        let sill = (zs - far).max(0.0);
        t.lower_span(spot, along, far, sill, 0.0);
    }
    Some(Damage { at: spot, state, open_m: t.wall_damage[i].open_m, height_m: h })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::terrain::Terrain;

    fn field(th: f64, h: f64, mat: Material) -> Terrain {
        let mut t = Terrain::flat(100.0, 100.0, 4.0);
        t.rules.walls_damage = true;
        t.walls.push(Wall { a: V2::new(20.0, 50.0), b: V2::new(80.0, 50.0), height_m: h, thickness_m: th, material: mat });
        t
    }

    #[test]
    fn breaching_law_round_trips() {
        let r = breach_radius_m(1.0, 0.35);
        assert!((charge_for_radius(r, 0.35) - 1.0).abs() < 1e-9);
        // 1 kg TNT against good masonry, untamped: about 0.4 m.
        assert!(r > 0.3 && r < 0.5, "{r}");
    }

    #[test]
    fn repeated_he_on_one_spot_holes_then_breaches_a_garden_wall() {
        let mut t = field(0.4, 1.2, Material::Stone);
        let at = V3::new(50.0, 49.5, 0.8);
        // One 75 mm HE (0.67 kg TNT): cratered only.
        assert!(blast(&mut t, at, 0.67).is_empty());
        assert_eq!(t.walls.len(), 1);
        let v0 = t.sight_version;
        let mut states = vec![];
        for _ in 0..40 { for d in blast(&mut t, at, 0.67) { states.push(d.state) } }
        assert!(states.contains(&1) && states.contains(&2), "{states:?}");
        assert!(t.sight_version > v0);
        // A man-sized hole: the wall over x = 50 is lowered to the hole's sill.
        assert!(t.walls.iter().any(|w| w.a.x <= 50.0 && w.b.x >= 50.0 && w.height_m < 0.6));
        // Bursts low on the wall's foot go on to bring a span down (rubble, thicker).
        for _ in 0..60 { for d in blast(&mut t, V3::new(50.0, 49.5, 0.1), 0.67) { states.push(d.state) } }
        assert!(states.contains(&3), "{states:?}");
        assert!(t.walls.iter().any(|w| w.a.x <= 50.0 && w.b.x >= 50.0 && w.thickness_m > 0.5));
    }

    #[test]
    fn nothing_without_the_rule_or_on_hedges() {
        let mut t = field(0.4, 1.2, Material::Stone);
        t.rules.walls_damage = false;
        for _ in 0..50 { assert!(blast(&mut t, V3::new(50.0, 49.5, 0.8), 2.0).is_empty()); }
        let mut h = field(1.0, 2.0, Material::Hedge);
        for _ in 0..50 { assert!(blast(&mut h, V3::new(50.0, 49.5, 0.8), 2.0).is_empty()); }
        assert_eq!((t.version, h.version), (0, 0));
    }

    #[test]
    fn a_shot_through_holes_a_thin_wall() {
        let mut t = field(0.25, 2.0, Material::Brick);
        let d = shot_through(&mut t, V3::new(50.0, 10.0, 1.2), V3::new(50.0, 90.0, 1.2), 75.0);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].state, 1);
        assert!(d[0].open_m > 0.05 && d[0].open_m < 0.2, "{:?}", d[0]);
    }
}
