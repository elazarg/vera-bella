//! Isolate a single crew from the 1973 pack so the only reason for
//! motion is leaving a knocked-out vehicle and sheltering behind it.
use rb_core::person::{Pace, Posture};
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::V2;
use rb_sim::Sim;
use std::sync::OnceLock;

fn crew(kind: &str, at: V2, ground: Terrain) -> Sim {
    static SCENARIO: OnceLock<rb_data::scenario::ScenarioDef> = OnceLock::new();
    let mut def = SCENARIO.get_or_init(|| {
        let pack = rb_data::builtin("1973").unwrap();
        rb_sim::pack::select(pack).unwrap();
        rb_data::scenario::all(pack).into_iter().map(Result::unwrap)
            .find(|s| s.name == "valley-of-tears-crisis").unwrap()
    }).clone();
    let mut tank = def.platforms.into_iter().find(|p| p.ty == kind).unwrap();
    tank.orders.clear();
    tank.at = at;
    tank.facing = 0.0;
    def.platforms = vec![tank];
    let mut w = rb_sim::scenario_data::world(&def, &Default::default(), &ground);
    w.platforms[0].knocked_out = true;
    for p in &mut w.persons {
        p.belief.under_fire_at = Some(0.0);
        p.belief.threat_bearing = Some(0.0);
    }
    let controllers = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), controllers);
    sim.policy.enabled = false;
    sim
}

#[test]
fn crew_take_separate_cover_and_wait_for_fire_to_slacken_before_crawling() {
    let at = V2::new(140.0, 60.0);
    for kind in ["Centurion Sho't Kal", "T-55"] {
        let mut sim = crew(kind, at, Terrain::flat(200.0, 120.0, 2.0));
        while sim.w.t < 25.0 { sim.step(); }
        let men = &sim.w.persons;
        assert_eq!(men.len(), 4);
        for (i,p) in men.iter().enumerate() {
            assert!(sim.w.aboard_of(p.id).is_none());
            assert_eq!(p.posture, Posture::Prone);
            assert!(p.move_to.is_none(), "{kind} {:?} still moving from {:?}", p.id, p.pos);
            assert!((p.pos.x - at.x + 4.0).abs() < 0.5 && (p.pos.y - at.y).abs() < 1.8, "{kind} {:?}", p.pos);
            for q in &men[..i] {
                assert!(p.pos.dist(q.pos) > 0.6, "{kind} {:?} overlaps {:?}", p.pos, q.pos);
            }
        }
        while sim.w.t < 44.9 { sim.step(); }
        assert!(sim.w.persons.iter().all(|p| p.move_to.is_none()));
        while sim.w.t < 47.0 { sim.step(); }
        for (i,p) in sim.w.persons.iter().enumerate() {
            assert_eq!(p.pace, Pace::Crawl);
            let goal = p.move_to.unwrap();
            assert!((goal.x - at.x + 100.0).abs() < 0.01);
            for q in &sim.w.persons[..i] { assert!(goal.dist(q.move_to.unwrap()) >= 0.89); }
        }
    }
}

#[test]
fn differing_threat_bearings_do_not_fold_the_shelter_positions_together() {
    let at = V2::new(60.0, 60.0);
    let mut sim = crew("Centurion Sho't Kal", at, Terrain::flat(120.0, 120.0, 2.0));
    // The middle two bearings put naive offsets of ±0.45 m on top of one another.
    for (p,bearing) in sim.w.persons.iter_mut().zip([-0.32, -0.11, 0.11, 0.32]) {
        p.belief.threat_bearing = Some(bearing);
    }
    while sim.w.t < 25.0 { sim.step(); }
    for (i,p) in sim.w.persons.iter().enumerate() {
        assert_eq!(p.posture, Posture::Prone);
        assert!(p.pos.x < at.x - 2.8);
        for q in &sim.w.persons[..i] { assert!(p.pos.dist(q.pos) > 0.6); }
    }
    while sim.w.t < 47.0 { sim.step(); }
    for p in &sim.w.persons {
        let to = p.move_to.unwrap();
        assert!(sim.w.terrain.contains(to));
        assert_eq!(to.x, 0.0);
    }
}

#[test]
fn simultaneous_exits_use_free_ground_along_the_hull_at_a_wall_or_map_edge() {
    for y in [2.0, 40.0] {
        let mut ground = Terrain::flat(100.0, 100.0, 2.0);
        if y > 2.0 {
            ground.add_wall(Wall { a: V2::new(40.0, y-2.4), b: V2::new(60.0, y-2.4),
                material: Material::Stone, thickness_m: 0.3, height_m: 3.0 });
        }
        let mut sim = crew("Centurion Sho't Kal", V2::new(50.0, y), ground);
        // Both men with six-second exits have to use the same side.
        while sim.w.t < 5.9 { sim.step(); }
        assert!(sim.w.aboard.iter().all(Option::is_some));
        while sim.w.t < 6.3 { sim.step(); }
        let out: Vec<_> = sim.w.persons.iter().filter(|p| sim.w.aboard_of(p.id).is_none()).collect();
        assert_eq!(out.len(), 2);
        assert!(out.iter().all(|p| p.pos.y > y+2.0 && sim.w.terrain.contains(p.pos)));
        assert!(out[0].pos.dist(out[1].pos) >= 0.99);
    }
}
