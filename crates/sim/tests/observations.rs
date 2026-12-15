//! Observations do not leak truth (docs/01 P3; review 938cc52 §1).
//!
//! Two worlds, identical but for one remote fact: in world B the leader of a platoon out of its
//! company commander's sight (behind a bank, 175 m off) is killed at 20 s, and his sergeant,
//! beside him, takes command. The commander's observations (what he perceives, his messages, his
//! beliefs, his billet view with its subordinate leaders and able roles, his runners on offer,
//! his refused acts) and the acts he chooses must be the same in both worlds at every decision
//! until what he perceives or receives differs; and the platoon's new leader must reach his
//! billet view only with the sergeant's report that he has command (`Report::Command`, carried
//! by the platoon runner). Before 2026-12-10 the billet view took the subordinate leaders from
//! the world (the "M1 shortcut"): the commander had the new name as soon as the sergeant knew.
use rb_core::c2::{Content, Report};
use rb_core::control::{Act, Controller, Observation};
use rb_core::events::Event;
use rb_core::org::{Billet, Echelon};
use rb_core::ports::{CommsModel, Delivery};
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::{PersonId, Side, UnitId, V2};
use rb_sim::scenario::{empty_world, Builder, Quality};
use rb_sim::Sim;
use std::f64::consts::FRAC_PI_2;
use std::sync::{Arc, Mutex};

/// One decision of the watched man.
#[derive(Clone, Debug)]
struct Rec {
    t: f64,
    /// What reached him from the world: percepts, messages, the noise he hears.
    inputs: String,
    /// Everything the observation carries, and the acts he chose.
    full: String,
    /// The leader of the far platoon in his billet view.
    far_leader: Option<PersonId>,
    /// A report "I have command of the far platoon" in this decision's messages.
    command_in: Option<PersonId>,
}

struct Spy { inner: Box<dyn Controller>, far: UnitId, log: Arc<Mutex<Vec<Rec>>> }
impl Controller for Spy {
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let acts = self.inner.step(obs);
        // Message ids are the world's running count of utterances: the other squad's talk moves
        // them. The ids are bookkeeping (matched only for equality, to pair a reply with its
        // message), not something a listener hears, so they are masked here.
        let mask = |s: String| { let mut out = String::new(); let mut rest = s.as_str(); while let Some(k) = rest.find("MsgId(") { out.push_str(&rest[..k + 6]); rest = &rest[k + 6..]; let e = rest.find(')').unwrap(); out.push('#'); rest = &rest[e..]; } out.push_str(rest); out };
        let inputs = mask(format!("{:?}|{:?}|{:.9}", obs.percepts, obs.inbox, obs.me.noise_db));
        let full = mask(format!("{:?}|{:?}|{:?}|{:?}|{:?}|{:?}", obs.me, obs.belief, obs.billet, obs.percepts, obs.inbox, acts));
        let far_leader = obs.billet.subordinates.iter().find(|s| s.0 == self.far).and_then(|s| s.1);
        let command_in = obs.inbox.iter().find_map(|r| match r.understood { Content::Report(Report::Command { unit }) if unit == self.far => Some(r.msg.sender), _ => None });
        self.log.lock().unwrap().push(Rec { t: obs.t, inputs, full, far_leader, command_in });
        acts
    }
    fn kind(&self) -> &'static str { "spy" }
}

struct Run { recs: Vec<Rec>, succession_t: Option<f64>, sim: Sim }

/// The company commander at y = 100 with a squad beside him; a platoon headquarters (leader,
/// sergeant, runner) at y = 275, 175 m off (beyond the range at which comrades are known by
/// presence, rb-senses FRIEND_RANGE_STANDING, and beyond a shout) behind a 3 m bank at y = 200.
/// `kill`: the platoon leader is killed at 20 s; his sergeant, beside him, takes command and
/// sends the runner with "I have command".
fn run(kill: bool) -> (Run, PersonId, PersonId, PersonId, UnitId) {
    let mut terrain = Terrain::flat(400.0, 400.0, 4.0);
    terrain.walls.push(Wall { a: V2::new(10.0, 200.0), b: V2::new(390.0, 200.0), height_m: 3.0, thickness_m: 2.0, material: Material::Earth });
    let mut w = empty_world(1, terrain, rb_sim::pack::catalogue());
    let (co, far_sl, far_asl, far);
    {
        let mut b = Builder::new(&mut w);
        let q = Quality::TRAINED;
        let n = FRAC_PI_2;
        let coy = b.unit("Company", Side(0), Echelon::Company, None, Default::default(), q);
        co = b.person(coy, Billet::PlatoonLeader, "M1 rifle", 88, 2, V2::new(200.0, 100.0), n, q);
        let near = b.unit("Near squad", Side(0), Echelon::Squad, Some(coy), Default::default(), q);
        b.person(near, Billet::SquadLeader, "M1 rifle", 88, 2, V2::new(230.0, 100.0), n, q);
        b.person(near, Billet::AsstSquadLeader, "M1 rifle", 88, 2, V2::new(236.0, 100.0), n, q);
        b.person(near, Billet::Rifleman, "M1 rifle", 88, 2, V2::new(242.0, 100.0), n, q);
        far = b.unit("Far platoon", Side(0), Echelon::Platoon, Some(coy), Default::default(), q);
        far_sl = b.person(far, Billet::PlatoonLeader, "M1 rifle", 88, 2, V2::new(200.0, 275.0), n, q);
        far_asl = b.person(far, Billet::PlatoonSergeant, "M1 rifle", 88, 2, V2::new(204.0, 275.0), n, q);
        b.person(far, Billet::Messenger, "M1 rifle", 88, 2, V2::new(208.0, 275.0), n, q);
    }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    let log = Arc::new(Mutex::new(vec![]));
    let inner = rb_sim::default_controllers(&sim.w).swap_remove(co.0 as usize);
    sim.seat(co, Box::new(Spy { inner, far, log: log.clone() }));
    while sim.w.t < 150.0 - 1e-9 {
        sim.step();
        if kill && sim.w.tick == 200 { kill_now(&mut sim, far_sl); }
    }
    let succession_t = sim.w.log.events.iter().find_map(|e| match e { Event::Succession { t, unit, new_leader } if *unit == far && *new_leader == far_asl => Some(*t), _ => None });
    let recs = log.lock().unwrap().clone();
    (Run { recs, succession_t, sim }, co, far_sl, far_asl, far)
}

/// Kill `who` outright, as the exercise umpire does (`drills::declare`).
fn kill_now(sim: &mut Sim, who: PersonId) {
    let t = sim.w.t;
    let p = sim.w.person_mut(who);
    p.body.dead = true;
    p.body.died_at = Some(t);
    p.body.consciousness = rb_core::body::Consciousness::Unconscious;
    p.body.capacities.none();
    p.move_to = None;
    sim.w.log.push(Event::Died { t, who });
}

#[test]
fn a_remote_succession_reaches_the_platoon_leader_only_by_report() {
    let (a, _, far_sl, far_asl, far) = run(false);
    let (b, ..) = run(true);
    assert!(a.succession_t.is_none(), "no succession without the kill");
    let succ = b.succession_t.expect("the sergeant, beside his leader, takes command");
    assert!(succ < 40.0, "he sees him fall within seconds: {succ}");
    assert_eq!(b.sim.acting_leader(far), Some(far_asl));
    assert!(b.sim.w.person(far_sl).body.dead);

    // 1. Identical observations and choices until what reaches him differs.
    let n = a.recs.len().min(b.recs.len());
    let first_input = (0..n).find(|&k| a.recs[k].inputs != b.recs[k].inputs || a.recs[k].t != b.recs[k].t).unwrap_or(n);
    for k in 0..first_input {
        assert_eq!(a.recs[k].full, b.recs[k].full, "decision {k} at {:.1} s differs with nothing perceived or received to carry it", a.recs[k].t);
    }
    if let Some(k) = (first_input < n).then_some(first_input) { eprintln!("first input difference at {:.1} s:\nA {}\nB {}", a.recs[k].t, a.recs[k].inputs, b.recs[k].inputs); }
    eprintln!("succession {succ:.1} s; decisions {n}; told at {:?}", b.recs.iter().find(|r| r.command_in.is_some()).map(|r| r.t));
    // Some decisions fall between the succession and the first difference he could perceive:
    // the window in which the old view leaked.
    let blind = (0..first_input).filter(|&k| b.recs[k].t > succ).count();
    assert!(blind > 0, "no decision between the succession ({succ:.1} s) and the first input difference ({:.1} s)", b.recs.get(first_input).map_or(f64::NAN, |r| r.t));
    for k in 0..first_input { assert_eq!(b.recs[k].far_leader, Some(far_sl), "the far platoon's leader is the briefed one until he hears otherwise"); }

    // 2. The new leader reaches his view with the report that carries it, and not before.
    let learnt = b.recs.iter().position(|r| r.far_leader == Some(far_asl)).expect("the commander learns of the succession");
    let told = b.recs.iter().position(|r| r.command_in == Some(far_asl)).expect("the sergeant reports that he has command");
    assert_eq!(learnt, told, "the view changes at the decision the report arrives ({:.1} s vs {:.1} s)", b.recs[learnt].t, b.recs[told].t);
    assert!(b.recs[told].t > succ);
    assert!(a.recs.iter().all(|r| r.far_leader == Some(far_sl) && r.command_in.is_none()));
}

fn relay_world() -> rb_core::World {
    let sc = rb_sim::scenario::find("relay2").unwrap();
    (sc.build)(&Default::default(), &(sc.terrain)())
}

struct OneDelivery(Option<Delivery>);
impl CommsModel for OneDelivery {
    fn emit(&mut self, _: &rb_core::World, _: rb_core::c2::Message) {}
    fn step(&mut self, _: &mut rb_core::World, _: f64) -> Vec<Delivery> {
        self.0.take().into_iter().collect()
    }
}

#[test]
fn place_memory_uses_only_the_source_and_description_that_survived_delivery() {
    use rb_core::belief::places::{PlaceClaim, PlaceState, Source, Witnesses};
    use rb_core::c2::{Addressee, Channel, Message, Received, Reception};

    let site = V2::new(200.0, 104.0);
    let run = |original, heard, quality| {
        let w = relay_world();
        let receiver = PersonId(2);
        let msg = Message {
            id: rb_core::MsgId(24), sequence: 0, sender: PersonId(1), sender_side: Side(0),
            channel: Channel::Voice { shout: false }, to: Addressee::Person(receiver),
            content: Content::Report(Report::Place(original)), emitted_at: -2.0,
            origin: w.person(PersonId(1)).pos, duration_s: 2.0,
        };
        let received = Received { msg, at: 0.0, quality, understood: Content::Report(Report::Place(heard)) };
        let mut models = rb_sim::default_models();
        models.comms = Box::new(OneDelivery(Some(Delivery { receiver, received })));
        let ctrls = rb_sim::default_controllers(&w);
        let mut sim = Sim::new(w, models, ctrls);
        sim.policy.enabled = false;
        sim.step();
        sim.w.person(receiver).belief.places.clone()
    };
    let first = PlaceClaim { at: site, state: PlaceState::Clear,
        source: Some(Source { witness: PersonId(0), observed_at: -8.0 }) };
    let second = PlaceClaim { at: V2::ZERO, state: PlaceState::Blocked,
        source: Some(Source { witness: PersonId(1), observed_at: -4.0 }) };
    let heard = PlaceClaim { source: None, ..first };
    let a = run(first, heard, Reception::Partial);
    assert_eq!(a, run(second, heard, Reception::Partial));
    assert_eq!(a.at(site).next().unwrap().claim, heard);
    assert_eq!(a.witnesses(site), Witnesses::default());
    assert!(run(second, heard, Reception::Garbled).is_empty());
    let relayed = run(first, first, Reception::Clear);
    let saved = relayed.at(site).next().unwrap();
    assert_eq!(saved.claim, first);
    assert_eq!((saved.speaker, saved.sent_at, saved.received_at), (PersonId(1), -2.0, 0.0));
}

#[test]
fn different_originals_with_the_same_receipt_leave_the_same_decision() {
    use rb_core::c2::{Addressee, Channel, Message, Received, Reception};
    let observe = |code, origin| {
        let w = relay_world();
        let receiver = PersonId(1);
        let msg = Message {
            id: rb_core::MsgId(99), sequence: 0, sender: PersonId(0), sender_side: Side(0),
            channel: Channel::Whistle, to: Addressee::Person(receiver),
            content: Content::Code(code), emitted_at: -1.0, origin, duration_s: 1.0,
        };
        let received = Received { msg, at: 0.0, quality: Reception::Garbled, understood: Content::Code(2) };
        let mut models = rb_sim::default_models();
        models.comms = Box::new(OneDelivery(Some(Delivery { receiver, received })));
        let mut ctrls = rb_sim::default_controllers(&w);
        let log = Arc::new(Mutex::new(Vec::new()));
        let inner = ctrls.remove(1);
        ctrls.insert(1, Box::new(Spy { inner, far: UnitId(0), log: log.clone() }));
        let mut sim = Sim::new(w, models, ctrls);
        sim.policy.enabled = false;
        sim.step();
        let rec = log.lock().unwrap()[0].clone();
        assert!(rec.inputs.contains("understood: Code(2)"), "{}", rec.inputs);
        rec.full
    };
    assert_eq!(observe(1, V2::new(120.0, 100.0)), observe(3, V2::new(180.0, 100.0)));
}

#[test]
fn a_briefing_has_a_scope_and_excludes_people_still_to_arrive() {
    use rb_core::arrival::{Arrivals, Cue, CueState};
    use rb_core::world::InitialPositions::{None as NoPositions, Organization, Unit};
    let briefing = |scope, joined: bool, waiting: bool| {
        let mut w = relay_world();
        w.initial_positions = scope;
        // Put both listeners in one team so a unit briefing has a positive
        // case as well as someone outside the group.
        w.units.pop();
        w.units[0].children.retain(|&u| u == UnitId(1));
        w.units[1].members.push(PersonId(2));
        w.persons[2].unit = UnitId(1);
        if !joined {
            w.units[0].children.clear();
            for u in &mut w.units[1..] { u.parent = None; }
        }
        if waiting {
            w.arrivals.cues.push(CueState { label: "later".into(), when: vec![Cue::After(60.0)], met_at: None, seen: vec![] });
            Arrivals::hold(&mut w, "later", 0, &[PersonId(2)], &[]);
        }
        let ctrls = rb_sim::default_controllers(&w);
        let sim = Sim::new(w, rb_sim::default_models(), ctrls);
        sim.w.persons.iter().map(|p| p.belief.friends.iter().map(|m| m.who.0).collect::<Vec<_>>()).collect::<Vec<_>>()
    };
    assert_eq!(briefing(Organization, true, false), [vec![1, 2], vec![0, 2], vec![0, 1]]);
    assert_eq!(briefing(Organization, true, true), [vec![1], vec![0], vec![]]);
    assert_eq!(briefing(Unit, true, false), [vec![], vec![2], vec![1]]);
    assert_eq!(briefing(Unit, true, false), briefing(Unit, false, false));
    assert!(briefing(NoPositions, true, false).iter().all(Vec::is_empty));
}

#[derive(Debug, PartialEq)]
struct MapNote {
    walls: Vec<(V2, V2)>,
    versions: (u64, u64),
    history: usize,
    acts: Vec<Act>,
}
struct MapReader(Arc<Mutex<Vec<MapNote>>>);
impl Controller for MapReader {
    fn kind(&self) -> &'static str { "map reader" }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let map = obs.map;
        let walls = map.walls.iter().map(|w| (w.a, w.b)).collect();
        let acts = if map.walls.iter().any(|w| w.a.y > 300.0) { vec![Act::Stop] } else { vec![] };
        self.0.lock().unwrap().push(MapNote {
            walls, versions: (map.version, map.sight_version), history: map.changes.len(), acts: acts.clone(),
        });
        acts
    }
}

fn partition(x: f64, y: f64) -> Wall {
    Wall { a: V2::new(x, y), b: V2::new(x + 4.0, y), height_m: 1.0, thickness_m: 0.1, material: Material::Earth }
}

/// A map reader waits for a new feature to appear on their own map. Compare
/// both visible geometry and bookkeeping accessible to any controller.
#[test]
fn a_remote_map_edit_is_private_until_the_reader_visits() {
    let visit = |prior: bool, remote: bool| {
        let mut w = relay_world();
        w.terrain.rules.believed_maps = true;
        let ctrls = rb_sim::default_controllers(&w);
        let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
        sim.policy.enabled = false;
        sim.rates.enabled = false;
        let notes = Arc::new(Mutex::new(vec![]));
        sim.seat(PersonId(1), Box::new(MapReader(notes.clone())));
        if prior { sim.w.terrain.add_wall(partition(232.0, 105.0)); }
        sim.step();
        if remote { sim.w.terrain.add_wall(partition(380.0, 370.0)); }
        for _ in 0..10 { sim.step(); }
        assert_eq!(sim.w.terrain.changes.len(), prior as usize + remote as usize);
        let before = std::mem::take(&mut *notes.lock().unwrap());
        assert!(before.len() >= 2);
        sim.w.person_mut(PersonId(1)).pos = V2::new(382.0, 368.0);
        for _ in 0..10 { sim.step(); }
        let after = std::mem::take(&mut *notes.lock().unwrap());
        (before, after)
    };
    for prior in [false, true] {
        let (baseline, unchanged) = visit(prior, false);
        let (hidden, learned) = visit(prior, true);
        assert_eq!(baseline, hidden, "a remote change leaked into the map before the visit");
        assert_eq!(baseline.last().unwrap().walls.len(), prior as usize);
        assert!(unchanged.last().unwrap().acts.is_empty());
        let seen = learned.last().unwrap();
        assert_eq!(seen.walls.len(), prior as usize + 1);
        assert_eq!(seen.acts, [Act::Stop]);
        assert_eq!(seen.history, 0, "a personal map must not expose the observer's edit log");
    }
}

#[test]
fn learning_a_local_edit_does_not_depend_on_an_unseen_earlier_edit() {
    let run = |remote: bool| {
        let mut w = relay_world();
        w.terrain.rules.believed_maps = true;
        let ctrls = rb_sim::default_controllers(&w);
        let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
        sim.policy.enabled = false;
        sim.rates.enabled = false;
        let notes = Arc::new(Mutex::new(vec![]));
        sim.seat(PersonId(1), Box::new(MapReader(notes.clone())));
        if remote { sim.w.terrain.add_wall(partition(380.0, 370.0)); }
        let local = sim.w.terrain.add_wall(partition(232.0, 105.0));
        sim.step();
        sim.w.terrain.alter_wall(local, |w| w.b.x += 1.0);
        for _ in 0..5 { sim.step(); }
        let nearby = std::mem::take(&mut *notes.lock().unwrap());
        sim.w.person_mut(PersonId(1)).pos = V2::new(382.0, 368.0);
        for _ in 0..5 { sim.step(); }
        let visited = notes.lock().unwrap().pop().unwrap();
        (nearby, visited)
    };
    let (baseline, plain) = run(false);
    let (hidden, learned) = run(true);
    assert_eq!(baseline.len(), 2);
    assert_eq!(baseline[0].walls, [(V2::new(232.0, 105.0), V2::new(236.0, 105.0))]);
    assert_eq!(baseline[1].walls[0].1.x, 237.0);
    assert_eq!(baseline, hidden, "an unrelated earlier change affected the reader's map");
    assert!(plain.acts.is_empty());
    assert_eq!(learned.acts, [Act::Stop]);
    assert_eq!(learned.walls.len(), 2);
    assert_eq!(learned.versions, (3, 3));
}

#[test]
fn a_delayed_report_conveys_its_content_without_the_senders_map() {
    use rb_core::c2::{Addressee, Channel, Message, Received, Reception};
    struct Delayed(Option<Delivery>);
    impl CommsModel for Delayed {
        fn emit(&mut self, _: &rb_core::World, _: Message) {}
        fn step(&mut self, w: &mut rb_core::World, _: f64) -> Vec<Delivery> {
            if w.tick < 10 { return vec![] }
            self.0.take().into_iter().collect()
        }
    }
    let run = |extra: bool| {
        let mut w = relay_world();
        w.terrain.rules.believed_maps = true;
        let sender = PersonId(0);
        let receiver = PersonId(1);
        w.person_mut(sender).pos = V2::new(382.0, 368.0);
        let content = Content::Report(Report::Lane {
            a: V2::new(380.0, 365.0), b: V2::new(380.0, 375.0), half_w: 1.0,
        });
        let msg = Message {
            id: rb_core::MsgId(99), sequence: 0, sender, sender_side: Side(0),
            channel: Channel::Voice { shout: false }, to: Addressee::Person(receiver),
            content: content.clone(), emitted_at: 0.0, origin: w.person(sender).pos, duration_s: 1.0,
        };
        let received = Received { msg, at: 1.0, quality: Reception::Clear, understood: content };
        let mut models = rb_sim::default_models();
        models.comms = Box::new(Delayed(Some(Delivery { receiver, received })));
        let ctrls = rb_sim::default_controllers(&w);
        let mut sim = Sim::new(w, models, ctrls);
        sim.eng.on = true;
        sim.policy.enabled = false;
        sim.rates.enabled = false;
        let notes = Arc::new(Mutex::new(vec![]));
        sim.seat(receiver, Box::new(MapReader(notes.clone())));
        sim.seat(sender, Box::new(MapReader(Default::default())));
        sim.step();
        if extra { sim.w.terrain.add_wall(partition(370.0, 368.0)); }
        for _ in 0..9 { sim.step(); }
        assert!(sim.w.person(receiver).belief.lanes.is_empty());
        sim.step();
        let lanes = &sim.w.person(receiver).belief.lanes;
        assert_eq!(lanes.len(), 1);
        assert_eq!((lanes[0].a, lanes[0].b, lanes[0].at), (V2::new(380.0, 365.0), V2::new(380.0, 375.0), 1.0));
        let observations = std::mem::take(&mut *notes.lock().unwrap());
        assert_eq!(observations.len(), 3);
        // On arrival the listener finds a partition across the reported line.
        // Keep both observations and the original report as understood.
        sim.w.terrain.add_wall(partition(378.0, 370.0));
        sim.w.person_mut(receiver).pos = V2::new(382.0, 368.0);
        for _ in 0..5 { sim.step(); }
        let visit = notes.lock().unwrap().pop().unwrap();
        assert!(visit.walls.contains(&(V2::new(378.0, 370.0), V2::new(382.0, 370.0))));
        assert_eq!(visit.walls.len(), 1 + extra as usize);
        let claims = &sim.w.person(receiver).belief.lanes;
        assert_eq!(claims.len(), 1);
        assert_eq!((claims[0].a, claims[0].b, claims[0].at), (V2::new(380.0, 365.0), V2::new(380.0, 375.0), 1.0));
        observations
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn a_late_arrival_cannot_infer_a_temporary_partition_from_map_counters() {
    use rb_core::believed::BelievedMaps;
    let visit = |temporary: bool| {
        let mut w = relay_world();
        let t = &mut w.terrain;
        t.rules.believed_maps = true;
        let mut views = BelievedMaps::default();
        let here = V2::new(382.0, 368.0);
        let away = w.persons[1].pos;
        let partition = partition(378.0, 370.0);
        w.persons[0].pos = here;
        if temporary { t.add_wall(partition.clone()); }
        views.update(t, &w.persons);
        w.persons[0].pos = away;
        if temporary { t.remove_wall(0); }
        w.persons[1].pos = here;
        views.update(t, &w.persons);
        let absent = views.map_for(0, t);
        assert_eq!(absent.walls.len(), temporary as usize);
        let snapshot = |map: &rb_core::terrain::Terrain| {
            (map.walls.clone(), map.version, map.sight_version, map.changes.len())
        };
        let arrival = snapshot(views.map_for(1, t));
        w.persons[0].pos = here;
        views.update(t, &w.persons);
        let witness = views.map_for(0, t);
        assert!(witness.walls.is_empty());
        assert_eq!((witness.version, witness.sight_version), if temporary { (2, 2) } else { (0, 0) });
        assert_eq!(snapshot(views.map_for(1, t)), arrival);
        // Both now see an identical lasting change. It must not reveal the earlier one.
        t.add_wall(partition);
        views.update(t, &w.persons);
        (arrival, snapshot(views.map_for(1, t)))
    };
    assert_eq!(visit(false), visit(true));
}

#[test]
fn seeing_an_empty_site_leaves_the_destination_unknown() {
    use rb_core::believed::BelievedMaps;
    let run = |relocated: bool| {
        let mut w = relay_world();
        let t = &mut w.terrain;
        t.rules.believed_maps = true;
        let old = partition(198.0, 103.0);
        let new = partition(378.0, 370.0);
        t.walls.push(old.clone());
        t.index_walls();
        let mut views = BelievedMaps::default();
        let start = w.persons[0].pos;
        let destination = V2::new(382.0, 368.0);
        w.persons[1].pos = destination;
        w.persons[2].pos = V2::new(20.0, 380.0);
        // Relocation has two sites. A change in place would have just one.
        t.remove_wall(0);
        if relocated { t.add_wall(new.clone()); }
        views.update(t, &w.persons);
        let here = views.map_for(0, t);
        assert!(here.walls.is_empty());
        let departure = (here.version, here.sight_version, here.changes.len());
        // Nothing at the destination identifies the new partition as the old one.
        let there = views.map_for(1, t);
        assert_eq!(there.walls[0], old);
        assert_eq!(there.walls.len(), 1 + relocated as usize);
        if relocated { assert_eq!(there.walls[1], new); }
        assert_eq!(views.map_for(2, t).walls, [old]);
        w.persons[0].pos = destination;
        w.persons[1].pos = start;
        views.update(t, &w.persons);
        for reader in [0, 1] {
            let map = views.map_for(reader, t);
            assert_eq!(map.walls, t.walls);
            assert_eq!(map.version, 1 + relocated as u64);
        }
        departure
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn equally_many_observations_can_mean_different_maps_but_share_the_ground() {
    use rb_core::believed::BelievedMaps;
    let mut w = relay_world();
    w.terrain.rules.believed_maps = true;
    w.person_mut(PersonId(1)).pos = V2::new(382.0, 368.0);
    w.person_mut(PersonId(2)).pos = V2::new(204.0, 100.0);
    let mut views = BelievedMaps::default();
    let t = &mut w.terrain;
    t.index_walls();
    let local = partition(201.0, 103.0);
    let remote = partition(380.0, 370.0);
    t.add_wall(local.clone());
    t.add_wall(remote.clone());
    views.update(t, &w.persons);
    let here = views.map_for(0, t);
    let there = views.map_for(1, t);
    assert_eq!(here.walls, [local]);
    assert_eq!(there.walls, [remote]);
    assert_eq!((here.version, there.version), (1, 1));
    assert!(std::ptr::eq(here, views.map_for(2, t)));
    assert!(!std::ptr::eq(here, there));
    for map in [here, there] {
        assert_eq!(t.height_m.as_ptr(), map.height_m.as_ptr());
        assert_eq!(t.veg_height_m.as_ptr(), map.veg_height_m.as_ptr());
        assert_eq!(t.veg_extinction.as_ptr(), map.veg_extinction.as_ptr());
    }
    eprintln!("{} x {} cells, {} bytes of shared height and vegetation data", t.nx, t.ny,
              (t.height_m.len() + t.veg_height_m.len() + t.veg_extinction.len()) * size_of::<f32>());
    // The same two readers converge after each visits the other site.
    w.persons[0].pos = V2::new(382.0, 368.0);
    w.persons[1].pos = V2::new(200.0, 100.0);
    views.update(t, &w.persons);
    assert!(std::ptr::eq(views.map_for(0, t), views.map_for(1, t)));
    assert_eq!(views.map_for(0, t).walls, t.walls);
    assert_eq!(views.map_for(2, t).walls.len(), 1);
}

#[test]
fn the_authored_starting_map_precedes_the_first_private_edit() {
    use rb_data::scenario::Gap;
    let pack = rb_data::builtin("1944").unwrap();
    let (path, table) = pack.scenarios.iter().find(|(path, _)| path == "scenarios/relay2.toml").unwrap();
    let mut def = rb_data::scenario::parse(pack, path, table).unwrap();
    def.map.believed_maps = true;
    let mut wall = partition(370.0, 370.0);
    wall.b.x = 397.0;
    def.map.walls.push(wall);
    let door = |x| Gap { material: Material::Earth, at: vec![V2::new(x, 370.0)], width_m: 1.0 };
    def.map.gaps.push(door(375.0));
    def.map.late_gaps.push(door(390.0));
    let terrain = rb_sim::scenario_data::terrain(&def.map);
    assert!(terrain.changes.is_empty());
    let mut w = rb_sim::scenario_data::world(&def, &Default::default(), &terrain);
    assert!(w.terrain.rules.believed_maps);
    assert!(w.terrain.changes.is_empty());
    let initial = w.terrain.walls.clone();
    assert_eq!(initial.len(), 3);
    w.terrain.add_wall(partition(380.0, 368.0));
    assert_eq!(w.terrain.changes.len(), 1);
    let mut views = rb_core::believed::BelievedMaps::default();
    views.update(&w.terrain, &w.persons);
    assert_eq!(views.map_for(1, &w.terrain).walls, initial);
    assert_eq!(views.known(1), 0);
}
