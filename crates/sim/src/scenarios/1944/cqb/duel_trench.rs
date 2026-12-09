//! cqb-duel-trench: close-combat test bed (rb-sim `exercises`, expectations in `exercises::EXPECT`).
use crate::scenario::prelude::*;
use crate::exercises;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "cqb-duel-trench", order: 220, status: Status::Ready,
        title: "SMG duel in a trench", subtitle: "Thompson v MP 40, one straight trench",
        section: Section::Cqb, group: "Duels", biome: None,
        summary: "Close combat: Thompson v MP 40, 10 m apart in one straight trench, both crouched and alert",
        terrain: Arc::new(exercises::straight_trench), build: Arc::new(exercises::duel_trench), kind: Kind::Exercise, ends: None, attacker: US, objective: V2::new(80.0, 80.0), pack: "1944",
        gallery_limit_s: 180.0, gallery_hz: Some(5), gallery_seeds: Some(1),
    }
}
