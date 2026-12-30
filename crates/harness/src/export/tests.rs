//! The replay tells the player what the simulation decided (review at f064a4f, finding 1):
//! the sampled unit leader is the kernel's acting leader, and a receipt of a reply carries its
//! kind as the receiver understood it, not as it was sent.
use super::{replay::replay_run, trace::trace_json};
use crate::opts::{experiment, parse, scenario};
use rb_core::c2::{Addressee, Channel, Content, Message, Report};
use rb_core::events::Event;
use rb_core::{MsgId, PersonId, V2};

fn args(a: &[&str]) -> Vec<String> { a.iter().map(|s| s.to_string()).collect() }

fn platform_drill() -> rb_sim::Sim {
    let (o, _) = parse(&args(&["--scenario", "drill-atgun-column", "--seed", "1"]));
    let sc = &scenario(&o);
    let mut sim = experiment(&o, sc, 1).sim(&(sc.terrain)(), true);
    sim.policy.enabled = false;
    sim.rates.enabled = false; // every controller decides at 0.0, 0.5, ...
    sim
}

#[test]
fn attention_rows_keep_the_listener_and_the_original_clock_across_a_cut() {
    use rb_core::belief::{AttendedMessage, AttendedSound, AttentionKind as K, Focus};
    let (o, _) = parse(&args(&["--scenario", "drill-squad-us", "--seed", "1", "--variant", "shared_attention"]));
    let sc = &scenario(&o);
    let mut sim = experiment(&o, sc, 1).sim(&(sc.terrain)(), true);
    let w = &mut sim.w;
    let mut record = super::belief::Beliefs::new(w, 0.0);
    let write = |r: &super::belief::Beliefs| {
        let mut s=String::new();
        r.write(&mut s);
        s
    };
    record.attention(w);
    assert!(!write(&record).contains("\"attn\""));
    w.t = 4.6;
    let a = w.persons[0].belief.attention.as_mut().unwrap();
    a.focus = Some(Focus { since:4.5, until:5.25, kind:K::Sound(AttendedSound::Gunfire), sector:Some(4) });
    record.attention(w);
    let held = record.held();
    w.t = 5.1;
    record.attention(w);
    assert_eq!(record.held(),held);
    w.t = 6.1;
    let a = w.persons[1].belief.attention.as_mut().unwrap();
    a.focus = Some(Focus { since:5.0, until:6.25, kind:K::Message(AttendedMessage::Contact), sector:None });
    a.unplaced = Some((5.5,K::Message(AttendedMessage::Contact)));
    record.attention(w);
    assert!(record.held()>held);
    let both=write(&record);
    assert!(both.contains(r#""attn":[4.6,0,4.5,5.25,12,4,-1.0,0,6.1,1,5.0,6.25,8,-1,5.5,8]"#));
    record.restart();
    assert_eq!(write(&record),both);
    w.t=7.1;
    w.persons[0].belief.attention=Some(Box::default());
    record.attention(w);
    assert!(write(&record).contains(",7.1,0,-1.0,-1.00,0,-1,-1.0,0]"));
    record.restart();
    assert!(write(&record).contains(r#""attn":[6.1,1,5.0,6.25,8,-1,5.5,8]"#));
}

#[test]
fn cued_orders_appear_once_per_holder_before_the_crew_acts() {
    use rb_core::arrival::{Cue, CuedOrder, CueState};
    use rb_core::c2::{Order, Task, Trigger};
    use rb_core::platform::SlotRole;
    let mut sim = platform_drill();
    let tank = sim.w.platforms.iter().find(|p| p.gun.is_none()).unwrap();
    let ty = sim.w.catalogue.platform(tank.ty);
    let commander = tank.crew_in(ty, SlotRole::Commander).unwrap();
    let gunner = tank.crew_in(ty, SlotRole::Gunner).unwrap();
    let initial = sim.w.person(commander).belief.orders[0].id;
    let order = Order { id: 90123, issuer: commander, to: tank.unit.unwrap(), task: Task::Withdraw { to: V2::new(570.0, 800.0) },
        trigger: Trigger::Now, fire_at_will: true, issued_at: 0.0 };
    let task = order.task.describe();
    let cue = sim.w.arrivals.cues.len();
    sim.w.arrivals.cues.push(CueState { label: "private condition".into(), when: vec![Cue::After(0.15)], met_at: None, seen: vec![] });
    sim.w.arrivals.orders.push(CuedOrder { cue, order, holders: vec![commander, gunner], given_at: None });

    for _ in 0..2 { sim.step(); }
    let (_, _, before) = trace_json(&sim.w, &[]);
    assert!(!before.contains("90123") && !before.contains(&task));
    assert_eq!(sim.controllers[commander.0 as usize].active_order(), Some(initial));
    sim.step(); // issued at 0.2, between decisions
    let (msgs, _, issued) = trace_json(&sim.w, &[]);
    assert!(!msgs.contains("90123") && !issued.contains("private condition"));
    for who in [commander, gunner] {
        assert!(issued.contains(&format!("[0.20,\"adopt\",{},-1,90123,\"{task}\"]", who.0)));
    }
    assert_eq!(sim.controllers[commander.0 as usize].active_order(), Some(initial));
    for _ in 0..4 { sim.step(); }
    let (_, _, tr) = trace_json(&sim.w, &[]);
    assert_eq!(tr.matches(&task).count(), 2);
    assert!(tr.contains(&format!("[0.50,\"active\",{},-1,90123,\"\"]", commander.0)));
    assert_eq!(sim.controllers[gunner.0 as usize].active_order(), None, "the gunner holds the order but does not command");
}

#[test]
fn gun_order_is_active_only_when_in_force_and_leading_at_the_post() {
    use rb_core::c2::Trigger;
    let mut sim = platform_drill();
    let gun = sim.w.platforms.iter().find(|p| p.gun.is_some()).unwrap().id;
    // Start as infantry. Assign the detachment to its gun with a replacement order pending.
    let unit = sim.w.platform_mut(gun).unit.take().unwrap();
    let leader = sim.acting_leader(unit).unwrap();
    let server = *sim.w.unit(unit).members.iter().find(|&&m| m != leader).unwrap();
    let initial = sim.w.person(leader).belief.orders[0].id;
    sim.step();
    assert_eq!(sim.controllers[leader.0 as usize].active_order(), Some(initial));
    sim.w.platform_mut(gun).unit = Some(unit);
    let order = &mut sim.w.person_mut(leader).belief.orders[0];
    order.id = 90124;
    order.trigger = Trigger::AtTime(0.9);
    let id = order.id;
    for _ in 0..5 { sim.step(); }
    assert_eq!(sim.controllers[leader.0 as usize].active_order(), None, "the old infantry order must not survive in the trace");
    for _ in 0..5 { sim.step(); }
    assert_eq!(sim.controllers[leader.0 as usize].active_order(), Some(id));
    assert_eq!(sim.controllers[server.0 as usize].active_order(), None);
    sim.w.person_mut(leader).pos.x += 10.0;
    for _ in 0..5 { sim.step(); }
    let (_, _, tr) = trace_json(&sim.w, &[]);
    assert!(tr.contains(&format!("[1.00,\"active\",{},-1,{id},\"\"]", leader.0)));
    assert!(tr.contains(&format!("[1.50,\"active\",{},-1,-1,\"\"]", leader.0)));
}

/// The `L` records of `frames2`: (sample time, unit, person).
fn leader_records(json: &str) -> Vec<(f64, usize, i64)> {
    let f2 = &json[json.find("\"frames2\":[").expect("frames2")..json.find("],\"events\":[").expect("events")];
    let mut out = vec![];
    for fr in f2.split("{\"t\":").skip(1) {
        let t: f64 = fr[..fr.find(',').unwrap()].parse().unwrap();
        if let Some(k) = fr.find("\"L\":[") {
            let l = &fr[k + 5..];
            let v: Vec<i64> = l[..l.find(']').unwrap()].split(',').map(|x| x.parse().unwrap()).collect();
            for c in v.chunks(2) { out.push((t, c[0] as usize, c[1])); }
        }
    }
    out
}

#[test]
fn sampled_leader_follows_succession() {
    let (o, _) = parse(&args(&["--scenario", "drill-squad-us", "--seed", "3", "--limit", "90", "--umpire-kill", "SquadLeader@20"]));
    let (json, sim, _) = replay_run(&o);
    let recs = leader_records(&json);
    let sample = 1.0 / o.hz as f64 + 1e-6;
    let succ: Vec<(f64, usize, i64)> = sim.w.log.events.iter().filter_map(|e| match e { Event::Succession { t, unit, new_leader } => Some((*t, unit.0 as usize, new_leader.0 as i64)), _ => None }).collect();
    assert!(!succ.is_empty(), "the umpire's kill leads to a succession");
    // Each succession the kernel logs shows in the next sample ...
    for &(t, u, p) in &succ {
        assert!(recs.iter().any(|&(tr, ur, pr)| ur == u && pr == p && tr >= t - 1e-6 && tr - t < sample), "succession of unit {u} to {p} at {t} s missing from the replay: {recs:?}");
    }
    // ... and the replay names no other leader after the first sample.
    let t0 = recs.first().map_or(0.0, |r| r.0);
    for &(tr, ur, pr) in recs.iter().filter(|r| r.0 > t0) {
        assert!(pr < 0 || succ.iter().any(|&(t, u, p)| u == ur && p == pr && tr >= t - 1e-6 && tr - t < sample), "replay leader {pr} of unit {ur} at {tr} s with no succession");
    }
    // The leader at the end is the kernel's.
    for u in 0..sim.w.units.len() {
        let last = recs.iter().filter(|r| r.1 == u).last().map(|r| r.2);
        assert_eq!(last, Some(sim.acting_leader(rb_core::UnitId(u as u32)).map_or(-1, |p| p.0 as i64)), "unit {u}");
    }
}

#[test]
fn clear_and_garbled_receipts_of_one_reply_differ() {
    let (o, _) = parse(&args(&["--scenario", "drill-squad-us", "--seed", "1"]));
    let sc = &scenario(&o);
    let mut sim = experiment(&o, sc, 1).sim(&(sc.terrain)(), true);
    let (a, b) = (PersonId(0), PersonId(1));
    assert_eq!(sim.w.person(a).side, sim.w.person(b).side);
    sim.w.log.events.clear();
    let origin = sim.w.person(a).pos;
    let mut id = 1000;
    // The same reply (an acknowledgement of message 13), shouted at increasing range until one
    // receipt is clear and one garbled.
    'outer: for d in [5.0, 60.0, 90.0, 120.0, 150.0, 200.0, 300.0] {
        sim.w.person_mut(b).pos = origin + V2::new(d, 0.0);
        for _ in 0..40 {
            let content = Content::Report(Report::Ack(MsgId(13)));
            let s = sim.w.person(a);
            let m = Message { id: MsgId(id), sequence: id, sender: a, sender_side: s.side, channel: Channel::Voice { shout: true }, to: Addressee::Person(b), content, emitted_at: sim.w.t, origin, duration_s: 0.0 };
            id += 1;
            sim.models.comms.emit(&sim.w, m);
            sim.w.t += 10.0;
            let _ = sim.models.comms.step(&mut sim.w, 0.1);
            let got = |q| sim.w.log.events.iter().any(|e| matches!(e, Event::MsgReceived { receiver, quality, .. } if *receiver == b && *quality == q));
            if got(rb_core::c2::Reception::Clear) && got(rb_core::c2::Reception::Garbled) { break 'outer }
        }
    }
    let (_, _, tr) = trace_json(&sim.w, &[]);
    let rows: Vec<&str> = tr.split("],").filter(|r| r.contains(&format!("\"recv\",{},", b.0))).collect();
    let row = |q: u8| rows.iter().find(|r| r.split(',').nth(4) == Some(&q.to_string())).unwrap_or_else(|| panic!("no receipt of quality {q}: {tr}"));
    assert!(row(0).ends_with(",\"ack\"") || row(0).ends_with(",\"ack\"]"), "clear receipt heard as an acknowledgement: {}", row(0));
    assert!(row(2).ends_with(",\"sayagain\"") || row(2).ends_with(",\"sayagain\"]"), "garbled receipt heard as a request to repeat: {}", row(2));
}

/// The track sample times (`frames2[].t`) of a replay.
fn sample_times(json: &str) -> Vec<f64> {
    let f2 = &json[json.find("\"frames2\":[").expect("frames2")..json.find("],\"events\":[").expect("events")];
    f2.split("{\"t\":").skip(1).map(|fr| fr[..fr.find(',').unwrap()].parse().unwrap()).collect()
}

/// Review 938cc52, finding 6: a second holds exactly `hz` track samples at every rate, at the
/// ticks where floor(tick · hz / 10) steps up; 1, 2, 5 and 10 Hz keep their old schedules.
#[test]
fn track_rate_is_the_requested_one() {
    use super::replay::sample_due;
    for hz in 1..=10u64 {
        let ticks: Vec<u64> = (1..=100).filter(|&k| sample_due(k, hz, 10)).collect();
        assert_eq!(ticks.len() as u64, hz * 10, "{hz} Hz");
        for &k in &ticks { assert!(k * hz / 10 > (k - 1) * hz / 10, "{hz} Hz: tick {k} is not where a sample falls due"); }
        if 10 % hz == 0 { assert!(ticks.iter().all(|k| k % (10 / hz) == 0), "{hz} Hz: old schedule kept"); }
    }
    assert_eq!((1..=10).filter(|&k| sample_due(k, 4, 10)).collect::<Vec<_>>(), vec![3, 5, 8, 10]);
    assert_eq!((1..=10).filter(|&k| sample_due(k, 6, 10)).collect::<Vec<_>>(), vec![2, 4, 5, 7, 9, 10]);
    // a ten-second unthinned replay: the count and the times
    for hz in [1u32, 2, 4, 5, 6, 10] {
        let (mut o, _) = parse(&args(&["--scenario", "drill-squad-us", "--seed", "1", "--limit", "10", "--no-legacy"]));
        o.hz = hz;
        let (json, sim, _) = replay_run(&o);
        assert!((sim.w.t - 10.0).abs() < 1e-6, "the drill runs the whole 10 s");
        let t = sample_times(&json);
        let want: Vec<f64> = (1..=100u64).filter(|&k| sample_due(k, hz as u64, 10)).map(|k| k as f64 / 10.0).collect();
        assert_eq!(t.len(), want.len(), "{hz} Hz: {t:?}");
        for (a, b) in t.iter().zip(&want) { assert!((a - b).abs() < 1e-6, "{hz} Hz: {t:?}"); }
    }
}

/// Review 938cc52, finding 5: text a user gives (a variant) or a pack names goes through one
/// JSON writer; a quote, backslash, newline, control character and non-ASCII text decode back
/// to themselves with a real JSON reader (python3's, when there is one).
#[test]
fn text_fields_round_trip_through_json() {
    use super::{json_esc, json_str};
    assert_eq!(json_str("bocage-s1"), "\"bocage-s1\"");
    assert_eq!(json_esc("Pvt. Müller, 1st Squad"), "Pvt. Müller, 1st Squad");
    let weird = "a\"b\\c\nd\u{1}é\t’";
    assert_eq!(json_str(weird), "\"a\\\"b\\\\c\\nd\\u0001é\\u0009’\"");
    let (o, _) = parse(&args(&["--scenario", "drill-squad-us", "--seed", "1", "--limit", "2", "--variant", weird]));
    let (json, _, _) = replay_run(&o);
    let py = "import json,sys\nd=json.load(sys.stdin)\nsys.stdout.write(json.dumps([d['meta']['options']['variants'], d['meta']['scenario'], d['meta']['options']['scenario']]))";
    let child = std::process::Command::new("python3").args(["-c", py]).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn();
    let Ok(mut child) = child else { eprintln!("text_fields_round_trip_through_json: python3 not run; escaping checked above"); return };
    use std::io::Write as _;
    child.stdin.take().unwrap().write_all(json.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "the replay is not valid JSON: {}", String::from_utf8_lossy(&out.stderr));
    // python's json.dumps escapes non-ASCII; compare with the same encoding of the expected values
    let want = format!("[[{}], \"drill-squad-us\", \"drill-squad-us\"]", py_ascii(weird));
    assert_eq!(String::from_utf8_lossy(&out.stdout), want);
}

/// `json.dumps` of a string (ASCII output: non-ASCII as \uXXXX, surrogate pairs above the BMP).
fn py_ascii(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '\t' => o.push_str("\\t"), '\r' => o.push_str("\\r"),
            '\u{8}' => o.push_str("\\b"), '\u{c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7f => { let mut b = [0u16; 2]; for u in c.encode_utf16(&mut b) { o.push_str(&format!("\\u{:04x}", u)); } }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// Exercise the actual capture rule. A change to the kernel's adjoining
/// note must not silently turn this casualty into a voluntary surrender.
#[test]
fn a_captor_survives_the_trip_from_the_kernel_to_the_viewer() {
    use rb_core::{body::Gait, Side};
    use super::replay::Recorder;
    let (o, _) = parse(&args(&["--scenario", "drill-squad-us", "--limit", "6"]));
    let sc = scenario(&o);
    let e = experiment(&o, &sc, o.cfg.seed);
    let mut sim = e.sim(&(sc.terrain)(), true);
    let (by, hurt) = (PersonId(0), PersonId(1));
    let at = sim.w.person(hurt).pos;
    let side = sim.w.person(hurt).side;
    for (k, p) in sim.w.persons.iter_mut().enumerate().skip(2) {
        p.pos = at + V2::new(200.0 + 3.0 * k as f64, 200.0);
    }
    sim.w.person_mut(hurt).body.capacities.gait = Gait::Immobile;
    sim.w.person_mut(by).side = Side(1 - side.0.min(1));
    sim.w.person_mut(by).pos = at + V2::new(5.0, 0.0);
    let mut rec = Recorder::new(&o, &e, &sim, sc.name, sc.summary);
    while sim.w.t < 6.0 && !sim.w.person(hurt).out_of_action {
        sim.w.person_mut(by).pos = at + V2::new(5.0, 0.0);
        sim.step();
        rec.observe(&sim, None);
    }
    assert!(sim.w.person(hurt).out_of_action);
    let json = rec.finish(&sim, "");
    assert!(json.contains(r#""person":1,"captor":0}"#));
    assert!(json.contains(r#""surrender",1,0,""#));
    assert!(json.contains(" taken prisoner by "));
}
