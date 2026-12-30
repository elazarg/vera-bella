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
fn lanzerath_line_squads_fit_their_own_strips_including_the_two_end_men() {
    use rb_core::V2;
    let mut hillside = Vec::new();
    for name in ["lanzerath", "lanzerath-real", "lanzerath-farms"] {
        let sc = rb_sim::scenario::find(name).unwrap();
        let t = (sc.terrain)();
        for seed in 1..=4 {
            let mut cfg = short(seed);
            if seed == 4 { cfg.set_variant("no_mg"); }
            let w = (sc.build)(&cfg, &t);
            assert_eq!(w.persons.len(), 162);
            let platoons = w.units.iter().filter(|u| u.name.starts_with("FJ Zug ")).collect::<Vec<_>>();
            assert_eq!(platoons.len(), 4);
            for platoon in platoons {
                let across = V2::from_angle(w.person(platoon.members[0]).facing).perp();
                let mut rank = Vec::new();
                for &child in &platoon.children {
                    let squad = w.unit(child);
                    let mut places = squad.members.iter().map(|&id| w.person(id).pos.dot(across)).collect::<Vec<_>>();
                    places.sort_by(f64::total_cmp);
                    rank.extend(places);
                }
                assert_eq!(rank.len(), 30);
                // Even the closest two neighbours, including those from
                // different squads, keep a third of one 140/30 m slot.
                for pair in rank.windows(2) {
                    assert!(pair[1] - pair[0] > 1.55, "{name} seed {seed} {}: {pair:?}", platoon.name);
                }
                assert!(rank[29] - rank[0] < 140.0);
            }
            let positions = w.persons.iter().map(|p| (p.pos.x.to_bits(), p.pos.y.to_bits())).collect::<Vec<_>>();
            if name == "lanzerath-real" { hillside.push(positions); }
            else if name == "lanzerath-farms" { assert_eq!(positions, hillside[seed as usize - 1]); }
        }
    }
}

#[test]
fn brecourt_battery_hq_has_room_between_the_gunners_in_the_trench() {
    let sc = rb_sim::scenario::find("brecourt").unwrap();
    let w = (sc.build)(&Default::default(), &(sc.terrain)());
    let battery = w.units.iter().find(|u| u.name == "Batterie").unwrap();
    assert_eq!(battery.members.len(), 3);
    for &id in &battery.members {
        let p = w.person(id);
        assert!(w.terrain.excavation_at(p.pos).is_some());
        for q in &w.persons {
            if q.id != id {
                assert!(p.pos.dist(q.pos) > 1.0, "{} too near {}", p.name, q.name);
            }
        }
    }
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

/// An arrival at a time and an order on a cue (docs/11 §2.7, drill-kit-arrival): before 90 s the
/// German squad is off the field (no American perceives it, none of its men acts); at 90 s it
/// stands where the file built it; when its first man is within 100 m of the US position the US
/// squad's withdrawal is given, and not before.
#[test]
fn arrival_at_a_time_and_an_order_on_a_cue() {
    use rb_core::c2::Task;
    let sc = rb_sim::scenario::find("drill-kit-arrival").unwrap();
    let t = (sc.terrain)();
    let w = (sc.build)(&ScenarioConfig { seed: 1, ..Default::default() }, &t);
    let ger: Vec<usize> = (0..w.persons.len()).filter(|&i| w.persons[i].side.0 == 1).collect();
    assert!(!ger.is_empty() && ger.iter().all(|&i| w.arrivals.held(i) && !w.terrain.contains(w.persons[i].pos)), "the Germans wait off the field");
    let entry: Vec<rb_core::V2> = w.arrivals.list[0].persons.iter().map(|x| x.1).collect();
    assert!(entry.iter().all(|&p| w.terrain.contains(p)));
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    let us_unit = sim.w.persons[0].unit;
    let withdraw = |sim: &rb_sim::Sim| sim.w.unit(us_unit).orders.iter().any(|o| matches!(o.task, Task::Withdraw { .. }));
    while sim.w.t < 89.0 {
        sim.step();
        assert!(!withdraw(&sim));
        for &i in &ger { assert!(!sim.w.terrain.contains(sim.w.persons[i].pos), "German {i} on the field at {}", sim.w.t); }
        for p in sim.w.persons.iter().filter(|p| p.side.0 == 0) { assert!(p.belief.contacts.is_empty(), "an American perceived someone at {}", sim.w.t); }
    }
    while sim.w.t < 91.0 { sim.step(); }
    for (k, &i) in ger.iter().enumerate() { assert!(sim.w.persons[i].pos.dist(entry[k]) < 3.0, "German {i} enters at his place"); }
    let mut given = None;
    while sim.w.t < 600.0 && given.is_none() {
        sim.step();
        if withdraw(&sim) { given = Some(sim.w.t); }
    }
    let at = given.expect("the withdrawal is given on the cue");
    assert!(sim.w.arrivals.cues[0].met_at.is_some_and(|m| m <= at));
}

/// A cue on the event log (K7, docs/11 §2.7): `fired_on` is met at the first German shot aimed
/// within the circle about the US squad, not before.
#[test]
fn a_cue_is_met_by_the_first_shot_aimed_into_its_circle() {
    use rb_core::arrival::{Cue, CueState};
    use rb_core::events::Event;
    let sc = rb_sim::scenario::find("drill-kit-arrival").unwrap();
    let t = (sc.terrain)();
    let mut w = (sc.build)(&ScenarioConfig { seed: 1, ..Default::default() }, &t);
    let at = w.persons[0].pos;
    w.arrivals.cues.push(CueState { label: "fired on".into(), when: vec![Cue::FiredOn { side: rb_core::Side(1), at, within_m: 150.0 }], met_at: None, seen: vec![] });
    let k = w.arrivals.cues.len() - 1;
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    let first = |sim: &rb_sim::Sim| sim.w.log.events.iter().find_map(|e| match e {
        Event::Shot { t, shooter, aim, .. } if sim.w.persons[shooter.0 as usize].side.0 == 1 && aim.dist(at) <= 150.0 => Some(*t),
        _ => None,
    });
    while sim.w.t < 600.0 && sim.w.arrivals.cues[k].met_at.is_none() {
        sim.step();
        if first(&sim).is_none() { assert!(sim.w.arrivals.cues[k].met_at.is_none(), "met before any shot at {}", sim.w.t); }
    }
    let shot = first(&sim).expect("the Germans fire at the US squad");
    let met = sim.w.arrivals.cues[k].met_at.expect("the cue is met");
    assert!(met >= shot && met - shot < 0.5, "shot {shot}, met {met}");
}

/// Deep water refuses a man but at its bridge (docs/11 §2.6, drill-kit-ground): the squad walks
/// to a point beyond a canal 2.5 m deep; no man is ever in the canal off the deck, and men get
/// across by it.
#[test]
fn deep_water_is_crossed_only_by_its_bridge() {
    let sc = rb_sim::scenario::find("drill-kit-ground").unwrap();
    let t = (sc.terrain)();
    let w = (sc.build)(&ScenarioConfig { seed: 1, ..Default::default() }, &t);
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    while sim.w.t < 1500.0 {
        sim.step();
        for p in &sim.w.persons {
            let in_canal = p.pos.y > 340.5 && p.pos.y < 351.5;
            assert!(!in_canal || (p.pos.x - 60.0).abs() <= 2.6, "{} in the canal at {:?}, t {}", p.name, p.pos, sim.w.t);
        }
    }
    let across = sim.w.persons.iter().filter(|p| p.pos.y > 352.0).count();
    // (seed 1: 4 of 12 across by 1500 s, the rest still filing at the deck: slow, docs/11 §7)
    assert!(across >= 1, "nobody across the canal by 1500 s");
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

#[test]
fn deadlines_are_distinct_from_events_at_the_same_tick_and_truncated_follow_up() {
    use rb_data::scenario::{Cond, End};
    use std::sync::Arc;
    let mut sc = rb_sim::scenario::find("drill-squad-us").unwrap();
    let t = (sc.terrain)();
    sc.ends = Some(Arc::new(vec![
        End { label: "scheduled", result: "defender_held", when: vec![Cond::After(4.)], run_on_s: 2. },
        End { label: "deadline", result: "defender_held", when: vec![Cond::TimeUp], run_on_s: 0. },
    ]));
    for (limit, deadline, cut) in [(3., true, false), (4., false, true), (5., false, true), (6., false, false)] {
        let cfg = ScenarioConfig { time_limit_s: limit, ..short(1) };
        let (sim, r) = rb_sim::run(&sc, &cfg, &t, false, false);
        let m = sim.end_met.unwrap();
        assert_eq!((m.deadline_rule, m.run_on_cut(sim.w.t)), (deadline, cut));
        assert_eq!((r.rec.deadline_rule, r.rec.run_on_cut), (deadline, cut));
        assert_eq!(m.t, limit.min(4.));
    }
}

#[test]
fn the_route_starts_with_the_entire_file_on_the_map() {
    let sc = rb_sim::scenario::find("drill-kit-via").unwrap();
    let t = (sc.terrain)();
    for seed in 1..=16 {
        let w = (sc.build)(&short(seed), &t);
        assert_eq!(w.persons.len(), 12);
        assert!(w.persons.iter().all(|p| t.contains(p.pos)));
    }
}
