//! cqb-traverse: close-combat test bed (rb-sim `exercises`, expectations in `exercises::EXPECT`).
use crate::scenario::prelude::*;
use crate::exercises;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "cqb-traverse", order: 230, status: Status::Ready,
        title: "Rounding a trench corner", subtitle: "Thompson gunner into an occupied bay",
        section: Section::Cqb, group: "Trench fighting", biome: None,
        summary: "Close combat: a Thompson gunner walks up a trench and rounds its corner into the bay where an alert MP 40 gunner waits 8 m on",
        terrain: Arc::new(exercises::traverse_trench), build: Arc::new(exercises::traverse), kind: Kind::Exercise, ends: None, attacker: US, objective: V2::new(80.0, 80.0), pack: "1944",
        gallery_limit_s: 180.0, gallery_hz: Some(5), gallery_seeds: Some(1),
    }
}
