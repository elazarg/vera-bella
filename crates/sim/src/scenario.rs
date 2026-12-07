//! Scenario construction: terrain, forces, initial orders.
use crate::era1944;
use rb_core::belief::Belief;
use rb_core::body::Body;
use rb_core::c2::{Order, SignalPlan, Task, Trigger};
use rb_core::data::Catalogue;
use rb_core::events::EventLog;
use rb_core::org::{Billet, Echelon, Fidelity, Formation, Unit};
use rb_core::person::*;
use rb_core::rng::tag;
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::world::{NoiseField, SideInfo, World};
use rb_core::{PersonId, Rng, Side, UnitId, V2};

pub const US: Side = Side(0);
pub const GER: Side = Side(1);

/// Troop quality knobs used for A/B experiments.
#[derive(Clone, Copy, Debug)]
pub struct Quality {
    /// Mean aim-hold error, mrad.
    pub hold_mrad: f64,
    pub training_months: f64,
    pub proficiency: f64,
    pub cohesion: f64,
}
impl Quality {
    pub const TRAINED: Quality = Quality { hold_mrad: 0.8, training_months: 8.0, proficiency: 0.6, cohesion: 0.6 };
    pub const GREEN: Quality = Quality { hold_mrad: 1.3, training_months: 3.0, proficiency: 0.3, cohesion: 0.3 };
    pub const VETERAN: Quality = Quality { hold_mrad: 0.7, training_months: 12.0, proficiency: 0.8, cohesion: 0.8 };
}

#[derive(Clone, Debug)]
pub struct ScenarioConfig {
    pub seed: u64,
    pub us_quality: Quality,
    pub ger_quality: Quality,
    /// Remove the BAR from every US squad (A/B experiment).
    pub us_no_bar: bool,
    /// Remove the MG 42 from every German squad (replace with rifles).
    pub ger_no_mg: bool,
    /// Disable whistle signals (signal plans emptied).
    pub no_whistles: bool,
    /// Scenario time limit, s.
    pub time_limit_s: f64,
}
impl Default for ScenarioConfig {
    fn default() -> Self { ScenarioConfig { seed: 1, us_quality: Quality::TRAINED, ger_quality: Quality::TRAINED, us_no_bar: false, ger_no_mg: false, no_whistles: false, time_limit_s: 1800.0 } }
}

pub struct Builder<'a> {
    pub w: &'a mut World,
    rng: Rng,
}

impl<'a> Builder<'a> {
    pub fn new(w: &'a mut World) -> Self { let rng = Rng::stream(w.seed, &[tag::SETUP]); Builder { w, rng } }

    pub fn unit(&mut self, name: &str, side: Side, echelon: Echelon, parent: Option<UnitId>, signals: SignalPlan, q: Quality) -> UnitId {
        let id = UnitId(self.w.units.len() as u32);
        self.w.units.push(Unit { id, name: name.into(), side, echelon, parent, children: vec![], members: vec![], formation: Formation::Wedge, interval_m: 10.0, orders: vec![], signals, proficiency: q.proficiency, cohesion: q.cohesion, fidelity: Fidelity::Entity, element: None });
        if let Some(p) = parent { self.w.unit_mut(p).children.push(id); }
        id
    }

    pub fn person(&mut self, unit: UnitId, billet: Billet, weapon: &str, spare: u32, grenades: u32, pos: V2, facing: f64, q: Quality) -> PersonId {
        let id = PersonId(self.w.persons.len() as u32);
        let side = self.w.unit(unit).side;
        let wt = self.w.catalogue.find(weapon).unwrap_or_else(|| panic!("unknown weapon {weapon}"));
        let cap = self.w.catalogue.weapon(wt).capacity;
        let wmass = self.w.catalogue.weapon(wt).mass_kg.v();
        let r = &mut self.rng;
        let hold = (q.hold_mrad * (1.0 + 0.25 * r.normal())).clamp(0.4, 3.0);
        let leader = billet.is_leader();
        let p = Person {
            id, name: format!("{:?} {}", billet, id.0), side, unit, billet,
            pos, facing, posture: Posture::Standing, vel: V2::ZERO, move_to: None, pace: Pace::Walk, rush_s: 0.0,
            body: Body::default(), nerve: Nerve::default(),
            skills: Skills { hold_mrad: hold, fieldcraft: (0.5 + 0.15 * r.normal()).clamp(0.1, 0.95), leadership: if leader { (0.65 + 0.15 * r.normal()).clamp(0.2, 1.0) } else { (0.35 + 0.1 * r.normal()).clamp(0.0, 0.8) }, training_months: q.training_months, combat_days: 0.0 },
            // Carried load: clothing/equipment ~15 kg (grade D estimate, cf. FM 21-18 fighting load), weapon, ammunition (~25 g/round).
            kit: Kit { weapon: Some(WeaponState { ty: wt, loaded: cap, spare, stoppage: false }), grenades, carried_kg: 15.0 + wmass + spare as f64 * 0.025 + grenades as f64 * 0.6, first_aid_dressings: 1 },
            physio: Physio { mass_kg: (70.0 + 7.0 * r.normal()).clamp(55.0, 95.0), energy_kj: 0.0, fatigue: 0.0 },
            busy: Busy::Free, aim: None, last_shot_t: -1e9, watch: None, belief: Belief::default(), carrying: None, out_of_action: false,
        };
        self.w.persons.push(p);
        self.w.unit_mut(unit).members.push(id);
        id
    }

    pub fn jitter(&mut self, sd: f64) -> V2 { V2::new(self.rng.gauss(0.0, sd), self.rng.gauss(0.0, sd)) }
}

pub fn empty_world(seed: u64, terrain: Terrain, catalogue: Catalogue) -> World {
    World { t: 0.0, tick: 0, dt: 0.1, seed, terrain, catalogue, sides: vec![SideInfo { name: "US".into() }, SideInfo { name: "German".into() }], persons: vec![], units: vec![], noise: NoiseField { ambient_db: 40.0, recent: vec![], memory_s: 2.0 }, log: EventLog::default(), next_msg: 1 }
}

/// Offset of member `i` in a formation, in the leader's frame (x forward, y left), m.
pub fn formation_offset(f: Formation, i: usize, interval: f64) -> V2 {
    if i == 0 { return V2::ZERO }
    let k = ((i + 1) / 2) as f64;
    let s = if i % 2 == 1 { 1.0 } else { -1.0 };
    match f {
        Formation::Column | Formation::File => V2::new(-(i as f64) * interval, 0.0),
        Formation::Wedge => V2::new(-k * interval * 0.7, s * k * interval * 0.7),
        Formation::Line | Formation::Skirmish => V2::new(0.0, s * k * interval),
    }
}

/// US rifle platoon (T/O&E 7-17, 1944), simplified: HQ of 5 and three 12-man squads.
pub fn us_platoon(b: &mut Builder, centre: V2, facing: f64, cfg: &ScenarioConfig) -> UnitId {
    let q = cfg.us_quality;
    let sig = if cfg.no_whistles { SignalPlan::default() } else { era1944::us_signals() };
    let plt = b.unit("1st Platoon", US, Echelon::Platoon, None, sig.clone(), q);
    let fwd = V2::from_angle(facing); let left = fwd.perp();
    let hq = centre - fwd * 30.0;
    for (i, (billet, wpn, spare)) in [(Billet::PlatoonLeader, "M1 carbine", 45), (Billet::PlatoonSergeant, "M1 rifle", 88), (Billet::Guide, "M1 rifle", 88), (Billet::Messenger, "M1 rifle", 88), (Billet::Messenger, "M1 rifle", 88)].into_iter().enumerate() {
        let j = b.jitter(1.0);
        b.person(plt, billet, wpn, spare, 2, hq + left * (i as f64 * 4.0 - 8.0) + j, facing, q);
    }
    for s in 0..3 {
        let sq = b.unit(&format!("{} Squad", ["1st", "2nd", "3rd"][s]), US, Echelon::Squad, Some(plt), sig.clone(), q);
        let base = centre + left * ((s as f64 - 1.0) * 60.0);
        let mut roster: Vec<(Billet, &str, u32)> = vec![(Billet::SquadLeader, "M1 rifle", 88), (Billet::AsstSquadLeader, "M1 rifle", 88), (Billet::Scout, "M1 rifle", 88), (Billet::Scout, "M1 rifle", 88)];
        if cfg.us_no_bar { roster.extend([(Billet::Rifleman, "M1 rifle", 88); 3]); }
        else { roster.extend([(Billet::AutoRifleman, "M1918A2 BAR", 220), (Billet::AsstAutoRifleman, "M1 rifle", 88), (Billet::AmmoBearer, "M1 rifle", 88)]); }
        roster.extend([(Billet::Rifleman, "M1 rifle", 88), (Billet::Rifleman, "M1 rifle", 88), (Billet::Rifleman, "M1 rifle", 88), (Billet::Rifleman, "M1 rifle", 88), (Billet::Grenadier, "M1 rifle", 88)]);
        for (i, (billet, wpn, spare)) in roster.into_iter().enumerate() {
            let o = formation_offset(Formation::Wedge, i, 10.0);
            let j = b.jitter(1.0);
            b.person(sq, billet, wpn, spare, 2, base + fwd * o.x + left * o.y + j, facing, q);
        }
    }
    plt
}

/// German rifle platoon (Schützenzug, 1944 pattern, simplified): Zugtrupp of 4 and three 10-man Gruppen.
pub fn german_platoon(b: &mut Builder, centre: V2, facing: f64, frontage: f64, cfg: &ScenarioConfig) -> UnitId {
    let q = cfg.ger_quality;
    let sig = if cfg.no_whistles { SignalPlan::default() } else { era1944::german_signals() };
    let plt = b.unit("Zug", GER, Echelon::Platoon, None, sig.clone(), q);
    let fwd = V2::from_angle(facing); let left = fwd.perp();
    let hq = centre - fwd * 40.0;
    for (i, (billet, wpn, spare)) in [(Billet::PlatoonLeader, "MP 40", 160), (Billet::PlatoonSergeant, "Kar 98k", 60), (Billet::Messenger, "Kar 98k", 60), (Billet::Messenger, "Kar 98k", 60)].into_iter().enumerate() {
        let j = b.jitter(1.0);
        b.person(plt, billet, wpn, spare, 2, hq + left * (i as f64 * 4.0 - 6.0) + j, facing, q);
    }
    for s in 0..3 {
        let sq = b.unit(&format!("{}. Gruppe", s + 1), GER, Echelon::Squad, Some(plt), sig.clone(), q);
        b.w.unit_mut(sq).formation = Formation::Line;
        let base = centre + left * ((s as f64 - 1.0) * frontage / 3.0);
        let mut roster: Vec<(Billet, &str, u32)> = vec![(Billet::SquadLeader, "MP 40", 160), (Billet::AsstSquadLeader, "Kar 98k", 60)];
        if cfg.ger_no_mg { roster.extend([(Billet::Rifleman, "Kar 98k", 60); 3]); }
        else { roster.extend([(Billet::MgGunner, "MG 42", 900), (Billet::MgAssistant, "Kar 98k", 60), (Billet::MgAmmo, "Kar 98k", 60)]); }
        roster.extend([(Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60)]);
        for (i, (billet, wpn, spare)) in roster.into_iter().enumerate() {
            let o = formation_offset(Formation::Line, i, 6.0);
            let j = b.jitter(0.5);
            b.person(sq, billet, wpn, spare, 3, base + fwd * o.x + left * o.y + j, facing, q);
        }
    }
    plt
}

pub fn give_order(w: &mut World, unit: UnitId, task: Task, fire_at_will: bool) {
    let leader = w.unit_leader(unit).expect("unit has a leader");
    let o = Order { id: 1000 + unit.0 as u64, issuer: leader, to: unit, task, trigger: Trigger::Now, fire_at_will, issued_at: 0.0 };
    w.unit_mut(unit).orders.push(o.clone());
    w.person_mut(leader).belief.orders.push(o);
}

/// Hedgerow country, 600 m × 1600 m. A German platoon holds a low stone wall along a wood edge
/// at y ≈ 1100; a US platoon starts behind a low ridge at y ≈ 120 with orders to take the wall.
pub fn hedgerow_terrain() -> Terrain {
    let mut t = Terrain::flat(600.0, 1600.0, 4.0);
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let ridge = 7.0 * (-((y - 380.0) / 90.0).powi(2)).exp();
        let rise = 0.006 * y + 1.5 * ((x / 120.0).sin() * (y / 210.0).cos());
        let k = j * t.nx + i;
        t.height_m[k] = (ridge + rise) as f32;
        if (620.0..820.0).contains(&y) { t.veg_height_m[k] = 0.9; t.veg_extinction[k] = 0.04; } // standing wheat
        if y > 1115.0 { t.veg_height_m[k] = 15.0; t.veg_extinction[k] = 0.12; } // wood behind the German line
        if (80.0..160.0).contains(&x) && (880.0..960.0).contains(&y) { t.veg_height_m[k] = 6.0; t.veg_extinction[k] = 0.15; } // copse
    }}
    // German line: low stone wall at the wood edge.
    t.walls.push(Wall { a: V2::new(60.0, 1100.0), b: V2::new(540.0, 1100.0), height_m: 0.8, thickness_m: 0.5, material: Material::Stone });
    // A broken field wall halfway, and a hedgerow on the west flank.
    t.walls.push(Wall { a: V2::new(200.0, 760.0), b: V2::new(330.0, 760.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(400.0, 770.0), b: V2::new(470.0, 772.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(60.0, 300.0), b: V2::new(60.0, 1080.0), height_m: 2.5, thickness_m: 1.5, material: Material::Hedge });
    t
}

pub const OBJECTIVE: V2 = V2 { x: 300.0, y: 1100.0 };

pub fn hedgerow(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), era1944::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = us_platoon(&mut b, V2::new(300.0, 120.0), std::f64::consts::FRAC_PI_2, cfg);
        ger = german_platoon(&mut b, V2::new(300.0, 1106.0), -std::f64::consts::FRAC_PI_2, 360.0, cfg);
    }
    for p in w.persons.iter_mut().filter(|p| p.side == GER) { p.posture = Posture::Kneeling; }
    give_order(&mut w, us, Task::Assault { obj: OBJECTIVE }, true);
    give_order(&mut w, ger, Task::Defend { pos: V2::new(300.0, 1106.0), facing: -std::f64::consts::FRAC_PI_2 }, true);
    w
}
