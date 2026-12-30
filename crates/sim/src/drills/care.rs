use rb_core::body::Gait;
use rb_core::control::{Act, Controller, Observation};
use rb_core::person::{Pace, Posture};
use rb_core::{PersonId, Side, V2};
use rb_data::scenario::CasualtyTransfer;
use crate::Sim;

pub(crate) const ARRIVAL_M: f64 = 0.5;
/// Station half-spacing for a manual team without a rigid litter.
const STATION_OFFSET_M: f64 = 0.7;

struct Patient;
impl Controller for Patient {
    fn kind(&self) -> &'static str { "exercise patient" }
    fn step(&mut self, _: &Observation) -> Vec<Act> { Vec::new() }
}

struct Bearer {
    patient: PersonId,
    aid_post: V2,
    pickup_at_s: f64,
    started: bool,
    released: bool,
    assistant: bool,
    cleared: bool,
}

impl Controller for Bearer {
    fn kind(&self) -> &'static str { if self.assistant { "assistant bearer" } else { "exercise bearer" } }
    fn reason(&self) -> &str {
        if !self.cleared { "" }
        else if self.released { "At the aid post" }
        else { "Cleared to take the litter to the aid post" }
    }

    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        if self.released {
            return Vec::new();
        }
        if !self.started {
            if obs.t < self.pickup_at_s { return Vec::new() }
            self.started = true;
            return vec![Act::Carry(Some(self.patient)), Act::Move { to: self.aid_post, pace: Pace::Walk }];
        }
        if obs.me.pos.dist_le(self.aid_post, ARRIVAL_M) {
            self.released = true;
            return vec![Act::Stop, Act::Carry(None)];
        }
        Vec::new()
    }
}

/// Configure the exercise participants selected by the scenario data.
pub(crate) fn setup(sim: &mut Sim, side: Side, aid_post: V2, transfer: CasualtyTransfer, party: Option<&str>) {
    let assigned = |role| {
        let mut people = sim.w.persons.iter().filter(|p| p.side == side && p.billet == role &&
            party.is_none_or(|name| sim.w.unit(p.unit).name == name && sim.w.unit(p.unit).parent.is_none()));
        let who = people.next()?.id;
        people.next().is_none().then_some(who)
    };
    let (Some(bearer), Some(patient)) = (assigned(transfer.bearer), assigned(transfer.patient)) else {
        sim.w.log.push(rb_core::events::Event::Note {
            t: sim.w.t, who: None, text: "casualty transfer assignments are unavailable in the built roster".into(),
        });
        return;
    };
    let carrier = sim.w.person(bearer);
    let mut stations = vec![(bearer, aid_post)];
    if let Some(role) = transfer.assistant {
        let Some(assistant) = assigned(role).map(|id| sim.w.person(id)).filter(|a| a.pos != carrier.pos) else {
            sim.w.log.push(rb_core::events::Event::Note {
                t: sim.w.t, who: None, text: "team transfer requires an assistant with a distinct starting position".into(),
            });
            return;
        };
        // A rigid litter translates along the straight exercise course. Keep
        // the original offsets at both ends so neither handle changes hands.
        let delta = carrier.pos - assistant.pos;
        let offset = if transfer.litter_kg > 0.0 { delta * 0.5 } else { delta.norm() * STATION_OFFSET_M };
        stations[0].1 = aid_post + offset;
        stations.push((assistant.id, aid_post - offset));
        // The roster format requires equipment entries. The team exercise starts without them.
        for who in [bearer, assistant.id, patient] {
            unarm(sim, who);
        }
    }
    let p = sim.w.person_mut(patient);
    // The exercise starts with a live simulated patient who cannot walk.
    p.body.capacities.gait = Gait::Immobile;
    p.body.capacities.mobility = 0.0;
    p.posture = Posture::Prone;
    sim.controllers[patient.0 as usize] = Box::new(Patient);
    for &(who, station) in &stations {
        sim.controllers[who.0 as usize] = Box::new(Bearer {
            patient, aid_post: station, pickup_at_s: transfer.pickup_at_s,
            started: false, released: false, assistant: who != bearer, cleared: party.is_some(),
        });
    }
    sim.assign_casualty_transfer(stations, patient, aid_post, transfer.litter_kg, transfer.airlift);
}

pub(crate) fn unarm(sim: &mut Sim, who: PersonId) {
    let kit = &mut sim.w.person_mut(who).kit;
    kit.weapon = None;
    kit.second = None;
    kit.grenades = 0;
    kit.smoke_grenades = 0;
    kit.load.crew_ammo_kg = 0.0;
    kit.load.mates_ammo_kg = 0.0;
    kit.carried_kg = kit.load.equipment_kg + kit.load.role_kg;
}
