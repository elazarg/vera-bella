//! cqb-pair: close-combat test bed (rb-sim `exercises`, expectations in `exercises::EXPECT`).
use crate::scenario::prelude::*;
use crate::exercises;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "cqb-pair", order: 240, status: Status::Ready,
        title: "Pair assaults a trench bay", subtitle: "Thompson and M1 v one rifleman",
        section: Section::Cqb, group: "Trench fighting", biome: None,
        summary: "Close combat: two men (Thompson, M1) assault a trench bay held by one rifleman from a bank 20 m off; no grenades, no support",
        terrain: Arc::new(exercises::bay_terrain), build: Arc::new(exercises::pair), kind: Kind::Exercise, ends: None, attacker: US, objective: V2::new(80.0, 80.0), pack: "1944",
        gallery_limit_s: 180.0, gallery_hz: Some(5), gallery_seeds: Some(1),
    }
}
