//! cqb-pair-supported: close-combat test bed (rb-sim `exercises`, expectations in `exercises::EXPECT`).
use crate::scenario::prelude::*;
use crate::exercises;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "cqb-pair-supported", order: 260, status: Status::Ready,
        title: "Pair assault with MG support", subtitle: "M1919 on the bay from 85 m",
        section: Section::Cqb, group: "Trench fighting", biome: None,
        summary: "Close combat: cqb-pair (no grenades) with an M1919 firing on the bay from 85 m",
        terrain: Arc::new(exercises::bay_terrain), build: Arc::new(exercises::pair_supported), kind: Kind::Exercise, ends: None, attacker: US, objective: V2::new(80.0, 80.0), pack: "1944",
        gallery_limit_s: 180.0, gallery_hz: Some(5), gallery_seeds: Some(1),
    }
}
