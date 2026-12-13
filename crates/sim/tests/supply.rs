//! Ammunition passed from man to man (rb-sim kernel `supply`, `Act::TakeRounds`; docs/53 §2).
use rb_core::control::{Act, Controller, Observation};
use rb_core::person::Busy;
use rb_core::{PersonId, V2};
use rb_sim::scenario::{find, ScenarioConfig};
use rb_sim::Sim;

#[derive(Default)]
struct Idle;
impl Controller for Idle {
    fn step(&mut self, _: &Observation) -> Vec<Act> { Vec::new() }
    fn kind(&self) -> &'static str { "idle" }
}

/// Three riflemen of one side of the US squad drill, side by side 1 m apart.
fn fixture() -> (Sim, [PersonId; 3]) {
    let scenario = find("drill-squad-us").unwrap();
    let w = (scenario.build)(&ScenarioConfig::default(), &(scenario.terrain)());
    let controllers = w.persons.iter().map(|_| Box::<Idle>::default() as Box<dyn Controller>).collect();
    let mut sim = Sim::new(w, rb_sim::default_models(), controllers);
    sim.policy.enabled = false;
    let side = sim.w.persons[0].side;
    let ty = |s: &Sim, p: PersonId| s.w.person(p).kit.weapon.as_ref().map(|w| w.ty);
    let first = sim.w.persons.iter().find(|p| p.side == side && p.kit.weapon.is_some()).unwrap().id;
    let t0 = ty(&sim, first);
    let same: Vec<PersonId> = sim.w.persons.iter().filter(|p| p.side == side && p.kit.weapon.as_ref().map(|w| w.ty) == t0).map(|p| p.id).collect();
    assert!(same.len() >= 3, "three men with the same weapon");
    let ids = [same[0], same[1], same[2]];
    let pos = sim.w.person(ids[0]).pos;
    for (i, id) in ids.iter().enumerate() {
        sim.w.person_mut(*id).pos = pos + V2::new(i as f64, 0.0);
    }
    (sim, ids)
}

fn rounds(sim: &Sim, p: PersonId) -> u32 { sim.w.person(p).kit.weapon.as_ref().map_or(0, |w| w.loaded + w.spare) }
fn set(sim: &mut Sim, p: PersonId, loaded: u32, spare: u32) {
    let w = sim.w.person_mut(p).kit.weapon.as_mut().unwrap();
    w.loaded = loaded;
    w.spare = spare;
}

#[test]
fn takes_all_of_a_casualtys_rounds_and_is_busy() {
    let (mut sim, [a, b, _]) = fixture();
    set(&mut sim, a, 2, 0);
    set(&mut sim, b, 8, 40);
    sim.w.person_mut(b).body.dead = true;
    let kg = sim.w.person(a).kit.carried_kg;
    sim.apply(a, Act::TakeRounds { from: b, n: 1000, s: 30.0 });
    assert_eq!(rounds(&sim, a), 50);
    assert_eq!(rounds(&sim, b), 0);
    assert!(sim.w.person(a).kit.carried_kg > kg, "the mass moves with the rounds");
    assert!(matches!(sim.w.person(a).busy, Busy::Reloading { until } if (until - sim.w.t - 30.0).abs() < 1e-9));
}

#[test]
fn takes_no_more_than_asked() {
    let (mut sim, [a, b, _]) = fixture();
    set(&mut sim, a, 0, 0);
    set(&mut sim, b, 8, 40);
    sim.w.person_mut(b).body.dead = true;
    sim.apply(a, Act::TakeRounds { from: b, n: 10, s: 0.0 });
    assert_eq!(rounds(&sim, a), 10);
    assert_eq!(rounds(&sim, b), 38);
}

#[test]
fn an_able_comrade_levels_from_his_spare() {
    let (mut sim, [a, b, _]) = fixture();
    set(&mut sim, a, 0, 10);
    set(&mut sim, b, 8, 82);
    sim.apply(a, Act::TakeRounds { from: b, n: 1000, s: 0.0 });
    // half the difference: (90 - 10) / 2 = 40, from his spare only
    assert_eq!(rounds(&sim, a), 50);
    assert_eq!(rounds(&sim, b), 50);
    assert_eq!(sim.w.person(b).kit.weapon.as_ref().unwrap().loaded, 8);
}

#[test]
fn refused_out_of_reach_busy_or_from_an_able_enemy() {
    let (mut sim, [a, b, c]) = fixture();
    set(&mut sim, a, 0, 0);
    set(&mut sim, c, 8, 80);
    // c is 2 m away: within reach; move him to 5 m
    let p = sim.w.person(a).pos;
    sim.w.person_mut(c).pos = p + V2::new(5.0, 0.0);
    sim.apply(a, Act::TakeRounds { from: c, n: 10, s: 0.0 });
    assert_eq!(rounds(&sim, a), 0);
    // b has nothing to spare (no surplus over a): nothing to take
    set(&mut sim, b, 0, 0);
    sim.apply(a, Act::TakeRounds { from: b, n: 10, s: 0.0 });
    assert_eq!(rounds(&sim, a), 0);
    // an able enemy: never
    let other = sim.w.persons.iter().find(|q| q.side != sim.w.person(a).side).map(|q| q.id);
    if let Some(e) = other {
        sim.w.person_mut(e).pos = p + V2::new(1.0, 1.0);
        sim.apply(a, Act::TakeRounds { from: e, n: 10, s: 0.0 });
        assert_eq!(rounds(&sim, a), 0);
    }
}

#[test]
fn a_carrier_hands_over_his_issue() {
    let (mut sim, [a, b, _]) = fixture();
    set(&mut sim, a, 8, 400);
    set(&mut sim, b, 2, 0);
    sim.apply(a, Act::GiveRounds { to: b, n: 48, s: 30.0 });
    assert_eq!(rounds(&sim, b), 50);
    assert_eq!(rounds(&sim, a), 360);
    assert!(matches!(sim.w.person(a).busy, Busy::Reloading { .. }));
    // busy: the next is refused
    sim.apply(a, Act::GiveRounds { to: b, n: 48, s: 30.0 });
    assert_eq!(rounds(&sim, b), 50);
}
