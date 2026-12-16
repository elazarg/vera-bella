//! The captor's half of being taken (rb-sim `kernel/capture.rs`, docs/65 §65.18.3): a man who
//! cannot walk is taken by an able enemy within reach once no friend of his is at hand.
use rb_core::body::Gait;
use rb_core::control::{Act, Controller, Observation};
use rb_core::events::Event;
use rb_core::{PersonId, Side, V2};
use rb_sim::scenario::{find, ScenarioConfig};
use rb_sim::Sim;

#[derive(Default)]
struct Idle;
impl Controller for Idle {
    fn step(&mut self, _: &Observation) -> Vec<Act> { vec![] }
    fn kind(&self) -> &'static str { "idle" }
}

/// The wounded man, an enemy `enemy_m` from him and a friend `friend_m` from him (the rest of
/// the drill's men far off).
fn run(enemy_m: f64, friend_m: f64) -> (Sim, PersonId) {
    let scenario = find("drill-squad-us").unwrap();
    let w = (scenario.build)(&ScenarioConfig::default(), &(scenario.terrain)());
    let controllers = w.persons.iter().map(|_| Box::<Idle>::default() as Box<dyn Controller>).collect();
    let mut sim = Sim::new(w, rb_sim::default_models(), controllers);
    sim.policy.enabled = false;
    let ids: Vec<PersonId> = sim.w.persons.iter().map(|p| p.id).collect();
    let at = sim.w.person(ids[0]).pos;
    for (k, &id) in ids.iter().enumerate().skip(3) {
        sim.w.person_mut(id).pos = at + V2::new(500.0 + 3.0 * k as f64, 500.0);
    }
    let (hurt, enemy, friend) = (ids[0], ids[1], ids[2]);
    let side = sim.w.person(hurt).side;
    sim.w.person_mut(friend).side = side;
    sim.w.person_mut(enemy).side = Side(1 - side.0.min(1));
    sim.w.person_mut(hurt).body.capacities.gait = Gait::Immobile;
    sim.w.person_mut(enemy).pos = at + V2::new(enemy_m, 0.0);
    sim.w.person_mut(friend).pos = at + V2::new(0.0, friend_m);
    let n = (6.0 / sim.w.dt).ceil() as usize;
    for _ in 0..n {
        sim.w.person_mut(enemy).pos = at + V2::new(enemy_m, 0.0);
        sim.w.person_mut(friend).pos = at + V2::new(0.0, friend_m);
        sim.step();
    }
    (sim, hurt)
}

#[test]
fn helpless_man_is_taken_by_an_enemy_at_his_side() {
    let (sim, hurt) = run(5.0, 200.0);
    assert!(sim.w.person(hurt).out_of_action, "taken");
    assert!(sim.w.log.events.iter().any(|e| matches!(e, Event::Surrendered { who, .. } if *who == hurt)));
    let (sim, hurt) = run(30.0, 200.0);
    assert!(!sim.w.person(hurt).out_of_action, "the enemy has not reached him");
    let (sim, hurt) = run(5.0, 20.0);
    assert!(!sim.w.person(hurt).out_of_action, "a friend is still at hand: the ground is not the enemy's");
}
