//! Explicit transport of casualties on foot. A patient's body mass is shared among the
//! carriers and contributes to their movement and fatigue through the existing load model.
use super::Sim;
use crate::airlift::{Flight, Phase};
use rb_core::events::Event;
use rb_core::org::Fidelity;
use rb_core::person::Person;
use rb_core::{PersonId, UnitId, V2};

/// Maximum distance to lift a casualty, in metres.
const CARRY_REACH_M: f64 = 3.0;
/// Extra slack before a moving carrier loses their grip, in metres.
const CARRY_SLACK_M: f64 = 1.0;
// Exercise animation intervals in seconds. No historical time calibration.
const LIFT_S: f64 = 1.15;
const LOWER_S: f64 = 1.0;

/// Collect each individual's terrain- and load-limited step before moving
/// either end of the practice litter. An absent proposal holds both ends.
pub(super) struct LitterMotion {
    pub ids: [usize; 2],
    pub ready: bool,
    pub proposals: [Option<(V2, f64, f64)>; 2],
}

#[derive(Clone, Debug)]
struct Carry {
    carrier: PersonId,
    patient: PersonId,
    load_kg: f64,
}

#[derive(Clone, Debug)]
struct TransferExercise {
    bearers: Vec<(PersonId, V2)>,
    litter_kg: f64,
    waiting: Option<PersonId>,
    patient: PersonId,
    aid_post: V2,
    delivered: bool,
    lifted_at: Option<f64>,
    lower_at: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct CareState {
    carries: Vec<Carry>,
    exercise: Option<TransferExercise>,
    flight: Option<Box<Flight>>,
}

impl CareState {
    pub(super) fn attached(&self, id: PersonId) -> bool {
        self.carries.iter().any(|c| c.carrier==id || c.patient==id)
    }
}

impl Sim {
    pub(crate) fn assign_casualty_transfer(&mut self, bearers: Vec<(PersonId, V2)>, patient: PersonId, aid_post: V2, litter_kg: f64, flight: Option<rb_data::scenario::AirliftDef>) {
        self.care.flight = flight.map(|def| Box::new(Flight::new(def, self.w.seed, patient, aid_post, self.w.terrain.depth_m())));
        self.care.exercise = Some(TransferExercise { bearers, patient, aid_post, litter_kg, waiting: None, delivered: false, lifted_at: None, lower_at: None });
    }

    /// The practice litter is associated with one specific patient.
    pub fn litter_patient(&self) -> Option<PersonId> {
        self.care.exercise.as_ref().filter(|e| e.litter_kg > 0.0).map(|e| e.patient)
    }

    pub fn airlift(&self) -> Option<&Flight> { self.care.flight.as_deref() }

    pub(crate) fn casualty_transfer_delivered(&self) -> bool {
        if let Some(flight) = self.airlift() {
            return flight.phase() == Some(Phase::Delivered) && !self.w.person(flight.patient).body.dead;
        }
        self.at_post()
    }

    pub(super) fn airlift_step(&mut self) {
        if self.care.flight.is_none() { return }
        // In a dispatch exercise the signed card must reach the desk first.
        if self.grounds.as_ref().is_some_and(|g| !g.finished()) { return }
        let ready = self.at_post();
        let flight = self.care.flight.as_mut().unwrap();
        let start = flight.events.len();
        if flight.step(self.w.t, ready) {
            rb_core::arrival::Arrivals::depart(&mut self.w, flight.patient);
        }
        for &(t, phase) in &flight.events[start..] {
            self.w.log.push(Event::Note { t, who: None, text: format!("Air ambulance · {phase:?}") });
        }
    }

    fn at_post(&self) -> bool {
        self.care.exercise.as_ref().is_some_and(|exercise| {
            let patient = self.w.person(exercise.patient);
            exercise.delivered && !patient.body.dead && !self.is_being_carried(patient.id)
                && patient.pos.dist_le(exercise.aid_post, crate::drills::care::ARRIVAL_M)
        })
    }

    pub(super) fn carry(&mut self, carrier: PersonId, patient: Option<PersonId>) {
        let Some(patient) = patient else {
            if let Some(e) = self.care.exercise.as_mut().filter(|e| e.waiting == Some(carrier)) {
                e.waiting = None;
                return;
            }
            if self.exercise_setdown(carrier) { return }
            if self.leave_carry(carrier).is_none() {
                return self.refuse(carrier, "carrying nobody");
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
        // Decisions need not arrive on the same tick. A lone bearer cannot
        // lift the practice litter. Recheck the first volunteer at joint pickup.
        if let Some(e) = self.care.exercise.as_mut().filter(|e| e.patient == patient && e.litter_kg > 0.0) {
            if !e.bearers.iter().any(|x| x.0 == carrier) {
                return self.refuse(carrier, "not assigned to the litter");
            }
            let Some(other) = e.waiting.filter(|id| *id != carrier) else {
                e.waiting = Some(carrier);
                return;
            };
            e.waiting = None;
            let first = self.w.person(other);
            if !self.free(other) || !self.can_carry(first) || q.pos.dist(first.pos) > CARRY_REACH_M
                || self.care.carries.iter().any(|c| c.carrier == other)
            {
                return self.refuse(carrier, "litter team unavailable");
            }
            // The practice patient starts on the canvas. Reject inconsistent
            // geometry instead of snapping three independent tracks together.
            if !((first.pos + p.pos) * 0.5).dist_le(q.pos, 0.001)
                || ((first.pos - p.pos).len() - 2.2).abs() > 0.001 {
                return self.refuse(carrier, "bearers not at the litter handles");
            }
            self.care.exercise.as_mut().unwrap().lifted_at = Some(self.w.t + LIFT_S);
            self.join_carry(other, patient);
        }
        self.join_carry(carrier, patient);
    }

    fn join_carry(&mut self, carrier: PersonId, patient: PersonId) {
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

    /// At the post a team waits for both bearers, then sets down together.
    fn exercise_setdown(&mut self, actor: PersonId) -> bool {
        let Some(exercise) = &self.care.exercise else { return false };
        let Some((_, station)) = exercise.bearers.iter().find(|(bearer, _)| *bearer == actor) else { return false };
        let within = crate::drills::care::ARRIVAL_M;
        if !self.w.person(actor).pos.dist_le(*station, within) { return false }
        // A second team member can request the same handover in this decision step.
        if exercise.delivered {
            return exercise.bearers.len() > 1 && !self.care.carries.iter().any(|c| c.carrier == actor);
        }
        let patient = self.w.person(exercise.patient);
        let ready = !patient.body.dead && patient.pos.dist_le(exercise.aid_post, within)
            && self.care.carries.iter().filter(|c| c.patient == patient.id).count() == exercise.bearers.len()
            && exercise.bearers.iter().all(|&(bearer, station)| {
                self.w.person(bearer).pos.dist_le(station, within)
                    && self.care.carries.iter().any(|c| c.carrier == bearer && c.patient == patient.id)
            });
        if !ready { return exercise.bearers.len() > 1 }
        if exercise.litter_kg > 0.0 {
            let deadline = self.care.exercise.as_mut().unwrap().lower_at.get_or_insert(self.w.t + LOWER_S);
            if self.w.t + 1e-9 < *deadline { return true }
        }
        let bearers = self.care.exercise.as_ref().unwrap().bearers.clone();
        for (bearer, _) in bearers { self.leave_carry(bearer); }
        self.care.exercise.as_mut().unwrap().delivered = true;
        true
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
        let litter_kg = self.care.exercise.as_ref().filter(|e| e.patient == patient).map_or(0.0, |e| e.litter_kg);
        let each = (self.w.person(patient).physio.mass_kg + litter_kg) / count as f64;
        for carry in self.care.carries.iter_mut().filter(|c| c.patient == patient) {
            self.w.person_mut(carry.carrier).kit.carried_kg += each - carry.load_kg;
            carry.load_kg = each;
        }
    }

    pub(super) fn litter_motion(&self) -> Option<LitterMotion> {
        let e = self.care.exercise.as_ref()?;
        if e.litter_kg <= 0.0 || e.bearers.len() != 2 { return None }
        let ready = e.lifted_at.is_some_and(|t| self.w.t + 1e-9 >= t)
            && e.lower_at.is_none() && self.can_be_carried(self.w.person(e.patient))
            && e.bearers.iter().all(|&(id, _)| self.can_carry(self.w.person(id))
                && self.care.carries.iter().any(|c| c.carrier == id && c.patient == e.patient));
        Some(LitterMotion {
            ids: [0, 1].map(|i| (e.bearers[i].0).0 as usize),
            ready, proposals: [None; 2],
        })
    }

    pub(super) fn translate_litter(&mut self, motion: LitterMotion, dt: f64) {
        // Only translate where both intended directions agree. Turning a rigid
        // load around a corner would require a separate swept path solver.
        let speed = match motion.proposals {
            [Some((a, va, _)), Some((b, vb, _))] if a.dot(b) > 1.0 - 1e-9 => va.min(vb),
            _ => 0.0,
        };
        let dir = motion.proposals[0].map_or(V2::ZERO, |p| p.0);
        for (i, proposal) in motion.ids.into_iter().zip(motion.proposals) {
            let Some((_, _, slope)) = proposal else { continue };
            let p = &mut self.w.persons[i];
            p.vel = dir * speed;
            p.pos = p.pos + p.vel * dt;
            if speed > 0.0 { p.facing = dir.angle(); }
            self.book_energy(i, speed, slope * 100., dt);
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
        if let Some(id) = self.litter_patient() {
            let mut team = self.care.carries.iter().filter(|c| c.patient == id);
            if let (Some(last), None) = (team.next(), team.next()) {
                self.leave_carry(last.carrier);
            }
        }
        if let Some(e) = &self.care.exercise {
            if !e.delivered && e.lower_at.is_some_and(|t| self.w.t + 1e-9 >= t) {
                self.exercise_setdown(e.bearers[0].0);
            }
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
