//! drill-squad-ger-mixed: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::GER;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-squad-ger-mixed", order: 330, status: Status::Ready,
        title: "German Gruppe formations, mixed ground", subtitle: "Copse, wheat, wall, hedgerow, fold",
        section: Section::Drill, group: "Movement and formations", biome: None,
        summary: "Training field, mixed ground: the Gruppe movement drill",
        terrain: Arc::new(drills::field_mixed), build: Arc::new(drills::drill_squad_ger), kind: Kind::Exercise, ends: None, attacker: GER, objective: drills::MOVE_TO, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
