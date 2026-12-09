//! Load, fitness and fatigue (docs/19): the training-field drills that check them, and the
//! coarse-against-fine check of energy, fatigue and endurance (P9).
//!
//! Run with `-- --nocapture` to see the tables (docs/19 §6 quotes them).
use rb_core::org::Billet;
use rb_core::person::{Pace, Person, Posture};
use rb_sim::physique::{self, book, metabolic_w, speed_factor};
use rb_sim::scenario::ScenarioConfig;
use std::collections::BTreeMap;

fn world(name: &str, seed: u64) -> rb_core::World {
    let sc = rb_sim::scenario::find(name).unwrap();
    rb_sim::pack::select_for(&sc).unwrap();
    (sc.build)(&ScenarioConfig { seed, ..Default::default() }, &(sc.terrain)())
}

/// Per-role means of `f` over the men of `w`, as rows "role n mean".
fn by_role(ps: &[&Person], f: &dyn Fn(&Person) -> f64) -> BTreeMap<String, (usize, f64)> {
    let mut m: BTreeMap<String, (usize, f64)> = BTreeMap::new();
    for p in ps { let e = m.entry(format!("{:?}", p.billet)).or_default(); e.0 += 1; e.1 += f(p); }
    for v in m.values_mut() { v.1 /= v.0 as f64; }
    m
}

fn heavy(b: Billet) -> bool { matches!(b, Billet::MgGunner | Billet::MgAssistant | Billet::MgAmmo | Billet::AutoRifleman | Billet::AsstAutoRifleman | Billet::AmmoBearer) }

/// Force generation: the crew carries the gunner's ammunition, and the heavy roles go to the
/// stronger men (over many seeds, their mean body mass and VO2max are above the riflemen's).
#[test]
fn heavy_roles_go_to_the_stronger_men() {
    let (mut hm, mut hv, mut hn, mut rm, mut rv, mut rn) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    for seed in 1..=30 {
        let w = world("drill-platoon-ger", seed);
        for p in &w.persons {
            if heavy(p.billet) { hm += p.physio.mass_kg; hv += p.physio.vo2max; hn += 1.0 }
            if p.billet == Billet::Rifleman { rm += p.physio.mass_kg; rv += p.physio.vo2max; rn += 1.0 }
        }
        if seed == 1 {
            for p in w.persons.iter().filter(|p| heavy(p.billet)).take(3) {
                println!("{:?}: carried {:.1} kg (equipment {:.1}, role {:.1}, crew ammo {:.1}, mates carry {:.1} of his)", p.billet, p.kit.carried_kg, p.kit.load.equipment_kg, p.kit.load.role_kg, p.kit.load.crew_ammo_kg, p.kit.load.mates_ammo_kg);
            }
            let g = w.persons.iter().find(|p| p.billet == Billet::MgGunner).unwrap();
            let a = w.persons.iter().find(|p| p.billet == Billet::MgAmmo && p.unit == g.unit).unwrap();
            assert!(g.kit.load.mates_ammo_kg > 10.0 && a.kit.load.crew_ammo_kg > 5.0, "the MG's boxes are carried by the crew");
        }
    }
    let (hm, hv, rm, rv) = (hm / hn, hv / hn, rm / rn, rv / rn);
    println!("heavy roles: {hm:.1} kg, VO2max {hv:.1}; riflemen: {rm:.1} kg, VO2max {rv:.1}");
    assert!(hm > rm + 2.0 && hv > rv + 1.0, "heavy roles {hm:.1} kg {hv:.1}, riflemen {rm:.1} kg {rv:.1}");
}

/// Rush drill (component, no kernel): a fresh man rushes at the speed his load allows. How long
/// until W' is spent; how many 5-s rushes with 25 s down between before fatigue passes 0.5; how
/// long fatigue takes to fall from 0.8 to 0.2 lying and standing.
#[test]
fn rush_drill() {
    let w = world("drill-squad-us", 1);
    let rifle = w.persons.iter().find(|p| p.billet == Billet::Rifleman).unwrap().clone();
    let bar = w.persons.iter().find(|p| p.billet == Billet::AutoRifleman).unwrap().clone();
    for (name, base) in [("rifleman", rifle), ("BAR gunner", bar)] {
        let speed = |p: &Person| 4.2 * speed_factor(p, Pace::Rush);
        // (1) one long rush: time to fatigue 0.5 and 0.9 (he slows as it rises)
        let mut p = base.clone();
        let (mut t, mut half) = (0.0, f64::NAN);
        while p.physio.fatigue < 0.9 && t < 900.0 { let v = speed(&p); let w = metabolic_w(&p, v, 0.0, false); book(&mut p.physio, w, 0.1); t += 0.1; if half.is_nan() && p.physio.fatigue >= 0.5 { half = t } }
        let long = t;
        // (2) bounds: 20 of 5 s up, then `down` s prone; fatigue after the last
        let bounds = |down: usize| {
            let mut p = base.clone();
            for _ in 0..20 {
                p.posture = Posture::Standing;
                let kj = physique::rise_work_kj(&p, speed(&p));
                physique::book_work(&mut p.physio, kj);
                for _ in 0..50 { let v = speed(&p); let w = metabolic_w(&p, v, 0.0, false); book(&mut p.physio, w, 0.1); }
                p.posture = Posture::Prone;
                for _ in 0..down * 10 { let w = metabolic_w(&p, 0.0, 0.0, false); book(&mut p.physio, w, 0.1); }
            }
            p.physio.fatigue
        };
        let (b25, b10) = (bounds(25), bounds(10));
        // (3) recovery
        let rec = |posture: Posture| { let mut p = base.clone(); p.posture = posture; p.physio.fatigue = 0.8; let mut t = 0.0; while p.physio.fatigue > 0.2 { let w = metabolic_w(&p, 0.0, 0.0, false); book(&mut p.physio, w, 0.1); t += 0.1; } t };
        let (lying, standing) = (rec(Posture::Prone), rec(Posture::Standing));
        println!("{name}: {:.0} kg, load {:.1} kg, VO2max {:.1}, W' {:.0} kJ, CP {:.0} W; rush {:.2} m/s at {:.0} W, rising into it {:.1} kJ: fatigue 0.5 after {half:.0} s, 0.9 after {long:.0} s; after 20 bounds of 5 s with 25 s down {b25:.2}, with 10 s down {b10:.2}; 0.8 -> 0.2 lying {lying:.0} s, standing {standing:.0} s",
            base.physio.mass_kg, base.kit.carried_kg, base.physio.vo2max, base.physio.w_prime_kj, physique::cp_w(&base.physio), speed(&base), metabolic_w(&base, speed(&base), 0.0, false), physique::rise_work_kj(&base, speed(&base)));
        assert!(lying < standing, "lying recovers faster");
        assert!((20.0..400.0).contains(&half), "a loaded run at the rush tires him in tens of seconds to minutes: {half}");
        assert!(b10 > b25, "shorter pauses tire more");
    }
}

/// March drill: a platoon with the approach-march load, 8 km in column at the walk (the
/// drill-march scenarios). The march rate should be FM 21-18's ~4.8 km/h on the move, the heavy
/// loads should spend more of their endurance and trail the column.
#[test]
fn march_drill() {
    let res: Vec<String> = std::thread::scope(|s| {
        let hs: Vec<_> = ["drill-march-us", "drill-march-ger"].into_iter().map(|name| s.spawn(move || {
            let sc = rb_sim::scenario::find(name).unwrap();
            rb_sim::pack::select_for(&sc).unwrap();
            let mut w = (sc.build)(&ScenarioConfig { seed: 1, ..Default::default() }, &(sc.terrain)());
            w.log.verbose = false;
            let ctrls = rb_sim::default_controllers(&w);
            let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
            sim.policy.enabled = false;
            let end = sc.objective;
            let leader = sim.w.unit_leader(sim.w.units[0].id).unwrap();
            let y0 = sim.w.person(leader).pos.y;
            let mut out = String::new();
            let mut at_hour: Option<Vec<(Billet, f64)>> = None;
            while sim.w.t < 9000.0 {
                sim.step();
                if at_hour.is_none() && sim.w.t >= 3600.0 {
                    let ly = sim.w.person(leader).pos.y;
                    at_hour = Some(sim.w.persons.iter().map(|p| (p.billet, ly - p.pos.y)).collect());
                }
                if sim.w.persons.iter().all(|p| p.pos.dist(end) < 60.0 || p.move_to.is_none() && p.pos.dist(end) < 120.0) { break }
            }
            let lt = sim.w.t;
            let km = (sim.w.person(leader).pos.y - y0) / 1000.0;
            let ps: Vec<&Person> = sim.w.persons.iter().collect();
            out += &format!("{name}: all in after {:.0} min ({:.2} km/h for the platoon over {km:.1} km)\n", lt / 60.0, km / (lt / 3600.0));
            let rows = [("load kg", by_role(&ps, &|p| p.kit.carried_kg)), ("mass kg", by_role(&ps, &|p| p.physio.mass_kg)), ("VO2max", by_role(&ps, &|p| p.physio.vo2max)),
                ("kJ/km", by_role(&ps, &|p| p.physio.energy_kj / km)), ("endurance", by_role(&ps, &|p| p.physio.endurance)), ("fatigue", by_role(&ps, &|p| p.physio.fatigue))];
            let behind = at_hour.unwrap();
            let mut bh: BTreeMap<String, (usize, f64)> = BTreeMap::new();
            for (b, d) in &behind { let e = bh.entry(format!("{b:?}")).or_default(); e.0 += 1; e.1 += d; }
            for v in bh.values_mut() { v.1 /= v.0 as f64; }
            for role in rows[0].1.keys() {
                out += &format!("  {role:<18}");
                for (h, r) in &rows { out += &format!(" {h} {:>6.2}", r[role].1); }
                out += &format!(" behind leader at 1 h {:>5.0} m\n", bh[role].1);
            }
            // The heavy roles spend more of their endurance than the riflemen.
            let e = &rows[4].1;
            let rifle = e["Rifleman"].1;
            let hv = e.iter().filter(|(k, _)| ["MgGunner", "MgAssistant", "MgAmmo", "AutoRifleman"].contains(&k.as_str())).map(|(_, v)| v.1).fold(0.0, f64::max);
            assert!(hv > rifle, "{name}: heavy roles' endurance {hv:.2} > riflemen's {rifle:.2}");
            let rate = km / (lt / 3600.0);
            assert!((3.0..6.0).contains(&rate), "{name}: march rate {rate:.2} km/h");
            out
        })).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for r in res { print!("{r}"); }
}

/// P9: energy, fatigue and endurance booked on the company march coarse (level of detail on)
/// agree with the same march man by man; every fidelity switch conserves them exactly
/// (`fidelity::invariants`, asserted at each switch).
#[test]
fn coarse_and_fine_book_the_same_energy_and_fatigue() {
    let run = |lod: bool| {
        let sc = rb_sim::scenario::find("march").unwrap();
        rb_sim::pack::select_for(&sc).unwrap();
        let w = (sc.build)(&ScenarioConfig { seed: 2, ..Default::default() }, &(sc.terrain)());
        let ctrls = rb_sim::default_controllers(&w);
        let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
        sim.policy.enabled = lod;
        while sim.w.t < 1500.0 { sim.step(); }
        let n = sim.w.persons.len() as f64;
        let s = |f: &dyn Fn(&Person) -> f64| sim.w.persons.iter().map(f).sum::<f64>() / n;
        (s(&|p| p.physio.energy_kj), s(&|p| p.physio.fatigue), s(&|p| p.physio.endurance), sim.lod.element_man_s, sim.stats.fidelity_switches)
    };
    let ((ec, fc, nc, el, sw), (ef, ff, nf, _, _)) = std::thread::scope(|s| { let a = s.spawn(|| run(true)); let b = s.spawn(|| run(false)); (a.join().unwrap(), b.join().unwrap()) });
    println!("coarse: energy {ec:.1} kJ, fatigue {fc:.4}, endurance {nc:.4} ({el:.0} element man-s, {sw} switches); fine: energy {ef:.1} kJ, fatigue {ff:.4}, endurance {nf:.4}");
    assert!(el > 10_000.0 && sw >= 3, "the march ran coarse ({el} man-s, {sw} switches)");
    assert!((ec / ef - 1.0).abs() < 0.03, "energy coarse {ec:.1} vs fine {ef:.1}");
    assert!((nc - nf).abs() < 0.02 + 0.05 * nf, "endurance coarse {nc:.4} vs fine {nf:.4}");
    assert!((fc - ff).abs() < 0.03, "fatigue coarse {fc:.4} vs fine {ff:.4}");
}
