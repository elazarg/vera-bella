//! P9 and WP 3.2 (review of b2c6ed5, finding 2): on a map where walls block, a unit carried as
//! an Element must not walk its men through a wall that stops them as men. A lone squad walks
//! north in file across open ground toward a stone wall it cannot climb (3 m high, 200 m long,
//! across its route 300 m on, open at both ends); it has room to coarsen on the approach. With
//! level of detail on it must spend time coarse and refine at the wall; with it on or off no
//! man's step may cross the solid segment.
use rb_core::geom::seg_intersect;
use rb_core::terrain::{Material, Wall};
use rb_core::V2;
use rb_sim::scenario::ScenarioConfig;

const WALL_A: V2 = V2 { x: 200.0, y: 400.0 };
const WALL_B: V2 = V2 { x: 400.0, y: 400.0 };

/// (element man-seconds, refinements by trigger, steps through the wall, the leader's furthest y).
fn walk(lod: bool, until: f64) -> (f64, String, usize, f64) {
    let sc = rb_sim::scenario::find("drill-squad-ger").unwrap();
    let mut t = (sc.terrain)();
    t.rules.walls_block = true;
    t.add_wall(Wall { a: WALL_A, b: WALL_B, height_m: 3.0, thickness_m: 0.5, material: Material::Stone });
    assert!(t.walls[0].climb_s().is_none(), "the wall cannot be climbed");
    let mut w = (sc.build)(&ScenarioConfig { seed: 1, ..Default::default() }, &t);
    // Only the first order of the drill's timetable (move off in file to the far end): no
    // formation change refines the squad on the approach.
    for u in w.units.iter_mut() { u.orders.truncate(1); }
    for p in w.persons.iter_mut() { p.belief.orders.truncate(1); }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = lod;
    let mut through = 0;
    let mut top = f64::MIN;
    while sim.w.t < until {
        let before: Vec<V2> = sim.w.persons.iter().map(|p| p.pos).collect();
        sim.step();
        for (a, p) in before.iter().zip(&sim.w.persons) {
            if seg_intersect(*a, p.pos, WALL_A, WALL_B).is_some() { through += 1; }
            top = top.max(p.pos.y);
        }
    }
    (sim.lod.element_man_s, format!("{:?}", sim.lod.refined), through, top)
}

#[test]
fn an_element_does_not_carry_its_men_through_a_wall_they_cannot_climb() {
    let ((el, refined, through_lod, top_lod), (el_fine, _, through_fine, top_fine)) = std::thread::scope(|s| {
        let a = s.spawn(|| walk(true, 600.0));
        let b = s.spawn(|| walk(false, 600.0));
        (a.join().unwrap(), b.join().unwrap())
    });
    assert!(el > 0.0, "the squad coarsened on the approach (element man-s {el})");
    assert_eq!(el_fine, 0.0);
    assert_eq!(through_fine, 0, "no man walks through the wall (fine)");
    assert_eq!(through_lod, 0, "no man is carried through the wall (level of detail on; refined {refined})");
    assert!(refined.contains("\"wall\""), "refined at the wall: {refined}");
    // Both reached it (and stopped short of it: their destination is far beyond).
    assert!(top_lod > 390.0 && top_fine > 390.0, "at the wall: {top_lod:.0} / {top_fine:.0} m");
}
