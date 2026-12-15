//! Succession reaches the successor's controller (review at 1a01f68, finding 1).
//!
//! A squad leader is down from the start, out of his deputy's sight behind a bank, so the deputy
//! believes him still in command. The deputy decides once in that state, then learns the news
//! (his belief marks the leader down) and decides again. No one's physical status changes in
//! between: the observation delivered to the deputy must still turn him into the leader.
use rb_core::belief::FriendStatus;
use rb_core::control::{Act, Controller, Observation};
use rb_core::org::{Billet, Echelon};
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::V2;
use rb_sim::scenario::{empty_world, Builder, Quality};
use rb_core::Side;
use rb_sim::Sim;
use std::sync::{Arc, Mutex};

/// Wraps a controller and records, at each decision, the time and the delivered `is_leader`.
struct Spy { inner: Box<dyn Controller>, seen: Arc<Mutex<Vec<(f64, bool)>>> }
impl Controller for Spy {
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        self.seen.lock().unwrap().push((obs.t, obs.billet.is_leader));
        self.inner.step(obs)
    }
    fn kind(&self) -> &'static str { "spy" }
}

#[test]
fn deputy_takes_command_when_he_learns_without_status_change() {
    let mut terrain = Terrain::flat(400.0, 400.0, 4.0);
    // A 3 m earth bank, 200 m off, between the fallen leader and the squad.
    terrain.walls.push(Wall { a: V2::new(10.0, 300.0), b: V2::new(390.0, 300.0), height_m: 3.0, thickness_m: 2.0, material: Material::Earth });
    let mut w = empty_world(1, terrain, rb_sim::pack::catalogue());
    let (leader, deputy);
    {
        let mut b = Builder::new(&mut w);
        let q = Quality::TRAINED;
        let sq = b.unit("Squad", Side(0), Echelon::Squad, None, Default::default(), q);
        leader = b.person(sq, Billet::SquadLeader, "M1 rifle", 88, 2, V2::new(200.0, 310.0), std::f64::consts::FRAC_PI_2, q);
        deputy = b.person(sq, Billet::AsstSquadLeader, "M1 rifle", 88, 2, V2::new(200.0, 90.0), std::f64::consts::FRAC_PI_2, q);
        b.person(sq, Billet::Rifleman, "M1 rifle", 88, 2, V2::new(210.0, 90.0), std::f64::consts::FRAC_PI_2, q);
    }
    w.persons[leader.0 as usize].out_of_action = true; // down for the whole run
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    let seen = Arc::new(Mutex::new(vec![]));
    let inner = rb_sim::default_controllers(&sim.w).swap_remove(deputy.0 as usize);
    sim.seat(deputy, Box::new(Spy { inner, seen: seen.clone() }));

    let status = |sim: &Sim| sim.w.persons.iter().map(|p| (p.can_act(), p.is_casualty(), p.carrying.is_some(), p.nerve.state)).collect::<Vec<_>>();
    let s0 = status(&sim);
    let believes_down = |sim: &Sim| sim.w.person(deputy).belief.friend(leader).is_some_and(|f| f.status == FriendStatus::Down);

    // First decision: he has not seen the leader fall.
    while seen.lock().unwrap().is_empty() { sim.step(); }
    assert!(!believes_down(&sim), "the bank hides the fallen leader");
    let before = seen.lock().unwrap()[0];
    assert!(!before.1, "deputy is not the leader before he knows: {before:?}");
    assert_eq!(sim.acting_leader(sim.w.person(deputy).unit), Some(leader));

    // He learns it (as from a report): only his belief changes.
    let mark = sim.w.persons[deputy.0 as usize].belief.friends.iter_mut().find(|f| f.who == leader).expect("deputy knows his leader");
    mark.status = FriendStatus::Down;
    let n = seen.lock().unwrap().len();
    while seen.lock().unwrap().len() == n { sim.step(); }
    assert_eq!(status(&sim), s0, "no physical status changed");
    assert!(believes_down(&sim));
    assert_eq!(sim.acting_leader(sim.w.person(deputy).unit), Some(deputy));
    let after = *seen.lock().unwrap().last().unwrap();
    assert!(after.1, "deputy's controller is told he leads once he knows: {after:?}");
}

/// Succession beyond the unit (docs/07 §11.10, `BilletView::heir_of_parent`): a battalion's staff
/// (its commanding officer) is down; the captain of its first company takes up its decisions once
/// he believes it, and the captain of the second only when he also believes the first down.
#[test]
fn senior_captain_succeeds_a_fallen_staff_on_belief() {
    let terrain = Terrain::flat(400.0, 400.0, 4.0);
    let mut w = empty_world(1, terrain, rb_sim::pack::catalogue());
    let (co, cap1, cap2);
    {
        let mut b = Builder::new(&mut w);
        let q = Quality::TRAINED;
        let bn = b.unit("Battalion", Side(0), Echelon::Battalion, None, Default::default(), q);
        let c1 = b.unit("1st Coy", Side(0), Echelon::Company, Some(bn), Default::default(), q);
        let c2 = b.unit("2nd Coy", Side(0), Echelon::Company, Some(bn), Default::default(), q);
        co = b.person(bn, Billet::PlatoonLeader, "M1 rifle", 88, 2, V2::new(200.0, 100.0), 0.0, q);
        cap1 = b.person(c1, Billet::PlatoonLeader, "M1 rifle", 88, 2, V2::new(190.0, 110.0), 0.0, q);
        b.person(c1, Billet::Rifleman, "M1 rifle", 88, 2, V2::new(190.0, 112.0), 0.0, q);
        cap2 = b.person(c2, Billet::PlatoonLeader, "M1 rifle", 88, 2, V2::new(210.0, 110.0), 0.0, q);
        b.person(c2, Billet::Rifleman, "M1 rifle", 88, 2, V2::new(210.0, 112.0), 0.0, q);
    }
    w.persons[co.0 as usize].out_of_action = true;
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    let mark = |sim: &mut Sim, who: rb_core::PersonId, of: rb_core::PersonId| {
        sim.w.persons[who.0 as usize].belief.friends.iter_mut().find(|f| f.who == of).expect("knows him").status = FriendStatus::Down;
    };
    assert!(!sim.billet_view(cap1).heir_of_parent, "he does not know the commanding officer is down");
    mark(&mut sim, cap1, co);
    mark(&mut sim, cap2, co);
    assert!(sim.billet_view(cap1).heir_of_parent, "the first company's captain is senior");
    assert!(!sim.billet_view(cap2).heir_of_parent, "the second's believes the first up");
    mark(&mut sim, cap2, cap1);
    assert!(sim.billet_view(cap2).heir_of_parent, "the second's, believing the first down too");
}
