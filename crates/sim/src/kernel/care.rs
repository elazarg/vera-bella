//! Explicit transport of casualties on foot. A patient's body mass is shared among the
//! carriers and contributes to their movement and fatigue through the existing load model.
use super::Sim;
use rb_core::events::Event;
use rb_core::org::Fidelity;
use rb_core::person::Person;
use rb_core::{PersonId, UnitId, V2};

/// Maximum distance to lift a casualty, in metres.
const CARRY_REACH_M: f64 = 3.0;
/// Extra slack before a moving carrier loses their grip, in metres.
const CARRY_SLACK_M: f64 = 1.0;

#[derive(Clone, Debug)]
struct Carry {
    carrier: PersonId,
    patient: PersonId,
    load_kg: f64,
}

#[derive(Clone, Debug)]
struct TransferExercise {
    bearer: PersonId,
    patient: PersonId,
    aid_post: V2,
    delivered: bool,
}

#[derive(Clone, Debug, Default)]
pub(super) struct CareState {
    carries: Vec<Carry>,
    exercise: Option<TransferExercise>,
}

impl Sim {
    pub(crate) fn assign_casualty_transfer(&mut self, bearer: PersonId, patient: PersonId, aid_post: V2) {
        self.care.exercise = Some(TransferExercise { bearer, patient, aid_post, delivered: false });
    }

    pub(crate) fn casualty_transfer_delivered(&self) -> bool {
        self.care.exercise.as_ref().is_some_and(|exercise| {
            let patient = self.w.person(exercise.patient);
            exercise.delivered && !patient.body.dead && !self.is_being_carried(patient.id)
                && patient.pos.dist_le(exercise.aid_post, crate::drills::care::ARRIVAL_M)
        })
    }

    pub(super) fn carry(&mut self, carrier: PersonId, patient: Option<PersonId>) {
        let Some(patient) = patient else {
            let Some(patient) = self.leave_carry(carrier) else {
                return self.refuse(carrier, "carrying nobody");
            };
            if let Some(exercise) = &mut self.care.exercise {
                let p = self.w.person(patient);
                if exercise.bearer == carrier && exercise.patient == patient && !p.body.dead
                    && p.pos.dist_le(exercise.aid_post, crate::drills::care::ARRIVAL_M)
                    && self.w.person(carrier).pos.dist_le(exercise.aid_post, crate::drills::care::ARRIVAL_M)
                    && !self.care.carries.iter().any(|c| c.patient == patient)
                {
                    exercise.delivered = true;
                }
            }
            return;
        };
        if !self.free(carrier) {
            return self.refuse(carrier, "busy");
        }
        if self.care.carries.iter().any(|c| c.carrier == carrier) {
            return self.refuse(carrier, "already carrying");
        }
        let p = self.w.person(carrier);
        let Some(q) = self.w.persons.get(patient.0 as usize) else {
            return self.refuse(carrier, "nobody to carry");
        };
        if carrier == patient || p.side != q.side || !self.can_be_carried(q) {
            return self.refuse(carrier, "nobody to carry");
        }
        if !self.can_carry(p) {
            return self.refuse(carrier, "cannot carry");
        }
        if q.pos.dist(p.pos) > CARRY_REACH_M {
            return self.refuse(carrier, "patient not within reach");
        }
        let q = self.w.person_mut(patient);
        q.move_to = None;
        q.vel = V2::ZERO;
        self.care.carries.push(Carry { carrier, patient, load_kg: 0.0 });
        self.share_carry_load(patient);
        self.w.log.push(Event::CasualtyCarry { t: self.w.t, carrier, patient, carrying: true });
        self.w.log.push(Event::Note {
            t: self.w.t, who: Some(carrier), text: format!("casualty carried: #{}", patient.0),
        });
    }

    pub(super) fn is_being_carried(&self, patient: PersonId) -> bool {
        self.care.carries.iter().any(|c| c.patient == patient)
    }

    pub(crate) fn unit_has_carry(&self, unit: UnitId) -> bool {
        self.care.carries.iter().any(|c| {
            self.w.person(c.carrier).unit == unit || self.w.person(c.patient).unit == unit
        })
    }

    fn on_foot(&self, p: &Person) -> bool {
        self.w.unit(p.unit).fidelity == Fidelity::Entity
            && self.w.aboard_of(p.id).is_none()
            && self.w.mounted(p.id).is_none()
    }

    fn can_carry(&self, p: &Person) -> bool {
        p.can_act() && p.body.capacities.can_walk() && self.on_foot(p)
    }

    fn can_be_carried(&self, p: &Person) -> bool {
        !p.body.dead && !p.out_of_action && p.is_casualty() && self.on_foot(p)
    }

    fn leave_carry(&mut self, carrier: PersonId) -> Option<PersonId> {
        let i = self.care.carries.iter().position(|c| c.carrier == carrier)?;
        let carry = self.care.carries.remove(i);
        self.w.person_mut(carrier).kit.carried_kg -= carry.load_kg;
        if self.is_being_carried(carry.patient) {
            self.share_carry_load(carry.patient);
        } else {
            self.w.person_mut(carry.patient).vel = V2::ZERO;
        }
        self.w.log.push(Event::CasualtyCarry { t: self.w.t, carrier, patient: carry.patient, carrying: false });
        self.w.log.push(Event::Note {
            t: self.w.t, who: Some(carrier), text: format!("casualty put down: #{}", carry.patient.0),
        });
        Some(carry.patient)
    }

    fn share_carry_load(&mut self, patient: PersonId) {
        let count = self.care.carries.iter().filter(|c| c.patient == patient).count();
        let each = self.w.person(patient).physio.mass_kg / count as f64;
        for carry in self.care.carries.iter_mut().filter(|c| c.patient == patient) {
            self.w.person_mut(carry.carrier).kit.carried_kg += each - carry.load_kg;
            carry.load_kg = each;
        }
    }

    /// Update carried patients after their carriers have moved.
    pub(super) fn carry_step(&mut self) {
        if self.care.carries.is_empty() {
            return;
        }
        let release: Vec<_> = self.care.carries.iter().filter_map(|c| {
            let carrier = self.w.person(c.carrier);
            let patient = self.w.person(c.patient);
            (!self.can_carry(carrier)
                || !self.can_be_carried(patient)
                || carrier.pos.dist(patient.pos) > CARRY_REACH_M + CARRY_SLACK_M)
                .then_some(c.carrier)
        }).collect();
        for carrier in release {
            self.leave_carry(carrier);
        }
        let mut patients: Vec<_> = self.care.carries.iter().map(|c| c.patient).collect();
        patients.sort_unstable();
        patients.dedup();
        for patient in patients {
            let mut count = 0.0;
            let mut pos = V2::ZERO;
            let mut vel = V2::ZERO;
            for carry in self.care.carries.iter().filter(|c| c.patient == patient) {
                let carrier = self.w.person(carry.carrier);
                count += 1.0;
                pos = pos + carrier.pos;
                vel = vel + carrier.vel;
            }
            let p = self.w.person_mut(patient);
            p.pos = pos * (1.0 / count);
            p.vel = vel * (1.0 / count);
            p.move_to = None;
        }
    }
}
