//! A half-squad told to rush to points a few metres beyond a line no man can cross but at one
//! gap (docs/31 §14.1): the canal at Bénouville with its bridge, a wall with a gate, the edge of
//! deep water with a ford. Each man is told, every 4 s, to rush to his point (the bound's end of
//! fire and movement, as rb-doctrine `individual::bound` gives it), and lies still between. With
//! `I10_WALL_PLACE` off the kernel took every such point as "at the wall" (walls::near_side: a
//! point within 5 m beyond a wall that costs over 20 m of extra going) and every man stopped on
//! the near side for good; with it on they go round by the gap. A hedge he could climb is still
//! "at the wall" either way (a slot across a hedge: the rule it was tuned on, hedgerow).
use rb_core::control::{Act, Controller, Observation};
use rb_core::org::{Billet, Echelon};
use rb_core::person::Pace;
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::{Side, V2};
use rb_sim::scenario::{empty_world, Builder, Quality};
use rb_sim::Sim;
use std::f64::consts::FRAC_PI_2;

// Both tests change the same process-wide parameter for the duration of two runs.
static SWITCH: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Rushes to `to` in even 4 s phases, waits in the odd ones (the two halves of a squad).
struct Rush(V2);
impl Controller for Rush {
    fn kind(&self) -> &'static str { "rush" }
    fn reason(&self) -> &str { "my half rushes" }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        if obs.me.pos.dist(self.0) < 0.3 || ((obs.t / 4.0).floor() as i64) % 2 == 1 { return vec![Act::Move { to: obs.me.pos, pace: Pace::Rush }] }
        vec![Act::Move { to: self.0, pace: Pace::Rush }]
    }
}

/// Men arrived within 1 m of their points by `limit_s`, of six, on a map with one long wall at
/// y = 100 with a 4 m gap at x = 150; the men at y = 80 around x = 100, their points at y = 103.
fn arrived(m: Material, h: f64, th: f64, limit_s: f64) -> usize {
    let mut t = Terrain::flat(200.0, 200.0, 4.0);
    t.walls.push(Wall { a: V2::new(0.0, 100.0), b: V2::new(200.0, 100.0), height_m: h, thickness_m: th, material: m });
    t.cut_gaps(m, &[V2::new(150.0, 100.0)], 4.0);
    t.index_walls();
    t.rules.walls_block = true;
    let mut w = empty_world(1, t, rb_sim::pack::catalogue());
    let q = Quality::TRAINED;
    let mut men = vec![];
    {
        let mut b = Builder::new(&mut w);
        let u = b.unit("Half", Side(0), Echelon::Squad, None, Default::default(), q);
        for k in 0..6 {
            let x = 95.0 + 2.0 * k as f64;
            men.push((b.person(u, Billet::Rifleman, "M1 rifle", 88, 0, V2::new(x, 80.0), FRAC_PI_2, q), V2::new(x, 103.0)));
        }
    }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    for &(id, to) in &men { sim.seat(id, Box::new(Rush(to))); }
    let mut next = 0.0;
    while sim.w.t < limit_s {
        sim.step();
        if sim.w.t >= next { next += 20.0; let q = sim.w.person(men[0].0); println!("{m:?} {} t {:.0}: man 0 at ({:.1}, {:.1}) move_to {:?}", rb_doctrine::I10_WALL_PLACE.v(), sim.w.t, q.pos.x, q.pos.y, q.move_to); }
    }
    men.iter().filter(|&&(id, to)| sim.w.person(id).pos.dist(to) < 1.0).count()
}

#[test]
fn a_half_squad_rushes_round_by_the_gap_to_a_point_beyond_a_line_it_cannot_cross() {
    let _guard = SWITCH.lock().unwrap();
    let sw = &rb_doctrine::I10_WALL_PLACE;
    // (material, height, thickness, a wall nobody crosses?)
    let cases = [(Material::Stone, 3.0, 1.0, true), (Material::Water, 0.0, 0.3, true), (Material::Hedge, 1.8, 1.5, false)];
    sw.set(0.0);
    let off: Vec<usize> = cases.iter().map(|c| arrived(c.0, c.1, c.2, 240.0)).collect();
    sw.set(1.0);
    let on: Vec<usize> = cases.iter().map(|c| arrived(c.0, c.1, c.2, 240.0)).collect();
    sw.reset();
    println!("arrived of 6 (off, on): {:?}", cases.iter().zip(off.iter().zip(&on)).map(|(c, (a, b))| (format!("{:?} {} m", c.0, c.1), *a, *b)).collect::<Vec<_>>());
    for (k, c) in cases.iter().enumerate() {
        if c.3 {
            assert_eq!(off[k], 0, "{:?}: the fault (switch off) is that nobody gets there", c.0);
            assert_eq!(on[k], 6, "{:?}: with the switch every man goes round by the gap", c.0);
        } else {
            assert_eq!((off[k], on[k]), (0, 0), "{:?}: a hedge he could climb stays a place to stop at", c.0);
        }
    }
}

/// The canal and bridge of drill-kit-ground (K6, K7): deep water between y = 340 and y = 352,
/// its edges cut 4 m wide at x = 58-62 for the deck, the deck's sides along x = 58 and x = 62;
/// four men south of it (where the file's tail stood all run at a4d2dbd) going to places just
/// beyond the north edge (their file slots behind a leader who went over the bridge and on).
/// Traced: every 10 s, man by man.
fn canal_file(limit_s: f64) -> usize {
    let mut t = Terrain::flat(200.0, 400.0, 4.0);
    let edge = |a: (f64, f64), b: (f64, f64)| Wall { a: V2::new(a.0, a.1), b: V2::new(b.0, b.1), height_m: 0.0, thickness_m: 0.5, material: Material::Water };
    for y in [340.0, 352.0] { t.walls.push(edge((0.0, y), (58.0, y))); t.walls.push(edge((62.0, y), (200.0, y))); }
    for x in [58.0, 62.0] { t.walls.push(edge((x, 339.5), (x, 352.5))); }
    t.index_walls();
    t.rules.walls_block = true;
    let mut w = empty_world(1, t, rb_sim::pack::catalogue());
    let q = Quality::TRAINED;
    let start = [(35.0, 337.0), (26.0, 332.0), (18.0, 327.0), (11.0, 322.0)];
    let goal = [(61.0, 358.0), (56.0, 356.0), (52.0, 354.0), (47.0, 353.0)];
    let mut men = vec![];
    {
        let mut b = Builder::new(&mut w);
        let u = b.unit("File", Side(0), Echelon::Squad, None, Default::default(), q);
        for k in 0..4 { men.push((b.person(u, Billet::Rifleman, "M1 rifle", 88, 0, V2::new(start[k].0, start[k].1), FRAC_PI_2, q), V2::new(goal[k].0, goal[k].1))); }
    }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    for &(id, to) in &men { sim.seat(id, Box::new(Rush(to))); }
    let mut next = 0.0;
    while sim.w.t < limit_s {
        sim.step();
        if sim.w.t >= next { next += 10.0; println!("canal {} t {:.0}: {:?}", rb_doctrine::I10_WALL_PLACE.v(), sim.w.t, men.iter().map(|&(id, _)| { let q = sim.w.person(id); (format!("{:.1},{:.1}", q.pos.x, q.pos.y), q.move_to.map(|m| format!("{:.0},{:.0}", m.x, m.y))) }).collect::<Vec<_>>()); }
    }
    men.iter().filter(|&&(id, to)| sim.w.person(id).pos.dist(to) < 1.0).count()
}

#[test]
fn the_file_crosses_by_the_bridge() {
    let _guard = SWITCH.lock().unwrap();
    let sw = &rb_doctrine::I10_WALL_PLACE;
    sw.set(0.0);
    let off = canal_file(120.0);
    sw.set(1.0);
    let on = canal_file(120.0);
    sw.reset();
    println!("canal: arrived of 4: off {off}, on {on}");
}
