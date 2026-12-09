//! drill-platoon-us: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-platoon-us", order: 340, status: Status::Ready,
        title: "US platoon formations", subtitle: "Three squads, 1 km",
        section: Section::Drill, group: "Movement and formations", biome: None,
        summary: "Training field, open: US rifle platoon moves 1 km with the squad drill's formation changes, given by the platoon leader",
        terrain: Arc::new(drills::field_open), build: Arc::new(drills::drill_platoon_us), kind: Kind::Exercise, ends: None, attacker: US, objective: drills::MOVE_TO, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
