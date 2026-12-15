use rb_core::body::Gait;
use rb_core::control::{Act, Controller, Observation};
use rb_core::events::Event;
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
    care_exercise("drill-casualty-transfer")
}

fn care_exercise(name: &str) -> (Experiment, Sim) {
    let sc = find(name).unwrap();
    let cfg = ScenarioConfig { seed: 1, time_limit_s: 90.0, ..Default::default() };
    let exercise = Experiment::resolve(&sc, &cfg, false, &Default::default());
    let sim = exercise.sim(&(sc.terrain)(), false);
    (exercise, sim)
}

#[test]
fn team_transports_one_patient_with_shared_load_and_joint_setdown() {
    let (exercise, mut sim) = care_exercise("drill-team-patient-transfer");
    let [bearer, assistant, patient] = [PersonId(0), PersonId(1), PersonId(2)];
    assert_eq!(sim.controllers[assistant.0 as usize].kind(), "assistant bearer");
    assert!(sim.w.persons.iter().all(|p| {
        p.kit.weapon.is_none() && p.kit.second.is_none() && p.kit.grenades == 0 && p.kit.smoke_grenades == 0
    }));
    let initial = [bearer, assistant].map(|p| sim.w.person(p).kit.carried_kg);
    assert_eq!(sim.litter_patient(), Some(patient));
    let half_patient = (sim.w.person(patient).physio.mass_kg + 6.8) / 2.0;
    while sim.w.t < 4.0 { exercise.step(&mut sim); }
    assert_load(&sim, bearer, initial[0] + half_patient);
    assert_load(&sim, assistant, initial[1] + half_patient);

    let outcome = loop {
        if let Some(outcome) = exercise.advance(&mut sim) { break outcome }
    };
    assert_eq!(outcome, Outcome::AttackerTookObjective);
    assert!(sim.w.person(patient).pos.dist_le(exercise.sc.objective, 0.5));
    assert_load(&sim, bearer, initial[0]);
    assert_load(&sim, assistant, initial[1]);
    let releases: Vec<_> = sim.w.log.events.iter().filter_map(|event| match *event {
        Event::CasualtyCarry { t, carrier, patient: who, carrying: false } if who == patient => Some((t, carrier)),
        _ => None,
    }).collect();
    assert!(matches!(releases.as_slice(), [(a, first), (b, second)] if a == b && *first == bearer && *second == assistant));
}

#[test]
fn team_handover_requires_the_assistant_to_carry() {
    let (exercise, mut sim) = care_exercise("drill-team-patient-transfer");
    let initial = sim.w.person(PersonId(2)).pos;
    sim.w.person_mut(PersonId(1)).pos = V2::new(23.0, 20.0);
    assert_eq!(finish_transfer(&exercise, &mut sim), Outcome::TimeLimit);
    assert_eq!(sim.w.person(PersonId(2)).pos, initial);
    assert_eq!(sim.end_met.as_ref().unwrap().label, "transfer incomplete");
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

#[test]
fn rigid_litter_keeps_both_handles_and_waits_for_a_slower_partner() {
    let (exercise, mut sim) = care_exercise("drill-team-patient-transfer");
    let [rear, front, patient] = [PersonId(0), PersonId(1), PersonId(2)];
    let origin = sim.w.person(patient).pos;
    let mut last_moving = 0.0;
    let mut first_moving = None;
    // Deliberately slow one bearer. The other must never stretch the litter.
    sim.w.person_mut(front).body.capacities.mobility = 0.65;
    loop {
        let outcome = exercise.advance(&mut sim);
        let [a, b, p] = [rear, front, patient].map(|id| sim.w.person(id));
        assert!((a.pos.dist(b.pos) - 2.2).abs() < 1e-7);
        assert!(p.pos.dist_le((a.pos + b.pos) * 0.5, 1e-7));
        assert!(a.vel.dist_le(b.vel, 1e-7));
        if p.vel.len() > 0.01 {
            first_moving.get_or_insert(sim.w.t);
            last_moving = sim.w.t;
        }
        if let Some(end) = outcome { assert_eq!(end, Outcome::AttackerTookObjective); break }
    }
    let events: Vec<_> = sim.w.log.events.iter().filter_map(|e| match e {
        Event::CasualtyCarry { t, carrier, .. } if *carrier == rear => Some(*t),
        _ => None,
    }).collect();
    assert_eq!(events.len(), 2);
    assert!(first_moving.unwrap() - events[0] >= 1.14);
    assert!(events[1] - last_moving >= 0.99);
    assert!(sim.w.person(patient).pos.dist(origin) >= 23.5);
}

#[test]
fn misaligned_handles_cannot_teleport_the_patient() {
    let (exercise, mut sim) = care_exercise("drill-team-patient-transfer");
    let initial = sim.w.person(PersonId(2)).pos;
    sim.w.person_mut(PersonId(1)).pos = initial + V2::new(0., 1.4);
    assert_eq!(finish_transfer(&exercise, &mut sim), Outcome::TimeLimit);
    assert_eq!(sim.w.person(PersonId(2)).pos, initial);
    assert_eq!(sim.w.person(PersonId(1)).pos, initial + V2::new(0., 1.4));
}

#[test]
fn deadline_before_pickup_ends_even_a_guarded_transfer() {
    let (mut exercise, mut sim) = care_exercise("drill-team-patient-transfer");
    // Exercise the runtime guard independently of pack validation.
    for rule in std::sync::Arc::make_mut(exercise.sc.ends.as_mut().unwrap()) {
        rule.result = "attacker_took_objective";
    }
    exercise.cfg.time_limit_s = 1.0;
    let end = (0..20).find_map(|_| exercise.advance(&mut sim));
    assert_eq!(end, Some(Outcome::TimeLimit));
    assert_eq!(sim.w.t, 1.0);
}

#[test]
fn airlift_waits_for_the_litter_then_for_the_hospital() {
    use rb_sim::airlift::Phase::*;
    let (exercise, mut sim) = care_exercise("drill-airlift");
    let patient = sim.litter_patient().unwrap();
    assert!(sim.airlift().unwrap().events.is_empty());
    let mut was_aboard = false;
    let result = loop {
        let end = exercise.advance(&mut sim);
        let f = sim.airlift().unwrap();
        if f.aboard() {
            was_aboard = true;
            assert!(sim.w.arrivals.held(patient.0 as usize));
            assert!(!sim.w.arrivals.pending());
            assert!(end.is_none());
        } else if f.phase() != Some(Delivered) {
            assert!(!sim.w.arrivals.held(patient.0 as usize));
        }
        if let Some(result) = end { break result }
        sim.w.log.events.clear();
    };
    assert!(was_aboard);
    assert_eq!(result, Outcome::AttackerTookObjective);
    let f = sim.airlift().unwrap();
    assert_eq!(f.events.iter().map(|e| e.1).collect::<Vec<_>>(),
        [Requested, Dispatched, Approach, Landed, Loading, Boarded, Departing, Outbound, Delivered]);
    let time = |phase| f.events.iter().find(|e| e.1 == phase).unwrap().0;
    assert!(time(Loading) > time(Landed) + 1.5);
    assert_eq!(time(Boarded) - time(Loading), f.load_s());
    assert_eq!(time(Delivered) - time(Outbound), 5.0);
    assert_eq!(f.available_again_s, Some(time(Delivered) + 30.0));
    assert!(f.track.windows(2).all(|p| p[0].t < p[1].t && p[0].y <= p[1].y));
    assert!(f.track.first().unwrap().y < 0.0 && f.track.last().unwrap().y > sim.w.terrain.depth_m());
    for p in f.track.iter().filter(|p| p.t >= time(Landed) && p.t <= time(Departing)) {
        assert_eq!((p.y, p.altitude), (f.pad.y, 0.0));
    }
    let (again, _) = exercise.run(&(exercise.sc.terrain)(), false, false);
    assert_eq!(f.events, again.airlift().unwrap().events);
    assert_eq!(f.track, again.airlift().unwrap().track);
}

#[test]
fn a_delayed_flight_waits_for_release_and_a_cancelled_one_never_appears() {
    use rb_sim::airlift::Phase::*;
    let (exercise, _) = care_exercise("drill-airlift");
    let terrain = (exercise.sc.terrain)();
    let (delayed, _) = exercise.with_seed(7).run(&terrain, false, false);
    let f = delayed.airlift().unwrap();
    assert_eq!(f.events[1..3], [(4.0, Delayed), (22.0, Dispatched)]);
    assert_eq!(f.phase(), Some(Delivered));
    let release = delayed.w.log.events.iter().find_map(|e| match e {
        Event::CasualtyCarry { t, carrying: false, .. } => Some(*t),
        _ => None,
    }).unwrap();
    assert!(release < f.events.iter().find(|e| e.1 == Landed).unwrap().0);

    let (cancelled, _) = exercise.with_seed(2).run(&terrain, false, false);
    let f = cancelled.airlift().unwrap();
    assert_eq!(f.phase(), Some(Cancelled));
    assert!(f.track.is_empty() && f.available_again_s.is_none());
    assert!(cancelled.w.person(f.patient).pos.dist_le(exercise.sc.objective, 0.5));
    assert!(!cancelled.w.arrivals.held(f.patient.0 as usize));
    assert_eq!(cancelled.end_met.as_ref().unwrap().label, "Handover incomplete");
}

#[test]
fn no_airlift_credit_for_a_missing_patient_or_short_horizon() {
    use rb_sim::airlift::Phase::*;
    let (mut exercise, mut sim) = care_exercise("drill-airlift");
    sim.w.person_mut(PersonId(1)).pos = V2::new(40.0, 20.0);
    assert_eq!(finish_transfer(&exercise, &mut sim), Outcome::TimeLimit);
    assert_eq!(sim.airlift().unwrap().phase(), Some(Landed));
    for (limit, phase) in [(10.0, Approach), (33.0, Loading), (45.0, Departing), (54.0, Outbound)] {
        exercise.cfg.time_limit_s = limit;
        let mut sim = exercise.sim(&(exercise.sc.terrain)(), false);
        assert_eq!(finish_transfer(&exercise, &mut sim), Outcome::TimeLimit);
        assert_eq!(sim.airlift().unwrap().phase(), Some(phase));
        assert!(sim.airlift().unwrap().track.iter().all(|p| p.t <= limit));
    }
}
