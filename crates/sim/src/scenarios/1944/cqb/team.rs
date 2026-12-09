//! cqb-team: close-combat test bed (rb-sim `exercises`, expectations in `exercises::EXPECT`).
use crate::scenario::prelude::*;
use crate::exercises;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "cqb-team", order: 270, status: Status::Ready,
        title: "Fire team clears a trench", subtitle: "Four men with grenades",
        section: Section::Cqb, group: "Trench fighting", biome: None,
        summary: "Close combat: a fire team of four (2 Thompson, 2 M1, grenades) assaults the end of a trench held by two (MP 40, Kar 98k) from 20 m",
        terrain: Arc::new(exercises::trench_end_terrain), build: Arc::new(exercises::team), kind: Kind::Exercise, ends: None, attacker: US, objective: V2::new(80.0, 80.0), pack: "1944",
        gallery_limit_s: 180.0, gallery_hz: Some(5), gallery_seeds: Some(1),
    }
}
