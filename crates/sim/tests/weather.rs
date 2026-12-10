//! Weather, light and barrel heat (docs/23): each training-field drill run with its weather and
//! paired with the same seed and world without it (the baseline: no rain, normal ground, no
//! light change, no barrel data), so the difference is the mechanism alone.
//!
//! Run with `-- --nocapture` to see the tables (docs/23 quotes them). The napoleonic drill is in
//! `weather_napoleonic.rs` (one pack per test process).
use rb_core::events::Event;
use rb_core::world::SmokeKind;
use rb_core::V2;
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

/// Barrel heat: the MG 42 in sustained fire gets hot, jams more and has its barrel changed.
#[test]
fn hot_barrels_are_changed() {
    let res: Vec<(bool, u64, u64, u32, u64, usize)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (1..=3u64).flat_map(|seed| [false, true].map(|base| sc.spawn(move || {
            let (mut s, _) = sim("drill-mg-sustained", seed, base);
            let gunner = s.w.persons.iter().position(|p| p.side.0 == 1 && p.kit.weapon.as_ref().is_some_and(|w| s.w.catalogue.weapon(w.ty).name == "MG 42")).unwrap();
            let r0 = s.w.persons[gunner].kit.weapon.as_ref().map_or(0, |w| w.loaded + w.spare);
            let mut clearing = 0u32; let mut was = false;
            run_until(&mut s, 600.0, |s| {
                let c = matches!(s.w.persons[gunner].busy, rb_core::person::Busy::ClearingStoppage { .. });
                if c && !was { clearing += 1; }
                was = c;
            });
            let r1 = s.w.persons[gunner].kit.weapon.as_ref().map_or(0, |w| w.loaded + w.spare);
            (base, seed, (r0 - r1) as u64, clearing, s.barrel.changes, casualties(&s, 0))
        }))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut changes = 0;
    for (base, seed, rounds, clear, ch, cas) in &res {
        println!("{} seed {seed}: MG 42 rounds {rounds}, stoppage drills {clear}, barrel changes {ch}, US casualties {cas}", if *base { "no heat" } else { "heat   " });
        if !base { changes += ch; } else { assert_eq!(*ch, 0); }
    }
    assert!(changes > 0, "a barrel is changed in sustained fire");
}

/// Dawn: the light comes up log-linearly over 15 min; the patrol is seen (and sees) sooner than
/// in a night that stays dark.
#[test]
fn dawn_brings_the_light_up() {
    let res: Vec<(bool, u64, Vec<f64>, Option<f64>, Option<f64>)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (1..=3u64).flat_map(|seed| [false, true].map(|base| sc.spawn(move || {
            let (mut s, _) = sim("drill-dawn-patrol", seed, base);
            let mut light = vec![];
            run_until(&mut s, 900.0, |s| if (s.w.t.round() as i64) % 300 == 0 { light.push(s.w.light.ambient) });
            let first = |side: u8| s.w.log.events.iter().find_map(|e| match e { Event::Detected { t, observer, target, .. } if s.w.person(*observer).side.0 == side && s.w.person(*target).side.0 != side => Some(*t), _ => None });
            (base, seed, light, first(1), first(0))
        }))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (base, seed, light, g, u) in &res {
        println!("{} seed {seed}: light at 300/600/900 s {:?}; first German sighting {g:?}, first US sighting {u:?}", if *base { "dark night" } else { "dawn      " }, light.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>());
        if !base { assert!(light[2] > 0.95 && light[0] < light[1] && light[1] < light[2], "{light:?}"); }
    }
}

/// Dust: the tanks' own dust drifts up the range; the sight line from the firing line to the
/// 300 m target is screened part of the time while it hangs there.
#[test]
fn vehicles_raise_dust() {
    for base in [false, true] {
        let (mut s, _) = sim("drill-tank-dust", 1, base);
        let (mut most, mut ts_sum, mut n) = (0usize, 0.0, 0);
        let (a, b) = (V2::new(260.0, 700.0), V2::new(300.0, 1000.0));
        run_until(&mut s, 300.0, |s| {
            most = most.max(s.w.smoke.iter().filter(|c| c.kind == SmokeKind::Dust).count());
            if s.w.t >= 150.0 { ts_sum += s.w.smoke_transmittance(a.with_z(s.w.ground_at(a) + 3.0), b.with_z(s.w.ground_at(b) + 2.0)); n += 1; }
        });
        println!("{}: most dust puffs at once {most}, mean transmittance firing line -> 300 m target over 150-300 s {:.3}", if base { "no dust" } else { "dusty  " }, ts_sum / n as f64);
        if base { assert_eq!(most, 0) } else { assert!(most > 5) }
    }
}
