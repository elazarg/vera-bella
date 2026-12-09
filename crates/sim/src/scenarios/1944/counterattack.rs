//! counterattack: a German platoon counterattacks a US platoon holding a crest (the crest
//! valley is shared with `meeting`).
use crate::scenario::prelude::*;
use super::sides::{GER, US};

pub fn scenario() -> Scenario {
    Scenario {
        name: "counterattack", order: 30, status: Status::Ready,
        title: "Counterattack on a crest", subtitle: "German platoon v US platoon behind a farm wall",
        section: Section::Battle, group: "", biome: Some("late"),
        summary: "German platoon counterattacks a US platoon holding a crest line with a farm wall",
        terrain: Arc::new(crest_terrain), build: Arc::new(counterattack), kind: Kind::Attack, ends: None, attacker: GER, objective: CREST_OBJ, pack: "1944",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: None,
    }
}

/// A broad valley 600 × 1600 m: a crest at y ≈ 450 with a farm wall, copses, scattered walls and a
/// wood at the north end.
pub fn crest_terrain() -> Terrain {
    let mut t = Terrain::flat(600.0, 1600.0, 4.0);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        let crest = 9.0 * (-((y - 450.0) / 120.0).powi(2)).exp();
        let swell = 4.0 * (-((y - 1000.0) / 150.0).powi(2)).exp();
        t.height_m[k] = (crest + swell + 1.2 * (x / 80.0).sin() * (y / 170.0).sin()) as f32;
        let copse = |cx: f64, cy: f64, r: f64| (x - cx).hypot(y - cy) < r;
        if copse(140.0, 700.0, 45.0) || copse(470.0, 860.0, 55.0) || copse(250.0, 1180.0, 40.0) { t.veg_height_m[k] = 8.0; t.veg_extinction[k] = 0.14; }
        if y > 1450.0 { t.veg_height_m[k] = 15.0; t.veg_extinction[k] = 0.12; }
        if (900.0..1050.0).contains(&y) && x > 300.0 { t.veg_height_m[k] = 0.9; t.veg_extinction[k] = 0.04; }
    }}
    t.rules.walls_block = true; // men route to gaps or climb (docs/09 WP 3.2)
    t.walls.push(Wall { a: V2::new(150.0, 455.0), b: V2::new(450.0, 455.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(80.0, 820.0), b: V2::new(220.0, 830.0), height_m: 1.1, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(330.0, 640.0), b: V2::new(420.0, 650.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(560.0, 300.0), b: V2::new(560.0, 1300.0), height_m: 2.5, thickness_m: 1.5, material: Material::Hedge });
    t
}
pub const CREST_OBJ: V2 = V2 { x: 300.0, y: 455.0 };

pub fn counterattack(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(300.0, 452.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(300.0, 1420.0), -std::f64::consts::FRAC_PI_2, Some(200.0), cfg);
    }
    for p in w.persons.iter_mut().filter(|p| p.side == US) { p.posture = Posture::Kneeling; p.pos.y = p.pos.y.min(451.0); }
    give_order(&mut w, ger, Task::Assault { obj: CREST_OBJ }, true);
    give_order(&mut w, us, Task::Defend { pos: V2::new(300.0, 452.0), facing: std::f64::consts::FRAC_PI_2 }, true);
    w
}
