//! The replay tells the player what the simulation decided (review at f064a4f, finding 1):
//! the sampled unit leader is the kernel's acting leader, and a receipt of a reply carries its
//! kind as the receiver understood it, not as it was sent.
use super::{replay::replay_run, trace::trace_json};
use crate::opts::{experiment, parse, scenarios};
use rb_core::c2::{Addressee, Channel, Content, Message, Report};
use rb_core::events::Event;
use rb_core::ports::CommsModel;
use rb_core::{MsgId, PersonId, V2};

fn args(a: &[&str]) -> Vec<String> { a.iter().map(|s| s.to_string()).collect() }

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
    let sc = &scenarios(&o)[0];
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
            let m = Message { id: MsgId(id), sender: a, sender_side: s.side, channel: Channel::Voice { shout: true }, to: Addressee::Person(b), content, emitted_at: sim.w.t, origin, duration_s: 0.0 };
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
