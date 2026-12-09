//! meeting: both platoons advance along the crest valley (`counterattack`'s ground) and meet.
use crate::scenario::prelude::*;
use super::counterattack::crest_terrain;
use super::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "meeting", order: 60, status: Status::Ready,
        title: "Meeting engagement", subtitle: "Both platoons advance up a valley and collide",
        section: Section::Battle, group: "", biome: Some("late"),
        summary: "Both platoons advance along a valley with copses and walls and meet",
        terrain: Arc::new(crest_terrain), build: Arc::new(meeting), kind: Kind::Meeting, ends: None, attacker: US, objective: V2 { x: 300.0, y: 800.0 }, pack: "1944",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: None,
    }
}

pub fn meeting(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(300.0, 150.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(300.0, 1420.0), -std::f64::consts::FRAC_PI_2, Some(120.0), cfg);
    }
    for u in [us, ger] { for c in w.unit(u).children.clone() { w.unit_mut(c).formation = Formation::Wedge; } }
    give_order(&mut w, us, Task::Move { to: V2::new(300.0, 1300.0), formation: Formation::Wedge, pace: Pace::Walk }, true);
    give_order(&mut w, ger, Task::Move { to: V2::new(300.0, 300.0), formation: Formation::Wedge, pace: Pace::Walk }, true);
    w
}
