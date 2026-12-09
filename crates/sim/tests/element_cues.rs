//! P9, element-level perception of friends (docs/05 §12): the leader of an Element sees the
//! other Elements of his side as groups (`Percept::SawElement`, `Belief::elements`), not man by
//! man; a man at Entity fidelity still sees the men of a nearby Element one by one.
use rb_core::org::Fidelity;
use rb_core::UnitId;
use rb_sim::scenario::ScenarioConfig;

#[test]
fn elements_see_elements_as_groups() {
    let sc = rb_sim::scenario::find("march").unwrap();
    let t = (sc.terrain)();
    let w = (sc.build)(&ScenarioConfig { seed: 3, ..Default::default() }, &t);
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    while sim.w.t < 300.0 { sim.step(); }
    assert!(sim.w.units.iter().all(|u| u.fidelity == Fidelity::Element));
    let now = sim.w.t;
    // 1st Squad of the first platoon and its neighbours.
    let (sq, other) = (UnitId(1), UnitId(2));
    let l = sim.w.unit_leader(sq).unwrap();
    let b = &sim.w.person(l).belief;
    let m = b.elements.iter().find(|e| e.unit == other).expect("the next squad seen as a group");
    let carried = sim.w.unit(other).members.iter().filter(|&&p| Some(p) != sim.w.unit_leader(other)).count();
    assert_eq!(m.strength as usize, carried, "its men other than its leader");
    assert!(now - m.at <= 2.5, "seen at the element rate: {:.1} s ago", now - m.at);
    assert!(m.extent_m > 1.0 && m.extent_m < 60.0, "extent {:.1} m", m.extent_m);
    // Its men are not read one by one any more (their marks are older than the coarsening);
    // its leader, a man who perceives and decides, is.
    let ol = sim.w.unit_leader(other).unwrap();
    assert!(b.friend(ol).is_some_and(|f| now - f.at <= 2.5), "the other leader read as a man");
    for &p in sim.w.unit(other).members.iter().filter(|&&p| p != ol) {
        assert!(b.friend(p).is_none_or(|f| now - f.at > 60.0), "man {} of the other squad read one by one", p.0);
    }
    // Refine 1st Squad by a focus: its men, at Entity fidelity, read the next squad's men one by one.
    sim.set_focus(vec![rb_sim::fidelity::Focus { at: sim.w.person(l).pos, radius_m: 1.0 }]);
    for _ in 0..40 { sim.step(); }
    assert_eq!(sim.w.unit(sq).fidelity, Fidelity::Entity);
    assert_eq!(sim.w.unit(other).fidelity, Fidelity::Element);
    let now = sim.w.t;
    let lp = sim.w.person(l).pos;
    let near: Vec<_> = sim.w.unit(other).members.iter().copied().filter(|&p| p != ol && sim.w.person(p).pos.dist(lp) < 60.0).collect(); // (the squads march 60 m apart)
    assert!(!near.is_empty());
    let b = &sim.w.person(l).belief;
    for p in near { assert!(b.friend(p).is_some_and(|f| now - f.at <= 2.5), "man {} within 60 m read as a man", p.0); }
}
