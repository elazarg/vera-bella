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
    let mut pc = vec![vec![Percept::NearMiss { miss_m: 2.0, from_bearing: Some(0.0) }], vec![]];
    s.integrate(&mut w, &pc, &[], STEP);
    let s0 = w.persons[0].nerve.suppression;
    assert!((s0 - susc).abs() < 1e-9, "{s0}");
    pc[0] = vec![Percept::NearMiss { miss_m: 10.0, from_bearing: None }];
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
    let burst = vec![vec![Percept::NearMiss { miss_m: 2.0, from_bearing: None }; 3], vec![]];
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
    let pc = vec![vec![Percept::NearMiss { miss_m: 5.0, from_bearing: None }], vec![]];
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
    let saw = vec![vec![Percept::Saw { key: ContactKey(1), pos: V2::new(402.0, 501.0), err_m: 4.0, side: None, posture: Posture::Prone, firing: true, down: false }], vec![]];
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
    let saw = vec![vec![Percept::Saw { key: ContactKey(1), pos: V2::new(398.0, 505.0), err_m: 4.0, side: None, posture: Posture::Prone, firing: false, down: false }], vec![], vec![]];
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

#[test]
fn clearance_is_conservative() {
    let mut w = world(1, vec![], vec![]);
    hilly(&mut w);
    w.terrain.walls.push(Wall { a: V2::new(500.0, 100.0), b: V2::new(520.0, 900.0), height_m: 2.0, thickness_m: 0.5, material: Material::Stone });
    let mut c = crate::clearance::Clearance::default();
    let mut rng = rb_core::Rng::stream(9, &[1]);
    let mut clear = 0;
    for _ in 0..4000 {
        let a = V2::new(rng.range(0.0, 1000.0), rng.range(0.0, 1000.0));
        let b = V2::new(rng.range(0.0, 1000.0), rng.range(0.0, 1000.0));
        let za = w.terrain.ground(a) + rng.range(0.3, 12.0);
        let zb = w.terrain.ground(b) + rng.range(0.2, 12.0);
        let (a3, b3) = (a.with_z(za), b.with_z(zb));
        if c.clear(&w.terrain, a3, b3) {
            clear += 1;
            let s = w.terrain.sight(a3, b3);
            assert!(!s.blocked && s.transmittance == 1.0, "{a3:?} {b3:?} {s:?}");
        }
    }
    assert!(clear > 100, "accelerator should fire sometimes ({clear})");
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
    println!("perceive 40v40 hilly, attackers moving: {:.1} us/call (1800 calls ~ {:.3} s); mean Saw percepts/call {:.0}; LOS queries/call {:.0}, of which full Terrain::sight {:.0}", el * 1e6, el * 1800.0, seen as f64 / steps as f64, s.los_queries as f64 / steps as f64, s.los_full as f64 / steps as f64);
}
