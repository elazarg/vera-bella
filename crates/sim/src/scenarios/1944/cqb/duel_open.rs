//! cqb-duel-open: close-combat test bed (rb-sim `exercises`, expectations in `exercises::EXPECT`).
use crate::scenario::prelude::*;
use crate::exercises;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "cqb-duel-open", order: 200, status: Status::Ready,
        title: "Rifle duel in the open", subtitle: "M1 v Kar 98k at 10 m, both kneeling",
        section: Section::Cqb, group: "Duels", biome: None,
        summary: "Close combat: M1 v Kar 98k, 10 m, open ground, both kneeling and alert",
        terrain: Arc::new(exercises::open_terrain), build: Arc::new(exercises::duel_open), kind: Kind::Exercise, ends: None, attacker: US, objective: V2::new(80.0, 80.0), pack: "1944",
        gallery_limit_s: 180.0, gallery_hz: Some(5), gallery_seeds: Some(1),
    }
}
