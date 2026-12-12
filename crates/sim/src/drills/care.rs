use rb_core::body::Gait;
use rb_core::control::{Act, Controller, Observation};
use rb_core::org::Billet;
use rb_core::person::{Pace, Posture};
use rb_core::{PersonId, V2};
use crate::{scenario::Scenario, Sim};

pub(crate) const SCENARIO: &str = "drill-casualty-transfer";
const ARRIVAL_M: f64 = 0.5;

struct Patient;
impl Controller for Patient {
    fn kind(&self) -> &'static str { "exercise patient" }
    fn step(&mut self, _: &Observation) -> Vec<Act> { Vec::new() }
}

struct Bearer {
    patient: PersonId,
    aid_post: V2,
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

/// Configure only the named non-combat exercise. All experiment entry points use this setup.
pub(crate) fn setup(sim: &mut Sim, sc: &Scenario) -> Result<(), &'static str> {
    let [first, second] = sim.w.persons.as_slice() else {
        return Err("Casualty transfer needs one bearer and one exercise patient");
    };
    let (bearer, patient) = match (first.billet, second.billet) {
        (Billet::Medic, Billet::Rifleman) => (first.id, second.id),
        (Billet::Rifleman, Billet::Medic) => (second.id, first.id),
        _ => return Err("Assign the Medic as bearer and the Rifleman as patient"),
    };
    let p = sim.w.person_mut(patient);
    // The exercise starts with a live simulated patient who cannot walk.
    p.body.capacities.gait = Gait::Immobile;
    p.body.capacities.mobility = 0.0;
    p.posture = Posture::Prone;
    sim.controllers[patient.0 as usize] = Box::new(Patient);
    sim.controllers[bearer.0 as usize] = Box::new(Bearer {
        patient, aid_post: sc.objective, started: false, released: false,
    });

    Ok(())
}
