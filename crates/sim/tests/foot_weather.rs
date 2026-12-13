//! A single walking group on a flat, empty field. The weather change is
//! applied after aggregation so an old cached speed cannot mask a mismatch.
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
