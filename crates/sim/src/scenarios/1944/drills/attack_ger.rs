//! drill-attack-ger: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::GER;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-attack-ger", order: 390, status: Status::Ready,
        title: "German Zug attack", subtitle: "Objective 450 m ahead",
        section: Section::Drill, group: "Platoon attack · blank fire", biome: None,
        summary: "Training field, blank fire: Zug attack on a marked objective 450 m ahead",
        terrain: Arc::new(drills::field_mixed), build: Arc::new(drills::drill_attack_ger), kind: Kind::Exercise, ends: None, attacker: GER, objective: drills::ATTACK_OBJ, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
