//! The sight cache keys on the terrain's version (docs/09 WP 3.1): a wall moved in place, with
//! the wall count unchanged, still invalidates it.
use crate::fixtures::*;
use crate::HumanSenses;
use rb_core::person::Posture;
use rb_core::ports::SensesModel;
use rb_core::terrain::{Material, Wall};
use rb_core::{PersonId, V2};

#[test]
fn a_wall_moved_in_place_drops_the_cached_sight_line() {
    let mut w = pair(1, 200.0, Posture::Standing);
    w.persons[1].vel = V2::new(0.0, 1.4);
    // a wall well off the line of sight
    w.terrain.walls.push(Wall { a: V2::new(250.0, 800.0), b: V2::new(250.0, 950.0), height_m: 3.0, thickness_m: 0.5, material: Material::Brick });
    w.terrain.index_walls();
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    for _ in 0..200 {
        s.perceive(&w, &[], 0.5, &mut out);
        if s.is_tracking(PersonId(0), PersonId(1)) { break }
        w.t += 0.5; w.tick += 5;
    }
    assert!(s.is_tracking(PersonId(0), PersonId(1)));
    // moved across the line, same count of walls
    w.terrain.alter_wall(0, |wl| { wl.a = V2::new(250.0, 400.0); wl.b = V2::new(250.0, 600.0); });
    assert_eq!(w.terrain.walls.len(), 1);
    w.t += 0.5; w.tick += 5;
    s.perceive(&w, &[], 0.5, &mut out);
    assert!(!s.is_tracking(PersonId(0), PersonId(1)));
}
