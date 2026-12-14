//! Walking groups on level and sloping ground. Conditions can change after
//! aggregation without the group receiving another order.
use rb_core::org::Fidelity;
use rb_core::person::Pace;
use rb_core::terrain::Terrain;
use rb_core::world::Ground;
use rb_core::{UnitId, V2};
use rb_sim::fidelity::{element_step, switch};
use rb_sim::kernel::weather::foot_f;
use rb_sim::scenario::ScenarioConfig;

#[test]
fn walking_track_observes_current_ground() {
    let sc = rb_sim::scenario::find("drill-squad-ger").unwrap();
    let t = Terrain::flat(600.0, 1000.0, 5.0);
    let mut w = (sc.build)(
        &ScenarioConfig {
            seed: 1,
            ..Default::default()
        },
        &t,
    );
    let u = UnitId(0);
    let leader = w.unit_leader(u).unwrap();
    for p in &mut w.persons {
        p.move_to = Some(p.pos + V2::new(0.0, 150.0));
        p.pace = Pace::Walk;
    }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    switch(&mut sim, u, Fidelity::Element);
    let dry = sim.w.unit(u).element.as_ref().unwrap().speed;
    assert!(dry > 0.0);
    for ground in [
        Ground::Normal,
        Ground::Wet,
        Ground::Mud,
        Ground::Dusty,
        Ground::Normal,
    ] {
        sim.w.weather.ground = ground;
        let before = sim.w.person(leader).pos;
        let factor = foot_f(&sim.w.weather);
        element_step(&mut sim, 0.5);
        assert_eq!(sim.w.unit(u).fidelity, Fidelity::Element);
        let v = (sim.w.person(leader).pos - before).len() / 0.5;
        assert!(
            (v - dry * factor).abs() < 1e-8,
            "{ground:?}: {v} vs {}",
            dry * factor
        );
    }
}

/// The head of the column is on level ground while the next walker is
/// climbing a 10% grade. No change in the march order during this test.
fn split_grade() -> (rb_sim::Sim, rb_core::PersonId, rb_core::PersonId) {
    let sc = rb_sim::scenario::find("drill-squad-ger").unwrap();
    let mut ground = Terrain::flat(600., 1000., 5.);
    for j in 0..ground.ny {
        for i in 0..ground.nx {
            let k = j * ground.nx + i;
            ground.height_m[k] = j.min(18) as f32 * 0.5;
        }
    }
    let mut w = (sc.build)(&ScenarioConfig::default(), &ground);
    let u = UnitId(0);
    let head = w.unit_leader(u).unwrap();
    let next = *w.unit(u).members.iter().find(|&&id| id != head).unwrap();
    for p in &mut w.persons {
        p.pos = V2::new(300., if p.id == head { 110. } else { 80. - p.id.0 as f64 });
        p.move_to = Some(p.pos + V2::new(0., 150.));
        p.pace = Pace::Walk;
    }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    switch(&mut sim, u, Fidelity::Element);
    (sim, head, next)
}

#[test]
fn follower_pays_for_the_grade_under_their_own_feet() {
    let (mut sim, head, next) = split_grade();
    let p = sim.w.person(next);
    let start = p.pos;
    let old = p.physio.energy_kj;
    let grade = sim.w.terrain.slope(start, V2::new(0., 1.));
    assert!((grade - 0.1).abs() < 1e-8);
    let level = rb_sim::kernel::base_speed(Pace::Walk) * rb_sim::physique::speed_factor(p, Pace::Walk);
    let expected = level * (-3.5 * grade).exp();
    let work = rb_sim::physique::metabolic_w(p, expected, grade * 100., false) / 1000.;
    element_step(&mut sim, 1.);
    let p = sim.w.person(next);
    assert!((sim.w.person(head).pos.y - 110.).abs() > 0.5);
    assert!((p.pos.dist(start) - expected).abs() < 1e-8, "travel {} m, expected {expected}", p.pos.dist(start));
    assert!((p.physio.energy_kj - old - work).abs() < 1e-8);
}

#[test]
fn fatigue_changes_leader_speed_without_another_order() {
    let (mut sim, head, _) = split_grade();
    let p = sim.w.person_mut(head);
    p.physio.fatigue = 0.8;
    let start = p.pos;
    let expected = rb_sim::kernel::base_speed(Pace::Walk) * rb_sim::physique::speed_factor(p, Pace::Walk);
    element_step(&mut sim, 1.);
    let p = sim.w.person(head);
    assert!((p.pos.dist(start) - expected).abs() < 1e-8, "travel {} m, expected {expected}", p.pos.dist(start));
}

#[test]
fn a_new_leader_keeps_their_position() {
    let (mut sim, head, next) = split_grade();
    sim.w.person_mut(head).out_of_action = true;
    assert_eq!(sim.w.unit_leader(UnitId(0)), Some(next));
    let start = sim.w.person(next).pos;
    element_step(&mut sim, 1.);
    assert_eq!(sim.w.person(next).pos, start);
    assert_eq!(sim.w.unit(UnitId(0)).fidelity, Fidelity::Entity);
}
