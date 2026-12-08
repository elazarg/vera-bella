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
