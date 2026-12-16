use rb_core::belief::Belief;
use rb_core::body::{Body, Consciousness, Mechanism, Region};
use rb_core::data::{Catalogue, Grade, Param, WeaponClass, WeaponType, WeaponTypeId};
use rb_core::events::{Event, EventLog};
use rb_core::org::Billet;
use rb_core::person::{Busy, Kit, Nerve, NerveState, Pace, Person, Physio, Posture, Skills, WeaponState};
use rb_core::ports::{BallisticsModel, BodyModel, Hit, ShotRequest};
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::world::{NoiseField, SideInfo};
use rb_core::{PersonId, Rng, Side, UnitId, World, V2, V3};

use crate::{flat_fire, PointMassBallistics, RegionalBody};

const M1: WeaponTypeId = WeaponTypeId(0);
const MG42: WeaponTypeId = WeaponTypeId(1);
const BAR_NO_BIPOD: WeaponTypeId = WeaponTypeId(2);

fn p(v: f64, unit: &'static str) -> Param { Param::new(v, unit, Grade::D, "test fixture") }

pub fn catalogue() -> Catalogue {
    Catalogue {
        weapons: vec![
            WeaponType {
                name: "M1 rifle", class: WeaponClass::Rifle,
                bullet_kg: p(0.0097, "kg"), muzzle_v: p(853.0, "m/s"), bc_g1: p(0.39, "lb/in^2"),
                dispersion_mrad: p(0.3, "mrad"), capacity: 8, cyclic_rpm: p(0.0, "rpm"),
                min_interval_s: p(0.5, "s"), reload_s: p(3.0, "s"), mass_kg: p(4.4, "kg"),
                automatic: false, bipod: false, report_db: p(157.0, "dB"), battle_zero_m: p(228.6, "m"), tracer_ratio: 0.0,
                stoppage_per_round: p(0.0, "1/round"), cartridge_kg: p(0.025, "kg"), extra: Default::default(),
            },
            WeaponType {
                name: "MG 42", class: WeaponClass::Gpmg,
                bullet_kg: p(0.0128, "kg"), muzzle_v: p(755.0, "m/s"), bc_g1: p(0.55, "lb/in^2"),
                dispersion_mrad: p(0.8, "mrad"), capacity: 50, cyclic_rpm: p(1200.0, "rpm"),
                min_interval_s: p(0.05, "s"), reload_s: p(6.0, "s"), mass_kg: p(11.6, "kg"),
                automatic: true, bipod: true, report_db: p(160.0, "dB"), battle_zero_m: p(0.0, "m"), tracer_ratio: 0.2,
                stoppage_per_round: p(0.0, "1/round"), cartridge_kg: p(0.025, "kg"), extra: Default::default(),
            },
            WeaponType {
                name: "BAR, bipod off", class: WeaponClass::Lmg,
                bullet_kg: p(0.00972, "kg"), muzzle_v: p(853.0, "m/s"), bc_g1: p(0.39, "lb/in^2"),
                dispersion_mrad: p(0.45, "mrad"), capacity: 20, cyclic_rpm: p(450.0, "rpm"),
                min_interval_s: p(0.13, "s"), reload_s: p(4.0, "s"), mass_kg: p(9.0, "kg"),
                automatic: true, bipod: false, report_db: p(157.0, "dB"), battle_zero_m: p(0.0, "m"), tracer_ratio: 0.0,
                stoppage_per_round: p(0.0, "1/round"), cartridge_kg: p(0.025, "kg"), extra: Default::default(),
            },
        ],
        throwables: vec![], ..Default::default()
    }
}

pub fn person(id: u32, side: u8, pos: V2, posture: Posture, weapon: Option<WeaponTypeId>) -> Person {
    rb_data::install_roles(None).expect("built-in role table"); // `Billet::traits` (medic)
    Person {
        id: PersonId(id), name: format!("p{id}"), side: Side(side), unit: UnitId(0), billet: Billet::Rifleman,
        pos, facing: 0.0, posture, vel: V2::ZERO, move_to: None, pace: Pace::Walk, rush_s: 0.0,
        body: Body::default(), nerve: Nerve::default(),
        skills: Skills { hold_mrad: 1.0, fieldcraft: 0.5, leadership: 0.3, training_months: 6.0, combat_days: 0.0 },
        kit: Kit { weapon: weapon.map(|ty| WeaponState { ty, loaded: 50, spare: 200, stoppage: false, sight_m: None }), grenades: 2, smoke_grenades: 1, grenade_type: None, smoke_type: None, carried_kg: 25.0, load: Default::default(), first_aid_dressings: 1, second: None, radio: None },
        physio: Physio::new(75.0),
        busy: Busy::Free, aim: None, last_shot_t: -1e9, watch: None, belief: Belief::default(), carrying: None, out_of_action: false,
    }
}

/// Flat 2000 x 400 m field: person 0 prone with an M1 at (100, 200) facing east,
/// person 1 standing with an MG 42 at (400, 200) facing west.
pub fn test_world() -> World {
    let mut target = person(1, 1, V2::new(400.0, 200.0), Posture::Standing, Some(MG42));
    target.facing = std::f64::consts::PI;
    World {
        t: 0.0, tick: 0, dt: 0.1, seed: 42,
        terrain: Terrain::flat(2000.0, 400.0, 2.0),
        catalogue: catalogue(),
        sides: vec![SideInfo { name: "US".into() }, SideInfo { name: "DE".into() }],
        persons: vec![person(0, 0, V2::new(100.0, 200.0), Posture::Prone, Some(M1)), target],
        units: vec![],
        noise: NoiseField { ambient_db: 40.0, recent: vec![], memory_s: 2.0 },
        log: EventLog::default(),
        initial_positions: Default::default(), next_msg: 0,
        wind: V2::ZERO,
        smoke: vec![],
        thrown: vec![],
        blank_fire: false,
        fires: vec![],
        light: Default::default(), weather: Default::default(), platforms: vec![], aboard: vec![], phones: vec![], riders: vec![], eng: Default::default(), arrivals: Default::default(), missiles: Default::default(),
    }
}

/// Counts summed over independent Monte Carlo trials `0..n` (each with its own random stream),
/// on all cores: the same sums as a sequential loop.
fn par_count<const K: usize>(n: u64, f: impl Fn(u64) -> [i32; K] + Sync) -> [i32; K] {
    let threads = std::thread::available_parallelism().map_or(4, |t| t.get()) as u64;
    std::thread::scope(|s| {
        let parts: Vec<_> = (0..threads).map(|k| { let f = &f; s.spawn(move || (k..n).step_by(threads as usize).fold([0; K], |mut acc, i| { for (a, x) in acc.iter_mut().zip(f(i)) { *a += x } acc })) }).collect();
        parts.into_iter().fold([0; K], |mut acc, h| { for (a, x) in acc.iter_mut().zip(h.join().unwrap()) { *a += x } acc })
    })
}

fn aim_at(w: &World, shooter: u32, target: u32, aim_time_s: f64, rounds: u32) -> ShotRequest {
    let t = w.person(PersonId(target));
    ShotRequest { shooter: PersonId(shooter), aim: t.pos.with_z(t.posture.top_m() * 0.5), aim_time_s, rounds, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 }
}

fn hit_rate(w: &World, req: &ShotRequest, n: u64, victim: u32) -> f64 {
    let b = PointMassBallistics::new();
    let mut hits = 0;
    for i in 0..n {
        let mut rng = Rng::stream(7, &[i]);
        for o in b.fire(w, req, &mut rng) {
            if o.hit.as_ref().is_some_and(|h| h.victim == PersonId(victim)) { hits += 1 }
        }
    }
    hits as f64 / (n as f64 * req.rounds as f64)
}

#[test]
fn m2_ball_time_of_flight_and_drop() {
    let cat = catalogue();
    let m1 = cat.weapon(M1);
    let f = flat_fire(m1, 500.0);
    println!("500 m: tof {:.3} s, drop {:.2} m, v {:.0} m/s", f.tof_s, f.drop_m, f.velocity);
    assert!((0.6..0.8).contains(&f.tof_s), "tof {}", f.tof_s);
    assert!((1.8..3.0).contains(&f.drop_m), "drop {}", f.drop_m);
    assert!((450.0..650.0).contains(&f.velocity), "v {}", f.velocity);
    // 100 m: about 0.12 s, velocity loss of order 70 m/s.
    let f1 = flat_fire(m1, 100.0);
    assert!((0.11..0.13).contains(&f1.tof_s), "tof100 {}", f1.tof_s);
    assert!((760.0..800.0).contains(&f1.velocity), "v100 {}", f1.velocity);
    // Step convergence.
    let fine = crate::ballistics::flat_fire_step(m1, 500.0, 1.0);
    assert!((fine.tof_s - f.tof_s).abs() / fine.tof_s < 0.005);
    assert!((fine.drop_m - f.drop_m).abs() / fine.drop_m < 0.01);
}

#[test]
fn hit_probability_falls_with_range() {
    let mut w = test_world();
    let mut last = 1.0;
    let mut curve = vec![];
    for r in [100.0, 200.0, 300.0, 400.0, 500.0, 600.0] {
        w.persons[1].pos = V2::new(100.0 + r, 200.0);
        let req = aim_at(&w, 0, 1, 6.0, 1);
        let ph = hit_rate(&w, &req, 3000, 1);
        curve.push((r, ph));
        assert!(ph <= last + 0.03, "not monotone at {r}: {ph} after {last}");
        last = ph;
    }
    println!("P(hit) prone trained vs standing man: {curve:?}");
    assert!(curve[0].1 > 0.9, "100 m: {}", curve[0].1);
    assert!(curve[4].1 < 0.4, "500 m: {}", curve[4].1);
    assert!(curve[5].1 < 0.3, "600 m: {}", curve[5].1);
}

#[test]
fn posture_and_suppression_reduce_hits() {
    let mut w = test_world();
    w.persons[1].pos = V2::new(400.0, 200.0);
    let base = hit_rate(&w, &aim_at(&w, 0, 1, 6.0, 1), 2000, 1);
    // Prone target.
    let mut wp = w.clone();
    wp.persons[1].posture = Posture::Prone;
    let prone = hit_rate(&wp, &aim_at(&wp, 0, 1, 6.0, 1), 2000, 1);
    // Standing snap shot.
    let mut ws = w.clone();
    ws.persons[0].posture = Posture::Standing;
    let snap = hit_rate(&ws, &aim_at(&ws, 0, 1, 0.3, 1), 2000, 1);
    // Suppressed and pinned shooter.
    let mut wsup = w.clone();
    wsup.persons[0].nerve.suppression = 5.0;
    wsup.persons[0].nerve.state = NerveState::Pinned;
    let sup = hit_rate(&wsup, &aim_at(&wsup, 0, 1, 6.0, 1), 2000, 1);
    println!("300 m: base {base:.3} prone-target {prone:.3} standing-snap {snap:.3} suppressed {sup:.3}");
    assert!(prone < base * 0.6);
    assert!(snap < base * 0.4);
    assert!(sup < base * 0.15);
}

#[test]
fn deterministic_for_same_stream() {
    let mut w = test_world();
    // MG 42 gunner prone firing a burst at the rifleman.
    w.persons[1].posture = Posture::Prone;
    let req = aim_at(&w, 1, 0, 3.0, 20);
    let b = PointMassBallistics::new();
    let a = format!("{:?}", b.fire(&w, &req, &mut Rng::stream(1, &[2, 3])));
    let c = format!("{:?}", PointMassBallistics::new().fire(&w, &req, &mut Rng::stream(1, &[2, 3])));
    let d = format!("{:?}", b.fire(&w, &req, &mut Rng::stream(1, &[2, 4])));
    assert_eq!(a, c);
    assert_ne!(a, d);
    let g1 = format!("{:?}", b.grenade(&w, PersonId(0), V2::new(120.0, 200.0), &mut Rng::stream(5, &[1])));
    let g2 = format!("{:?}", b.grenade(&w, PersonId(0), V2::new(120.0, 200.0), &mut Rng::stream(5, &[1])));
    assert_eq!(g1, g2);
}

#[test]
fn near_misses_reported_and_shooter_excluded() {
    let mut w = test_world();
    // A file of men near the line of fire, 2..9 m off it, and one 30 m off.
    for (k, off) in [2.0, 5.0, 9.0, 30.0].iter().enumerate() {
        w.persons.push(person(2 + k as u32, 1, V2::new(300.0, 200.0 + off), Posture::Standing, None));
    }
    w.persons[1].pos = V2::new(400.0, 200.0);
    w.persons[1].posture = Posture::Prone; // hard to hit: most rounds pass
    let req = aim_at(&w, 0, 1, 6.0, 1);
    let b = PointMassBallistics::new();
    let mut seen = [0u32; 6];
    let mut supersonic = 0;
    let mut total_near = 0;
    for i in 0..200 {
        for o in b.fire(&w, &req, &mut Rng::stream(3, &[i])) {
            for (who, miss, sup) in &o.near {
                assert!(*miss < 10.0);
                assert_ne!(*who, PersonId(0));
                if let Some(h) = &o.hit { assert_ne!(h.victim, *who) }
                seen[who.0 as usize] += 1;
                total_near += 1;
                if *sup { supersonic += 1 }
            }
        }
    }
    println!("near-miss counts by person: {seen:?}");
    assert_eq!(seen[0], 0);
    assert!(seen[2] > 170 && seen[3] > 170 && seen[4] > 170);
    assert_eq!(seen[5], 0);
    assert!(supersonic as f64 > 0.9 * total_near as f64); // M2 ball still supersonic at 300 m
}

#[test]
fn walls_stop_or_slow() {
    let mut w = test_world();
    w.persons[1].pos = V2::new(300.0, 200.0);
    let wall = |m: Material, th: f64| Wall { a: V2::new(290.0, 150.0), b: V2::new(290.0, 250.0), height_m: 2.5, thickness_m: th, material: m };
    let req = aim_at(&w, 0, 1, 6.0, 1);
    let open = hit_rate(&w, &req, 500, 1);
    let mut stone = w.clone();
    stone.terrain.walls.push(wall(Material::Stone, 0.5));
    let behind_stone = hit_rate(&stone, &req, 500, 1);
    // Hedges: what stops or turns a round is the wood in them (rb-core `HedgeWood`). A thin
    // trimmed hedge lets most through; a bocage hedge stops or turns a good share.
    let behind = |kind: &str, th: f64| {
        let mut h = w.clone();
        h.terrain.hedge = rb_core::terrain::HedgeWood::kind(kind).unwrap();
        h.terrain.walls.push(wall(Material::Hedge, th));
        hit_rate(&h, &req, 500, 1)
    };
    let (thin, field, bocage) = (behind("trimmed", 0.3), behind("field", 1.0), behind("bocage", 1.5));
    println!("open {open:.3} stone {behind_stone:.3} hedge: thin trimmed {thin:.3}, field 1 m {field:.3}, bocage 1.5 m {bocage:.3}");
    assert_eq!(behind_stone, 0.0);
    assert!(thin > 0.75 * open, "a thin hedge stops little");
    assert!(bocage < 0.75 * open && bocage > 0.2 * open, "a bocage hedge stops or turns a good share, not all");
    assert!(thin > field && field > bocage);
}

#[test]
fn grenade_lethal_radius_plausible() {
    let mut w = test_world();
    w.persons[1].posture = Posture::Standing;
    let b = PointMassBallistics::new();
    let body = RegionalBody::new();
    let n = 2000;
    let mut table = vec![];
    for r in [1.5, 3.0, 5.0, 10.0, 20.0] {
        let (mut hit, mut down) = (0, 0);
        for i in 0..n {
            let mut rng = Rng::stream(11, &[r as u64, i]);
            let at = w.persons[1].pos + V2::new(-r, 0.0);
            let outs = b.detonate(&w, PersonId(0), at, &mut rng);
            let mut wi = w.clone();
            let mut any = false;
            for o in &outs {
                if let Some(h) = &o.hit {
                    if h.victim == PersonId(1) {
                        any = true;
                        assert_eq!(h.mechanism, Mechanism::Fragment);
                        assert!(h.energy_j > 0.0 && h.energy_j <= 400.0);
                        body.apply_hit(&mut wi, h, &mut rng);
                    }
                }
            }
            if any { hit += 1 }
            if wi.persons[1].is_casualty() { down += 1 }
        }
        table.push((r, hit as f64 / n as f64, down as f64 / n as f64));
    }
    println!("grenade (r, P(hit), P(casualty at once)): {table:?}");
    assert!(table[0].1 > 0.95 && table[0].2 > 0.6, "1.5 m: {:?}", table[0]);
    assert!(table[2].1 > 0.4 && table[2].1 < 0.8, "5 m: {:?}", table[2]);
    assert!(table[3].2 < 0.15, "10 m: {:?}", table[3]);
    assert_eq!(table[4].1, 0.0);
    // Thrown grenade: lands within a few metres of a 20 m aim point, never beyond max range.
    let aim = w.persons[0].pos + V2::new(20.0, 0.0);
    let mut w2 = w.clone();
    w2.persons[0].posture = Posture::Standing;
    let mut err = 0.0;
    for i in 0..500 {
        let (land, _) = b.grenade(&w2, PersonId(0), aim, &mut Rng::stream(12, &[i]));
        err += land.dist(aim);
    }
    let mean = err / 500.0;
    assert!((1.5..6.0).contains(&mean), "mean landing error {mean}");
    let (far, _) = b.grenade(&w2, PersonId(0), w2.persons[0].pos + V2::new(200.0, 0.0), &mut Rng::stream(13, &[0]));
    assert!(far.dist(w2.persons[0].pos) < 50.0);
    // A prone man behind a stone wall is shielded.
    let mut w3 = w.clone();
    w3.persons[1].posture = Posture::Prone;
    w3.terrain.walls.push(Wall { a: V2::new(398.0, 190.0), b: V2::new(398.0, 210.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    let outs = b.detonate(&w3, PersonId(0), V2::new(396.0, 200.0), &mut Rng::stream(14, &[0]));
    assert!(outs.iter().all(|o| o.hit.as_ref().is_none_or(|h| h.victim != PersonId(1))));
}

fn hit(region: Region, energy_j: f64) -> Hit {
    Hit { shooter: PersonId(0), victim: PersonId(1), region, mechanism: Mechanism::Bullet, energy_j, velocity: 700.0, range_m: 200.0 }
}

#[test]
fn wounds_by_region() {
    let w0 = test_world();
    let body = RegionalBody::new();
    let n = 2000;
    let [dead_head, incap_thorax, incap_leg] = par_count(n, |i| {
        let mut rng = Rng::stream(21, &[i]);
        let mut w = w0.clone();
        body.apply_hit(&mut w, &hit(Region::Head, 3000.0), &mut rng);
        let dead_head = w.persons[1].body.dead as i32;
        let mut w = w0.clone();
        body.apply_hit(&mut w, &hit(Region::Thorax, 3000.0), &mut rng);
        let incap_thorax = w.persons[1].is_casualty() as i32;
        let mut w = w0.clone();
        body.apply_hit(&mut w, &hit(Region::LegL, 3000.0), &mut rng);
        assert!(w.persons[1].body.capacities.mobility < 1.0);
        [dead_head, incap_thorax, (w.persons[1].body.consciousness == Consciousness::Unconscious) as i32]
    });
    let f = |k: i32| k as f64 / n as f64;
    println!("head dead {:.2} thorax casualty {:.2} leg unconscious {:.2}", f(dead_head), f(incap_thorax), f(incap_leg));
    // AIS 6 on the head: 0.36 (docs/17 §3; was 0.40 before 2026-12-09).
    assert!(f(dead_head) > 0.3);
    assert!(f(incap_thorax) > 0.5);
    assert!(f(incap_leg) < 0.05);
    // Events are written.
    let mut w = w0.clone();
    body.apply_hit(&mut w, &hit(Region::ArmR, 2500.0), &mut Rng::stream(1, &[1]));
    assert!(matches!(w.log.events[0], Event::Wounded { who: PersonId(1), region: Region::ArmR, .. }));
}

/// Severity follows the wounding agent inside a vehicle (docs/65 §65.18.2): a man struck in the
/// trunk by a shot or jet is mostly killed, the ammunition exploding round him mostly kills, a
/// burn does not bleed and seldom puts him down at once.
#[test]
fn wounds_by_agent_inside_a_vehicle() {
    let w0 = test_world();
    let body = RegionalBody::new();
    let n = 2000;
    let with = |region, mechanism, energy_j| Hit { mechanism, ..hit(region, energy_j) };
    let [shot_dead, blast_dead, burn_bled, burn_down] = par_count(n, |i| {
        let mut rng = Rng::stream(22, &[i]);
        let mut w = w0.clone();
        body.apply_hit(&mut w, &with(Region::Thorax, Mechanism::Shot, 20000.0), &mut rng);
        let shot = w.persons[1].body.dead as i32;
        let mut w = w0.clone();
        body.apply_hit(&mut w, &with(Region::Abdomen, Mechanism::Blast, 3000.0), &mut rng);
        let blast = w.persons[1].body.dead as i32;
        let mut w = w0.clone();
        body.apply_hit(&mut w, &with(Region::LegL, Mechanism::Burn, 200.0), &mut rng);
        let b = &w.persons[1].body;
        [shot, blast, b.wounds.iter().any(|wd| wd.bleed_ml_s > 0.0) as i32, (!b.dead && w.persons[1].is_casualty()) as i32]
    });
    let f = |k: i32| k as f64 / n as f64;
    println!("shot thorax dead {:.2} blast dead {:.2} burn bled {:.2} burn down {:.2}", f(shot_dead), f(blast_dead), f(burn_bled), f(burn_down));
    assert!(f(shot_dead) > 0.7);
    assert!(f(blast_dead) > 0.75);
    assert_eq!(burn_bled, 0);
    assert!(f(burn_down) < 0.3);
}

#[test]
fn bleeding_kills_and_dressing_helps_limbs() {
    let body = RegionalBody::new();
    // A severe femoral wound, untreated: dies within minutes.
    let mut w = test_world();
    w.persons[1].body.wounds.push(rb_core::body::Wound { region: Region::LegL, mechanism: Mechanism::Bullet, ais: 4, bleed_ml_s: 10.0, haemostasis: 0.0, inflicted_at: 0.0, energy_j: 3000.0, dressed: false });
    let mut wt = w.clone();
    let mut t_unc = None;
    while !w.persons[1].body.dead && w.t < 3600.0 {
        w.t += 1.0; w.tick += 1;
        body.physiology(&mut w, 1.0);
        if t_unc.is_none() && w.persons[1].body.consciousness == Consciousness::Unconscious { t_unc = Some(w.t) }
    }
    println!("untreated 10 ml/s: unconscious at {t_unc:?} s, dead at {:?} s", w.persons[1].body.died_at);
    assert!(w.persons[1].body.dead);
    let td = w.persons[1].body.died_at.unwrap();
    // ~400 s: the flow falls with the pressure past 15 % loss (`perfusion`, docs/17 §3).
    assert!((200.0..500.0).contains(&td));
    assert!(w.log.events.iter().any(|e| matches!(e, Event::Died { who: PersonId(1), .. })));

    // Buddy (person 0) moves up and dresses it.
    wt.persons[0].pos = wt.persons[1].pos + V2::new(1.0, 0.0);
    for _ in 0..60 {
        body.treat(&mut wt, PersonId(0), PersonId(1), 1.0);
        wt.t += 1.0; wt.tick += 1;
        body.physiology(&mut wt, 1.0);
    }
    let h = wt.persons[1].body.wounds[0].haemostasis;
    assert!((0.7..=0.8).contains(&h), "haemostasis {h}");
    assert_eq!(wt.persons[0].kit.first_aid_dressings, 0);
    assert_eq!(wt.persons[1].kit.first_aid_dressings, 1);
    // A thorax wound dressed reaches only ~0.2.
    let mut wt2 = test_world();
    wt2.persons[0].pos = wt2.persons[1].pos;
    wt2.persons[1].body.wounds.push(rb_core::body::Wound { region: Region::Thorax, mechanism: Mechanism::Bullet, ais: 4, bleed_ml_s: 10.0, haemostasis: 0.0, inflicted_at: 0.0, energy_j: 3000.0, dressed: false });
    for _ in 0..120 { body.treat(&mut wt2, PersonId(0), PersonId(1), 1.0) }
    assert!(wt2.persons[1].body.wounds[0].haemostasis <= 0.2 + 1e-9);
}

/// ORO-T-160 p. 21 (grade B): 5-round bursts of an automatic weapon fired from the shoulder at a
/// man-size silhouette put no second round on it at 100 yd, nor at 50 yd; inside ~15 yd a burst
/// still puts several rounds into a man ("at ranges of 50 yd or less, multiple hits become
/// probable"). On the bipod the same gun keeps its burst together (beaten zone of a few mils).
#[test]
fn shoulder_burst_puts_one_round_on_a_man() {
    // Bursts with a hit, bursts with two or more, at the range given; a BAR without its bipod
    // fired kneeling, or the MG 42 fixture prone on its bipod, at a kneeling man (~1.15 m, about
    // the Type E silhouette).
    let trial = |range_m: f64, prone: bool| -> [i32; 2] {
        let mut w = test_world();
        w.persons[1].posture = if prone { Posture::Prone } else { Posture::Kneeling };
        if !prone { w.persons[1].kit.weapon.as_mut().unwrap().ty = BAR_NO_BIPOD; }
        w.persons[0].posture = Posture::Kneeling;
        w.persons[0].pos = V2::new(400.0 + range_m, 200.0);
        let req = aim_at(&w, 1, 0, 3.0, 5);
        let b = PointMassBallistics::new();
        par_count(400, |i| {
            let n = b.fire(&w, &req, &mut Rng::stream(53, &[i])).iter().filter(|o| o.hit.as_ref().is_some_and(|h| h.victim == PersonId(0))).count();
            [(n >= 1) as i32, (n >= 2) as i32]
        })
    };
    let [h100, m100] = trial(91.4, false);
    let [h50, m50] = trial(45.7, false);
    let [h10, m10] = trial(9.1, false);
    let [hb, mb] = trial(91.4, true);
    println!("shoulder: 100 yd {m100}/{h100}, 50 yd {m50}/{h50}, 10 yd {m10}/{h10} bursts with 2+ hits / with a hit; bipod 100 yd {mb}/{hb}");
    assert!(h100 > 40 && (m100 as f64) < 0.05 * h100 as f64);
    assert!((m50 as f64) < 0.10 * h50 as f64);
    assert!((m10 as f64) > 0.5 * h10 as f64);
    assert!((mb as f64) > 0.3 * hb as f64);
}

#[test]
fn mg_burst_beaten_zone_and_speed() {
    let mut w = test_world();
    w.persons[1].posture = Posture::Prone;
    w.persons[0].posture = Posture::Standing;
    w.persons[0].pos = V2::new(900.0, 200.0); // 500 m from the MG
    let req = ShotRequest { shooter: PersonId(1), aim: V3::new(900.0, 200.0, 0.875), aim_time_s: 3.0, rounds: 10, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 };
    let b = PointMassBallistics::new();
    let start = std::time::Instant::now();
    let mut rounds = 0;
    let mut hits = 0;
    let mut near = 0;
    for i in 0..300 {
        for o in b.fire(&w, &req, &mut Rng::stream(31, &[i])) {
            rounds += 1;
            if o.hit.is_some() { hits += 1 }
            near += o.near.len();
        }
    }
    let el = start.elapsed();
    println!("MG 42 at 500 m: {rounds} rounds, {hits} hits, {near} near misses, {:.1} us/round", el.as_secs_f64() * 1e6 / rounds as f64);
    assert!(hits > 0 && hits < rounds / 2);
    assert!(near > rounds / 2);
}


#[test]
fn fire_through_many_walls_speed() {
    // Bocage-like clutter: 40 hedges across the line of fire and 200 walls elsewhere on the map.
    let mut w = test_world();
    for k in 0..40 {
        let x = 120.0 + 8.0 * k as f64;
        w.terrain.walls.push(Wall { a: V2::new(x, 150.0), b: V2::new(x, 250.0), height_m: 2.0, thickness_m: 0.3, material: Material::Hedge });
    }
    for k in 0..200 {
        let x = 700.0 + 6.0 * k as f64;
        w.terrain.walls.push(Wall { a: V2::new(x, 0.0), b: V2::new(x, 100.0), height_m: 1.5, thickness_m: 0.5, material: Material::Stone });
    }
    w.persons[1].posture = Posture::Prone;
    let req = ShotRequest { shooter: PersonId(1), aim: V3::new(100.0, 200.0, 0.2), aim_time_s: 3.0, rounds: 10, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 };
    let b = PointMassBallistics::new();
    let start = std::time::Instant::now();
    let (mut rounds, mut hits) = (0, 0);
    for i in 0..300 {
        for o in b.fire(&w, &req, &mut Rng::stream(41, &[i])) {
            rounds += 1;
            if o.hit.is_some() { hits += 1 }
        }
    }
    let el = start.elapsed();
    println!("MG 42 through 40 hedges (240 walls on map): {rounds} rounds, {hits} hits, {:.1} us/round", el.as_secs_f64() * 1e6 / rounds as f64);
    assert!(rounds == 3000);
}

#[test]
fn first_crossing_matches_terrain_crossings() {
    // Hilly ground and a dense random wall field; segments along random rays.
    let mut w = test_world();
    for (k, h) in w.terrain.height_m.iter_mut().enumerate() { *h = (2.0 * ((k % 1001) as f64 * 0.013).sin() + 1.5 * ((k / 1001) as f64 * 0.05).cos()) as f32 }
    let mut rng = Rng::stream(77, &[0]);
    for _ in 0..300 {
        let a = V2::new(rng.range(0.0, 2000.0), rng.range(0.0, 400.0));
        let b = a + V2::from_angle(rng.range(0.0, 6.3)) * rng.range(1.0, 30.0);
        let mats = [Material::Stone, Material::Hedge, Material::Timber, Material::Earth];
        w.terrain.walls.push(Wall { a, b, height_m: rng.range(0.5, 3.0), thickness_m: rng.range(0.1, 1.0), material: mats[rng.below(4)] });
    }
    let mut checked = 0;
    for _ in 0..5000 {
        let o = V2::new(rng.range(0.0, 2000.0), rng.range(0.0, 400.0));
        let d = V2::from_angle(rng.range(0.0, 6.3));
        let mut walls = vec![];
        crate::ballistics::build_walls(&w, o, d, 1500.0, &mut walls);
        let s0 = rng.range(0.0, 200.0);
        let s1 = s0 + rng.range(1.0, 30.0);
        let g = |s: f64| w.ground_at(o + d * s);
        let a = (o + d * s0).with_z(g(s0) + rng.range(-0.5, 3.0));
        let b = (o + d * s1).with_z(g(s1) + rng.range(-0.5, 3.0));
        let fast = crate::ballistics::first_crossing(&w, a, b, &walls, s0, s1);
        let slow = w.terrain.crossings(a, b).first().copied();
        assert_eq!(format!("{fast:?}"), format!("{slow:?}"), "segment {a:?} -> {b:?}");
        if slow.is_some() { checked += 1 }
    }
    assert!(checked > 500, "only {checked} segments crossed anything");
}

#[test]
fn clotting_raises_haemostasis_and_dressing_is_flagged() {
    let body = RegionalBody::new();
    let mut w = test_world();
    w.persons[1].body.wounds.push(rb_core::body::Wound { region: Region::ArmL, mechanism: Mechanism::Fragment, ais: 2, bleed_ml_s: 0.5, haemostasis: 0.0, inflicted_at: 0.0, energy_j: 100.0, dressed: false });
    for _ in 0..600 { body.physiology(&mut w, 1.0) }
    let wd = &w.persons[1].body.wounds[0];
    assert!((wd.haemostasis - (1.0 - (-2.0f64).exp())).abs() < 1e-6, "haemostasis {}", wd.haemostasis);
    assert_eq!(wd.bleed_ml_s, 0.5);
    assert!(!wd.dressed);
    // Clotted beyond what a dressing would reach: nothing to treat, no dressing used.
    w.persons[0].pos = w.persons[1].pos;
    body.treat(&mut w, PersonId(0), PersonId(1), 1.0);
    assert_eq!(w.persons[0].kit.first_aid_dressings, 1);
    // A fresh wound is dressed once, however long the treatment.
    w.persons[1].body.wounds.push(rb_core::body::Wound { region: Region::LegR, mechanism: Mechanism::Bullet, ais: 3, bleed_ml_s: 3.0, haemostasis: 0.0, inflicted_at: 0.0, energy_j: 3000.0, dressed: false });
    for _ in 0..30 { body.treat(&mut w, PersonId(0), PersonId(1), 1.0) }
    assert!(w.persons[1].body.wounds[1].dressed);
    assert_eq!(w.persons[0].kit.first_aid_dressings, 0);
    assert_eq!(w.persons[1].kit.first_aid_dressings, 1);
}

// ---------------------------------------------------------------- dug positions (core Excavation)

/// Person 1 at (400, 200) in a foxhole (no cover) facing west; person 0, an M1 rifleman, prone
/// at (300, 200).
fn foxhole_world(target_posture: Posture) -> World {
    let mut w = test_world();
    w.terrain.excavations.push(rb_core::terrain::Excavation::foxhole(V2::new(400.0, 200.0), 0.0));
    w.persons[0].pos = V2::new(300.0, 200.0);
    w.persons[1].posture = target_posture;
    w.persons[1].kit.weapon = Some(WeaponState { ty: M1, loaded: 8, spare: 80, stoppage: false, sight_m: None });
    w
}

fn hits_on(w: &World, req: &ShotRequest, n: u64, victim: u32) -> Vec<Region> {
    let b = PointMassBallistics::new();
    let mut out = vec![];
    for i in 0..n {
        let mut rng = Rng::stream(21, &[i]);
        for o in b.fire(w, req, &mut rng) {
            if let Some(h) = o.hit.filter(|h| h.victim == PersonId(victim)) { out.push(h.region) }
        }
    }
    out
}

#[test]
fn a_man_standing_in_a_foxhole_is_hit_only_in_head_shoulders_and_arms() {
    let w = foxhole_world(Posture::Standing);
    let (lo, hi) = w.exposed_span(&w.persons[1]);
    assert!((hi - lo - 0.40).abs() < 1e-6, "head and shoulders show: {lo}..{hi}");
    // aimed at what shows, 100 m
    let req = ShotRequest { shooter: PersonId(0), aim: V2::new(400.0, 200.0).with_z(lo + 0.6 * (hi - lo)), aim_time_s: 3.0, rounds: 1, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 };
    let regions = hits_on(&w, &req, 3000, 1);
    assert!(regions.len() > 30, "hittable: {}", regions.len());
    assert!(regions.iter().all(|r| matches!(r, Region::Head | Region::Neck | Region::Thorax | Region::ArmL | Region::ArmR)), "{regions:?}");
    assert!(regions.iter().filter(|r| matches!(r, Region::Head | Region::Neck)).count() * 4 > regions.len(), "mostly head: {regions:?}");
    // the same man standing in the open, aimed at his chest, is hit far more often
    let mut open = w.clone();
    open.terrain.excavations.clear();
    let req2 = ShotRequest { aim: V2::new(400.0, 200.0).with_z(0.6 * 1.75), ..req };
    let n_open = hits_on(&open, &req2, 3000, 1).len();
    // (at 100 m a good prone shot still hits a head-and-shoulders target half the time)
    assert!(n_open as f64 > 1.4 * regions.len() as f64, "open {n_open} vs foxhole {}", regions.len());
}

#[test]
fn crouched_in_a_foxhole_he_cannot_be_hit_from_the_front() {
    let w = foxhole_world(Posture::Kneeling);
    let (lo, hi) = w.exposed_span(&w.persons[1]);
    assert!(lo >= hi, "nothing shows: {lo}..{hi}");
    for z in [-0.5, 0.0, 0.2, 0.5] {
        let req = ShotRequest { shooter: PersonId(0), aim: V2::new(400.0, 200.0).with_z(z), aim_time_s: 3.0, rounds: 1, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 };
        assert!(hits_on(&w, &req, 1500, 1).is_empty(), "hit crouched, aim z {z}");
    }
    // nor by an MG 42 burst from 100 m
    let mut w2 = w.clone();
    w2.persons[0].kit.weapon = Some(WeaponState { ty: MG42, loaded: 50, spare: 200, stoppage: false, sight_m: None });
    let req = ShotRequest { shooter: PersonId(0), aim: V2::new(400.0, 200.0).with_z(0.1), aim_time_s: 2.0, rounds: 10, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 };
    assert!(hits_on(&w2, &req, 300, 1).is_empty());
}

#[test]
fn rested_in_a_fire_position_he_shoots_closer_than_standing_in_the_open() {
    // the man in the hole (person 1) shoots back at a standing target at 100 m
    let mut w = foxhole_world(Posture::Standing);
    w.persons[0].posture = Posture::Standing;
    let req = ShotRequest { shooter: PersonId(1), aim: V2::new(300.0, 200.0).with_z(1.0), aim_time_s: 3.0, rounds: 1, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 };
    let rested = hit_rate(&w, &req, 3000, 0);
    let mut open = w.clone();
    open.terrain.excavations.clear();
    let offhand = hit_rate(&open, &req, 3000, 0);
    assert!(rested > offhand * 1.3, "rested {rested} vs off-hand {offhand}");
}

/// A crouched man in a straight trench along y = 200 at x = 400; grenades burst in the trench
/// 2 m along it, or on the ground 2.5 m beside it (beyond the cut and its parapet).
#[test]
fn a_grenade_in_the_trench_is_deadly_and_one_outside_mostly_not() {
    let mut w = test_world();
    w.terrain.excavations.push(rb_core::terrain::Excavation::trench(vec![V2::new(350.0, 200.0), V2::new(450.0, 200.0)]));
    w.persons[1].posture = Posture::Kneeling;
    let b = PointMassBallistics::new();
    let body = RegionalBody::new();
    let rate = |w: &World, at: V2| {
        let [hit, down] = par_count(1000, |i| {
            let mut rng = Rng::stream(31, &[i]);
            let outs = b.detonate(w, PersonId(0), at, &mut rng);
            let mut wi = w.clone();
            let mut any = false;
            for o in &outs {
                if let Some(h) = o.hit.as_ref().filter(|h| h.victim == PersonId(1)) { any = true; body.apply_hit(&mut wi, h, &mut rng); }
            }
            [any as i32, wi.persons[1].is_casualty() as i32]
        });
        (hit as f64 / 1000.0, down as f64 / 1000.0)
    };
    let inside = rate(&w, V2::new(402.0, 200.0));
    let outside = rate(&w, V2::new(400.0, 202.5));
    println!("grenade at 2 m, crouched man in a trench: inside (P hit, P casualty) {inside:?}, outside {outside:?}");
    assert!(inside.0 > 0.95 && inside.1 > 0.5, "inside {inside:?}");
    assert!(outside.0 < 0.05, "outside {outside:?}");
    // standing on the fire step, his head and shoulders take some fragments from a burst outside,
    // but not from one lying just beyond the 0.9 m parapet: the grenade bursts on the ground
    // (BURST_HEIGHT) and the parapet's outer edge is in the way of the level side spray
    let mut ws = w.clone();
    ws.persons[1].posture = Posture::Standing;
    assert!(rate(&ws, V2::new(400.0, 202.5)).0 < 0.05);
    let outside_standing = rate(&ws, V2::new(400.0, 203.5));
    assert!(outside_standing.0 > outside.0 && outside_standing.0 < inside.0, "{outside_standing:?}");
    // in the open the same burst at 2.5 m hits a kneeling man nearly always
    let mut wo = w.clone();
    wo.terrain.excavations.clear();
    assert!(rate(&wo, V2::new(400.0, 202.5)).0 > 0.9);
}

#[test]
fn log_cover_keeps_a_grenade_out_of_a_foxhole() {
    let mut w = test_world();
    w.terrain.excavations.push(rb_core::terrain::Excavation::foxhole(V2::new(400.0, 200.0), 0.3));
    w.persons[1].posture = Posture::Kneeling;
    let b = PointMassBallistics::new();
    let mut hits = 0;
    for i in 0..500 {
        let outs = b.detonate(&w, PersonId(0), V2::new(400.2, 200.1), &mut Rng::stream(41, &[i]));
        if outs.iter().any(|o| o.hit.as_ref().is_some_and(|h| h.victim == PersonId(1))) { hits += 1 }
    }
    assert_eq!(hits, 0, "fragments through the log cover");
    // without cover the same grenade drops in and he is hit every time
    w.terrain.excavations[0].overhead_cover_m = 0.0;
    let outs = b.detonate(&w, PersonId(0), V2::new(400.2, 200.1), &mut Rng::stream(41, &[0]));
    assert!(outs.iter().any(|o| o.hit.as_ref().is_some_and(|h| h.victim == PersonId(1))));
}

#[test]
fn first_crossing_matches_terrain_crossings_with_excavations() {
    let mut w = test_world();
    for (k, h) in w.terrain.height_m.iter_mut().enumerate() { *h = (2.0 * ((k % 1001) as f64 * 0.013).sin()) as f32 }
    let mut rng = Rng::stream(78, &[0]);
    for _ in 0..60 {
        let a = V2::new(rng.range(0.0, 2000.0), rng.range(0.0, 400.0));
        if rng.chance(0.5) {
            w.terrain.excavations.push(rb_core::terrain::Excavation::foxhole(a, if rng.chance(0.5) { 0.3 } else { 0.0 }));
        } else {
            let tr: Vec<V2> = (0..6).map(|k| a + V2::new(10.0 * k as f64, if k % 2 == 0 { 1.0 } else { -1.0 })).collect();
            w.terrain.excavations.push(rb_core::terrain::Excavation::trench(tr));
        }
    }
    let mut checked = 0;
    for i in 0..4000 {
        // half the segments end in or near a hole
        let e = &w.terrain.excavations[i % 60];
        let near = e.trace()[0] + V2::new(rng.range(-2.0, 2.0), rng.range(-2.0, 2.0));
        let o = if i % 2 == 0 { near } else { V2::new(rng.range(0.0, 2000.0), rng.range(0.0, 400.0)) };
        let d = V2::from_angle(rng.range(0.0, 6.3));
        let mut walls = vec![];
        crate::ballistics::build_walls(&w, o, d, 1500.0, &mut walls);
        let s1 = rng.range(1.0, 30.0);
        let g = |s: f64| w.ground_at(o + d * s);
        let a = o.with_z(g(0.0) + rng.range(-1.4, 2.0));
        let b = (o + d * s1).with_z(g(s1) + rng.range(-1.4, 2.0));
        let fast = crate::ballistics::first_crossing(&w, a, b, &walls, 0.0, s1);
        let slow = w.terrain.crossings(a, b).first().copied();
        assert_eq!(format!("{fast:?}"), format!("{slow:?}"), "segment {a:?} -> {b:?}");
        if slow.is_some() { checked += 1 }
    }
    assert!(checked > 500, "only {checked} segments crossed anything");
}

/// Component check of the aim model against the Fort Belvoir trials of ORO-T-160 (docs/03
/// section 4 rows 1 and 3, grade B): trained riflemen prone, M1, E-type silhouette (taken as a
/// kneeling man, 0.5 m wide and 1.15 m tall), firing individually. The low end of each band is
/// the marksmen, the high end the experts (hold 1.5 and 0.8 mrad here). A 3 s exposure is taken
/// as ~2 s of aim, a 1 s exposure as ~0.5 s. 205 yd is left out: the trials are not monotone
/// there (expert 0.45 at 205 yd, 0.47 at 265 yd), and each cell is +-0.1 noisy (7-12 men, 4-8
/// rounds each), which is the tolerance used.
#[test]
fn aim_model_matches_oro_trials() {
    let mut w = test_world();
    w.persons[1].posture = Posture::Kneeling;
    // (yards, aim time s, band low (marksman), band high (expert))
    let cells = [(110.0, 2.0, 0.53, 0.92), (265.0, 2.0, 0.20, 0.47), (310.0, 2.0, 0.15, 0.44), (110.0, 0.5, 0.18, 0.50), (265.0, 0.5, 0.00, 0.19)];
    for (yd, at, lo, hi) in cells {
        w.persons[1].pos = V2::new(100.0 + yd * 0.9144, 200.0);
        let mut ph = [0.0; 2];
        for (i, hold) in [1.5, 0.8].into_iter().enumerate() {
            w.persons[0].skills.hold_mrad = hold;
            ph[i] = hit_rate(&w, &aim_at(&w, 0, 1, at, 1), 3000, 1);
        }
        println!("{yd} yd, {at} s aim: marksman {:.2} (ORO {lo}), expert {:.2} (ORO {hi})", ph[0], ph[1]);
        assert!((ph[0] - lo).abs() <= 0.10, "{yd} yd {at} s marksman {:.2} vs ORO {lo}", ph[0]);
        assert!((ph[1] - hi).abs() <= 0.10, "{yd} yd {at} s expert {:.2} vs ORO {hi}", ph[1]);
    }
}

/// Crosswind drift by the lag rule: a 3 m/s crosswind moves M2 ball ~0.2 m at 300 m (M1 rifle
/// tables give ~7 in at 300 yd for a 10 mph full-value wind, i.e. ~0.2 m for 4.5 m/s; grade B
/// order of magnitude). Measured on where the rounds come down, scaled back to 300 m.
#[test]
fn crosswind_drift_at_300_m() {
    let lateral = |wind: f64| {
        let mut w = test_world();
        w.wind = V2::new(0.0, wind);
        w.persons[1].pos = V2::new(1900.0, 390.0); // out of the way
        let req = ShotRequest { shooter: PersonId(0), aim: V3::new(400.0, 200.0, 0.5), aim_time_s: 10.0, rounds: 1, aimed_at_contact: false, swing_rad: 0.0, swing_age_s: 0.0 };
        let b = PointMassBallistics::new();
        let (mut sy, mut n) = (0.0, 0.0);
        for i in 0..400 {
            let mut rng = Rng::stream(11, &[i]);
            for o in b.fire(&w, &req, &mut rng) {
                let e = o.end.unwrap();
                sy += (e.y - 200.0) * 300.0 / (e.x - 100.0);
                n += 1.0;
            }
        }
        sy / n
    };
    let drift = lateral(3.0) - lateral(0.0);
    println!("drift at 300 m in a 3 m/s crosswind: {drift:.3} m");
    assert!((0.1..0.35).contains(&drift), "drift {drift}");
}

/// Micro-relief (core `Terrain::relief_mask_m`) shields the lower part of a man lying in a
/// field: from a prone shooter far off the rounds that would strike below the fold go into it;
/// a standing man loses only his feet.
#[test]
fn micro_relief_shields_a_prone_man() {
    let rate = |relief: f64, posture: Posture| {
        let mut w = test_world();
        w.terrain.relief_m = relief;
        w.persons[1].posture = posture;
        w.persons[1].pos = V2::new(250.0, 200.0);
        let (lo, hi) = w.exposed_span(&w.persons[1]);
        let req = ShotRequest { shooter: PersonId(0), aim: w.persons[1].pos.with_z(lo + 0.6 * (hi - lo)), aim_time_s: 6.0, rounds: 1, aimed_at_contact: true, swing_rad: 0.0, swing_age_s: 0.0 };
        hit_rate(&w, &req, 3000, 1)
    };
    let (prone0, prone1) = (rate(0.0, Posture::Prone), rate(0.25, Posture::Prone));
    let (stand0, stand1) = (rate(0.0, Posture::Standing), rate(0.25, Posture::Standing));
    println!("prone {prone0:.3} -> {prone1:.3}, standing {stand0:.3} -> {stand1:.3}");
    assert!(prone1 < 0.85 * prone0 && prone1 > 0.2 * prone0);
    assert!(stand1 > 0.9 * stand0);
}
