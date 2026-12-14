//! Order trace (docs/01 §9.5): the relay drills, the speaking rule and decision snapshotting.
//!
//! The expectations below were written down before running the drill, from the models'
//! constants:
//!
//! * a voice order is 15 words (`Content::words`); shouted at 2 words/s it lasts 7.5 s, so the
//!   rifleman 30 m away, in 40 dB countryside, receives it clear at t = 7.5 s (margin > 15 dB:
//!   P(clear) = 1);
//! * comms delivery runs before perception in the tick, and 7.5 s is a perception tick, so the
//!   order enters his belief (is adopted) in the same tick, and he decides on it at once: he
//!   starts moving between 7.5 and 8.5 s, and not before;
//! * he acknowledges by a shouted 5-word report (2.5 s): the leader hears it at ~10 s;
//! * he walks 200 m at 1.5 m/s: arrives ~133 s after starting, ~141 s;
//! * before 7.5 s he holds no order; the leader holds the order he was given; afterwards each
//!   holds his own: the rifleman the team's move to the point, the leader the section's.
use rb_core::c2::{Addressee, Channel, Command, Content, Order, Reception, Task, Trigger};
use rb_core::control::{Act, Controller, Observation};
use rb_core::events::Event;
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::person::Pace;
use rb_core::{MsgId, PersonId, Side, UnitId, V2};
use rb_sim::scenario::{self, Builder, Quality, ScenarioConfig};
use rb_sim::Sim;
use std::sync::{Arc, Mutex};

/// Where the relay drills send the rifleman (data/eras/1944/scenarios/relay.toml `point`).
const RELAY_POINT: V2 = V2 { x: 230.0, y: 300.0 };
/// The relay drills' ground: flat, open, quiet, 400 × 400 m.
fn relay_terrain() -> rb_core::terrain::Terrain { (scenario::find("relay").unwrap().terrain)() }

fn sim_of(name: &str, seed: u64) -> Sim {
    let sc = scenario::find(name).unwrap();
    let terrain = (sc.terrain)();
    let mut w = (sc.build)(&ScenarioConfig { seed, ..Default::default() }, &terrain);
    w.log.verbose = true;
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false; // entity fidelity throughout: the drill is about individuals
    sim
}

fn run_until(sim: &mut Sim, t: f64) { while sim.w.t < t - 1e-9 { sim.step(); } }

/// (t, id, dur) of every message sent by `who`.
fn sent_by(sim: &Sim, who: PersonId) -> Vec<(f64, MsgId, f64, Option<u64>)> {
    sim.w.log.events.iter().filter_map(|e| match e { Event::MsgSent { t, id, sender, dur_s, order, .. } if *sender == who => Some((*t, *id, *dur_s, *order)), _ => None }).collect()
}

fn received(sim: &Sim, id: MsgId, who: PersonId) -> Option<(f64, Reception, bool)> {
    sim.w.log.events.iter().find_map(|e| match e { Event::MsgReceived { t, id: i, receiver, quality, addressed, .. } if *i == id && *receiver == who => Some((*t, *quality, *addressed)), _ => None })
}

fn adopted(sim: &Sim, who: PersonId) -> Vec<(f64, u64, MsgId)> {
    sim.w.log.events.iter().filter_map(|e| match e { Event::OrderAdopted { t, who: w, order, msg, .. } if *w == who => Some((*t, *order, *msg)), _ => None }).collect()
}

#[test]
fn relay_order_trace() {
    for seed in [1, 2, 3] {
        let mut sim = sim_of("relay", seed);
        let (leader, rifleman) = (PersonId(0), PersonId(1));
        let start = sim.w.person(rifleman).pos;
        // Before the order arrives: he holds nothing and stays where he is.
        run_until(&mut sim, 5.0);
        assert!(sim.w.person(rifleman).belief.orders.is_empty(), "seed {seed}: no order before it is received");
        assert_eq!(sim.w.person(leader).belief.orders.len(), 1, "seed {seed}: the leader holds his own order");
        let mut first_move = None;
        while sim.w.t < 20.0 {
            sim.step();
            if first_move.is_none() && sim.w.person(rifleman).pos.dist(start) > 0.05 { first_move = Some(sim.w.t); }
        }
        // Sent at 0, 7.5 s long, received clear by the addressee at 7.5.
        let s = sent_by(&sim, leader);
        assert_eq!(s.len(), 1, "seed {seed}: one order sent: {s:?}");
        let (t0, id, dur, order) = s[0];
        assert!(t0.abs() < 1e-6 && (dur - 7.5).abs() < 1e-6, "seed {seed}: {s:?}");
        let (tr, q, addressed) = received(&sim, id, rifleman).expect("received");
        assert!((tr - 7.5).abs() <= 0.11 && q == Reception::Clear && addressed, "seed {seed}: received at {tr} {q:?}");
        // Adopted where it enters belief, in the same tick.
        let ad = adopted(&sim, rifleman);
        assert_eq!(ad.len(), 1, "seed {seed}: {ad:?}");
        assert!(ad[0].0 >= 7.5 - 1e-6 && ad[0].0 <= 8.0 && Some(ad[0].1) == order && ad[0].2 == id, "seed {seed}: {ad:?}");
        assert!(adopted(&sim, leader).is_empty(), "the sender does not adopt his own order");
        // Starts moving once he has it, not before.
        let fm = first_move.expect("moves");
        assert!((7.5..=8.5).contains(&fm), "seed {seed}: first moved at {fm}");
        // Acknowledged: the leader hears the rifleman's Ack of this message at ~10 s.
        let ack = sim.w.log.events.iter().find_map(|e| match e { Event::MsgSent { id: aid, sender, re: Some(r), .. } if *sender == rifleman && *r == id => Some(*aid), _ => None }).expect("ack sent");
        let (ta, qa, _) = received(&sim, ack, leader).expect("ack heard");
        assert!((ta - 10.0).abs() <= 0.6 && qa == Reception::Clear, "seed {seed}: ack heard at {ta}");
        // Beliefs: the rifleman holds the team's move to the point.
        let ro = &sim.w.person(rifleman).belief.orders;
        assert_eq!(ro.len(), 1);
        assert!(matches!(ro[0].task, Task::Move { to, .. } if to.dist(RELAY_POINT) < 1.0), "{:?}", ro[0]);
        assert_eq!(ro[0].to, sim.w.person(rifleman).unit);
        // Arrives at ~141 s.
        let mut arrived = None;
        while sim.w.t < 200.0 {
            sim.step();
            if arrived.is_none() && sim.w.person(rifleman).pos.dist(RELAY_POINT) <= 6.0 { arrived = Some(sim.w.t); }
        }
        let ar = arrived.expect("arrives");
        assert!((126.0..=156.0).contains(&ar), "seed {seed}: arrived at {ar}");
        // Nothing refused, and no bystander bookkeeping.
        assert!(!sim.w.log.events.iter().any(|e| matches!(e, Event::ActRefused { .. } | Event::OrderAccepted { .. })), "seed {seed}");
    }
}

/// No one starts an utterance while another of his is in progress, unless he broke it off.
fn assert_one_utterance_at_a_time(sim: &Sim, label: &str) {
    let n = sim.w.persons.len();
    for i in 0..n {
        let who = PersonId(i as u32);
        let s: Vec<(f64, MsgId, f64)> = sim.w.log.events.iter().filter_map(|e| match e {
            Event::MsgSent { t, id, sender, dur_s, channel, .. } if *sender == who && *channel != Channel::HandSignal => Some((*t, *id, *dur_s)), _ => None }).collect();
        for w in s.windows(2) {
            let (t0, id0, d0) = w[0];
            let end = sim.w.log.events.iter().find_map(|e| match e { Event::MsgInterrupted { t, id, .. } if *id == id0 => Some(*t), _ => None }).unwrap_or(t0 + d0);
            assert!(w[1].0 >= end - 1e-6, "{label}: #{i} started msg {} at {:.2} while msg {} ran until {:.2}", w[1].1 .0, w[1].0, id0.0, end);
        }
    }
}

#[test]
fn relay2_one_utterance_at_a_time() {
    let mut sim = sim_of("relay2", 1);
    run_until(&mut sim, 40.0);
    let (leader, r1, r2) = (PersonId(0), PersonId(1), PersonId(2));
    let s = sent_by(&sim, leader);
    let orders: Vec<_> = s.iter().filter(|m| m.3.is_some()).collect();
    assert_eq!(orders.len(), 2, "{s:?}");
    // The second order waits for the first to end (and the next decision step, 0.5 s).
    assert!(orders[1].0 >= orders[0].0 + orders[0].2 - 1e-6 && orders[1].0 <= orders[0].0 + orders[0].2 + 0.6, "{orders:?}");
    // Each rifleman adopts only the order meant for him, though both hear both.
    let (a1, a2) = (adopted(&sim, r1), adopted(&sim, r2));
    assert_eq!(a1.len(), 1); assert_eq!(a2.len(), 1);
    assert_eq!(a1[0].2, orders[0].1);
    assert_eq!(a2[0].2, orders[1].1);
    assert_eq!(received(&sim, orders[0].1, r2).map(|r| r.2), Some(false), "rifleman 2 overhears the first order");
    assert!((a2[0].0 - 15.5).abs() <= 0.11, "second order adopted at {}", a2[0].0);
    assert_one_utterance_at_a_time(&sim, "relay2");
}

#[test]
fn battle_one_utterance_at_a_time() {
    for name in ["bocage", "brecourt"] {
        let sc = scenario::find(name).unwrap();
        let terrain = (sc.terrain)();
        let (sim, _) = rb_sim::run(&sc, &ScenarioConfig { seed: 3, time_limit_s: 300.0, ..Default::default() }, &terrain, true, true);
        assert_one_utterance_at_a_time(&sim, name);
        // Adoptions only by addressees: every OrderAdopted names a message addressed to him or his unit.
        for e in &sim.w.log.events {
            if let Event::OrderAdopted { who, msg, .. } = e {
                let to = sim.w.log.events.iter().find_map(|x| match x { Event::MsgSent { id, to, .. } if id == msg => Some(*to), _ => None });
                let unit = sim.w.person(*who).unit;
                assert!(matches!(to, Some(Addressee::Person(p)) if p == *who) || to == Some(Addressee::Unit(unit)) || to == Some(Addressee::All) || to.is_none(), "{name}: #{} adopted msg {} addressed {to:?}", who.0, msg.0);
            }
        }
    }
}

// ---------------------------------------------------------------- scripted controllers

/// Says the given acts at t = 0 and records each observation's (t, carrying a message).
struct Script { at0: Vec<Act>, at: Vec<(f64, Vec<Act>)>, seen: Arc<Mutex<Vec<(f64, bool, Option<f64>)>>> }
impl Controller for Script {
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        self.seen.lock().unwrap().push((obs.t, obs.me.carrying_message, obs.me.speaking_until));
        let mut out = if obs.t < 1e-9 { std::mem::take(&mut self.at0) } else { vec![] };
        for (t, acts) in self.at.iter_mut() { if (obs.t - *t).abs() < 1e-6 { out.append(acts); } }
        out
    }
    fn kind(&self) -> &'static str { "script" }
}

fn script(at0: Vec<Act>) -> (Box<dyn Controller>, Arc<Mutex<Vec<(f64, bool, Option<f64>)>>>) {
    let seen = Arc::new(Mutex::new(vec![]));
    (Box::new(Script { at0, at: vec![], seen: seen.clone() }), seen)
}

fn order_to(u: UnitId, issuer: PersonId) -> Content {
    Content::Order(Order { id: 77, issuer, to: u, task: Task::Move { to: V2::new(150.0, 300.0), formation: Formation::Wedge, pace: Pace::Walk }, trigger: Trigger::Now, fire_at_will: true, issued_at: 0.0 })
}

/// Two leaders send a runner message by the same messenger in the same decision step. The
/// result must not depend on the roster order: the senior billet gets the messenger, the other
/// is refused, and the messenger's own observation in that step shows him not yet tasked.
/// Returns (winner billet, winner's x, loser refused, messenger saw carrying at t=0, at t=0.5).
fn messenger_claim(reversed: bool, billets: (Billet, Billet), seed: u64) -> (Billet, i64, bool, bool, bool) {
    let mut w = scenario::empty_world(seed, relay_terrain(), rb_sim::pack::catalogue());
    let q = Quality::TRAINED;
    let (hq, sq);
    let (mut a, mut b, mut m, mut target) = (PersonId(0), PersonId(0), PersonId(0), PersonId(0));
    {
        let mut bd = Builder::new(&mut w);
        hq = bd.unit("HQ", Side(0), Echelon::Platoon, None, Default::default(), q);
        sq = bd.unit("Squad", Side(0), Echelon::Squad, Some(hq), Default::default(), q);
        let mut add = |bd: &mut Builder, k: usize| match k {
            0 => a = bd.person(hq, billets.0, "M1 rifle", 88, 0, V2::new(100.0, 100.0), 0.0, q),
            1 => b = bd.person(hq, billets.1, "M1 rifle", 88, 0, V2::new(110.0, 100.0), 0.0, q),
            2 => m = bd.person(hq, Billet::Messenger, "M1 rifle", 88, 0, V2::new(105.0, 105.0), 0.0, q),
            _ => target = bd.person(sq, Billet::SquadLeader, "M1 rifle", 88, 0, V2::new(300.0, 300.0), 0.0, q),
        };
        let order: Vec<usize> = if reversed { vec![3, 2, 1, 0] } else { vec![0, 1, 2, 3] };
        for k in order { add(&mut bd, k); }
    }
    w.log.verbose = true;
    let n = w.persons.len();
    let mut ctrls: Vec<Box<dyn Controller>> = Vec::with_capacity(n);
    let mut seen_m = None;
    for i in 0..n {
        let id = PersonId(i as u32);
        let acts = if id == a || id == b { vec![Act::Say { channel: Channel::Runner { messenger: m }, to: Addressee::Person(target), content: order_to(sq, id) }] } else { vec![] };
        let (c, seen) = script(acts);
        if id == m { seen_m = Some(seen); }
        ctrls.push(c);
    }
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    // The scripts act and record at exact half-second instants (0.5 s, 3.5 s): every man decides
    // every perception period (no per-state rates, docs/05 §6.1), which is what is under test here.
    sim.rates.enabled = false;
    run_until(&mut sim, 1.0);
    let carrier = sim.w.person(m).carrying.as_ref().map(|c| c.0.sender).expect("messenger tasked");
    let winner = sim.w.person(carrier).billet;
    let loser = if carrier == a { b } else { a };
    let refused = sim.w.log.events.iter().any(|e| matches!(e, Event::ActRefused { who, why, .. } if *who == loser && why.contains("claimed")));
    let seen = seen_m.unwrap();
    let seen = seen.lock().unwrap();
    let at = |t: f64| seen.iter().find(|s| (s.0 - t).abs() < 1e-6).map(|s| s.1).unwrap();
    (winner, sim.w.person(carrier).pos.x.round() as i64, refused, at(0.0), at(0.5))
}

#[test]
fn messenger_claims_do_not_depend_on_roster_order() {
    for seed in [1, 2, 3] {
        let fwd = messenger_claim(false, (Billet::PlatoonSergeant, Billet::PlatoonLeader), seed);
        let rev = messenger_claim(true, (Billet::PlatoonSergeant, Billet::PlatoonLeader), seed);
        assert_eq!(fwd, rev, "seed {seed}");
        assert_eq!(fwd, (Billet::PlatoonLeader, 110, true, false, true), "seed {seed}: the senior gets the messenger; the messenger's t=0 view is from before any act");
    }
    // Equal rank: a draw from the seeded ARBITRATION stream decides (keyed by the claimant, so
    // under a reversed roster a tie may go the other way). The same seed gives the same result,
    // and over seeds either claimant can win.
    let mut wins = [0, 0];
    for seed in 1..=16 {
        let r1 = messenger_claim(false, (Billet::SquadLeader, Billet::SquadLeader), seed);
        let r2 = messenger_claim(false, (Billet::SquadLeader, Billet::SquadLeader), seed);
        assert_eq!(r1, r2, "seed {seed}");
        assert!(r1.2 && !r1.3 && r1.4, "seed {seed}: {r1:?}");
        wins[(r1.1 == 110) as usize] += 1;
    }
    assert!(wins[0] > 0 && wins[1] > 0, "{wins:?}");
}

/// A speaker breaks off a long order with an urgent command: the listener gets the part said
/// so far (garbled: under half of it was said), does not adopt it, and gets the command.
#[test]
fn interrupted_order_is_truncated() {
    let mut w = scenario::empty_world(5, relay_terrain(), rb_sim::pack::catalogue());
    let q = Quality::TRAINED;
    let (sec, team);
    {
        let mut bd = Builder::new(&mut w);
        sec = bd.unit("Section", Side(0), Echelon::Platoon, None, Default::default(), q);
        team = bd.unit("Team", Side(0), Echelon::Squad, Some(sec), Default::default(), q);
        bd.person(sec, Billet::PlatoonLeader, "M1 rifle", 88, 0, V2::new(100.0, 100.0), 0.0, q);
        bd.person(team, Billet::Rifleman, "M1 rifle", 88, 0, V2::new(120.0, 100.0), 0.0, q);
    }
    let _ = team;
    w.log.verbose = true;
    let seen = Arc::new(Mutex::new(vec![]));
    let leader: Box<dyn Controller> = Box::new(Script {
        at0: vec![Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Person(PersonId(1)), content: order_to(UnitId(1), PersonId(0)) }],
        // At 3 s (0.4 of the 7.5 s order) he cuts in with "Get down!"; a second Say without
        // Interrupt at 3.5 s is refused (already speaking).
        at: vec![(3.0, vec![Act::Interrupt, Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Person(PersonId(1)), content: Content::Command(Command::GetDown) }]),
                 (3.5, vec![Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Person(PersonId(1)), content: Content::Command(Command::OpenFire) }])],
        seen: seen.clone(),
    });
    let (rifle, _) = script(vec![]);
    let mut sim = Sim::new(w, rb_sim::default_models(), vec![leader, rifle]);
    sim.policy.enabled = false;
    // The scripts act and record at exact half-second instants (0.5 s, 3.5 s): every man decides
    // every perception period (no per-state rates, docs/05 §6.1), which is what is under test here.
    sim.rates.enabled = false;
    run_until(&mut sim, 8.0);
    let ev = &sim.w.log.events;
    let said = ev.iter().find_map(|e| match e { Event::MsgInterrupted { said, id, .. } if id.0 == 1 => Some(*said), _ => None }).expect("interrupted");
    assert!((said - 0.4).abs() < 0.02, "said {said}");
    assert_eq!(received(&sim, MsgId(1), PersonId(1)).map(|r| r.1), Some(Reception::Garbled));
    assert!(adopted(&sim, PersonId(1)).is_empty(), "a garbled order is not adopted");
    let get_down = ev.iter().find_map(|e| match e { Event::MsgSent { id, t, .. } if (*t - 3.0).abs() < 1e-6 => Some(*id), _ => None }).expect("command sent at 3.0");
    let (tg, qg, _) = received(&sim, get_down, PersonId(1)).expect("command heard");
    assert!((tg - 4.0).abs() < 0.11 && qg == Reception::Clear, "{tg} {qg:?}");
    assert!(ev.iter().any(|e| matches!(e, Event::ActRefused { who, why: "already speaking", .. } if who.0 == 0)), "a second utterance while speaking is refused");
    // The speaker saw himself speaking (SelfView.speaking_until) between his utterances.
    let s = seen.lock().unwrap();
    assert!(s.iter().any(|x| (x.0 - 1.0).abs() < 1e-6 && x.2.is_some_and(|u| (u - 7.5).abs() < 1e-6)));
}

#[test]
fn a_refusal_consumes_no_id_and_another_sender_only_moves_the_log_id() {
    use rb_core::c2::Message;
    use rb_core::ports::{CommsModel, Delivery};
    struct Record(Arc<Mutex<Vec<Message>>>);
    impl CommsModel for Record {
        fn emit(&mut self, _: &rb_core::World, m: Message) { self.0.lock().unwrap().push(m); }
        fn step(&mut self, _: &mut rb_core::World, _: f64) -> Vec<Delivery> { vec![] }
    }
    let run = |extra: Vec<Act>| {
        let sc = scenario::find("relay2").unwrap();
        let w = (sc.build)(&Default::default(), &(sc.terrain)());
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut models = rb_sim::default_models();
        models.comms = Box::new(Record(log.clone()));
        let say = || Act::Say { channel: Channel::HandSignal, to: Addressee::Person(PersonId(2)), content: Content::Command(Command::Halt) };
        let mut sim = Sim::new(w, models, vec![script(extra).0, script(vec![say(), say()]).0, script(vec![]).0]);
        sim.policy.enabled = false;
        sim.step();
        let messages = log.lock().unwrap();
        messages.iter().filter(|m| m.sender == PersonId(1)).map(|m| (m.id.0, m.sequence)).collect::<Vec<_>>()
    };
    let extra = |content| vec![Act::Say { channel: Channel::Whistle, to: Addressee::All, content }];
    assert_eq!(run(vec![]), [(1, 0), (2, 1)]);
    assert_eq!(run(extra(Content::Command(Command::Halt))), [(1, 0), (2, 1)]);
    assert_eq!(run(extra(Content::Code(1))), [(2, 0), (3, 1)]);
}
