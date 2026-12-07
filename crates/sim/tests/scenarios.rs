//! Kernel-level tests: every scenario runs, runs are deterministic (P7), and fidelity switches
//! conserve invariants (asserted inside the policy on every switch).
use rb_sim::scenario::{registry, ScenarioConfig};

fn short(seed: u64) -> ScenarioConfig { ScenarioConfig { seed, time_limit_s: 240.0, ..ScenarioConfig::default() } }

#[test]
fn every_scenario_runs_and_is_deterministic() {
    for sc in registry() {
        let t = (sc.terrain)();
        let (a, ra) = rb_sim::run(&sc, &short(7), &t, true, true);
        let (b, rb) = rb_sim::run(&sc, &short(7), &t, true, true);
        assert_eq!(a.w.log.events.len(), b.w.log.events.len(), "{}: event count differs between identical runs", sc.name);
        assert_eq!(ra.sides[0].rounds, rb.sides[0].rounds, "{}", sc.name);
        assert_eq!(ra.sides[1].incapacitated, rb.sides[1].incapacitated, "{}", sc.name);
        let pa: Vec<_> = a.w.persons.iter().map(|p| (p.pos.x.to_bits(), p.pos.y.to_bits())).collect();
        let pb: Vec<_> = b.w.persons.iter().map(|p| (p.pos.x.to_bits(), p.pos.y.to_bits())).collect();
        assert_eq!(pa, pb, "{}: final positions differ", sc.name);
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
