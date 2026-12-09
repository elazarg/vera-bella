//! drill-squad-us-mixed: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-squad-us-mixed", order: 310, status: Status::Ready,
        title: "US squad formations, mixed ground", subtitle: "Copse, wheat, wall, hedgerow, fold",
        section: Section::Drill, group: "Movement and formations", biome: None,
        summary: "Training field, mixed ground (copse, wheat, wall, hedgerow, fold): the US squad movement drill",
        terrain: Arc::new(drills::field_mixed), build: Arc::new(drills::drill_squad_us), kind: Kind::Exercise, ends: None, attacker: US, objective: drills::MOVE_TO, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
