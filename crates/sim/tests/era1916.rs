//! The 1916 pack's scenarios, in a process of their own (one pack per process, docs/06 §3.9):
//! each runs and is deterministic, as `scenarios.rs` checks for the 1944 scenarios, and the
//! pack's area-fire munition loads.
use rb_sim::scenario::{registry, ScenarioConfig};

#[test]
fn scenarios_of_1916_run_and_are_deterministic() {
    let scs: Vec<_> = registry().into_iter().filter(|s| s.pack == "1916").collect();
    assert!(!scs.is_empty());
    rb_sim::pack::select_for(&scs[0]).expect("select the 1916 pack");
    assert!(rb_sim::pack::current().munition("18-pdr HE").frag.count.value > 0.0);
    for sc in scs {
        let t = (sc.terrain)();
        let cfg = ScenarioConfig { seed: 7, time_limit_s: 400.0, ..ScenarioConfig::default() };
        let one = || {
            let (sim, r) = rb_sim::run(&sc, &cfg, &t, true, true);
            let pos: Vec<_> = sim.w.persons.iter().map(|p| (p.pos.x.to_bits(), p.pos.y.to_bits())).collect();
            (sim.w.log.events.len(), r.sides[0].rounds, r.sides[1].incapacitated, r.stats.area_rounds, pos)
        };
        let (a, b) = (one(), one());
        assert_eq!(a, b, "{}: identical runs differ", sc.name);
        // The raid and the drill include a scheduled event. Neither Flers
        // opening does. Enabling the WIP registry must preserve both controls.
        match sc.name {
            "raid-1916" | "drill-wire-shelling-1916" => {
                assert!(a.3[0] > 0, "{}: no area fire landed", sc.name);
            }
            "flers-d1-1916" | "flers-d1-notank-1916" => {
                assert_eq!(a.3[0], 0, "{}: unexpected area fire", sc.name);
            }
            _ => {}
        }
    }
}
