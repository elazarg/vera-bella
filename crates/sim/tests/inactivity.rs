//! End checks use the same snapshots regardless of replay logging.
use rb_core::{c2::Trigger, events::Event, person::Busy, V2};
use rb_data::scenario::{Cond, End};
use rb_sim::{end, scenario::{find, Kind, Scenario, ScenarioConfig}, stats::Outcome, Sim};
use std::sync::Arc;

fn fixture() -> (Sim, Scenario) {
    let mut sc = find("drill-squad-us").unwrap();
    let mut w = (sc.build)(&ScenarioConfig::default(), &(sc.terrain)());
    for p in &mut w.persons {
        p.kit.weapon = None;
        p.kit.second = None;
        p.kit.grenades = 0;
        p.kit.smoke_grenades = 0;
    }
    sc.kind = Kind::Meeting;
    sc.run_on_s = 0.;
    sc.ends = Some(Arc::new(vec![End {
        label: "deadline", result: "time_limit", when: vec![Cond::TimeUp], run_on_s: 0.,
    }]));
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.stats.first_shot_t = Some(0.);
    (sim, sc)
}

fn check(sim: &mut Sim, sc: &Scenario, t: f64) -> Option<Outcome> {
    sim.w.t = t;
    end(sim, sc, 5000.)
}

#[test]
fn only_after_contact_even_if_people_are_speaking() {
    for verbose in [true, false] {
        let (mut sim, sc) = fixture();
        sim.w.log.verbose = verbose;
        sim.stats.first_shot_t = None;
        assert_eq!(check(&mut sim, &sc, 800.), None);
        sim.stats.first_shot_t = Some(801.);
        assert_eq!(check(&mut sim, &sc, 801.), None);
        sim.w.persons[0].busy = Busy::Speaking { until: 1102. };
        assert_eq!(check(&mut sim, &sc, 1100.), None);
        assert_eq!(check(&mut sim, &sc, 1101.), Some(Outcome::Inactive));
        assert_eq!(sim.end_met.as_ref().unwrap().label, "inactive_after_contact");
    }
}

#[test]
fn tiny_movement_or_event_restarts_the_clock() {
    let (mut sim, sc) = fixture();
    assert_eq!(check(&mut sim, &sc, 1.), None);
    sim.w.persons[0].pos = sim.w.persons[0].pos + V2::new(0.01, 0.);
    assert_eq!(check(&mut sim, &sc, 301.), None);
    let who = sim.w.persons[0].id;
    sim.w.log.push(Event::Succession { t: 600., unit: sim.w.persons[0].unit, new_leader: who });
    assert_eq!(check(&mut sim, &sc, 601.), None);
    sim.w.persons[0].out_of_action = true;
    assert_eq!(check(&mut sim, &sc, 901.), None);
    assert_eq!(check(&mut sim, &sc, 1201.), Some(Outcome::Inactive));
}

#[test]
fn future_timetable_protects_the_wait_and_execution() {
    let (mut sim, sc) = fixture();
    let unit = sim.w.persons[0].unit;
    rb_sim::scenario::give_order(&mut sim.w, unit, rb_core::c2::Task::Halt, false);
    sim.w.unit_mut(unit).orders.last_mut().unwrap().trigger = Trigger::AtTime(900.);
    for t in [1., 501., 900., 1199.] { assert_eq!(check(&mut sim, &sc, t), None); }
    assert_eq!(check(&mut sim, &sc, 1200.), Some(Outcome::Inactive));
}

#[test]
fn scripted_outcomes_and_deadlines_have_priority() {
    let (mut sim, mut sc) = fixture();
    assert_eq!(check(&mut sim, &sc, 4700.), None);
    assert_eq!(check(&mut sim, &sc, 5000.), Some(Outcome::TimeLimit));
    assert_eq!(sim.end_met.as_ref().unwrap().label, "deadline");
    sim.end_met = None;
    sc.ends = Some(Arc::new(vec![End {
        label: "delayed", result: "withdrew", when: vec![Cond::After(900.)], run_on_s: 60.,
    }]));
    for t in [1., 400., 900., 959.] { assert_eq!(check(&mut sim, &sc, t), None); }
    assert_eq!(check(&mut sim, &sc, 960.), Some(Outcome::Withdrew));
}

#[test]
fn delayed_health_events_veto_only_within_the_remaining_horizon() {
    use rb_core::body::{Mechanism, Region, Wound};
    let (mut sim, sc) = fixture();
    sim.w.persons[0].body.wounds.push(Wound {
        region: Region::ArmL, mechanism: Mechanism::Blunt, ais: 4, bleed_ml_s: 1.,
        haemostasis: 0., inflicted_at: 0., energy_j: 0., dressed: false,
    });
    let initial = sim.w.persons[0].body.blood_ml;
    let events = sim.w.log.events.len();
    assert_eq!(check(&mut sim, &sc, 0.), None);
    assert_eq!(check(&mut sim, &sc, 300.), None);
    assert_eq!(sim.w.persons[0].body.blood_ml, initial);
    assert_eq!(sim.w.log.events.len(), events);
    assert!(!sim.w.persons[0].body.dead);
    sim.w.t = 600.;
    assert_eq!(end(&mut sim, &sc, 610.), Some(Outcome::Inactive));
}
