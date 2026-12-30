//! The return leg carries the authority to move. Keep both controllers
//! and the original patient until the signed request physically comes back.
use super::*;
use rb_core::control::Controller;

#[derive(Clone, Copy)]
enum Stage {
    Waiting(f64),
    Out(MsgId),
    AtDesk,
    AwaitingSignature,
    Back,
    Ready,
    Carrying,
    Closed,
}

pub(super) struct Detail {
    team: [PersonId; 4],
    hold: Vec<(PersonId, Box<dyn Controller>)>,
    return_to: V2,
    stage: Stage,
}

impl Watch {
    pub(super) fn attach_aid(&mut self, sim: &mut Sim, at: f64) {
        let patient = sim.litter_patient().expect("checked litter patient");
        let unit = sim.w.unit(sim.w.person(patient).unit);
        let team: [PersonId; 4] = unit.members[..4].try_into().unwrap();
        for (id, role) in team.into_iter().zip(["Medic", "Litter bearer", "Practice patient", "Aid runner"]) {
            self.roles.push((id, role, unit.name.clone()));
        }
        let mut hold = vec![];
        for &id in &team[..2] {
            let c = std::mem::replace(&mut sim.controllers[id.0 as usize], Box::new(Waiting));
            hold.push((id, c));
        }
        let runner = team[3];
        crate::drills::care::unarm(sim, runner);
        duty(sim, runner, "Standing by at the litter", None);
        self.aid = Some(Detail { team, hold, return_to: sim.w.person(runner).pos, stage: Stage::Waiting(at) });
    }

    pub(super) fn receive_aid(&mut self, r: &Received) -> bool {
        let Some(a) = self.aid.as_mut() else { return false };
        if !matches!(a.stage,Stage::Out(id) if id == r.msg.id)
            || !matches!(r.understood, Content::Report(Report::Wounded))
        {
            return false;
        }
        a.stage = Stage::AtDesk;
        let runner = a.team[3];
        self.record(
            r.at,
            "aid_received",
            self.clerk,
            Some(runner),
            None,
            0,
            "Signals received the litter request",
        );
        true
    }

    pub(super) fn aid_wait(&mut self, t: f64) {
        let Some(a) = self.aid.as_mut() else { return };
        if matches!(a.stage, Stage::AtDesk) {
            a.stage = Stage::AwaitingSignature;
            self.record(
                t,
                "aid_wait",
                self.clerk,
                Some(self.desk.officer),
                None,
                0,
                "Litter clearance waits while the officer finishes speaking",
            );
        }
    }

    pub(super) fn authorize_aid(&mut self, sim: &mut Sim) {
        let Some(a) = self.aid.as_mut() else { return };
        if !matches!(a.stage, Stage::AtDesk | Stage::AwaitingSignature) {
            return;
        }
        let runner = a.team[3];
        if !free(&sim.w, runner) || !sim.w.person(runner).pos.dist_le(sim.w.person(self.clerk).pos, 3.0) {
            self.screening.push_front((sim.w.t + 0.5, Paper::Litter));
            return;
        }
        a.stage = Stage::Back;
        duty(sim, runner, "Returning the signed litter request", Some(a.return_to));
        self.record(
            sim.w.t,
            "aid_authorized",
            self.desk.officer,
            Some(runner),
            None,
            0,
            "Cleared the litter party to move",
        );
    }
}

struct Waiting;
impl Controller for Waiting {
    fn kind(&self) -> &'static str {
        "aid party"
    }
    fn reason(&self) -> &str {
        "Waiting for clearance at the litter"
    }
    fn step(&mut self, _: &rb_core::control::Observation) -> Vec<Act> {
        vec![]
    }
}

impl Detail {
    pub(super) fn step(&mut self, watch: &mut Watch, sim: &mut Sim) {
        let t = sim.w.t;
        let [medic, bearer, patient, runner] = self.team;
        let signals = watch.clerk;
        if matches!(self.stage, Stage::Closed) {
            return;
        }
        if !present(&sim.w, medic)
            || !present(&sim.w, bearer)
            || sim.w.person(patient).body.dead
            || (!matches!(self.stage, Stage::Ready | Stage::Carrying) && !present(&sim.w, runner))
        {
            self.stage = Stage::Closed;
            watch.record(
                t,
                "aid_interrupted",
                medic,
                Some(patient),
                None,
                0,
                "Aid detail incomplete. Transfer interrupted",
            );
            return;
        }
        match self.stage {
            Stage::Waiting(at)
                if t >= at
                    && together(&sim.w, medic, runner)
                    && free(&sim.w, runner)
                    && free(&sim.w, medic) =>
            {
                sim.apply(
                    medic,
                    Act::Say {
                        channel: Channel::Runner { messenger: runner },
                        to: Addressee::Person(signals),
                        content: Content::Report(Report::Wounded),
                    },
                );
                if let Some((msg, _)) = &sim.w.person(runner).carrying {
                    self.stage = Stage::Out(msg.id);
                    duty(sim, runner, "Taking the litter request to signals", Some(sim.w.person(signals).pos));
                    watch.record(
                        t,
                        "aid_request",
                        medic,
                        Some(runner),
                        None,
                        0,
                        "Sent a runner for litter clearance",
                    );
                }
            }
            Stage::Back if together(&sim.w, runner, medic) && free(&sim.w, runner) => {
                self.stage = Stage::Ready;
                for (id, c) in self.hold.drain(..) {
                    sim.controllers[id.0 as usize] = c;
                }
                sim.apply(runner, Act::Stop);
                duty(sim, runner, "Delivered litter clearance", None);
            }
            Stage::Ready if sim.unit_has_carry(sim.w.person(patient).unit) => {
                self.stage = Stage::Carrying;
                watch.record(t, "aid_lift", medic, Some(patient), None, 0, "Both bearers lifted the patient");
            }
            Stage::Carrying if sim.casualty_transfer_delivered() => {
                self.stage = Stage::Closed;
                for id in [medic, bearer] {
                    duty(sim, id, "Standing by at the aid post", None);
                }
                watch.record(
                    t,
                    "aid_delivered",
                    medic,
                    Some(patient),
                    None,
                    0,
                    "Patient handed over at the aid post",
                );
            }
            Stage::Carrying if !sim.unit_has_carry(sim.w.person(patient).unit) => {
                self.stage = Stage::Closed;
                watch.record(
                    t,
                    "aid_interrupted",
                    medic,
                    Some(patient),
                    None,
                    0,
                    "Litter stopped before handover",
                );
            }
            _ => {}
        }
    }
}
