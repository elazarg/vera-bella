//! Men on foot among walls they cannot climb (docs/36): the routing drills. Each case is a
//! handful of men on flat ground with one obstacle, each man walking at the quick pace to a
//! point beyond it (or following a place in a line that moves on past it, as a formed body
//! does). The men are driven by a scripted controller, so what is measured is the body finding
//! its way (kernel `walls`, rb-core `nav`), not any doctrine. Measures, against the same men on
//! the same ground with walls that do not block: every man arrives; his time against the
//! straight-line time; the longest a man stands still while not at his point.
//!
//! The table (`cargo test -p rb-sim --test walls_routing -- --nocapture`) is docs/36 §3.
use rb_core::control::{Act, Controller, Observation};
use rb_core::org::Echelon;
use rb_core::org::Billet;
use rb_core::person::Pace;
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::{Side, V2};
use rb_sim::scenario::{empty_world, Builder, Quality};
use rb_sim::Sim;
use std::f64::consts::FRAC_PI_2;

/// Where a man is to be at time t.
#[derive(Clone, Copy)]
enum Goal {
    /// A fixed point.
    At(V2),
    /// A place in a line moving north at `v` m/s from `p0`, stopping at `y_end`.
    Slot { p0: V2, v: f64, y_end: f64 },
}
impl Goal {
    fn at(&self, t: f64) -> V2 {
        match *self {
            Goal::At(p) => p,
            Goal::Slot { p0, v, y_end } => V2::new(p0.x, (p0.y + v * t).min(y_end)),
        }
    }
    fn end(&self) -> V2 { self.at(1e9) }
}

struct Go(Goal);
impl Controller for Go {
    fn kind(&self) -> &'static str { "go" }
    fn reason(&self) -> &str { "goes" }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let to = self.0.at(obs.t);
        if obs.me.pos.dist(to) < 0.3 { return vec![] }
        vec![Act::Move { to, pace: Pace::Quick }]
    }
}

fn wall(a: (f64, f64), b: (f64, f64), h: f64, th: f64, m: Material) -> Wall {
    Wall { a: V2::new(a.0, a.1), b: V2::new(b.0, b.1), height_m: h, thickness_m: th, material: m }
}
fn stone(a: (f64, f64), b: (f64, f64), h: f64, th: f64) -> Wall { wall(a, b, h, th, Material::Stone) }
fn outline(pts: &[(f64, f64)], h: f64, th: f64) -> Vec<Wall> {
    (0..pts.len()).map(|k| stone(pts[k], pts[(k + 1) % pts.len()], h, th)).collect()
}

struct Case { name: &'static str, walls: Vec<Wall>, gaps: Vec<(V2, f64)>, men: Vec<(V2, Goal)>, limit_s: f64 }

/// A case whose men are traced every 5 s (debugging).
const TRACE: Option<&str> = None;

/// Per man: (arrival time or None, longest stand-still away from his point, s).
fn run(c: &Case, block: bool) -> Vec<(Option<f64>, f64)> {
    let mut t = Terrain::flat(200.0, 200.0, 4.0);
    for w in &c.walls { t.walls.push(w.clone()); }
    for &(p, wd) in &c.gaps { t.cut_gaps(Material::Stone, &[p], wd); }
    t.index_walls();
    t.rules.walls_block = block;
    let mut w = empty_world(1, t, rb_sim::pack::catalogue());
    let q = Quality::TRAINED;
    let mut ids = vec![];
    {
        let mut b = Builder::new(&mut w);
        let u = b.unit("Men", Side(0), Echelon::Squad, None, Default::default(), q);
        for &(p, _) in &c.men { ids.push(b.person(u, Billet::Rifleman, "M1 rifle", 88, 0, p, FRAC_PI_2, q)); }
    }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    for (k, &id) in ids.iter().enumerate() { sim.seat(id, Box::new(Go(c.men[k].1))); }
    let n = ids.len();
    let mut arrived: Vec<Option<f64>> = vec![None; n];
    let (mut still, mut still_max) = (vec![0.0f64; n], vec![0.0f64; n]);
    let mut last: Vec<V2> = ids.iter().map(|&id| sim.w.person(id).pos).collect();
    let mut since = 0.0;
    while sim.w.t < c.limit_s && arrived.iter().any(|a| a.is_none()) {
        sim.step();
        since += sim.w.dt;
        if since < 0.999 { continue }
        // once a second: moved under 0.1 m while his point is more than 1 m off
        let trace = block && TRACE.is_some_and(|v| c.name.starts_with(v));
        for (k, &id) in ids.iter().enumerate() {
            let p = sim.w.person(id).pos;
            if trace && (sim.w.t as i64) % 5 == 0 { let q = sim.w.person(id); println!("trace {} t {:.0} man {k} at ({:.2}, {:.2}) vel ({:.2}, {:.2}) move_to {:?}", c.name, sim.w.t, p.x, p.y, q.vel.x, q.vel.y, q.move_to); }
            let goal = c.men[k].1;
            if arrived[k].is_none() && p.dist(goal.end()) < 1.0 { arrived[k] = Some(sim.w.t); }
            if arrived[k].is_none() && p.dist(last[k]) < 0.1 * since && p.dist(goal.at(sim.w.t)) > 1.0 { still[k] += since; still_max[k] = still_max[k].max(still[k]); } else { still[k] = 0.0; }
            last[k] = p;
        }
        since = 0.0;
    }
    arrived.into_iter().zip(still_max).collect()
}

/// (men, arrived, mean and worst time against the straight walk, longest stand-still s).
fn measure(c: &Case) -> (usize, usize, f64, f64, f64) {
    let free = run(c, false);
    let walled = run(c, true);
    let n = c.men.len();
    let mut ratios = vec![];
    for k in 0..n {
        if let (Some(a), Some(b)) = (walled[k].0, free[k].0) { ratios.push(a / b); }
    }
    let arrived = ratios.len();
    let mean = if arrived > 0 { ratios.iter().sum::<f64>() / arrived as f64 } else { f64::NAN };
    let worst = ratios.iter().cloned().fold(f64::NAN, f64::max);
    let still = walled.iter().map(|w| w.1).fold(0.0, f64::max);
    (n, arrived, mean, worst, still)
}

/// A file of men abreast at x0.. spaced `dx`, at y, each going to (x, y_to).
fn abreast(n: usize, x0: f64, dx: f64, y: f64, y_to: f64) -> Vec<(V2, Goal)> {
    (0..n).map(|k| { let x = x0 + dx * k as f64; (V2::new(x, y), Goal::At(V2::new(x, y_to))) }).collect()
}
/// A rank of `n` men abreast `dx` apart centred on x = 100, at y0, whose places move north at
/// `v` m/s and stop at y_end.
fn line(n: usize, dx: f64, y0: f64, v: f64, y_end: f64) -> Vec<(V2, Goal)> {
    (0..n).map(|k| { let x = 100.0 + dx * (k as f64 - 0.5 * (n as f64 - 1.0)); let p = V2::new(x, y0); (p, Goal::Slot { p0: p, v, y_end }) }).collect()
}

/// Four buildings of Le Grand Chemin (Brécourt), as tools/osm-crop writes them (OSM ways
/// 224103342, 224103966, 224104175, 224103828; stone walls 6 m high, 0.6 m thick, no doors),
/// moved by (-430, -920) onto the drill field. Two share a wall (a terrace).
fn village() -> Vec<Wall> {
    let sh = |p: (f64, f64)| (p.0 - 430.0, p.1 - 920.0);
    let houses: [&[(f64, f64)]; 4] = [
        &[(531.9, 1025.3), (526.7, 1029.3), (522.6, 1024.0), (527.8, 1020.0)],
        &[(522.6, 1024.0), (519.6, 1020.4), (525.0, 1016.3), (527.8, 1020.0)],
        &[(514.0, 1020.2), (508.8, 1014.1), (526.2, 1001.0), (530.4, 1006.1)],
        &[(543.2, 1040.2), (540.1, 1043.3), (536.8, 1040.0), (540.1, 1037.0)],
    ];
    houses.iter().flat_map(|h| outline(&h.iter().map(|&p| sh(p)).collect::<Vec<_>>(), 6.0, 0.6)).collect()
}

fn cases() -> Vec<Case> {
    vec![
        Case { name: "short wall, open ends", walls: vec![stone((90.0, 100.0), (110.0, 100.0), 3.0, 0.6)], gaps: vec![], men: abreast(6, 96.0, 1.6, 80.0, 120.0), limit_s: 120.0 },
        Case { name: "closed outline (house 12x8)", walls: outline(&[(94.0, 96.0), (106.0, 96.0), (106.0, 104.0), (94.0, 104.0)], 6.0, 0.6), gaps: vec![], men: abreast(6, 97.0, 1.2, 80.0, 120.0), limit_s: 120.0 },
        Case { name: "thick wall met end-on", walls: vec![stone((100.0, 92.0), (100.0, 108.0), 2.5, 3.0)], gaps: vec![], men: abreast(6, 98.5, 0.6, 80.0, 120.0), limit_s: 120.0 },
        Case { name: "L, inside the corner", walls: vec![stone((80.0, 100.0), (110.0, 100.0), 3.0, 0.6), stone((110.0, 100.0), (110.0, 80.0), 3.0, 0.6)], gaps: vec![], men: abreast(6, 96.0, 1.6, 88.0, 120.0), limit_s: 150.0 },
        Case { name: "U, a dead end", walls: vec![stone((85.0, 100.0), (115.0, 100.0), 3.0, 0.6), stone((85.0, 100.0), (85.0, 75.0), 3.0, 0.6), stone((115.0, 100.0), (115.0, 75.0), 3.0, 0.6)], gaps: vec![], men: abreast(6, 96.0, 1.6, 90.0, 120.0), limit_s: 150.0 },
        Case { name: "long wall, 1.2 m gap 50 m off", walls: vec![stone((0.0, 100.0), (200.0, 100.0), 3.0, 0.6)], gaps: vec![(V2::new(150.0, 100.0), 1.2)], men: abreast(6, 96.0, 1.6, 80.0, 120.0), limit_s: 200.0 },
        Case { name: "low wall 1 m (climbed)", walls: vec![stone((0.0, 100.0), (200.0, 100.0), 1.0, 0.6)], gaps: vec![], men: abreast(6, 96.0, 1.6, 80.0, 120.0), limit_s: 120.0 },
        Case { name: "village block (4 OSM houses)", walls: village(), gaps: vec![], men: abreast(8, 82.0, 4.0, 70.0, 135.0), limit_s: 200.0 },
        Case { name: "line past a rock (across)", walls: vec![stone((99.2, 100.0), (100.8, 100.0), 2.5, 3.0)], gaps: vec![], men: line(12, 0.9, 70.0, 1.2, 130.0), limit_s: 150.0 },
        Case { name: "line past a rock (end-on)", walls: vec![stone((100.0, 98.5), (100.0, 101.5), 2.5, 1.6)], gaps: vec![], men: line(12, 0.9, 70.0, 1.2, 130.0), limit_s: 150.0 },
        Case { name: "line past a short wall (8 m)", walls: vec![stone((96.0, 100.0), (104.0, 100.0), 3.0, 0.6)], gaps: vec![], men: line(12, 0.9, 70.0, 1.2, 130.0), limit_s: 150.0 },
    ]
}

#[test]
fn men_on_foot_get_round_walls_they_cannot_climb() {
    let cs = cases();
    let rows: Vec<_> = std::thread::scope(|s| {
        let hs: Vec<_> = cs.iter().map(|c| s.spawn(move || measure(c))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!("| drill | men | arrived | time / straight (mean, worst) | longest stand-still, s |");
    println!("|---|---|---|---|---|");
    for (c, r) in cs.iter().zip(&rows) {
        println!("| {} | {} | {} | {:.2}, {:.2} | {:.0} |", c.name, r.0, r.1, r.2, r.3, r.4);
    }
    for (c, r) in cs.iter().zip(&rows) {
        assert_eq!(r.1, r.0, "{}: {} of {} arrived", c.name, r.1, r.0);
        assert!(r.4 <= 5.0, "{}: a man stood {:.0} s away from his point", c.name, r.4);
    }
}
