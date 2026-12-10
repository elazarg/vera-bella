//! A seed and its options identify one experiment (review at 1a01f68, finding 3): the single
//! run, a one-seed batch and the replay of a short drill with one scheduled intervention end
//! in the same state, and the replay header records the intervention and the policy in effect.
use crate::{export::replay::replay_run, opts::parse, runner::{batch, run_one}};
use rb_core::events::Event;

#[test]
fn run_batch_and_replay_agree_with_an_umpire_call() {
    let args: Vec<String> = ["--scenario", "drill-squad-us", "--seed", "3", "--seed0", "3", "--runs", "1", "--limit", "90", "--umpire-kill", "SquadLeader@20"].iter().map(|s| s.to_string()).collect();
    let (o, _) = parse(&args);
    let (sim1, r1) = run_one(&o, 3, false);
    let r2 = batch(&o).pop().unwrap();
    let (json, sim3, outcome3) = replay_run(&o);
    let called = |sim: &rb_sim::Sim| sim.w.log.events.iter().filter(|e| matches!(e, Event::UmpireCasualty { .. })).count();
    assert_eq!(called(&sim1), 1, "the scheduled call is made in a single run");
    assert_eq!(called(&sim3), 1, "and in the replay");
    let key = |r: &rb_sim::stats::RunSummary| format!("{:?} {} {:?} {:?} {} {} {}", r.outcome, r.duration_s, r.sides.iter().map(|s| (s.killed, s.wounded, s.incapacitated, s.rounds)).collect::<Vec<_>>(), r.arrival_t, r.stats.msgs_sent, r.stats.refused, r.men_hit);
    assert_eq!(key(&r1), key(&r2), "single run and one-seed batch");
    assert_eq!(r1.outcome, outcome3);
    let state = |sim: &rb_sim::Sim| sim.w.persons.iter().map(|p| format!("{:.6},{:.6},{:.6},{:?},{},{}", p.pos.x, p.pos.y, p.facing, p.posture, p.body.dead, p.can_act())).collect::<Vec<_>>();
    assert_eq!(sim1.w.t, sim3.w.t, "same end time");
    assert_eq!(state(&sim1), state(&sim3), "single run and replay end in the same state");
    assert!(json.contains("\"lod\":false,\"umpire\":{\"rate_s\":null,\"calls\":[{\"at\":20,\"role\":\"SquadLeader\",\"kill\":true}]"), "header records the policy in effect and the call");
    assert!(json.contains("\"sides\":[") && json.contains("\"lod\":false,\"build\""), "meta.lod is the policy in effect");
}

/// The last tick has one owner (`Experiment::advance`, review 938cc52 §3): an intervention
/// scheduled on the tick a run ends is applied in the single run, the batch and the replay
/// alike, and the replay's terminal sample shows its effect (the man it killed, dead).
#[test]
fn a_last_tick_intervention_reaches_every_runner_and_the_terminal_sample() {
    let base = ["--scenario", "drill-squad-us", "--seed", "3", "--seed0", "3", "--runs", "1", "--limit", "90", "--umpire-kill", "SquadLeader@20"];
    let args = |extra: &[&str]| -> Vec<String> { base.iter().chain(extra).map(|s| s.to_string()).collect() };
    // the end of the run without the extra call: its last tick
    let (o0, _) = parse(&args(&[]));
    let (sim0, _) = run_one(&o0, 3, false);
    let end_t = sim0.w.t;
    assert!((end_t * 10.0).round() % 10.0 == 0.0, "a run ends on an end-check tick (whole seconds): {end_t}");
    let call = format!("any@{end_t}");
    let (o, _) = parse(&args(&["--umpire-kill", &call]));
    let (sim1, r1) = run_one(&o, 3, false);
    let r2 = batch(&o).pop().unwrap();
    let (json, sim3, outcome3) = replay_run(&o);
    assert_eq!(sim1.w.t, end_t, "the call on the last tick does not move the end");
    assert_eq!(sim3.w.t, end_t, "nor in the replay");
    let last_call = |sim: &rb_sim::Sim| sim.w.log.events.iter().find_map(|e| match e { Event::UmpireCasualty { t, who, .. } if (*t - end_t).abs() < 1e-9 => Some(*who), _ => None });
    let victim = last_call(&sim1).expect("the call on the last tick is made in the single run");
    assert_eq!(last_call(&sim3), Some(victim), "and in the replay, on the same man");
    assert!(sim1.w.person(victim).body.dead && sim3.w.person(victim).body.dead);
    assert_eq!(r1.outcome, r2.outcome);
    assert_eq!(r1.outcome, outcome3);
    assert_eq!((r1.sides[0].killed, r1.duration_s), (r2.sides[0].killed, r2.duration_s), "single run and one-seed batch count the last-tick casualty alike");
    // the replay's terminal sample: taken at the last tick, after the intervention
    let frames = &json[json.find("\"frames2\":[").unwrap()..json.find("],\"events\":[").unwrap()];
    let last = &frames[frames.rfind("{\"t\":").unwrap()..];
    let t_last: f64 = last[5..last.find(',').unwrap()].parse().unwrap();
    assert!((t_last - end_t).abs() < 1e-6, "terminal sample at the last tick ({t_last} vs {end_t})");
    let p = &last[last.find("\"p\":[").unwrap() + 5..];
    let nums: Vec<i64> = p[..p.find(']').unwrap()].split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect();
    let rec = nums.chunks(6).find(|r| r[0] == victim.0 as i64).expect("the victim's change is in the terminal sample");
    assert_eq!((rec[4] >> 2) & 3, 3, "shown dead in the terminal sample");
}
