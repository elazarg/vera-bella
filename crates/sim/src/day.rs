//! One unarmed field-post shift, from the clerk's counter to signed delivery.
//! The kernel owns movement, physiology and speech. The counter owns custody.
//! Public decisions depend only on the clerk's journal. See docs/research/day.
use crate::post::{Allocation, Conditions, Shift};
use crate::{scenario, Sim};
use rb_core::c2::{Addressee, Channel, Content, Reception};
use rb_core::control::{Act, Controller, Observation};
use rb_core::person::Pace;
use rb_core::terrain::Terrain;
use rb_core::{PersonId, Rng, V2};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub const MIN: u32 = 600; // ticks since 08:00
pub const CLOSE: u32 = 480 * MIN;
pub const DESK: PersonId = PersonId(0);
pub const COURIERS: [PersonId; 2] = [PersonId(1), PersonId(2)];
pub const DISTANCES: [u32; 3] = [1800, 800, 1350];
pub const HAND_BACK: u32 = 200;
pub const TAKE: u32 = 201;
pub const HOLD: u32 = 0;
const ACK: u8 = 64;
const RETURN: u8 = 128;
const OFFICE: V2 = V2 { x: 2200., y: 2200. };
fn rack(c: usize) -> V2 {
    OFFICE + V2::new(if c == 0 { -1.5 } else { 1.5 }, 0.)
}
fn stop(site: usize) -> V2 {
    OFFICE + [V2::new(-1., 0.), V2::new(0., 1.), V2::new(1., 0.)][site] * DISTANCES[site] as f64
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    Oldest,
    Deadline,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ticket {
    pub id: usize,
    pub site: usize,
    pub kg: u32,
    pub opened: u32,
    pub due: u32,
    pub bird: Option<usize>,
    pub courier: Option<usize>,
    pub issued: Option<u32>,
    pub ack: Option<u32>,
    pub reported: Option<u32>,
}

/// All information shown at the desk, including the journal the relief inherits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Desk {
    pub tickets: Vec<Ticket>,
    pub tick: u32,
    pub human: bool,
    until: u32,
}

impl Desk {
    pub fn free(&self, c: usize) -> bool {
        c < 2
            && !self
                .tickets
                .iter()
                .any(|t| t.courier == Some(c) && t.reported.is_none())
    }
    pub fn ready(&self) -> bool {
        self.tick < CLOSE
            && self.tick >= self.until
            && (self.free(0) || self.free(1))
            && self.tickets.iter().any(|t| t.courier.is_none())
    }
    pub fn suggest(&self, policy: Policy) -> Option<u32> {
        if !self.ready() {
            return None;
        }
        let c = usize::from(!self.free(0));
        let t = self
            .tickets
            .iter()
            .filter(|t| t.courier.is_none())
            .min_by_key(|t| {
                (
                    if policy == Policy::Deadline {
                        t.due
                    } else {
                        t.opened
                    },
                    t.id,
                )
            })?;
        Some(assign(t.id, c))
    }
}

/// Positive choices select one visible ticket and courier. Zero waits five minutes.
pub fn assign(ticket: usize, c: usize) -> u32 {
    (ticket * 2 + c + 1) as u32
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    pub tick: u32,
    pub seat: PersonId,
    pub code: u32,
}

/// The post office's custody register, available only after closing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    pub called: Option<u32>,
    pub pickup: Option<u32>,
    pub reached: Option<u32>,
    pub started: Option<u32>,
    pub signed: Option<u32>,
    pub returned: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    pub metres: f64,
    pub work_kj: f64,
    pub fatigue: f64,
    pub endurance: f64,
    pub bag: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Review {
    pub legs: Vec<Trace>,
    pub people: [Walk; 3],
    pub tape: Vec<Input>,
    pub on_time: usize,
    pub late: usize,
    pub unsigned: usize,
    pub unconfirmed: usize,
    pub waiting_ticks: u32,
}

struct Bag {
    ticket: Ticket,
    work: u32,
}
fn incoming(seed: u64) -> Vec<Bag> {
    let mut bags = Vec::new();
    let mut insert = |minute: u32, site: usize, kg: u32, due: u32, bird: Option<usize>| {
        if minute >= 480 {
            return;
        }
        let ticket = Ticket {
            id: 0,
            site,
            kg,
            opened: minute * MIN,
            due: (minute + due).min(480) * MIN,
            bird,
            courier: None,
            issued: None,
            ack: None,
            reported: None,
        };
        let mut r = Rng::stream(
            seed,
            &[
                0x5349474e,
                minute as u64,
                site as u64,
                bird.unwrap_or(0) as u64,
            ],
        );
        bags.push(Bag {
            ticket,
            work: (3 + r.below(9) as u32) * MIN,
        });
    };
    for m in [0, 96, 192, 288, 390] {
        for s in 0..3 {
            insert(m, s, [8, 17, 22][s], [62, 27, 37][s], None);
        }
    }
    insert(464, 1, 6, 16, None);
    // Stop the other service at transcription. Its hypothetical postman is
    // replaced here by the couriers in this world.
    let mail = Shift::new(seed, Conditions::Ordinary).play(|_, _| Allocation::Even);
    for (site, delivery) in mail.first.into_iter().enumerate() {
        if let Some(d) = delivery {
            insert(d.copied - 480, site, 1, [33, 22, 28][site], Some(d.bird));
        }
    }
    bags.sort_by_key(|b| b.ticket.opened);
    for (i, b) in bags.iter_mut().enumerate() {
        b.ticket.id = i;
    }
    bags
}

// Private mailbox of a single employee. Spoken numbers identify call tickets.
// Pickup and return use different ranges so an echo can never release a bag.
#[derive(Default)]
struct Port {
    say: VecDeque<(PersonId, u8)>,
    heard: Vec<(PersonId, u8)>,
    walk: Option<V2>,
}
type Mailbox = Arc<Mutex<Port>>;
struct Employee {
    port: Mailbox,
    role: &'static str,
}
impl Controller for Employee {
    fn kind(&self) -> &'static str {
        self.role
    }
    fn step(&mut self, o: &Observation) -> Vec<Act> {
        let mut port = self.port.lock().unwrap();
        for r in o.inbox {
            if r.msg.to == Addressee::Person(o.me.id) && r.quality == Reception::Clear {
                if let Content::Code(n) = r.understood {
                    port.heard.push((r.msg.sender, n));
                }
            }
        }
        let mut acts = vec![];
        if o.me.speaking_until.is_none() {
            if let Some((who, n)) = port.say.pop_front() {
                acts.push(Act::Say {
                    channel: Channel::Voice { shout: false },
                    to: Addressee::Person(who),
                    content: Content::Code(n),
                });
            }
        }
        if o.me.moving_to.is_none() {
            if let Some(to) = port.walk.take() {
                acts.push(Act::Move {
                    to,
                    pace: Pace::Walk,
                });
            }
        }
        acts
    }
}

fn staff(seed: u64) -> (Sim, [Mailbox; 3]) {
    // Borrow the existing three-person relay roster, including its two child
    // teams. The office has its own locations, instructions and carried loads.
    let sc = scenario::find("relay2").expect("relay roster");
    let cfg = scenario::ScenarioConfig {
        seed,
        ..Default::default()
    };
    let mut w = (sc.build)(&cfg, &Terrain::flat(4400., 4400., 50.));
    let ports: [Mailbox; 3] = Default::default();
    let mut controllers = Vec::new();
    for (i, role) in ["Day office", "West round", "East round"]
        .into_iter()
        .enumerate()
    {
        let p = &mut w.persons[i];
        p.pos = if i == 0 { OFFICE } else { rack(i - 1) };
        let unit = p.unit;
        w.unit_mut(unit).orders.clear();
        w.unit_mut(unit).name = role.into();
        controllers.push(Box::new(Employee {
            port: ports[i].clone(),
            role,
        }) as Box<dyn Controller>);
    }
    let mut sim = Sim::new(w, crate::default_models(), controllers);
    for who in [DESK, COURIERS[0], COURIERS[1]] {
        crate::drills::care::unarm(&mut sim, who);
        let kit = &mut sim.w.person_mut(who).kit;
        kit.carried_kg = 0.;
        kit.load.equipment_kg = 0.;
        kit.load.role_kg = 0.;
    }
    // Preserve the two independent walking routes used to time this
    // exercise, even with a roster borrowed from a combat pack.
    sim.separate_walking_routes();
    sim.policy.enabled = false;
    sim.rates.enabled = false;
    (sim, ports)
}

pub struct Day {
    sim: Sim,
    ports: [Mailbox; 3],
    desk: Desk,
    bags: Vec<Bag>,
    legs: Vec<Trace>,
    active: [Option<usize>; 2],
    metres: [f64; 3],
    policy: Policy,
    tape: Vec<Input>,
}

impl Day {
    pub fn new(seed: u64, policy: Policy) -> Self {
        let (sim, ports) = staff(seed);
        let bags = incoming(seed);
        let mut s = Self {
            sim,
            ports,
            desk: Desk::default(),
            legs: vec![Trace::default(); bags.len()],
            bags,
            active: [None; 2],
            metres: [0.; 3],
            policy,
            tape: vec![],
        };
        s.change_owner(true);
        s.open_mail();
        s
    }
    pub fn seed(&self) -> u64 {
        self.sim.w.seed
    }
    pub fn policy(&self) -> Policy {
        self.policy
    }
    pub fn desk(&self) -> &Desk {
        &self.desk
    }
    fn open_mail(&mut self) {
        while let Some(b) = self.bags.get(self.desk.tickets.len()) {
            if b.ticket.opened > self.desk.tick {
                break;
            }
            self.desk.tickets.push(b.ticket.clone());
        }
    }
    fn change_owner(&mut self, human: bool) {
        self.desk.human = human;
        // Transfer the very same mailbox. In-flight calls and the employee's
        // journal survive. The incoming driver has no observer history.
        let driver = Box::new(Employee {
            port: self.ports[0].clone(),
            role: if human { "clerk" } else { "relief" },
        });
        if human {
            self.sim.seat(DESK, driver);
        } else {
            self.sim.controllers[0] = driver;
            self.sim.seats.retain(|&id| id != DESK);
        }
    }
    pub fn input(&mut self, i: Input) -> Result<(), &'static str> {
        if i.seat != DESK {
            return Err("Only the clerk can issue a dispatch");
        }
        if i.tick != self.desk.tick {
            return Err("That clock reading has expired");
        }
        if i.tick >= CLOSE {
            return Err("The office is closed");
        }
        match i.code {
            TAKE if !self.desk.human => self.change_owner(true),
            HAND_BACK if self.desk.human => self.change_owner(false),
            TAKE | HAND_BACK => return Err("Already in control"),
            _ if !self.desk.human => return Err("Take the desk first"),
            code => self.decide(code)?,
        }
        self.tape.push(i);
        Ok(())
    }
    fn decide(&mut self, code: u32) -> Result<(), &'static str> {
        if !self.desk.ready() {
            return Err("No decision due");
        }
        if code == HOLD {
            self.desk.until = self.desk.tick + 5 * MIN;
            return Ok(());
        }
        let (id, c) = ((code - 1) as usize / 2, (code - 1) as usize % 2);
        if !self.desk.free(c) {
            return Err("Waiting for that courier's report");
        }
        let Some(t) = self
            .desk
            .tickets
            .get_mut(id)
            .filter(|t| t.courier.is_none())
        else {
            return Err("Choose an open ticket");
        };
        t.courier = Some(c);
        t.issued = Some(self.desk.tick);
        self.ports[0]
            .lock()
            .unwrap()
            .say
            .push_back((COURIERS[c], id as u8));
        self.desk.until = self.desk.tick + 20;
        Ok(())
    }

    /// Run at most this many ordinary kernel ticks. Stop before any human
    /// decision. A zero budget is a pure read, including at an AI decision.
    pub fn advance(&mut self, budget: u32) -> u32 {
        let end = self.desk.tick.saturating_add(budget).min(CLOSE);
        while self.desk.tick < end {
            if self.desk.ready() {
                if self.desk.human {
                    break;
                }
                self.decide(self.desk.suggest(self.policy).unwrap())
                    .unwrap();
            }
            let before = COURIERS.map(|id| self.sim.w.person(id).pos);
            self.sim.step();
            self.desk.tick = self.sim.w.tick as u32;
            self.open_mail();
            // The port is populated only on observation ticks.
            if (self.sim.w.tick - 1) % self.sim.periods.perceive == 0 {
                self.receipts();
            }
            for (c, id) in COURIERS.into_iter().enumerate() {
                self.metres[c + 1] += self.sim.w.person(id).pos.dist(before[c]);
            }
            self.process();
            // Record actual voice onset separately from the submitted choice.
            // At most one ticket can be outstanding per courier. This audit
            // never feeds the clerk's next decision.
            for event in self.sim.w.log.events.drain(..) {
                if let rb_core::events::Event::MsgSent {
                    sender: DESK,
                    to: Addressee::Person(who),
                    t,
                    ..
                } = event
                {
                    if let Some(ticket) = self.desk.tickets.iter().find(|ticket| {
                        ticket.reported.is_none()
                            && ticket.courier.is_some_and(|c| COURIERS[c] == who)
                    }) {
                        self.legs[ticket.id].called = Some((t / self.sim.w.dt).round() as u32);
                    }
                }
            }
        }
        self.desk.tick
    }

    fn receipts(&mut self) {
        let now = self.desk.tick;
        for (sender, code) in self.ports[0].lock().unwrap().heard.drain(..) {
            let Some(c) = COURIERS.iter().position(|&x| x == sender) else {
                continue;
            };
            let Some(t) = self.desk.tickets.get_mut((code % ACK) as usize) else {
                continue;
            };
            if t.courier != Some(c) {
                continue;
            }
            if code >= RETURN {
                t.reported.get_or_insert(now);
            } else if code >= ACK {
                t.ack.get_or_insert(now);
            }
        }
        for (c, who) in COURIERS.into_iter().enumerate() {
            let mut port = self.ports[c + 1].lock().unwrap();
            let calls = std::mem::take(&mut port.heard);
            for (sender, code) in calls {
                let id = code as usize;
                let Some(t) = self.desk.tickets.get(id) else {
                    continue;
                };
                let p = self.sim.w.person_mut(who);
                if sender != DESK
                    || t.courier != Some(c)
                    || self.active[c].is_some()
                    || self.legs[id].pickup.is_some()
                    || !p.pos.dist_le(rack(c), 0.5)
                {
                    continue;
                }
                self.active[c] = Some(id);
                self.legs[id].pickup = Some(now);
                p.kit.carried_kg += t.kg as f64;
                port.walk = Some(stop(t.site));
                port.say.push_back((DESK, ACK + code));
            }
        }
    }

    fn process(&mut self) {
        let now = self.desk.tick;
        // Arrival and release use actual stopped positions, including on the
        // last tick. A station has one stamp. Service is FIFO, then ticket id.
        for (c, who) in COURIERS.into_iter().enumerate() {
            let Some(id) = self.active[c] else { continue };
            let t = &self.bags[id].ticket;
            let leg = &mut self.legs[id];
            let p = self.sim.w.person(who);
            if p.move_to.is_some() || !p.can_act() {
                continue;
            }
            if leg.signed.is_some() && p.pos.dist_le(rack(c), 0.5) {
                leg.returned = Some(now);
                self.active[c] = None;
                self.ports[c + 1]
                    .lock()
                    .unwrap()
                    .say
                    .push_back((DESK, RETURN + id as u8));
            } else if p.pos.dist_le(stop(t.site), 0.5) {
                leg.reached.get_or_insert(now);
                if leg.signed.is_none()
                    && leg.started.is_some_and(|s| now >= s + self.bags[id].work)
                {
                    leg.signed = Some(now);
                    self.sim.w.person_mut(who).kit.carried_kg -= t.kg as f64;
                    self.ports[c + 1].lock().unwrap().walk = Some(rack(c));
                }
            }
        }
        for id in self.active.into_iter().flatten() {
            let leg = &self.legs[id];
            let Some(at) = leg.reached else { continue };
            if leg.started.is_some() {
                continue;
            }
            let earlier = self.active.into_iter().flatten().any(|j| {
                self.bags[j].ticket.site == self.bags[id].ticket.site
                    && self.legs[j].signed.is_none()
                    && self.legs[j]
                        .reached
                        .is_some_and(|other| (other, j) < (at, id))
            });
            if !earlier {
                self.legs[id].started = Some(now);
            }
        }
    }
    pub fn review(&self) -> Option<Review> {
        if self.desk.tick != CLOSE {
            return None;
        }
        let mut r = Review {
            legs: self.legs.clone(),
            tape: self.tape.clone(),
            people: std::array::from_fn(|i| {
                let ph = &self.sim.w.persons[i].physio;
                Walk {
                    metres: self.metres[i],
                    work_kj: ph.energy_kj,
                    fatigue: ph.fatigue,
                    endurance: ph.endurance,
                    bag: if i == 0 {
                        None
                    } else {
                        self.active[i - 1].filter(|&id| self.legs[id].signed.is_none())
                    },
                }
            }),
            on_time: 0,
            late: 0,
            unsigned: 0,
            unconfirmed: 0,
            waiting_ticks: 0,
        };
        for (t, l) in self.desk.tickets.iter().zip(&self.legs) {
            match l.signed {
                Some(at) => {
                    if at <= t.due {
                        r.on_time += 1
                    } else {
                        r.late += 1
                    }
                    if t.reported.is_none() {
                        r.unconfirmed += 1
                    }
                }
                None => r.unsigned += 1,
            }
            if let Some(at) = l.reached {
                r.waiting_ticks += l.started.unwrap_or(CLOSE) - at;
            }
        }
        Some(r)
    }
}

/// Regenerate an input history against the live clock, rejecting commands that
/// could only be reached by skipping an unanswered choice.
pub fn replay(seed: u64, policy: Policy, tape: &[Input]) -> Result<Day, &'static str> {
    let mut day = Day::new(seed, policy);
    for &i in tape {
        day.advance(i.tick.saturating_sub(day.desk.tick));
        day.input(i)?;
    }
    if day.advance(CLOSE) != CLOSE {
        return Err("Missing decision");
    }
    Ok(day)
}

/// Measure the middle twenty metres from actual movement ticks. The two
/// couriers keep their own lanes and receive the same ordinary walk request.
pub fn reference_walk(seed: u64) -> [f64; 2] {
    let (mut sim, ports) = staff(seed);
    for c in 0..2 {
        ports[c + 1].lock().unwrap().walk = Some(rack(c) + V2::new(0., 30.));
    }
    let mut crossings = [[None; 2]; 2];
    for _ in 0..600 {
        let before = COURIERS.map(|id| sim.w.person(id).pos.y - OFFICE.y);
        sim.step();
        for (c, id) in COURIERS.into_iter().enumerate() {
            let y = sim.w.person(id).pos.y - OFFICE.y;
            for (i, mark) in [5., 25.].into_iter().enumerate() {
                if before[c] < mark && y >= mark {
                    crossings[c][i] = Some(sim.w.t - sim.w.dt * (y - mark) / (y - before[c]));
                }
            }
        }
        if crossings.iter().all(|r| r[1].is_some()) {
            break;
        }
    }
    crossings.map(|[a, b]| 20. / (b.expect("25 m") - a.expect("5 m")))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn send(d: &mut Day, code: u32) {
        d.input(Input {
            tick: d.desk.tick,
            seat: DESK,
            code,
        })
        .unwrap()
    }
    #[test]
    fn counter_only_admits_visible_available_choices() {
        let mut d = Day::new(1, Policy::Deadline);
        for (tick, seat, code) in [(1, DESK, 1), (0, COURIERS[0], 1), (0, DESK, 100)] {
            assert!(d.input(Input { tick, seat, code }).is_err());
        }
        assert_eq!(d.advance(5), 0);
        assert_eq!(d.desk.tickets.len(), 3);
        send(&mut d, assign(0, 0));
        assert_eq!(d.advance(MIN), 20);
        assert!(d
            .input(Input {
                tick: 0,
                seat: DESK,
                code: 2
            })
            .is_err());
        assert!(d.decide(assign(1, 0)).is_err());
        assert!(d.decide(assign(0, 1)).is_err());
        assert!(d.review().is_none());
        send(&mut d, HOLD);
        assert_eq!(d.advance(6 * MIN), 5 * MIN + 20);
    }
    #[test]
    fn handback_preserves_a_call_in_flight() {
        let mut d = Day::new(1, Policy::Deadline);
        send(&mut d, assign(0, 0));
        d.advance(1);
        assert!(d.legs[0].pickup.is_none());
        send(&mut d, HAND_BACK);
        assert!(d.sim.seats.is_empty());
        d.advance(90);
        send(&mut d, TAKE);
        assert_eq!(d.sim.seats, [DESK]);
        assert_eq!(d.desk.tickets.iter().filter(|t| t.ack.is_some()).count(), 2);
        assert!(d.desk.tickets[0].ack > d.legs[0].pickup);
        assert_eq!(d.sim.w.person(COURIERS[0]).kit.carried_kg, 8.);
    }
    #[test]
    fn signature_time_is_private_until_a_report() {
        let mut a = Day::new(2, Policy::Deadline);
        let mut b = Day::new(2, Policy::Deadline);
        a.bags[1].work = 3 * MIN;
        b.bags[1].work = 11 * MIN;
        for d in [&mut a, &mut b] {
            send(d, assign(1, 0));
            d.advance(20);
            send(d, assign(0, 1));
            assert_eq!(d.advance(15 * MIN - 20), 15 * MIN);
        }
        assert!(a.legs[1].signed.is_some() && b.legs[1].signed.is_none());
        assert_eq!(a.desk, b.desk);
        assert!(a.review().is_none() && b.review().is_none());
        a.advance(15 * MIN);
        b.advance(a.desk.tick - b.desk.tick);
        assert!(a.desk.tickets[1].reported.is_some() && b.desk.tickets[1].reported.is_none());
    }
    #[test]
    fn one_stamp_per_destination() {
        let mut d = Day::new(1, Policy::Oldest);
        d.bags[0].ticket.site = 1;
        d.desk.tickets.clear();
        d.open_mail();
        send(&mut d, assign(1, 0));
        d.advance(20);
        send(&mut d, assign(0, 1));
        d.advance(25 * MIN);
        let x = &d.legs[1];
        let y = &d.legs[0];
        assert!(x.reached < y.reached && y.reached < x.signed);
        assert_eq!(x.signed.unwrap(), y.started.unwrap());
    }
    #[test]
    fn human_and_relief_using_the_same_journal_match() {
        let mut human = Day::new(3, Policy::Deadline);
        let mut ai = Day::new(3, Policy::Deadline);
        send(&mut ai, HAND_BACK);
        let end = 100 * MIN;
        while human.desk.tick < end {
            if let Some(code) = human.desk.suggest(Policy::Deadline) {
                send(&mut human, code);
            }
            human.advance(end - human.desk.tick);
        }
        ai.advance(end);
        assert_eq!(ai.legs, human.legs);
        assert_eq!(ai.desk.tickets, human.desk.tickets);
        assert_eq!(ai.metres, human.metres);
    }

    #[test]
    fn unreceived_calls_cannot_dispatch_couriers() {
        let mut d = Day::new(1, Policy::Deadline);
        send(&mut d, assign(0, 0));
        // Withdraw the outgoing call while the clerk still expects a reply.
        d.ports[0].lock().unwrap().say.clear();
        d.advance(20);
        assert_eq!(d.legs[0], Trace::default());
        assert!(d.desk.tickets[0].ack.is_none());
        assert!(!d.desk.free(0));
        assert_eq!(d.metres, [0.; 3]);
    }

    #[test]
    fn shift_balances_and_replays_across_control_changes() {
        let seed = 1;
        let policy = Policy::Deadline;
        let mut d = Day::new(seed, policy);
        send(&mut d, assign(0, 0));
        d.advance(1);
        send(&mut d, HAND_BACK);
        d.advance(100 * MIN);
        send(&mut d, TAKE);
        d.advance(CLOSE);
        send(&mut d, HOLD);
        send(&mut d, HAND_BACK);
        assert_eq!(d.advance(CLOSE), CLOSE);
        let r = d.review().unwrap();
        assert_eq!(r.on_time + r.late + r.unsigned, d.desk.tickets.len());
        assert!(r.on_time > 0 && r.people[1].metres > 1000.);
        assert!(r.people[0].metres == 0. && r.people[2].work_kj > r.people[0].work_kj);
        for (i, (t, l)) in d.desk.tickets.iter().zip(&r.legs).enumerate() {
            let times = [
                Some(t.opened),
                t.issued,
                l.called,
                l.pickup,
                l.reached,
                l.started,
                l.signed,
                l.returned,
                t.reported,
            ];
            assert!(times
                .windows(2)
                .all(|w| w[1].is_none() || w[0].is_some() && w[0] <= w[1]));
            if l.pickup.is_some() && l.signed.is_none() {
                assert_eq!(r.people[t.courier.unwrap() + 1].bag, Some(i))
            }
        }
        let again = replay(seed, policy, &r.tape).unwrap();
        assert_eq!(again.desk, d.desk);
        assert_eq!(again.review(), Some(r));
        assert!(replay(seed, policy, &[]).is_err());
    }
}
