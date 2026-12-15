//! A commander above platoon (docs/16-command.md): the company commander, and the same shape for
//! any echelon whose sub-units have leaders of their own (P8: the company is a node; here it is
//! run fine, by one man with his headquarters, runners, senses and beliefs).
//!
//! He holds the company's plan in his head as the orders he gave or will give his platoons
//! (docs/04 §5.1, a phase's `tasks`): his own order from above (the mission: `Assault { obj }`,
//! its objective the point of main effort, *Schwerpunkt*), the first task of each platoon (an
//! assault, support by fire: the base of fire), the tasks held "on order" for the reserve
//! (`Trigger::OnCode(ON_ORDER)`: a covered approach as `Move`s, then its assault) and the rally
//! point (`Rally` to his own unit, on order). A scenario's `[force.plan]` writes these into his
//! belief (rb-sim `scenario_data`); a plan he did not hold would come from the same planner a
//! higher echelon runs (not yet).
//!
//! He knows only what reaches him (P3): the men of his company he sees or has seen (their
//! places, down, pinned), the enemy he believes in, and the reports of his platoon leaders
//! (pinned, objective taken). From these he judges the attack (going, stalled, fallen back, bled,
//! broken in) and acts as the German company commander was taught (H.Dv. 300 *Truppenführung*,
//! 1933: the reserve is the commander's means of influencing the fight and is committed where
//! success shows or at the point of main effort, not fed into a failed attack; a failed attack
//! is renewed only after reorganising and fresh fire preparation; H.Dv. 130/2a: the company
//! attacks with a base of fire of its machine guns, assaulting platoons and a platoon held back;
//! grade C for the principles, the thresholds are grade D estimates in `CompanyDoctrine`):
//! - the reserve gives covering fire while it is held back (never idle);
//! - the reserve is committed at a break-in, or on a covered approach (a flank) when the attack
//!   stalls, else at the point of main effort while the attack still has life in it;
//! - an attack that has fallen back or bled is broken off: its platoons rally at the rally point
//!   (their leaders collect the men), and after a time to reorganise he renews it with what is
//!   left, up to `attempts` times; then he holds what he has.
//!
//! His orders go down as any order does (voice within reach, else a runner of his headquarters,
//! else he walks), so delays, garbling and lost runners matter.
use std::collections::VecDeque;
use std::sync::Arc;

use rb_core::belief::FriendStatus;
use rb_core::c2::{Addressee, Channel, Command, Content, Order, Report, Task, Trigger};
use rb_core::control::{Act, Observation};
use rb_core::org::Formation;
use rb_core::person::{Pace, Posture};
use rb_core::{PersonId, Time, UnitId, V2};

use crate::ground::Ground;
use crate::individual::{Individual, Sit};
use crate::util::*;
use crate::DoctrineParams;

/// The trigger code of a task held "on order": no signal carries it; the commander gives the
/// order when he decides (rb-sim `scenario_data` writes plans with it).
pub const ON_ORDER: u8 = 255;

/// A contact placed within this is part of the enemy line he judges the attack by, m.
const ENEMY_ERR_M: f64 = 30.0;
/// He walks to a platoon leader with an order himself only within this, m; farther, he waits
/// for a runner to come back.
const WALK_TO_M: f64 = 120.0;
/// A man seen this much farther from the objective than at the last look is going back, m
/// (a few seconds at a run).
const BACK_M: f64 = 4.0;
/// A platoon leader's place known within this is current, s.
const LEADER_FRESH_S: f64 = 180.0;
/// A company holding after its repulses renews the attack (docs/31 §12.2, `I8_RENEW`) when no
/// enemy at the objective has been seen or heard firing, and no man of his seen hit, for this
/// long, s (grade D, ledger row queued: the company's counterpart of the section's `SILENT_S`,
/// the time the platoons' fire fight is given before he judges an attack stalled, `stall_s`).
const RENEW_QUIET_S: f64 = 120.0;
/// A platoon leader known this much farther from the objective than his nearest in this attack
/// has gone back with his platoon, m.
const LEADER_BACK_M: f64 = 40.0;

/// The numbers of a commander's judgement (`[doctrine.<id>.company]`, docs/16 §3). Defaults
/// are the 1944 German values (grade D estimates), used for packs without the table.
#[derive(Clone, Debug, PartialEq)]
pub struct CompanyDoctrine {
    /// He re-reads the fight this often, s.
    pub update_s: f64,
    /// An attack is given this long before he judges it, s.
    pub first_look_s: f64,
    /// No ground gained for this long: stalled, s.
    pub stall_s: f64,
    /// Share of the men forward seen pinned that makes a stall.
    pub pinned_share: f64,
    /// The men forward down to this share of their most: the attack has fallen back.
    pub fallen_back_share: f64,
    /// Losses in one attack of this share of its strength forward: it has bled, break it off.
    pub losses_share: f64,
    /// A man of ours this close to the enemy: a break-in, m.
    pub break_in_m: f64,
    /// Men within this of the objective or of the enemy are the attack, m.
    pub assault_zone_m: f64,
    /// The base of fire shifts off the part of the objective our men are within this of, m.
    pub shift_m: f64,
    /// Time to reorganise at the rally point before a renewed attack, least and most, s.
    pub reorganise_s: (f64, f64),
    /// Men within this of the rally point count as gathered, m.
    pub rally_radius_m: f64,
    /// Attacks before he holds what he has.
    pub attempts: u32,
    /// The reserve gives covering fire while it is held back.
    pub reserve_fires: bool,
    /// The reserve is also committed to keep a stalled attack going (else only where success
    /// shows, and with the last renewed attack).
    pub reserve_to_stalled: bool,
    /// A covered approach for the reserve counts if it is seen from the objective at most this
    /// share as much as the straight one.
    pub flank_gain: f64,
    /// Every attacking platoon unable (docs/31 §9.2): first more fire on what holds them (the
    /// base of fire and the reserve's covering fire shifted onto the enemy nearest his checked
    /// platoons), and this long for it to work before he breaks the attack off, s.
    pub fire_answer_s: f64,
    /// He withdraws the company (not only holds) on the triggers of docs/42 §6, as the
    /// close-order commander does (N1, docs/41 §6): `withdraw_flank_n` enemies seen up within
    /// `withdraw_flank_m` of his men's centre, level with it or behind it; or, his attack
    /// thrown back once at least, the losses he has seen reaching `withdraw_spent` of its
    /// strength. Repulses: `attempts` (H.Dv. 300's three). 0 for `withdraw_flank_n`: never.
    pub withdraw_flank_m: f64,
    pub withdraw_flank_n: f64,
    pub withdraw_spent: f64,
}

impl Default for CompanyDoctrine {
    fn default() -> Self {
        CompanyDoctrine {
            update_s: 5.0,
            first_look_s: 180.0,
            stall_s: 120.0,
            pinned_share: 0.5,
            fallen_back_share: 0.4,
            losses_share: 0.4,
            break_in_m: 30.0,
            assault_zone_m: 200.0,
            shift_m: 80.0,
            reorganise_s: (300.0, 600.0),
            rally_radius_m: 60.0,
            attempts: 3,
            reserve_fires: true,
            reserve_to_stalled: false,
            flank_gain: 0.5,
            // grade D: two answers of the platoon's (`platoon::ANSWER_FIRE_S`, 60 s)
            fire_answer_s: 120.0,
            // N1's values, with their sources (data/eras/napoleonic/doctrine/british.toml
            // `close_order.culminate`): Oates, OR I/27/2 p. 393 "not 200 yards" (C); flank_n
            // 3 (D, more than a stray man); Clark via HERO 1988 p. C-2, 0.26 (B)
            withdraw_flank_m: 180.0,
            withdraw_flank_n: 3.0,
            withdraw_spent: 0.26,
        }
    }
}

/// Does `obs`'s leader hold a plan for his sub-units (an order to one of them in his belief)?
/// Only then does this layer run (it is inert in every scenario without a plan).
///
/// What he holds is his belief's orders and, for a man who has succeeded to the command, the
/// orders he heard given (`Individual::noted`): the plan passes with the command as far as the
/// successor knows it (docs/31 §9.1).
pub(crate) fn holds_plan(obs: &Observation, ind: &Individual) -> bool {
    let b = obs.billet;
    let part = |o: &Order| b.subordinates.iter().any(|s| s.0 == o.to) && !matches!(o.task, Task::Signal { .. } | Task::Word { .. });
    if !b.is_leader || b.subordinates.is_empty() {
        return false;
    }
    // I5's rule repaired (docs/31 §12.5, `I8_PLAN_HEARD`): what passes by hearing is an attack
    // plan (this layer is the attack's: its judge reads an objective, a rally and repulses). A
    // successor in a defence who heard only "defend" orders keeps the defence by the layers
    // below, as his platoons do.
    if on(&I8_PLAN_HEARD) && !on(&I5_PLAN_PASSES) {
        let attack = |o: &Order| matches!(o.task, Task::Assault { .. } | Task::SupportByFire { .. } | Task::Suppress { .. });
        let heard = known_orders(obs, ind);
        return obs.belief.orders.iter().any(part) || (heard.iter().any(part) && heard.iter().any(|o| part(o) && attack(o)));
    }
    known_orders(obs, ind).iter().any(part)
}

/// The plan passes with the command (I5's `I5_PLAN_PASSES`, or its repair `I8_PLAN_HEARD`).
pub(crate) fn plan_passes() -> bool { on(&I5_PLAN_PASSES) || on(&I8_PLAN_HEARD) }

/// The leader's orders and any orders overheard from a predecessor in the same headquarters.
fn known_orders(obs: &Observation, ind: &Individual) -> Vec<Order> {
    let mut v: Vec<Order> = Vec::new();
    let passes = plan_passes();
    let inherited = ind.noted.iter().filter(|o| {
        passes && successor(obs) && o.issuer != obs.me.id && obs.billet.unit_members.contains(&o.issuer)
    });
    let held = ind.held.iter().filter(|_| passes);
    for o in obs.belief.orders.iter().chain(held).chain(inherited) {
        if !v.iter().any(|x| x.id == o.id) {
            v.push(o.clone());
        }
    }
    v
}

/// Has `obs`'s man come to lead his unit by succession (he is not its first man, the leader it
/// was formed under)?
fn successor(obs: &Observation) -> bool { obs.billet.unit_members.first() != Some(&obs.me.id) }

/// Rally orders given at one time (within this of each other) are one break-off, s.
const RALLY_SAME_S: f64 = 60.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role { Base, Assault, Reserve }

/// A sub-unit as the commander holds it.
#[derive(Clone, Debug)]
struct Sub {
    unit: UnitId,
    role: Role,
    /// Its first task (the plan's `Now` order), if any.
    first: Option<Order>,
    /// Tasks held for it on order (the reserve's), oldest first.
    held: Vec<Order>,
    /// Its objective when it assaults (its first task's, else the main effort's).
    obj: V2,
    /// Committed (the reserve), and in the attack now (to be rallied if it fails).
    committed: bool,
    attacking: bool,
    /// Where its leader was last known to be (seen, or the place a report of his came from).
    at: Option<(V2, Time)>,
    /// His least distance to the objective in this attack, m.
    best: f64,
    /// Casualties it last reported (wounded + killed), and that count when this attack began.
    cas: u32,
    cas0: u32,
    /// Its fire when lifted (the plan's shift target, held for a flare or a time), and the
    /// time of a prearranged lift (docs/16 §2.3).
    lift: Option<Task>,
    lift_at: Option<Time>,
    /// The phase line on reaching which it signals the lift (an assault's).
    phase: Option<(V2, V2)>,
}

#[derive(Clone, Debug)]
struct Issue {
    unit: UnitId,
    order: Order,
    sent_to: Option<PersonId>,
    /// The runner who carries it, if one does.
    via: Option<PersonId>,
}

/// A sub-unit moving along a covered approach before its assault.
#[derive(Clone, Debug)]
struct Stage {
    unit: UnitId,
    waypoints: VecDeque<V2>,
    obj: V2,
    since: Time,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Opening,
    Attack,
    /// Rallying: since, most men seen gathered, and when that count last grew.
    Reorganise { since: Time, most: usize, most_at: Time },
    Hold,
    /// The attack given up and the company withdrawn (docs/31 §9.2).
    Withdrawn,
}

/// What he makes of one attack, kept from its start.
#[derive(Clone, Copy, Debug)]
struct Wave {
    since: Time,
    down0: usize,
    peak_forward: usize,
    best_front: f64,
    improved_at: Time,
    pinned_reports: u32,
    /// An attacking platoon has reported its assault going in (`Report::InPosition` from its
    /// leader on release): the attack is judged from then.
    gone_in: bool,
    shifted: bool,
    /// When and why the supporting fire was lifted in this attack.
    lifted: Option<(Time, &'static str)>,
    /// Men he reckons are in the attack: his men he believes up, times the share of his
    /// sub-units in it (he knows his company's strength, not each man's platoon).
    strength: f64,
    /// Attacking sub-units (bit k: `subs[k]`) whose leaders have reported "unable" in this
    /// attack (docs/31 §8).
    unable: u64,
    /// When he answered "every platoon unable" with more fire (docs/31 §9.2).
    fire_answer: Option<Time>,
}

/// What he sees of his company at one look.
#[derive(Clone, Copy, Debug, Default)]
struct Look {
    forward: usize,
    pinned: usize,
    down: usize,
    /// Least distance of a man of ours (up, recent) to the enemy (or the objective), m.
    front: f64,
    /// A man of ours on the enemy: the enemy there.
    break_in: Option<V2>,
    at_rally: usize,
    /// Men of the attack seen going back in this attack.
    back: usize,
    /// Platoons of the attack whose leader is known to have gone back, and the losses the
    /// platoons of the attack have reported since it began.
    subs_back: usize,
    reported_losses: u32,
}

/// The commander's layer (run by whoever leads the unit and holds the plan).
pub struct Commander {
    doc: Arc<DoctrineParams>,
    started: bool,
    subs: Vec<Sub>,
    obj: V2,
    rally: V2,
    home: V2,
    /// His command post during the attack: where his headquarters starts (the scenario puts it
    /// central to his platoons, so his runners' trips are short).
    post: V2,
    seq: u32,
    issues: Vec<Issue>,
    messengers_used: Vec<(PersonId, Time)>,
    staging: Vec<Stage>,
    phase: Phase,
    /// Attacks made (1 = the first).
    pub wave: u32,
    w: Wave,
    next_look: Time,
    /// Where he saw each of his men at the last look (to see who goes back).
    seen: Vec<(PersonId, V2)>,
    /// Men of the attack he has seen going back in this attack.
    going_back: Vec<PersonId>,
    /// Attack starts (time, attack number), for reports.
    pub attacks: Vec<(Time, u32)>,
    /// Lifts of the supporting fire (time, why) and attacks sent by a covered approach (time,
    /// objective), for reports.
    pub lifts: Vec<(Time, &'static str)>,
    pub flanks: Vec<(Time, V2)>,
    /// When he took the company's plan over from a fallen commander (docs/31 §9.1).
    pub took_over_at: Option<Time>,
    /// Withdrawals ordered (time, why), for reports.
    pub withdrawals: Vec<(Time, &'static str)>,
    /// Holding (docs/31 §12.2): since when, the sub-units that were attacking (bit k: `subs[k]`),
    /// the men he believed down and when that count last grew; renewals made after a hold.
    hold_since: Time,
    held: u64,
    hold_down: (usize, Time),
    pub renewals: Vec<Time>,
}

/// The enemy he believes nearest his own position: the seen contacts (not heard only) of the
/// last 10 minutes within 150 m of the nearest of them, their centre.
fn enemy_centre(obs: &Observation) -> Option<V2> {
    let t = obs.t;
    let seen: Vec<V2> = obs.belief.hostiles(obs.me.side).filter(|c| !c.heard_only && t - c.last_seen <= 600.0).map(|c| c.pos).collect();
    let near = seen.iter().copied().min_by(|a, b| a.dist(obs.me.pos).total_cmp(&b.dist(obs.me.pos)))?;
    let group: Vec<V2> = seen.into_iter().filter(|p| p.dist(near) <= 150.0).collect();
    let n = group.len() as f64;
    Some(group.into_iter().fold(V2::ZERO, |a, p| a + p) * (1.0 / n))
}

impl Commander {
    pub fn new(doc: Arc<DoctrineParams>) -> Commander {
        Commander {
            doc,
            started: false,
            subs: Vec::new(),
            obj: V2::ZERO,
            rally: V2::ZERO,
            home: V2::ZERO,
            post: V2::ZERO,
            seq: 0,
            issues: Vec::new(),
            messengers_used: Vec::new(),
            staging: Vec::new(),
            phase: Phase::Opening,
            wave: 0,
            w: Wave { since: 0.0, down0: 0, peak_forward: 0, best_front: f64::INFINITY, improved_at: 0.0, pinned_reports: 0, gone_in: false, shifted: false, lifted: None, strength: 0.0, unable: 0, fire_answer: None },
            next_look: 0.0,
            seen: Vec::new(),
            going_back: Vec::new(),
            attacks: Vec::new(),
            lifts: Vec::new(),
            flanks: Vec::new(),
            took_over_at: None,
            withdrawals: Vec::new(),
            hold_since: 0.0,
            held: 0,
            hold_down: (0, 0.0),
            renewals: Vec::new(),
        }
    }

    fn cd(&self) -> CompanyDoctrine { self.doc.company.clone().unwrap_or_default() }

    /// Acts the kernel refused: an order not delivered goes again; a refused runner is not
    /// called again for a while.
    pub(crate) fn on_refused(&mut self, obs: &Observation) {
        for (act, _why) in &obs.me.refused {
            let Act::Say { channel, content, .. } = act else { continue };
            if let Channel::Runner { messenger } = channel {
                self.messengers_used.retain(|m| m.0 != *messenger);
                self.messengers_used.push((*messenger, obs.t));
            }
            if let Content::Order(o) = content {
                for i in self.issues.iter_mut().filter(|i| i.order.id == o.id) {
                    i.sent_to = None;
                }
            }
        }
    }

    fn new_order(&mut self, obs: &Observation, to: UnitId, task: Task) -> Order {
        self.seq += 1;
        Order { id: ((obs.me.id.0 as u64) << 32) | (1 << 31) | self.seq as u64, issuer: obs.me.id, to, task, trigger: Trigger::Now, fire_at_will: true, issued_at: obs.t }
    }

    fn order(&mut self, obs: &Observation, unit: UnitId, task: Task) {
        let o = self.new_order(obs, unit, task);
        // a new order to a unit makes the older ones void (a refused one is not sent again)
        self.issues.retain(|i| i.unit != unit);
        self.issues.push(Issue { unit, order: o, sent_to: None, via: None });
    }

    fn leader_of(obs: &Observation, u: UnitId) -> Option<PersonId> { obs.billet.subordinates.iter().find(|s| s.0 == u).and_then(|s| s.1) }

    /// Read the plan from his belief (once, when he first runs).
    fn start(&mut self, obs: &Observation, sit: &Sit, known: &[Order]) {
        self.started = true;
        self.home = obs.me.pos;
        self.post = obs.me.pos;
        let me_unit = obs.billet.unit;
        let took_over = successor(obs) && plan_passes();
        // A successor who never heard the mission takes the objective his platoons were last
        // sent against, else the enemy he believes nearest his men (docs/31 §9.1).
        let heard_obj = || known.iter().filter(|o| obs.billet.subordinates.iter().any(|s| s.0 == o.to)).filter_map(|o| if let Task::Assault { obj } = o.task { Some((o.issued_at, obj)) } else { None }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1);
        self.obj = sit.order.as_ref().and_then(|o| task_point(&o.task)).or_else(|| took_over.then(heard_obj).flatten()).or_else(|| took_over.then(|| enemy_centre(obs)).flatten()).unwrap_or(obs.me.pos);
        self.rally = known
            .iter()
            .filter(|o| o.to == me_unit && o.trigger == Trigger::OnCode(ON_ORDER))
            .find_map(|o| if let Task::Rally { at } = o.task { Some(at) } else { None })
            // a successor: the rally point he heard given to the platoons
            .or_else(|| known.iter().filter(|o| took_over && o.to != me_unit).filter_map(|o| if let Task::Rally { at } = o.task { Some((o.issued_at, at)) } else { None }).max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1))
            .unwrap_or(obs.me.pos);
        for &(u, _) in &obs.billet.subordinates {
            let mine: Vec<&Order> = known.iter().filter(|o| o.to == u).collect();
            if mine.is_empty() {
                continue;
            }
            let signal = |o: &&&Order| matches!(o.task, Task::Signal { .. });
            let latest = |f: &dyn Fn(&Task) -> bool| mine.iter().filter(|o| o.trigger == Trigger::Now && !signal(o) && f(&o.task)).max_by(|a, b| a.issued_at.total_cmp(&b.issued_at).then(a.id.cmp(&b.id))).map(|o| (*o).clone());
            // (a successor's latest known orders may be a rally or a hold: its task in the
            // attack is the last assault or fire task he knows it was given)
            let first = if took_over { latest(&|t| matches!(t, Task::Assault { .. } | Task::SupportByFire { .. } | Task::Suppress { .. })).or_else(|| latest(&|_| true)) } else { latest(&|_| true) };
            let mut held: Vec<Order> = mine.iter().filter(|o| o.trigger == Trigger::OnCode(ON_ORDER)).map(|o| (*o).clone()).collect();
            held.sort_by_key(|o| o.id);
            // the lift held for a flare or a time, and the phase line of an assault (§2.3)
            let lifts: Vec<&&Order> = mine.iter().filter(|o| !signal(o) && !matches!(o.trigger, Trigger::Now | Trigger::OnCode(ON_ORDER))).collect();
            let lift = lifts.first().map(|o| o.task.clone());
            let lift_at = lifts.iter().find_map(|o| if let Trigger::AtTime(at) = o.trigger { Some(at) } else { None });
            let phase = mine.iter().filter(signal).find_map(|o| if let Trigger::OnLine { a, b, .. } = o.trigger { Some((a, b)) } else { None });
            let role = if !held.is_empty() {
                Role::Reserve
            } else if matches!(first.as_ref().map(|o| &o.task), Some(Task::SupportByFire { .. } | Task::Suppress { .. })) {
                Role::Base
            } else {
                Role::Assault
            };
            let obj = match first.as_ref().map(|o| &o.task) {
                Some(Task::Assault { obj }) => *obj,
                _ => held.iter().rev().find_map(|o| if let Task::Assault { obj } = o.task { Some(obj) } else { None }).unwrap_or(self.obj),
            };
            self.subs.push(Sub { unit: u, role, first, held, obj, committed: false, attacking: role == Role::Assault, at: None, best: f64::INFINITY, cas: 0, cas0: 0, lift, lift_at, phase });
        }
        if took_over {
            self.take_over(obs, known);
        }
    }

    /// A successor goes on from the phase he knows the attack reached (docs/31 §9.1): the last
    /// orders he knows the attacking platoons were given say it. A rally: the company is
    /// reorganising since then, and each break-off he knows of was an attack spent; a hold: he
    /// holds; else the attack is going on, judged from now. Orders he knows were given are not
    /// given again (the opening is skipped).
    fn take_over(&mut self, obs: &Observation, known: &[Order]) {
        let mut rallies: Vec<Time> = known.iter().filter(|o| matches!(o.task, Task::Rally { .. }) && self.subs.iter().any(|s| s.unit == o.to)).map(|o| o.issued_at).collect();
        rallies.sort_by(f64::total_cmp);
        let mut breaks: Vec<Time> = Vec::new();
        for r in rallies {
            if breaks.last().is_none_or(|&l| r - l > RALLY_SAME_S) {
                breaks.push(r);
            }
        }
        let last_of = |u: UnitId| known.iter().filter(|o| o.to == u && o.trigger == Trigger::Now && !matches!(o.task, Task::Signal { .. } | Task::Word { .. })).max_by(|a, b| a.issued_at.total_cmp(&b.issued_at).then(a.id.cmp(&b.id))).map(|o| o.task.clone());
        let lasts: Vec<Option<Task>> = self.subs.iter().filter(|s| s.attacking).map(|s| last_of(s.unit)).collect();
        let rallying = lasts.iter().any(|t| matches!(t, Some(Task::Rally { .. })));
        let holding = !lasts.is_empty() && lasts.iter().all(|t| matches!(t, Some(Task::Defend { .. })));
        self.wave = breaks.len() as u32;
        if holding {
            for (k, s) in self.subs.iter_mut().enumerate() {
                if s.attacking && k < 64 {
                    self.held |= 1 << k;
                }
                s.attacking = false;
            }
            self.phase = Phase::Hold;
            self.hold_since = obs.t;
        } else if rallying {
            let since = breaks.last().copied().unwrap_or(obs.t).min(obs.t);
            self.phase = Phase::Reorganise { since, most: 0, most_at: obs.t };
        } else {
            self.phase = Phase::Attack;
            self.begin_wave(obs, 0);
            self.w.gone_in = true;
        }
        self.took_over_at = Some(obs.t);
    }

    pub(crate) fn step(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan) {
        let t = obs.t;
        if !self.started {
            let known = known_orders(obs, ind);
            self.start(obs, sit, &known);
        }
        let cd = self.cd();
        if self.phase == Phase::Opening {
            self.opening(obs);
        }
        // reports from the platoon leaders
        for r in ind.reports_in.clone() {
            // a runner back with an order he could not deliver: it goes again
            if crate::messenger::undelivered(&r.report) {
                for i in self.issues.iter_mut().filter(|i| i.via == Some(r.from)) {
                    i.sent_to = None;
                    i.via = None;
                }
                self.messengers_used.retain(|m| m.0 != r.from);
                self.messengers_used.push((r.from, obs.t));
                continue;
            }
            let Some(k) = self.subs.iter().position(|s| Self::leader_of(obs, s.unit) == Some(r.from)) else { continue };
            // Receiving a report need not refresh the sender's last known position.
            if let Some(mark) = obs.belief.friend(r.from) {
                if self.subs[k].at.is_none_or(|(_, t)| mark.at > t) {
                    self.subs[k].at = Some((mark.pos, mark.at));
                }
            }
            match r.report {
                Report::Casualties { wounded, killed } => self.subs[k].cas = self.subs[k].cas.max(wounded + killed),
                Report::Pinned if self.subs[k].attacking => self.w.pinned_reports += 1,
                // a platoon stopped: every one of its assault squads checked (`platoon::on_unable`)
                Report::Unable(_) if self.subs[k].attacking && self.phase == Phase::Attack => {
                    self.w.pinned_reports += 1;
                    if k < 64 {
                        self.w.unable |= 1 << k;
                    }
                }
                // the first attacking platoon's assault going in: the attack is judged from now
                // (H.Dv. 300 and FM 7-10, 1944: the attack is launched from the line of
                // departure; the time a platoon took to reach its attack position is not time
                // the attack has stalled)
                Report::InPosition if self.subs[k].attacking && self.phase == Phase::Attack && !self.w.gone_in => {
                    self.w.gone_in = true;
                    self.w.since = obs.t;
                    self.w.improved_at = obs.t;
                    self.w.best_front = f64::INFINITY;
                }
                Report::Complete if self.subs[k].attacking && self.phase == Phase::Attack => {
                    // a platoon on its objective: the reserve follows up the success
                    let obj = self.subs[k].obj;
                    if let Some(r) = self.free_reserve() {
                        self.commit(obs, r, Some(obj));
                    }
                }
                _ => {}
            }
        }
        // succession below: give the order again to the new leader
        for i in self.issues.iter_mut() {
            if let (Some(sent), Some(now)) = (i.sent_to, Self::leader_of(obs, i.unit)) {
                if sent != now {
                    i.sent_to = None;
                }
            }
        }
        self.check_staging(obs);
        if t >= self.next_look {
            self.next_look = t + cd.update_s;
            let look = self.look(obs, &cd);
            self.judge(obs, &cd, &look, &ind.codes);
        }
        let mut walk_to = None;
        if can_say(obs) {
            if let Some((act, why)) = self.next_send(obs, sit, &mut walk_to) {
                plan.say(act);
                plan.note(42, why);
            }
        }
        match walk_to {
            Some(p) => plan.go(p, Pace::Quick, 45, "company commander: going to a platoon leader to give the order"),
            None => self.place_self(obs, sit, ind, plan),
        }
    }

    /// The first tasks not given at the briefing, and covering fire for a reserve without one.
    fn opening(&mut self, obs: &Observation) {
        let cd = self.cd();
        for k in 0..self.subs.len() {
            match self.subs[k].first.clone() {
                // given before the start (at the orders group): held by the platoon leader
                Some(o) if o.issued_at < 0.0 => {}
                Some(o) => {
                    let u = self.subs[k].unit;
                    self.issues.push(Issue { unit: u, order: o, sent_to: None, via: None });
                }
                None if self.subs[k].role == Role::Reserve && cd.reserve_fires => self.cover(obs, k),
                None => {}
            }
        }
        self.phase = Phase::Attack;
        self.begin_wave(obs, 0);
    }

    /// Covering fire for a sub-unit held back: from the nearest place near it that sees the
    /// objective (the platoon leader's terrain survey, rb-doctrine `ground`).
    fn cover(&mut self, obs: &Observation, k: usize) {
        let u = self.subs[k].unit;
        let from = Self::leader_of(obs, u).and_then(|l| obs.belief.friend(l)).map_or(obs.me.pos, |f| f.pos);
        let ground = Ground::survey(obs.map, self.obj, &[from, obs.me.pos], 150.0);
        if let Some((pos, _)) = ground.support_position(from, from) {
            let obj = self.obj;
            self.order(obs, u, Task::SupportByFire { pos, target: obj });
        }
    }

    /// His men he believes up, and the share of that a sub-unit makes.
    fn up_share(&self, obs: &Observation) -> f64 {
        let up = obs.belief.friends.iter().filter(|f| !matches!(f.status, FriendStatus::Down | FriendStatus::Wounded)).count() as f64;
        up / self.subs.len().max(1) as f64
    }

    fn begin_wave(&mut self, obs: &Observation, down: usize) {
        self.wave += 1;
        self.attacks.push((obs.t, self.wave));
        let strength = self.up_share(obs) * self.subs.iter().filter(|s| s.attacking).count() as f64;
        self.w = Wave { since: obs.t, down0: down, peak_forward: 0, best_front: f64::INFINITY, improved_at: obs.t, pinned_reports: 0, gone_in: false, shifted: false, lifted: None, strength: 0.0, unable: 0, fire_answer: None };
        self.going_back.clear();
        self.w.strength = strength;
        for s in self.subs.iter_mut() {
            s.best = f64::INFINITY;
            s.cas0 = s.cas;
        }
    }

    fn free_reserve(&self) -> Option<usize> { self.subs.iter().position(|s| s.role == Role::Reserve && !s.committed) }

    /// The enemy he believes holds the objective: contacts seen (not only heard), placed within
    /// `ENEMY_ERR_M`, at the objective (within `assault_zone_m` of it), in the last 5 min. A
    /// shot heard from somewhere is not the enemy line.
    fn enemy_line(&self, obs: &Observation, cd: &CompanyDoctrine) -> Vec<V2> {
        let t = obs.t;
        obs.belief.hostiles(obs.me.side).filter(|c| t - c.last_seen <= 300.0 && !c.heard_only && c.err_m <= ENEMY_ERR_M && c.pos.dist(self.obj) <= cd.assault_zone_m).map(|c| c.pos).collect()
    }

    fn look(&mut self, obs: &Observation, cd: &CompanyDoctrine) -> Look {
        let t = obs.t;
        let hostiles = self.enemy_line(obs, cd);
        let mut l = Look { front: f64::INFINITY, ..Default::default() };
        let mut seen = Vec::new();
        for f in &obs.belief.friends {
            if matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) {
                l.down += 1;
                continue;
            }
            if t - f.at > 60.0 {
                continue;
            }
            // a man of the attack seen going back since the last look (seen this step)
            if t - f.at <= cd.update_s {
                let was = self.seen.iter().find(|s| s.0 == f.who).map(|s| s.1);
                if let Some(was) = was {
                    let back = f.pos.dist(self.obj) - was.dist(self.obj);
                    if back >= BACK_M && was.dist(self.obj) <= cd.assault_zone_m + 100.0 && !self.going_back.contains(&f.who) {
                        self.going_back.push(f.who);
                    }
                }
                seen.push((f.who, f.pos));
            }
            if f.pos.dist(self.rally) <= cd.rally_radius_m {
                l.at_rally += 1;
            }
            let near = hostiles.iter().copied().min_by(|a, b| a.dist(f.pos).total_cmp(&b.dist(f.pos)));
            let d_enemy = near.map_or(f.pos.dist(self.obj), |h| h.dist(f.pos));
            if f.pos.dist(self.obj) <= cd.assault_zone_m || d_enemy <= cd.assault_zone_m {
                l.forward += 1;
                if f.status == FriendStatus::Pinned {
                    l.pinned += 1;
                }
            }
            if d_enemy < l.front {
                l.front = d_enemy;
            }
            if d_enemy <= cd.break_in_m && l.break_in.is_none() {
                l.break_in = Some(near.unwrap_or(self.obj));
            }
        }
        self.seen = seen;
        l.back = self.going_back.len();
        // the platoon leaders: where he last knew them, and their reported losses
        for k in 0..self.subs.len() {
            if let Some(f) = Self::leader_of(obs, self.subs[k].unit).and_then(|ld| obs.belief.friend(ld)) {
                if self.subs[k].at.is_none_or(|a| f.at > a.1) {
                    self.subs[k].at = Some((f.pos, f.at));
                }
            }
            let s = &mut self.subs[k];
            if !s.attacking {
                continue;
            }
            l.reported_losses += s.cas.saturating_sub(s.cas0);
            let Some((p, _)) = s.at.filter(|a| t - a.1 <= LEADER_FRESH_S) else { continue };
            let d = p.dist(self.obj);
            s.best = s.best.min(d);
            let d_enemy = hostiles.iter().map(|h| h.dist(p)).fold(d, f64::min);
            l.front = l.front.min(d_enemy);
            if d_enemy <= cd.break_in_m && l.break_in.is_none() {
                l.break_in = Some(hostiles.iter().copied().min_by(|a, b| a.dist(p).total_cmp(&b.dist(p))).unwrap_or(self.obj));
            }
            if d >= s.best + LEADER_BACK_M {
                l.subs_back += 1;
            }
        }
        l
    }

    fn judge(&mut self, obs: &Observation, cd: &CompanyDoctrine, l: &Look, codes: &[(u8, Time)]) {
        let t = obs.t;
        match self.phase {
            Phase::Opening | Phase::Withdrawn => {}
            Phase::Hold => {
                if !self.withdraw_if(obs, cd, l) && on(&I8_RENEW) {
                    self.renew_after_hold(obs, cd, l);
                }
            }
            Phase::Attack => {
                if self.withdraw_if(obs, cd, l) {
                    return;
                }
                if l.front < self.w.best_front - 10.0 {
                    self.w.best_front = l.front;
                    self.w.improved_at = t;
                }
                self.w.peak_forward = self.w.peak_forward.max(l.forward);
                if !self.w.shifted {
                    if let Some(why) = self.lift_due(obs, cd, l, codes) {
                        self.w.shifted = true;
                        self.w.lifted = Some((t, why));
                        self.lifts.push((t, why));
                        self.shift_base(obs, cd);
                    }
                }
                // an attack going in by a covered approach is judged from when it goes in
                if !self.staging.is_empty() {
                    self.w.since = t;
                    self.w.improved_at = t;
                    return;
                }
                if t - self.w.since < cd.first_look_s {
                    return;
                }
                let peak = self.w.peak_forward as f64;
                let strength = self.w.strength.max(peak).max(1.0);
                let losses = l.down.saturating_sub(self.w.down0) as f64;
                let still = t - self.w.improved_at >= cd.stall_s;
                // pinned down (seen, or reported by a platoon leader), the attack stalls sooner
                let pinned = l.pinned as f64 >= cd.pinned_share * l.forward as f64 || self.w.pinned_reports > 0;
                // Until an attacking platoon reports its assault going in (or for as long as an
                // attack is given before it is overdue), the platoons are still getting to their
                // attack positions: no ground gained then is not a stall. At Lanzerath (real
                // ground) the commander judged the attack stalled and pulled the company back at
                // 295 s, 55 s after the first assault went in, for want of ground gained while
                // the platoons moved sideways to their attack positions (seed 1, docs/31 §7).
                let going_in = !self.w.gone_in && t - self.w.since < cd.first_look_s + 2.0 * cd.stall_s;
                if going_in {
                    self.w.improved_at = t;
                }
                let stalled = !going_in && l.forward > 0 && (still || (pinned && t - self.w.improved_at >= 0.5 * cd.stall_s));
                let n_att = self.subs.iter().filter(|s| s.attacking).count();
                let fell_back = l.back as f64 >= cd.fallen_back_share * strength
                    || (peak >= (0.25 * strength).max(4.0) && l.forward as f64 <= cd.fallen_back_share * peak)
                    || (n_att > 0 && 2 * l.subs_back >= n_att);
                let bled = losses.max(l.reported_losses as f64) >= cd.losses_share * strength;
                // a man of ours on the enemy: the reserve goes in there
                if let (Some(r), Some(p)) = (self.free_reserve(), l.break_in) {
                    self.commit(obs, r, Some(p));
                    return;
                }
                if stalled && !fell_back && !bled && cd.reserve_to_stalled {
                    if let Some(r) = self.free_reserve() {
                        self.commit(obs, r, None);
                        return;
                    }
                }
                // He seldom sees his platoons once they are out in front (and their reports come
                // late, by runner): the enemy still firing from the objective, and no word that it
                // has fallen, tells him the attack has not got in. After a stall time the reserve
                // goes in; after twice that, the company is pulled back to reorganise.
                let enemy_holds = obs.belief.hostiles(obs.me.side).any(|c| t - c.last_seen <= 120.0 && c.pos.dist(self.obj) <= cd.assault_zone_m);
                let age = t - self.w.since - cd.first_look_s;
                if enemy_holds && age >= cd.stall_s && !fell_back && !bled && cd.reserve_to_stalled {
                    if let Some(r) = self.free_reserve() {
                        self.commit(obs, r, None);
                        return;
                    }
                }
                let overdue = !going_in && (enemy_holds || peak == 0.0) && age >= 2.0 * cd.stall_s;
                // Every attacking platoon has said it cannot get on: the attack has stopped, and
                // he does not wait out the stall clock to say so (docs/31 §8; H.Dv. 300: a
                // failed attack is renewed only after reorganising and fresh fire preparation).
                let all_unable = n_att > 0 && self.subs.iter().enumerate().filter(|(_, s)| s.attacking).all(|(k, _)| k < 64 && self.w.unable & (1 << k) != 0);
                // Every platoon unable: first more fire on what holds them (FM 7-10, 1944: the
                // company commander supports the attack with the fire of his weapons and asks
                // for more from above; H.Dv. 300: a stalled attack is helped forward by fire,
                // renewed only after fresh fire preparation; grade C), given its time to work;
                // only then is the attack broken off (docs/31 §9.2).
                if on(&I5_FIRE_ANSWER) && all_unable && !fell_back && !bled && self.w.fire_answer.is_none() {
                    self.w.fire_answer = Some(t);
                    self.fire_on_holders(obs, cd);
                    return;
                }
                let answer_due = self.w.fire_answer.is_none_or(|a| t - a >= cd.fire_answer_s);
                if fell_back || bled || overdue || (all_unable && answer_due) || (stalled && answer_due && t - self.w.improved_at >= 2.0 * cd.stall_s) {
                    self.reorganise(obs);
                }
            }
            Phase::Reorganise { since, most, most_at } => {
                if self.withdraw_if(obs, cd, l) {
                    return;
                }
                let (most, most_at) = if l.at_rally > most { (l.at_rally, t) } else { (most, most_at) };
                self.phase = Phase::Reorganise { since, most, most_at };
                let age = t - since;
                let ready = (age >= cd.reorganise_s.0 && t - most_at >= 60.0) || age >= cd.reorganise_s.1;
                if ready {
                    if self.wave < cd.attempts {
                        self.renew(obs, l, cd);
                    } else {
                        self.hold(obs);
                    }
                }
            }
        }
    }

    /// The triggers of a withdrawal (docs/42 §6; N1's, docs/41 §6): an enemy seen on the flank
    /// or behind his men, or the losses he has seen after a repulse. Repeated repulse ends in a
    /// hold (`attempts`), not a withdrawal: the company holds what it has and reports. True if
    /// he ordered it.
    fn withdraw_if(&mut self, obs: &Observation, cd: &CompanyDoctrine, l: &Look) -> bool {
        if !on(&I5_WITHDRAW) || cd.withdraw_flank_n <= 0.0 || self.subs.is_empty() {
            return false;
        }
        let t = obs.t;
        let ours: Vec<V2> = obs.belief.friends.iter().filter(|f| t - f.at <= 60.0 && !matches!(f.status, FriendStatus::Down | FriendStatus::Wounded)).map(|f| f.pos).collect();
        if ours.is_empty() {
            return false;
        }
        let cen = ours.iter().fold(V2::ZERO, |a, p| a + *p) * (1.0 / ours.len() as f64);
        let fwd = (self.obj - self.rally).norm();
        let flank = obs.belief.hostiles(obs.me.side).filter(|e| !e.down && !e.heard_only && t - e.last_seen <= 10.0 && e.pos.dist(cen) <= cd.withdraw_flank_m && (e.pos - cen).dot(fwd) <= 0.0).count();
        let repulsed = self.wave >= 2 || matches!(self.phase, Phase::Reorganise { .. } | Phase::Hold);
        // the losses he has seen: his men he believes down or wounded, of all he knows of
        let known = obs.belief.friends.iter().filter(|f| f.who != obs.me.id).count().max(1);
        let spent = repulsed && l.down as f64 >= cd.withdraw_spent * known as f64;
        if flank as f64 >= cd.withdraw_flank_n || spent {
            let to = self.home;
            for k in 0..self.subs.len() {
                let u = self.subs[k].unit;
                self.order(obs, u, Task::Withdraw { to });
                self.subs[k].attacking = false;
            }
            self.staging.clear();
            self.phase = Phase::Withdrawn;
            self.withdrawals.push((t, if spent { "spent after a repulse" } else { "enemy on the flank or behind" }));
            return true;
        }
        false
    }

    /// More fire on what holds the checked platoons: the base of fire and a reserve not
    /// committed shift onto the enemy he believes nearest those platoons' leaders.
    fn fire_on_holders(&mut self, obs: &Observation, cd: &CompanyDoctrine) {
        let t = obs.t;
        let line = self.enemy_line(obs, cd);
        let near: Vec<V2> = obs.belief.hostiles(obs.me.side).filter(|c| !c.heard_only && t - c.last_seen <= 300.0).map(|c| c.pos).collect();
        let pool = if line.is_empty() { near } else { line };
        let leaders: Vec<V2> = self.subs.iter().filter(|s| s.attacking).filter_map(|s| s.at.map(|a| a.0)).collect();
        let Some(at) = pool.iter().copied().min_by(|a, b| {
            let da = leaders.iter().map(|l| l.dist(*a)).fold(f64::INFINITY, f64::min);
            let db = leaders.iter().map(|l| l.dist(*b)).fold(f64::INFINITY, f64::min);
            da.total_cmp(&db)
        }) else { return };
        for k in 0..self.subs.len() {
            let sub = &self.subs[k];
            let firing = sub.role == Role::Base || (sub.role == Role::Reserve && !sub.committed);
            let Some(Task::SupportByFire { pos, .. }) = sub.first.as_ref().map(|o| o.task.clone()).filter(|_| firing) else { continue };
            let u = sub.unit;
            self.order(obs, u, Task::SupportByFire { pos, target: at });
        }
    }

    /// Commit the reserve: at `at` (a break-in, a platoon's objective taken), else by its
    /// covered approach (the plan's, or one found on the map) onto its objective, else straight
    /// at the point of main effort.
    fn commit(&mut self, obs: &Observation, k: usize, at: Option<V2>) {
        let u = self.subs[k].unit;
        self.subs[k].committed = true;
        self.subs[k].attacking = true;
        // the reserve is given its time before the attack is judged again
        self.w.since = obs.t;
        self.w.improved_at = obs.t;
        self.w.strength += self.up_share(obs);
        if let Some(p) = at {
            self.subs[k].obj = p;
            self.order(obs, u, Task::Assault { obj: p });
            return;
        }
        let obj = self.subs[k].obj;
        let mut wps: VecDeque<V2> = self.subs[k].held.iter().filter_map(|o| if let Task::Move { to, .. } = o.task { Some(to) } else { None }).collect();
        let mut obj = obj;
        if wps.is_empty() {
            let from = Self::leader_of(obs, u).and_then(|l| obs.belief.friend(l)).map_or(obs.me.pos, |f| f.pos);
            if let Some((route, to)) = self.covered_approach(obs, from, obj) {
                wps = route.into_iter().collect();
                obj = to;
                self.subs[k].obj = to;
                self.flanks.push((obs.t, to));
            }
        }
        self.send_by(obs, u, wps, obj);
    }

    /// Send a sub-unit to assault `obj`, by the waypoints of a covered approach first if any.
    fn send_by(&mut self, obs: &Observation, u: UnitId, mut wps: VecDeque<V2>, obj: V2) {
        match wps.pop_front() {
            Some(first) => {
                self.order(obs, u, Task::Move { to: first, formation: Formation::Column, pace: Pace::Quick });
                self.staging.retain(|s| s.unit != u);
                self.staging.push(Stage { unit: u, waypoints: wps, obj, since: obs.t });
            }
            None => self.order(obs, u, Task::Assault { obj }),
        }
    }

    /// A covered approach from `from` (woods, folds, hedges on the map he carries, seen from
    /// the enemy as he believes him placed): onto `obj`, or onto either end of the enemy line he
    /// believes at it (a flank). Taken if it is seen at most `flank_gain` as much as the straight
    /// approach onto the same point; the least seen of those. The waypoints and the point.
    fn covered_approach(&self, obs: &Observation, from: V2, obj: V2) -> Option<(Vec<V2>, V2)> {
        let cd = self.cd();
        let mut targets = vec![obj];
        let line = self.enemy_line(obs, &cd);
        if !line.is_empty() {
            let across = (obj - from).norm().perp();
            let key = |p: &V2| (*p - obj).dot(across);
            let lo = line.iter().copied().min_by(|a, b| key(a).total_cmp(&key(b)));
            let hi = line.iter().copied().max_by(|a, b| key(a).total_cmp(&key(b)));
            for e in [lo, hi].into_iter().flatten() {
                if e.dist(obj) >= 40.0 && !targets.iter().any(|t| t.dist(e) < 20.0) {
                    targets.push(e);
                }
            }
        }
        let mut best: Option<(f64, Vec<V2>, V2)> = None;
        for to in targets {
            let ground = Ground::survey(obs.map, to, &[from, obs.me.pos], 250.0);
            let route = ground.assault_route(from, to, 60.0);
            if route.is_empty() {
                continue;
            }
            let cost = |pts: &[V2]| pts.windows(2).map(|w| ground.exposure(w[0], w[1])).sum::<f64>();
            let mut path = vec![from];
            path.extend(route.iter().copied());
            path.push(to);
            let straight = cost(&[from, to]).max(1.0);
            let ratio = cost(&path) / straight;
            if ratio <= cd.flank_gain && best.as_ref().is_none_or(|b| ratio < b.0) {
                best = Some((ratio, route, to));
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// Sub-units on a covered approach: on to the next point once the leader is believed there
    /// (or after 5 min), then the assault.
    fn check_staging(&mut self, obs: &Observation) {
        let t = obs.t;
        let mut i = 0;
        while i < self.staging.len() {
            let u = self.staging[i].unit;
            let to = self.issues.iter().rev().find(|x| x.unit == u).and_then(|x| if let Task::Move { to, .. } = x.order.task { Some(to) } else { None });
            let lp = Self::leader_of(obs, u).and_then(|l| obs.belief.friend(l)).map(|f| f.pos);
            let there = matches!((to, lp), (Some(to), Some(lp)) if lp.dist(to) <= 20.0);
            if there || t - self.staging[i].since >= 300.0 {
                self.staging[i].since = t;
                match self.staging[i].waypoints.pop_front() {
                    Some(w) => self.order(obs, u, Task::Move { to: w, formation: Formation::Column, pace: Pace::Quick }),
                    None => {
                        let st = self.staging.remove(i);
                        self.order(obs, u, Task::Assault { obj: st.obj });
                        continue;
                    }
                }
            }
            i += 1;
        }
    }

    /// Is the supporting fire to be lifted now (docs/16 §2.3)? On the flare of an assaulting
    /// platoon (seen since this attack began), on his knowing one of them on its phase line, at
    /// the prearranged time (the first attack's), or on seeing his men close on the enemy.
    fn lift_due(&self, obs: &Observation, cd: &CompanyDoctrine, l: &Look, codes: &[(u8, Time)]) -> Option<&'static str> {
        let t = obs.t;
        if let Some(c) = obs.billet.signals.flare_code(Command::ShiftFire) {
            if codes.iter().any(|&(k, at)| k == c && at >= self.w.since) {
                return Some("flare");
            }
        }
        let on_line = self.subs.iter().any(|s| {
            s.attacking && matches!((s.phase, s.at), (Some((a, b)), Some((p, at))) if t - at <= LEADER_FRESH_S && at >= self.w.since && Trigger::past_line(a, b, p))
        });
        if on_line {
            return Some("phase line");
        }
        if self.wave == 1 && self.subs.iter().any(|s| s.lift_at.is_some_and(|at| t >= at)) {
            return Some("time");
        }
        (l.front <= cd.shift_m).then_some("front close")
    }

    /// Lift the supporting fire off our men: the base of fire and the reserve's covering fire
    /// onto the plan's shift target, else onto the enemy farthest from our men if any is far
    /// enough, else into depth (100 m beyond the target).
    fn shift_base(&mut self, obs: &Observation, cd: &CompanyDoctrine) {
        let t = obs.t;
        let ours: Vec<V2> = obs.belief.friends.iter().filter(|f| t - f.at <= 60.0 && !matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) && f.pos.dist(self.obj) <= cd.assault_zone_m).map(|f| f.pos).collect();
        let clear = |p: V2| ours.iter().map(|q| q.dist(p)).fold(f64::INFINITY, f64::min);
        let far = self.enemy_line(obs, cd).into_iter().max_by(|a, b| clear(*a).total_cmp(&clear(*b))).filter(|p| clear(*p) >= cd.shift_m);
        for k in 0..self.subs.len() {
            let sub = &self.subs[k];
            let firing = sub.role == Role::Base || (sub.role == Role::Reserve && !sub.committed);
            let Some(Task::SupportByFire { pos, target }) = sub.first.as_ref().map(|o| o.task.clone()).filter(|_| firing) else { continue };
            let to = match (&sub.lift, far) {
                (Some(Task::SupportByFire { target: s, .. }), _) => *s,
                (_, Some(f)) => f,
                _ => target + (target - pos).norm() * 100.0,
            };
            let u = sub.unit;
            self.order(obs, u, Task::SupportByFire { pos, target: to });
        }
    }

    /// Break off: every sub-unit in the attack rallies at the rally point.
    fn reorganise(&mut self, obs: &Observation) {
        let at = self.rally;
        self.staging.clear();
        for k in 0..self.subs.len() {
            if self.subs[k].attacking {
                let u = self.subs[k].unit;
                self.order(obs, u, Task::Rally { at });
            }
        }
        self.phase = Phase::Reorganise { since: obs.t, most: 0, most_at: obs.t };
    }

    /// The renewed attack: the rallied sub-units assault again (each on its objective), the base
    /// of fire back on the objective; on the last attempt the reserve goes in with them.
    fn renew(&mut self, obs: &Observation, l: &Look, cd: &CompanyDoctrine) {
        // The frontal attack has failed: a covered approach on the map he carries (a flank,
        // through woods, folds, along hedges) for the renewed attack if there is one. He
        // reckons it from the rally point, where the platoons are.
        let flank = self.covered_approach(obs, self.rally, self.obj);
        if let Some((_, to)) = &flank {
            self.flanks.push((obs.t, *to));
        }
        for k in 0..self.subs.len() {
            let u = self.subs[k].unit;
            if self.subs[k].attacking {
                match &flank {
                    Some((route, to)) => {
                        self.subs[k].obj = *to;
                        self.send_by(obs, u, route.iter().copied().collect(), *to);
                    }
                    None => {
                        let obj = self.subs[k].obj;
                        self.order(obs, u, Task::Assault { obj });
                    }
                }
            } else if self.subs[k].role == Role::Base || (self.subs[k].role == Role::Reserve && !self.subs[k].committed && self.w.shifted) {
                // the supporting fire back on the objective (if lifted)
                if let Some(o) = self.subs[k].first.clone().filter(|o| matches!(o.task, Task::SupportByFire { .. })) {
                    self.order(obs, u, o.task.clone());
                }
            }
        }
        if self.wave + 1 >= cd.attempts {
            if let Some(r) = self.free_reserve() {
                self.commit(obs, r, None);
            }
        }
        self.phase = Phase::Attack;
        self.begin_wave(obs, l.down);
    }

    /// The attack renewed after a hold (docs/31 §12.2; docs/42 §32). Holding what he has after
    /// his repulses, the commander goes on "at the first change in the situation" (FM 7-10,
    /// 1942 par. 108g, 1944 par. 116g: the stopped platoon holds, digs in and waits for it; A),
    /// by his belief: fresh means (a reserve not committed: committed "without hesitation" once
    /// the attack can no longer advance, on a flank where the map gives one: FM 7-20, 1944, par.
    /// 143, A; `renew` takes the covered approach), or the fire from the objective has died (no
    /// enemy within `assault_zone_m` of it seen or heard firing, and none of his men newly seen
    /// hit, for `RENEW_QUIET_S`: grade C for the trigger, D for the time). Never before the time a
    /// renewed attack takes to reorganise (`reorganise_s`, the most of it: H.Dv. 300, renewed
    /// only after reorganising and fresh fire preparation). One attack each time (it holds again if repulsed, its reserve
    /// goes in with it); the end is the withdrawal's (losses seen after a repulse, an enemy on
    /// the flank: `withdraw_if`), not a count.
    fn renew_after_hold(&mut self, obs: &Observation, cd: &CompanyDoctrine, l: &Look) {
        let t = obs.t;
        if l.down > self.hold_down.0 {
            self.hold_down = (l.down, t);
        }
        if self.held == 0 || t - self.hold_since < cd.reorganise_s.1 {
            return;
        }
        let firing = obs.belief.hostiles(obs.me.side).any(|c| !c.down && c.pos.dist(self.obj) <= cd.assault_zone_m && t - c.last_fired < RENEW_QUIET_S);
        let quiet = !firing && t - self.hold_down.1 >= RENEW_QUIET_S;
        let fresh = self.free_reserve().is_some();
        if !(quiet || fresh) {
            return;
        }
        for k in 0..self.subs.len().min(64) {
            if self.held & (1 << k) != 0 {
                self.subs[k].attacking = true;
            }
        }
        self.held = 0;
        self.renewals.push(t);
        // one attack: repulsed, it holds again (and the reserve goes in with it)
        self.wave = self.wave.max(cd.attempts.saturating_sub(1));
        self.renew(obs, l, cd);
    }

    /// No more attacks: the rallied sub-units hold at the rally point facing the enemy.
    fn hold(&mut self, obs: &Observation) {
        let facing = bearing(self.rally, self.obj);
        self.hold_since = obs.t;
        for k in 0..self.subs.len() {
            if self.subs[k].attacking {
                if k < 64 {
                    self.held |= 1 << k;
                }
                let u = self.subs[k].unit;
                let at = self.rally;
                self.order(obs, u, Task::Defend { pos: at, facing });
                self.subs[k].attacking = false;
            }
        }
        self.phase = Phase::Hold;
    }

    fn free_messenger(&self, obs: &Observation) -> Option<PersonId> {
        let t = obs.t;
        obs.billet
            .member_roles
            .iter()
            .filter(|(m, r)| *m != obs.me.id && r.traits().messenger)
            .map(|(m, _)| *m)
            .filter(|&m| !self.messengers_used.iter().any(|u| u.0 == m && t - u.1 < 90.0))
            .filter(|&m| obs.belief.friend(m).is_none_or(|f| f.status == FriendStatus::Ok && f.pos.dist(obs.me.pos) <= 40.0))
            .min_by_key(|m| self.messengers_used.iter().filter(|u| u.0 == *m).count())
    }

    /// One utterance: an order to a platoon leader by voice if he is within reach, else by a
    /// runner, else he goes to him.
    fn next_send(&mut self, obs: &Observation, sit: &Sit, walk_to: &mut Option<V2>) -> Option<(Act, &'static str)> {
        for idx in 0..self.issues.len() {
            if self.issues[idx].sent_to.is_some() {
                continue;
            }
            let Some(leader) = Self::leader_of(obs, self.issues[idx].unit) else { continue };
            let lp = sit.friend_pos(obs, leader);
            let (ch, why) = if let Some(ch) = lp.and_then(|p| voice_for(obs.me.pos.dist(p), sit.reach)) {
                (ch, "company commander: giving an order by voice")
            } else if let Some(m) = self.free_messenger(obs) {
                self.messengers_used.push((m, obs.t));
                self.issues[idx].via = Some(m);
                (Channel::Runner { messenger: m }, "company commander: sending an order by runner")
            } else {
                if walk_to.is_none() {
                    *walk_to = lp.filter(|p| p.dist(obs.me.pos) <= WALK_TO_M);
                }
                continue;
            };
            self.issues[idx].sent_to = Some(leader);
            return Some((Act::Say { channel: ch, to: Addressee::Person(leader), content: Content::Order(self.issues[idx].order.clone()) }, why));
        }
        None
    }

    /// Where he stands: at his command post while the attack goes on, at the rally point while
    /// the company reorganises or holds.
    fn place_self(&self, obs: &Observation, sit: &Sit, ind: &Individual, plan: &mut Plan) {
        let me = obs.me;
        let spot = match self.phase {
            Phase::Reorganise { .. } | Phase::Hold => self.rally,
            Phase::Withdrawn => self.home,
            _ => self.post,
        };
        let spot = obs.map.clamp(spot);
        if me.pos.dist(spot) > 10.0 && !ind.hold_adjustment(obs, sit, spot) {
            plan.go(spot, if sit.under_fire { Pace::Rush } else { Pace::Quick }, 35, "company commander: going where he can lead the fight");
        } else {
            plan.stay(30, match self.phase {
                Phase::Reorganise { .. } => "company commander: reorganising at the rally point",
                Phase::Hold => "company commander: holding what he has",
                _ => "company commander: watching the attack",
            });
            if sit.fire_recent || sit.hostile_near_m < 600.0 {
                plan.set_posture(30, Posture::Prone);
            }
            plan.watch = Some(Some((bearing(me.pos, self.obj), 0.8)));
        }
    }
}
