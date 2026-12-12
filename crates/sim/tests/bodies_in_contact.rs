//! Bodies in contact, the second part (docs/41 §10-§11, kernel `bodyspace`): the fallen take up
//! ground (a man walking over a body is slowed and may trip) and the press (the weight of the
//! men pushing from behind reaches the front man, who then cannot lift his arms and may be
//! knocked down). One test function: the switches are process-wide tunables.
use rb_core::control::{Act, Controller, Observation};
use rb_core::org::{Billet, Echelon};
use rb_core::person::{Pace, Posture};
use rb_core::terrain::Terrain;
use rb_core::{PersonId, Side, V2};
use rb_senses::params as k;
use rb_sim::scenario::{empty_world, Builder, Quality};
use rb_sim::Sim;

/// Walks to a point (re-sent every step, so a man knocked down gets up and goes on).
struct Go(Option<V2>);
impl Controller for Go {
    fn kind(&self) -> &'static str { "go" }
    fn reason(&self) -> &str { "goes" }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let Some(to) = self.0 else { return vec![] };
        if obs.me.posture != Posture::Standing { return vec![Act::Posture(Posture::Standing)] }
        if obs.me.pos.dist(to) < 0.3 { return vec![] }
        vec![Act::Move { to, pace: Pace::Walk }]
    }
}

/// Men of side `s` at `at`, each sent to `to[i]` (None: stands); `dead`: these lie dead.
fn world(men: &[(u8, V2, Option<V2>)], dead: &[usize]) -> (Sim, Vec<PersonId>) {
    let mut w = empty_world(2, Terrain::flat(120.0, 120.0, 4.0), rb_sim::pack::catalogue());
    let ids: Vec<PersonId> = {
        let mut b = Builder::new(&mut w);
        let u0 = b.unit("a", Side(0), Echelon::Squad, None, Default::default(), Quality::TRAINED);
        let u1 = b.unit("b", Side(1), Echelon::Squad, None, Default::default(), Quality::TRAINED);
        men.iter().map(|(s, at, to)| {
            let f = to.map_or(0.0, |t| (t - *at).angle());
            b.person(if *s == 0 { u0 } else { u1 }, Billet::Rifleman, "M1 rifle", 88, 0, *at, f, Quality::TRAINED)
        }).collect()
    };
    for &d in dead { let p = &mut w.persons[ids[d].0 as usize]; p.body.dead = true; p.posture = Posture::Prone; }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    for (i, m) in men.iter().enumerate() { sim.seat(ids[i], Box::new(Go(m.2))); }
    (sim, ids)
}

fn time_to(sim: &mut Sim, who: PersonId, to: V2, limit: f64) -> f64 {
    while sim.w.t < limit {
        sim.step();
        if sim.w.person(who).pos.dist(to) < 0.35 { return sim.w.t }
    }
    f64::INFINITY
}

#[test]
fn the_fallen_take_up_ground_and_the_press_reaches_the_front() {
    // (the pack is loaded once per process and sets every tunable: load it before setting ours)
    let _ = rb_sim::pack::catalogue();
    k::BODY_SPACE.set(1.0);
    // 1. Over the fallen: three dead men across his path slow him; without the rule they do not.
    let path = |under: f64, trip: f64| {
        k::BODY_UNDERFOOT.set(under);
        k::UNDERFOOT_TRIP_RATE.set(trip);
        let to = V2::new(70.0, 50.0);
        let (mut sim, ids) = world(&[(0, V2::new(40.0, 50.0), Some(to)), (0, V2::new(50.0, 50.0), None), (0, V2::new(50.6, 50.0), None), (0, V2::new(55.0, 50.0), None)], &[1, 2, 3]);
        let mut prone = false;
        let mut t_end = f64::INFINITY;
        while sim.w.t < 120.0 {
            sim.step();
            prone |= sim.w.person(ids[0]).posture == Posture::Prone;
            if sim.w.person(ids[0]).pos.dist(to) < 0.35 { t_end = sim.w.t; break }
        }
        (t_end, prone)
    };
    let (free, _) = path(0.0, 0.0);
    let (over, tripped) = path(1.0, 0.0);
    assert!(free.is_finite() && over.is_finite(), "did not arrive: {free} {over}");
    assert!(over > free + 0.5, "the bodies did not slow him: {over:.1} s against {free:.1} s");
    assert!(!tripped);
    let (_, tripped) = path(1.0, 50.0);
    assert!(tripped, "a sure trip did not knock him down");
    k::BODY_UNDERFOOT.set(0.0);
    k::UNDERFOOT_TRIP_RATE.reset();

    // 2. The press: a file of eight walks into an enemy who stands; the weight of the men behind
    // reaches the front man, not the last; without the rule nobody is pressed.
    let file = |press: f64| {
        k::CROWD_PRESS.set(press);
        k::CROWD_FALL_RATE.set(0.0);
        let goal = V2::new(80.0, 50.0);
        let mut men = vec![(1u8, V2::new(51.0, 50.0), None)];
        for r in 0..8 { men.push((0, V2::new(50.0 - 0.8 * r as f64, 50.0), Some(goal))); }
        let (mut sim, ids) = world(&men, &[]);
        let _ = time_to(&mut sim, ids[0], V2::new(0.0, 0.0), 15.0);
        (sim.press_room(ids[1].0 as usize), sim.press_room(ids[8].0 as usize), sim.w.person(ids[1]).posture)
    };
    let (front, last, _) = file(1.0);
    assert!(front < 0.5, "the front man has room to fight with seven pressing behind him: {front:.2}");
    assert!(last > 0.99, "the last man is pressed: {last:.2}");
    let (front, _, _) = file(0.0);
    assert_eq!(front, 1.0, "rule off: pressed");
    // Knocked down under the full weight.
    let fall = {
        k::CROWD_PRESS.set(1.0);
        k::CROWD_FALL_RATE.set(5.0);
        k::CROWD_PUSH_N.set(3.0);
        let goal = V2::new(80.0, 50.0);
        let mut men = vec![(1u8, V2::new(51.0, 50.0), None)];
        for r in 0..8 { men.push((0, V2::new(50.0 - 0.8 * r as f64, 50.0), Some(goal))); }
        let (mut sim, ids) = world(&men, &[]);
        let mut down = false;
        while sim.w.t < 15.0 { sim.step(); down |= sim.w.person(ids[1]).posture == Posture::Prone; }
        down
    };
    assert!(fall, "the front man was never knocked down under the press");
    k::CROWD_PRESS.set(0.0);
    k::CROWD_FALL_RATE.reset();
    k::CROWD_PUSH_N.reset();
    k::BODY_SPACE.reset();
}
