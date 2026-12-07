use crate::fixtures::*;
use crate::HumanSenses;
use rb_core::belief::ContactKey;
use rb_core::c2::{Addressee, Channel, Content, Message, Order, Reception, Received, Report, Task, Trigger};
use rb_core::data::WeaponClass;
use rb_core::events::Event;
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::ports::{Percept, SensesModel, Stimulus};
use rb_core::terrain::{Material, Wall};
use rb_core::{MsgId, PersonId, Side, UnitId, World, V2};

const STEP: f64 = 0.5;

fn advance(w: &mut World) { w.t += STEP; w.tick += 5; }

/// Time until observer 0 first gets a Saw percept of person 1, censored at `max_s`.
fn detect_time(mut w: World, max_s: f64, mut each: impl FnMut(&mut World)) -> f64 {
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    while w.t < max_s {
        each(&mut w);
        s.perceive(&w, &[], STEP, &mut out);
        if out[0].iter().any(|p| matches!(p, Percept::Saw { .. })) { return w.t }
        advance(&mut w);
    }
    max_s
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}

#[test]
fn calib_standing_moving_open_300m() {
    let times: Vec<f64> = (0..400).map(|seed| {
        let mut w = pair(seed, 300.0, Posture::Standing);
        w.persons[1].vel = V2::new(0.0, 1.4);
        w.persons[1].pace = Pace::Walk;
        detect_time(w, 120.0, |_| {})
    }).collect();
    let m = median(times);
    println!("standing moving 300 m: median {m} s");
    assert!((0.5..=6.0).contains(&m), "median {m}");
}

#[test]
fn calib_prone_still_in_cover_300m() {
    let mut within60 = 0;
    let times: Vec<f64> = (0..400).map(|seed| {
        let mut w = pair(seed, 300.0, Posture::Prone);
        // Hedge 3 m in front of the target.
        w.terrain.walls.push(Wall { a: V2::new(397.0, 480.0), b: V2::new(397.0, 520.0), height_m: 1.0, thickness_m: 1.5, material: Material::Hedge });
        let t = detect_time(w, 900.0, |_| {});
        if t < 60.0 { within60 += 1; }
        t
    }).collect();
    let m = median(times);
    println!("prone still in cover 300 m: median {m} s, {within60}/400 within 60 s");
    assert!(m > 90.0, "median {m}");
    assert!(within60 < 200);
}

#[test]
fn calib_firing_rifleman() {
    for (r, lo, hi) in [(200.0, 2.0, 30.0), (300.0, 5.0, 30.0), (400.0, 8.0, 45.0)] {
        let times: Vec<f64> = (0..400).map(|seed| {
            let mut w = pair(seed, r, Posture::Prone);
            w.persons[0].watch = None; // scanning all round
            // Fires every 4 s.
            detect_time(w, 600.0, |w| { if (w.t % 4.0) < 1e-9 { w.persons[1].last_shot_t = w.t; } })
        }).collect();
        let m = median(times);
        println!("firing rifleman {r} m: median {m} s");
        assert!((lo..=hi).contains(&m), "range {r}: median {m}");
    }
}

#[test]
fn tracking_drops_without_los() {
    let mut w = pair(1, 200.0, Posture::Standing);
    w.persons[1].vel = V2::new(0.0, 1.4);
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    for _ in 0..200 {
        s.perceive(&w, &[], STEP, &mut out);
        if s.is_tracking(PersonId(0), PersonId(1)) { break }
        advance(&mut w);
    }
    assert!(s.is_tracking(PersonId(0), PersonId(1)));
    // Once tracked, stays tracked (no new hazard draw).
    advance(&mut w);
    s.perceive(&w, &[], STEP, &mut out);
    assert!(out[0].iter().any(|p| matches!(p, Percept::Saw { key: ContactKey(1), .. })));
    w.terrain.walls.push(Wall { a: V2::new(250.0, 400.0), b: V2::new(250.0, 600.0), height_m: 3.0, thickness_m: 0.5, material: Material::Brick });
    advance(&mut w);
    s.perceive(&w, &[], STEP, &mut out);
    assert!(!s.is_tracking(PersonId(0), PersonId(1)));
    assert!(out[0].is_empty());
}

#[test]
fn detected_event_and_friend_percepts() {
    let mut w = pair(3, 100.0, Posture::Standing);
    w.persons[1].vel = V2::new(1.4, 0.0);
    w.persons.push(person(2, 0, 0, V2::new(130.0, 500.0), Posture::Prone));
    w.units[0].members.push(PersonId(2));
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    for _ in 0..100 {
        s.perceive(&w, &[], STEP, &mut out);
        assert!(out[0].iter().any(|p| matches!(p, Percept::SawFriend { who: PersonId(2), .. })));
        s.integrate(&mut w, &out, &[], STEP);
        if s.is_tracking(PersonId(0), PersonId(1)) { break }
        advance(&mut w);
    }
    let det = w.log.events.iter().filter(|e| matches!(e, Event::Detected { observer: PersonId(0), target: PersonId(1), .. })).count();
    assert_eq!(det, 1);
    let c = w.persons[0].belief.contact(ContactKey(1)).expect("contact");
    assert_eq!(c.side, Some(Side(1)), "identified within 150 m");
    assert!(c.visible);
    assert!(w.persons[0].belief.friend(PersonId(2)).is_some());
}

#[test]
fn hearing_shot() {
    let mut w = pair(5, 600.0, Posture::Prone);
    w.persons[0].skills.combat_days = 30.0;
    w.persons[0].skills.training_months = 12.0;
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    let shot = Stimulus::Shot { shooter: PersonId(1), from: w.persons[1].pos, class: WeaponClass::Gpmg, db_1m: 160.0 };
    s.perceive(&w, &[shot.clone(), shot], STEP, &mut out);
    let heard: Vec<_> = out[0].iter().filter(|p| matches!(p, Percept::HeardShot { .. })).collect();
    assert_eq!(heard.len(), 1, "one percept per shooter per step");
    if let Percept::HeardShot { bearing, bearing_err, range_est_m, key, .. } = heard[0] {
        assert!(bearing.abs() < 4.0 * bearing_err);
        assert!((*bearing_err - 0.26).abs() < 1e-9, "veteran bearing sd");
        assert!(*range_est_m > 100.0 && *range_est_m < 3000.0);
        assert!(key.is_none());
    }
    assert!(out[1].is_empty(), "shooter does not hear himself");
}

#[test]
fn suppression_rises_and_decays() {
    let mut w = pair(1, 300.0, Posture::Prone);
    let mut s = HumanSenses::new();
    let susc = 1.15 - 0.3 * 0.5; // training 6 months
    let mut pc = vec![vec![Percept::NearMiss { miss_m: 2.0, from_bearing: Some(0.0), supersonic: true }], vec![]];
    s.integrate(&mut w, &pc, &[], STEP);
    let s0 = w.persons[0].nerve.suppression;
    assert!((s0 - susc).abs() < 1e-9, "{s0}");
    pc[0] = vec![Percept::NearMiss { miss_m: 10.0, from_bearing: None, supersonic: true }];
    s.integrate(&mut w, &pc, &[], STEP);
    let s1 = w.persons[0].nerve.suppression;
    let exp = s0 * (-STEP / 5.0f64).exp() + 0.1 * susc;
    assert!((s1 - exp).abs() < 0.01, "{s1} vs {exp}");
    pc[0].clear();
    for _ in 0..20 { advance(&mut w); s.integrate(&mut w, &pc, &[], STEP); }
    let s2 = w.persons[0].nerve.suppression;
    assert!((s2 - s1 * (-2.0f64).exp()).abs() < 1e-6);
    assert_eq!(w.persons[0].belief.under_fire_at, Some(0.0));
}

#[test]
fn pinned_and_recovery() {
    let mut w = pair(1, 300.0, Posture::Prone);
    let mut s = HumanSenses::new();
    let burst = vec![vec![Percept::NearMiss { miss_m: 2.0, from_bearing: None, supersonic: true }; 3], vec![]];
    s.integrate(&mut w, &burst, &[], STEP);
    assert_eq!(w.persons[0].nerve.state, NerveState::Pinned);
    let empty = vec![vec![], vec![]];
    let mut steady_at = None;
    for i in 0..60 {
        advance(&mut w);
        s.integrate(&mut w, &empty, &[], STEP);
        if w.persons[0].nerve.state == NerveState::Steady { steady_at = Some(i); break }
        assert!(w.persons[0].nerve.suppression > 0.5);
    }
    let i = steady_at.expect("recovers");
    assert!(i > 5, "hysteresis keeps him down a while ({i} steps)");
    let changes: Vec<_> = w.log.events.iter().filter_map(|e| match e { Event::NerveChange { from, to, .. } => Some((*from, *to)), _ => None }).collect();
    assert_eq!(changes, vec![(NerveState::Steady, NerveState::Pinned), (NerveState::Pinned, NerveState::Steady)]);
    assert!(w.persons[0].nerve.stress > 0.0);
}

#[test]
fn sustained_fire_shakes() {
    let mut w = pair(1, 300.0, Posture::Prone);
    let mut s = HumanSenses::new();
    let pc = vec![vec![Percept::NearMiss { miss_m: 5.0, from_bearing: None, supersonic: true }], vec![]];
    let mut shaken = None;
    for i in 0..1200 {
        s.integrate(&mut w, &pc, &[], STEP);
        advance(&mut w);
        if w.persons[0].nerve.state == NerveState::Shaken { shaken = Some(i as f64 * STEP); break }
    }
    let t = shaken.expect("sustained close fire eventually shakes");
    println!("shaken after {t} s of sustained fire");
    assert!(t > 30.0 && t < 400.0, "{t}");
}

#[test]
fn heard_then_seen_merges() {
    let mut w = pair(1, 300.0, Posture::Prone);
    let mut s = HumanSenses::new();
    let pc = vec![vec![Percept::HeardShot { bearing: 0.05, bearing_err: 0.4, range_est_m: 350.0, class: Some(WeaponClass::Lmg), key: None }], vec![]];
    s.integrate(&mut w, &pc, &[], STEP);
    let b = &w.persons[0].belief;
    assert_eq!(b.contacts.len(), 1);
    assert!(b.contacts[0].heard_only);
    assert!(b.contacts[0].err_m > 100.0);
    assert_eq!(b.threat_bearing, Some(0.05));
    // A second shot from roughly the same place merges.
    let pc2 = vec![vec![Percept::HeardShot { bearing: -0.1, bearing_err: 0.4, range_est_m: 250.0, class: None, key: None }], vec![]];
    advance(&mut w);
    s.integrate(&mut w, &pc2, &[], STEP);
    assert_eq!(w.persons[0].belief.contacts.len(), 1);
    // A shot from behind is a separate contact.
    let pc3 = vec![vec![Percept::HeardShot { bearing: 3.0, bearing_err: 0.3, range_est_m: 300.0, class: None, key: None }], vec![]];
    s.integrate(&mut w, &pc3, &[], STEP);
    assert_eq!(w.persons[0].belief.contacts.len(), 2);
    // Seeing the first shooter replaces the heard contact, keeping the class.
    let saw = vec![vec![Percept::Saw { key: ContactKey(1), pos: V2::new(402.0, 501.0), err_m: 4.0, side: None, posture: Posture::Prone, firing: true, down: false, class: None }], vec![]];
    advance(&mut w);
    s.integrate(&mut w, &saw, &[], STEP);
    let b = &w.persons[0].belief;
    assert_eq!(b.contacts.len(), 2);
    let c = b.contact(ContactKey(1)).unwrap();
    assert!(!c.heard_only && c.visible);
    assert_eq!(c.class, Some(WeaponClass::Lmg));
    // Unseen: error grows, and contacts are forgotten after 5 min.
    let empty = vec![vec![], vec![]];
    for _ in 0..20 { advance(&mut w); s.integrate(&mut w, &empty, &[], STEP); }
    let c = w.persons[0].belief.contact(ContactKey(1)).unwrap();
    assert!(!c.visible && (c.err_m - 14.0).abs() < 1e-6, "{}", c.err_m);
    w.t += 400.0;
    s.integrate(&mut w, &empty, &[], STEP);
    assert!(w.persons[0].belief.contacts.is_empty());
}

fn msg(sender: u32, to: Addressee, content: Content, origin: V2) -> Received {
    let m = Message { id: MsgId(sender as u64), sender: PersonId(sender), sender_side: Side(0), channel: Channel::Voice { shout: true }, to, content: content.clone(), emitted_at: 0.0, origin, duration_s: 1.0 };
    Received { msg: m, at: 0.0, quality: Reception::Clear, understood: content }
}

#[test]
fn messages_update_belief() {
    let mut w = pair(1, 300.0, Posture::Prone);
    w.persons.push(person(2, 0, 0, V2::new(100.0, 560.0), Posture::Prone));
    w.units[0].members.push(PersonId(2));
    let mut s = HumanSenses::new();
    let order = |id, t| Order { id, issuer: PersonId(2), to: UnitId(0), task: Task::Halt, trigger: Trigger::Now, fire_at_will: true, issued_at: t };
    let inbox = vec![vec![
        msg(2, Addressee::All, Content::Report(Report::Pinned), V2::new(100.0, 560.0)),
        msg(2, Addressee::Unit(UnitId(0)), Content::Report(Report::Contact { at: V2::new(400.0, 520.0), count: 2, side: Some(Side(1)), observed_at: 0.0 }), V2::new(100.0, 560.0)),
        msg(2, Addressee::Unit(UnitId(0)), Content::Order(order(1, 0.0)), V2::ZERO),
        msg(2, Addressee::Unit(UnitId(0)), Content::Order(order(2, 1.0)), V2::ZERO),
        msg(2, Addressee::Unit(UnitId(5)), Content::Order(Order { to: UnitId(5), ..order(3, 2.0) }), V2::ZERO),
    ], vec![], vec![]];
    s.integrate(&mut w, &[vec![], vec![], vec![]], &inbox, STEP);
    let b = &w.persons[0].belief;
    assert_eq!(b.friend(PersonId(2)).unwrap().status, rb_core::belief::FriendStatus::Pinned);
    assert_eq!(b.contacts.len(), 1);
    assert_eq!(b.contacts[0].side, Some(Side(1)));
    assert_eq!(b.orders.len(), 1);
    assert_eq!(b.orders[0].id, 2);
    // Seeing the reported enemy merges with the report.
    let saw = vec![vec![Percept::Saw { key: ContactKey(1), pos: V2::new(398.0, 505.0), err_m: 4.0, side: None, posture: Posture::Prone, firing: false, down: false, class: None }], vec![], vec![]];
    s.integrate(&mut w, &saw, &[], STEP);
    let b = &w.persons[0].belief;
    assert_eq!(b.contacts.len(), 1);
    assert_eq!(b.contacts[0].side, Some(Side(1)), "side from the report kept");
}

fn battle(seed: u64) -> (String, String) {
    let mut ps = Vec::new();
    for i in 0..10u32 {
        let mut p = person(i, 0, 0, V2::new(100.0 + 8.0 * i as f64, 400.0), Posture::Standing);
        p.vel = V2::new(0.0, 1.0);
        ps.push(p);
    }
    for i in 10..20u32 { ps.push(person(i, 1, 1, V2::new(100.0 + 8.0 * (i - 10) as f64, 750.0), Posture::Prone)); }
    let mut w = world(seed, ps, vec![unit(0, 0, (0..10).collect()), unit(1, 1, (10..20).collect())]);
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    for step in 0..120 {
        let mut stim = Vec::new();
        if step % 4 == 0 {
            let sh = 10 + (step / 4) % 10;
            stim.push(Stimulus::Shot { shooter: PersonId(sh), from: w.persons[sh as usize].pos, class: WeaponClass::Rifle, db_1m: 160.0 });
            stim.push(Stimulus::NearMiss { shooter: PersonId(sh), victim: PersonId(sh % 10), miss_m: 3.0, supersonic: true, from: w.persons[sh as usize].pos });
            w.persons[sh as usize].last_shot_t = w.t;
        }
        s.perceive(&w, &stim, STEP, &mut out);
        s.integrate(&mut w, &out, &[], STEP);
        for p in w.persons.iter_mut() { let v = p.vel; p.pos = p.pos + v * STEP; }
        advance(&mut w);
    }
    let beliefs: Vec<_> = w.persons.iter().map(|p| (format!("{:?}", p.belief), format!("{:?}", p.nerve))).collect();
    (format!("{:?}", w.log.events), format!("{beliefs:?}"))
}

#[test]
fn determinism() {
    let a = battle(42);
    let b = battle(42);
    assert_eq!(a, b);
    let c = battle(43);
    assert_ne!(a.0, c.0);
    assert!(a.0.contains("Detected"));
}

/// Micro-benchmark: 40 vs 40 at 300-600 m on a 1 km flat map.
/// Run: cargo test -p rb-senses --release -- --ignored --nocapture bench
#[test]
#[ignore]
fn bench_perceive_40v40() {
    let mut ps = Vec::new();
    for i in 0..40u32 {
        let mut p = person(i, 0, 0, V2::new(100.0 + 20.0 * i as f64, 200.0), Posture::Standing);
        p.vel = V2::new(0.0, 1.4);
        ps.push(p);
    }
    for i in 40..80u32 { ps.push(person(i, 1, 1, V2::new(100.0 + 20.0 * (i - 40) as f64, 800.0), Posture::Prone)); }
    let mut w = world(7, ps, vec![unit(0, 0, (0..40).collect()), unit(1, 1, (40..80).collect())]);
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    let steps = 400;
    let t0 = std::time::Instant::now();
    for _ in 0..steps {
        s.perceive(&w, &[], STEP, &mut out);
        for p in w.persons.iter_mut() { let v = p.vel; p.pos = p.pos + v * STEP; }
        advance(&mut w);
    }
    let moving = t0.elapsed().as_secs_f64() / steps as f64;
    for p in w.persons.iter_mut() { p.vel = V2::ZERO; }
    let t1 = std::time::Instant::now();
    for _ in 0..steps { s.perceive(&w, &[], STEP, &mut out); advance(&mut w); }
    let stat = t1.elapsed().as_secs_f64() / steps as f64;
    println!("perceive 40v40: attackers moving {:.1} us/call, all static {:.1} us/call; 1800 calls ~ {:.3} s / {:.3} s", moving * 1e6, stat * 1e6, moving * 1800.0, stat * 1800.0);
}

#[test]
#[ignore]
fn bench_sight_call() {
    let w = world(1, vec![], vec![]);
    let t0 = std::time::Instant::now();
    let mut acc = 0.0;
    for i in 0..10000 { acc += w.terrain.sight(V2::new(100.0, 200.0 + (i % 7) as f64).with_z(1.6), V2::new(300.0, 750.0).with_z(0.25)).transmittance; }
    println!("sight 590 m: {:.2} us/call ({acc})", t0.elapsed().as_secs_f64() / 10000.0 * 1e6);
}

/// Rolling terrain with woods, for the clearance test and the hilly benchmark.
fn hilly(w: &mut World) {
    let t = &mut w.terrain;
    for j in 0..t.ny {
        for i in 0..t.nx {
            let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
            let k = j * t.nx + i;
            t.height_m[k] = (4.0 * (x / 130.0).sin() * (y / 170.0).cos() + 2.0 * (y / 60.0).sin()) as f32;
            if ((x / 90.0).sin() * (y / 110.0).sin()) > 0.7 { t.veg_height_m[k] = 8.0; t.veg_extinction[k] = 0.1; }
        }
    }
}

/// The accelerated sight query agrees with `Terrain::sight` (same samples), including walls,
/// hedges, ground blocking and woods.
#[test]
fn fast_sight_matches_terrain_sight() {
    let mut w = world(1, vec![], vec![]);
    hilly(&mut w);
    w.terrain.walls.push(Wall { a: V2::new(500.0, 100.0), b: V2::new(520.0, 900.0), height_m: 2.0, thickness_m: 0.5, material: Material::Stone });
    w.terrain.walls.push(Wall { a: V2::new(100.0, 300.0), b: V2::new(900.0, 320.0), height_m: 1.5, thickness_m: 1.0, material: Material::Hedge });
    let mut c = crate::clearance::Clearance::default();
    let mut rng = rb_core::Rng::stream(9, &[1]);
    let min = crate::params::MIN_TRANSMITTANCE.v();
    let (mut clear, mut partial, mut blocked) = (0, 0, 0);
    for _ in 0..4000 {
        let a = V2::new(rng.range(0.0, 1000.0), rng.range(0.0, 1000.0));
        let b = V2::new(rng.range(0.0, 1000.0), rng.range(0.0, 1000.0));
        let za = w.terrain.ground(a) + rng.range(0.3, 12.0);
        let zb = w.terrain.ground(b) + rng.range(0.2, 12.0);
        let (a3, b3) = (a.with_z(za), b.with_z(zb));
        let s = w.terrain.sight(a3, b3);
        let reference = (!s.blocked && s.transmittance > min).then_some(s.transmittance);
        let fast = c.sight(&w.terrain, a3, b3, min);
        match (reference, fast) {
            (None, None) => blocked += 1,
            (Some(x), Some(y)) => {
                assert!((x - y).abs() < 1e-6, "{a3:?} {b3:?}: {x} vs {y}");
                if x == 1.0 { clear += 1 } else { partial += 1 }
            }
            // Only a sample exactly at the ground or at the cut-off could differ by rounding.
            (x, y) => panic!("{a3:?} {b3:?}: {x:?} vs {y:?} ({s:?})"),
        }
    }
    assert!(clear > 100 && partial > 100 && blocked > 100, "{clear} {partial} {blocked}");
}

/// Same as bench_perceive_40v40 on rolling, partly wooded terrain.
#[test]
#[ignore]
fn bench_perceive_40v40_hilly() {
    let mut ps = Vec::new();
    for i in 0..40u32 {
        let mut p = person(i, 0, 0, V2::new(100.0 + 20.0 * i as f64, 200.0), Posture::Standing);
        p.vel = V2::new(0.0, 1.4);
        ps.push(p);
    }
    for i in 40..80u32 { ps.push(person(i, 1, 1, V2::new(100.0 + 20.0 * (i - 40) as f64, 800.0), Posture::Prone)); }
    let mut w = world(7, ps, vec![unit(0, 0, (0..40).collect()), unit(1, 1, (40..80).collect())]);
    hilly(&mut w);
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    let steps = 400;
    let t0 = std::time::Instant::now();
    let mut seen = 0usize;
    for _ in 0..steps {
        s.perceive(&w, &[], STEP, &mut out);
        seen += out.iter().flatten().filter(|p| matches!(p, Percept::Saw { .. })).count();
        for p in w.persons.iter_mut() { let v = p.vel; p.pos = p.pos + v * STEP; }
        advance(&mut w);
    }
    let el = t0.elapsed().as_secs_f64() / steps as f64;
    println!("perceive 40v40 hilly, attackers moving: {:.1} us/call (1800 calls ~ {:.3} s); mean Saw percepts/call {:.0}; LOS queries/call {:.0}", el * 1e6, el * 1800.0, seen as f64 / steps as f64, s.los_queries as f64 / steps as f64);
    // Firefight phase: every step 12 defenders fire (reports in the noise field) and 6 rounds
    // crack past attackers; everyone halted.
    for p in w.persons.iter_mut() { p.vel = V2::ZERO; }
    let t1 = std::time::Instant::now();
    let mut heard = 0usize;
    for step in 0..steps {
        let t = w.t;
        w.noise.prune(t);
        let mut stim = Vec::new();
        for k in 0..12u32 {
            let sh = 40 + (step as u32 * 7 + k * 3) % 40;
            let from = w.persons[sh as usize].pos;
            w.noise.recent.push(rb_core::world::Sound { pos: from, db_1m: 160.0, t: t - 0.04 * k as f64, source: Some(PersonId(sh)), kind: rb_core::world::SoundKind::Shot });
            w.persons[sh as usize].last_shot_t = t;
            stim.push(Stimulus::Shot { shooter: PersonId(sh), from, class: WeaponClass::Rifle, db_1m: 160.0 });
            if k < 6 { stim.push(Stimulus::NearMiss { shooter: PersonId(sh), victim: PersonId((sh * 3 + k) % 40), miss_m: 4.0, supersonic: true, from }); }
        }
        s.perceive(&w, &stim, STEP, &mut out);
        heard += out.iter().flatten().filter(|p| matches!(p, Percept::HeardShot { .. })).count();
        advance(&mut w);
    }
    let el = t1.elapsed().as_secs_f64() / steps as f64;
    println!("perceive 40v40 hilly, firefight (12 shots/step, ~120 sounds in the noise field): {:.1} us/call; HeardShot percepts/call {:.0}", el * 1e6, heard as f64 / steps as f64);
}

// ---------------------------------------------------------------- smoke

fn cloud(at: V2, centre_depth: f64) -> rb_core::world::SmokeCloud {
    rb_core::world::SmokeCloud { kind: rb_core::world::SmokeKind::Hc, source: None, pos: at, sigma_m: 8.0, height_m: 12.0, centre_depth, born: 0.0, emit_until: 600.0 }
}

/// Standing, still target at 200 m.
fn walker(seed: u64) -> World { pair(seed, 200.0, Posture::Standing) }

#[test]
fn smoke_blocks_detection_on_the_line_only() {
    // Opaque cloud astride the line at mid-range: never detected in 2 minutes.
    for seed in 0..50 {
        let mut w = walker(seed);
        w.smoke.push(cloud(V2::new(200.0, 500.0), 6.0));
        assert!(w.smoke_transmittance(w.persons[0].eye(0.0), V2::new(300.0, 500.0).with_z(1.2)) < 0.05);
        assert_eq!(detect_time(w, 120.0, |_| {}), 120.0, "seed {seed}");
    }
    // The same cloud 60 m off the line changes nothing (identical draws, identical times).
    let mut n_det = 0;
    for seed in 0..50 {
        let base = detect_time(walker(seed), 120.0, |_| {});
        let mut w = walker(seed);
        w.smoke.push(cloud(V2::new(200.0, 560.0), 6.0));
        assert_eq!(detect_time(w, 120.0, |_| {}), base, "seed {seed}");
        if base < 120.0 { n_det += 1; }
    }
    assert!(n_det > 25, "{n_det}");
}

#[test]
fn smoke_drops_existing_track() {
    let mut w = pair(1, 200.0, Posture::Standing);
    w.persons[1].vel = V2::new(0.0, 1.4);
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    for _ in 0..200 {
        s.perceive(&w, &[], STEP, &mut out);
        if s.is_tracking(PersonId(0), PersonId(1)) { break }
        advance(&mut w);
    }
    assert!(s.is_tracking(PersonId(0), PersonId(1)));
    // The sight cache holds the clear line; smoke must still take effect at once.
    let mid = (w.persons[0].pos + w.persons[1].pos) * 0.5;
    w.smoke.push(cloud(mid, 6.0));
    advance(&mut w);
    s.perceive(&w, &[], STEP, &mut out);
    assert!(!s.is_tracking(PersonId(0), PersonId(1)));
    assert!(!out[0].iter().any(|p| matches!(p, Percept::Saw { .. })));
}

#[test]
fn muzzle_flash_through_thin_smoke() {
    // Firing prone rifleman at 300 m behind thin smoke (transmittance ~0.25): still found, later.
    let run = |depth: Option<f64>| -> Vec<f64> {
        (0..200).map(|seed| {
            let mut w = pair(seed, 300.0, Posture::Prone);
            w.persons[0].watch = None;
            if let Some(d) = depth { w.smoke.push(cloud(V2::new(250.0, 500.0), d)); }
            detect_time(w, 600.0, |w| { if (w.t % 4.0) < 1e-9 { w.persons[1].last_shot_t = w.t; } })
        }).collect()
    };
    let clear = median(run(None));
    let thin = median(run(Some(1.4)));
    println!("firing rifleman 300 m: clear median {clear} s, thin smoke median {thin} s");
    assert!(thin > clear && thin < 300.0, "{clear} {thin}");
}

// ---------------------------------------------------------------- hearing in noise

fn rifle_shot_at(w: &mut World, shooter: u32, t: f64) -> Stimulus {
    let from = w.persons[shooter as usize].pos;
    w.noise.recent.push(rb_core::world::Sound { pos: from, db_1m: 157.0, t, source: Some(PersonId(shooter)), kind: rb_core::world::SoundKind::Shot });
    Stimulus::Shot { shooter: PersonId(shooter), from, class: WeaponClass::Rifle, db_1m: 157.0 }
}

/// The comms crate's calibration firefight around `centre` (own squad at 15-40 m, enemy MG
/// section at ~250 m, all in the last second).
fn firefight(w: &mut World, centre: V2, t: f64) {
    use rb_core::world::{Sound, SoundKind};
    let own = [(15.0, 0.3), (20.0, 2.0), (25.0, -2.5), (30.0, 1.2), (40.0, -1.0)];
    for (k, (r, a)) in own.iter().enumerate() {
        w.noise.recent.push(Sound { pos: centre + V2::from_angle(*a) * *r, db_1m: 160.0, t: t - 0.15 * k as f64, source: None, kind: SoundKind::Shot });
    }
    for k in 0..8 {
        w.noise.recent.push(Sound { pos: centre + V2::new(0.0, 250.0 + 5.0 * k as f64), db_1m: 162.0, t: t - 0.1 * k as f64, source: None, kind: SoundKind::Shot });
    }
}

fn heard(out: &[Vec<Percept>]) -> Option<(f64, Option<WeaponClass>)> {
    out[0].iter().find_map(|p| match p { Percept::HeardShot { bearing_err, class, .. } => Some((*bearing_err, *class)), _ => None })
}

#[test]
fn distant_shot_heard_in_firefight_but_masked_by_coincident_blast() {
    let make = || { let mut w = pair(5, 700.0, Posture::Prone); w.t = 10.0; w.tick = 100; w };
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    // Quiet: heard, and its own entry in the noise field does not mask it.
    let mut w = make();
    let shot = rifle_shot_at(&mut w, 1, 9.9);
    s.perceive(&w, &[shot], STEP, &mut out);
    let (quiet_sd, _) = heard(&out).expect("heard in quiet");
    // Firefight around the listener: still heard between reports, but direction is worse.
    let mut w = make();
    let c = w.persons[0].pos;
    firefight(&mut w, c, 10.0);
    let (_, imp) = w.noise.level_parts(w.persons[0].pos, 10.0);
    println!("firefight impulsive 1-s level {imp:.1} dB; rally voice reach {:.1} m", crate::integrate::rally_voice_reach_m(&w, w.persons[0].pos));
    let shot = rifle_shot_at(&mut w, 1, 9.9);
    let mut s = HumanSenses::new(); // fresh: the din index is cached for a second
    s.perceive(&w, &[shot], STEP, &mut out);
    let (din_sd, _) = heard(&out).expect("heard between reports");
    assert!(din_sd > 1.3 * quiet_sd, "{quiet_sd} {din_sd}");
    // An MG burst 3 m away arriving at the same instant masks it.
    let mut w = make();
    let shot = rifle_shot_at(&mut w, 1, 9.0);
    let arrive = 9.0 + 700.0 / 343.0;
    w.noise.recent.push(rb_core::world::Sound { pos: w.persons[0].pos + V2::new(0.0, 3.0), db_1m: 160.0, t: arrive - 3.0 / 343.0, source: None, kind: rb_core::world::SoundKind::Shot });
    s.perceive(&w, &[shot], STEP, &mut out);
    assert!(heard(&out).is_none());
}

// ---------------------------------------------------------------- rallying

/// Man 0 (rifleman, unit 0) and his squad leader 2 at distance `lead_d`; enemy 1 far away.
fn squad(lead_d: f64) -> World {
    let mut w = pair(1, 300.0, Posture::Prone);
    let mut l = person(2, 0, 0, V2::new(100.0, 500.0 + lead_d), Posture::Prone);
    l.billet = rb_core::org::Billet::SquadLeader;
    l.skills.leadership = 0.8;
    w.persons.push(l);
    w.units[0].members = vec![PersonId(2), PersonId(0)];
    w
}

fn friend_percepts(w: &World) -> Vec<Vec<Percept>> {
    vec![vec![Percept::SawFriend { who: PersonId(2), pos: w.persons[2].pos, down: false }], vec![], vec![]]
}

/// Seconds from a 3-round burst at 2 m until man 0 is Steady again (`din`: a firefight goes on
/// around him, not aimed at him).
fn time_to_unpin(mut w: World, din: bool) -> f64 {
    let c = w.persons[0].pos;
    let noise = |w: &mut World| if din { let t = w.t; w.noise.prune(t); firefight(w, c, t); };
    noise(&mut w);
    let mut s = HumanSenses::new();
    let mut pc = friend_percepts(&w);
    pc[0].extend(vec![Percept::NearMiss { miss_m: 2.0, from_bearing: None, supersonic: true }; 3]);
    s.integrate(&mut w, &pc, &[], STEP);
    assert_eq!(w.persons[0].nerve.state, NerveState::Pinned);
    for i in 1..400 {
        advance(&mut w);
        noise(&mut w);
        let pc = friend_percepts(&w);
        s.integrate(&mut w, &pc, &[], STEP);
        if w.persons[0].nerve.state == NerveState::Steady { return i as f64 * STEP }
    }
    f64::INFINITY
}

#[test]
fn leader_presence_rallies_pinned_man() {
    let alone = time_to_unpin(squad(60.0), false);
    let rallied = time_to_unpin(squad(10.0), false);
    // In a firefight his shout carries ~18 m: not to 24 m, but to 10 m.
    let noisy_far = time_to_unpin(squad(24.0), true);
    let noisy_close = time_to_unpin(squad(10.0), true);
    println!("unpinned after: leader 60 m {alone} s, leader 10 m {rallied} s; in a firefight leader 24 m {noisy_far} s, 10 m {noisy_close} s");
    assert!(rallied < 0.7 * alone, "{alone} {rallied}");
    assert_eq!(noisy_far, alone, "voice drowned out: no rally");
    assert!(noisy_close < 0.7 * alone);
    // A pinned man next to a leader also needs more fire to go down at all.
    let mut w = squad(5.0);
    let mut s = HumanSenses::new();
    let mut pc = friend_percepts(&w);
    pc[0].push(Percept::NearMiss { miss_m: 1.5, from_bearing: None, supersonic: true });
    s.integrate(&mut w, &pc, &[], STEP);
    let mut w2 = squad(60.0);
    s.integrate(&mut w2, &pc, &[], STEP);
    assert!((w.persons[0].nerve.suppression - w2.persons[0].nerve.suppression).abs() < 1e-9);
    let supp = w.persons[0].nerve.suppression;
    let pin_on = crate::params::PIN_ON.v();
    if supp > pin_on && supp < pin_on * (1.0 + crate::params::RALLY_PIN_ON_K.v() * 0.8) {
        assert_eq!(w.persons[0].nerve.state, NerveState::Steady);
        assert_eq!(w2.persons[0].nerve.state, NerveState::Pinned);
    }
}

/// Sustained close fire until Shaken, then quiet: seconds of quiet until Steady.
fn shaken_recovery(lead_d: f64) -> (f64, f64) {
    let mut w = squad(lead_d);
    let mut s = HumanSenses::new();
    let mut t_shaken = None;
    for i in 0..2400 {
        let mut pc = friend_percepts(&w);
        pc[0].push(Percept::NearMiss { miss_m: 3.0, from_bearing: None, supersonic: true });
        s.integrate(&mut w, &pc, &[], STEP);
        advance(&mut w);
        if w.persons[0].nerve.state == NerveState::Shaken { t_shaken = Some(i as f64 * STEP); break }
    }
    let t_shaken = t_shaken.expect("shaken");
    for i in 0..4000 {
        let pc = friend_percepts(&w);
        s.integrate(&mut w, &pc, &[], STEP);
        advance(&mut w);
        if w.persons[0].nerve.state == NerveState::Steady { return (t_shaken, i as f64 * STEP) }
        assert_ne!(w.persons[0].nerve.state, NerveState::Broken);
    }
    (t_shaken, f64::INFINITY)
}

#[test]
fn shaken_men_recover_over_minutes_faster_with_leader() {
    let (shaken_alone, rec_alone) = shaken_recovery(60.0);
    let (shaken_led, rec_led) = shaken_recovery(10.0);
    println!("shaken after {shaken_alone} s (leader away) / {shaken_led} s (leader near); recovered after {rec_alone} s / {rec_led} s of quiet");
    assert!(shaken_led > shaken_alone, "leader presence delays shaking");
    assert!((60.0..=600.0).contains(&rec_alone), "recovers over minutes: {rec_alone}");
    assert!(rec_led < 0.8 * rec_alone, "{rec_led} vs {rec_alone}");
}

#[test]
fn a_man_behind_a_parapet_toward_the_threat_counts_as_protected() {
    let mut p = person(0, 0, 0, V2::new(100.0, 100.0), Posture::Prone);
    p.facing = std::f64::consts::FRAC_PI_2; // facing +y
    let mut w = world(1, vec![p], vec![unit(0, 0, vec![0])]);
    assert!(!crate::integrate::protected(&w, &w.persons[0]), "open ground");
    // parapet 0.9 m in front, 1 m thick, 0.8 m high
    w.terrain.walls.push(Wall { a: V2::new(99.0, 100.9), b: V2::new(101.0, 100.9), height_m: 0.8, thickness_m: 1.0, material: Material::Earth });
    assert!(crate::integrate::protected(&w, &w.persons[0]));
    // the same wall behind him gives no protection from the front
    w.persons[0].facing = -std::f64::consts::FRAC_PI_2;
    assert!(!crate::integrate::protected(&w, &w.persons[0]));
}
