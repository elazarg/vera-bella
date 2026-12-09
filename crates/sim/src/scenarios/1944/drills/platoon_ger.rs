//! drill-platoon-ger: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::GER;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-platoon-ger", order: 350, status: Status::Ready,
        title: "German Zug formations", subtitle: "Three Gruppen, 1 km",
        section: Section::Drill, group: "Movement and formations", biome: None,
        summary: "Training field, open: German Zug moves 1 km with the Gruppe drill's formation changes, given by the Zugführer",
        terrain: Arc::new(drills::field_open), build: Arc::new(drills::drill_platoon_ger), kind: Kind::Exercise, ends: None, attacker: GER, objective: drills::MOVE_TO, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
