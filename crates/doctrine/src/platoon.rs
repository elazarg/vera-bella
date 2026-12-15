//! Platoon leader: hasty plan from the company order, issue of orders to the squads by voice
//! or runner, whistle signals to trigger and shift, re-tasking on reports.
use std::collections::VecDeque;
use std::f64::consts::PI;

use rb_core::c2::{Addressee, Channel, Command, Content, Order, Report, Task, Trigger};
use rb_core::control::{Act, Observation};
use rb_core::org::Formation;
use rb_core::person::{Pace, Posture};
use rb_core::{MsgId, PersonId, Time, UnitId, V2};

use crate::ground::Ground;
use crate::individual::{Individual, Sit, ASSAULT_POSITION_M};
use crate::util::*;
use crate::{DoctrineParams, LeaderPlace};
use std::sync::Arc;

/// The platoon leader's answer to a squad's "unable" (`on_unable`, docs/31 §8): the base of
/// fire shifted onto what holds it is given ANSWER_FIRE_S before he calls the squad on again
/// (grade D: a minute of fire for effect on a point target, a few belts of an MG); a squad
/// checked within CHECKED_MEMORY_S counts as checked when he judges whether the whole platoon
/// is stopped (grade D).
const ANSWER_FIRE_S: f64 = 60.0;
const CHECKED_MEMORY_S: f64 = 300.0;
/// Longest time an assault squad is given for one leg of its covered approach, s.
const STAGE_TIMEOUT_S: f64 = 240.0;
/// A squad leader on the march not seen for this long, s, is presumed to have gone on at this
/// rate, m/s (the 4.8 km/h of FM 21-18 on the move), no further than the destination
/// (`movement_place`; grade D).
const MARCH_PRESUMED_AFTER_S: f64 = 10.0;
const MARCH_PRESUMED_MPS: f64 = 1.33;
/// The base of fire is ordered forward at most this often, s (`displace_base`; grade D: a
/// bound and the time to settle and find the targets again).
const DISPLACE_EVERY_S: f64 = 90.0;
/// ... to about this far behind the rearmost assault squad leader, m (grade D: close behind
/// the assault, as the squad's BAR team displaces 25 m behind its leader, `Individual::bound`,
/// a little more for a whole squad).
const BASE_BEHIND_M: f64 = 30.0;
/// A friend mark older than this does not place a squad leader for the platoon leader's
/// decisions, s (grade D).
const FRIEND_AGE_S: f64 = 120.0;
/// Mopping up (`mop_up`): a position is sent against when the enemy in it is placed within
/// MOP_ERR_M (grade D: a squad sent at a point finds the hole within a few tens of metres);
/// the enemy believed within MOP_SAME_M of it is still there; it goes back into the line after MOP_MAX_S at most, and the next squad goes no
/// sooner than MOP_PAUSE_S after (grade D: time to reorganize and give the order).
const MOP_ERR_M: f64 = 25.0;
/// A squad's report "done" counts for its assault when the platoon leader places its leader
/// within this distance of the assault's objective, m (the squad's own end of the assault is
/// 8 m from it, `SquadLeaderDrill::assault`; plus the error of his picture; grade D).
const COMPLETE_NEAR_M: f64 = 25.0;
const MOP_SAME_M: f64 = 15.0;
const MOP_MAX_S: f64 = 600.0;
const MOP_PAUSE_S: f64 = 60.0;

#[derive(Clone, Debug)]
struct Issue {
    unit: UnitId,
    order: Order,
    /// Leader the order was handed to (by voice or runner).
    sent_to: Option<PersonId>,
    /// Held back until the assault is released (no whistle code in the signal plan).
    hold: bool,
    /// The runner who carries it, if one does.
    via: Option<PersonId>,
}

/// An assault squad moving to its attack / assault position on a covered approach before the
/// assault order: the waypoints still to go, and the assault order's objective.
#[derive(Clone, Debug)]
struct Stage {
    unit: UnitId,
    waypoints: VecDeque<V2>,
    obj: V2,
    /// When the current leg was ordered.
    since: Time,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemeKind { Assault, Defend, PassOn }

/// The platoon leader's plan as he holds it.
#[derive(Clone, Debug)]
pub struct Scheme {
    pub kind: SchemeKind,
    pub obj: V2,
    pub dir: f64,
    pub support: Option<UnitId>,
    pub assault: Vec<UnitId>,
    pub support_pos: V2,
    pub advance_code: Option<u8>,
    pub shift_code: Option<u8>,
    pub support_ready: bool,
    pub released_at: Option<Time>,
    pub whistles_blown: u32,
    pub shifted: bool,
    pub consolidated: bool,
    pub orders_out_at: Option<Time>,
    /// Covered approach of each assault squad (attack / assault positions), if any.
    pub routes: Vec<(UnitId, Vec<V2>)>,
    /// When the base of fire was last ordered forward (`displace_base`).
    pub displaced_at: Option<Time>,
    /// A squad sent from the objective to clear a position the enemy still holds by it
    /// (`mop_up`): the squad, the position, since when, its leader has reported it done; and
    /// when the last one ended.
    pub mop: Option<(UnitId, V2, Time, bool)>,
    pub mop_ended: Time,
}

/// The platoon leader layer (also run by whoever succeeds him).
pub struct PlatoonLeaderPlan {
    doc: Arc<DoctrineParams>,
    order_id: Option<u64>,
    seq: u32,
    issues: Vec<Issue>,
    pub(crate) scheme: Option<Scheme>,
    messengers_used: Vec<(PersonId, Time)>,
    pinned: Vec<(UnitId, Time)>,
    handled_pinned: Vec<(UnitId, Time)>,
    commands: VecDeque<(UnitId, Command)>,
    whistles: VecDeque<u8>,
    pending: Vec<Report>,
    /// The unit he has reported taking command of (a successor's `Report::Command`).
    announced: Option<UnitId>,
    used_runner: bool,
    staging: Vec<Stage>,
    /// Fire control of the order in force (passed on to the squads).
    fire_at_will: bool,
    /// The movement in force (destination, formation), a halt held, and halted by it.
    last_move: Option<(V2, Formation)>,
    halt_held: bool,
    /// Casualties last reported by each squad, and the total last passed up to company (docs/16).
    casualties: Vec<(UnitId, u32, u32)>,
    casualties_up: (u32, u32, Time),
    /// Signals given for held `Task::Signal` orders, each once per order adopted (signal
    /// order, order in force), and flares still to fire (docs/16 §2.3).
    signalled: Vec<(u64, Option<u64>)>,
    flares: VecDeque<u8>,
    /// Signal orders he holds: a standing part of the plan, kept when later orders replace
    /// the others in his belief.
    signal_orders: Vec<Order>,
    /// Squads that reported "unable" (when), the "Advance!" due to each once the fire has been
    /// shifted onto what holds it (when), and the squads sent by another way already.
    checked: Vec<(UnitId, Time)>,
    answers: Vec<(UnitId, Time)>,
    rerouted: Vec<UnitId>,
    /// The attack is an immediate assault (docs/31 §12.3, `I8_RUSH`): no base of fire placed.
    rush: bool,
}

impl PlatoonLeaderPlan {
    pub fn new(doc: Arc<DoctrineParams>) -> PlatoonLeaderPlan {
        PlatoonLeaderPlan {
            doc,
            order_id: None,
            seq: 0,
            issues: Vec::new(),
            scheme: None,
            messengers_used: Vec::new(),
            pinned: Vec::new(),
            handled_pinned: Vec::new(),
            commands: VecDeque::new(),
            whistles: VecDeque::new(),
            pending: Vec::new(),
            announced: None,
            used_runner: false,
            staging: Vec::new(),
            fire_at_will: true,
            last_move: None,
            halt_held: false,
            casualties: Vec::new(),
            casualties_up: (0, 0, -1e9),
            signalled: Vec::new(),
            flares: VecDeque::new(),
            signal_orders: Vec::new(),
            checked: Vec::new(),
            answers: Vec::new(),
            rerouted: Vec::new(),
            rush: false,
        }
    }

    /// Acts the kernel refused. An order whose runner was refused (not within call, unavailable)
    /// or that could not be said is marked unsent, so that it goes again by voice, another
    /// runner or on foot; the refused messenger is not called again for a while. Commands,
    /// whistle signals and reports are queued again.
    pub(crate) fn on_refused(&mut self, obs: &Observation) {
        let t = obs.t;
        for (act, why) in &obs.me.refused {
            let Act::Say { channel, to, content } = act else { continue };
            if let Channel::Runner { messenger } = channel {
                self.messengers_used.retain(|m| m.0 != *messenger);
                self.messengers_used.push((*messenger, t));
            }
            match content {
                Content::Order(o) => {
                    for i in self.issues.iter_mut().filter(|i| i.order.id == o.id) {
                        i.sent_to = None;
                    }
                    if let Some(s) = self.scheme.as_mut() {
                        s.orders_out_at = None;
                    }
                }
                Content::Command(c) => {
                    if let Addressee::Person(p) = to {
                        if let Some(u) = Self::unit_of(obs, *p) {
                            self.commands.push_front((u, *c));
                        }
                    }
                }
                Content::Code(code) if *channel == Channel::Flare => {
                    if *why != "no signal pistol" {
                        self.flares.push_front(*code);
                    }
                }
                Content::Code(code) => {
                    if *why == "no whistle" {
                        // no whistle: pass the meaning by word to the squads concerned
                        if let (Some(cmd), Some(s)) = (obs.billet.signals.whistle_meaning(*code), self.scheme.as_ref()) {
                            let units: Vec<UnitId> = match cmd {
                                Command::ShiftFire => s.support.into_iter().collect(),
                                _ => s.assault.clone(),
                            };
                            for u in units {
                                self.commands.push_back((u, cmd));
                            }
                        }
                    } else {
                        self.whistles.push_front(*code);
                    }
                }
                Content::Report(r) => self.pending.insert(0, r.clone()),
            }
        }
    }

    pub fn scheme(&self) -> Option<&Scheme> { self.scheme.as_ref() }

    fn new_order(&mut self, obs: &Observation, to: UnitId, task: Task, trigger: Trigger) -> Order {
        self.seq += 1;
        // fire control passes down as received from company
        let fire_at_will = self.fire_at_will;
        Order { id: ((obs.me.id.0 as u64) << 32) | self.seq as u64, issuer: obs.me.id, to, task, trigger, fire_at_will, issued_at: obs.t }
    }

    fn push_issue(&mut self, unit: UnitId, order: Order, hold: bool) {
        self.issues.retain(|i| !(i.unit == unit && i.sent_to.is_none()));
        self.issues.push(Issue { unit, order, sent_to: None, hold, via: None });
    }

    fn leader_of(obs: &Observation, u: UnitId) -> Option<PersonId> { obs.billet.subordinates.iter().find(|s| s.0 == u).and_then(|s| s.1) }

    fn unit_of(obs: &Observation, p: PersonId) -> Option<UnitId> { obs.billet.subordinates.iter().find(|s| s.1 == Some(p)).map(|s| s.0) }

    pub(crate) fn step(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan) {
        // A successor's first report to his superior: "I have command" (FM 7-10, 1944; grade C).
        // A superior out of sight of the unit learns of the succession only from it (docs/01 P3).
        if obs.billet.is_leader && obs.billet.unit_members.first() != Some(&obs.me.id) && self.announced != Some(obs.billet.unit) {
            self.announced = Some(obs.billet.unit);
            self.pending.insert(0, Report::Command { unit: obs.billet.unit });
        }
        let t = obs.t;
        let me = obs.me;
        let order = sit.order.clone();
        let sig = if order.as_ref().map(|o| o.id) != self.order_id { self.movement_signals(order.as_ref().map(|o| &o.task)) } else { vec![] };
        if !sig.is_empty() && self.scheme.as_ref().is_some_and(|s| s.kind == SchemeKind::PassOn) {
            // A new formation, a halt or going on: passed to the squad leaders by signal or word
            // of command, the squads keep their orders (FM 7-10, 1944: the platoon leader
            // controls the movement by arm-and-hand signals; H.Dv. 130/2a; grade C).
            self.order_id = order.as_ref().map(|o| o.id);
            for u in obs.billet.subordinates.iter().map(|s| s.0) {
                for c in &sig {
                    self.commands.push_back((u, *c));
                }
            }
            self.note_movement(order.as_ref().map(|o| &o.task));
        } else if order.as_ref().map(|o| o.id) != self.order_id {
            self.order_id = order.as_ref().map(|o| o.id);
            self.note_movement(order.as_ref().map(|o| &o.task));
            self.issues.clear();
            self.scheme = None;
            self.checked.clear();
            self.answers.clear();
            self.rerouted.clear();
            self.rush = false;
            if let Some(o) = &order {
                if trigger_met(o, obs, &ind.codes) {
                    self.make_plan(obs, o);
                }
            }
        } else if self.scheme.is_none() {
            if let Some(o) = &order {
                if trigger_met(o, obs, &ind.codes) {
                    self.make_plan(obs, o);
                }
            }
        }

        // Fired on at very short range before the deliberate assault is released: it becomes an
        // immediate assault, every squad at once (docs/31 §12.3, `I8_RUSH`).
        if on(&I8_RUSH) && !self.rush && enemy_within_rush(obs) {
            let pending = self.scheme.as_ref().is_some_and(|s| s.kind == SchemeKind::Assault && s.released_at.is_none() && !s.consolidated);
            if let (true, Some(o)) = (pending, order.as_ref()) {
                self.rush = true;
                self.issues.clear();
                self.staging.clear();
                self.make_plan(obs, o);
            }
        }

        // A successor does not give again an order he heard his fallen leader give a squad (the
        // squad holds it already, and a new one would start it over): docs/31 §9.1.
        if obs.billet.is_leader && obs.billet.unit_members.first() != Some(&obs.me.id) {
            for i in self.issues.iter_mut().filter(|i| i.sent_to.is_none()) {
                if ind.noted.iter().any(|o| o.to == i.unit && o.task == i.order.task) {
                    i.sent_to = Self::leader_of(obs, i.unit);
                }
            }
        }

        // reports from the squads
        for r in ind.reports_in.clone() {
            // a runner back with an order he could not deliver: it goes again (docs/16 §3.3)
            if crate::messenger::undelivered(&r.report) {
                for i in self.issues.iter_mut().filter(|i| i.via == Some(r.from)) {
                    i.sent_to = None;
                    i.via = None;
                }
                self.messengers_used.retain(|m| m.0 != r.from);
                self.messengers_used.push((r.from, t));
                continue;
            }
            let Some(u) = Self::unit_of(obs, r.from) else { continue };
            match r.report {
                Report::InPosition => {
                    if let Some(s) = self.scheme.as_mut() {
                        if s.support == Some(u) {
                            s.support_ready = true;
                        }
                    }
                }
                Report::Pinned if self.staging.iter().any(|s| s.unit == u) => {
                    // pinned on the approach: no more detours, it assaults from where it is
                    if let Some(st) = self.staging.iter_mut().find(|s| s.unit == u) {
                        st.waypoints.clear();
                    }
                    self.next_stage(obs, u);
                }
                Report::Pinned => {
                    self.pinned.retain(|p| p.0 != u);
                    self.pinned.push((u, t));
                    self.on_pinned(obs, u);
                }
                Report::Unable(_) => self.on_unable(obs, u),
                Report::Complete if self.staging.iter().any(|s| s.unit == u) => self.next_stage(obs, u),
                Report::Complete => {
                    // Done with the assault he gave it: the squad's leader is where he believes
                    // its objective is. A report of another task done does not count: the wire
                    // team at Omaha reported its move to the road done as the platoon left the
                    // sea wall, and the platoon leader took it for the crest taken and ordered
                    // the platoon to consolidate on the crest 280 m off (the squads walked up
                    // at the quick time to their places in the line instead of advancing by
                    // fire and movement).
                    let its_obj = self.issues.iter().rev().find(|i| i.unit == u && i.sent_to.is_some()).and_then(|i| match i.order.task {
                        Task::Assault { obj } => Some(obj),
                        _ => None,
                    });
                    let done = its_obj.zip(sit.friend_pos(obs, r.from)).is_some_and(|(o, p)| p.dist(o) <= COMPLETE_NEAR_M);
                    // a squad sent to clear a position: its leader is at it (`mop_up`)
                    if let Some(m) = self.scheme.as_mut().and_then(|s| s.mop.as_mut()).filter(|m| m.0 == u && done) {
                        m.3 = true;
                    }
                    let assault_unit = self.scheme.as_ref().is_some_and(|s| s.kind == SchemeKind::Assault && s.assault.contains(&u));
                    if assault_unit && done {
                        self.consolidate(obs);
                    }
                }
                // the platoon's losses, passed up to a company commander when they have grown
                // by 3 or more, at most once a minute (docs/16)
                Report::Casualties { wounded, killed } if obs.billet.superior.is_some() => {
                    self.casualties.retain(|c| c.0 != u);
                    self.casualties.push((u, wounded, killed));
                    let (w, k) = self.casualties.iter().fold((0, 0), |a, c| (a.0 + c.1, a.1 + c.2));
                    let (w0, k0, at) = self.casualties_up;
                    if w + k >= w0 + k0 + 3 && t - at >= 60.0 {
                        self.casualties_up = (w, k, t);
                        self.pending.retain(|r| !matches!(r, Report::Casualties { .. }));
                        self.pending.push(Report::Casualties { wounded: w, killed: k });
                    }
                }
                _ => {}
            }
        }

        // succession below: re-issue to a new acting leader
        for i in self.issues.iter_mut() {
            if let (Some(sent), Some(now)) = (i.sent_to, Self::leader_of(obs, i.unit)) {
                if sent != now {
                    i.sent_to = None;
                }
            }
        }

        // the answer to an "unable": the squad called on once the fire has worked on its obstacle
        let due: Vec<UnitId> = self.answers.iter().filter(|a| t >= a.1).map(|a| a.0).collect();
        self.answers.retain(|a| t < a.1);
        for u in due {
            self.commands.push_back((u, Command::Advance));
        }
        self.check_staging(obs);
        self.release_and_shift(obs);
        self.displace_base(obs);
        self.mop_up(obs);
        self.give_signals(obs, ind);

        // communication: one utterance per step
        let mut walk_to: Option<V2> = None;
        if can_say(obs) {
            if let Some(code) = self.flares.pop_front() {
                plan.say(Act::Say { channel: Channel::Flare, to: Addressee::All, content: Content::Code(code) });
                plan.note(42, "firing a signal flare");
            } else if let Some(code) = self.whistles.pop_front() {
                // addressed to my platoon: other platoons in earshot know it is not theirs
                plan.say(Act::Say { channel: Channel::Whistle, to: Addressee::Unit(obs.billet.unit), content: Content::Code(code) });
                plan.note(42, "blowing the whistle signal");
            } else if let Some(r) = self.next_send(obs, sit, &mut walk_to) {
                plan.say(r.0);
                plan.note(42, r.1);
            }
        }

        // where the platoon leader places himself
        if let Some(w) = walk_to {
            plan.go(w, Pace::Quick, 45, "going to the squad leader to give the order");
        } else {
            self.place_self(obs, sit, ind, plan);
        }
        let _ = me;
    }

    /// Signals held for a trigger (`Task::Signal`, docs/16 §2.3: "on reaching the phase line,
    /// a flare for shift fire"): given once for each order adopted, while going forward (an
    /// assault or a move), by flare if the signal plan has one for it, else by whistle.
    fn give_signals(&mut self, obs: &Observation, ind: &Individual) {
        let unit = obs.billet.unit;
        for o in obs.belief.orders.iter().chain(ind.held.iter()) {
            if o.to == unit && matches!(o.task, Task::Signal { .. }) && !self.signal_orders.iter().any(|x| x.id == o.id) {
                self.signal_orders.push(o.clone());
            }
        }
        let cur = self.order_id;
        let forward = matches!(ind.order_task(), Some(Task::Assault { .. } | Task::Move { .. }));
        if !forward {
            return;
        }
        let due: Vec<(u64, Command)> = self
            .signal_orders
            .iter()
            .filter(|o| !self.signalled.contains(&(o.id, cur)) && trigger_met(o, obs, &ind.codes))
            .filter_map(|o| if let Task::Signal { cmd } = o.task { Some((o.id, cmd)) } else { None })
            .collect();
        for (id, cmd) in due {
            if self.signalled.contains(&(id, cur)) {
                continue;
            }
            self.signalled.push((id, cur));
            if let Some(c) = obs.billet.signals.flare_code(cmd) {
                self.flares.push_back(c);
            } else if let Some(c) = obs.billet.signals.whistle_code(cmd) {
                self.whistles.push_back(c);
            }
        }
    }

    fn make_plan(&mut self, obs: &Observation, o: &Order) {
        self.fire_at_will = o.fire_at_will;
        let me = obs.me;
        let subs: Vec<UnitId> = obs.billet.subordinates.iter().map(|s| s.0).collect();
        let n = subs.len();
        let advance_code = obs.billet.signals.whistle_code(Command::Advance);
        let shift_code = obs.billet.signals.whistle_code(Command::ShiftFire);
        match o.task.clone() {
            Task::Assault { obj } => {
                let dir_v = (obj - me.pos).norm();
                let dir = dir_v.angle();
                let perp = dir_v.perp();
                let dist = me.pos.dist(obj);
                let leader_pos = |u: UnitId| Self::leader_of(obs, u).and_then(|l| obs.belief.friend(l)).map(|f| f.pos);
                // An immediate assault (docs/31 §12.3, `I8_RUSH`; docs/42 §32): the objective
                // within rushing distance, or the enemy firing on him from within it: no base of
                // fire is sent to a support position, every squad assaults at once and fires as
                // it goes.
                if on(&I8_RUSH) && (dist <= crate::squad::RUSH_M || enemy_within_rush(obs)) {
                    self.rush = true;
                }
                // base of fire: the squad with the strongest automatic weapons still in action
                // (MG 42 > BAR), ties to the order of the squads
                let support = if n >= 2 && !self.rush {
                    subs.iter().copied().enumerate().max_by(|(ia, a), (ib, b)| Self::fire_power(obs, *a).cmp(&Self::fire_power(obs, *b)).then(ib.cmp(ia))).map(|x| x.1)
                } else {
                    None
                };
                // terrain: what the objective sees, where the base of fire sees it from, which
                // approach is covered
                let mut pts: Vec<V2> = vec![me.pos];
                pts.extend(subs.iter().filter_map(|u| leader_pos(*u)));
                let ground = Ground::survey(obs.map, obj, &pts, 250.0);
                let fallback_spos = || {
                    let standoff = self.doc.support_standoff_m.min(dist.max(60.0));
                    let cand = |side: f64| obs.map.clamp(obj - dir_v * standoff + perp * (side * 60.0));
                    [1.0, -1.0].iter().find_map(|s| obs.map.cover_near(cand(*s), obj, 40.0)).unwrap_or_else(|| cand(1.0))
                };
                let spos = match support {
                    Some(su) => ground.support_position(leader_pos(su).unwrap_or(me.pos), me.pos).map_or_else(fallback_spos, |x| x.0),
                    None => fallback_spos(),
                };
                // the assault goes in on the side away from the base of fire
                let side = if (spos - me.pos).dot(perp) >= 0.0 { 1.0 } else { -1.0 };
                let assault: Vec<UnitId> = subs.iter().copied().filter(|u| Some(*u) != support).collect();
                if let Some(su) = support {
                    let ord = self.new_order(obs, su, Task::SupportByFire { pos: spos, target: obj }, Trigger::Now);
                    self.push_issue(su, ord, false);
                }
                let trigger = match (support, advance_code) {
                    (Some(_), Some(c)) => Trigger::OnCode(c),
                    _ => Trigger::Now,
                };
                let hold = support.is_some() && advance_code.is_none();
                let mut routes = Vec::new();
                self.staging.clear();
                for (i, u) in assault.iter().enumerate() {
                    // lead squad straight at the objective, the next ones onto its far flank
                    let o_i = obs.map.clamp(obj - perp * (side * 35.0 * i as f64));
                    let from = leader_pos(*u).unwrap_or(me.pos);
                    let route = if support.is_some() { ground.assault_route(from, o_i, ASSAULT_POSITION_M + 20.0) } else { Vec::new() };
                    if route.is_empty() {
                        let ord = self.new_order(obs, *u, Task::Assault { obj: o_i }, trigger.clone());
                        self.push_issue(*u, ord, hold);
                    } else {
                        // covered approach: move to the attack position first, assault from there
                        let mut wps: VecDeque<V2> = route.iter().copied().collect();
                        let first = wps.pop_front().unwrap_or(o_i);
                        let ord = self.new_order(obs, *u, Task::Move { to: first, formation: Formation::Column, pace: Pace::Quick }, Trigger::Now);
                        self.push_issue(*u, ord, false);
                        self.staging.push(Stage { unit: *u, waypoints: wps, obj: o_i, since: obs.t });
                        routes.push((*u, route));
                    }
                }
                self.scheme = Some(Scheme {
                    kind: SchemeKind::Assault,
                    obj,
                    dir,
                    support,
                    assault,
                    support_pos: spos,
                    advance_code,
                    shift_code,
                    support_ready: support.is_none(),
                    released_at: None,
                    whistles_blown: 0,
                    shifted: support.is_none(),
                    consolidated: false,
                    orders_out_at: None,
                    routes,
                    displaced_at: None,
                    mop: None,
                    mop_ended: f64::NEG_INFINITY,
                });
                // A successor taking over with squads already on the objective holds the
                // assault order, but the assault is over: he reorganizes the platoon on the
                // objective (FM 7-10, 1944: the reorganization on the objective; grade C), he
                // does not launch it again. Before, a platoon sergeant who took over after the
                // crest was taken re-issued the whole plan: base of fire back to a support
                // position, assault orders on the objective the squads were lying on (Omaha).
                let successor = obs.billet.unit_members.first() != Some(&me.id);
                let fresh = |l: PersonId| obs.belief.friend(l).filter(|f| obs.t - f.at <= FRIEND_AGE_S && f.status != rb_core::belief::FriendStatus::Down).map(|f| f.pos);
                let taken = subs.iter().filter_map(|u| Self::leader_of(obs, *u)).filter_map(fresh).any(|p| p.dist(obj) <= 15.0);
                if successor && taken {
                    self.issues.clear();
                    self.staging.clear();
                    if let Some(s) = self.scheme.as_mut() {
                        s.released_at = Some(obs.t);
                        s.shifted = true;
                        s.support_ready = true;
                    }
                    self.consolidate(obs);
                }
            }
            Task::Defend { pos, facing } => {
                self.defend_line(obs, pos, facing, &subs, 1.0);
                self.scheme = Some(self.simple_scheme(SchemeKind::Defend, pos, facing));
            }
            task => {
                let p = task_point(&task).unwrap_or(me.pos);
                let dir = bearing(me.pos, p);
                let lat = V2::from_angle(dir + PI / 2.0);
                for (i, u) in subs.iter().enumerate() {
                    let off = lat * ((i as f64 - (n as f64 - 1.0) / 2.0) * 40.0);
                    let tk = match task.clone() {
                        Task::Move { to, formation, pace } => Task::Move { to: obs.map.clamp(to + off), formation, pace },
                        Task::Withdraw { to } => Task::Withdraw { to: obs.map.clamp(to + off * 0.75) },
                        Task::SupportByFire { pos, target } => Task::SupportByFire { pos: obs.map.clamp(pos + off * 0.75), target },
                        other => other,
                    };
                    let ord = self.new_order(obs, *u, tk, o.trigger.clone());
                    self.push_issue(*u, ord, false);
                }
                // A withdrawal set for a time in a timetable (a raid's "withdraw at zero plus 15")
                // is signalled as well as passed on: the whistle code for falling back, if the
                // signal plan has one, tells every man at once that the time has come; men briefed
                // on the code (an order held with `Trigger::OnCode`) go without waiting for the
                // word to reach them (SS 135, Dec 1916, and raid orders of 1916: withdrawal on a
                // pre-arranged signal; grade C for the practice).
                if let (Task::Withdraw { .. }, Trigger::AtTime(_), Some(c)) = (&task, &o.trigger, obs.billet.signals.whistle_code(Command::FallBack)) {
                    self.whistles.push_back(c);
                }
                self.scheme = Some(self.simple_scheme(SchemeKind::PassOn, p, dir));
            }
        }
    }

    /// Signals that take the platoon from the movement in force to `task` without new orders
    /// (as `SquadLeaderDrill::movement_signals`).
    fn movement_signals(&self, task: Option<&Task>) -> Vec<Command> {
        let Some((to0, f0)) = self.last_move else { return vec![] };
        match task {
            Some(Task::Halt) => vec![Command::Halt],
            Some(Task::Move { to, formation, .. }) if to.dist(to0) <= 5.0 => {
                let mut v = vec![];
                if self.halt_held {
                    v.push(Command::Forward);
                }
                if *formation != f0 {
                    v.push(Command::Formation(*formation));
                }
                if v.is_empty() { v.push(Command::Forward); }
                v
            }
            _ => vec![],
        }
    }

    fn note_movement(&mut self, task: Option<&Task>) {
        if let Some(Task::Move { to, formation, .. }) = task {
            self.last_move = Some((*to, *formation));
        }
        self.halt_held = matches!(task, Some(Task::Halt));
    }

    fn simple_scheme(&self, kind: SchemeKind, obj: V2, dir: f64) -> Scheme {
        Scheme {
            kind,
            obj,
            dir,
            support: None,
            assault: Vec::new(),
            support_pos: obj,
            advance_code: None,
            shift_code: None,
            support_ready: true,
            released_at: None,
            whistles_blown: 0,
            shifted: true,
            consolidated: false,
            orders_out_at: None,
            routes: Vec::new(),
            displaced_at: None,
            mop: None,
            mop_ended: f64::NEG_INFINITY,
        }
    }

    /// Weight of a squad's automatic weapons still in action: MG 42 = 2, BAR = 1 each.
    fn fire_power(obs: &Observation, u: UnitId) -> u32 {
        obs.billet.subordinate_roles.iter().find(|x| x.0 == u).map_or(0, |(_, roles)| {
            roles.iter().map(|r| r.traits().fire_weight as u32).sum()
        })
    }

    /// A staging squad reached a waypoint: send it on to the next, or give it the assault order.
    fn next_stage(&mut self, obs: &Observation, u: UnitId) {
        let Some(k) = self.staging.iter().position(|s| s.unit == u) else { return };
        let released = self.scheme.as_ref().is_some_and(|s| s.released_at.is_some());
        let code = self.scheme.as_ref().and_then(|s| s.advance_code);
        self.staging[k].since = obs.t;
        if let Some(w) = self.staging[k].waypoints.pop_front() {
            let ord = self.new_order(obs, u, Task::Move { to: w, formation: Formation::Column, pace: Pace::Quick }, Trigger::Now);
            self.push_issue(u, ord, false);
            return;
        }
        let st = self.staging.remove(k);
        let (trigger, hold) = match (released, code) {
            (true, _) => (Trigger::Now, false),
            (false, Some(c)) => (Trigger::OnCode(c), false),
            (false, None) => (Trigger::Now, true),
        };
        let ord = self.new_order(obs, u, Task::Assault { obj: st.obj }, trigger);
        self.push_issue(u, ord, hold);
    }

    /// Staging squads believed at their waypoint without having reported count as arrived; a
    /// squad held up on a leg for 4 min goes straight to the assault order.
    fn check_staging(&mut self, obs: &Observation) {
        let late: Vec<UnitId> = self.staging.iter().filter(|st| obs.t - st.since >= STAGE_TIMEOUT_S).map(|st| st.unit).collect();
        for u in late {
            if let Some(st) = self.staging.iter_mut().find(|s| s.unit == u) {
                st.waypoints.clear();
            }
            self.next_stage(obs, u);
        }
        let arrived: Vec<UnitId> = self
            .staging
            .iter()
            .filter(|st| {
                let issued = self.issues.iter().rev().find(|i| i.unit == st.unit);
                let to = issued.and_then(|i| match i.order.task {
                    Task::Move { to, .. } => Some(to),
                    _ => None,
                });
                let lp = Self::leader_of(obs, st.unit).and_then(|l| obs.belief.friend(l)).map(|f| f.pos);
                issued.is_some_and(|i| i.sent_to.is_some()) && matches!((to, lp), (Some(to), Some(lp)) if lp.dist(to) <= 15.0)
            })
            .map(|st| st.unit)
            .collect();
        for u in arrived {
            self.next_stage(obs, u);
        }
    }

    /// Squads abreast along a line, flank squads angled inward so that sectors overlap
    /// (the BARs / MGs sit on the squad flanks in the individual layer).
    fn defend_line(&mut self, obs: &Observation, pos: V2, facing: f64, subs: &[UnitId], scale: f64) {
        let n = subs.len();
        for (i, u) in subs.iter().enumerate() {
            let (p, f) = self.line_slot(obs, pos, facing, i, n, scale);
            let ord = self.new_order(obs, *u, Task::Defend { pos: p, facing: f }, Trigger::Now);
            self.push_issue(*u, ord, false);
        }
    }

    /// The place and facing of the i-th of n squads in a line at `pos` (`defend_line`).
    fn line_slot(&self, obs: &Observation, pos: V2, facing: f64, i: usize, n: usize, scale: f64) -> (V2, f64) {
        let lat = V2::from_angle(facing + PI / 2.0);
        let s = i as f64 - (n as f64 - 1.0) / 2.0;
        (obs.map.clamp(pos + lat * (s * self.doc.squad_frontage_m * scale)), facing - 0.2 * s.signum())
    }

    /// The base of fire bounds forward behind the assault (FM 7-10, 1942 and 1944, the rifle
    /// platoon in the attack: the support element is moved forward by bounds when the advance
    /// of the assault masks its fire or carries the fight beyond its effective support, to
    /// positions from which it can continue to support; grade C). Once an assault squad leader
    /// he can place is `base_displace_m` (the squad's own rule for its BAR team,
    /// `Individual::bound`) nearer the objective than the base, the platoon leader orders it
    /// to a new position BASE_BEHIND_M behind the rearmost of the squad leaders that far
    /// ahead (a squad still level with the base is not yet the assault), on the base's side of
    /// them, from which a man lying or kneeling sees the objective, not on ground he believes
    /// mined, at most every DISPLACE_EVERY_S, and not once the fire has been shifted (the
    /// assault is on the objective; consolidation brings the base up). Before, the base stayed
    /// where the plan put it: at Omaha on the open beach 300-340 m from the crest, in the view
    /// of the flanking MG 42, while the assault squads fought the rifle pits alone.
    fn displace_base(&mut self, obs: &Observation) {
        let t = obs.t;
        let Some(s) = self.scheme.as_ref() else { return };
        if s.kind != SchemeKind::Assault || s.released_at.is_none() || s.shifted || s.consolidated {
            return;
        }
        let Some(su) = s.support else { return };
        if s.displaced_at.is_some_and(|d| t - d < DISPLACE_EVERY_S) {
            return;
        }
        let (obj, spos) = (s.obj, s.support_pos);
        let lps: Vec<V2> = s
            .assault
            .iter()
            .filter_map(|u| Self::leader_of(obs, *u))
            .filter_map(|l| obs.belief.friend(l))
            .filter(|f| f.status != rb_core::belief::FriendStatus::Down && t - f.at <= FRIEND_AGE_S)
            .map(|f| f.pos)
            .collect();
        // Only the squads that have left the base behind count: one that has not gone forward
        // (a wire team holding at the road, a squad pinned at the start line) is not the assault
        // the base supports, and keying on it froze the base for good (Omaha seed 1: the wire
        // team's leader stayed at the road, 254 m from the crest, so the base at the sea wall,
        // 310 m off, was never ordered on; it fired 330 rounds in 3 minutes and none after 10
        // while two squads lay 35-60 m below the rifle pits; docs/31 §6).
        let Some(rear) = lps
            .iter()
            .copied()
            .filter(|p| p.dist(obj) + self.doc.base_displace_m <= spos.dist(obj))
            .max_by(|a, b| a.dist(obj).total_cmp(&b.dist(obj)))
        else {
            return;
        };
        let back = (spos - rear).norm();
        let side = back.perp();
        let mined = |p: V2| rb_core::engineering::believed_mined(&obs.belief.mines, &obs.belief.lanes, p);
        let mut best: Option<(f64, V2)> = None;
        for k in 0..=6 {
            for j in -2..=2 {
                let want = rear + back * BASE_BEHIND_M;
                let p = obs.map.clamp(rear + back * (10.0 * k as f64 + 10.0) + side * (10.0 * j as f64));
                if mined(p) || p.dist(obj) <= ASSAULT_POSITION_M + 20.0 {
                    continue;
                }
                let sees = crate::ground::sees(obs.map, p, 0.5, obj, 1.0) || crate::ground::sees(obs.map, p, 1.0, obj, 1.0);
                // Failing a place that sees the objective, one with a line of fire to it that
                // only grass or smoke hides (no ground or wall between): fire through
                // concealment at the known or suspected positions is still support (FM 7-10,
                // 1944; grade C). In the 0.8 m grass of the Omaha bluff no place on the slope
                // saw the crest from a lying or kneeling eye, so the base was never moved.
                let fires = sees || [0.5, 1.0].iter().any(|&h| !obs.map.sight(p.with_z(obs.map.ground(p) + h), obj.with_z(obs.map.ground(obj) + 1.0)).blocked);
                if !fires {
                    continue;
                }
                let cost = p.dist(want) + if sees { 0.0 } else { 1000.0 };
                if best.is_none_or(|b| cost < b.0) {
                    best = Some((cost, p));
                }
            }
        }
        if let Some(s) = self.scheme.as_mut() {
            s.displaced_at = Some(t);
        }
        let Some((_, to)) = best else { return };
        let to = obs.map.cover_near(to, obj, 10.0).filter(|c| !mined(*c)).unwrap_or(to);
        let ord = self.new_order(obs, su, Task::SupportByFire { pos: to, target: obj }, Trigger::Now);
        self.push_issue(su, ord, false);
        if let Some(s) = self.scheme.as_mut() {
            s.support_pos = to;
        }
    }

    /// Mopping up (FM 7-10, 1942 and 1944, the assault and the reorganization: the objective
    /// is mopped up as it is taken, every position on it cleared, and the platoon reorganizes
    /// on it ready to repel a counterattack; FM 21-100, 1941: the enemy in a position is
    /// presumed there until it has been cleared; grade C). Consolidated on the objective, the
    /// platoon leader sends one squad at a time from the line at the nearest position he
    /// believes the enemy still holds within `clearing::CLEAR_REACH_M` of the objective (the
    /// reach of aimed small-arms fire on it; the same reach as the clearing drill along a
    /// work), placed within MOP_ERR_M: an assault order on it, the squad nearest it, while the
    /// rest hold the line and fire. The squad goes back into the line when its leader reports the
    /// assault done (8 m from the position, `SquadLeaderDrill::assault`), the enemy is no longer believed there, or after MOP_MAX_S. Before, the
    /// assault stopped at the objective point: a German rifleman in a pit 40-50 m off was left
    /// there for the rest of the hour, firing on the men consolidating (Omaha).
    fn mop_up(&mut self, obs: &Observation) {
        let t = obs.t;
        let side = obs.me.side;
        let Some(s) = self.scheme.as_ref() else { return };
        if s.kind != SchemeKind::Assault || !s.consolidated {
            return;
        }
        let (obj, dir) = (s.obj, s.dir);
        let held = |c: &rb_core::belief::Contact| {
            !c.down && !c.mounted && c.err_m <= MOP_ERR_M && c.pos.dist(obj) <= crate::clearing::CLEAR_REACH_M && !c.heard_only
        };
        let subs: Vec<UnitId> = obs.billet.subordinates.iter().map(|s| s.0).collect();
        if let Some((u, at, since, done)) = s.mop {
            let still = obs.belief.hostiles(side).any(|c| held(c) && c.pos.dist(at) <= MOP_SAME_M);
            let gone = Self::leader_of(obs, u).and_then(|l| obs.belief.friend(l)).is_none_or(|f| f.status == rb_core::belief::FriendStatus::Down);
            if still && !done && !gone && t - since < MOP_MAX_S {
                return;
            }
            // back into the line
            let i = subs.iter().position(|x| *x == u).unwrap_or(0);
            let (p, f) = self.line_slot(obs, obj, dir, i, subs.len(), 0.6);
            let ord = self.new_order(obs, u, Task::Defend { pos: p, facing: f }, Trigger::Now);
            self.push_issue(u, ord, false);
            if let Some(s) = self.scheme.as_mut() {
                s.mop = None;
                s.mop_ended = t;
            }
            return;
        }
        if t - s.mop_ended < MOP_PAUSE_S {
            return;
        }
        let Some(at) = obs
            .belief
            .hostiles(side)
            .filter(|c| held(c))
            .min_by(|a, b| a.pos.dist(obj).total_cmp(&b.pos.dist(obj)).then(a.key.0.cmp(&b.key.0)))
            .map(|c| c.pos)
        else {
            return;
        };
        // the squad whose leader is nearest the position, among those he can place and still led
        let Some(u) = subs
            .iter()
            .copied()
            .filter_map(|u| {
                let f = Self::leader_of(obs, u).and_then(|l| obs.belief.friend(l))?;
                (f.status != rb_core::belief::FriendStatus::Down && t - f.at <= FRIEND_AGE_S).then_some((u, f.pos.dist(at)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0)
        else {
            return;
        };
        let ord = self.new_order(obs, u, Task::Assault { obj: at }, Trigger::Now);
        self.push_issue(u, ord, false);
        if let Some(s) = self.scheme.as_mut() {
            s.mop = Some((u, at, t, false));
        }
    }

    fn consolidate(&mut self, obs: &Observation) {
        let Some(s) = self.scheme.as_ref() else { return };
        if s.consolidated || s.kind != SchemeKind::Assault {
            return;
        }
        let (obj, dir) = (s.obj, s.dir);
        let subs: Vec<UnitId> = obs.billet.subordinates.iter().map(|s| s.0).collect();
        self.defend_line(obs, obj, dir, &subs, 0.6);
        if let Some(s) = self.scheme.as_mut() {
            s.consolidated = true;
        }
        self.pending.push(Report::Complete);
    }

    fn on_pinned(&mut self, obs: &Observation, u: UnitId) {
        let t = obs.t;
        if self.handled_pinned.iter().any(|h| h.0 == u && t - h.1 < 60.0) {
            return;
        }
        let Some(s) = self.scheme.clone() else { return };
        if s.kind != SchemeKind::Assault || s.support == Some(u) {
            return;
        }
        self.handled_pinned.retain(|h| h.0 != u);
        self.handled_pinned.push((u, t));
        // passed up to a company commander, who judges the attack partly by it (docs/16)
        if obs.billet.superior.is_some() {
            self.pending.push(Report::Pinned);
        }
        // shift the base of fire onto whatever holds the pinned squad
        if let Some(su) = s.support {
            let lp = Self::leader_of(obs, u).and_then(|l| obs.belief.friend(l)).map(|f| f.pos);
            if let Some(lp) = lp {
                let c = obs.belief.hostiles(obs.me.side).filter(|c| c.pos.dist(lp) <= 300.0).min_by(|a, b| a.pos.dist(lp).total_cmp(&b.pos.dist(lp)).then(a.key.0.cmp(&b.key.0)));
                if let Some(c) = c {
                    let ord = self.new_order(obs, su, Task::SupportByFire { pos: s.support_pos, target: c.pos }, Trigger::Now);
                    self.push_issue(su, ord, false);
                }
            }
            self.commands.push_back((su, Command::OpenFire));
        }
        // push the other assault squads on
        for other in s.assault.iter().copied().filter(|o| *o != u) {
            let pinned = self.pinned.iter().any(|p| p.0 == other && t - p.1 < 60.0);
            if !pinned {
                self.commands.push_back((other, Command::Advance));
            }
        }
    }

    /// A squad reports it cannot advance (`SquadLeaderDrill::check`, docs/31 §8). The platoon
    /// leader answers by the means he has (FM 7-10, 1944: the platoon leader supports a squad
    /// held up with the fire of the others and manoeuvres the rest; H.Dv. 130/2a: the
    /// Zugführer concentrates the fire of his MGs on the enemy holding up a Gruppe; grade C,
    /// wording not checked):
    /// - another way: a covered approach from where the squad is onto its objective (the map he
    ///   carries, `Ground::assault_route`), once per squad: it goes by it;
    /// - else more fire on the obstacle: the base of fire is put on the enemy nearest the squad
    ///   and, after ANSWER_FIRE_S of it, the squad is called on ("Advance!"): something has
    ///   changed; with no base of fire nothing changes by his order, and the squad goes on only
    ///   when the enemy's fire on it slackens;
    /// - every assault squad checked: the platoon is stopped, and he says so to company
    ///   ("unable", the reply to its order).
    /// The other squads not held are pushed on, as for a pinned squad.
    fn on_unable(&mut self, obs: &Observation, u: UnitId) {
        let t = obs.t;
        let Some(s) = self.scheme.clone() else { return };
        if s.kind != SchemeKind::Assault || s.support == Some(u) || !s.assault.contains(&u) || s.consolidated {
            return;
        }
        self.checked.retain(|c| c.0 != u);
        self.checked.push((u, t));
        let lp = Self::leader_of(obs, u).and_then(|l| obs.belief.friend(l)).filter(|f| t - f.at <= FRIEND_AGE_S).map(|f| f.pos);
        let its_obj = self.issues.iter().rev().find(|i| i.unit == u).and_then(|i| match i.order.task {
            Task::Assault { obj } => Some(obj),
            _ => None,
        });
        if let (Some(lp), Some(o), false) = (lp, its_obj, self.rerouted.contains(&u)) {
            let ground = Ground::survey(obs.map, o, &[lp, obs.me.pos], 250.0);
            let route = ground.assault_route(lp, o, ASSAULT_POSITION_M + 20.0);
            if route.len() >= 2 {
                self.rerouted.push(u);
                let mut wps: VecDeque<V2> = route.iter().copied().collect();
                let first = wps.pop_front().unwrap_or(o);
                let ord = self.new_order(obs, u, Task::Move { to: first, formation: Formation::Column, pace: Pace::Quick }, Trigger::Now);
                self.push_issue(u, ord, false);
                self.staging.retain(|st| st.unit != u);
                self.staging.push(Stage { unit: u, waypoints: wps, obj: o, since: t });
                return;
            }
        }
        if let (Some(su), Some(lp)) = (s.support, lp) {
            let c = obs.belief.hostiles(obs.me.side).filter(|c| !c.down && c.pos.dist(lp) <= 300.0).min_by(|a, b| a.pos.dist(lp).total_cmp(&b.pos.dist(lp)).then(a.key.0.cmp(&b.key.0)));
            if let Some(c) = c {
                let ord = self.new_order(obs, su, Task::SupportByFire { pos: s.support_pos, target: c.pos }, Trigger::Now);
                self.push_issue(su, ord, false);
                self.commands.push_back((su, Command::OpenFire));
                self.answers.retain(|a| a.0 != u);
                self.answers.push((u, t + ANSWER_FIRE_S));
            }
        }
        for other in s.assault.iter().copied().filter(|o| *o != u) {
            let held = self.checked.iter().any(|c| c.0 == other && t - c.1 <= CHECKED_MEMORY_S) || self.pinned.iter().any(|p| p.0 == other && t - p.1 < 60.0);
            if !held {
                self.commands.push_back((other, Command::Advance));
            }
        }
        let all = s.assault.iter().all(|a| self.checked.iter().any(|c| c.0 == *a && t - c.1 <= CHECKED_MEMORY_S));
        if all && obs.billet.superior.is_some() {
            if let Some(id) = self.order_id.filter(|&i| i != 0) {
                self.pending.retain(|r| !matches!(r, Report::Unable(_)));
                self.pending.insert(0, Report::Unable(MsgId(id)));
            }
        }
    }

    fn release_and_shift(&mut self, obs: &Observation) {
        let t = obs.t;
        let all_sent = self.issues.iter().all(|i| i.hold || i.sent_to.is_some());
        let used_runner = self.used_runner;
        let staged = self.staging.is_empty();
        let Some(s) = self.scheme.as_mut() else { return };
        if all_sent && s.orders_out_at.is_none() {
            s.orders_out_at = Some(t);
        }
        if s.kind != SchemeKind::Assault {
            return;
        }
        if s.released_at.is_none() {
            if let Some(out) = s.orders_out_at {
                let timeout = if used_runner { 120.0 } else { 60.0 };
                let min_wait = if used_runner { 45.0 } else { 15.0 };
                // the assault squads must be at their attack positions (or long overdue)
                let staged = staged || t - out >= 2.0 * STAGE_TIMEOUT_S;
                if staged && t - out >= min_wait && (s.support_ready || t - out >= timeout) {
                    s.released_at = Some(t);
                    // reported up: the company commander judges the attack from now
                    // (`company::Commander`, `Report::InPosition`)
                    if obs.billet.superior.is_some() {
                        self.pending.push(Report::InPosition);
                    }
                    if let Some(c) = s.advance_code {
                        self.whistles.push_back(c);
                        s.whistles_blown = 1;
                    } else {
                        for i in self.issues.iter_mut() {
                            i.hold = false;
                        }
                    }
                }
            }
        } else if let (Some(rel), Some(c)) = (s.released_at, s.advance_code) {
            // a second blast for those who missed the first
            if s.whistles_blown == 1 && t - rel >= 15.0 {
                s.whistles_blown = 2;
                self.whistles.push_back(c);
            }
        }
        if s.released_at.is_some() && !s.shifted {
            let close = s.assault.iter().any(|u| {
                obs.billet.subordinates.iter().find(|x| x.0 == *u).and_then(|x| x.1).and_then(|l| obs.belief.friend(l)).is_some_and(|f| f.pos.dist(s.obj) <= 60.0)
            });
            if close {
                s.shifted = true;
                match (s.shift_code, s.support) {
                    (Some(c), _) => self.whistles.push_back(c),
                    (None, Some(su)) => self.commands.push_back((su, Command::ShiftFire)),
                    _ => {}
                }
            }
        }
        if s.released_at.is_some() && !s.consolidated {
            let on_obj = s.assault.iter().any(|u| {
                obs.billet.subordinates.iter().find(|x| x.0 == *u).and_then(|x| x.1).and_then(|l| obs.belief.friend(l)).is_some_and(|f| f.pos.dist(s.obj) <= 15.0)
            });
            if on_obj {
                self.consolidate(obs);
            }
        }
    }

    fn free_messenger(&self, obs: &Observation) -> Option<PersonId> {
        let t = obs.t;
        obs.billet
            .messengers
            .iter()
            .copied()
            .filter(|&m| m != obs.me.id && !self.messengers_used.iter().any(|u| u.0 == m && t - u.1 < 90.0))
            .filter(|&m| obs.belief.friend(m).is_none_or(|f| f.status == rb_core::belief::FriendStatus::Ok && f.pos.dist(obs.me.pos) <= 40.0))
            .min_by_key(|m| self.messengers_used.iter().filter(|u| u.0 == *m).count())
    }

    /// Channel to a subordinate leader: voice if in reach, else a runner, else none.
    /// `short`: a two-word drill command, which carries further than a full order.
    fn channel_to(&mut self, obs: &Observation, sit: &Sit, leader: PersonId, short: bool, walk_to: &mut Option<V2>) -> Option<Channel> {
        let lp = sit.friend_pos(obs, leader);
        let reach = if short { (sit.reach.0, sit.cmd_reach.max(sit.reach.1)) } else { sit.reach };
        if let Some(ch) = lp.and_then(|p| voice_for(obs.me.pos.dist(p), reach)) {
            return Some(ch);
        }
        // a short command beyond the voice: an arm signal if he is within sight of one (comms
        // HAND_MAX_RANGE_M, 150 m), before a runner
        if short && lp.is_some_and(|p| obs.me.pos.dist(p) <= 150.0) {
            return Some(Channel::HandSignal);
        }
        if let Some(m) = self.free_messenger(obs) {
            self.messengers_used.push((m, obs.t));
            self.used_runner = true;
            return Some(Channel::Runner { messenger: m });
        }
        if walk_to.is_none() {
            *walk_to = lp;
        }
        None
    }

    fn next_send(&mut self, obs: &Observation, sit: &Sit, walk_to: &mut Option<V2>) -> Option<(Act, &'static str)> {
        // orders: first to every squad leader within voice reach, so that an order waiting on
        // a runner or a walk to a distant squad does not hold up the ones he can give at once
        for idx in 0..self.issues.len() {
            if self.issues[idx].sent_to.is_some() || self.issues[idx].hold {
                continue;
            }
            let Some(leader) = Self::leader_of(obs, self.issues[idx].unit) else { continue };
            let Some(ch) = sit.friend_pos(obs, leader).and_then(|p| voice_for(obs.me.pos.dist(p), sit.reach)) else { continue };
            self.issues[idx].sent_to = Some(leader);
            return Some((Act::Say { channel: ch, to: Addressee::Person(leader), content: Content::Order(self.issues[idx].order.clone()) }, "giving an order by voice"));
        }
        for idx in 0..self.issues.len() {
            if self.issues[idx].sent_to.is_some() || self.issues[idx].hold {
                continue;
            }
            let Some(leader) = Self::leader_of(obs, self.issues[idx].unit) else { continue };
            let Some(ch) = self.channel_to(obs, sit, leader, false, walk_to) else { break };
            self.issues[idx].sent_to = Some(leader);
            if let Channel::Runner { messenger } = ch {
                self.issues[idx].via = Some(messenger);
            }
            let why = if matches!(ch, Channel::Runner { .. }) { "sending an order by runner" } else { "giving an order by voice" };
            return Some((Act::Say { channel: ch, to: Addressee::Person(leader), content: Content::Order(self.issues[idx].order.clone()) }, why));
        }
        // drill commands to squad leaders
        if let Some(&(u, c)) = self.commands.front() {
            if let Some(leader) = Self::leader_of(obs, u) {
                if let Some(ch) = self.channel_to(obs, sit, leader, true, walk_to) {
                    self.commands.pop_front();
                    return Some((Act::Say { channel: ch, to: Addressee::Person(leader), content: Content::Command(c) }, "passing a command to a squad leader"));
                }
            } else {
                self.commands.pop_front();
            }
        }
        // reports to company
        if let (Some(sup), false) = (obs.billet.superior, self.pending.is_empty()) {
            let sp = sit.friend_pos(obs, sup);
            let ch = sp.and_then(|p| voice_for(obs.me.pos.dist(p), sit.reach)).or_else(|| {
                let m = self.free_messenger(obs)?;
                self.messengers_used.push((m, obs.t));
                Some(Channel::Runner { messenger: m })
            });
            if let Some(ch) = ch {
                let r = self.pending.remove(0);
                return Some((Act::Say { channel: ch, to: Addressee::Person(sup), content: Content::Report(r) }, "reporting to company"));
            }
        }
        None
    }

    /// The platoon leader's place while the platoon moves (None once the squads are near the
    /// destination). He went straight to the destination at the quick time before, ahead of his
    /// squads (walked ~110 m in front of them on the training field, 300 m in a movement to
    /// contact). US: among his squads, just behind the centre of their leaders, where he can see and
    /// signal to all of them (FM 7-10, 1944: the platoon leader places himself where he can best
    /// control the platoon; grade C). German: at the head of the Zug, 10 m ahead of the leading
    /// Gruppenführer (H.Dv. 130/2a: the Zugführer leads from in front; grade C, not checked).
    ///
    /// A squad leader out of his sight (beyond the friend range: a column on the march stretches
    /// to 300 m and more, and each man walks at his own rate) is presumed to have marched on
    /// toward the destination since he was last seen, at `MARCH_PRESUMED_MPS`, no further than
    /// the destination, while no fire comes in. Before, his last-seen place stood still:
    /// once the squads were out of sight the platoon headquarters kept its place behind where
    /// they had been, and stopped for good (drill-march-us: at 3.6 km, 48 min, its Move order
    /// still held).
    fn movement_place(&self, obs: &Observation, sit: &Sit, obj: V2, dirv: V2) -> Option<V2> {
        let quiet = !sit.fire_recent;
        let sls: Vec<V2> = obs.billet.subordinates.iter().filter_map(|s| s.1).filter_map(|l| {
            if let Some(p) = sit.saw_friends.iter().find(|f| f.0 == l).map(|f| f.1) { return Some(p) }
            let f = obs.belief.friend(l)?;
            let age = obs.t - f.at;
            if !quiet || age < MARCH_PRESUMED_AFTER_S { return Some(f.pos) }
            let left = (obj - f.pos).dot(dirv).max(0.0);
            Some(f.pos + dirv * ((age - MARCH_PRESUMED_AFTER_S) * MARCH_PRESUMED_MPS).min(left))
        }).collect();
        if sls.is_empty() {
            return None;
        }
        let c = sls.iter().fold(V2::ZERO, |a, p| a + *p) * (1.0 / sls.len() as f64);
        if c.dist(obj) <= 40.0 {
            return None;
        }
        Some(match self.doc.leader_place {
            LeaderPlace::Behind(m) => c - dirv * m,
            LeaderPlace::AheadOfFront(m) => {
                let front = sls.iter().map(|p| (*p - c).dot(dirv)).fold(f64::NEG_INFINITY, f64::max);
                c + dirv * (front + m)
            }
        })
    }

    fn place_self(&mut self, obs: &Observation, sit: &Sit, ind: &Individual, plan: &mut Plan) {
        let me = obs.me;
        let Some(s) = self.scheme.as_ref() else {
            plan.stay(25, "platoon leader: awaiting orders");
            if sit.fire_recent {
                plan.set_posture(25, Posture::Prone);
            }
            return;
        };
        let dirv = V2::from_angle(s.dir);
        let spot = match s.kind {
            SchemeKind::Assault if s.consolidated => s.obj - dirv * 20.0,
            SchemeKind::Assault if s.released_at.is_some() => {
                let lead = s.assault.first().and_then(|u| Self::leader_of(obs, *u)).and_then(|l| sit.friend_pos(obs, l));
                match lead {
                    Some(lp) => lp - dirv * 35.0,
                    None => s.support_pos - dirv * 15.0,
                }
            }
            SchemeKind::Assault => s.support_pos - dirv * 15.0,
            SchemeKind::Defend => s.obj - dirv * 40.0,
            SchemeKind::PassOn => match self.movement_place(obs, sit, s.obj, dirv) {
                Some(p) => p,
                None => s.obj - dirv * 30.0,
            },
        };
        let spot = obs.map.clamp(spot);
        let moving = s.kind == SchemeKind::PassOn && self.movement_place(obs, sit, s.obj, dirv).is_some();
        if moving && self.halt_held {
            plan.stay(35, "platoon leader: halted with the platoon");
            plan.set_posture(35, Posture::Kneeling);
        } else if moving && me.pos.dist(spot) > 3.0 {
            // on the move he keeps his place in the formation at its pace, closing at the quick time
            let pace = match sit.order.as_ref().map(|o| &o.task) {
                _ if me.pos.dist(spot) > 25.0 => Pace::Quick,
                Some(Task::Move { pace, .. }) => *pace,
                _ => Pace::Walk,
            };
            plan.go(spot, pace, 35, "platoon leader: keeping his place in the platoon on the move");
        } else if me.pos.dist(spot) > 8.0 && !ind.hold_adjustment(obs, sit, spot) {
            plan.go(spot, if sit.under_fire { Pace::Rush } else { Pace::Quick }, 35, "platoon leader: moving to where he can control the fight");
        } else {
            plan.stay(30, "platoon leader: observing and controlling");
            if sit.fire_recent || sit.hostile_near_m < 600.0 {
                plan.set_posture(30, Posture::Prone);
            }
            plan.watch = Some(Some((s.dir, 0.8)));
        }
    }
}

/// An enemy he places firing on him (fire heard or seen from him in the last 10 s, placed within
/// 30 m) within rushing distance (`squad::RUSH_M`): the moment of the immediate assault.
fn enemy_within_rush(obs: &Observation) -> bool {
    let t = obs.t;
    obs.belief.hostiles(obs.me.side).any(|c| !c.down && c.err_m <= 30.0 && t - c.last_fired <= 10.0 && c.pos.dist(obs.me.pos) <= crate::squad::RUSH_M)
}
