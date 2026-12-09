//! drill-march-us, drill-march-ger: an approach march on the training field, no enemy (docs/19).
//!
//! A rifle platoon with the approach-march load (the pack's `load.approach_kg` on the fighting
//! load) marches `MARCH_KM` north in column at the walk over open, gently rolling ground. What
//! it shows: the march rate against FM 21-18 (2.5 mph with halts, ~4.8 km/h on the move), the
//! energy and endurance each man spends (Pandolf, Bink), and whether the men with the heavy loads
//! (the MG team, the BAR team) fall behind. There are no hourly halts: the doctrine has none yet.
//! The measurements are in `tests/physique.rs` (`march_drill`).
use crate::scenario::prelude::*;
use crate::scenarios::era1944::sides::{GER, US};

/// Length of the march, km.
pub const MARCH_KM: f64 = 8.0;
/// Start and end of the march: 150 m from the south edge, `MARCH_KM` north.
pub const START: V2 = V2 { x: 150.0, y: 150.0 };
pub const END: V2 = V2 { x: 150.0, y: 150.0 + MARCH_KM * 1000.0 };

/// Open farmland 300 m wide, the march's length and 450 m more: micro-relief on a level field
/// (with swells of a few metres men lost sight of their leaders over the crests and halted for
/// good: a doctrine matter, not the march's).
pub fn field_long() -> Terrain {
    let mut t = Terrain::flat(300.0, MARCH_KM * 1000.0 + 450.0, 4.0);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v();
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        t.height_m[j * t.nx + i] = (0.0002 * y + 0.5 * (x / 90.0).cos()) as f32;
    }}
    t
}

fn march(cfg: &ScenarioConfig, terrain: &Terrain, side: Side) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let plt = {
        let mut b = Builder::new(&mut w);
        b.approach_load = true;
        build_unit(&mut b, if side == US { "us_platoon" } else { "german_platoon" }, START, FRAC_PI_2, Some(60.0), cfg)
    };
    give_order(&mut w, plt, Task::Move { to: END, formation: Formation::Column, pace: Pace::Walk }, true);
    w
}
pub fn march_us(cfg: &ScenarioConfig, t: &Terrain) -> World { march(cfg, t, US) }
pub fn march_ger(cfg: &ScenarioConfig, t: &Terrain) -> World { march(cfg, t, GER) }

pub fn scenarios() -> Vec<Scenario> {
    let one = |name: &'static str, order: u32, title: &'static str, side: Side, build: fn(&ScenarioConfig, &Terrain) -> World| Scenario {
        name, order, status: Status::Ready, title, subtitle: "Approach-march load, 8 km in column",
        section: Section::Drill, group: "Marches", biome: None,
        summary: "Training field, open: a rifle platoon with the approach-march load marches 8 km in column at the walk; march rate, energy, endurance and stragglers (docs/19)",
        terrain: Arc::new(field_long), build: Arc::new(build), kind: Kind::Exercise, ends: None, attacker: side, objective: END, pack: "1944",
        gallery_limit_s: 7200.0, gallery_hz: Some(1), gallery_seeds: Some(1),
    };
    vec![one("drill-march-us", 395, "US platoon approach march", US, march_us), one("drill-march-ger", 396, "German Zug approach march", GER, march_ger)]
}
