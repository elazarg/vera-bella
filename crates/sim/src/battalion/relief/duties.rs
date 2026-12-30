//! Local duties. A runner knows the nominated desk and home post. A
//! reserve soldier waits for an order in their own belief before moving.
use super::*;
use rb_core::control::{Controller, Observation};
use rb_core::body::Gait;
use rb_core::person::{NerveState, Pace};

pub(super) fn duty(sim: &mut Sim, who: PersonId, task: &'static str, destination: Option<V2>) {
    sim.controllers[who.0 as usize] = Box::new(Duty { task, destination });
}

pub(super) fn suspend(sim: &mut Sim, who: PersonId, task: &'static str) -> Box<dyn Controller> {
    std::mem::replace(&mut sim.controllers[who.0 as usize], Box::new(Duty { task, destination: None }))
}

struct Duty {
    task: &'static str,
    destination: Option<V2>,
}
impl Controller for Duty {
    fn kind(&self) -> &'static str {
        "battalion duty"
    }
    fn reason(&self) -> &str {
        self.task
    }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let Some(to) = self.destination else { return vec![] };
        if !obs.me.capacities.can_walk() || obs.me.nerve.routed() {
            return if obs.me.moving_to.is_some() { vec![Act::Stop] } else { vec![] };
        }
        walk(obs, to, Pace::Quick)
    }
}

fn walk(obs: &Observation, to: V2, pace: Pace) -> Vec<Act> {
    if !matches!(obs.me.busy, Busy::Free) || obs.me.pos.dist_le(to, 0.4) || obs.me.moving_to == Some(to) {
        return vec![];
    }
    vec![Act::Move { to, pace }]
}

pub(super) struct Runner {
    pub signals: V2,
    pub home: V2,
    pub task: &'static str,
}
impl Controller for Runner {
    fn kind(&self) -> &'static str {
        "post runner"
    }
    fn reason(&self) -> &str {
        self.task
    }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        if obs.me.carrying_message {
            self.task = "Taking a request to signals";
            return walk(obs, self.signals, Pace::Quick);
        }
        self.task =
            if obs.me.pos.dist_le(self.home, 0.5) { "On call at the post" } else { "Returning to the post" };
        walk(obs, self.home, Pace::Quick)
    }
}

pub(super) fn reserve(sim: &mut Sim, who: PersonId, slot: usize) {
    let soldier = suspend(sim, who, "On standby");
    sim.controllers[who.0 as usize] = Box::new(Reserve {
        soldier, slot, order: None, arrived: false, combat: !sim.w.blank_fire, reacting: false,
    });
}

pub(super) fn place(pos: V2, facing: f64, slot: usize) -> V2 {
    pos + V2::from_angle(facing + std::f64::consts::FRAC_PI_2) * (slot as f64 * 2.0)
}

struct Reserve {
    soldier: Box<dyn Controller>,
    slot: usize,
    order: Option<(u64, V2)>,
    arrived: bool,
    combat: bool,
    reacting: bool,
}
impl Controller for Reserve {
    fn kind(&self) -> &'static str {
        "battalion reserve"
    }
    fn reason(&self) -> &str {
        if self.arrived || self.reacting {
            self.soldier.reason()
        } else if self.order.is_some() {
            "Moving up to reinforce the post"
        } else {
            "Holding in reserve for orders"
        }
    }
    fn active_order(&self) -> Option<u64> {
        if self.arrived {
            self.soldier.active_order()
        } else {
            self.order.map(|x| x.0)
        }
    }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        if self.order.is_none() {
            self.order = obs.belief.orders.iter().find_map(|o| match o.task {
                Task::Defend { pos, facing } if o.to == obs.billet.unit && o.trigger == Trigger::Now => {
                    Some((o.id, place(pos, facing, self.slot)))
                }
                _ => None,
            });
        }
        let Some((_, pos)) = self.order else { return vec![] };
        self.arrived |= obs.me.pos.dist_le(pos, 0.8);
        // A standing Move survives between decisions. Let the ordinary
        // soldier react to pinning, retreat or a disabling wound en route.
        // On recovery resume the position this man actually understood.
        self.reacting = self.combat
            && (obs.me.nerve != NerveState::Steady || obs.me.capacities.gait <= Gait::Walk);
        if self.arrived || self.reacting {
            return self.soldier.step(obs);
        }
        walk(obs, pos, Pace::Quick)
    }
}
