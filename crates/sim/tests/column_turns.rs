//! P9, column turns (docs/05 §12): an Element whose route bends keeps its men on the leader's
//! track (each turns where the leader turned) instead of refining at every bend, and agrees with
//! the all-fine run on where the men are and how tired they get.
//!
//! The doctrine has no multi-leg route task yet, so every squad leader of the company march is
//! given one here: his own Soldier controller decides as usual, and each move he decides on is
//! sent to the next turning point of a dog-leg (45° right after 500 m, 200 m on, then back onto
//! his own destination, a turn of about 48° left) until the last one is passed. His men follow
//! him by their own doctrine in the fine run and by the column model in the coarse one (both
//! turns are beyond the 34° that refined a unit before). The platoon HQs keep their own doctrine.
use rb_core::control::{Act, Controller, Observation};
use rb_core::V2;
use rb_sim::scenario::ScenarioConfig;

/// A leader's controller with a route: the moves it decides on go to the next turning point.
struct Route { inner: Box<dyn Controller>, legs: Vec<V2>, points: Vec<V2>, k: usize, last: Option<Act> }

impl Controller for Route {
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        if self.points.is_empty() {
            let mut at = obs.me.pos;
            for &l in &self.legs { at = at + l; self.points.push(at); }
        }
        let k0 = self.k;
        while self.k < self.points.len() && obs.me.pos.dist(self.points[self.k]) < 5.0 { self.k += 1; }
        let mut acts = self.inner.step(obs);
        for a in acts.iter() { if matches!(a, Act::Move { .. }) { self.last = Some(a.clone()); } }
        let on_route = self.k < self.points.len();
        if let Some(&wp) = self.points.get(self.k) {
            for a in acts.iter_mut() { if let Act::Move { to, .. } = a { *to = wp; } }
        }
        // A turning point passed: on to the next one, or (the last passed) where he was going.
        if self.k != k0 && obs.me.moving_to.is_some() && !acts.iter().any(|a| matches!(a, Act::Move { .. })) {
            match (on_route, &self.last) {
                (true, _) => acts.push(Act::Move { to: self.points[self.k], pace: obs.me.pace }),
                (false, Some(a)) => acts.push(a.clone()),
                _ => {}
            }
        }
        acts
    }
    fn kind(&self) -> &'static str { self.inner.kind() }
    fn reason(&self) -> &str { self.inner.reason() }
}

/// (mean position of each unit's men, mean fatigue, mean energy) at `until`, and the run.
fn march(seed: u64, lod: bool, until: f64) -> (Vec<V2>, f64, f64, rb_sim::Sim) {
    let sc = rb_sim::scenario::find("march").unwrap();
    let t = (sc.terrain)();
    let w = (sc.build)(&ScenarioConfig { seed, ..Default::default() }, &t);
    let legs = vec![V2::new(0.0, 500.0), V2::from_angle(std::f64::consts::FRAC_PI_4) * 200.0];
    let leaders: Vec<_> = (0..w.units.len()).filter(|&u| w.units[u].echelon == rb_core::org::Echelon::Squad)
        .filter_map(|u| w.unit_leader(rb_core::UnitId(u as u32))).collect();
    let ctrls = rb_sim::default_controllers(&w).into_iter().enumerate().map(|(i, c)| {
        if leaders.iter().any(|l| l.0 as usize == i) { Box::new(Route { inner: c, legs: legs.clone(), points: vec![], k: 0, last: None }) as Box<dyn Controller> } else { c }
    }).collect();
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = lod;
    while sim.w.t < until { sim.step(); }
    let w = &sim.w;
    let centres = w.units.iter().filter(|u| !u.members.is_empty()).map(|u| {
        let s = u.members.iter().fold(V2::ZERO, |a, &m| a + w.person(m).pos);
        s * (1.0 / u.members.len() as f64)
    }).collect();
    let n = w.persons.len() as f64;
    let fat = w.persons.iter().map(|p| p.physio.fatigue).sum::<f64>() / n;
    let kj = w.persons.iter().map(|p| p.physio.energy_kj).sum::<f64>() / n;
    (centres, fat, kj, sim)
}

#[test]
fn column_turns_stay_coarse_and_agree_with_fine() {
    let (mut worst, mut mean, mut dfat, mut dkj) = (0.0f64, 0.0, 0.0, 0.0);
    let seeds = [1u64, 2];
    // The four marches on threads of their own; the sums below are taken in seed order.
    let runs: Vec<_> = std::thread::scope(|s| {
        let hs: Vec<_> = seeds.iter().flat_map(|&seed| [true, false].map(|lod| s.spawn(move || {
            let (c, f, k, sim) = march(seed, lod, 1000.0);
            let share = sim.lod.element_man_s / (sim.w.t * sim.w.persons.len() as f64);
            (c, f, k, format!("{:?}", sim.lod.refined), sim.lod.refined.is_empty(), share)
        }))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (i, &seed) in seeds.iter().enumerate() {
        let (cc, fc, kc, refined, none_refined, share) = runs[2 * i].clone();
        let (cf, ff, kf, ..) = runs[2 * i + 1].clone();
        assert!(none_refined, "seed {seed}: no refinement at the bends: {refined}");
        assert!(share > 0.8, "seed {seed}: element share {share:.2}");
        for (a, b) in cc.iter().zip(&cf) { let d = a.dist(*b); worst = worst.max(d); mean += d / (cc.len() * seeds.len()) as f64; }
        dfat += (fc - ff) / seeds.len() as f64;
        dkj += (kc - kf) / seeds.len() as f64;
    }
    println!("column turns, coarse minus fine at 1000 s: unit centres {mean:.2} m mean, {worst:.2} m worst; fatigue {dfat:+.3}; energy {dkj:+.1} kJ per man");
    assert!(mean < 3.0 && worst < 8.0, "unit centres: mean {mean:.2} m, worst {worst:.2} m");
    assert!(dfat.abs() < 0.08, "fatigue {dfat:+.3}");
    assert!(dkj.abs() < 15.0, "energy {dkj:+.1} kJ per man");
}
