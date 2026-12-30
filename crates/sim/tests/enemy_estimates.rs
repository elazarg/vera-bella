//! The Sinai pack has its own process so the tests can select it once.
use rb_core::belief::{EnemyExpectation, ExpectedEnemy};
use rb_core::terrain::Terrain;
use rb_data::scenario::ArriveDef;
use rb_sim::experiment::Experiment;
use rb_sim::scenario::{of_pack, ScenarioConfig};
use rb_sim::scenario_data::world;
use std::f64::consts::PI;
use std::path::Path;
use std::sync::OnceLock;

fn sinai() -> &'static rb_data::Pack {
    static PACK: OnceLock<&'static rb_data::Pack> = OnceLock::new();
    PACK.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/eras/1973-sinai");
        let pack = rb_data::load_dir(&dir).unwrap();
        rb_sim::pack::select(pack).unwrap();
        pack
    })
}

#[test]
fn both_el_firdan_variants_start_with_the_same_estimates_and_no_contacts() {
    let (scenarios, errors) = of_pack(sinai());
    assert!(errors.is_empty(), "{errors:?}");
    let expected = [
        EnemyExpectation::briefing(PI, ExpectedEnemy::Resistance, 0.38),
        EnemyExpectation::briefing(0.0, ExpectedEnemy::Armour, 0.62),
    ];
    for name in ["el-firdan", "el-firdan-no-missiles"] {
        let sc = scenarios.iter().find(|sc| sc.name == name).unwrap();
        let exp = Experiment::resolve(sc, &ScenarioConfig::default(), false, &Default::default());
        let sim = exp.sim(&(sc.terrain)(), false);
        let mut briefed = [0; 2];
        for p in &sim.w.persons {
            let side = p.side.0 as usize;
            let b = &p.belief;
            assert_eq!(b.expectation, Some(expected[side]), "{name} {:?}", p.id);
            assert!(b.contacts.is_empty() && b.vehicles.is_empty() && b.sightings.is_empty());
            assert!(b.threat_bearing.is_none() && b.under_fire_at.is_none());
            assert!(b.situation.main_threat().is_none());
            briefed[side] += 1;
        }
        assert!(briefed.iter().all(|&n| n > 0));
    }
}

#[test]
fn leadership_briefing_can_be_wrong_and_excludes_late_arrivals() {
    let mut def = rb_data::scenario::all(sinai()).into_iter().map(Result::unwrap)
        .find(|d| d.name == "el-firdan-no-missiles").unwrap();
    // Remove the entire opposition. One of the remaining crews arrives late.
    def.forces.clear();
    def.platforms.retain(|p| p.side == 0);
    def.platforms[0].arrive = Some(ArriveDef::At(90.0));
    def.enemy_estimates.retain(|e| e.side == 0);
    def.enemy_estimates[0].leaders_only = true;
    let t = Terrain::flat(def.map.width_m, def.map.depth_m, 20.0);
    let w = world(&def, &ScenarioConfig::default(), &t);
    let mut briefed = 0;
    for (i, p) in w.persons.iter().enumerate() {
        let receives = !w.arrivals.held(i) && w.unit_leader(p.unit) == Some(p.id);
        assert_eq!(p.belief.expectation, receives.then_some(def.enemy_estimates[0].expectation));
        if receives { briefed += 1; }
    }
    assert_eq!(briefed, def.platforms.len() - 1);
    def.enemy_estimates.clear();
    let w = world(&def, &ScenarioConfig::default(), &t);
    assert!(w.persons.iter().all(|p| p.belief.expectation.is_none()));
}
