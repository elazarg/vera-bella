//! Squad and team leader drills (FM 7-10 1944; H.Dv. 130/2a), run as a small state machine
//! on top of the individual layer: the leader moves himself, shouts drill commands to his
//! unit, and reports to his superior. The men execute the commands in their own layer.
use std::collections::VecDeque;

use rb_core::belief::FriendStatus;
use rb_core::c2::{Addressee, Channel, Command, Content, Order, Report, Task};
use rb_core::control::{Act, Observation};
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::{PersonId, Time, V2};

use crate::individual::{Individual, Sit, ASSAULT_POSITION_M, BOUND_M, BOUND_S};
use crate::util::*;
use crate::Doctrine;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Order held, trigger not yet met (or no order).
    Waiting,
    /// Leading the formation to a point.
    Moving,
    /// Halted after contact, returning fire.
    Contact,
    /// Assault: approach march before contact.
    Approach,
    /// Assault: fire and movement by halves, base of fire up.
    Bounding,
    /// Assault: grenades and the rush onto the objective.
    Final,
    /// On the objective.
    Consolidate,
    /// Moving to a position to defend or support from.
    Occupy,
    /// In position (defend, support by fire, suppress).
    Holding,
    /// Task complete; holding.
    Done,
}

/// The squad / team leader layer.
pub struct SquadLeaderDrill {
    era: Doctrine,
    order_id: Option<u64>,
    pub(crate) phase: Phase,
    since: Time,
    relayed: bool,
    shouts: VecDeque<Command>,
    pending: Vec<(Report, Time)>,
    contact_reacted: bool,
    inpos_sent: bool,
    complete_sent: bool,
    last_pinned_report: Time,
    last_cas: (u32, u32),
    last_cas_t: Time,
    last_advance: Time,
    last_rally: Time,
    last_assign: Time,
    bound_dest: Option<(i64, V2)>,
    wait_since: Option<Time>,
    superior_advance: bool,
}

impl SquadLeaderDrill {
    pub fn new(era: Doctrine) -> SquadLeaderDrill {
        SquadLeaderDrill {
            era,
            order_id: None,
            phase: Phase::Waiting,
            since: 0.0,
            relayed: false,
            shouts: VecDeque::new(),
            pending: Vec::new(),
            contact_reacted: false,
            inpos_sent: false,
            complete_sent: false,
            last_pinned_report: -1e9,
            last_cas: (0, 0),
            last_cas_t: -1e9,
            last_advance: -1e9,
            last_rally: -1e9,
            last_assign: -1e9,
            bound_dest: None,
            wait_since: None,
            superior_advance: false,
        }
    }

    pub fn phase(&self) -> Phase { self.phase }

    fn set_phase(&mut self, p: Phase, t: Time) {
        self.phase = p;
        self.since = t;
    }

    fn report(&mut self, r: Report, t: Time) {
        self.pending.retain(|(p, _)| std::mem::discriminant(p) != std::mem::discriminant(&r));
        self.pending.push((r, t));
    }

    fn shout(&mut self, c: Command) {
        if !self.shouts.contains(&c) {
            self.shouts.push_back(c);
        }
    }

    pub(crate) fn step(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        let order = sit.order.clone();

        if order.as_ref().map(|o| o.id) != self.order_id {
            self.order_id = order.as_ref().map(|o| o.id);
            self.set_phase(Phase::Waiting, t);
            self.relayed = false;
            self.contact_reacted = false;
            self.inpos_sent = false;
            self.complete_sent = false;
            self.bound_dest = None;
            self.wait_since = None;
            self.superior_advance = false;
        }
        let task = order.as_ref().map(|o| o.task.clone());

        // commands from the superior (voice, runner, whistle) passed on to the unit
        for &(from, c) in &ind.cmds_in {
            let from_sup = Some(from) == obs.billet.superior || obs.billet.superior.is_none();
            match c {
                Command::ShiftFire | Command::CeaseFire | Command::OpenFire => {
                    if matches!(task, Some(Task::SupportByFire { .. } | Task::Suppress { .. } | Task::Defend { .. })) {
                        self.shout(c);
                    }
                }
                Command::Advance if from_sup => self.superior_advance = true,
                Command::FallBack if from_sup => self.shout(Command::FallBack),
                _ => {}
            }
        }

        self.bookkeeping(obs, sit);
        self.react_to_contact(obs, sit);

        match order {
            None => {
                plan.stay(30, "no orders: holding with the squad");
                if sit.fire_recent || sit.hostile_near_m < 500.0 {
                    plan.set_posture(30, Posture::Prone);
                }
            }
            Some(o) => {
                let active = trigger_met(&o, t, &ind.codes) || self.superior_advance;
                if self.phase == Phase::Waiting && !active {
                    plan.stay(30, "order held: waiting for the signal");
                    if sit.fire_recent || sit.hostile_near_m < 600.0 {
                        plan.set_posture(30, Posture::Prone);
                    }
                } else {
                    self.run_task(obs, sit, ind, plan, &o);
                }
                if !self.relayed && !sit.fire_recent && obs.billet.unit_members.len() > 1 && can_say(obs) && self.shouts.is_empty() {
                    let mut relay = o.clone();
                    relay.to = obs.billet.unit;
                    let act = Act::Say { channel: Channel::Voice { shout: false }, to: Addressee::Unit(obs.billet.unit), content: Content::Order(relay) };
                    if plan.say(act) {
                        self.relayed = true;
                        plan.note(39, "briefing the squad on the order");
                    }
                }
            }
        }

        // one utterance per step: drill commands first, then reports upward
        if can_say(obs) && plan.say.is_none() {
            if let Some(c) = self.shouts.pop_front() {
                plan.say(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Command(c) });
                plan.note(41, "shouting a drill command to the squad");
            } else {
                self.pending.retain(|(r, at)| !matches!(r, Report::Contact { .. }) || t - at <= 120.0);
                if let (Some(sup), false) = (obs.billet.superior, self.pending.is_empty()) {
                    if let Some(sp) = sit.friend_pos(obs, sup) {
                        if let Some(ch) = voice_for(me.pos.dist(sp), sit.reach) {
                            let (r, _) = self.pending.remove(0);
                            plan.say(Act::Say { channel: ch, to: Addressee::Person(sup), content: Content::Report(r) });
                            plan.note(38, "reporting to the platoon leader");
                        }
                    }
                }
            }
        }
    }

    /// Casualty and pinned reports from the friendly picture.
    fn bookkeeping(&mut self, obs: &Observation, sit: &Sit) {
        let t = obs.t;
        let me = obs.me;
        let mut wounded = 0;
        let mut killed = 0;
        let mut pinned = 0;
        let members: Vec<PersonId> = obs.billet.unit_members.iter().copied().filter(|&m| m != me.id).collect();
        for m in &members {
            if let Some(f) = obs.belief.friend(*m) {
                match f.status {
                    FriendStatus::Wounded => wounded += 1,
                    FriendStatus::Down => killed += 1,
                    FriendStatus::Pinned if t - f.at <= 30.0 => pinned += 1,
                    _ => {}
                }
            }
        }
        if (wounded, killed) != self.last_cas && t - self.last_cas_t >= 30.0 {
            self.last_cas = (wounded, killed);
            self.last_cas_t = t;
            self.report(Report::Casualties { wounded, killed }, t);
        }
        let n = members.len() as u32 + 1;
        let pinned_all = pinned + u32::from(me.nerve == NerveState::Pinned);
        if pinned_all * 2 >= n && n > 1 && sit.fire_recent && t - self.last_pinned_report >= 60.0 {
            self.last_pinned_report = t;
            self.report(Report::Pinned, t);
        }
    }

    /// FM 7-10 react to contact: get down, point out the enemy, return fire, report.
    fn react_to_contact(&mut self, obs: &Observation, sit: &Sit) {
        if self.contact_reacted {
            return;
        }
        // the German Gruppe reacts to what its MG can reach
        let range = match self.era { Doctrine::Us1944 => 300.0, Doctrine::German1944 => 400.0 };
        let seen = sit.target.as_ref().is_some_and(|tg| tg.visible && tg.dist <= range);
        if !(sit.under_fire || seen) {
            return;
        }
        self.contact_reacted = true;
        if sit.under_fire {
            self.shout(Command::GetDown);
        }
        let at = sit.target.as_ref().map(|tg| tg.pos).or(sit.threat);
        if let Some(p) = at {
            self.shout(Command::Enemy { bearing: bearing(obs.me.pos, p) });
            let count = obs.belief.hostiles(obs.me.side).filter(|c| c.pos.dist(p) <= 100.0).count().max(1) as u32;
            let side = obs.belief.hostiles(obs.me.side).find(|c| c.pos.dist(p) <= 100.0).and_then(|c| c.side);
            self.report(Report::Contact { at: p, count, side, observed_at: obs.t }, obs.t);
        }
    }

    fn run_task(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan, o: &Order) {
        let t = obs.t;
        let me = obs.me;
        match o.task.clone() {
            Task::Assault { obj } => self.assault(obs, sit, ind, plan, obj),
            Task::SupportByFire { pos, target } => self.occupy(obs, sit, plan, pos, bearing(pos, target), true, o.fire_at_will),
            Task::Defend { pos, facing } => self.occupy(obs, sit, plan, pos, facing, false, o.fire_at_will),
            Task::Suppress { target } => {
                if self.phase == Phase::Waiting {
                    self.set_phase(Phase::Holding, t);
                    self.shout(Command::Enemy { bearing: bearing(me.pos, target) });
                    self.shout(Command::OpenFire);
                    self.last_assign = t;
                }
                plan.stay(35, "suppress: keeping fire on the target area");
                plan.set_posture(35, Posture::Prone);
                plan.watch = Some(Some((bearing(me.pos, target), 0.4)));
            }
            Task::Move { to, pace, .. } => {
                if self.phase == Phase::Waiting {
                    self.set_phase(Phase::Moving, t);
                }
                match self.phase {
                    Phase::Moving => {
                        if self.contact_reacted && sit.fire_recent {
                            self.set_phase(Phase::Contact, t);
                        } else if me.pos.dist(to) <= 5.0 {
                            self.set_phase(Phase::Done, t);
                            self.complete(t);
                        } else {
                            plan.go(to, pace, 35, "move: leading the squad to the destination");
                        }
                    }
                    Phase::Contact => {
                        plan.stay(45, "contact on the move: halted, returning fire");
                        plan.set_posture(45, Posture::Prone);
                        if sit.last_fire_age > 30.0 {
                            self.contact_reacted = false;
                            self.shout(Command::FollowMe);
                            self.set_phase(Phase::Moving, t);
                        }
                    }
                    _ => plan.stay(30, "move complete: holding"),
                }
            }
            Task::Withdraw { to } => self.go_to(obs, sit, plan, to, Command::FallBack, "withdraw: falling back"),
            Task::Rally { at } => self.go_to(obs, sit, plan, at, Command::Rally, "rally: moving to the rally point"),
            Task::Halt => {
                self.set_phase(Phase::Done, t);
                plan.stay(30, "halt: holding");
                if sit.fire_recent || sit.hostile_near_m < 500.0 {
                    plan.set_posture(30, Posture::Prone);
                }
            }
        }
    }

    fn complete(&mut self, t: Time) {
        if !self.complete_sent {
            self.complete_sent = true;
            self.report(Report::Complete, t);
        }
    }

    fn go_to(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, to: V2, cmd: Command, why: &'static str) {
        let t = obs.t;
        if self.phase == Phase::Waiting {
            self.set_phase(Phase::Moving, t);
            self.shout(cmd);
        }
        if obs.me.pos.dist(to) <= 5.0 {
            if self.phase != Phase::Done {
                self.set_phase(Phase::Done, t);
                self.complete(t);
            }
            plan.stay(30, "at the point: holding");
            if sit.fire_recent {
                plan.set_posture(30, Posture::Prone);
            }
        } else {
            plan.go(to, if sit.under_fire { Pace::Rush } else { Pace::Quick }, 45, why);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn occupy(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, pos: V2, facing: f64, support: bool, fire_at_will: bool) {
        let t = obs.t;
        let me = obs.me;
        if self.phase == Phase::Waiting {
            self.set_phase(Phase::Occupy, t);
        }
        if self.phase == Phase::Occupy {
            if me.pos.dist(pos) > 6.0 {
                plan.go(pos, Pace::Quick, 40, if support { "support by fire: moving to the support position" } else { "defend: moving to the position" });
                return;
            }
            self.set_phase(Phase::Holding, t);
            if support {
                self.shout(Command::Enemy { bearing: facing });
                if fire_at_will {
                    self.shout(Command::OpenFire);
                }
            } else {
                self.shout(Command::GetDown);
            }
            self.last_assign = t;
            if !self.inpos_sent {
                self.inpos_sent = true;
                self.report(Report::InPosition, t);
            }
        }
        if me.pos.dist(pos) > 10.0 {
            plan.go(pos, Pace::Quick, 40, "returning to the position");
        } else {
            plan.stay(35, if support { "support by fire: keeping fire on the target" } else { "defend: holding the position" });
            plan.set_posture(35, Posture::Prone);
        }
        plan.watch = Some(Some((facing, if support { 0.4 } else { 0.8 })));
        if plan.face.is_none() && sit.target.is_none() {
            plan.face = Some(facing);
        }
        if support && t - self.last_assign >= 45.0 {
            self.last_assign = t;
            self.shout(Command::Enemy { bearing: facing });
        }
    }

    fn assault(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan, obj: V2) {
        let t = obs.t;
        let me = obs.me;
        let d = me.pos.dist(obj);
        if self.phase == Phase::Waiting {
            self.set_phase(Phase::Approach, t);
        }
        let dir = ind.attack_dir().unwrap_or_else(|| bearing(me.pos, obj));
        match self.phase {
            Phase::Approach => {
                if self.contact_reacted || d <= 150.0 {
                    if !self.contact_reacted {
                        self.contact_reacted = true;
                        self.shout(Command::Enemy { bearing: bearing(me.pos, obj) });
                    }
                    self.set_phase(Phase::Contact, t);
                    plan.stay(45, "assault: contact, deploying");
                } else {
                    plan.go(obj, Pace::Quick, 40, "assault: approach march toward the objective");
                }
            }
            Phase::Contact => {
                plan.stay(45, "react to contact: returning fire before the advance");
                plan.set_posture(45, Posture::Prone);
                if t - self.since >= 4.0 {
                    self.shout(Command::Advance);
                    self.last_advance = t;
                    self.set_phase(Phase::Bounding, t);
                }
            }
            Phase::Bounding => {
                if self.rally(obs, sit, plan) {
                    return;
                }
                if d <= ASSAULT_POSITION_M + 2.0 {
                    let ws = *self.wait_since.get_or_insert(t);
                    let enemy_quiet = !obs.belief.hostiles(me.side).any(|c| c.pos.dist(obj) <= 60.0 && t - c.last_fired <= 5.0);
                    let suppressed = sit.last_fire_age > 4.0 || enemy_quiet;
                    if suppressed || t - ws >= 60.0 {
                        self.shout(Command::FollowMe);
                        self.set_phase(Phase::Final, t);
                    } else {
                        plan.stay(50, "assault position: waiting for fire superiority");
                        plan.set_posture(50, Posture::Prone);
                    }
                    return;
                }
                let k = ((t - self.since) / BOUND_S).floor() as i64;
                if k.rem_euclid(2) == 0 {
                    let dest = match self.bound_dest {
                        Some((ph, p)) if ph == k => p,
                        _ => {
                            let p = me.pos + (obj - me.pos).norm() * BOUND_M.min(d - ASSAULT_POSITION_M + 1.0);
                            self.bound_dest = Some((k, p));
                            p
                        }
                    };
                    plan.go(dest, Pace::Rush, 70, "fire and movement: bounding with the assault element");
                } else {
                    plan.stay(70, "fire and movement: down, covering the other half");
                    plan.set_posture(70, Posture::Prone);
                }
                if t - self.last_advance >= 25.0 {
                    self.last_advance = t;
                    self.shout(Command::Advance);
                }
            }
            Phase::Final => {
                ind.assault_fire = true;
                if d <= 8.0 {
                    self.set_phase(Phase::Consolidate, t);
                    self.complete(t);
                } else {
                    plan.go(obj, Pace::Rush, 75, "final assault: rushing the objective");
                }
            }
            _ => {
                plan.stay(40, "consolidating on the objective");
                plan.set_posture(40, Posture::Prone);
                plan.watch = Some(Some((dir, 0.8)));
            }
        }
    }

    /// Rally pinned men by going to them and shouting (the nerve model computes the effect).
    fn rally(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) -> bool {
        let me = obs.me;
        let t = obs.t;
        if me.nerve != NerveState::Steady {
            return false;
        }
        let members: Vec<PersonId> = obs.billet.unit_members.iter().copied().filter(|&m| m != me.id).collect();
        let pinned: Vec<V2> = members
            .iter()
            .filter_map(|&m| obs.belief.friend(m).filter(|f| f.status == FriendStatus::Pinned && t - f.at <= 30.0).map(|f| sit.friend_pos(obs, m).unwrap_or(f.pos)))
            .filter(|p| p.dist(me.pos) <= 60.0)
            .collect();
        if pinned.is_empty() || pinned.len() * 3 < members.len().max(1) {
            return false;
        }
        let nearest = pinned.iter().copied().min_by(|a, b| a.dist(me.pos).total_cmp(&b.dist(me.pos))).unwrap_or(me.pos);
        if nearest.dist(me.pos) > 10.0 {
            plan.go(nearest, Pace::Quick, 72, "rally: going to pinned men");
        } else {
            plan.stay(72, "rally: among the pinned men, urging them on");
            if t - self.last_rally >= 6.0 {
                self.last_rally = t;
                self.shout(Command::Advance);
            }
        }
        true
    }
}
