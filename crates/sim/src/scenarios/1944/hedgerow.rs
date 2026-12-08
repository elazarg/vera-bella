//! hedgerow: a US rifle platoon attacks a German platoon behind a stone wall at a wood edge.
use crate::scenario::prelude::*;
use super::sides::{GER, US};

pub fn scenario() -> Scenario {
    Scenario {
        name: "hedgerow", order: 10, status: Status::Ready,
        title: "Attack on a walled position", subtitle: "Open rolling ground · ~1 km approach",
        section: Section::Battle, group: "", biome: Some("summer"),
        summary: "US rifle platoon attacks a German platoon behind a stone wall across ~1 km of open rolling ground",
        terrain: hedgerow_terrain, build: hedgerow, kind: Kind::Attack, attacker: US, objective: OBJECTIVE, pack: "1944",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: None,
    }
}

/// Hedgerow country, 600 m × 1600 m. A German platoon holds a low stone wall along a wood edge
/// at y ≈ 1100; a US platoon starts behind a low ridge at y ≈ 120 with orders to take the wall.
pub fn hedgerow_terrain() -> Terrain {
    let mut t = Terrain::flat(600.0, 1600.0, 4.0);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let ridge = 7.0 * (-((y - 380.0) / 90.0).powi(2)).exp();
        let rise = 0.006 * y + 1.5 * ((x / 120.0).sin() * (y / 210.0).cos());
        let k = j * t.nx + i;
        t.height_m[k] = (ridge + rise) as f32;
        if (620.0..820.0).contains(&y) { t.veg_height_m[k] = 0.9; t.veg_extinction[k] = 0.04; } // standing wheat
        if y > 1115.0 { t.veg_height_m[k] = 15.0; t.veg_extinction[k] = 0.12; } // wood behind the German line
        if (80.0..160.0).contains(&x) && (880.0..960.0).contains(&y) { t.veg_height_m[k] = 6.0; t.veg_extinction[k] = 0.15; } // copse
    }}
    // German line: low stone wall at the wood edge.
    t.walls.push(Wall { a: V2::new(60.0, 1100.0), b: V2::new(540.0, 1100.0), height_m: 0.8, thickness_m: 0.5, material: Material::Stone });
    // A broken field wall halfway, and a hedgerow on the west flank.
    t.walls.push(Wall { a: V2::new(200.0, 760.0), b: V2::new(330.0, 760.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(400.0, 770.0), b: V2::new(470.0, 772.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(60.0, 300.0), b: V2::new(60.0, 1080.0), height_m: 2.5, thickness_m: 1.5, material: Material::Hedge });
    t
}

pub const OBJECTIVE: V2 = V2 { x: 300.0, y: 1100.0 };

pub fn hedgerow(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(300.0, 120.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(300.0, 1106.0), -std::f64::consts::FRAC_PI_2, Some(360.0), cfg);
    }
    for p in w.persons.iter_mut().filter(|p| p.side == GER) { p.posture = Posture::Kneeling; }
    give_order(&mut w, us, Task::Assault { obj: OBJECTIVE }, true);
    give_order(&mut w, ger, Task::Defend { pos: V2::new(300.0, 1106.0), facing: -std::f64::consts::FRAC_PI_2 }, true);
    w
}
