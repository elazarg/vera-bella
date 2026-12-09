//! approach: a 3.2 km movement to contact onto the hedgerow position (Element tier on the march).
use crate::scenario::prelude::*;
use super::march::march_terrain_sized;
use super::sides::{GER, US};

pub fn scenario() -> Scenario {
    Scenario {
        name: "approach", order: 90, status: Status::Ready,
        title: "Long approach to contact", subtitle: "3.2 km at the walk onto the walled position",
        section: Section::Battle, group: "", biome: None,
        summary: "Long approach: a US platoon moves to contact at the walk, 3.2 km onto the hedgerow position (Element tier on the march; run with --limit 3600)",
        terrain: Arc::new(approach_terrain), build: Arc::new(approach), kind: Kind::Attack, ends: None, attacker: US, objective: APPROACH_OBJ, pack: "1944",
        gallery_limit_s: 3600.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}

/// Long approach: the hedgerow position (a German platoon behind a stone wall at a wood edge)
/// at the end of a 3.2 km movement to contact over rolling farmland, 600 × 3600 m. The US platoon is an
/// Element for the first ~1.8 km (beyond the detection bound, `FidelityPolicy::refine_m`).
pub fn approach_terrain() -> Terrain {
    let mut t = march_terrain_sized(600.0, 3600.0, 4.0);
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        if (2820.0..3020.0).contains(&y) { t.veg_height_m[k] = 0.9; t.veg_extinction[k] = 0.04; } // standing wheat
        if y > 3315.0 { t.veg_height_m[k] = 15.0; t.veg_extinction[k] = 0.12; } // wood behind the German line
        if (80.0..160.0).contains(&x) && (3080.0..3160.0).contains(&y) { t.veg_height_m[k] = 6.0; t.veg_extinction[k] = 0.15; } // copse
    }}
    t.walls.push(Wall { a: V2::new(60.0, 3300.0), b: V2::new(540.0, 3300.0), height_m: 0.8, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(200.0, 2960.0), b: V2::new(330.0, 2960.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t
}
pub const APPROACH_OBJ: V2 = V2 { x: 300.0, y: 3300.0 };

pub fn approach(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(300.0, 120.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(300.0, 3306.0), -std::f64::consts::FRAC_PI_2, Some(360.0), cfg);
    }
    for p in w.persons.iter_mut().filter(|p| p.side == GER) { p.posture = Posture::Kneeling; }
    // A movement to contact at the walk (FM 7-10, 1942: the approach march), onto the position.
    give_order(&mut w, us, Task::Move { to: APPROACH_OBJ, formation: Formation::Wedge, pace: Pace::Walk }, true);
    give_order(&mut w, ger, Task::Defend { pos: V2::new(300.0, 3306.0), facing: -std::f64::consts::FRAC_PI_2 }, true);
    w
}
