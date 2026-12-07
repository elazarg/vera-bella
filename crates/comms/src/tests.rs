use super::fixtures::*;
use super::*;
use rb_core::body::Consciousness;
use rb_core::c2::{Message, Report};
use rb_core::org::Formation;
use rb_core::person::Pace;
use rb_core::terrain::{Material, Wall};
use rb_core::MsgId;

const N: u64 = 400;

/// Emit, advance time to the end of the transmission, step once.
fn run(c: &mut FieldComms, w: &mut World, m: Message) -> Vec<Delivery> {
    let end = m.emitted_at + expected_duration(&m.content, m.channel);
    c.emit(w, m);
    w.t = end;
    c.step(w, 0.1)
}

fn shout() -> Channel { Channel::Voice { shout: true } }

/// Fraction of N trials in which listener 1 gets the message with quality accepted by `ok`.
fn frac(d: f64, channel: Channel, content: Content, noisy: bool, setup: impl Fn(&mut World), ok: impl Fn(Reception) -> bool) -> f64 {
    let mut hits = 0;
    for id in 0..N {
        let mut w = pair(d, 7);
        setup(&mut w);
        let mut c = FieldComms::new();
        let m = msg(&w, id, 0, channel, Addressee::Person(PersonId(1)), content.clone());
        if noisy { firefight(&mut w, LISTENER, expected_duration(&content, channel)); }
        let out = run(&mut c, &mut w, m);
        if out.iter().any(|d| d.receiver == PersonId(1) && ok(d.received.quality)) { hits += 1; }
    }
    hits as f64 / N as f64
}

fn clear(q: Reception) -> bool { q == Reception::Clear }
fn any(_: Reception) -> bool { true }
fn get_down() -> Content { Content::Command(Command::GetDown) }

#[test]
fn shout_reach_quiet_countryside() {
    let near = frac(50.0, shout(), get_down(), false, |_| {}, clear);
    let far = frac(150.0, shout(), get_down(), false, |_| {}, clear);
    assert!(near > 0.9, "50 m quiet: {near}");
    assert!(far < 0.4, "150 m quiet: {far}");
    let reach = voice_reach_m(VOICE_SHOUT_DB_1M.v(), 40.0, VOICE_MARGIN_RELIABLE_DB.v());
    assert!((50.0..=100.0).contains(&reach), "reliable shout reach in quiet {reach}");
    // Normal speech carries only a few metres reliably.
    let normal = voice_reach_m(VOICE_NORMAL_DB_1M.v(), 40.0, VOICE_MARGIN_RELIABLE_DB.v());
    assert!(normal < 10.0, "normal speech reach {normal}");
}

#[test]
fn shout_reach_in_firefight() {
    let mut w = pair(10.0, 1);
    firefight(&mut w, LISTENER, 1.0);
    let noise = speech_masking_db(&w.noise, LISTENER, 1.0);
    let reach = voice_reach_m(VOICE_SHOUT_DB_1M.v(), noise, VOICE_MARGIN_RELIABLE_DB.v());
    assert!((10.0..=25.0).contains(&reach), "reliable shout reach in firefight {reach} (masking {noise:.1} dB)");
    let near = frac(10.0, shout(), get_down(), true, |_| {}, clear);
    let mid = frac(30.0, shout(), get_down(), true, |_| {}, clear);
    let far = frac(60.0, shout(), get_down(), true, |_| {}, |q| q != Reception::Garbled);
    assert!(near > 0.75, "10 m firefight: {near}");
    assert!(mid < 0.2, "30 m firefight: {mid}");
    assert!(far < 0.05, "60 m firefight: {far}");
}

#[test]
fn whistle_carries_much_farther() {
    let code = Content::Code(3);
    let quiet = frac(800.0, Channel::Whistle, code.clone(), false, |_| {}, any);
    let shout_800 = frac(800.0, shout(), get_down(), false, |_| {}, any);
    assert!(quiet > 0.9, "whistle 800 m quiet: {quiet}");
    assert!(shout_800 < 0.01, "shout 800 m quiet: {shout_800}");
    let noisy = frac(100.0, Channel::Whistle, code.clone(), true, |_| {}, any);
    assert!(noisy > 0.9, "whistle 100 m firefight: {noisy}");
}

#[test]
fn whistle_garbles_to_neighbouring_count() {
    // Near the detection limit in a firefight: some miscounts, always by one blast.
    let mut garbled = 0;
    for id in 0..N {
        let mut w = pair(270.0, 3);
        let mut c = FieldComms::new();
        let m = msg(&w, id, 0, Channel::Whistle, Addressee::Person(PersonId(1)), Content::Code(3));
        firefight(&mut w, LISTENER, 1.5);
        for d in run(&mut c, &mut w, m) {
            match (d.received.quality, &d.received.understood) {
                (Reception::Clear, Content::Code(3)) => {}
                (Reception::Garbled, Content::Code(n)) => { assert!(*n == 2 || *n == 4); garbled += 1; }
                other => panic!("unexpected {other:?}"),
            }
        }
    }
    assert!(garbled > 0);
}

#[test]
fn hand_signal_needs_line_of_sight() {
    let wall = |w: &mut World| {
        w.terrain.walls.push(Wall { a: LISTENER - V2::new(20.0, 10.0), b: LISTENER - V2::new(20.0, -10.0), height_m: 2.5, thickness_m: 0.5, material: Material::Stone });
    };
    let open = frac(40.0, Channel::HandSignal, get_down(), false, |_| {}, any);
    let blocked = frac(40.0, Channel::HandSignal, get_down(), false, wall, any);
    assert!(open > 0.8, "open {open}");
    assert_eq!(blocked, 0.0);
    let too_far = frac(200.0, Channel::HandSignal, get_down(), false, |_| {}, any);
    assert_eq!(too_far, 0.0);
}

#[test]
fn hand_signal_mostly_fails_when_looking_away() {
    // Listener watches the east sector (sender is west).
    let away = |w: &mut World| { let p = w.person_mut(PersonId(1)); p.facing = 0.0; p.watch = Some((0.0, 0.6)); };
    let p_away = frac(40.0, Channel::HandSignal, get_down(), false, away, any);
    assert!(p_away < 0.2, "looking away {p_away}");
    // Watching toward the sender works even with the body turned away.
    let watching = |w: &mut World| { let p = w.person_mut(PersonId(1)); p.facing = 0.0; p.watch = Some((std::f64::consts::PI, 0.5)); };
    assert!(frac(40.0, Channel::HandSignal, get_down(), false, watching, any) > 0.8);
    // Suppressed receivers rarely see signals.
    let pinned = |w: &mut World| w.person_mut(PersonId(1)).nerve.suppression = 2.0;
    assert!(frac(40.0, Channel::HandSignal, get_down(), false, pinned, any) < 0.25);
    // Non-command content is garbled.
    let rep = Content::Report(Report::InPosition);
    assert!(frac(40.0, Channel::HandSignal, rep, false, |_| {}, |q| q == Reception::Garbled) > 0.8);
}

#[test]
fn unit_addressee_reaches_child_units_only_own_tree() {
    // Unit 0 (platoon HQ: 0, 1) has children 1 (2, 3) and 2 (4); unit 2 has child 3 (5).
    // Unit 4 is the enemy (6) standing close by.
    let at = |k: f64| LISTENER + V2::new(k, 0.0);
    let ps = vec![
        person(0, 0, 0, at(0.0), 0.0), person(1, 0, 0, at(3.0), 0.0),
        person(2, 0, 1, at(6.0), 0.0), person(3, 0, 1, at(9.0), 0.0),
        person(4, 0, 2, at(-5.0), 0.0), person(5, 0, 3, at(-8.0), 0.0),
        person(6, 1, 4, at(12.0), 0.0),
    ];
    let us = vec![
        unit(0, 0, None, &[1, 2], &[0, 1]), unit(1, 0, Some(0), &[], &[2, 3]),
        unit(2, 0, Some(0), &[3], &[4]), unit(3, 0, Some(2), &[], &[5]), unit(4, 1, None, &[], &[6]),
    ];
    let mut w = world(ps, us, 11);
    let mut c = FieldComms::new();
    let m = msg(&w, 1, 0, shout(), Addressee::Unit(UnitId(0)), get_down());
    let mut got: Vec<u32> = run(&mut c, &mut w, m).iter().map(|d| d.receiver.0).collect();
    got.sort();
    assert_eq!(got, vec![1, 2, 3, 4, 5]);
    // Broadcast: the enemy hears it too.
    let m = msg(&w, 2, 0, shout(), Addressee::All, get_down());
    let got: Vec<u32> = run(&mut c, &mut w, m).iter().map(|d| d.receiver.0).collect();
    assert!(got.contains(&6));
}

#[test]
fn deterministic_and_order_independent() {
    let build = || {
        let ps = (0..6).map(|i| person(i, 0, 0, LISTENER + V2::new(i as f64 * 25.0, 0.0), std::f64::consts::PI)).collect();
        world(ps, vec![unit(0, 0, None, &[], &[0, 1, 2, 3, 4, 5])], 99)
    };
    let order = Content::Order(Order {
        id: 1, issuer: PersonId(0), to: UnitId(0), task: Task::Move { to: V2::new(10.0, 10.0), formation: Formation::Line, pace: Pace::Quick },
        trigger: Trigger::OnCode(2), fire_at_will: true, issued_at: 0.0,
    });
    let msgs = |w: &World| vec![
        msg(w, 10, 0, shout(), Addressee::Unit(UnitId(0)), order.clone()),
        msg(w, 11, 5, shout(), Addressee::Unit(UnitId(0)), get_down()),
        msg(w, 12, 2, Channel::HandSignal, Addressee::All, Content::Command(Command::Advance)),
    ];
    let go = |rev: bool| {
        let mut w = build();
        let mut c = FieldComms::new();
        let mut ms = msgs(&w);
        if rev { ms.reverse(); }
        for m in ms { c.emit(&w, m); }
        w.t = 20.0;
        let mut out: Vec<_> = c.step(&mut w, 0.1).into_iter()
            .map(|d| (d.received.msg.id, d.receiver, d.received.quality, format!("{:?}", d.received.understood))).collect();
        out.sort_by_key(|x| (x.0, x.1));
        out
    };
    let a = go(false);
    assert_eq!(a, go(false));
    assert_eq!(a, go(true));
    assert!(!a.is_empty());
}

#[test]
fn degraded_orders_stay_orders() {
    let order = Order {
        id: 1, issuer: PersonId(0), to: UnitId(0), task: Task::Defend { pos: V2::new(5.0, 5.0), facing: 0.0 },
        trigger: Trigger::OnCode(1), fire_at_will: true, issued_at: 0.0,
    };
    let (mut partial, mut garbled) = (0, 0);
    for id in 0..N {
        let mut w = pair(130.0, 5);
        let mut c = FieldComms::new();
        let m = msg(&w, id, 0, shout(), Addressee::Person(PersonId(1)), Content::Order(order.clone()));
        for d in run(&mut c, &mut w, m) {
            let Content::Order(o) = &d.received.understood else { panic!("not an order") };
            match d.received.quality {
                Reception::Clear => assert_eq!(o, &order),
                Reception::Partial => { partial += 1; assert!(matches!(o.task, Task::Defend { .. })); assert_ne!(o, &order); }
                Reception::Garbled => { garbled += 1; assert!(matches!(o.task, Task::SupportByFire { .. })); }
            }
        }
    }
    assert!(partial > 0 && garbled > 0, "partial {partial} garbled {garbled}");
}

#[test]
fn events_sound_timing_and_incapacitated_receivers() {
    let mut w = pair(10.0, 1);
    let mut c = FieldComms::new();
    let m = msg(&w, 5, 0, shout(), Addressee::Person(PersonId(1)), Content::Report(Report::Contact { at: V2::ZERO, count: 2, side: None, observed_at: 0.0 }));
    let dur = expected_duration(&m.content, m.channel);
    assert!((dur - 6.0).abs() < 1e-9);
    c.emit(&w, m);
    w.t = 1.0;
    assert!(c.step(&mut w, 0.1).is_empty());
    assert_eq!(c.in_flight(), 1);
    assert!(matches!(&w.log.events[0], Event::MsgSent { summary, .. } if summary == "Voice shout → Person(1): Report Contact"));
    assert!(w.noise.recent.iter().any(|s| s.kind == SoundKind::Voice && s.db_1m == 88.0));
    w.t = 6.0;
    assert_eq!(c.step(&mut w, 0.1).len(), 1);
    assert!(matches!(w.log.events.last(), Some(Event::MsgReceived { id: MsgId(5), .. })));

    // Unconscious receiver: lost.
    w.person_mut(PersonId(1)).body.consciousness = Consciousness::Unconscious;
    let m = msg(&w, 6, 0, shout(), Addressee::Person(PersonId(1)), get_down());
    assert!(run(&mut c, &mut w, m).is_empty());
    assert!(matches!(w.log.events.last(), Some(Event::MsgLost { receiver: Some(PersonId(1)), why: "receiver incapacitated", .. })));

    // Runner messages are ignored.
    let m = msg(&w, 7, 0, Channel::Runner { messenger: PersonId(1) }, Addressee::Person(PersonId(1)), get_down());
    c.emit(&w, m);
    assert_eq!(c.in_flight(), 0);

    // Durations.
    assert!((expected_duration(&Content::Code(3), Channel::Whistle) - 1.5).abs() < 1e-9);
    assert!((expected_duration(&get_down(), Channel::HandSignal) - 1.5).abs() < 1e-9);
    assert!((expected_duration(&get_down(), Channel::Voice { shout: false }) - 0.8).abs() < 1e-9);
}
