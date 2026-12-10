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
