use rb_core::events::Event;
use rb_core::person::Posture;
use rb_core::ports::{ObscurantModel, SmokeCloud, SmokeKind};
use rb_core::terrain::Terrain;
use rb_core::{PersonId, Rng, World, V2, V3};

use crate::tests::{person, test_world};
use crate::FieldSmoke;

/// 1000 x 600 m flat field, wind `u` m/s toward +x, nobody near the smoke.
fn smoke_world(u: f64) -> World {
    let mut w = test_world();
    w.terrain = Terrain::flat(1000.0, 600.0, 2.0);
    w.persons.truncate(1);
    w.persons[0].pos = V2::new(50.0, 300.0);
    w.wind = V2::new(u, 0.0);
    w
}

/// A canister placed exactly at `at` (no throw error), as `deploy` would leave it.
fn place(w: &mut World, kind: SmokeKind, at: V2) {
    let k = crate::smoke::kind_params(kind);
    w.smoke.push(SmokeCloud { kind, source: None, pos: at, sigma_m: k.sigma0_m, height_m: k.height0_m, centre_depth: 0.0, born: w.t, emit_until: w.t + k.burn_s });
}

/// Advance with the kernel's convention (step covers [t, t + dt], then the clock moves).
fn run(w: &mut World, m: &FieldSmoke, secs: f64, dt: f64) {
    let n = (secs / dt).round() as usize;
    for _ in 0..n { m.step(w, dt); w.tick += 1; w.t += dt; }
}

const EYE: f64 = 1.5;

/// Crosswind width (m) over which a sight line along the wind, across the plume section from
/// x0 to x1 (relative to the canister at `c`), has transmittance <= `tmax`.
fn screened_width(w: &World, c: V2, x0: f64, x1: f64, tmax: f64) -> f64 {
    let step = 1.0;
    let mut n = 0;
    let mut y = -100.0;
    while y <= 100.0 {
        let a = V3::new(c.x + x0, c.y + y, EYE);
        let b = V3::new(c.x + x1, c.y + y, EYE);
        if w.smoke_transmittance(a, b) <= tmax { n += 1 }
        y += step;
    }
    n as f64 * step
}

/// Length along the wind (m) over which a 400 m crosswind sight line has transmittance <= tmax.
fn screened_length(w: &World, c: V2, tmax: f64) -> f64 {
    let mut n = 0;
    for i in 0..300 {
        let x = c.x + i as f64;
        if w.smoke_transmittance(V3::new(x, c.y - 200.0, EYE), V3::new(x, c.y + 200.0, EYE)) <= tmax { n += 1 }
    }
    n as f64
}

#[test]
fn wp_cloud_is_opaque_at_once_and_short_lived() {
    let m = FieldSmoke::new();
    let mut w = smoke_world(4.0);
    let c = V2::new(300.0, 300.0);
    place(&mut w, SmokeKind::Wp, c);
    run(&mut w, &m, 2.0, 0.5);
    let cl = &w.smoke[0];
    let through = |w: &World| { let p = w.smoke[0].pos; w.smoke.iter().map(|c| c.depth_along(V3::new(p.x, p.y - 60.0, EYE), V3::new(p.x, p.y + 60.0, EYE), 0.0)).sum::<f64>() };
    let d2 = through(&w);
    println!("WP at 2 s: centre depth {:.1}, sigma {:.1} m, height {:.1} m, line depth {d2:.1}", cl.centre_depth, cl.sigma_m, cl.height_m);
    assert!(d2 >= 3.0, "WP line depth {d2}");
    run(&mut w, &m, 58.0, 0.5);
    let d60 = if w.smoke.is_empty() { 0.0 } else { through(&w) };
    println!("WP at 60 s: line depth {d60:.2}");
    assert!(d60 < 1.5, "WP still opaque at 60 s: {d60}");
    run(&mut w, &m, 120.0, 0.5);
    assert!(w.smoke.is_empty(), "WP cloud not gone after 3 min: {:?}", w.smoke);
}

/// Grade D target from the brief: one HC grenade in a 3-5 m/s wind screens a frontage of
/// ~20-40 m at 50-100 m downwind for ~1-2 min, then fades within ~1 min of burning out.
#[test]
fn hc_screen_builds_holds_and_fades() {
    let m = FieldSmoke::new();
    let burn = crate::params::HC_BURN.v();
    for u in [3.0, 4.0, 5.0] {
        let mut w = smoke_world(u);
        let c = V2::new(200.0, 300.0);
        place(&mut w, SmokeKind::Hc, c);
        let dt = 0.5;
        // (t, frontage at 50-100 m downwind with T <= 0.1, length of plume opaque to crosswind sight lines)
        let mut samples = vec![];
        for i in 1..=((burn + 150.0) / dt) as usize {
            run(&mut w, &m, dt, dt);
            let t = i as f64 * dt;
            samples.push((t, screened_width(&w, c, 50.0, 100.0, 0.1), screened_length(&w, c, 0.1)));
        }
        let at = |tt: f64| *samples.iter().find(|e| (e.0 - tt).abs() < 1e-9).unwrap();
        let screened_s = samples.iter().filter(|e| e.1 >= 15.0).count() as f64 * dt;
        let band_gone = samples.iter().rev().find(|e| e.1 > 0.0).map_or(0.0, |e| e.0 + dt);
        let all_gone = samples.iter().rev().find(|e| e.2 > 0.0).map_or(0.0, |e| e.0 + dt);
        let table: Vec<_> = samples.iter().filter(|e| (e.0 % 30.0).abs() < 1e-9).collect();
        println!("HC u={u} m/s: (t, frontage m, crosswind-opaque length m) {table:?}; frontage >= 15 m for {screened_s} s; band clear at {band_gone} s, all clear at {all_gone} s, {} clouds left", w.smoke.len());
        assert!(at(15.0).1 < 15.0, "u={u}: screened too early");
        for tt in [60.0, 90.0, 120.0] {
            let f = at(tt).1;
            assert!((15.0..=45.0).contains(&f), "u={u} t={tt}: frontage {f}");
            if u == 4.0 { assert!((20.0..=40.0).contains(&f), "u=4 t={tt}: frontage {f}") }
        }
        assert!((60.0..=150.0).contains(&screened_s), "u={u}: screened {screened_s} s");
        assert!(band_gone <= burn + 60.0, "u={u}: band still screened at {band_gone} s");
        assert!(all_gone <= burn + 120.0, "u={u}: plume still opaque at {all_gone} s");
    }
}

#[test]
fn clouds_drift_downwind_and_grow() {
    let m = FieldSmoke::new();
    let mut w = smoke_world(4.0);
    w.wind = V2::new(0.0, -3.0);
    place(&mut w, SmokeKind::Wp, V2::new(300.0, 300.0));
    run(&mut w, &m, 2.0, 0.5);
    let (p0, s0, h0) = (w.smoke[0].pos, w.smoke[0].sigma_m, w.smoke[0].height_m);
    run(&mut w, &m, 10.0, 0.5);
    let c = &w.smoke[0];
    assert!((c.pos.y - (p0.y - 30.0)).abs() < 1e-6 && (c.pos.x - p0.x).abs() < 1e-9, "{:?}", c.pos);
    assert!((c.sigma_m - (s0 + 0.2 * 30.0)).abs() < 1e-6);
    assert!(c.height_m > h0);
    // A canister stays put; its puffs drift.
    let mut w = smoke_world(4.0);
    place(&mut w, SmokeKind::Hc, V2::new(300.0, 300.0));
    run(&mut w, &m, 30.0, 0.5);
    assert_eq!(w.smoke[0].pos, V2::new(300.0, 300.0));
    assert!(w.smoke.len() > 5);
    assert!(w.smoke.iter().any(|c| c.pos.x > 350.0));
    assert!(w.smoke[1..].iter().all(|c| c.pos.x >= 300.0 && (c.pos.y - 300.0).abs() < 1e-9));
    // Calm air: the smoke stays and spreads slowly.
    let mut w = smoke_world(0.0);
    place(&mut w, SmokeKind::Wp, V2::new(300.0, 300.0));
    run(&mut w, &m, 20.0, 0.5);
    assert_eq!(w.smoke[0].pos, V2::new(300.0, 300.0));
    assert!(w.smoke[0].sigma_m > 5.0);
}

#[test]
fn obscurant_is_conserved_by_dispersion() {
    let m = FieldSmoke::new();
    let mut w = smoke_world(4.0);
    w.smoke.push(SmokeCloud { kind: SmokeKind::Hc, source: None, pos: V2::new(300.0, 300.0), sigma_m: 2.0, height_m: 2.0, centre_depth: 5.0, born: 0.0, emit_until: 0.0 });
    let s0 = crate::smoke::content(&w.smoke[0]);
    run(&mut w, &m, 20.0, 0.5);
    let c = &w.smoke[0];
    let s1 = crate::smoke::content(c);
    let expect = s0 * (-20.0 / crate::params::HC_LOSS_TAU.v()).exp();
    assert!((s1 - expect).abs() < 1e-9 * s0, "{s0} -> {s1}, expected {expect}");
    assert!(c.centre_depth < 0.2 * 5.0, "depth {}", c.centre_depth);
}

#[test]
fn transmittance_off_cloud_is_one() {
    let m = FieldSmoke::new();
    let mut w = smoke_world(4.0);
    assert_eq!(w.smoke_transmittance(V3::new(0.0, 0.0, 1.5), V3::new(500.0, 0.0, 1.5)), 1.0);
    place(&mut w, SmokeKind::Hc, V2::new(300.0, 300.0));
    run(&mut w, &m, 60.0, 0.5);
    // Upwind, crosswind far off, and above the cloud top.
    let up = w.smoke_transmittance(V3::new(100.0, 250.0, 1.5), V3::new(100.0, 350.0, 1.5));
    let side = w.smoke_transmittance(V3::new(250.0, 450.0, 1.5), V3::new(600.0, 450.0, 1.5));
    let high = w.smoke_transmittance(V3::new(350.0, 200.0, 30.0), V3::new(350.0, 400.0, 30.0));
    let through = w.smoke_transmittance(V3::new(350.0, 200.0, 1.5), V3::new(350.0, 400.0, 1.5));
    println!("T upwind {up:.4} side {side:.4} high {high:.4} through {through:.4}");
    assert!(up > 0.999 && side > 0.999 && high > 0.999);
    assert!(through < 0.2);
}

#[test]
fn smoke_deterministic_and_logged() {
    let m = FieldSmoke::new();
    let go = |seed: u64| {
        let mut w = smoke_world(4.0);
        w.persons[0].posture = Posture::Standing;
        m.deploy(&mut w, PersonId(0), V2::new(75.0, 300.0), SmokeKind::Nb39, &mut Rng::stream(seed, &[9]));
        m.deploy(&mut w, PersonId(0), V2::new(70.0, 320.0), SmokeKind::Hc, &mut Rng::stream(seed, &[10]));
        run(&mut w, &m, 40.0, 0.5);
        w
    };
    let (a, b, c) = (go(1), go(1), go(2));
    assert_eq!(format!("{:?}", a.smoke), format!("{:?}", b.smoke));
    assert_ne!(format!("{:?}", a.smoke), format!("{:?}", c.smoke));
    let landed: Vec<V2> = a.log.events.iter().filter_map(|e| if let Event::Smoke { at, .. } = e { Some(*at) } else { None }).collect();
    assert_eq!(landed.len(), 2);
    assert!(landed[0].dist(V2::new(75.0, 300.0)) < 15.0 && landed[0] != V2::new(75.0, 300.0));
}

#[test]
fn wp_burst_burns_men_close_by() {
    let m = FieldSmoke::new();
    let mut burnt = 0;
    let n = 400;
    for i in 0..n {
        let mut w = smoke_world(0.0);
        w.persons.push(person(1, 1, V2::new(70.0, 300.0), Posture::Standing, None));
        w.persons.push(person(2, 1, V2::new(70.0, 340.0), Posture::Standing, None));
        // Aim at man 1's feet.
        m.deploy(&mut w, PersonId(0), V2::new(70.0, 300.0), SmokeKind::Wp, &mut Rng::stream(3, &[i]));
        if w.persons[1].body.is_wounded() { burnt += 1 }
        assert!(!w.persons[2].body.is_wounded());
    }
    println!("WP aimed at a man 20 m away: burnt in {burnt} of {n}");
    assert!(burnt > 0 && burnt < n / 2);
}

/// rb_core::smokeindex: the indexed transmittance has the same bits as the plain sum.
#[test]
fn indexed_smoke_sum_is_bit_identical() {
    let mut w = smoke_world(0.0);
    let mut rng = rb_core::Rng::stream(7, &[1]);
    for _ in 0..120 {
        let pos = V2::new(rng.range(200.0, 800.0), rng.range(100.0, 500.0));
        let sigma_m = 2.0 + 40.0 * rng.f64() * rng.f64();
        w.smoke.push(SmokeCloud { kind: SmokeKind::Hc, source: None, pos, sigma_m, height_m: 8.0, centre_depth: rng.range(0.3, 3.3), born: 0.0, emit_until: 0.0 });
    }
    let mut ix = rb_core::smokeindex::SmokeIndex::default();
    w.index_smoke(&mut ix);
    for _ in 0..4000 {
        let a = V3::new(rng.range(0.0, 1000.0), rng.range(0.0, 600.0), 1.6);
        let b = V3::new(rng.range(0.0, 1000.0), rng.range(0.0, 600.0), rng.range(0.3, 2.3));
        assert_eq!(w.smoke_transmittance(a, b).to_bits(), w.smoke_transmittance_on(a, b, &ix, f64::INFINITY).to_bits());
    }
}

/// A smoke shell (docs/23 §2): round(grenades) sources round the burst, no throw (the firer is
/// far off), one `Smoke` event; an 81 mm WP bomb screens a 400 m sight line through it at
/// once, and burns men further out than a grenade does.
#[test]
fn smoke_shell_lays_its_fillings_where_it_lands() {
    let m = FieldSmoke::new();
    let at = V2::new(500.0, 300.0);
    let mut w = smoke_world(0.0);
    m.shell(&mut w, PersonId(0), at, SmokeKind::Wp, 4.5, &mut Rng::stream(5, &[1]));
    assert_eq!(w.smoke.len(), 5);
    assert!(w.smoke.iter().all(|c| c.pos.dist(at) < 30.0), "sources near the burst, not at the firer");
    assert_eq!(w.log.events.iter().filter(|e| matches!(e, Event::Smoke { .. })).count(), 1);
    run(&mut w, &m, 2.0, 0.5);
    let t = w.smoke_transmittance(V3::new(at.x, at.y - 200.0, EYE), V3::new(at.x, at.y + 200.0, EYE));
    assert!(t < 0.05, "transmittance through the burst {t}");
    // Burns at 5 m: beyond a grenade's WP_BURN_RADIUS (3 m), within 3 x sqrt(4.5) = 6.4 m.
    let mut burnt = 0;
    for i in 0..300 {
        let mut w = smoke_world(0.0);
        w.persons.push(person(1, 1, at + V2::new(5.0, 0.0), Posture::Standing, None));
        m.shell(&mut w, PersonId(0), at, SmokeKind::Wp, 4.5, &mut Rng::stream(7, &[i]));
        if w.persons[1].body.is_wounded() { burnt += 1 }
    }
    assert!(burnt > 0 && burnt < 150, "burnt {burnt} of 300 at 5 m");
}

/// A cloud beyond the end of a sight line counts only by the share of its chord that lies on the
/// line (docs/65 §65.18.4): a puff 2 sigma past the end of the line, on its axis, gives about the
/// Gaussian's tail (0.023 of a full chord through its centre), not half of a puff beside the line
/// at that distance (0.068, as before); a cloud whose centre lies on the segment is unchanged.
#[test]
fn a_cloud_beyond_the_line_end_counts_only_its_share_on_the_line() {
    let c = SmokeCloud { kind: SmokeKind::Dust, source: None, pos: V2::new(0.0, 0.0), sigma_m: 3.0, height_m: 3.0, centre_depth: 1.0, born: 0.0, emit_until: 0.0 };
    let full = c.depth_along(V3::new(-100.0, 0.0, 1.0), V3::new(100.0, 0.0, 1.0), 0.0);
    assert!((full - 1.0).abs() < 1e-3, "a full chord through the centre: {full}");
    // The line ends 6 m (2 sigma) short of the cloud's centre, on its axis.
    let beyond = c.depth_along(V3::new(-100.0, 0.0, 1.0), V3::new(-6.0, 0.0, 1.0), 0.0);
    assert!((beyond - 0.0228).abs() < 2e-3, "the tail of the chord: {beyond}");
    // Its centre at the segment's end: half the chord, as before.
    let at_end = c.depth_along(V3::new(-100.0, 0.0, 1.0), V3::new(0.0, 0.0, 1.0), 0.0);
    assert!((at_end - 0.5).abs() < 1e-3, "half the chord: {at_end}");
    // Beside the line at 3 m, the whole chord within: exp(-1/2).
    let beside = c.depth_along(V3::new(-100.0, 3.0, 1.0), V3::new(100.0, 3.0, 1.0), 0.0);
    assert!((beside - (-0.5f64).exp()).abs() < 1e-3, "beside the line: {beside}");
}
