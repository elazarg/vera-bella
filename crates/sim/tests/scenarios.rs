//! Kernel-level tests: every scenario runs, runs are deterministic (P7), and fidelity switches
//! conserve invariants (asserted inside the policy on every switch).
use rb_sim::scenario::{registry, ScenarioConfig};

fn short(seed: u64) -> ScenarioConfig { ScenarioConfig { seed, time_limit_s: 240.0, ..ScenarioConfig::default() } }

#[test]
fn every_scenario_runs_and_is_deterministic() {
    // Every run on a thread of its own: the test takes as long as the slowest scenario, and
    // also checks that runs in parallel threads do not interact.
    // Scenarios of other packs need a process of their own (one pack per process).
    std::thread::scope(|s| {
        for sc in registry().into_iter().filter(rb_sim::pack::in_use) {
            s.spawn(move || {
                let t = (sc.terrain)();
                let one = || {
                    let (sim, r) = rb_sim::run(&sc, &short(7), &t, true, true);
                    let pos: Vec<_> = sim.w.persons.iter().map(|p| (p.pos.x.to_bits(), p.pos.y.to_bits())).collect();
                    (sim.w.log.events.len(), r.sides[0].rounds, r.sides[1].incapacitated, pos)
                };
                let (a, b) = std::thread::scope(|s| { let h = s.spawn(one); let b = one(); (h.join().unwrap(), b) });
                assert_eq!(a.0, b.0, "{}: event count differs between identical runs", sc.name);
                assert_eq!(a.1, b.1, "{}", sc.name);
                assert_eq!(a.2, b.2, "{}", sc.name);
                assert_eq!(a.3, b.3, "{}: final positions differ", sc.name);
            });
        }
    });
}

#[test]
fn different_seeds_differ() {
    let sc = rb_sim::scenario::find("hedgerow").unwrap();
    let t = (sc.terrain)();
    let (a, _) = rb_sim::run(&sc, &ScenarioConfig { seed: 1, time_limit_s: 400.0, ..Default::default() }, &t, false, true);
    let (b, _) = rb_sim::run(&sc, &ScenarioConfig { seed: 2, time_limit_s: 400.0, ..Default::default() }, &t, false, true);
    let pa: Vec<_> = a.w.persons.iter().map(|p| p.pos.x.to_bits()).collect();
    let pb: Vec<_> = b.w.persons.iter().map(|p| p.pos.x.to_bits()).collect();
    assert_ne!(pa, pb);
}

#[test]
fn vehicle_objective_counts_only_platforms_still_in_action() {
    use rb_core::V2;
    use rb_data::scenario::{Cond, End, SideRef};
    use rb_sim::stats::Outcome;

    let sc = rb_sim::scenario::find("singling").unwrap();
    let exp = rb_sim::experiment::Experiment::resolve(&sc, &short(1), true, &Default::default());
    let mut sim = exp.sim(&(sc.terrain)(), false);
    let condition = |side, at_least, at_most| Cond::VehiclesNear {
        side, within_m: 25.0, at_least, at_most,
    };
    let ends = [End {
        label: "armoured objective",
        result: "attacker_took_objective",
        when: vec![
            condition(SideRef::Attacker, 1, usize::MAX),
            condition(SideRef::Defender, 0, 0),
        ],
        run_on_s: 0.0,
    }];
    for platform in &mut sim.w.platforms {
        platform.pos = sc.objective + V2::new(100.0, 0.0);
    }
    let attacker = sim.w.platforms.iter().position(|p| p.side == sc.attacker).unwrap();
    let defender = sim.w.platforms.iter().position(|p| p.side != sc.attacker).unwrap();
    sim.w.platforms[attacker].pos = sc.objective;
    sim.w.platforms[defender].pos = sc.objective;
    assert_eq!(rb_sim::scenario_data::outcome(&sim, &sc, &ends, 240.0), None);
    sim.w.platforms[defender].knocked_out = true;
    assert_eq!(rb_sim::scenario_data::outcome(&sim, &sc, &ends, 240.0), Some(Outcome::AttackerTookObjective));
    sim.w.platforms[attacker].target = true;
    assert_eq!(rb_sim::scenario_data::outcome(&sim, &sc, &ends, 240.0), None);
}

/// `run_on_s` (docs/11 §4): the run goes on that long after the first rule met, ends with that
/// rule's result, and the record keeps when it was met; without it the run ends then.
#[test]
fn run_on_goes_on_after_the_end_rule_and_keeps_its_result() {
    use rb_data::scenario::{Cond, End};
    use rb_sim::stats::Outcome;
    let mut sc = rb_sim::scenario::find("drill-squad-us").unwrap();
    let end = |run_on_s| vec![
        End { label: "held at 20 s", result: "defender_held", when: vec![Cond::After(20.0)], run_on_s },
        End { label: "", result: "time_limit", when: vec![Cond::TimeUp], run_on_s: 0.0 },
    ];
    let t = (sc.terrain)();
    for (run_on, ends_at) in [(0.0, 20.0), (30.0, 50.0)] {
        sc.ends = Some(std::sync::Arc::new(end(run_on)));
        let (sim, r) = rb_sim::run(&sc, &short(1), &t, false, false);
        assert_eq!(r.outcome, Outcome::DefenderHeld);
        assert!((sim.w.t - ends_at).abs() < 0.05, "run_on {run_on}: ended at {}", sim.w.t);
        assert!(r.rec.end_met_s.is_some_and(|m| (m - 20.0).abs() < 0.05) && r.rec.end_rule == "held at 20 s", "{:?} {}", r.rec.end_met_s, r.rec.end_rule);
    }
}

/// P9 on the march: the squads and HQs of a company become Elements once their layout is steady
/// and stay coarse on a march out of contact; an observer's focus refines the unit it rests on,
/// and only that unit.
#[test]
fn march_stays_coarse_and_focus_refines() {
    use rb_core::org::Fidelity;
    let sc = rb_sim::scenario::find("march").unwrap();
    let t = (sc.terrain)();
    let w = (sc.build)(&ScenarioConfig { seed: 3, ..Default::default() }, &t);
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    while sim.w.t < 300.0 { sim.step(); }
    assert!(sim.w.units.iter().all(|u| u.fidelity == Fidelity::Element), "every unit coarse on the march by 300 s; fine: {:?}", sim.w.units.iter().filter(|u| u.fidelity != Fidelity::Element).map(|u| &u.name).collect::<Vec<_>>());
    assert!(sim.lod.refined.is_empty(), "no refinement out of contact: {:?}", sim.lod.refined);
    let y0 = sim.w.persons[0].pos.y;
    let at = sim.w.person(sim.w.unit_leader(rb_core::UnitId(1)).unwrap()).pos;
    sim.set_focus(vec![rb_sim::fidelity::Focus { at, radius_m: 20.0 }]);
    for _ in 0..100 { sim.step(); }
    assert_eq!(sim.w.unit(rb_core::UnitId(1)).fidelity, Fidelity::Entity);
    assert_eq!(sim.lod.refined.get("focus"), Some(&1));
    assert_eq!(sim.w.units.iter().filter(|u| u.fidelity == Fidelity::Entity).count(), 1);
    assert!(sim.w.persons[0].pos.y > y0 + 5.0, "the elements march on");
}

/// A wood across the route refines the elements as their men reach it (they slow one by one in
/// the fine model), with the invariants asserted at every switch.
#[test]
fn entering_a_wood_refines() {
    let sc = rb_sim::scenario::find("march").unwrap();
    let mut t = (sc.terrain)();
    for j in 0..t.ny { for i in 0..t.nx {
        let y = j as f64 * t.cell_m;
        if (700.0..760.0).contains(&y) { t.veg_height_m[j * t.nx + i] = 15.0; t.veg_extinction[j * t.nx + i] = 0.12; }
    }}
    let w = (sc.build)(&ScenarioConfig { seed: 3, ..Default::default() }, &t);
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    while sim.w.t < 520.0 { sim.step(); }
    assert!(sim.lod.refined.get("terrain").is_some_and(|&n| n >= 3), "refined at the wood edge: {:?}", sim.lod.refined);
}

/// Scenario registration (crates/sim/build.rs): every file's scenario is listed once, in
/// `order`, with its presentation filled in.
#[test]
fn registered_scenarios_have_unique_names_and_metadata() {
    let all = rb_sim::scenario::all();
    let mut names: Vec<&str> = all.iter().map(|s| s.name).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), all.len(), "duplicate scenario names");
    assert!(all.windows(2).all(|w| w[0].order <= w[1].order), "all() is sorted by order");
    for s in &all {
        assert!(!s.title.is_empty() && !s.subtitle.is_empty() && !s.summary.is_empty(), "{}: title, subtitle and summary", s.name);
        assert!(s.gallery_limit_s > 0.0, "{}", s.name);
        assert!(rb_data::BUILTIN.contains(&s.pack), "{}: pack {}", s.name, s.pack);
    }
    for s in ["hedgerow", "maida-1806", "raid-1916", "cqb-duel-open", "drill-squad-us"] { assert!(rb_sim::scenario::find(s).is_some(), "{s}"); }
}
