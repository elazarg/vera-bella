//! drill-attack-us: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-attack-us", order: 380, status: Status::Ready,
        title: "US platoon attack", subtitle: "Base of fire and manoeuvre, objective 450 m",
        section: Section::Drill, group: "Platoon attack · blank fire", biome: None,
        summary: "Training field, blank fire: US platoon attack on a marked objective 450 m ahead (base of fire, manoeuvre, assault, consolidation)",
        terrain: Arc::new(drills::field_mixed), build: Arc::new(drills::drill_attack_us), kind: Kind::Exercise, ends: None, attacker: US, objective: drills::ATTACK_OBJ, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
