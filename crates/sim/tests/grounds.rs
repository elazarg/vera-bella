use rb_core::V2;
use rb_sim::airlift::Phase;
use rb_sim::drills::grounds::{Briefing, Mark::*, EXCHANGE, PAINT, PENALTY, START, WARNING};
use rb_sim::experiment::Experiment;
use rb_sim::scenario::{find, ScenarioConfig};
use rb_sim::stats::Outcome;
use rb_sim::Sim;

fn exercise(course: &str, seed: u64, flags: &[&str]) -> Experiment {
    let sc = find(&format!("drill-ground-{course}")).unwrap();
    let mut cfg = ScenarioConfig {
        seed,
        time_limit_s: sc.gallery_limit_s,
        ..Default::default()
    };
    for flag in flags {
        cfg.set_variant(flag);
    }
    Experiment::resolve(&sc, &cfg, true, &Default::default())
}

fn run(ex: &Experiment, outcome: Outcome) -> Sim {
    assert!(!ex.lod);
    let (sim, report) = ex.run(&(ex.sc.terrain)(), false, false);
    assert_eq!(report.outcome, outcome);
    sim
}

#[test]
fn loaded_and_unloaded_use_the_same_people_and_real_work() {
    let bare = run(&exercise("shuttle", 1, &[]), Outcome::AttackerTookObjective);
    let pack = run(&exercise("pack", 1, &[]), Outcome::AttackerTookObjective);
    for (p, q) in bare.w.persons.iter().zip(&pack.w.persons) {
        assert_eq!(p.physio.mass_kg, q.physio.mass_kg);
        assert!((q.kit.carried_kg - p.kit.carried_kg - 12.0).abs() < 1e-6);
        assert!(!q.is_casualty() && q.kit.weapon.is_none());
    }
    for (a, b) in bare
        .grounds
        .unwrap()
        .lanes
        .iter()
        .zip(&pack.grounds.unwrap().lanes)
    {
        assert!(b.work_kj > a.work_kj && a.work_kj > 0.0);
        for l in [a, b] {
            assert_eq!(l.records[0].t, START);
            assert_eq!(l.records.iter().filter(|r| r.mark == Board).count(), 4);
            assert_eq!(l.stations[0].start, l.stations[3].line);
        }
    }
}

#[test]
fn tags_cost_time_only_and_the_signal_is_independent_of_scoring() {
    for flags in [vec![], vec![WARNING]] {
        let a = run(
            &exercise("relay", 1, &flags),
            Outcome::AttackerTookObjective,
        );
        let b = run(
            &exercise("relay", 1, &[&flags[..], &[PAINT]].concat()),
            Outcome::AttackerTookObjective,
        );
        assert!(b
            .w
            .persons
            .iter()
            .all(|p| !p.is_casualty() && p.kit.weapon.is_none()));
        let mut tags = 0;
        for (x, y) in a
            .grounds
            .unwrap()
            .lanes
            .iter()
            .zip(&b.grounds.unwrap().lanes)
        {
            for (s, t) in x.stations.iter().zip(&y.stations) {
                assert_eq!(
                    (s.runner, s.offset, s.briefing),
                    (t.runner, t.offset, t.briefing)
                );
            }
            assert_eq!(x.records[..4], y.records[..4]);
            assert!(x.records.iter().all(|r| r.mark != Tag));
            for (j, r) in y.records.iter().enumerate() {
                let s = &y.stations[r.leg];
                match r.mark {
                    Resume if s.briefing == Briefing::Emergency => assert!(!s.amber(r.t)),
                    Colour => assert_eq!(y.records[j + 1].mark, Tag),
                    Tag => {
                        assert!(s.amber(r.t));
                        assert!((y.records[j + 1].t - r.t - PENALTY).abs() < 1e-8);
                        tags += 1;
                    }
                    _ => {}
                }
            }
        }
        // The emergency runner can still see the light change en route.
        assert!(tags > 0);
    }
}

#[test]
fn briefings_belong_to_participants_in_the_same_run() {
    let ex = exercise("shuttle", 1, &[]);
    let mut sim = ex.sim(&(ex.sc.terrain)(), false);
    for a in &mut sim.grounds.as_mut().unwrap().lanes[1].stations {
        a.briefing = Briefing::Emergency;
    }
    while ex.advance(&mut sim).is_none() {}
    let g = sim.grounds.unwrap();
    let [practice, emergency] = &g.lanes[..] else {
        panic!()
    };
    assert!(practice
        .records
        .iter()
        .any(|r| r.mark == Resume && practice.stations[r.leg].amber(r.t)));
    assert!(emergency
        .records
        .iter()
        .filter(|r| r.mark == Resume)
        .all(|r| !emergency.stations[r.leg].amber(r.t)));
    assert!(practice.finish().unwrap() < emergency.finish().unwrap());
}

#[test]
fn separation_restarts_the_full_exchange_clock() {
    let ex = exercise("relay", 1, &[]);
    let mut sim = ex.sim(&(ex.sc.terrain)(), false);
    for _ in 0..150 {
        ex.step(&mut sim);
        if sim.grounds.as_ref().unwrap().lanes[0]
            .records
            .last()
            .is_some_and(|r| r.mark == Exchange)
        {
            break;
        }
    }
    let station = sim.grounds.as_ref().unwrap().lanes[0].stations[1];
    for _ in 0..6 {
        ex.step(&mut sim)
    }
    sim.w.person_mut(station.runner).pos = station.start + V2::new(2.0, 0.0);
    for _ in 0..8 {
        ex.step(&mut sim)
    }
    assert_eq!(
        sim.grounds.as_ref().unwrap().lanes[0]
            .records
            .last()
            .unwrap()
            .mark,
        Interrupted
    );
    sim.w.person_mut(station.runner).pos = station.start;
    for _ in 0..12 {
        ex.step(&mut sim)
    }
    let records = &sim.grounds.as_ref().unwrap().lanes[0].records;
    let times: Vec<_> = records
        .iter()
        .filter(|r| r.mark == Exchange)
        .map(|r| r.t)
        .collect();
    assert_eq!(times.len(), 2);
    let pass = records.iter().find(|r| r.mark == Pass).unwrap();
    assert!((pass.t - times[1] - EXCHANGE).abs() < 1e-8);
}

#[test]
fn card_releases_the_request_and_only_receipt_completes_the_exercise() {
    let mut ex = exercise("dispatch", 1, &[PAINT]);
    for (seed, end, phase) in [
        (1, Outcome::AttackerTookObjective, Phase::Delivered),
        (2, Outcome::TimeLimit, Phase::Cancelled),
    ] {
        let sim = run(&ex.with_seed(seed), end);
        let f = sim.airlift().unwrap();
        assert_eq!(
            f.events[0],
            (
                sim.grounds.as_ref().unwrap().lanes[0].finish().unwrap(),
                Phase::Requested
            )
        );
        assert_eq!(f.phase(), Some(phase));
    }
    ex.cfg.time_limit_s = 15.0;
    let sim = run(&ex, Outcome::TimeLimit);
    assert!(!sim.grounds.as_ref().unwrap().finished());
    assert!(sim.airlift().unwrap().events.is_empty());
}
