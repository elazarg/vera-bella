//! Hand-built worlds for tests.
use rb_core::body::Body;
use rb_core::c2::SignalPlan;
use rb_core::events::EventLog;
use rb_core::org::{Billet, Echelon, Fidelity, Formation, Unit};
use rb_core::person::{Busy, Kit, Nerve, Pace, Person, Physio, Posture, Skills};
use rb_core::terrain::Terrain;
use rb_core::world::{NoiseField, SideInfo};
use rb_core::belief::Belief;
use rb_core::data::Catalogue;
use rb_core::{PersonId, Side, UnitId, World, V2};

pub fn person(id: u32, side: u8, unit: u32, pos: V2, posture: Posture) -> Person {
    rb_data::install_roles(None).expect("built-in role table"); // `Billet::traits`
    Person {
        id: PersonId(id),
        name: format!("p{id}"),
        side: Side(side),
        unit: UnitId(unit),
        billet: Billet::Rifleman,
        pos,
        facing: 0.0,
        posture,
        vel: V2::ZERO,
        move_to: None,
        pace: Pace::Walk,
        rush_s: 0.0,
        body: Body::default(),
        nerve: Nerve::default(),
        skills: Skills { hold_mrad: 0.3, fieldcraft: 0.5, leadership: 0.3, training_months: 6.0, combat_days: 0.0 },
        kit: Kit { weapon: None, grenades: 2, smoke_grenades: 0, grenade_type: None, smoke_type: None, carried_kg: 25.0, load: Default::default(), first_aid_dressings: 1, second: None, radio: None },
        physio: Physio::new(70.0),
        busy: Busy::Free,
        aim: None,
        last_shot_t: -1e9,
        watch: None,
        belief: Belief::default(),
        carrying: None,
        out_of_action: false,
    }
}

pub fn unit(id: u32, side: u8, members: Vec<u32>) -> Unit {
    Unit {
        id: UnitId(id),
        name: format!("u{id}"),
        side: Side(side),
        echelon: Echelon::Squad,
        parent: None,
        children: vec![],
        members: members.into_iter().map(PersonId).collect(),
        formation: Formation::Line,
        interval_m: 5.0,
        orders: vec![],
        signals: SignalPlan::default(),
        proficiency: 0.5,
        cohesion: 0.5,
        fidelity: Fidelity::Entity,
        element: None,
        close_order: false,
        army: 0,
    }
}

pub fn world(seed: u64, persons: Vec<Person>, units: Vec<Unit>) -> World {
    rb_data::install_roles(None).expect("built-in role table"); // `Billet::traits`
    World {
        t: 0.0,
        tick: 0,
        dt: 0.1,
        seed,
        terrain: Terrain::flat(1000.0, 1000.0, 5.0),
        catalogue: Catalogue::default(),
        sides: vec![SideInfo { name: "Blue".into() }, SideInfo { name: "Red".into() }],
        persons,
        units,
        noise: NoiseField { ambient_db: 40.0, recent: vec![], memory_s: 5.0 },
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

/// Observer (id 0, side 0, unit 0) at (100,500) and target (id 1, side 1, unit 1) at range `r` east.
pub fn pair(seed: u64, r: f64, target_posture: Posture) -> World {
    let mut o = person(0, 0, 0, V2::new(100.0, 500.0), Posture::Prone);
    o.watch = Some((0.0, 0.5));
    let t = person(1, 1, 1, V2::new(100.0 + r, 500.0), target_posture);
    world(seed, vec![o, t], vec![unit(0, 0, vec![0]), unit(1, 1, vec![1])])
}
