//! bocage: a US platoon attacks across one Normandy field onto the next hedgerow bank.
use crate::scenario::prelude::*;
use super::sides::{GER, US};

pub fn scenario() -> Scenario {
    Scenario {
        name: "bocage", order: 20, status: Status::Ready,
        title: "Bocage field attack", subtitle: "Normandy · one 150 m field into the next hedgerow bank",
        section: Section::Battle, group: "", biome: Some("summer"),
        summary: "Normandy fields: US platoon attacks across one 150 m field onto a German platoon in the next hedgerow bank",
        terrain: Arc::new(bocage_terrain), build: Arc::new(bocage), kind: Kind::Attack, ends: None, attacker: US, objective: BOCAGE_OBJ, pack: "1944",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: None,
    }
}

/// Normandy bocage: small fields enclosed by earth banks topped with dense hedges.
/// Banks ~1 m high and 1.5–2 m thick stop small-arms fire; the hedge on top hides men behind it.
/// (Dimensions grade D from general descriptions, e.g. US Army CMH "St-Lô" (1946): fields of a few
/// acres, banks 3–4 ft high topped with hedges; to be checked against the research notes.)
pub fn bocage_terrain() -> Terrain {
    // Fields ~180 m wide and 200 m deep (Doubler 1988 gives ~180 × 370 m typical, irregular; see docs/03).
    let mut t = Terrain::flat(560.0, 700.0, 4.0);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        t.height_m[k] = (0.004 * y + 0.8 * (x / 90.0).sin() * (y / 130.0).cos()) as f32;
        if (x as i64 / 180 + y as i64 / 200) % 3 == 0 && !(100.0..500.0).contains(&y) { t.veg_height_m[k] = 0.8; t.veg_extinction[k] = 0.04; } // crops elsewhere
    }}
    let bank = |t: &mut Terrain, a: V2, b: V2| {
        t.walls.push(Wall { a, b, height_m: 1.0, thickness_m: 1.8, material: Material::Earth });
        t.walls.push(Wall { a, b, height_m: 2.8, thickness_m: 1.5, material: Material::Hedge });
    };
    for y in [100.0, 300.0, 500.0] { bank(&mut t, V2::new(10.0, y), V2::new(550.0, y)); }
    for x in [10.0, 190.0, 370.0, 550.0] { bank(&mut t, V2::new(x, 10.0), V2::new(x, 690.0)); }
    t
}
pub const BOCAGE_OBJ: V2 = V2 { x: 280.0, y: 302.0 };

pub fn bocage(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(280.0, 75.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(280.0, 304.0), -std::f64::consts::FRAC_PI_2, Some(300.0), cfg);
    }
    for p in w.persons.iter_mut() {
        if p.side == GER { p.posture = Posture::Kneeling; p.pos.y = p.pos.y.max(302.0); }
        if p.side == US { p.posture = Posture::Kneeling; p.pos.y = p.pos.y.min(97.0); }
    }
    // Firing ports cut through the hedges at each man's position on both banks, and two gates per field side.
    let ports: Vec<V2> = w.persons.iter().map(|p| V2::new(p.pos.x, if p.side == GER { 300.0 } else { 100.0 })).collect();
    w.terrain.cut_gaps(Material::Hedge, &ports, 1.2);
    w.terrain.cut_gaps(Material::Hedge, &[V2::new(100.0, 300.0), V2::new(460.0, 300.0), V2::new(230.0, 100.0), V2::new(330.0, 100.0)], 4.0);
    give_order(&mut w, us, Task::Assault { obj: BOCAGE_OBJ }, true);
    give_order(&mut w, ger, Task::Defend { pos: V2::new(280.0, 304.0), facing: -std::f64::consts::FRAC_PI_2 }, true);
    w
}
