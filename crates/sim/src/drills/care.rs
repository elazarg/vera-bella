use rb_core::body::Gait;
use rb_core::control::{Act, Controller, Observation};
use rb_core::person::{Pace, Posture};
use rb_core::{PersonId, Side, V2};
use rb_data::scenario::CasualtyTransfer;
use crate::Sim;

pub(crate) const ARRIVAL_M: f64 = 0.5;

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
}

impl Controller for Bearer {
    fn kind(&self) -> &'static str { "exercise bearer" }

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
pub(crate) fn setup(sim: &mut Sim, side: Side, aid_post: V2, transfer: CasualtyTransfer) {
    let assigned = |role| {
        let mut people = sim.w.persons.iter().filter(|p| p.side == side && p.billet == role);
        let who = people.next()?.id;
        people.next().is_none().then_some(who)
    };
    let (Some(bearer), Some(patient)) = (assigned(transfer.bearer), assigned(transfer.patient)) else {
        sim.w.log.push(rb_core::events::Event::Note {
            t: sim.w.t, who: None, text: "casualty transfer assignments are unavailable in the built roster".into(),
        });
        return;
    };
    sim.assign_casualty_transfer(bearer, patient, aid_post);
    let p = sim.w.person_mut(patient);
    // The exercise starts with a live simulated patient who cannot walk.
    p.body.capacities.gait = Gait::Immobile;
    p.body.capacities.mobility = 0.0;
    p.posture = Posture::Prone;
    sim.controllers[patient.0 as usize] = Box::new(Patient);
    sim.controllers[bearer.0 as usize] = Box::new(Bearer {
        patient, aid_post, pickup_at_s: transfer.pickup_at_s, started: false, released: false,
    });
}
