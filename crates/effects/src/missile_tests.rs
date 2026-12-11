//! The laws of rb-effects `missile` (docs/49) against the measured or modelled values of the
//! source sheet (docs/42 §11).
use rb_core::body::{Cover, Mechanism, Region};
use rb_core::data::{Aim, Drag, Grade, Param, WeaponClass, WeaponExtra, WeaponType, WeaponTypeId};
use rb_core::person::Posture;
use rb_core::ports::{BallisticsModel, ShotRequest};
use rb_core::{PersonId, Rng, World, V2};

use crate::missile::{self, ArcTable};
use crate::PointMassBallistics;

fn p(v: f64, unit: &'static str) -> Param { Param::new(v, unit, Grade::D, "test fixture") }

/// A war bow and arrow by the numbers of Magier et al. 2017 (docs/42 §11.2): 96 g at 53 m/s,
/// Cd 1.1, a 12 mm arrow (the Mary Rose shafts, 12-13 mm).
fn bow(mass: f64, v0: f64) -> WeaponType {
    WeaponType {
        name: "test bow", class: WeaponClass::Rifle, bullet_kg: p(mass, "kg"), muzzle_v: p(v0, "m/s"), bc_g1: p(0.2, "lb/in2"),
        dispersion_mrad: p(10.0, "mrad"), capacity: 1, cyclic_rpm: p(0.0, "rpm"), min_interval_s: p(0.0, "s"), reload_s: p(10.0, "s"),
        mass_kg: p(2.5, "kg"), automatic: false, bipod: false, report_db: p(60.0, "dB"), battle_zero_m: p(100.0, "m"), tracer_ratio: 0.0,
        stoppage_per_round: p(0.0, "1/round"), cartridge_kg: p(mass, "kg"),
        extra: WeaponExtra { drag: Drag::Form { cd: 1.1, diameter_m: 0.012 }, aim: Aim::Elevation, calibre_mm: Some(p(12.0, "mm")), ..Default::default() },
    }
}

fn e(m: f64, v: f64) -> f64 { 0.5 * m * v * v }

/// Magier's Table 1 (96 g, 150 lbf, Cd 1.1; docs/42 §11.1): energy 130 J at 25 m, 118 at 100,
/// 106 at 200; descent 2.6, 11, 27 deg; flight 0.5, 2.0, 4.5 s; greatest range 250 m (fitted
/// by him at 43 deg). The sheet's war-arrow range: 210-270 m.
#[test]
fn arrow_flight_matches_the_sheet() {
    let w = bow(0.096, 53.0);
    let t = ArcTable::build(&w);
    for (r, ej, desc, tof) in [(25.0, 130.0, 2.6, 0.5), (100.0, 118.0, 11.0, 2.0), (200.0, 106.0, 27.0, 4.5)] {
        let got = e(0.096, t.speed(r));
        assert!((got - ej).abs() / ej < 0.05, "{r} m: {got:.0} J against {ej}");
        assert!((t.descent(r).to_degrees() - desc).abs() < 2.0, "{r} m: descent {:.1} deg against {desc}", t.descent(r).to_degrees());
        assert!((t.tof(r) - tof).abs() < 0.2, "{r} m: {:.2} s against {tof}", t.tof(r));
    }
    // 50 m: between the table's 25 and 100 m rows (126-128 J by its own law).
    let e50 = e(0.096, t.speed(50.0));
    assert!((118.0..=130.0).contains(&e50), "50 m: {e50:.0} J");
    let rmax = t.max_range_m();
    assert!((210.0..=270.0).contains(&rmax), "greatest range {rmax:.0} m");
    // the angle of the greatest range: Magier 43 deg; with drag below 45.
    assert!((38.0..45.5).contains(&t.el(rmax).to_degrees()), "{:.1} deg", t.el(rmax).to_degrees());
    // Speed lost near the bow: Magier's heavy arrow ~0.04 m/s per m in the first 25 m.
    let loss = (53.0 - t.speed(25.0)) / 25.0;
    assert!((0.02..0.07).contains(&loss), "{loss:.3} m/s per m");
}

/// The arc reaches its range: a launch at `el(r)` lands within 1 % of r (the table against the
/// height of the path, an independent integration).
#[test]
fn arc_lands_at_its_range() {
    let w = bow(0.080, 50.0);
    let t = missile::arc_table(&w);
    for r in [30.0, 100.0, 180.0, 220.0] {
        let el = t.el(r);
        assert!(missile::height_at(&w, el, r).abs() < 0.02 * r.max(50.0), "{r} m: {:.2}", missile::height_at(&w, el, r));
        assert!(missile::height_at(&w, el, r * 0.5) > 0.0);
    }
    // At 220 m an arrow of the 1415 pack rises more than 1 m over 2 m of the bow: over the head of
    // the man in front.
    assert!(missile::height_at(&w, t.el(220.0), 2.0) > 0.8);
    // At 20 m it stays within 0.2 m of the straight line: short shooting is direct.
    assert!(missile::height_at(&w, t.el(20.0), 2.0) < 0.2);
}

/// Spent by energy over frontal area (SKIN_ENERGY_DENSITY 0.1 J/mm^2): a 7.9 mm rifle bullet of
/// 9.7 g at ~32 m/s, a musket ball of 17.5 mm and 31 g at ~39 m/s, a 12 mm arrow of 80 g at
/// ~17 m/s; a projectile is never spent by this rule above the old 90 m/s floor unless it is very
/// light for its area.
#[test]
fn spent_by_energy_density() {
    let mut rifle = bow(0.0097, 853.0);
    rifle.extra = WeaponExtra::default();
    let mut musket = bow(0.031, 454.0);
    musket.extra = WeaponExtra { drag: Drag::Sphere { diameter_m: 0.0175 }, ..Default::default() };
    let arrow = bow(0.080, 50.0);
    let v = |w: &WeaponType| missile::skin_speed(w);
    assert!((v(&rifle) - 32.2).abs() < 0.5, "{}", v(&rifle));
    assert!((v(&musket) - 39.0).abs() < 0.5, "{}", v(&musket));
    assert!((v(&arrow) - 16.8).abs() < 0.5, "{}", v(&arrow));
    // the arrow is never spent in flight: it lands faster than 40 m/s at any range
    let t = missile::arc_table(&arrow);
    assert!(t.speed(t.max_range_m()) > 40.0);
}

#[test]
fn glance_rises_with_obliquity() {
    assert_eq!(missile::glance_p(30f64.to_radians()), 0.0);
    assert!((missile::glance_p(42.5f64.to_radians()) - 0.5).abs() < 1e-9);
    assert_eq!(missile::glance_p(52.6f64.to_radians()), 1.0);
}

fn plate(name: &'static str, regions: &[Region], stop: f64, rigid: bool) -> Cover {
    let mut bits = 0u16;
    for r in regions { bits |= 1 << Region::ALL.iter().position(|x| x == r).unwrap(); }
    Cover { name, regions: bits, coverage: 1.0, arc_rad: std::f64::consts::PI, stop_blade_j: stop, stop_missile_j: stop, rigid }
}

/// Share of arrows through: (plate 2 mm mild steel 175 J, plate 1 mm 55 J, mail and padding
/// 120 J, bare), by range, for the trunk struck at the arc's descent (docs/49 §6, drill 3).
fn through_shares(w: &WeaponType, r: f64, n: u64) -> [f64; 3] {
    let t = missile::arc_table(w);
    let ej = e(w.bullet_kg.v(), t.speed(r));
    let desc = t.descent(r);
    let mut out = [0.0; 3];
    for (k, cover) in [plate("breast", &[Region::Thorax], 175.0, true), plate("limb", &[Region::Thorax], 55.0, true), plate("mail", &[Region::Thorax], 120.0, false)].into_iter().enumerate() {
        let mut man = crate::tests::person(1, 1, V2::new(r, 0.0), Posture::Standing, None);
        man.facing = std::f64::consts::PI;
        man.body.cover = vec![cover];
        let through = (0..n).filter(|i| crate::body::through_cover_at(&man, Region::Thorax, Mechanism::Bullet, ej, V2::new(0.0, 0.0), desc, &mut Rng::stream(3, &[*i])).is_some()).count();
        out[k] = through as f64 / n as f64;
    }
    out
}

/// The sheet's key result (docs/42 §11): 2 mm plate stopped war arrows except at short range on
/// near-normal hits; 1 mm limb plate does not; mail over padding is a contest at short range.
#[test]
fn arrows_against_plate_mail_and_bare() {
    let w = bow(0.096, 53.0);
    let near = through_shares(&w, 25.0, 4000);
    let far = through_shares(&w, 200.0, 4000);
    eprintln!("through at 25 m: 2 mm {:.3}, 1 mm {:.3}, mail {:.3}; at 200 m: {:.3}, {:.3}, {:.3}", near[0], near[1], near[2], far[0], far[1], far[2]);
    assert!(near[0] > 0.0 && near[0] < 0.25, "2 mm at 25 m: {}", near[0]);
    assert_eq!(far[0], 0.0, "2 mm at 200 m");
    assert!(near[1] > 0.8 && far[1] > 0.6, "1 mm: {} {}", near[1], far[1]);
    assert!(far[1] < near[1], "the angle of descent takes from it at 200 m");
    assert!(near[2] > 0.3 && near[2] < 0.8, "mail and padding at 25 m: {}", near[2]);
    // with no obliquity the rule is the old one draw for draw
    let mut man = crate::tests::person(1, 1, V2::new(25.0, 0.0), Posture::Standing, None);
    man.body.cover = vec![plate("breast", &[Region::Thorax], 175.0, true)];
    for i in 0..200 {
        let a = crate::body::through_cover(&man, Region::Thorax, Mechanism::Bullet, 150.0, V2::ZERO, &mut Rng::stream(5, &[i]));
        let b = crate::body::through_cover_at(&man, Region::Thorax, Mechanism::Bullet, 150.0, V2::ZERO, 0.0, &mut Rng::stream(5, &[i]));
        assert_eq!(a, b);
    }
}

/// An archer standing at a butt (a man-sized mark standing): hits by range, the arrow's error in
/// range against its error in line. No practice records reached (docs/42 §11 "not reached"):
/// the values are the model's, printed for docs/49 §6, and only their order is tested.
fn butt_world(r: f64) -> World {
    let mut w = crate::tests::test_world();
    w.catalogue.weapons.push(bow(0.080, 50.0));
    let id = WeaponTypeId((w.catalogue.weapons.len() - 1) as u16);
    w.persons[0] = crate::tests::person(0, 0, V2::new(100.0, 200.0), Posture::Standing, Some(id));
    w.persons[1].pos = V2::new(100.0 + r, 200.0);
    w
}

#[test]
fn archer_at_the_butts() {
    let b = PointMassBallistics::new();
    let mut rates = vec![];
    for r in [50.0, 100.0, 200.0] {
        let w = butt_world(r);
        let t = w.person(PersonId(1));
        let req = ShotRequest { shooter: PersonId(0), aim: t.pos.with_z(1.0), aim_time_s: 5.0, rounds: 1, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 };
        let (mut hits, mut ends) = (0, vec![]);
        for i in 0..2000u64 {
            for o in b.fire(&w, &req, &mut Rng::stream(11, &[i])) {
                if o.hit.as_ref().is_some_and(|h| h.victim == PersonId(1)) { hits += 1 }
                if o.hit.is_none() { if let Some(e) = o.end { ends.push(e.xy() - V2::new(100.0, 200.0)); } }
            }
        }
        let n = ends.len() as f64;
        let mean_x = ends.iter().map(|d| d.x).sum::<f64>() / n;
        let sd = |f: &dyn Fn(&V2) -> f64, m: f64| (ends.iter().map(|d| (f(d) - m).powi(2)).sum::<f64>() / n).sqrt();
        let (sx, sy) = (sd(&|d| d.x, mean_x), sd(&|d| d.y, 0.0));
        eprintln!("butt at {r} m: hit {:.3}; falls at {mean_x:.1} m, sd in range {sx:.1} m, in line {sy:.1} m", hits as f64 / 2000.0);
        assert!(sx > sy, "{r} m: the error is in range ({sx:.1} m) more than in line ({sy:.1} m)");
        assert!((mean_x - r).abs() < 0.25 * r, "{r} m: falls at {mean_x:.1}");
        rates.push(hits as f64 / 2000.0);
    }
    assert!(rates[0] > rates[1] && rates[1] > rates[2], "{rates:?}");
}
