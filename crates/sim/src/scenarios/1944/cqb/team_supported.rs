//! cqb-team-supported: close-combat test bed (rb-sim `exercises`, expectations in `exercises::EXPECT`).
use crate::scenario::prelude::*;
use crate::exercises;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "cqb-team-supported", order: 280, status: Status::Ready,
        title: "Fire team with MG support", subtitle: "M1919 across the trench from 70 m",
        section: Section::Cqb, group: "Trench fighting", biome: None,
        summary: "Close combat: cqb-team with an M1919 firing across the trench from 70 m to the west",
        terrain: Arc::new(exercises::trench_end_terrain), build: Arc::new(exercises::team_supported), kind: Kind::Exercise, ends: None, attacker: US, objective: V2::new(80.0, 80.0), pack: "1944",
        gallery_limit_s: 180.0, gallery_hz: Some(5), gallery_seeds: Some(1),
    }
}
