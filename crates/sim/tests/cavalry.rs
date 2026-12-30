//! Horses and riders (docs/22): the laws the coarse and fine tiers share, and the kernel's two
//! mechanisms of the charge, checked on a small world with scripted men.
//!
//! - The horse's booking (`cavalry::book_horse`) is exact for a steady speed: one coarse step
//!   books what many fine steps do (P9: the Element tier moves a mounted man at his horse's gait
//!   and the kernel books his horse from his velocity every tick on either tier).
//! - A horse ridden at a line of standing men who face it pulls up short (the refusal); ridden
//!   at the same men facing away it rides them over.
//! - A horse blown by a long charge can do no more than the trot until it has its wind again.
use rb_core::control::{Act, Controller, Observation};
use rb_core::mount::{Horse, Rider};
use rb_core::org::{Billet, Echelon};
use rb_core::terrain::Terrain;
use rb_core::{PersonId, Side, V2};
use rb_sim::kernel::cavalry::{book_horse, horse_cp_w};
use rb_sim::scenario::{empty_world, Builder, Quality};
use rb_sim::Sim;
use std::f64::consts::FRAC_PI_2;

fn heavy() -> rb_core::mount::HorseType {
    let pack = rb_data::builtin("napoleonic").expect("built-in napoleonic pack");
    rb_data::mounted::horse(pack, "heavy").expect("heavy horse")
}

#[test]
fn a_coarse_step_books_the_horse_as_fine_steps_do() {
    for v in [1.7, 3.6, 6.3, 8.0] {
        let (mut a, mut b) = (Horse::new(heavy(), 130.0), Horse::new(heavy(), 130.0));
        a.physio.fatigue = 0.3;
        b.physio.fatigue = 0.3;
        book_horse(&mut a, v, 20.0);
        for _ in 0..400 { book_horse(&mut b, v, 0.05); }
        assert!((a.physio.energy_kj - b.physio.energy_kj).abs() < 1e-6 * a.physio.energy_kj.max(1.0), "energy at {v} m/s: {} vs {}", a.physio.energy_kj, b.physio.energy_kj);
        assert!((a.physio.fatigue - b.physio.fatigue).abs() < 1e-6, "W' at {v} m/s: {} vs {}", a.physio.fatigue, b.physio.fatigue);
        assert!((a.physio.endurance - b.physio.endurance).abs() < 1e-6, "endurance at {v} m/s");
    }
}

#[test]
fn a_long_charge_blows_the_horse_and_it_recovers_at_the_walk() {
    let mut h = Horse::new(heavy(), 130.0);
    let charge = h.ty.charge_m_s;
    assert!(rb_sim::kernel::cavalry::horse_watts(&h, charge) > horse_cp_w(&h), "the charge is above critical power");
    assert!(rb_sim::kernel::cavalry::horse_watts(&h, h.ty.trot_m_s) < horse_cp_w(&h), "the trot is below it");
    // 150 m of charge: not blown.
    for _ in 0..(150.0 / charge / 0.1) as usize { book_horse(&mut h, charge, 0.1); }
    assert!(!h.blown && h.max_speed() > h.ty.gallop_m_s, "fresh enough after 150 m: fatigue {}", h.physio.fatigue);
    // On at the charge for a kilometre: blown, no more than the trot.
    for _ in 0..(1000.0 / charge / 0.1) as usize { book_horse(&mut h, charge, 0.1); }
    assert!(h.blown, "blown after a kilometre at the charge: fatigue {}", h.physio.fatigue);
    assert!(h.max_speed() <= h.ty.trot_m_s + 1e-9);
    // Its wind back after some minutes at the walk, not in seconds.
    let (mut t, walk) = (0.0, h.ty.walk_m_s);
    while h.blown && t < 1800.0 { book_horse(&mut h, walk, 1.0); t += 1.0; }
    assert!(!h.blown, "never recovered");
    assert!((60.0..900.0).contains(&t), "recovered in {t} s");
}

/// A man who stands where he is, facing his way.
struct Stand(f64);
impl Controller for Stand {
    fn kind(&self) -> &'static str { "stand" }
    fn reason(&self) -> &str { "stands" }
    fn step(&mut self, obs: &Observation) -> Vec<Act> { if (obs.me.facing - self.0).abs() > 1e-3 { vec![Act::Face(self.0)] } else { vec![] } }
}
/// A horseman riding straight at a point at the charge.
struct Ride(V2, f64);
impl Controller for Ride {
    fn kind(&self) -> &'static str { "ride" }
    fn reason(&self) -> &str { "rides" }
    fn step(&mut self, _obs: &Observation) -> Vec<Act> { vec![Act::March { to: self.0, speed: self.1 }] }
}

/// A horseman 60 m off rides at the centre of six men standing shoulder to shoulder; `facing`
/// is the men's facing (toward him: FRAC_PI_2 + PI... here he comes from the north, so south
/// is away). Returns (men knocked over, the horse's closest approach to the line, m).
fn charge_at_line(men_face_him: bool) -> (u64, f64) {
    let terrain = Terrain::flat(200.0, 200.0, 4.0);
    let mut w = empty_world(1, terrain, rb_sim::pack::catalogue());
    let q = Quality::TRAINED;
    let north = FRAC_PI_2;
    let face = if men_face_him { north } else { -north };
    let (mut men, rider);
    {
        let mut b = Builder::new(&mut w);
        let u = b.unit("Line", Side(0), Echelon::Squad, None, Default::default(), q);
        men = vec![];
        for k in 0..6 { men.push(b.person(u, Billet::Rifleman, "M1 rifle", 88, 0, V2::new(97.0 + k as f64 * 0.6, 100.0), face, q)); }
        let h = b.unit("Horse", Side(1), Echelon::Squad, None, Default::default(), q);
        rider = b.person(h, Billet::Rifleman, "M1 rifle", 88, 0, V2::new(98.5, 160.0), -north, q);
    }
    let i = rider.0 as usize;
    w.riders.resize(w.persons.len(), None);
    let mut horse = Horse::new(heavy(), 130.0);
    horse.heading = -north;
    horse.pos = w.persons[i].pos;
    w.riders[i] = Some(Rider { horse, mounted: true, blade: None, trapped_until: -1e9, fell_at: None });
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    for &m in &men { sim.seat(m, Box::new(Stand(face))); }
    let charge = heavy().charge_m_s;
    sim.seat(rider, Box::new(Ride(V2::new(98.5, 80.0), charge)));
    let mut closest = f64::INFINITY;
    while sim.w.t < 20.0 {
        sim.step();
        closest = closest.min(sim.w.persons[i].pos.y - 100.0);
    }
    let contacts = &sim.horse_contacts;
    assert_eq!(contacts.len() as u64, sim.stats.line.ridden_down.iter().sum::<u64>());
    for hit in contacts {
        assert_eq!(hit.rider, rider);
        assert!(men.contains(&hit.person));
        assert!(!hit.falling);
        assert_eq!(hit.posture, rb_core::person::Posture::Standing);
        assert!(hit.speed_m_s > 0.0);
        assert!(hit.facing_offset_rad > FRAC_PI_2);
        assert!(hit.horse_at.y >= hit.person_at.y);
        assert!(sim.w.log.events.iter().any(|e| matches!(e,
            rb_core::events::Event::Note { t, who: Some(id), text } if
            *t == hit.t && *id == hit.person && text.starts_with("horse: ridden down at "))));
    }
    (sim.stats.line.ridden_down.iter().sum(), closest)
}

#[test]
fn a_horse_refuses_men_who_face_it_and_rides_over_men_who_do_not() {
    let (down, closest) = charge_at_line(true);
    assert_eq!(down, 0, "men facing the horse were ridden over");
    assert!(closest > 0.5, "the horse came to {closest:.2} m of the line facing it");
    let (down, closest) = charge_at_line(false);
    assert!(down >= 1, "no man with his back to the horse was ridden over");
    assert!(closest < 0.0, "the horse did not go through the line ({closest:.2} m)");
}

#[test]
fn a_mounted_man_is_a_higher_target_and_sees_farther() {
    let t = heavy();
    let raise = rb_core::mount::rider_raise_m(&t);
    assert!((0.3..0.7).contains(&raise), "rider's eye raised {raise} m above a man standing");
    assert!(rb_core::mount::horse_top_m(&t) > 1.6);
    let _ = PersonId(0);
}

/// A scripted man: at each listed time (s) the acts given, nothing in between.
struct Script(Vec<(f64, Vec<Act>)>);
impl Controller for Script {
    fn kind(&self) -> &'static str { "script" }
    fn reason(&self) -> &str { "script" }
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        match self.0.first() { Some((t, _)) if obs.t >= *t => self.0.remove(0).1, _ => vec![] }
    }
}

/// Dismounted action (docs/22 §10.3): a man at the halt gets off his horse; a holder in the
/// saddle beside him takes it and leads it away at his side; the man walks to it and gets on.
#[test]
fn a_dismounted_mans_horse_is_held_led_and_mounted_again() {
    use rb_core::mount::HorseAct;
    let terrain = Terrain::flat(200.0, 200.0, 4.0);
    let mut w = empty_world(1, terrain, rb_sim::pack::catalogue());
    let q = Quality::TRAINED;
    let (a, b);
    {
        let mut bb = Builder::new(&mut w);
        let u = bb.unit("Section", Side(0), Echelon::Squad, None, Default::default(), q);
        a = bb.person(u, Billet::Rifleman, "M1 rifle", 88, 0, V2::new(100.0, 100.0), 0.0, q);
        b = bb.person(u, Billet::Rifleman, "M1 rifle", 88, 0, V2::new(100.0, 102.0), 0.0, q);
    }
    w.riders.resize(w.persons.len(), None);
    for id in [a, b] {
        let mut horse = Horse::new(heavy(), 130.0);
        horse.pos = w.persons[id.0 as usize].pos;
        w.riders[id.0 as usize] = Some(Rider { horse, mounted: true, blade: None, trapped_until: -1e9, fell_at: None });
    }
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = false;
    sim.seat(a, Box::new(Script(vec![(1.0, vec![Act::Dismount]), (40.0, vec![Act::Move { to: V2::new(80.0, 102.0), pace: rb_core::person::Pace::Quick }]), (60.0, vec![Act::Horse(HorseAct::Mount)])])));
    sim.seat(b, Box::new(Script(vec![(6.0, vec![Act::Horse(HorseAct::Hold(a))]), (15.0, vec![Act::March { to: V2::new(80.0, 102.0), speed: 3.0 }])])));
    while sim.w.t < 14.0 { sim.step(); }
    let ra = sim.w.rider(a).unwrap();
    assert!(!ra.mounted && ra.horse.left && ra.horse.led_by == Some(b), "dismounted and his horse held: mounted {} left {} led_by {:?}; refused {:?}", ra.mounted, ra.horse.left, ra.horse.led_by, sim.stats.refused_by);
    assert_eq!(sim.w.rider(b).unwrap().horse.leading, 1);
    assert!(sim.w.mounted(a).is_none() && sim.w.mounted(b).is_some());
    while sim.w.t < 39.0 { sim.step(); }
    let (ha, pb) = (sim.w.rider(a).unwrap().horse.pos, sim.w.persons[b.0 as usize].pos);
    assert!(ha.dist(pb) < 2.0 && pb.x < 85.0, "the led horse goes with its holder: horse {ha:?}, holder {pb:?}");
    while sim.w.t < 70.0 { sim.step(); }
    let ra = sim.w.rider(a).unwrap();
    assert!(ra.mounted && !ra.horse.left && ra.horse.led_by.is_none(), "back in the saddle");
    assert_eq!(sim.w.rider(b).unwrap().horse.leading, 0);
}
