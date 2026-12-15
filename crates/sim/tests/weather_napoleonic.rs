//! Rain on flintlocks (docs/23), the napoleonic pack's part of `weather.rs`: each training-field drill run with its weather and
//! paired with the same seed and world without it (the baseline: no rain, normal ground, no
//! light change, no barrel data), so the difference is the mechanism alone.
//!
//! Run with `-- --nocapture` to see the tables (docs/23 quotes them). The napoleonic drill is in
//! `weather_napoleonic.rs` (one pack per test process).
use rb_sim::scenario::ScenarioConfig;
use rb_sim::Sim;

fn sim(name: &str, seed: u64, base: bool) -> (Sim, rb_sim::scenario::Scenario) {
    let sc = rb_sim::scenario::find(name).unwrap_or_else(|| panic!("no scenario {name}"));
    rb_sim::pack::select_for(&sc).unwrap();
    let mut w = (sc.build)(&ScenarioConfig { seed, ..Default::default() }, &(sc.terrain)());
    w.log.verbose = false;
    if base {
        if w.weather.rain_mm_h > 0.0 { w.noise.ambient_db = 40.0; }
        w.weather = Default::default();
        w.light.change = None;
        for wt in &mut w.catalogue.weapons { wt.extra.barrel_hot_rounds = None; wt.extra.barrel_cool_s = None; wt.extra.barrel_change_s = None; }
    }
    let ctrls = rb_sim::default_controllers(&w);
    let mut s = Sim::new(w, rb_sim::default_models(), ctrls);
    s.policy.enabled = false;
    (s, sc)
}

fn casualties(s: &Sim, side: u8) -> usize { s.w.persons.iter().filter(|p| p.side.0 == side && p.is_casualty()).count() }

fn run_until(s: &mut Sim, t: f64, mut each_s: impl FnMut(&Sim)) {
    while s.w.t < t - 1e-9 { s.step(); if s.w.tick % 10 == 0 { each_s(s); } }
}

/// Rain: flintlock locks fail far more often (~1 in 2.6 at 6 mm/h against 1 in 6.5 dry), and
/// fewer balls leave the muzzles in the same time.
#[test]
fn rain_wets_the_priming() {
    let seeds = 1..=3u64;
    let res: Vec<(bool, u64, [usize; 2], [u64; 2], [usize; 2])> = std::thread::scope(|sc| {
        let hs: Vec<_> = seeds.flat_map(|seed| [false, true].map(|base| sc.spawn(move || {
            let (mut s, _) = sim("drill-musketry-rain", seed, base);
            run_until(&mut s, 240.0, |_| {});
            let l = &s.stats.line;
            (base, seed, [l.shots[0].len(), l.shots[1].len()], l.misfires, [casualties(&s, 0), casualties(&s, 1)])
        }))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut tot = [(0usize, 0u64, 0usize); 2];
    for (base, seed, shots, mis, cas) in &res {
        println!("{} seed {seed}: shots {shots:?}, misfires {mis:?}, casualties {cas:?}", if *base { "dry " } else { "rain" });
        let k = *base as usize;
        tot[k].0 += shots[0] + shots[1]; tot[k].1 += mis[0] + mis[1]; tot[k].2 += cas[0] + cas[1];
    }
    let share = |k: usize| tot[k].1 as f64 / (tot[k].0 as f64 + tot[k].1 as f64).max(1.0);
    println!("misfire share: rain {:.3}, dry {:.3}; shots rain {}, dry {}; casualties rain {}, dry {}", share(0), share(1), tot[0].0, tot[1].0, tot[0].2, tot[1].2);
    assert!(tot[1].0 > 50, "the companies fire");
    assert!((0.08..0.25).contains(&share(1)), "dry misfires ~1 in 6.5: {:.3}", share(1));
    assert!((0.28..0.50).contains(&share(0)), "rain misfires ~1 in 2.6: {:.3}", share(0));
}


/// Check the hierarchy the replay receives from a real formed-body scenario.
#[test]
fn maida_has_companies_under_battalion_staff() {
    use rb_core::org::Echelon;
    let (s, _) = sim("maida-1806", 1, false);
    let mut count = 0;
    for staff in &s.w.units {
        if staff.echelon != Echelon::Battalion { continue }
        count += 1;
        assert!(!staff.children.is_empty());
        for &id in &staff.children {
            let company = s.w.unit(id);
            assert_eq!(company.parent, Some(staff.id));
            assert_eq!(company.echelon, Echelon::Company);
        }
    }
    assert!(count >= 2);
}
