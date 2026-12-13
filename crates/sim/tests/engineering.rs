//! A lane through mines is its party's task (docs/20 §15): when the man at it falls, the next of
//! the party takes it up from its head; and a unit at such a task is not gathered into an
//! Element, which would stop it (Merville, docs/56 §5.3).
use rb_core::engineering::Work;
use rb_core::org::Fidelity;
use rb_sim::scenario::{find, ScenarioConfig};
use rb_sim::Sim;

fn probe_path(seed: u64) -> Sim {
    let sc = find("drill-mine-probe-path").unwrap();
    let w = (sc.build)(&ScenarioConfig { seed, ..Default::default() }, &(sc.terrain)());
    let ctrls = rb_sim::default_controllers(&w);
    Sim::new(w, rb_sim::default_models(), ctrls)
}

/// The man clearing and where his lane began, once he is `m` metres along it (by 1,500 s).
fn clearing(sim: &mut Sim, m: f64) -> (usize, rb_core::V2) {
    while sim.w.t < 1500.0 {
        sim.step();
        for (i, w) in sim.w.eng.work.iter().enumerate() {
            if let Some(Work::Clear { start, .. }) = w { if sim.w.persons[i].pos.dist(*start) >= m { return (i, *start) } }
        }
    }
    panic!("nobody {m} m along a lane by 1500 s");
}

#[test]
fn the_party_takes_up_the_lane_of_its_fallen_prodder() {
    let mut sim = probe_path(1);
    let (i, start) = clearing(&mut sim, 4.0);
    let head = sim.w.persons[i].pos;
    let t0 = sim.w.t;
    sim.w.persons[i].body.dead = true;
    // the next man of the party is at the head and probing within a few minutes
    let heir = loop {
        sim.step();
        if let Some(j) = (0..sim.w.persons.len()).find(|&j| j != i && matches!(sim.w.eng.work.get(j).copied().flatten(), Some(Work::Clear { .. }))) { break j }
        assert!(sim.w.t < t0 + 600.0, "nobody took up the lane in 600 s");
    };
    // (the nearest man of the party is sent up it `TAKE_UP_S` after the fall; the others' own
    // ways do not run up a lane that ends in mines)
    let t1 = sim.w.t;
    assert!(t1 - t0 >= rb_core::engineering::TAKE_UP_S, "taken up {:.0} s after the fall, before the delay", t1 - t0);
    let Some(Work::Clear { start: s1, .. }) = sim.w.eng.work[heir] else { unreachable!() };
    assert!(s1.dist(start) < 0.01, "the lane goes on from where it began: {s1:?} vs {start:?}");
    assert!(sim.w.persons[heir].pos.dist(head) <= 2.5, "he took it up at its head");
    assert!(sim.w.eng.left.iter().any(|l| l.taken && l.by.0 as usize == i));
    // and it goes on past the head
    while sim.w.t < t1 + 600.0 { sim.step(); }
    let along = (sim.w.persons[heir].pos - start).dot((head - start).norm());
    assert!(along > head.dist(start) + 2.0, "the lane went on: {along:.1} m along, the head at {:.1} m", head.dist(start));
}

#[test]
fn a_unit_at_a_lane_is_not_gathered_into_an_element() {
    let mut sim = probe_path(1);
    let (i, _) = clearing(&mut sim, 1.0);
    let u = sim.w.persons[i].unit;
    // every condition for coarsening met but the task: steady, quiet, nobody near
    let force = |sim: &mut Sim| { let t = sim.w.t; for s in sim.lod.steady_since.iter_mut() { *s = t - 1e4; } rb_sim::fidelity::apply(sim); };
    force(&mut sim);
    assert_eq!(sim.w.unit(u).fidelity, Fidelity::Entity, "a unit at a lane stays fine");
    assert!(matches!(sim.w.eng.work[i], Some(Work::Clear { .. })), "and the lane goes on");
    // the same unit with no task coarsens (the guard is what held it)
    for w in sim.w.eng.work.iter_mut() { *w = None; }
    sim.w.eng.left.clear();
    force(&mut sim);
    assert_eq!(sim.w.unit(u).fidelity, Fidelity::Element, "without the task it would have coarsened");
}
