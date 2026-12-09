//! drill-fm-ger: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::GER;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-fm-ger", order: 370, status: Status::Ready,
        title: "German Gruppe fire and movement", subtitle: "Marked position 300 m ahead",
        section: Section::Drill, group: "Fire and movement · blank fire", biome: None,
        summary: "Training field, blank fire: Gruppe fire and movement on a marked position 300 m ahead",
        terrain: Arc::new(drills::field_open), build: Arc::new(drills::drill_fm_ger), kind: Kind::Exercise, ends: None, attacker: GER, objective: drills::FM_OBJ, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
