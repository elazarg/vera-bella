use rb_core::body::Gait;
use rb_core::control::{Act, Controller, Observation};
use rb_core::person::Pace;
use rb_core::{PersonId, V2};
use rb_sim::experiment::Experiment;
use rb_sim::scenario::{find, ScenarioConfig};
use rb_sim::stats::Outcome;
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

fn transfer_exercise() -> (Experiment, Sim) {
    let sc = find("drill-casualty-transfer").unwrap();
    let cfg = ScenarioConfig { seed: 1, time_limit_s: 90.0, ..Default::default() };
    let exercise = Experiment::resolve(&sc, &cfg, false, &Default::default());
    let sim = exercise.sim(&(sc.terrain)(), false);
    (exercise, sim)
}

fn finish_transfer(exercise: &Experiment, sim: &mut Sim) -> Outcome {
    loop {
        exercise.step(sim);
        sim.w.log.events.clear();
        if Experiment::end_check_due(sim) {
            if let Some(outcome) = rb_sim::end(sim, &exercise.sc, exercise.cfg.time_limit_s) {
                return outcome;
            }
        }
    }
}

#[test]
fn transfer_succeeds_when_bearer_sets_patient_down_at_post() {
    let (exercise, mut sim) = transfer_exercise();
    assert_eq!(finish_transfer(&exercise, &mut sim), Outcome::AttackerTookObjective);
    assert_eq!(sim.end_met.as_ref().unwrap().label, "Aid Post arrival");
    assert!(sim.w.person(PersonId(1)).pos.dist_le(exercise.sc.objective, 0.5));
}

#[test]
fn refused_pickup_does_not_count_as_delivery() {
    let (exercise, mut sim) = transfer_exercise();
    let patient = V2::new(16.0, 26.0);
    sim.w.person_mut(PersonId(1)).pos = patient;
    assert_eq!(finish_transfer(&exercise, &mut sim), Outcome::TimeLimit);
    assert!(sim.w.person(PersonId(0)).pos.dist_le(exercise.sc.objective, 0.5));
    assert_eq!(sim.w.person(PersonId(1)).pos, patient);
    assert_eq!(sim.end_met.as_ref().unwrap().label, "transfer incomplete");
}

#[test]
fn a_pickup_and_early_release_do_not_count_as_delivery() {
    let (exercise, mut sim) = transfer_exercise();
    while sim.w.t < 4.0 { exercise.step(&mut sim); }
    sim.apply(PersonId(0), Act::Carry(None));
    let dropped_at = sim.w.person(PersonId(1)).pos;
    assert_eq!(finish_transfer(&exercise, &mut sim), Outcome::TimeLimit);
    assert!(sim.w.person(PersonId(0)).pos.dist_le(exercise.sc.objective, 0.5));
    assert_eq!(sim.w.person(PersonId(1)).pos, dropped_at);
}

#[test]
fn proximity_to_aid_post_alone_does_not_satisfy_default_outcome() {
    let (mut exercise, mut sim) = transfer_exercise();
    exercise.sc.ends = None;
    for person in &mut sim.w.persons {
        person.pos = exercise.sc.objective;
    }
    // End checks cannot infer a pickup from either participant's position.
    assert_eq!(rb_sim::outcome(&sim, &exercise.sc, 0.0), Some(Outcome::TimeLimit));
}
