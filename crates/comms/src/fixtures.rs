//! Hand-built World / Person / Unit fixtures for the comms tests.
use rb_core::belief::Belief;
use rb_core::body::Body;
use rb_core::c2::{Addressee, Channel, Content, Message, SignalPlan};
use rb_core::data::Catalogue;
use rb_core::events::EventLog;
use rb_core::org::{Billet, Echelon, Fidelity, Formation, Unit};
use rb_core::person::{Busy, Kit, Nerve, Pace, Person, Physio, Posture, Skills};
use rb_core::terrain::Terrain;
use rb_core::world::{NoiseField, SideInfo, Sound, SoundKind};
use rb_core::{MsgId, PersonId, Side, Time, UnitId, World, V2};

pub fn person(id: u32, side: u8, unit: u32, pos: V2, facing: f64) -> Person {
    Person {
        id: PersonId(id), name: format!("P{id}"), side: Side(side), unit: UnitId(unit), billet: Billet::Rifleman,
        pos, facing, posture: Posture::Standing, vel: V2::ZERO, move_to: None, pace: Pace::Walk, rush_s: 0.0,
        body: Body::default(), nerve: Nerve::default(),
        skills: Skills { hold_mrad: 0.5, fieldcraft: 0.5, leadership: 0.5, training_months: 6.0, combat_days: 0.0 },
        kit: Kit { weapon: None, grenades: 0, smoke_grenades: 0, grenade_type: None, smoke_type: None, carried_kg: 25.0, load: Default::default(), first_aid_dressings: 1, second: None, radio: None },
        physio: Physio::new(75.0),
        busy: Busy::Free, aim: None, last_shot_t: -1e9, watch: None, belief: Belief::default(), carrying: None,
        out_of_action: false,
    }
}

pub fn unit(id: u32, side: u8, parent: Option<u32>, children: &[u32], members: &[u32]) -> Unit {
    Unit {
        id: UnitId(id), name: format!("U{id}"), side: Side(side), echelon: Echelon::Squad, parent: parent.map(UnitId),
        children: children.iter().map(|&c| UnitId(c)).collect(), members: members.iter().map(|&m| PersonId(m)).collect(),
        formation: Formation::Line, interval_m: 5.0, orders: vec![], signals: SignalPlan::default(), proficiency: 0.5,
        cohesion: 0.5, fidelity: Fidelity::Entity, element: None, close_order: false, army: 0,
    }
}

/// Flat open 3 km × 3 km field, quiet countryside (ambient 40 dB).
pub fn world(persons: Vec<Person>, units: Vec<Unit>, seed: u64) -> World {
    World {
        t: 0.0, tick: 0, dt: 0.1, seed, terrain: Terrain::flat(3000.0, 3000.0, 10.0), catalogue: Catalogue::default(),
        sides: vec![SideInfo { name: "Blue".into() }, SideInfo { name: "Red".into() }],
        persons, units, noise: NoiseField { ambient_db: 40.0, recent: vec![], memory_s: 5.0 }, log: EventLog::default(),
        initial_positions: Default::default(), next_msg: 0, wind: V2::ZERO, smoke: vec![], thrown: vec![], blank_fire: false, fires: vec![], light: Default::default(), weather: Default::default(), platforms: vec![], aboard: vec![], phones: vec![], riders: vec![], eng: Default::default(), arrivals: Default::default(), missiles: Default::default(),
    }
}

/// Listener 1 at `LISTENER`, facing west toward sender 0, who stands `d` metres west of him
/// facing east. Both in unit 0 (side 0).
pub const LISTENER: V2 = V2 { x: 1500.0, y: 1500.0 };
pub fn pair(d: f64, seed: u64) -> World {
    let ps = vec![person(0, 0, 0, LISTENER - V2::new(d, 0.0), 0.0), person(1, 0, 0, LISTENER, std::f64::consts::PI)];
    world(ps, vec![unit(0, 0, None, &[], &[0, 1])], seed)
}

pub fn msg(w: &World, id: u64, sender: u32, channel: Channel, to: Addressee, content: Content) -> Message {
    let s = w.person(PersonId(sender));
    Message { id: MsgId(id), sequence: id, sender: s.id, sender_side: s.side, channel, to, content, emitted_at: w.t, origin: s.pos, duration_s: 0.0 }
}

/// A firefight around `centre`: the listener's own squad firing from 15-40 m and an enemy
/// section with an MG at ~250 m, `shots` reports per second, each 160 dB at 1 m, all within the
/// last second before `t`.
pub fn firefight(w: &mut World, centre: V2, t: Time) {
    let own = [(15.0, 0.3), (20.0, 2.0), (25.0, -2.5), (30.0, 1.2), (40.0, -1.0)];
    for (k, (r, a)) in own.iter().enumerate() {
        let pos = centre + V2::from_angle(*a) * *r;
        w.noise.recent.push(Sound { pos, db_1m: 160.0, t: t - 0.15 * k as f64, source: None, kind: SoundKind::Shot });
    }
    for k in 0..8 {
        let pos = centre + V2::new(0.0, 250.0 + 5.0 * k as f64);
        w.noise.recent.push(Sound { pos, db_1m: 162.0, t: t - 0.1 * k as f64, source: None, kind: SoundKind::Shot });
    }
}
