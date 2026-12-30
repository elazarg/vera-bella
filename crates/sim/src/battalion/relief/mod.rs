//! A battalion duty watch on the ordinary battle clock. The officer acts
//! only on screened, delivered requests and the commitments of the desk.
//! The observer log also describes events the officer cannot yet know.
mod duties;
mod medical;
mod relay;
mod transport;

use crate::{scenario::ScenarioConfig, Sim};
use duties::duty;
use rb_core::c2::{Addressee, Channel, Content, Order, Received, Report, Task, Trigger};
use rb_core::control::Act;
use rb_core::person::Busy;
use rb_core::{MsgId, PersonId, Side, UnitId, World, V2};
use rb_data::scenario::ReliefDef;
use std::collections::VecDeque;

pub const VARIANTS: [&str; 3] = ["relief_left", "relief_right", "relief_wait"];
pub const KEEP_SCOUT: &str = "relief_keep_scout";

/// The option to withhold the escort is independent of post priority.
pub fn validate_choices(spec: Option<&ReliefDef>, cfg: &ScenarioConfig) -> Result<(), &'static str> {
    if cfg.variant(KEEP_SCOUT) && !spec.is_some_and(|s| s.relay.is_some()) {
        return Err("relief_keep_scout requires a battalion watch with a reserve escort");
    }
    if spec.is_some() && VARIANTS.iter().filter(|v| cfg.variant(v)).count() > 1 {
        return Err("choose only one relief decision");
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Policy {
    Oldest,
    Left,
    Right,
    Wait,
}
impl Policy {
    pub fn name(self) -> &'static str {
        match self {
            Self::Oldest => "auto",
            Self::Left => "left",
            Self::Right => "right",
            Self::Wait => "wait",
        }
    }
    fn from_config(cfg: &ScenarioConfig) -> Self {
        match VARIANTS.map(|v| cfg.variant(v)) {
            [true, false, false] => Self::Left,
            [false, true, false] => Self::Right,
            [false, false, true] => Self::Wait,
            _ => Self::Oldest,
        }
    }
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub struct Slip {
    pub id: u32,
    pub post: usize,
    pub at: f64,
    pub rounds: u32,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Record {
    pub t: f64,
    pub kind: &'static str,
    pub actor: PersonId,
    pub other: Option<PersonId>,
    pub slip: Option<Slip>,
    pub rounds: u32,
    pub text: String,
}

/// A copyable decision input. No route progress, actual post strength,
/// pending messages or knowledge of the next shift goes into this book.
#[derive(Clone, Debug, PartialEq)]
pub struct Desk {
    pub officer: PersonId,
    pub queue: VecDeque<Slip>,
    pub outstanding: Option<Slip>,
    pub stock: u32,
}

impl Desk {
    /// Both drivers select among the same dated entries. Only the watch
    /// can apply a choice, at the scheduled decision time.
    pub fn choose(&self, who: PersonId, policy: Policy) -> Result<Option<Slip>, &'static str> {
        if who != self.officer {
            return Err("No longer on watch");
        }
        if policy == Policy::Wait {
            return Ok(None);
        }
        if self.outstanding.is_some() {
            return Err("Carrier still committed");
        }
        if self.stock == 0 {
            return Err("Stores exhausted");
        }
        let Some(slip) = self.queue.iter().find(|s| match policy {
            Policy::Oldest => true,
            Policy::Left => s.post == 0,
            Policy::Right => s.post == 1,
            Policy::Wait => false,
        }) else {
            return Err("No accepted request for that post");
        };
        Ok(Some(*slip))
    }
}

struct Post {
    leader: PersonId,
    runner: PersonId,
    at: V2,
    facing: f64,
    basic: u32,
    sent: Option<(MsgId, Slip)>,
    open: Option<Slip>,
    empty: bool,
    issued: Option<(Slip, f64)>,
}

impl Post {
    fn rendezvous(&self) -> V2 {
        self.at - V2::from_angle(self.facing) * 1.4
    }
}

struct Reserve {
    unit: UnitId,
    order: Option<(u64, Slip, V2)>,
    joined: Vec<PersonId>,
}

#[derive(Clone, Copy)]
enum Paper {
    Ammunition(Slip),
    Litter,
}

pub struct Watch {
    pub spec: ReliefDef,
    pub policy: Policy,
    pub keep_scout: bool,
    pub roles: Vec<(PersonId, &'static str, String)>,
    pub events: Vec<Record>,
    pub desk: Desk,
    pub initial_stock: u32,
    incoming: PersonId,
    clerk: PersonId,
    stores: PersonId,
    carrier: PersonId,
    home: V2,
    posts: [Post; 2],
    reserve: Reserve,
    aid: Option<medical::Detail>,
    relay: Option<relay::Detail>,
    screening: VecDeque<(f64, Paper)>,
    next_request: u32,
    decided: bool,
    dispatch_after: f64,
    job: Option<transport::Job>,
}

fn present(w: &World, id: PersonId) -> bool {
    let p = w.person(id);
    p.can_act() && !p.is_casualty() && !p.nerve.state.routed() && p.nerve.readiness.acting(w.t)
}
fn free(w: &World, id: PersonId) -> bool {
    present(w, id) && matches!(w.person(id).busy, Busy::Free)
}
fn together(w: &World, a: PersonId, b: PersonId) -> bool {
    present(w, a) && present(w, b) && w.person(a).pos.dist_le(w.person(b).pos, 2.5)
}
fn rounds(w: &World, id: PersonId) -> u32 {
    w.person(id).kit.weapon.as_ref().map_or(0, |k| k.spare + k.loaded)
}
fn spare(w: &World, id: PersonId) -> u32 {
    w.person(id).kit.weapon.as_ref().map_or(0, |k| k.spare)
}

pub(crate) fn setup(sim: &mut Sim, spec: ReliefDef, cfg: &ScenarioConfig) {
    let side = Side(spec.side);
    let hq = sim
        .w
        .units
        .iter()
        .find(|u| {
            u.side == side
                && u.name == spec.headquarters
                && u.echelon == rb_core::org::Echelon::Battalion
                && u.parent.is_none()
        })
        .expect("checked headquarters");
    let [officer, incoming, clerk, stores, carrier] = spec.staff.map(|k| hq.members[k]);
    let posts = spec.posts.map(|(i, sub, j)| {
        let child = sim.w.unit(hq.children[i]);
        let u = sub.map_or(child, |k| sim.w.unit(child.children[k]));
        let leader = u.members[0];
        let p = sim.w.person(leader);
        Post {
            leader,
            runner: u.members[j],
            at: p.pos,
            facing: p.facing,
            basic: rounds(&sim.w, leader),
            sent: None,
            open: None,
            empty: false,
            issued: None,
        }
    });
    let reserve = hq.children[spec.reserve];
    let mut roles = vec![];
    let mut label = |id, role| roles.push((id, role, sim.w.unit(sim.w.person(id).unit).name.clone()));
    for (id, role) in [
        (officer, "Duty officer"),
        (incoming, "Relief officer"),
        (clerk, "Signals clerk"),
        (stores, if spec.relay.is_some() { "Quartermaster" } else { "Stores keeper" }),
        (carrier, "Carrier"),
    ] {
        label(id, role);
    }
    for p in &posts {
        label(p.leader, "Post leader");
        label(p.runner, "Post runner");
    }
    let detail = sim.w.unit(reserve).members.clone();
    for (i, &id) in detail.iter().enumerate() {
        let role = if i == 0 {
            "Reserve leader"
        } else if spec.relay.is_some_and(|(slot, _)| slot == i) {
            "Reserve escort"
        } else {
            "Reserve rifleman"
        };
        label(id, role);
    }

    // These are staff appointments. Only the carrier and keeper need
    // matching ammunition slots. The shots stay with the fighting troops.
    for id in [officer, incoming, clerk, posts[0].runner, posts[1].runner] {
        crate::drills::care::unarm(sim, id);
    }
    duty(sim, officer, "Holding the duty book", None);
    duty(sim, incoming, "Waiting to take the watch", None);
    duty(sim, clerk, "Listening for post reports", None);
    duty(sim, stores, "Guarding the ammunition stock", None);
    duty(sim, carrier, "Ready for a load", None);
    for p in &posts {
        sim.controllers[p.runner.0 as usize] = Box::new(duties::Runner {
            signals: sim.w.person(clerk).pos,
            home: sim.w.person(p.runner).pos,
            task: "On call at the post",
        });
    }
    for (i, &id) in detail.iter().enumerate() {
        duties::reserve(sim, id, i);
    }

    let stock = spare(&sim.w, stores);
    let mut watch = Watch {
        spec,
        policy: Policy::from_config(cfg),
        keep_scout: cfg.variant(KEEP_SCOUT),
        roles,
        events: vec![],
        initial_stock: stock,
        desk: Desk { officer, queue: VecDeque::new(), outstanding: None, stock },
        incoming,
        clerk,
        stores,
        carrier,
        home: (sim.w.person(stores).pos + sim.w.person(clerk).pos) * 0.5,
        posts,
        reserve: Reserve { unit: reserve, order: None, joined: vec![] },
        aid: None,
        relay: spec.relay.map(|(slot, at)| relay::Detail::new(detail[slot], at)),
        screening: VecDeque::new(),
        next_request: 1,
        decided: false,
        dispatch_after: spec.decision_s as f64,
        job: None,
    };
    watch.record(0.0, "watch", officer, Some(clerk), None, stock, "Duty book opened");
    if let Some((_, at)) = spec.aid {
        watch.attach_aid(sim, at);
    }
    watch.check_posts(sim);
    sim.relief = Some(Box::new(watch));
}

impl Watch {
    fn record(
        &mut self,
        t: f64,
        kind: &'static str,
        actor: PersonId,
        other: Option<PersonId>,
        slip: Option<Slip>,
        rounds: u32,
        text: impl Into<String>,
    ) {
        self.events.push(Record { t, kind, actor, other, slip, rounds, text: text.into() });
    }

    /// The kernel calls this only for an actual delivery. If the runner
    /// falls or the report reaches a different person the desk learns nothing.
    pub(crate) fn receive(&mut self, to: PersonId, r: &Received) {
        if to != self.clerk {
            return;
        }
        let next = self.screening.back().map_or(r.at, |(t, _)| t.max(r.at));
        if self.receive_aid(r) {
            self.screening.push_back((next + 2.0, Paper::Litter));
            return;
        }
        if !matches!(r.understood, Content::Report(Report::Ammo { .. })) {
            return;
        }
        for p in &mut self.posts {
            let Some((id, slip)) = p.sent else { continue };
            if id != r.msg.id || p.leader != r.msg.sender {
                continue;
            }
            p.sent = None;
            let runner = p.runner;
            self.screening.push_back((next + 2.0, Paper::Ammunition(slip)));
            self.record(
                r.at,
                "received",
                to,
                Some(runner),
                Some(slip),
                slip.rounds,
                "Signals received the runner’s report",
            );
            break;
        }
    }

    fn check_posts(&mut self, sim: &mut Sim) {
        let t = sim.w.t;
        for i in 0..2 {
            let (leader, runner) = (self.posts[i].leader, self.posts[i].runner);
            let n = rounds(&sim.w, leader);
            if self.posts[i].sent.is_some() && !present(&sim.w, runner) {
                let (_, slip) = self.posts[i].sent.take().unwrap();
                self.record(t, "request_lost", runner, None, Some(slip), 0, "Runner lost before delivery");
            }
            if !present(&sim.w, leader) {
                continue;
            }
            if let Some((slip, _)) =
                self.posts[i].issued.filter(|(_, when)| sim.w.person(leader).last_shot_t >= *when)
            {
                self.posts[i].issued = None;
                self.record(t, "resumed", leader, None, Some(slip), n, "Firing resumed after delivery");
            }
            if n == 0 && !self.posts[i].empty {
                self.posts[i].empty = true;
                self.record(t, "empty", leader, None, self.posts[i].open, 0, "Post leader out of rounds");
            }
            // The leader can count only their own rounds. The runner
            // and issuer must both be present and free for the briefing.
            if n > self.spec.call_rounds
                || self.posts[i].open.is_some()
                || !free(&sim.w, leader)
                || !free(&sim.w, runner)
                || !together(&sim.w, leader, runner)
            {
                continue;
            }
            let fraction = n as f64 / self.posts[i].basic.max(1) as f64;
            sim.apply(
                leader,
                Act::Say {
                    channel: Channel::Runner { messenger: runner },
                    to: Addressee::Person(self.clerk),
                    content: Content::Report(Report::Ammo { fraction }),
                },
            );
            let Some((msg, _)) = &sim.w.person(runner).carrying else { continue };
            let slip = Slip { id: self.next_request, post: i, at: t, rounds: n };
            self.next_request += 1;
            self.posts[i].sent = Some((msg.id, slip));
            self.posts[i].open = Some(slip);
            self.record(t, "request", leader, Some(runner), Some(slip), n, "Ammunition requested");
            self.record(
                t,
                "runner",
                runner,
                Some(self.clerk),
                Some(slip),
                n,
                "Carrying the request to signals",
            );
        }
    }

    fn pass_book(&mut self, sim: &mut Sim) {
        let t = sim.w.t;
        let old = self.desk.officer;
        if old == self.incoming
            || t < self.spec.relief_s as f64
            || !together(&sim.w, old, self.incoming)
            || !free(&sim.w, old)
            || !free(&sim.w, self.incoming)
        {
            return;
        }
        let unit = sim.w.person(old).unit;
        sim.w.unit_mut(unit).members.swap(0, 1);
        self.desk.officer = self.incoming;
        duty(sim, old, "Relieved of the watch", None);
        duty(sim, self.incoming, "Holding the duty book", None);
        self.record(
            t,
            "handover",
            self.incoming,
            Some(old),
            None,
            self.desk.stock,
            format!("Took the watch with {} requests in the book", self.desk.queue.len()),
        );
    }

    pub(crate) fn step(&mut self, sim: &mut Sim) {
        let t = sim.w.t;
        self.check_posts(sim);
        self.pass_book(sim);
        if matches!(self.screening.front(),Some((ready,Paper::Litter)) if t+1e-9 >= *ready)
            && matches!(sim.w.person(self.desk.officer).busy, Busy::Speaking { .. })
        {
            self.aid_wait(t);
        }
        if self.screening.front().is_some_and(|(ready, _)| t + 1e-9 >= *ready)
            && together(&sim.w, self.clerk, self.desk.officer)
            && free(&sim.w, self.clerk)
            && free(&sim.w, self.desk.officer)
        {
            match self.screening.pop_front().unwrap().1 {
                Paper::Ammunition(slip) => {
                    self.desk.queue.push_back(slip);
                    self.record(
                        t,
                        "accepted",
                        self.desk.officer,
                        Some(self.clerk),
                        Some(slip),
                        slip.rounds,
                        "Entered in the duty book",
                    );
                }
                Paper::Litter => self.authorize_aid(sim),
            }
        }
        self.advance_load(sim);
        if let Some(mut relay) = self.relay.take() {
            relay.check_return(self, sim);
            self.relay = Some(relay);
        }
        self.dispatch(sim);
        self.check_reserve(sim);
        if let Some(mut aid) = self.aid.take() {
            aid.step(self, sim);
            self.aid = Some(aid);
        }
    }
}
