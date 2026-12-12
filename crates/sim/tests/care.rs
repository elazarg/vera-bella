use rb_core::body::Gait;
use rb_core::control::{Act, Controller, Observation};
use rb_core::person::Pace;
use rb_core::{PersonId, V2};
use rb_sim::scenario::{find, ScenarioConfig};
use rb_sim::Sim;

#[derive(Default)]
struct Once(Vec<Act>);
impl Controller for Once {
    fn step(&mut self, _: &Observation) -> Vec<Act> { std::mem::take(&mut self.0) }
    fn kind(&self) -> &'static str { "once" }
}

fn fixture() -> (Sim, [PersonId; 3]) {
    let scenario = find("drill-squad-us").unwrap();
    let w = (scenario.build)(&ScenarioConfig::default(), &(scenario.terrain)());
    let controllers = w.persons.iter().map(|_| Box::<Once>::default() as Box<dyn Controller>).collect();
    let mut sim = Sim::new(w, rb_sim::default_models(), controllers);
    sim.policy.enabled = false;
    let side = sim.w.persons[0].side;
    let mut team = sim.w.persons.iter().filter(|p| p.side == side).map(|p| p.id);
    let ids = [team.next().unwrap(), team.next().unwrap(), team.next().unwrap()];
    let [first, second, patient] = ids;
    let pos = sim.w.person(patient).pos;
    sim.w.person_mut(first).pos = pos + V2::new(0.0, -0.8);
    sim.w.person_mut(second).pos = pos + V2::new(0.0, 0.8);
    (sim, ids)
}

fn assert_load(sim: &Sim, who: PersonId, kg: f64) {
    assert!((sim.w.person(who).kit.carried_kg - kg).abs() < 1e-9);
}

#[test]
fn explicit_carry_shares_load_and_moves_patient() {
    let (mut sim, [first, second, patient]) = fixture();
    let first_load = sim.w.person(first).kit.carried_kg;
    let second_load = sim.w.person(second).kit.carried_kg;
    let pos = sim.w.person(patient).pos;
    let mass = sim.w.person(patient).physio.mass_kg;

    sim.apply(first, Act::Carry(Some(patient)));
    assert_load(&sim, first, first_load);
    sim.w.person_mut(patient).body.capacities.down(0.3);
    sim.controllers[first.0 as usize] = Box::new(Once(vec![Act::Carry(Some(patient))]));
    sim.step();
    assert_load(&sim, first, first_load + mass);
    sim.apply(first, Act::Carry(Some(patient)));
    assert_load(&sim, first, first_load + mass);
    sim.apply(second, Act::Carry(Some(patient)));
    assert_load(&sim, first, first_load + mass / 2.0);
    assert_load(&sim, second, second_load + mass / 2.0);

    for carrier in [first, second] {
        sim.apply(carrier, Act::Move { to: sim.w.person(carrier).pos + V2::new(8.0, 0.0), pace: Pace::Walk });
    }
    for _ in 0..20 {
        sim.step();
    }
    let midpoint = (sim.w.person(first).pos + sim.w.person(second).pos) * 0.5;
    assert!(sim.w.person(patient).pos.dist(midpoint) < 1e-9);
    assert!(pos.dist(midpoint) > 0.1);

    sim.apply(first, Act::Carry(None));
    assert_load(&sim, first, first_load);
    assert_load(&sim, second, second_load + mass);
    sim.w.person_mut(second).body.capacities.gait = Gait::Immobile;
    sim.step();
    assert_load(&sim, second, second_load);
    assert_eq!(sim.w.person(patient).vel, V2::ZERO);
}
