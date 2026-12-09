//! drill-fm-us: training-field drill without live enemy (rb-sim `drills`).
use crate::scenario::prelude::*;
use crate::drills;
use crate::scenarios::era1944::sides::US;

pub fn scenario() -> Scenario {
    Scenario {
        name: "drill-fm-us", order: 360, status: Status::Ready,
        title: "US squad fire and movement", subtitle: "Marked position 300 m ahead",
        section: Section::Drill, group: "Fire and movement · blank fire", biome: None,
        summary: "Training field, blank fire: US squad fire and movement on a marked position 300 m ahead (no enemy bodies)",
        terrain: Arc::new(drills::field_open), build: Arc::new(drills::drill_fm_us), kind: Kind::Exercise, ends: None, attacker: US, objective: drills::FM_OBJ, pack: "1944",
        gallery_limit_s: 1200.0, gallery_hz: None, gallery_seeds: Some(1),
    }
}
