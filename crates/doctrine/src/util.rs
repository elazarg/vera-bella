//! Shared helpers: the per-step plan that layers fill in, geometry, formation slots,
//! channel choice, order selection.
use std::collections::VecDeque;

use rb_core::c2::{Channel, Order, Task, Trigger};
use rb_core::control::{Act, BilletView, Observation};
use rb_core::org::Formation;
use rb_core::person::{Busy, Pace, Posture};
use rb_core::{PersonId, Rng, Time, V2};

/// Bearing from `a` to `b`, radians (0 = east, counter-clockwise).
pub(crate) fn bearing(a: V2, b: V2) -> f64 { (b - a).angle() }

/// Offset of slot `k` (leader = 0) in a formation, in a local frame where +x is the direction
/// of movement and +y is to the left. `d` is the interval between men, m.
pub(crate) fn formation_offset(f: Formation, k: usize, d: f64) -> V2 {
    if k == 0 {
        return V2::ZERO;
    }
    let rank = k.div_ceil(2) as f64;
    let side = if k % 2 == 1 { -1.0 } else { 1.0 }; // odd slots right, even slots left
    match f {
        Formation::File => V2::new(-(k as f64) * d, 0.0),
        Formation::Column => V2::new(-rank * d, side * d * 0.5),
        Formation::Wedge => V2::new(-rank * d * 0.7, side * rank * d * 0.7),
        Formation::Line => V2::new(0.0, side * rank * d),
        Formation::Skirmish => V2::new(-((k % 2) as f64) * d * 0.3, side * rank * d),
    }
}

/// Local (forward, left) offset to world position.
pub(crate) fn to_world(origin: V2, heading: f64, local: V2) -> V2 { origin + local.rotate(heading) }

/// 1-based slot of `me` among the unit's members, the acting leader excluded.
pub(crate) fn slot_index(b: &BilletView, me: PersonId) -> usize {
    let mut k = 0;
    for &m in &b.unit_members {
        if Some(m) == b.unit_leader {
            continue;
        }
        k += 1;
        if m == me {
            return k;
        }
    }
    1
}

/// A point the task is about (destination, position, objective).
pub(crate) fn task_point(t: &Task) -> Option<V2> {
    match *t {
        Task::Move { to, .. } => Some(to),
        Task::Assault { obj } => Some(obj),
        Task::SupportByFire { pos, .. } => Some(pos),
        Task::Defend { pos, .. } => Some(pos),
        Task::Withdraw { to } => Some(to),
        Task::Rally { at } => Some(at),
        Task::Halt | Task::Suppress { .. } => None,
    }
}

/// The order in force for me: the latest addressed to my unit, else to my parent unit.
pub(crate) fn current_order(b: &BilletView, sources: &[&[Order]]) -> Option<Order> {
    let mut best: Option<(u8, Time, u64, &Order)> = None;
    for list in sources {
        for o in list.iter() {
            let prio = if o.to == b.unit { 2 } else if Some(o.to) == b.parent_unit { 1 } else { continue };
            let better = match best {
                None => true,
                Some((p, t, i, _)) => prio > p || (prio == p && (o.issued_at > t || (o.issued_at == t && o.id > i))),
            };
            if better {
                best = Some((prio, o.issued_at, o.id, o));
            }
        }
    }
    best.map(|b| b.3.clone())
}

/// Has the order's trigger fired, given the whistle codes heard?
pub(crate) fn trigger_met(o: &Order, t: Time, codes: &[(u8, Time)]) -> bool {
    match o.trigger {
        Trigger::Now => true,
        Trigger::AtTime(at) => t >= at,
        Trigger::OnCode(c) => codes.iter().any(|&(k, _)| k == c),
    }
}

/// Can the person start speaking now?
pub(crate) fn can_say(obs: &Observation) -> bool {
    !matches!(obs.me.busy, Busy::Speaking { .. } | Busy::Treating { .. } | Busy::Throwing { .. })
}

/// Voice channel that reaches `dist` metres given the reach estimates, if any.
pub(crate) fn voice_for(dist: f64, reach: (f64, f64)) -> Option<Channel> {
    if dist <= reach.0 {
        Some(Channel::Voice { shout: false })
    } else if dist <= reach.1 {
        Some(Channel::Voice { shout: true })
    } else {
        None
    }
}

/// Deterministic random stream for one person at one time (P7).
pub(crate) fn rng_for(obs: &Observation, salt: u64) -> Rng {
    Rng::stream(rb_core::rng::tag::DOCTRINE, &[obs.me.id.0 as u64, obs.t.to_bits(), salt])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Motion {
    Go(V2, Pace),
    Stay,
}

/// What the layers want this step; resolved into acts by `Individual::finish`.
/// Competing wishes are settled by priority (higher wins, ties go to the later call).
/// Priorities used: 10-40 tasking and drills, 45-55 aid, 60 reflex under fire,
/// 70-80 fire and movement / assault / runner, 90 pinned, 95 runner crawling, 100 broken.
#[derive(Debug, Default)]
pub(crate) struct Plan {
    pub motion: Option<(Motion, u8)>,
    pub posture: Option<(Posture, u8)>,
    pub face: Option<f64>,
    pub watch: Option<Option<(f64, f64)>>,
    pub weapon: Vec<Act>,
    pub grenade: Option<V2>,
    pub hold_fire: bool,
    pub say: Option<Act>,
    pub treat: Option<PersonId>,
    pub why: Option<(&'static str, u8)>,
}

impl Plan {
    pub fn set_motion(&mut self, prio: u8, m: Motion, why: &'static str) {
        if self.motion.is_none_or(|(_, p)| prio >= p) {
            self.motion = Some((m, prio));
        }
        self.note(prio, why);
    }
    pub fn go(&mut self, to: V2, pace: Pace, prio: u8, why: &'static str) { self.set_motion(prio, Motion::Go(to, pace), why) }
    pub fn stay(&mut self, prio: u8, why: &'static str) { self.set_motion(prio, Motion::Stay, why) }
    pub fn set_posture(&mut self, prio: u8, p: Posture) {
        if self.posture.is_none_or(|(_, q)| prio >= q) {
            self.posture = Some((p, prio));
        }
    }
    pub fn note(&mut self, prio: u8, why: &'static str) {
        if self.why.is_none_or(|(_, p)| prio >= p) {
            self.why = Some((why, prio));
        }
    }
    /// Claim the single speaking slot of this step.
    pub fn say(&mut self, a: Act) -> bool {
        if self.say.is_none() {
            self.say = Some(a);
            true
        } else {
            false
        }
    }
}

/// Small ring of recent reasons.
#[derive(Clone, Debug)]
pub(crate) struct ReasonLog {
    pub last: &'static str,
    pub ring: VecDeque<(Time, &'static str)>,
}
impl Default for ReasonLog {
    fn default() -> Self { ReasonLog { last: "not yet stepped", ring: VecDeque::new() } }
}
impl ReasonLog {
    pub fn note(&mut self, t: Time, why: &'static str) {
        self.last = why;
        if self.ring.back().map(|x| x.1) != Some(why) {
            self.ring.push_back((t, why));
            if self.ring.len() > 16 {
                self.ring.pop_front();
            }
        }
    }
}
