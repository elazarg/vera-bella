//! drill-squad-us: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-squad-us", order: 300, status: Status::Ready,
        title: "US squad formations", subtitle: "Open field · column, wedge, skirmishers",
        section: Section::Drill, group: "Movement and formations", biome: None,
        summary: "Training field, open: US rifle squad moves 1 km; column, wedge, halt, resume, skirmishers, column on signal",
        terrain: drills::field_open, build: drills::drill_squad_us, kind: Kind::Exercise, attacker: US, objective: drills::MOVE_TO, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
