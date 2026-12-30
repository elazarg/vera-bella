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
fn visual_attention_respects_the_watch_the_near_field_and_other_observers() {
    use rb_core::belief::{Attention, AttentionKind, EnemyExpectation, ExpectedEnemy, Focus};
    let mut w = pair(1, 300.0, Posture::Standing);
    w.t = 1.5;
    let rate = |w: &World| {
        let (obs, tgt) = (&w.persons[0], &w.persons[1]);
        crate::hazard(w, obs, tgt, obs.pos.dist(tgt.pos), 1.0)
    };
    let watched = rate(&w);
    w.persons[0].watch = None;
    let scanning = rate(&w);
    w.persons[0].belief.attention = Some(Box::new(Attention {
        focus: Some(Focus { since: 1.0, until: 2.0, kind: AttentionKind::Sound(rb_core::belief::AttendedSound::Movement), sector: Some(0) }),
        ..Default::default()
    }));
    assert!(rate(&w) > scanning, "a sound to the east draws the search east");
    w.persons[0].watch = Some((0.0, 0.5));
    assert_eq!(rate(&w), watched);
    w.persons[0].watch = None;
    w.persons[0].belief.expectation = Some(EnemyExpectation::briefing(1.5, ExpectedEnemy::Infantry, 0.6));
    let obs = &w.persons[0];
    assert_eq!(crate::visual_search(obs, w.t, STEP, 4.0), (1.0, obs.belief.search_bias(w.t, obs.side)));

    // Reading a message takes time from deliberate search. The additive reflex at
    // arm's length must survive unchanged, including for someone facing elsewhere.
    w.persons[0].belief = Default::default();
    w.persons[1].pos = w.persons[0].pos + V2::new(2.0, 0.0);
    let near = rate(&w);
    w.persons[0].belief.attention = Some(Box::new(Attention {
        focus: Some(Focus { since: 1.0, until: 2.0, kind: AttentionKind::Message(rb_core::belief::AttendedMessage::Order), sector: None }),
        ..Default::default()
    }));
    let obs = &w.persons[0];
    let reflex = crate::near_field(2.0) * crate::target_factor(&w, &w.persons[1], false) * crate::attention_base(obs);
    let available = obs.belief.free_search(w.t, 0.0, obs.side).0;
    assert!(rate(&w) < near && (rate(&w) - reflex - available * (near - reflex)).abs() < 1e-12);
}

#[test]
fn visual_attention_reduces_new_acquisitions_over_the_elapsed_interval_only() {
    use rb_core::belief::{Attention, AttentionKind, Focus};
    let mut w = pair(0, 300.0, Posture::Standing);
    w.persons[0].watch = None;
    w.persons[1].vel = V2::new(0.0, 1.4);
    w.persons[1].last_shot_t = 1.0;
    w.t = 2.5;
    w.tick = 25;
    // The task has already ended at the instant of this look, but occupied half
    // of the preceding two seconds. Compare the same pair's draw in each world.
    let mut delayed = 0;
    for seed in 0..64 {
        w.seed = seed;
        let mut out = Vec::new();
        let mut clear = HumanSenses::new();
        w.persons[0].belief.attention = None;
        clear.perceive(&w, &[], 2.0, &mut out);
        let seen = clear.is_tracking(PersonId(0), PersonId(1));
        let mut busy = HumanSenses::new();
        w.persons[0].belief.attention = Some(Box::new(Attention {
            focus: Some(Focus { since: 1.0, until: 2.0, kind: AttentionKind::Task, sector: None }),
            ..Default::default()
        }));
        busy.perceive(&w, &[], 2.0, &mut out);
        let acquired = busy.is_tracking(PersonId(0), PersonId(1));
        assert!(!acquired || seen);
        if seen && !acquired {
            delayed += 1;
            clear.perceive(&w, &[], 2.0, &mut out);
            assert!(clear.is_tracking(PersonId(0), PersonId(1)), "an existing track needs no new search");
        }
    }
    assert!(delayed > 0);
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
    let pc = vec![vec![Percept::HeardShot { bearing: 0.05, bearing_err: 0.4, range_est_m: 350.0, class: Some(WeaponClass::Lmg), key: None, foe: None }], vec![]];
    s.integrate(&mut w, &pc, &[], STEP);
    let b = &w.persons[0].belief;
    assert_eq!(b.contacts.len(), 1);
    assert!(b.contacts[0].heard_only);
    assert!(b.contacts[0].err_m > 100.0);
    assert_eq!(b.threat_bearing, Some(0.05));
    // A second shot from roughly the same place merges.
    let pc2 = vec![vec![Percept::HeardShot { bearing: -0.1, bearing_err: 0.4, range_est_m: 250.0, class: None, key: None, foe: None }], vec![]];
    advance(&mut w);
    s.integrate(&mut w, &pc2, &[], STEP);
    assert_eq!(w.persons[0].belief.contacts.len(), 1);
    // A shot from behind is a separate contact.
    let pc3 = vec![vec![Percept::HeardShot { bearing: 3.0, bearing_err: 0.3, range_est_m: 300.0, class: None, key: None, foe: None }], vec![]];
    s.integrate(&mut w, &pc3, &[], STEP);
    assert_eq!(w.persons[0].belief.contacts.len(), 2);
    // Seeing the first shooter replaces the heard contact, keeping the class.
    let saw = vec![vec![Percept::Saw { key: ContactKey(1), pos: V2::new(402.0, 501.0), err_m: 4.0, side: None, posture: Posture::Prone, firing: true, down: false, class: None, cues: Default::default() }], vec![]];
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
    let m = Message { sequence: 0, id: MsgId(sender as u64), sender: PersonId(sender), sender_side: Side(0), channel: Channel::Voice { shout: true }, to, content: content.clone(), emitted_at: 0.0, origin, duration_s: 1.0 };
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
        msg(2, Addressee::Unit(UnitId(0)), Content::Report(Report::Contact { at: V2::new(400.0, 520.0), err_m: 20.0, count: 2, side: Some(Side(1)), observed_at: 0.0 }), V2::new(100.0, 560.0)),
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
    let saw = vec![vec![Percept::Saw { key: ContactKey(1), pos: V2::new(398.0, 505.0), err_m: 4.0, side: None, posture: Posture::Prone, firing: false, down: false, class: None, cues: Default::default() }], vec![], vec![]];
    s.integrate(&mut w, &saw, &[], STEP);
    let b = &w.persons[0].belief;
    assert_eq!(b.contacts.len(), 1);
    assert_eq!(b.contacts[0].side, Some(Side(1)), "side from the report kept");
}

#[test]
fn a_radio_armour_warning_keeps_its_error_age_and_source() {
    use rb_core::belief::ContactSource;
    use rb_core::platform::{platform_key, PlatformClass, PlatformId};
    let mut w = pair(1, 300.0, Posture::Prone);
    w.persons.push(person(2, 0, 0, V2::new(100.0, 560.0), Posture::Prone));
    w.units[0].members.push(PersonId(2));
    let key = platform_key(PlatformId(3));
    let at = V2::new(650.0, 500.0);
    let report = Report::Armour { key: Some(key), at, observed_at: 0.0 };
    let mut call = msg(2, Addressee::Person(PersonId(0)), Content::Report(report), V2::ZERO);
    call.msg.channel = Channel::Radio { net: rb_core::c2::Net::Tank };
    let percepts = [vec![], vec![], vec![]];
    let mut senses = HumanSenses::new();
    w.t = 5.0;
    call.quality = Reception::Garbled;
    senses.integrate(&mut w, &percepts, &[vec![call.clone()], vec![], vec![]], STEP);
    assert!(w.persons[0].belief.vehicle(key).is_none());
    call.quality = Reception::Clear;
    let inbox = [vec![call], vec![], vec![]];
    senses.integrate(&mut w, &percepts, &inbox, STEP);
    let c = w.persons[0].belief.vehicle(key).unwrap().clone();
    assert_eq!(c.source, ContactSource::Reported(PersonId(2)));
    assert_eq!((c.side, c.class), (Some(Side(1)), Some(PlatformClass::Tank)));
    assert_ne!(c.pos, at);
    assert!(c.err_m > crate::params::REPORT_ERR_M.v());
    assert!(!c.visible && !c.visually_identified && !c.own_firing_mark());
    assert_eq!((c.type_name, c.turret_bearing), (None, None));
    advance(&mut w);
    senses.integrate(&mut w, &percepts, &inbox, STEP);
    let again = w.persons[0].belief.vehicle(key).unwrap();
    assert_eq!((again.pos, again.last_seen), (c.pos, 0.0));
    assert!(again.err_m > c.err_m);
}

#[test]
fn a_formation_report_keeps_its_age_and_uncertainty() {
    use rb_core::belief::{ApparentSize, FormationMark, FORMATION_MEMORY_S};
    let mut w = pair(1, 300.0, Posture::Prone);
    w.persons.push(person(2, 0, 0, V2::new(100.0, 560.0), Posture::Prone));
    w.units[0].members.push(PersonId(2));
    let mark = FormationMark {
        pos: V2::new(250.0, 500.0), err_m: 25.0, extent_m: 15.0, side: None,
        size: ApparentSize::Unclear, motion: rb_core::ports::RelDir::Toward,
        observed_at: 0.0, reported_by: None,
    };
    let heard = msg(2, Addressee::Person(PersonId(0)), Content::Report(Report::Formation(mark)), V2::ZERO);
    let inbox = [vec![heard], vec![], vec![]];
    let percepts = [vec![], vec![], vec![]];
    let mut senses = HumanSenses::new();
    for t in [2.0, 3.0] {
        w.t = t;
        senses.integrate(&mut w, &percepts, &inbox, STEP);
        assert_eq!(w.persons[0].belief.formations, [FormationMark { reported_by: Some(PersonId(2)), ..mark }]);
        assert!(w.persons[0].belief.contacts.is_empty());
    }
    w.t = FORMATION_MEMORY_S + 1.0;
    senses.integrate(&mut w, &percepts, &inbox, STEP);
    assert!(w.persons[0].belief.formations.is_empty());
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
    c.prepare(&w.terrain);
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
    vec![vec![Percept::SawFriend { who: PersonId(2), pos: w.persons[2].pos, down: false, cues: Default::default() }], vec![], vec![]]
}

#[test]
fn a_wounded_leader_can_still_report_taking_command() {
    use rb_core::belief::FriendStatus;
    let mut w = squad(8.0);
    let mut s = HumanSenses::new();
    let leader = |w: &World| w.persons[0].belief.leader_of(UnitId(0), &w.units[0].members, PersonId(0));
    let report = |s: &mut HumanSenses, w: &mut World, what: Report, sent, received, quality| {
        let mut r = msg(2, Addressee::Person(PersonId(0)), Content::Report(what), w.persons[2].pos);
        r.msg.emitted_at = sent;
        r.at = received;
        r.quality = quality;
        w.t = received;
        s.integrate(w, &[vec![], vec![], vec![]], &[vec![r], vec![], vec![]], STEP);
    };
    let command = Report::Command { unit: UnitId(0) };
    report(&mut s, &mut w, Report::Wounded, 5.0, 6.0, Reception::Clear);
    assert_eq!(leader(&w), Some(PersonId(0)));
    report(&mut s, &mut w, command.clone(), 7.0, 8.0, Reception::Garbled);
    assert_eq!(leader(&w), Some(PersonId(0)));
    report(&mut s, &mut w, command.clone(), 9.0, 10.0, Reception::Clear);
    assert_eq!(leader(&w), Some(PersonId(2)));
    assert_eq!(w.persons[0].belief.leader_of(UnitId(1), &w.units[0].members, PersonId(0)), Some(PersonId(0)), "only the unit named");
    let saw = friend_percepts(&w);
    w.t = 11.0;
    s.integrate(&mut w, &saw, &[], STEP);
    let mark = w.persons[0].belief.friend(PersonId(2)).unwrap();
    assert_eq!(mark.status, FriendStatus::Wounded);
    assert_eq!(mark.at, 11.0);
    assert_eq!(leader(&w), Some(PersonId(2)), "a fresh position isn't a fresh wound");
    report(&mut s, &mut w, Report::Wounded, 12.0, 13.0, Reception::Clear);
    report(&mut s, &mut w, command.clone(), 11.0, 14.0, Reception::Clear);
    assert_eq!(leader(&w), Some(PersonId(0)), "a delayed claim predating the injury");
    report(&mut s, &mut w, command.clone(), 15.0, 16.0, Reception::Clear);
    report(&mut s, &mut w, command, 10.0, 17.0, Reception::Clear);
    assert_eq!(leader(&w), Some(PersonId(2)), "an old message cannot displace a newer claim");
    let mut fallen = saw;
    if let Percept::SawFriend { down, .. } = &mut fallen[0][0] { *down = true; }
    w.t = 18.0;
    s.integrate(&mut w, &fallen, &[], STEP);
    report(&mut s, &mut w, Report::Wounded, 13.0, 19.0, Reception::Clear);
    assert_eq!(leader(&w), Some(PersonId(0)), "seen down since taking command");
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

// ---------------------------------------------------------------- person cues and the situation estimate (docs/04)

use rb_core::belief::Evidence;
use rb_core::person::Busy;
use rb_core::ports::{Detail, Display, Gait, PersonCues, RelDir, Sighted};

/// Blue squad on a line facing east (threat east), red far east. Person 0 is the observer
/// (rear man, at x=100), members `ids` of unit 0 in succession order (leader first).
fn blue_squad(pos: &[(f64, f64)], leader: u32) -> World {
    let mut ps: Vec<_> = pos.iter().enumerate().map(|(i, &(x, y))| {
        let mut p = person(i as u32, 0, 0, V2::new(x, y), Posture::Standing);
        p.watch = Some((0.0, 0.8));
        p.belief.threat_bearing = Some(0.0);
        p.belief.under_fire_at = Some(0.0); // fire from the east just now: a threat is believed
        p
    }).collect();
    ps[leader as usize].billet = rb_core::org::Billet::SquadLeader;
    let n = ps.len() as u32;
    ps.push(person(n, 1, 1, V2::new(900.0, 500.0), Posture::Prone));
    let mut members: Vec<u32> = vec![leader];
    members.extend((0..n).filter(|&i| i != leader));
    world(3, ps, vec![unit(0, 0, members), unit(1, 1, vec![n])])
}

fn friend_cues(out: &[Vec<Percept>], o: usize, who: u32) -> Option<PersonCues> {
    out[o].iter().find_map(|p| match p { Percept::SawFriend { who: w, cues, .. } if w.0 == who => Some(*cues), _ => None })
}

fn step_world(w: &mut World) { for p in w.persons.iter_mut() { let v = p.vel; p.pos = p.pos + v * STEP; } advance(w); }

#[test]
fn cue_levels_follow_range_attention_and_dwell() {
    // Rear man 0; a friend rushing east at 30 m (near: no sight line needed), at 120 m, 300 m.
    let mut w = blue_squad(&[(100.0, 500.0), (130.0, 500.0), (220.0, 500.0), (400.0, 500.0)], 0);
    for i in 1..4 { w.persons[i].vel = V2::new(5.0, 0.0); w.persons[i].pace = Pace::Rush; }
    w.persons[1].last_shot_t = 0.0;
    w.persons[1].busy = Busy::Throwing { until: 10.0 };
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    s.perceive(&w, &[], STEP, &mut out);
    let c = friend_cues(&out, 0, 1).unwrap();
    assert_eq!(c.level, Detail::L1, "first glimpse: no dwell yet for L2 ({c:?})");
    assert_eq!(c.motion.unwrap().gait, Gait::Rush);
    assert_eq!(c.motion.unwrap().dir, RelDir::Toward);
    // After 1 s of dwell: firing, throwing, facing.
    advance(&mut w); s.perceive(&w, &[], STEP, &mut out);
    advance(&mut w); s.perceive(&w, &[], STEP, &mut out);
    let c = friend_cues(&out, 0, 1).unwrap();
    assert_eq!(c.level, Detail::L3, "{c:?}");
    assert!(c.firing.is_some() && c.facing.is_some());
    assert!(out[0].iter().any(|p| matches!(p, Percept::SawThrow { by: Sighted::Friend(PersonId(1)), .. })));
    // Standing (friend range 150 m): 120 m in the watched sector reads posture and rush.
    let c2 = friend_cues(&out, 0, 2).unwrap();
    assert!(c2.level >= Detail::L1 && c2.motion.is_some(), "{c2:?}");
    assert!(c2.firing.is_none());
    // Beyond the friend range (300 m): not seen as a friend at all (presence model unchanged).
    assert!(friend_cues(&out, 0, 3).is_none());
    // Peripheral: looking away (west), the rush at 120 m is still made out (rush periph 200 m),
    // but the posture of a still man at 200 m would not be; here: firing at 30 m is (150 m).
    w.persons[0].watch = Some((std::f64::consts::PI, 0.5));
    advance(&mut w); s.perceive(&w, &[], STEP, &mut out);
    let c = friend_cues(&out, 0, 1).unwrap();
    assert!(c.firing.is_some() && c.facing.is_none(), "peripheral at 30 m: no L3 ({c:?})");
}

#[test]
fn smoke_blocks_friend_cues_and_what_they_tell() {
    let mut w = blue_squad(&[(100.0, 500.0), (130.0, 500.0)], 0);
    w.persons[1].vel = V2::new(5.0, 0.0);
    w.persons[1].pace = Pace::Rush;
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    s.perceive(&w, &[], STEP, &mut out);
    assert!(friend_cues(&out, 0, 1).unwrap().motion.is_some());
    w.smoke.push(cloud(V2::new(115.0, 500.0), 8.0));
    advance(&mut w);
    s.perceive(&w, &[], STEP, &mut out);
    // 30 m off and screened: a man rushing is heard (`HEAR_MOVE`, docs/37 §1), so perceived, but
    // no cues of what he does.
    assert!(friend_cues(&out, 0, 1).map_or(true, |c| c.motion.is_none()), "screened: no cues");
    // Situation: a screened rush tells the rear man nothing.
    let mut s2 = HumanSenses::new();
    for _ in 0..10 { step_world(&mut w); w.smoke[0].pos = (w.persons[0].pos + w.persons[1].pos) * 0.5; s2.perceive(&w, &[], STEP, &mut out); s2.integrate(&mut w, &out, &[], STEP); }
    let ph = w.persons[0].belief.situation.phase.advance_started;
    assert!((ph.v - crate::params::EV_PRIOR.v()).abs() < 1e-9, "{ph:?}");
}

#[test]
fn rear_man_infers_advance_from_front_men_rushing() {
    // Rear man 0 at x=100, leader 1 and men 2, 3 ahead at 20-40 m, all facing the enemy (east).
    let mut w = blue_squad(&[(100.0, 500.0), (120.0, 505.0), (130.0, 495.0), (140.0, 500.0)], 1);
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    for _ in 0..4 { s.perceive(&w, &[], STEP, &mut out); s.integrate(&mut w, &out, &[], STEP); step_world(&mut w); }
    let quiet = w.persons[0].belief.situation.phase.advance_started.p();
    for i in 1..4 { w.persons[i].vel = V2::new(4.5, 0.0); w.persons[i].pace = Pace::Rush; }
    let mut ps = vec![quiet];
    for _ in 0..8 {
        s.perceive(&w, &[], STEP, &mut out);
        s.integrate(&mut w, &out, &[], STEP);
        step_world(&mut w);
        ps.push(w.persons[0].belief.situation.phase.advance_started.p());
    }
    println!("advance-started p: {ps:?}");
    assert!(quiet < 0.15, "{quiet}");
    assert!(ps.windows(2).all(|x| x[1] >= x[0]));
    // Three men seen rushing for 4 s: about 1.8 log-odds (W_ADVANCE 0.3 per man per 2 s).
    assert!(*ps.last().unwrap() > 3.0 * quiet && *ps.last().unwrap() > 0.4, "{ps:?}");
    assert!(w.persons[0].belief.situation.momentum > 0.0);
}

/// Integrate-level fixture: observer 0 with leader 5 ahead; percepts built by hand.
fn ambiguity_world(training_months: f64, cohesion: f64) -> World {
    let mut w = blue_squad(&[(100.0, 500.0), (120.0, 500.0), (125.0, 505.0), (125.0, 495.0), (90.0, 520.0), (130.0, 500.0)], 5);
    w.persons[0].skills.training_months = training_months;
    w.units[0].cohesion = cohesion;
    w
}

fn moving_friend(w: &World, who: u32, gait: Gait, dir: RelDir) -> Percept {
    let cues = PersonCues { level: Detail::L2, posture: Some(Posture::Standing), motion: Some(rb_core::ports::MotionCue { gait, dir }), ..Default::default() };
    Percept::SawFriend { who: PersonId(who), pos: w.persons[who as usize].pos, down: false, cues }
}

/// Falling-back probability for observer 0 after `steps` steps of seeing `movers` go back.
fn falling_back_after(mut w: World, movers: &[u32], gait: Gait, steps: usize) -> f64 {
    let mut s = HumanSenses::new();
    for _ in 0..steps {
        let mut pc = vec![vec![]; w.persons.len()];
        pc[0].push(moving_friend(&w, 5, Gait::Still, RelDir::None)); // the leader, in view
        for &m in movers { pc[0].push(moving_friend(&w, m, gait, RelDir::Rearward)); }
        s.integrate(&mut w, &pc, &[], STEP);
        advance(&mut w);
    }
    w.persons[0].belief.situation.friends_falling_back.p()
}

#[test]
fn ambiguity_rule_runner_versus_flight() {
    let runner = falling_back_after(ambiguity_world(6.0, 0.5), &[1], Gait::Walk, 8);
    let flight = falling_back_after(ambiguity_world(6.0, 0.5), &[1, 2, 3], Gait::Rush, 8);
    println!("falling back after 4 s: lone runner walking back {runner:.3}, three men rushing back {flight:.3}");
    assert!(runner < 0.15, "{runner}");
    assert!(flight > 0.8, "{flight}");
    // Green troops read flight into the same cue sooner (short exposure, before saturation).
    let green = falling_back_after(ambiguity_world(0.0, 0.1), &[1, 2, 3], Gait::Rush, 2);
    let vet = falling_back_after(ambiguity_world(24.0, 0.9), &[1, 2, 3], Gait::Rush, 2);
    let green_runner = falling_back_after(ambiguity_world(0.0, 0.1), &[1], Gait::Walk, 8);
    println!("after 1 s: green {green:.3}, veteran {vet:.3}; green, lone runner {green_runner:.3}");
    assert!(green > vet + 0.05, "{green} {vet}");
    assert!(green_runner > runner && green_runner < 0.2);
    // The same three men carrying the leader's order to withdraw read as benign.
    let mut w = ambiguity_world(0.0, 0.1);
    w.persons[0].belief.orders.push(Order { id: 9, issuer: PersonId(5), to: UnitId(0), task: Task::Withdraw { to: V2::new(0.0, 500.0) }, trigger: Trigger::Now, fire_at_will: true, issued_at: 0.0 });
    let ordered = falling_back_after(w, &[1, 2, 3], Gait::Rush, 8);
    assert!(ordered < 0.5 * flight, "{ordered}");
}

#[test]
fn friend_struck_at_bearing_raises_threat_there() {
    let b = 1.0; // north-east-ish, off the expected front (east)
    let run = |falls: bool| {
        let mut w = ambiguity_world(6.0, 0.5);
        let mut s = HumanSenses::new();
        let heard = Percept::HeardShot { bearing: b, bearing_err: 0.3, range_est_m: 400.0, class: None, key: None, foe: None };
        let mut pc = vec![vec![]; w.persons.len()];
        pc[0] = vec![moving_friend(&w, 1, Gait::Still, RelDir::None)];
        s.integrate(&mut w, &pc, &[], STEP);
        advance(&mut w);
        let mut f = moving_friend(&w, 1, Gait::Still, RelDir::None);
        if falls { if let Percept::SawFriend { down, .. } = &mut f { *down = true; } }
        pc[0] = vec![heard.clone(), f];
        s.integrate(&mut w, &pc, &[], STEP);
        w.persons[0].belief.situation.clone()
    };
    let (quiet, struck) = (run(false), run(true));
    println!("threat at b: shot heard {:.3}, and a friend struck {:.3}; elsewhere {:.3}", quiet.threat_at(b), struck.threat_at(b), struck.threat_at(-2.0));
    assert!(struck.threat_at(b) > quiet.threat_at(b) + 0.3);
    assert_eq!(struck.threat_at(-2.0), 0.0);
    assert!(struck.friends_down.p() > quiet.friends_down.p() + 0.1);
    assert!(struck.severity > quiet.severity);
    assert_eq!(struck.main_threat().unwrap().0, rb_core::belief::SituationEstimate::sector_bearing(rb_core::belief::SituationEstimate::sector(b)));
}

#[test]
fn leader_seen_down_and_succession() {
    let mut w = ambiguity_world(6.0, 0.5);
    let mut s = HumanSenses::new();
    let mut pc = vec![vec![]; w.persons.len()];
    pc[0] = vec![moving_friend(&w, 5, Gait::Still, RelDir::None)];
    s.integrate(&mut w, &pc, &[], STEP);
    assert_eq!(w.persons[0].belief.situation.leader, rb_core::belief::LeaderState::Active);
    assert_eq!(w.persons[0].belief.situation.leader_id, Some(PersonId(5)));
    let sev0 = w.persons[0].belief.situation.severity;
    advance(&mut w);
    if let Percept::SawFriend { down, .. } = &mut pc[0][0] { *down = true; }
    s.integrate(&mut w, &pc, &[], STEP);
    let st = &w.persons[0].belief.situation;
    assert!(matches!(st.leader, rb_core::belief::LeaderState::Down { .. }), "{:?}", st.leader);
    assert!(st.severity > sev0 + 0.2, "{} {}", st.severity, sev0);
    // After the hold time the next in succession (person 0 himself here: members [5, 0, ...]).
    for _ in 0..200 { advance(&mut w); s.integrate(&mut w, &pc, &[], STEP); }
    assert_eq!(w.persons[0].belief.situation.leader, rb_core::belief::LeaderState::Myself);
}

#[test]
fn tracer_seen_far_and_tells_where_fire_goes() {
    // A friendly MG (person 1) with tracer firing at an area 400 m east; observer 0 is 600 m
    // south-west of the gun, too far to see him firing, but the tracer line is seen.
    let mut w = blue_squad(&[(100.0, 100.0), (500.0, 600.0)], 0);
    w.persons[0].watch = None; // scanning all round: tracer seen to ~700 m
    w.catalogue.weapons.push(mg_type());
    w.persons[1].kit.weapon = Some(rb_core::person::WeaponState { ty: rb_core::data::WeaponTypeId(0), loaded: 50, spare: 0, stoppage: false, sight_m: None });
    w.persons[1].aim = Some(rb_core::person::Aim { at: rb_core::control::AimPoint::Area(V2::new(900.0, 600.0)), since: 0.0 });
    w.persons[1].last_shot_t = w.t + 0.5; // a 10-round burst
    let stim = vec![Stimulus::Shot { shooter: PersonId(1), from: w.persons[1].pos, class: WeaponClass::Gpmg, db_1m: 162.0 }];
    let mut seen = 0;
    for seed in 0..40 {
        w.seed = seed;
        let mut s = HumanSenses::new();
        let mut out = Vec::new();
        s.perceive(&w, &stim, STEP, &mut out);
        if let Some((from, toward)) = out[0].iter().find_map(|p| match p { Percept::SawFire { from: Some(f), toward, .. } => Some((*f, *toward)), _ => None }) {
            seen += 1;
            assert!(from.dist(w.persons[1].pos) < 100.0 && toward.dist(V2::new(900.0, 600.0)) < 1.0);
            // ... and it moves his threat picture toward where it goes (a friendly line).
            let gun = w.persons[1].pos;
            w.persons[0].belief.friends.push(rb_core::belief::FriendMark { who: PersonId(1), pos: gun, at: w.t, status: rb_core::belief::FriendStatus::Ok, aboard: false });
            s.integrate(&mut w, &out, &[], STEP);
            let st = &w.persons[0].belief.situation;
            assert!(st.threat_at((V2::new(900.0, 600.0) - w.persons[0].pos).angle()) > 0.2);
            w.persons[0].belief = Default::default();
        }
    }
    // P(at least one tracer in 10 rounds at 1 in 5) = 0.89.
    assert!((28..=40).contains(&seen), "{seen}");
}

fn mg_type() -> rb_core::data::WeaponType {
    use rb_core::data::{Grade, Param};
    let p = |v| Param::new(v, "", Grade::D, "test");
    rb_core::data::WeaponType {
        name: "MG", class: WeaponClass::Gpmg, bullet_kg: p(0.0128), muzzle_v: p(755.0), bc_g1: p(0.58), dispersion_mrad: p(0.6),
        capacity: 50, cyclic_rpm: p(1200.0), min_interval_s: p(0.3), reload_s: p(6.0), mass_kg: p(11.6), automatic: true, bipod: true,
        report_db: p(162.0), battle_zero_m: p(200.0), tracer_ratio: 0.2, stoppage_per_round: p(0.0), cartridge_kg: p(0.025), extra: Default::default(),
    }
}

#[test]
fn enemy_cues_and_assault_evidence() {
    // An enemy rushing at the observer from 120 m, tracked: assault evidence rises.
    let mut w = pair(5, 120.0, Posture::Standing);
    w.persons[1].vel = V2::new(-4.5, 0.0);
    w.persons[1].pace = Pace::Rush;
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    let mut seen = None;
    for _ in 0..40 {
        s.perceive(&w, &[], STEP, &mut out);
        s.integrate(&mut w, &out, &[], STEP);
        if let Some(c) = out[0].iter().find_map(|p| match p { Percept::Saw { cues, .. } => Some(*cues), _ => None }) { seen = Some(c); }
        step_world(&mut w);
        if w.persons[1].pos.x < 130.0 { break }
    }
    let c = seen.expect("seen");
    assert_eq!(c.motion, Some(rb_core::ports::MotionCue { gait: Gait::Rush, dir: RelDir::Toward }));
    let ea = w.persons[0].belief.situation.enemy_assaulting;
    assert!(ea.p() > 0.5, "{ea:?}");
    let _ = Evidence::default();
    let _ = Display::None;
}

/// Percept stream and situation of a short battle with movement, fire and tracer: identical
/// for the same seed.
fn cue_battle(seed: u64) -> String {
    let mut w = blue_squad(&[(100.0, 500.0), (120.0, 505.0), (130.0, 495.0), (140.0, 500.0), (110.0, 520.0)], 1);
    w.seed = seed;
    w.catalogue.weapons.push(mg_type());
    w.persons[4].kit.weapon = Some(rb_core::person::WeaponState { ty: rb_core::data::WeaponTypeId(0), loaded: 50, spare: 0, stoppage: false, sight_m: None });
    w.persons[4].aim = Some(rb_core::person::Aim { at: rb_core::control::AimPoint::Area(V2::new(800.0, 500.0)), since: 0.0 });
    for i in 1..4 { w.persons[i].vel = V2::new(3.0, 0.5 * i as f64 - 1.0); w.persons[i].pace = Pace::Rush; }
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    let mut log = String::new();
    for step in 0..40 {
        let mut stim = vec![];
        if step % 3 == 0 {
            w.persons[4].last_shot_t = w.t + 0.4;
            stim.push(Stimulus::Shot { shooter: PersonId(4), from: w.persons[4].pos, class: WeaponClass::Gpmg, db_1m: 162.0 });
            stim.push(Stimulus::NearMiss { shooter: PersonId(5), victim: PersonId(2), miss_m: 2.0, supersonic: true, from: w.persons[5].pos });
        }
        s.perceive(&w, &stim, STEP, &mut out);
        s.integrate(&mut w, &out, &[], STEP);
        log.push_str(&format!("{out:?}"));
        step_world(&mut w);
    }
    format!("{log}{:?}", w.persons.iter().map(|p| &p.belief.situation).collect::<Vec<_>>())
}

#[test]
fn cue_determinism() {
    let a = cue_battle(11);
    assert_eq!(a, cue_battle(11));
    assert!(a.contains("SawFire") && a.contains("Rush"));
}

/// Perceive and integrate separately timed, 40v40 hilly firefight (attackers advancing, MG-like
/// bursts from defenders, near misses). Run: cargo test -p rb-senses --release -- --ignored --nocapture bench
#[test]
#[ignore]
fn bench_perceive_integrate_40v40_firefight() {
    let mut ps = Vec::new();
    for i in 0..40u32 {
        let mut p = person(i, 0, 0, V2::new(100.0 + 20.0 * i as f64, 500.0), Posture::Standing);
        p.vel = V2::new(0.0, 1.4);
        p.watch = Some((std::f64::consts::FRAC_PI_2, 0.6));
        ps.push(p);
    }
    for i in 40..80u32 { let mut p = person(i, 1, 1, V2::new(100.0 + 20.0 * (i - 40) as f64, 800.0), Posture::Prone); p.watch = Some((-std::f64::consts::FRAC_PI_2, 0.6)); ps.push(p); }
    let mut w = world(7, ps, vec![unit(0, 0, (0..40).collect()), unit(1, 1, (40..80).collect())]);
    hilly(&mut w);
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    let steps = 400;
    let (mut tp, mut ti) = (0.0, 0.0);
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
        // a third of the attackers fire too (friend firing cues)
        for a in 0..13u32 { let i = ((step as u32 + a * 3) % 40) as usize; w.persons[i].last_shot_t = t; }
        let t0 = std::time::Instant::now();
        s.perceive(&w, &stim, STEP, &mut out);
        tp += t0.elapsed().as_secs_f64();
        let t1 = std::time::Instant::now();
        s.integrate(&mut w, &out, &[], STEP);
        ti += t1.elapsed().as_secs_f64();
        // keep everyone able to act (the bench measures cost, not attrition)
        for p in w.persons.iter_mut() { p.nerve = Default::default(); let v = p.vel; p.pos = p.pos + v * STEP; }
        advance(&mut w);
    }
    let n = out.iter().map(|v| v.len()).sum::<usize>();
    println!("40v40 hilly firefight, attackers advancing: perceive {:.1} us/call, integrate {:.1} us/call; percepts in last call {n}; LOS queries/call {:.0}", tp / steps as f64 * 1e6, ti / steps as f64 * 1e6, s.los_queries as f64 / steps as f64);
}

#[test]
fn smoke_hides_tracer_line() {
    let mut w = blue_squad(&[(100.0, 100.0), (500.0, 600.0)], 0);
    w.persons[0].watch = None;
    w.catalogue.weapons.push(mg_type());
    w.persons[1].kit.weapon = Some(rb_core::person::WeaponState { ty: rb_core::data::WeaponTypeId(0), loaded: 50, spare: 0, stoppage: false, sight_m: None });
    w.persons[1].aim = Some(rb_core::person::Aim { at: rb_core::control::AimPoint::Area(V2::new(900.0, 600.0)), since: 0.0 });
    w.persons[1].last_shot_t = w.t + 0.5;
    w.smoke.push(cloud(V2::new(110.0, 110.0), 8.0)); // the observer sits in a screen
    let stim = vec![Stimulus::Shot { shooter: PersonId(1), from: w.persons[1].pos, class: WeaponClass::Gpmg, db_1m: 162.0 }];
    for seed in 0..20 {
        w.seed = seed;
        let mut out = Vec::new();
        HumanSenses::new().perceive(&w, &stim, STEP, &mut out);
        assert!(!out[0].iter().any(|p| matches!(p, Percept::SawFire { .. })));
    }
}

/// A hand grenade from person 1 landing at `land` (thrown from 15 m east of observer 0, 1 s
/// in the air, bursting 2.5 s after it lands).
fn grenade_world(seed: u64, land: V2) -> World {
    let mut w = pair(seed, 15.0, Posture::Standing);
    w.persons[0].posture = Posture::Kneeling;
    use rb_core::data::{Param, Grade, ThrowableKind, ThrowableType, ThrowableTypeId};
    let p = |v: f64| Param::new(v, "", Grade::D, "test");
    w.catalogue.throwables.push(ThrowableType { name: "test", kind: ThrowableKind::Frag, mass_kg: p(0.6), throw_s: p(1.5), fuse_s: p(3.5), max_range_standing_m: p(33.0), max_range_prone_m: p(18.0), burst_db: p(165.0), danger_radius_m: p(15.0), land_db: p(70.0) });
    w.thrown.push(rb_core::world::Thrown { thrower: PersonId(1), ty: ThrowableTypeId(0), from: w.persons[1].pos, land, released_at: 0.0, lands_at: 1.0, bursts_at: 3.5, serial: 1 });
    w
}

/// Did observer 0 get a `Percept::Incoming` before the burst?
fn noticed(mut w: World) -> Option<V2> {
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    while w.t < 3.5 {
        s.perceive(&w, &[], STEP, &mut out);
        if let Some(at) = out[0].iter().find_map(|p| if let Percept::Incoming { at, .. } = p { Some(*at) } else { None }) { return Some(at) }
        advance(&mut w);
    }
    None
}

/// A grenade coming down 2 m from an alert man watching its way is seen in the air, seen
/// lying or heard landing in most cases, and placed within a few metres; one landing 40 m
/// off is no business of his.
#[test]
fn grenade_landing_close_is_seen_or_heard() {
    let me = V2::new(100.0, 500.0);
    let got: Vec<V2> = (0..40).filter_map(|seed| noticed(grenade_world(seed, me + V2::new(2.0, 0.0)))).collect();
    assert!(got.len() >= 28, "noticed in {} of 40", got.len());
    assert!(got.iter().all(|at| at.dist(me + V2::new(2.0, 0.0)) < 5.0), "{got:?}");
    assert!((0..20).all(|seed| noticed(grenade_world(seed, me + V2::new(0.0, 40.0))).is_none()));
}

/// Beyond a tall wall 3 m off, with his back to the throw, he does not see it, and on soft ground in a
/// loud firefight he does not hear it land either.
#[test]
fn grenade_behind_a_wall_in_the_din_goes_unnoticed() {
    let land = V2::new(103.0, 500.0);
    let n = (0..40).filter(|&seed| {
        let mut w = grenade_world(seed, land);
        w.persons[0].watch = Some((std::f64::consts::PI, 0.5));
        w.terrain.walls.push(Wall { a: V2::new(101.0, 495.0), b: V2::new(101.0, 505.0), height_m: 2.5, thickness_m: 0.5, material: Material::Stone });
        // an MG firing 20 m off, a burst every 0.1 s (masks the landing)
        for k in 0..60 { w.noise.recent.push(rb_core::world::Sound { pos: V2::new(80.0, 500.0), db_1m: 155.0, t: 0.5 + 0.02 * k as f64, source: None, kind: rb_core::world::SoundKind::Shot }); }
        noticed(w).is_some()
    }).count();
    assert!(n <= 4, "noticed in {n} of 40");
}

/// The parallel observer loop and belief step (`par`) give the same percepts, beliefs (with
/// their synthetic contact keys), nerve and events whatever the number of threads.
#[test]
fn threads_give_same_results() {
    let run = |threads: usize| crate::par::with_threads(threads, || {
        let mut ps = Vec::new();
        for i in 0..40u32 {
            let mut p = person(i, 0, 0, V2::new(100.0 + 20.0 * i as f64, 500.0), Posture::Standing);
            p.vel = V2::new(0.0, 1.4);
            p.watch = Some((std::f64::consts::FRAC_PI_2, 0.6));
            ps.push(p);
        }
        for i in 40..80u32 { let mut p = person(i, 1, 1, V2::new(100.0 + 20.0 * (i - 40) as f64, 800.0), Posture::Prone); p.watch = Some((-std::f64::consts::FRAC_PI_2, 0.6)); ps.push(p); }
        let mut w = world(7, ps, vec![unit(0, 0, (0..40).collect()), unit(1, 1, (40..80).collect())]);
        hilly(&mut w);
        let mut s = HumanSenses::new();
        let mut out = Vec::new();
        let mut trace = String::new();
        for step in 0..60 {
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
            trace += &format!("{out:?}");
            s.integrate(&mut w, &out, &[], STEP);
            for p in w.persons.iter_mut() { let v = p.vel; p.pos = p.pos + v * STEP; }
            advance(&mut w);
        }
        let synth = w.persons.iter().flat_map(|p| &p.belief.contacts).filter(|c| c.key.0 & crate::SYNTH_KEY_BASE != 0).count();
        (format!("{trace}{:?}{:?}", w.persons, w.log.events), synth)
    });
    let (a, synth) = run(1);
    assert!(synth > 0, "the test must make synthetic contacts");
    for th in [2, 3, 5] { assert!(run(th).0 == a, "{th} threads differ from 1"); }
}

/// Perception in a battle where everyone is within sight of everyone (Maida-like: two lines of
/// 600 men 150 m apart in close order). Run through the queue:
/// tools/rbq test --with ... -- -p rb-senses -- --ignored --nocapture bench_crowd
#[test]
#[ignore]
fn bench_crowd_perceive() {
    let mut ps = Vec::new();
    let mut units = Vec::new();
    for side in 0..2u8 {
        for u in 0..12u32 {
            let uid = side as u32 * 12 + u;
            let mut members = Vec::new();
            for m in 0..50u32 {
                let i = ps.len() as u32;
                let x = 100.0 + u as f64 * 45.0 + (m % 25) as f64 * 1.0;
                let y = 500.0 + side as f64 * 150.0 + (m / 25) as f64 * 1.0;
                let mut p = person(i, side, uid, V2::new(x, y), Posture::Standing);
                p.watch = Some((if side == 0 { std::f64::consts::FRAC_PI_2 } else { -std::f64::consts::FRAC_PI_2 }, 0.8));
                ps.push(p);
                members.push(i);
            }
            units.push(unit(uid, side, members));
        }
    }
    let mut w = world(3, ps, units);
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    let steps = 40;
    let mut tp = 0.0;
    for _ in 0..steps {
        let t0 = std::time::Instant::now();
        s.perceive(&w, &[], STEP, &mut out);
        tp += t0.elapsed().as_secs_f64();
        advance(&mut w);
    }
    let n = out.iter().map(|v| v.len()).sum::<usize>();
    assert_eq!(out.len(), 1200, "one result per observer");
    assert!(n > 0, "the visible crowd should generate percepts");
    println!("BENCH crowd 600v600 perceive: {:.2} ms/call; percepts in last call {n}", tp / steps as f64 * 1e3);
}

/// Graded nerve (docs/10): sustained close fire takes a trained man in the open past Shaken to
/// FallingBack, but not to Routed (nothing besides fire drives him: ROUT_ON 1); in quiet he
/// comes back to Steady within minutes.
#[test]
fn sustained_fire_falls_back_then_recovers() {
    let mut w = squad(60.0);
    let mut s = HumanSenses::new();
    let mut seen = vec![];
    for _ in 0..6000 {
        let mut pc = friend_percepts(&w);
        pc[0].push(Percept::NearMiss { miss_m: 2.0, from_bearing: None, supersonic: true });
        s.integrate(&mut w, &pc, &[], STEP);
        advance(&mut w);
        let st = w.persons[0].nerve.state;
        if !seen.contains(&st) { seen.push(st); }
        if st == NerveState::FallingBack { break }
    }
    assert!(seen.contains(&NerveState::FallingBack), "{seen:?}");
    assert!(!seen.contains(&NerveState::Broken), "{seen:?}");
    // he gets out of the fire (falling back): no suppression carried over
    w.persons[0].nerve.suppression = 0.0;
    let mut back = None;
    for i in 0..12000 {
        let pc = friend_percepts(&w);
        s.integrate(&mut w, &pc, &[], STEP);
        advance(&mut w);
        assert_ne!(w.persons[0].nerve.state, NerveState::Broken);
        if w.persons[0].nerve.state == NerveState::Steady { back = Some(i as f64 * STEP); break }
    }
    let back = back.expect("recovers in quiet");
    println!("fell back via {seen:?}; steady again after {back} s of quiet");
    assert!(back > 60.0 && back < 900.0, "{back}");
}

/// The overridable parameters have unique names, each its own static's name.
#[test]
fn tunable_names_are_unique() {
    let t = crate::params::tunables();
    for (i, a) in t.iter().enumerate() {
        assert!(!t[i + 1..].iter().any(|b| b.name == a.name), "{} twice", a.name);
        assert!(a.name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'));
    }
}

/// docs/23 §1 (the senses leak, docs/09 §5): a comrade behind a bank or wall out of earshot is
/// not perceived (no position, no fall); one heard (his footfalls, `HEAR_MOVE`, docs/37 §1, §8)
/// is perceived without cues; in sight he is seen. A still man behind the wall makes no sound and
/// his fall is not heard (a fall is not a sound source yet, docs/37 §8.1).
#[test]
fn comrades_are_perceived_by_sight_or_hearing_only() {
    let mut w = blue_squad(&[(100.0, 500.0), (140.0, 500.0), (112.0, 500.0)], 0);
    // The near man walks along the wall: his footfalls are heard at 12 m.
    w.persons[2].vel = V2::new(0.0, 1.4);
    w.persons[2].pace = Pace::Walk;
    w.terrain.walls.push(Wall { a: V2::new(106.0, 400.0), b: V2::new(106.0, 600.0), height_m: 3.0, thickness_m: 0.5, material: Material::Brick });
    let mut s = HumanSenses::new();
    let mut out = Vec::new();
    for _ in 0..4 { s.perceive(&w, &[], STEP, &mut out); advance(&mut w); }
    assert!(friend_cues(&out, 0, 1).is_none(), "40 m behind a wall: neither seen nor heard");
    let c = friend_cues(&out, 0, 2).expect("12 m behind the wall: heard");
    assert_eq!(c, PersonCues::default(), "heard only: no cues");
    // He falls behind the wall: the far one's fall is not known, the near one's is.
    w.persons[1].body.dead = true; w.persons[2].body.dead = true;
    w.persons[2].vel = V2::new(0.0, 0.0);
    for _ in 0..4 { s.perceive(&w, &[], STEP, &mut out); advance(&mut w); }
    assert!(!out[0].iter().any(|p| matches!(p, Percept::SawFriend { who: PersonId(1), .. })));
    // The flat law (`HEAR_MOVE` off: FRIEND_HEAR_M) hears his fall; the physics does not.
    let fall = out[0].iter().any(|p| matches!(p, Percept::SawFriend { who: PersonId(2), down: true, .. }));
    assert_eq!(fall, crate::params::HEAR_MOVE.v() == 0.0, "a fall behind the wall");
    // Wall gone: the far man is seen.
    w.persons[1].body.dead = false;
    w.terrain.walls.clear();
    advance(&mut w);
    for _ in 0..6 { s.perceive(&w, &[], STEP, &mut out); advance(&mut w); }
    assert!(friend_cues(&out, 0, 1).is_some(), "in sight: seen");
}

/// Seeing a man through smoke (k::SMOKE_MAN_CONTRAST): a cloud that leaves a man near at hand in
/// view hides a small, distant one (Koschmieder contrast against Blackwell's thresholds).
#[test]
fn smoke_hides_a_distant_man_before_a_near_one() {
    use crate::smoke_contrast_seen as seen;
    // near: anything short of the opaque criterion
    assert!(seen(Posture::Prone, 50.0, 0.06));
    assert!(seen(Posture::Standing, 100.0, 0.06));
    // a prone man 650 m off: lost through T 0.15, seen through T 0.3
    assert!(!seen(Posture::Prone, 650.0, 0.15));
    assert!(seen(Posture::Prone, 650.0, 0.3));
    // a standing man 650 m off is larger: still seen through T 0.15
    assert!(seen(Posture::Standing, 650.0, 0.15));
    // clear air: always
    assert!(seen(Posture::Prone, 1200.0, 1.0));
}

/// Sun glare (`sun_factor`, k::SUN_GLARE_EYE): looking straight at a sun 5° up loses ~55 % of
/// detection, nothing with the sun high or set; a low sun behind the observer helps a little.
#[test]
fn sun_factor_shape() {
    use rb_core::V3;
    let el = |deg: f64, az: V2| { let e = deg.to_radians(); V3::new(az.x * e.cos(), az.y * e.cos(), e.sin()) };
    let g = crate::params::SUN_GLARE_EYE.v();
    let into = crate::sun_factor(el(5.0, V2::new(0.0, 1.0)), V2::new(0.0, 1.0), g);
    assert!((into - (1.0 - g * 0.778)).abs() < 0.01, "{into}");
    assert!(crate::sun_factor(el(60.0, V2::new(0.0, 1.0)), V2::new(0.0, 1.0), g) > 0.999);
    assert_eq!(crate::sun_factor(el(-3.0, V2::new(0.0, 1.0)), V2::new(0.0, 1.0), g), 1.0);
    let side = crate::sun_factor(el(5.0, V2::new(1.0, 0.0)), V2::new(0.0, 1.0), g);
    assert!((side - 1.0).abs() < 1e-9, "{side}");
    let behind = crate::sun_factor(el(5.0, V2::new(0.0, -1.0)), V2::new(0.0, 1.0), g);
    assert!(behind > 1.1 && behind < 1.0 + crate::params::SUN_FRONT_LIT.v() + 1e-9, "{behind}");
    let periscope = crate::sun_factor(el(5.0, V2::new(0.0, 1.0)), V2::new(0.0, 1.0), crate::params::SUN_GLARE_BUTTONED.v());
    assert!(periscope > into && periscope < 1.0);
}

/// A walking man at 300 m east of the observer, a low evening sun (Golan, 9 October 1973,
/// 16:30, ~8° up) turned on the map to stand east (into the observer's eyes) or west (behind
/// him): found later into the sun, a little sooner with it behind; no sun is as before.
/// Common random numbers per pair: each seed's time is monotone in the hazard.
#[test]
fn low_sun_glare_delays_detection() {
    let base = rb_core::sun::Sun::new(33.16, 35.79, 1973, 10, 9, 16.5, 2.0, 0.0);
    let az = base.at(0.0).az_deg;
    let el = base.at(0.0).el_deg;
    assert!(el > 3.0 && el < 12.0, "{el}");
    let run = |sun: Option<rb_core::sun::Sun>| median((0..200).map(|seed| {
        let mut w = pair(seed, 300.0, Posture::Standing);
        w.persons[1].vel = V2::new(0.0, 1.4);
        w.persons[1].pace = Pace::Walk;
        w.light.sun = sun;
        detect_time(w, 120.0, |_| {})
    }).collect());
    let none = run(None);
    let into = run(Some(rb_core::sun::Sun { north_deg: 90.0 - az, ..base }));
    let behind = run(Some(rb_core::sun::Sun { north_deg: 270.0 - az, ..base }));
    println!("median detection: no sun {none} s, into the sun {into} s, sun behind {behind} s");
    assert!(into >= 1.4 * none, "{into} vs {none}");
    assert!(behind <= none, "{behind} vs {none}");
}

/// NIGHT_EDGE_POSTURE (docs/37 §11.3): the night edge of a prone man is the standing man's x
/// sqrt(0.15 / 0.75) (Johnson: the range of a task scales with the critical dimension); by day
/// and for a standing man nothing changes.
#[test]
fn the_night_edge_scales_with_the_man_shown() {
    let moon = crate::params::LIGHT_MOON.v();
    let edge = crate::params::MAX_VISUAL_RANGE.v() * moon; // 150 m
    let lim = |p: Posture, r: f64, l: f64| crate::lit_ranges_edge(r, l, p).2;
    let prone = edge * (0.15f64 / 0.75).sqrt();
    assert!((prone - 67.08).abs() < 0.1, "{prone}");
    assert_eq!(lim(Posture::Prone, prone * 0.98, moon), 1.0);
    assert_eq!(lim(Posture::Prone, prone * 1.02, moon), 0.0, "a prone man beyond {prone:.0} m under the moon");
    assert_eq!(lim(Posture::Standing, edge * 0.98, moon), 1.0);
    assert_eq!(lim(Posture::Standing, edge * 1.02, moon), 0.0);
    assert_eq!(lim(Posture::Prone, 900.0, 1.0), 1.0, "by day no edge");
}

#[test]
fn no_visible_strike_is_shortened_by_the_smoke_cutoff() {
    let opaque = -crate::params::SMOKE_OPAQUE.v().ln();
    for clear in [0.01, 2.0, 120.0, 300.0] {
        for part in [0.0, 0.001, 0.2, 0.4, 0.8, 0.999999999999, 1.0] {
            let distance = clear * part;
            let stop = HumanSenses::strike_depth_limit(opaque, clear, distance);
            assert!(stop >= 0.0 && stop <= opaque);
            if stop < opaque {
                assert!(distance * distance > (clear * (-stop).exp()).powi(2));
            }
        }
    }
}
