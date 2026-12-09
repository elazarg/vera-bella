//! Messengers (runners): carry a message to the addressee's believed position; otherwise stay
//! by the platoon leader. The kernel delivers when the runner is within ~3 m.
use rb_core::control::Observation;
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::Time;

use crate::individual::{Individual, Sit};
use crate::util::*;

pub struct MessengerDuty {
    /// Lying down between rushes until this time, s.
    rest_until: Time,
}

impl Default for MessengerDuty {
    fn default() -> Self { Self::new() }
}

impl MessengerDuty {
    pub fn new() -> MessengerDuty { MessengerDuty { rest_until: -1e9 } }

    pub(crate) fn step(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        if !me.carrying_message {
            ind.tasking(obs, sit, plan);
            return;
        }
        let dest = me.carry_to.and_then(|p| sit.friend_pos(obs, p)).or(sit.leader);
        let Some(dest) = dest else {
            plan.stay(80, "runner: addressee's whereabouts unknown, waiting");
            plan.set_posture(80, Posture::Prone);
            return;
        };
        if me.pos.dist(dest) <= 1.5 {
            plan.stay(80, "runner: at the addressee, delivering");
            return;
        }
        match me.nerve {
            NerveState::Pinned | NerveState::Shaken | NerveState::FallingBack => plan.go(dest, Pace::Crawl, 95, "runner: crawling on with the message"),
            _ if sit.under_fire || sit.fire_recent && sit.last_fire_age < 10.0 => {
                if t < self.rest_until {
                    plan.stay(80, "runner: down between rushes");
                    plan.set_posture(80, Posture::Prone);
                } else if me.rush_s >= 4.0 {
                    self.rest_until = t + 2.0;
                    plan.stay(80, "runner: down between rushes");
                    plan.set_posture(80, Posture::Prone);
                } else {
                    plan.go(dest, Pace::Rush, 80, "runner: rushing the message through fire");
                }
            }
            _ => plan.go(dest, Pace::Quick, 80, "runner: carrying the message to the addressee"),
        }
        plan.hold_fire = true;
    }
}
