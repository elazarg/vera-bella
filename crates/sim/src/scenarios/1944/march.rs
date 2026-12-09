//! march: company road march out of contact (P9 Element tests); `march_world` is also the
//! synthetic march of `rb scale`.
use crate::scenario::prelude::*;
use super::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "march", order: 100, status: Status::Ready,
        title: "Company road march", subtitle: "Three platoons, 3.25 km, no enemy",
        section: Section::Other, group: "", biome: None,
        summary: "Company road march: three platoons in wedges walk 3.25 km over rolling farmland; no enemy",
        terrain: Arc::new(march_terrain), build: Arc::new(march), kind: Kind::Exercise, ends: None, attacker: US, objective: MARCH_OBJ, pack: "1944",
        gallery_limit_s: 3000.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}

// ------------------------------------------------------------------ marches (P9 Element tests)

/// Rolling farmland without cover or crops, `width` × `depth` m: gentle hills of a few metres
/// (slopes up to ~3 %), so the march speed law sees slope but no vegetation.
pub fn march_terrain_sized(width: f64, depth: f64, cell: f64) -> Terrain {
    let mut t = Terrain::flat(width, depth, cell);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        t.height_m[j * t.nx + i] = (6.0 * (y / 450.0).sin() * (x / 700.0).cos() + 0.002 * y) as f32;
    }}
    t
}

/// Platoons abreast of one another on a march front, at most 9 to a row 250 m apart, rows
/// 400 m apart.
pub const MARCH_FRONT_M: f64 = 250.0;
pub const MARCH_ROW_M: f64 = 400.0;

/// Size of the map for `platoons` marching `march_m` (width, depth), m.
pub fn march_extent(platoons: usize, march_m: f64) -> (f64, f64) {
    let cols = platoons.clamp(1, 9);
    let rows = platoons.div_ceil(cols);
    (400.0 + (cols - 1) as f64 * MARCH_FRONT_M, 450.0 + (rows - 1) as f64 * MARCH_ROW_M + march_m)
}

/// `platoons` US rifle platoons (a company is 3, a battalion 9, a regiment 27 rifle
/// platoons) marching north in wedges at the walk, each to a point straight ahead at the far
/// end of the map. No enemy.
pub fn march_world(cfg: &ScenarioConfig, terrain: &Terrain, platoons: usize) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let cols = platoons.clamp(1, 9);
    let rows = platoons.div_ceil(cols);
    let x0 = (terrain.width_m() - (cols - 1) as f64 * MARCH_FRONT_M) / 2.0;
    let mut plts = vec![];
    {
        let mut b = Builder::new(&mut w);
        for k in 0..platoons {
            let c = V2::new(x0 + (k % cols) as f64 * MARCH_FRONT_M, 150.0 + (k / cols) as f64 * MARCH_ROW_M);
            plts.push((build_unit(&mut b, "us_platoon", c, std::f64::consts::FRAC_PI_2, None, cfg), c));
        }
    }
    let end = terrain.depth_m() - 300.0 - (rows - 1) as f64 * MARCH_ROW_M;
    for (u, c) in plts {
        let to = V2::new(c.x, c.y + end - 150.0);
        give_order(&mut w, u, Task::Move { to, formation: Formation::Wedge, pace: Pace::Walk }, true);
    }
    w
}

/// Company road march (3 platoons, 3.25 km), no enemy: arrival times coarse against fine.
pub fn march_terrain() -> Terrain { let (x, y) = march_extent(3, 3250.0); march_terrain_sized(x, y, 4.0) }
pub fn march(cfg: &ScenarioConfig, terrain: &Terrain) -> World { march_world(cfg, terrain, 3) }
pub const MARCH_OBJ: V2 = V2 { x: 450.0, y: 3400.0 };
