//! A change of physical ability must take effect on the current trip.
use rb_core::body::Gait;
use rb_core::control::{Act, Controller, Observation};
use rb_core::org::Fidelity;
use rb_core::person::{Pace, Posture};
use rb_core::{PersonId, V2};
use rb_sim::fidelity;
use rb_sim::scenario::{find, ScenarioConfig};
use rb_sim::Sim;

struct Idle;
impl Controller for Idle {
    fn kind(&self) -> &'static str { "movement check" }
    fn step(&mut self, _: &Observation) -> Vec<Act> { Vec::new() }
}

fn fixture() -> (Sim, PersonId) {
    let sc = find("drill-squad-us").unwrap();
    let mut w = (sc.build)(&ScenarioConfig::default(), &(sc.terrain)());
    let controllers = w.persons.iter_mut().map(|p| {
        p.kit.weapon = None;
        p.kit.second = None;
        p.kit.grenades = 0;
        p.kit.smoke_grenades = 0;
        Box::new(Idle) as Box<dyn Controller>
    }).collect();
    let mut sim = Sim::new(w, rb_sim::default_models(), controllers);
    sim.policy.enabled = false;
    let id = PersonId(0);
    let to = sim.w.person(id).pos + V2::new(0.0, 20.0);
    sim.apply(id, Act::Move { to, pace: Pace::Rush });
    sim.step();
    assert!(sim.w.person(id).vel.len() > 0.);
    (sim, id)
}

#[test]
fn movement_rechecks_gait_without_a_new_decision() {
    let (mut sim, id) = fixture();
    let destination = sim.w.person(id).move_to;
    for (gait, pace) in [(Gait::Quick, Pace::Quick), (Gait::Walk, Pace::Walk)] {
        sim.w.person_mut(id).body.capacities.gait = gait;
        sim.step();
        let p = sim.w.person(id);
        assert_eq!(p.pace, pace);
        assert_eq!(p.move_to, destination);
        assert!(p.vel.len() > 0.0);
    }
    let at = sim.w.person(id).pos;
    sim.w.person_mut(id).body.capacities.down(0.3);
    sim.step();
    let p = sim.w.person(id);
    assert_eq!(p.pace, Pace::Crawl);
    assert_eq!(p.posture, Posture::Prone);
    assert_eq!(p.pos, at);
    for _ in 0..15 { sim.step() }
    let p = sim.w.person(id);
    assert!(p.pos.dist(at) > 0.);
    assert!(p.vel.len() <= 0.12 + 1e-8);
}

#[test]
fn immobility_cancels_the_old_destination() {
    let (mut sim, id) = fixture();
    let at = sim.w.person(id).pos;
    sim.w.person_mut(id).body.capacities.gait = Gait::Immobile;
    sim.step();
    assert_eq!(sim.w.person(id).vel, V2::ZERO);
    assert_eq!(sim.w.person(id).move_to, None);
    sim.w.person_mut(id).body.capacities.gait = Gait::Walk;
    sim.step();
    assert_eq!(sim.w.person(id).pos, at);
}

#[test]
fn a_coarse_march_cannot_move_an_immobile_member() {
    let (mut sim, id) = fixture();
    let u = sim.w.person(id).unit;
    let at = sim.w.person(id).pos;
    fidelity::switch(&mut sim, u, Fidelity::Element);
    sim.w.person_mut(id).body.capacities.gait = Gait::Immobile;
    sim.w.unit_mut(u).element.as_mut().unwrap().dest = Some(at + V2::new(0., 15.));
    fidelity::element_step(&mut sim, 1.0);
    assert_eq!(sim.w.person(id).pos, at);
    assert_eq!(sim.w.unit(u).fidelity, Fidelity::Entity);
    assert_eq!(sim.w.person(id).move_to, None);
}

#[test]
fn only_a_restricted_follower_needs_individual_steps() {
    let (mut sim, id) = fixture();
    let u = sim.w.person(id).unit;
    let follower = *sim.w.unit(u).members.iter().find(|&&m| Some(m) != sim.w.unit_leader(u)).unwrap();
    fidelity::switch(&mut sim, u, Fidelity::Element);
    let dest = sim.w.person(id).pos + V2::new(0., 20.);
    sim.w.unit_mut(u).element.as_mut().unwrap().dest = Some(dest);
    fidelity::element_step(&mut sim, 1.0);
    assert_eq!(sim.w.unit(u).fidelity, Fidelity::Element);
    sim.w.person_mut(follower).body.capacities.gait = Gait::Walk;
    fidelity::element_step(&mut sim, 1.0);
    assert_eq!(sim.w.unit(u).fidelity, Fidelity::Entity);
    assert!(sim.w.person(follower).move_to.is_some());
    sim.step();
    assert!(matches!(sim.w.person(follower).pace, Pace::Walk | Pace::Crawl));
}
