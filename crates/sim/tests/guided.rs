//! Wire-guided missiles flown by the kernel (docs/66, rb-sim `kernel/guided`), on the 1973 pack's
//! `drill-atgm-range` (one pack per process): the flight time to 3,000 m against the sources, a
//! flight the same in two runs, control lost when the operator is pinned in flight, a target
//! that turns sharply in the last 3 s, and the operator's sight of the target broken mid-flight.
use rb_core::guided::{MissileFlight, MissileTarget};
use rb_core::person::NerveState;
use rb_core::platform::PlatformId;
use rb_core::world::{SmokeCloud, SmokeKind};
use rb_core::V2;
use rb_sim::experiment::Experiment;
use rb_sim::scenario::{find, ScenarioConfig};
use rb_sim::Sim;

/// The drill at `seed`, built and ready to step.
fn drill(seed: u64) -> (Experiment, Sim) {
    let sc = find("drill-atgm-range").expect("drill-atgm-range is registered");
    rb_sim::pack::select_for(&sc).expect("select the 1973 pack");
    let t = (sc.terrain)();
    let cfg = ScenarioConfig { seed, time_limit_s: 300.0, ..ScenarioConfig::default() };
    let e = Experiment::resolve(&sc, &cfg, false, &Default::default());
    let sim = e.sim(&t, false);
    (e, sim)
}

/// The platform of the team named `team`.
fn team(sim: &Sim, team: &str) -> PlatformId { sim.w.platforms.iter().find(|p| p.name == team).unwrap_or_else(|| panic!("no {team}")).id }

/// Step until the team's first missile is in flight (its serial), at most `secs`.
fn first_launch(e: &Experiment, sim: &mut Sim, pid: PlatformId, secs: f64) -> u32 {
    while sim.w.t < secs {
        e.step(sim);
        if let Some(m) = sim.w.missiles.flying.iter().find(|m| m.platform == pid) { return m.serial }
    }
    panic!("no missile launched by {pid:?} in {secs} s")
}

/// Step until missile `serial` has ended; `each` runs before every tick while it flies.
fn fly(e: &Experiment, sim: &mut Sim, serial: u32, mut each: impl FnMut(&mut Sim)) -> MissileFlight {
    for _ in 0..1000 {
        if let Some(f) = sim.w.missiles.done.iter().find(|f| f.serial == serial) { return f.clone() }
        each(sim);
        e.step(sim);
    }
    panic!("missile {serial} still flying after 100 s")
}

#[test]
fn flight_time_to_3000_m_is_the_sources_and_runs_repeat() {
    let run = |seed| {
        let (e, mut sim) = drill(seed);
        let pid = team(&sim, "Team 2,950 m");
        let s = first_launch(&e, &mut sim, pid, 120.0);
        let f = fly(&e, &mut sim, s, |_| {});
        let range = f.from.xy().dist(f.end.xy());
        (f.ended - f.launched, range, f.how, f.end.x.to_bits(), f.end.y.to_bits(), f.track.len())
    };
    let a = run(3);
    assert_eq!(a, run(3), "the same seed flies the same missile");
    let (tof, range, how, ..) = a;
    assert!(how == "hit" || how == "miss", "it reached the target: {how}");
    // FM 100-2-3 (1991): 25 s to 3,000 m; TRADOC Bulletin 2 (1975): 27 s (docs/42 §2.2).
    let to3000 = tof * 3000.0 / range;
    eprintln!("flight: {tof:.2} s over {range:.0} m, {to3000:.2} s to 3,000 m");
    assert!((25.0..=27.0).contains(&to3000), "flight time to 3,000 m {to3000:.1} s ({tof:.1} s over {range:.0} m)");
}

#[test]
fn control_is_lost_when_the_operator_is_pinned_in_flight() {
    for seed in [1, 2, 3] {
        let (e, mut sim) = drill(seed);
        let pid = team(&sim, "Team 2,950 m");
        let s = first_launch(&e, &mut sim, pid, 120.0);
        let op = sim.w.missiles.flying.iter().find(|m| m.serial == s).unwrap().operator;
        let t0 = sim.w.t;
        // Ten seconds out, fire comes in on the launch point: he goes to ground.
        let f = fly(&e, &mut sim, s, |sim| {
            if sim.w.t >= t0 + 10.0 && sim.w.t < t0 + 10.05 {
                let p = sim.w.person_mut(op);
                p.nerve.suppression = 4.0;
                p.nerve.state = NerveState::Pinned;
            }
        });
        let (when, why) = f.lost.expect("control lost");
        assert_eq!(why, "control lost: operator pinned");
        assert!(when - t0 < 10.5, "lost at once ({:.1} s after launch)", when - t0);
        assert!(f.how == "ground" || f.how == "wall", "seed {seed}: a lost missile strikes the ground, not the target ({})", f.how);
        assert!(f.end.xy().dist(f.from.xy()) < 2000.0, "seed {seed}: it came down short ({:.0} m)", f.end.xy().dist(f.from.xy()));
        assert!(sim.w.log.events.iter().any(|ev| matches!(ev, rb_core::events::Event::Missile { serial, what, .. } if *serial == s && what.starts_with("control lost"))));
    }
}

/// The first missiles of the 2,950 m team over seeds 1..=n: hits, with the target driven
/// sideways at 7 m/s (a violent turn) from `turn_s` before the end of the flight, if given, or
/// the operator's sight of it hidden by a smoke cloud 150 m in front of him from 8 s after the
/// launch (`smoke`).
fn first_missiles(n: u64, turn_s: Option<f64>, smoke: bool) -> (u32, u32, u32) {
    let (mut hits, mut lost, mut total) = (0, 0, 0);
    for seed in 1..=n {
        let (e, mut sim) = drill(seed);
        let pid = team(&sim, "Team 2,950 m");
        let s = first_launch(&e, &mut sim, pid, 120.0);
        let ms = sim.w.missiles.flying.iter().find(|m| m.serial == s).unwrap().clone();
        let MissileTarget::Platform(tp) = ms.target else { panic!("aimed at a vehicle") };
        let range = ms.eye.xy().dist(sim.w.platform(tp).pos);
        let v = sim.w.catalogue.round(ms.round).muzzle_v.v();
        let t0 = sim.w.t;
        let t_end = t0 + range / v;
        let (eye, tgt) = (ms.eye.xy(), sim.w.platform(tp).pos);
        let f = fly(&e, &mut sim, s, |sim| {
            if let Some(ts) = turn_s {
                if sim.w.t >= t_end - ts {
                    // Turned across the line of fire (east), at speed.
                    let pl = sim.w.platform_mut(tp);
                    pl.heading = 0.0; pl.speed = 7.0;
                }
            }
            if smoke && sim.w.t >= t0 + 8.0 && sim.w.smoke.is_empty() {
                let at = eye + (tgt - eye).norm() * 150.0;
                let t = sim.w.t;
                sim.w.smoke.push(SmokeCloud { kind: SmokeKind::Hc, source: None, pos: at, sigma_m: 15.0, height_m: 20.0, centre_depth: 8.0, born: t, emit_until: t + 60.0 });
            }
            // (a screen that holds: as laid, it spreads and thins until the operator sees the
            // tank again through it in the last seconds and brings the missile back; docs/66 §5)
            if smoke && sim.w.t >= t0 + 8.0 { if let Some(c) = sim.w.smoke.first_mut() { c.pos = eye + (tgt - eye).norm() * 150.0; c.sigma_m = 15.0; c.height_m = 20.0; c.centre_depth = 8.0; } }
        });
        total += 1;
        hits += (f.how == "hit") as u32;
        lost += f.lost.is_some() as u32;
    }
    (hits, lost, total)
}

#[test]
fn a_sharp_turn_in_the_last_3_s_throws_the_missile_off() {
    let (base, _, n) = first_missiles(12, None, false);
    let (turned, lost, _) = first_missiles(12, Some(3.0), false);
    eprintln!("sharp turn: stationary {base} of {n} hit; turned in the last 3 s {turned} of {n}");
    assert_eq!(lost, 0, "the operator kept control");
    // The trials' operator hits a stationary tank > 0.8 (TRADOC Bulletin 1); a violent turn at
    // the last few seconds throws the missile off (TRADOC Bulletin 2 p. 25). The turned tank
    // shows its 7.6 m side, so the operator's lag of 3-4 m still finds it now and then (first
    // run: 4 of 12 against 11 of 12; docs/66 §4.2).
    assert!(base * 10 >= n * 6, "stationary: {base} of {n}");
    assert!(turned * 2 <= base && turned * 12 <= n * 5, "turned in the last 3 s: {turned} of {n} hit (stationary {base})");
}

#[test]
fn the_missile_drifts_when_the_operator_loses_sight_of_the_target() {
    let (base, _, n) = first_missiles(12, None, false);
    let (blind, lost, _) = first_missiles(12, None, true);
    eprintln!("sight broken: seen {base} of {n} hit; blinded from 8 s {blind} of {n}");
    assert_eq!(lost, 0, "blind, he still has the missile: it is not lost, it drifts");
    assert!(blind * 10 <= n * 3 && blind < base, "blinded from 8 s: {blind} of {n} hit (seen: {base})");
}

#[test]
fn not_fired_inside_the_minimum_range() {
    // No missile from the 500 m team at targets closer than the round's minimum range: every
    // launch of the drill at its targets is at 500 m or more.
    let (e, mut sim) = drill(5);
    while sim.w.t < 120.0 { e.step(&mut sim); }
    let min = sim.w.catalogue.rounds.iter().find_map(|r| r.guidance.map(|g| g.min_m.v())).unwrap();
    for f in &sim.w.missiles.done {
        if let MissileTarget::Platform(tp) = f.target { assert!(f.from.xy().dist(sim.w.platform(tp).pos) >= min - 5.0) }
    }
    assert!(!sim.w.missiles.done.is_empty());
    let _ = V2::ZERO;
}

#[test]
fn not_launched_at_a_target_the_operator_cannot_see() {
    // A dense smoke cloud over the 2,950 m team from the start: its operator sees nothing, so it
    // launches nothing, though its commander has the targets on report (docs/66 §1.1); a team in
    // clear air launches.
    let (e, mut sim) = drill(1);
    let pid = team(&sim, "Team 2,950 m");
    let other = team(&sim, "Team 1,000 m");
    let at = sim.w.platform(pid).pos;
    sim.w.smoke.push(SmokeCloud { kind: SmokeKind::Hc, source: None, pos: at, sigma_m: 25.0, height_m: 20.0, centre_depth: 8.0, born: 0.0, emit_until: 300.0 });
    while sim.w.t < 120.0 { e.step(&mut sim); }
    let by = |p: PlatformId| sim.w.missiles.done.iter().filter(|f| f.platform == p).count() + sim.w.missiles.flying.iter().filter(|m| m.platform == p).count();
    eprintln!("in smoke: {} missiles; in clear air: {}", by(pid), by(other));
    assert_eq!(by(pid), 0, "nothing launched blind");
    assert!(by(other) > 0, "the team in clear air launched");
}

#[test]
fn unseen_the_missile_flies_on_to_where_the_target_is() {
    // The 2,000 m team's first missile: from 8 s the operator is blinded (smoke 150 m in front of
    // him) and the target drives straight away from him at 6 m/s. He flies on at the place he
    // last saw it, and the missile goes on past it to the tank's true range: it ends there (a hit
    // or a miss), not at the range he last saw (before: 30 m short of that, ~100 m short of the
    // tank; docs/65 §65.18.4).
    for seed in 1..=4 {
        let (e, mut sim) = drill(seed);
        let pid = team(&sim, "Team 2,000 m");
        let s = first_launch(&e, &mut sim, pid, 120.0);
        let ms = sim.w.missiles.flying.iter().find(|m| m.serial == s).unwrap().clone();
        let MissileTarget::Platform(tp) = ms.target else { panic!("aimed at a vehicle") };
        let (eye, t0) = (ms.eye.xy(), sim.w.t);
        let f = fly(&e, &mut sim, s, |sim| {
            if sim.w.t >= t0 + 8.0 {
                if sim.w.smoke.is_empty() {
                    let at = eye + (sim.w.platform(tp).pos - eye).norm() * 150.0;
                    let t = sim.w.t;
                    sim.w.smoke.push(SmokeCloud { kind: SmokeKind::Hc, source: None, pos: at, sigma_m: 15.0, height_m: 20.0, centre_depth: 8.0, born: t, emit_until: t + 60.0 });
                }
                let pl = sim.w.platform_mut(tp);
                pl.heading = (pl.pos - eye).angle(); pl.speed = 6.0;
            }
        });
        let tank = sim.w.platform(tp).pos.dist(eye);
        let end = f.end.xy().dist(eye);
        eprintln!("seed {seed}: {} at {end:.0} m, the tank at {tank:.0} m", f.how);
        assert!(f.lost.is_none(), "seed {seed}: control kept");
        assert!(f.how == "hit" || f.how == "miss", "seed {seed}: it reached the target's range ({})", f.how);
        assert!(end >= tank - 40.0, "seed {seed}: ended at {end:.0} m, the tank at {tank:.0} m");
    }
}
