//! Scenario construction: terrain, forces, initial orders.
use crate::pack;
use rb_core::belief::Belief;
use rb_core::body::Body;
use rb_core::c2::{Order, SignalPlan, Task, Trigger};
use rb_core::data::Catalogue;
use rb_core::events::EventLog;
use rb_core::org::{Billet, Echelon, Fidelity, Formation, Unit};
use rb_data::org::Spacing;
use rb_core::person::*;
use rb_core::rng::tag;
use rb_core::terrain::{Excavation, Material, Terrain, Wall};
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
impl ScenarioConfig {
    /// Troop quality of a side.
    pub fn quality(&self, side: Side) -> Quality { if side == US { self.us_quality } else { self.ger_quality } }
    /// A variant flag named in an organisation table (`unless`, `only`).
    pub fn variant(&self, flag: &str) -> bool {
        match flag { "no_bar" => self.us_no_bar, "no_mg" => self.ger_no_mg, _ => panic!("organisation table names unknown variant flag {flag:?} (known: no_bar, no_mg)") }
    }
}

pub struct Builder<'a> {
    pub w: &'a mut World,
    rng: Rng,
}

impl<'a> Builder<'a> {
    pub fn new(w: &'a mut World) -> Self { let rng = Rng::stream(w.seed, &[tag::SETUP]); Builder { w, rng } }

    pub fn unit(&mut self, name: &str, side: Side, echelon: Echelon, parent: Option<UnitId>, signals: SignalPlan, q: Quality) -> UnitId {
        let id = UnitId(self.w.units.len() as u32);
        self.w.units.push(Unit { id, name: name.into(), side, echelon, parent, children: vec![], members: vec![], formation: Formation::Wedge, interval_m: 10.0, orders: vec![], signals, proficiency: q.proficiency, cohesion: q.cohesion, fidelity: Fidelity::Entity, element: None, close_order: false });
        if let Some(p) = parent { self.w.unit_mut(p).children.push(id); }
        id
    }

    pub fn person(&mut self, unit: UnitId, billet: Billet, weapon: &str, spare: u32, grenades: u32, pos: V2, facing: f64, q: Quality) -> PersonId {
        let id = PersonId(self.w.persons.len() as u32);
        let side = self.w.unit(unit).side;
        let wt = self.w.catalogue.find(weapon).unwrap_or_else(|| panic!("unknown weapon {weapon}"));
        let cap = self.w.catalogue.weapon(wt).capacity;
        let wmass = self.w.catalogue.weapon(wt).mass_kg.v();
        let cartridge_kg = self.w.catalogue.weapon(wt).cartridge_kg.v();
        let (grenade_name, smoke_name) = pack::current().throwables_of(side);
        let grenade_type = self.w.catalogue.find_throwable(grenade_name);
        let smoke_type = self.w.catalogue.find_throwable(smoke_name);
        let grenade_kg = grenade_type.map_or(0.0, |g| self.w.catalogue.throwable(g).mass_kg.v());
        let r = &mut self.rng;
        let hold = (q.hold_mrad * (1.0 + 0.25 * r.normal())).clamp(0.4, 3.0);
        let leader = billet.is_leader();
        let p = Person {
            id, name: format!("{:?} {}", billet, id.0), side, unit, billet,
            pos, facing, posture: Posture::Standing, vel: V2::ZERO, move_to: None, pace: Pace::Walk, rush_s: 0.0,
            body: Body::default(), nerve: Nerve::default(),
            skills: Skills { hold_mrad: hold, fieldcraft: (0.5 + 0.15 * r.normal()).clamp(0.1, 0.95), leadership: if leader { (0.65 + 0.15 * r.normal()).clamp(0.2, 1.0) } else { (0.35 + 0.1 * r.normal()).clamp(0.0, 0.8) }, training_months: q.training_months, combat_days: 0.0 },
            // Carried load: clothing/equipment ~15 kg (grade D estimate, cf. FM 21-18 fighting load), weapon, ammunition (WeaponType::cartridge_kg).
            kit: Kit { weapon: Some(WeaponState { ty: wt, loaded: cap, spare, stoppage: false }), grenades, smoke_grenades: if leader { 1 } else { 0 }, grenade_type, smoke_type, carried_kg: 15.0 + wmass + spare as f64 * cartridge_kg + grenades as f64 * grenade_kg, first_aid_dressings: 1 },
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
    World { t: 0.0, tick: 0, dt: 0.1, seed, terrain, catalogue, sides: vec![SideInfo { name: "US".into() }, SideInfo { name: "German".into() }], persons: vec![], units: vec![], noise: NoiseField { ambient_db: 40.0, recent: vec![], memory_s: 2.0 }, log: EventLog::default(), next_msg: 1, wind: V2::new(3.0, 0.0), smoke: vec![], thrown: vec![], blank_fire: false, fires: vec![], light: Default::default() }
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

/// Build a platoon from the era pack's organisation table `org` (`[unit.<org>]`, e.g.
/// `us_platoon` or `german_platoon` in data/eras/1944/org): its headquarters behind `centre`,
/// its squads abreast across the front, facing `facing` (rad). `frontage` (m) is the width the
/// squads spread over, for tables that divide it among them (`frontage_share`); tables with a
/// fixed squad spacing ignore it. The side, troop quality and signal plan follow the table's
/// army; the scenario's variant flags (`no_bar`, `no_mg`) choose members.
pub fn build_unit(b: &mut Builder, org: &str, centre: V2, facing: f64, frontage: Option<f64>, cfg: &ScenarioConfig) -> UnitId {
    let era = pack::current();
    let t = era.unit(org);
    let side = era.side_of(t.army);
    let q = cfg.quality(side);
    let flag = |f: &str| cfg.variant(f);
    let sig = if cfg.no_whistles { SignalPlan::default() } else { era.signals(side) };
    let plt = b.unit(t.name, side, t.echelon, None, sig.clone(), q);
    let fwd = V2::from_angle(facing); let left = fwd.perp();
    let (h, sqs) = (&t.hq, &t.squads);
    let hq = centre - fwd * h.behind_m;
    for (i, m) in h.group.roster(&flag).into_iter().enumerate() {
        let j = b.jitter(h.group.jitter_m);
        b.person(plt, m.role, m.weapon, m.spare, m.grenades.unwrap_or(h.group.grenades), hq + left * (i as f64 * h.step_m + h.first_m) + j, facing, q);
    }
    let mid = (sqs.names.len() as f64 - 1.0) / 2.0;
    for (s, name) in sqs.names.iter().enumerate() {
        let sq = b.unit(name, side, sqs.echelon, Some(plt), sig.clone(), q);
        b.w.unit_mut(sq).formation = sqs.formation;
        let lateral = match sqs.spacing {
            Spacing::Fixed(d) => (s as f64 - mid) * d,
            Spacing::FrontageShare(k) => (s as f64 - mid) * frontage.unwrap_or_else(|| panic!("{org}: its squads share a frontage; give one")) / k,
        };
        let base = centre + left * lateral;
        for (i, m) in sqs.group.roster(&flag).into_iter().enumerate() {
            let o = formation_offset(sqs.formation, i, sqs.place_interval_m);
            let j = b.jitter(sqs.group.jitter_m);
            b.person(sq, m.role, m.weapon, m.spare, m.grenades.unwrap_or(sqs.group.grenades), base + fwd * o.x + left * o.y + j, facing, q);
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
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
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
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(300.0, 120.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(300.0, 1106.0), -std::f64::consts::FRAC_PI_2, Some(360.0), cfg);
    }
    for p in w.persons.iter_mut().filter(|p| p.side == GER) { p.posture = Posture::Kneeling; }
    give_order(&mut w, us, Task::Assault { obj: OBJECTIVE }, true);
    give_order(&mut w, ger, Task::Defend { pos: V2::new(300.0, 1106.0), facing: -std::f64::consts::FRAC_PI_2 }, true);
    w
}

// ------------------------------------------------------------------ scenario registry

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `attacker` must take `objective`; the other side defends it.
    Attack,
    /// Both sides move to contact; the side holding the field at the end wins.
    Meeting,
    /// No enemy: a drill. Ends once every man of `attacker` has come to rest (after 30 s) or
    /// at the time limit; `AttackerTookObjective` if one of them is within 25 m of `objective`.
    Exercise,
    /// A raid: `attacker` crosses to the enemy position around `objective`, fights in it and
    /// comes back on the signal. Over once the withdrawal in its timetable is due and no able
    /// raider is within RAID_CLEAR_M of `objective` (`Outcome::Withdrew`), or at the time limit;
    /// the garrison breaking does not end it.
    Raid,
}

/// A raid is over when no able raider is within this distance of its objective, m (the enemy
/// trench and its wire are behind them; grade D, scenario convention).
pub const RAID_CLEAR_M: f64 = 120.0;

/// A scenario: terrain, forces, orders and the end condition, all as data (P5).
#[derive(Clone)]
pub struct Scenario {
    pub name: &'static str,
    pub summary: &'static str,
    pub terrain: fn() -> Terrain,
    pub build: fn(&ScenarioConfig, &Terrain) -> World,
    pub kind: Kind,
    pub attacker: Side,
    pub objective: V2,
    /// Id of the era pack the scenario is built from (a built-in pack, rb-data `BUILTIN`; docs/06
    /// §3.1 "Scenarios name their pack"). One pack per process: the harness selects this pack
    /// before the scenario is built (`pack::select_for`), and runs scenarios of other packs in a
    /// child process each.
    pub pack: &'static str,
}

pub fn registry() -> Vec<Scenario> {
    vec![
        Scenario { name: "hedgerow", summary: "US rifle platoon attacks a German platoon behind a stone wall across ~1 km of open rolling ground",
            terrain: hedgerow_terrain, build: hedgerow, kind: Kind::Attack, attacker: US, objective: OBJECTIVE, pack: "1944" },
        Scenario { name: "bocage", summary: "Normandy fields: US platoon attacks across one 150 m field onto a German platoon in the next hedgerow bank",
            terrain: bocage_terrain, build: bocage, kind: Kind::Attack, attacker: US, objective: BOCAGE_OBJ, pack: "1944" },
        Scenario { name: "counterattack", summary: "German platoon counterattacks a US platoon holding a crest line with a farm wall",
            terrain: crest_terrain, build: counterattack, kind: Kind::Attack, attacker: GER, objective: CREST_OBJ, pack: "1944" },
        Scenario { name: "lanzerath", summary: "Lanzerath ridge, 16 Dec 1944 (docs/03 V1): a US I&R platoon in foxholes at a wood edge meets frontal assaults by German paratroop platoons across open pasture",
            terrain: lanzerath_terrain, build: lanzerath, kind: Kind::Attack, attacker: GER, objective: LANZERATH_OBJ, pack: "1944" },
        Scenario { name: "brecourt", summary: "Brécourt Manor, 6 Jun 1944 (docs/03 V2): 13 men of E Co. 506th PIR, two M1919s as a base of fire, assault along a trench held by ~53 Germans at a 105 mm battery",
            terrain: crate::vignettes::brecourt_terrain, build: crate::vignettes::brecourt, kind: Kind::Attack, attacker: US, objective: crate::vignettes::BRECOURT_OBJ, pack: "1944" },
        Scenario { name: "meeting", summary: "Both platoons advance along a valley with copses and walls and meet",
            terrain: crest_terrain, build: meeting, kind: Kind::Meeting, attacker: US, objective: V2 { x: 300.0, y: 800.0 }, pack: "1944" },
        Scenario { name: "relay", summary: "Order trace drill: a leader in quiet open ground sends one rifleman 30 m away to a point 200 m off; no enemy",
            terrain: relay_terrain, build: relay, kind: Kind::Exercise, attacker: US, objective: RELAY_POINT, pack: "1944" },
        Scenario { name: "relay2", summary: "Order trace drill: one leader, two riflemen 30 m away, two orders in turn (one utterance at a time); no enemy",
            terrain: relay_terrain, build: relay2, kind: Kind::Exercise, attacker: US, objective: RELAY_POINT, pack: "1944" },
        Scenario { name: "approach", summary: "Long approach: a US platoon moves to contact at the walk, 3.2 km onto the hedgerow position (Element tier on the march; run with --limit 3600)",
            terrain: approach_terrain, build: approach, kind: Kind::Attack, attacker: US, objective: APPROACH_OBJ, pack: "1944" },
        Scenario { name: "march", summary: "Company road march: three platoons in wedges walk 3.25 km over rolling farmland; no enemy",
            terrain: march_terrain, build: march, kind: Kind::Exercise, attacker: US, objective: MARCH_OBJ, pack: "1944" },
        Scenario { name: "raid-1916", summary: "Trench raid, Western Front 1916 (exercise after the Petite Douve raid of Nov 1915): a British raiding party of 52 crosses no man's land at night through wire gaps under a box barrage, bombs along the German front trench, takes prisoners and withdraws on the whistle",
            terrain: crate::raid1916::raid_terrain, build: crate::raid1916::raid, kind: Kind::Raid, attacker: US, objective: crate::raid1916::RAID_OBJ, pack: "1916" },
        Scenario { name: "maida-1806", summary: "Maida, 4 Jul 1806 (docs/07 N1): Kempt's light battalion, 2 deep, receives the 1er Léger's two battalion columns on the open plain",
            terrain: crate::maida::maida_terrain, build: crate::maida::maida, kind: Kind::Attack, attacker: crate::maida::FRENCH, objective: crate::maida::MAIDA_LINE, pack: "napoleonic" },
    ]
}

/// Every scenario: the registry above and the close-combat exercises (rb-sim `exercises`).
pub fn all() -> Vec<Scenario> { let mut v = registry(); v.extend(crate::exercises::registry()); v.extend(crate::drills::registry()); v }

pub fn find(name: &str) -> Option<Scenario> { all().into_iter().find(|s| s.name == name) }

/// Normandy bocage: small fields enclosed by earth banks topped with dense hedges.
/// Banks ~1 m high and 1.5–2 m thick stop small-arms fire; the hedge on top hides men behind it.
/// (Dimensions grade D from general descriptions, e.g. US Army CMH "St-Lô" (1946): fields of a few
/// acres, banks 3–4 ft high topped with hedges; to be checked against the research notes.)
pub fn bocage_terrain() -> Terrain {
    // Fields ~180 m wide and 200 m deep (Doubler 1988 gives ~180 × 370 m typical, irregular; see docs/03).
    let mut t = Terrain::flat(560.0, 700.0, 4.0);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        t.height_m[k] = (0.004 * y + 0.8 * (x / 90.0).sin() * (y / 130.0).cos()) as f32;
        if (x as i64 / 180 + y as i64 / 200) % 3 == 0 && !(100.0..500.0).contains(&y) { t.veg_height_m[k] = 0.8; t.veg_extinction[k] = 0.04; } // crops elsewhere
    }}
    let bank = |t: &mut Terrain, a: V2, b: V2| {
        t.walls.push(Wall { a, b, height_m: 1.0, thickness_m: 1.8, material: Material::Earth });
        t.walls.push(Wall { a, b, height_m: 2.8, thickness_m: 1.5, material: Material::Hedge });
    };
    for y in [100.0, 300.0, 500.0] { bank(&mut t, V2::new(10.0, y), V2::new(550.0, y)); }
    for x in [10.0, 190.0, 370.0, 550.0] { bank(&mut t, V2::new(x, 10.0), V2::new(x, 690.0)); }
    t
}
pub const BOCAGE_OBJ: V2 = V2 { x: 280.0, y: 302.0 };

pub fn bocage(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(280.0, 75.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(280.0, 304.0), -std::f64::consts::FRAC_PI_2, Some(300.0), cfg);
    }
    for p in w.persons.iter_mut() {
        if p.side == GER { p.posture = Posture::Kneeling; p.pos.y = p.pos.y.max(302.0); }
        if p.side == US { p.posture = Posture::Kneeling; p.pos.y = p.pos.y.min(97.0); }
    }
    // Firing ports cut through the hedges at each man's position on both banks, and two gates per field side.
    let ports: Vec<V2> = w.persons.iter().map(|p| V2::new(p.pos.x, if p.side == GER { 300.0 } else { 100.0 })).collect();
    w.terrain.cut_gaps(Material::Hedge, &ports, 1.2);
    w.terrain.cut_gaps(Material::Hedge, &[V2::new(100.0, 300.0), V2::new(460.0, 300.0), V2::new(230.0, 100.0), V2::new(330.0, 100.0)], 4.0);
    give_order(&mut w, us, Task::Assault { obj: BOCAGE_OBJ }, true);
    give_order(&mut w, ger, Task::Defend { pos: V2::new(280.0, 304.0), facing: -std::f64::consts::FRAC_PI_2 }, true);
    w
}

/// A broad valley 600 × 1600 m: a crest at y ≈ 450 with a farm wall, copses, scattered walls and a
/// wood at the north end.
pub fn crest_terrain() -> Terrain {
    let mut t = Terrain::flat(600.0, 1600.0, 4.0);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        let crest = 9.0 * (-((y - 450.0) / 120.0).powi(2)).exp();
        let swell = 4.0 * (-((y - 1000.0) / 150.0).powi(2)).exp();
        t.height_m[k] = (crest + swell + 1.2 * (x / 80.0).sin() * (y / 170.0).sin()) as f32;
        let copse = |cx: f64, cy: f64, r: f64| (x - cx).hypot(y - cy) < r;
        if copse(140.0, 700.0, 45.0) || copse(470.0, 860.0, 55.0) || copse(250.0, 1180.0, 40.0) { t.veg_height_m[k] = 8.0; t.veg_extinction[k] = 0.14; }
        if y > 1450.0 { t.veg_height_m[k] = 15.0; t.veg_extinction[k] = 0.12; }
        if (900.0..1050.0).contains(&y) && x > 300.0 { t.veg_height_m[k] = 0.9; t.veg_extinction[k] = 0.04; }
    }}
    t.walls.push(Wall { a: V2::new(150.0, 455.0), b: V2::new(450.0, 455.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(80.0, 820.0), b: V2::new(220.0, 830.0), height_m: 1.1, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(330.0, 640.0), b: V2::new(420.0, 650.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(560.0, 300.0), b: V2::new(560.0, 1300.0), height_m: 2.5, thickness_m: 1.5, material: Material::Hedge });
    t
}
pub const CREST_OBJ: V2 = V2 { x: 300.0, y: 455.0 };

pub fn counterattack(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(300.0, 452.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(300.0, 1420.0), -std::f64::consts::FRAC_PI_2, Some(200.0), cfg);
    }
    for p in w.persons.iter_mut().filter(|p| p.side == US) { p.posture = Posture::Kneeling; p.pos.y = p.pos.y.min(451.0); }
    give_order(&mut w, ger, Task::Assault { obj: CREST_OBJ }, true);
    give_order(&mut w, us, Task::Defend { pos: V2::new(300.0, 452.0), facing: std::f64::consts::FRAC_PI_2 }, true);
    w
}

pub fn meeting(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(300.0, 150.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(300.0, 1420.0), -std::f64::consts::FRAC_PI_2, Some(120.0), cfg);
    }
    for u in [us, ger] { for c in w.unit(u).children.clone() { w.unit_mut(c).formation = Formation::Wedge; } }
    give_order(&mut w, us, Task::Move { to: V2::new(300.0, 1300.0), formation: Formation::Wedge, pace: Pace::Walk }, true);
    give_order(&mut w, ger, Task::Move { to: V2::new(300.0, 300.0), formation: Formation::Wedge, pace: Pace::Walk }, true);
    w
}

// ------------------------------------------------------------------ Lanzerath ridge (vignette V1)
//
// Source: docs/03-sources-and-vignettes.md V1 (Della-Giustina 1996; Finch & Mordica 1992; Wijers 2009).
// Modelled: the frontal phase. Two German platoons assault at once, two more after 20 minutes
// (compressed; historically the attacks were hours apart). Every US man is in his own
// log-covered foxhole (core `Excavation`). Not modelled: the opening barrage
// (no US casualties), the .50 on the jeep, the wire fence (no movement obstacles yet), snow (no
// surface layer yet), the dusk flank attack through the woods.
// Check: frontal assaults fail with attacker losses far above defender losses.

/// 520 × 560 m: road with a ditch at y ≈ 180, open pasture rising ~9 m to a pine forest whose
/// edge is at y ≈ 420; US foxholes just inside the edge on a ~275 m front.
pub fn lanzerath_terrain() -> Terrain {
    let mut t = Terrain::flat(520.0, 560.0, 4.0); // y from the assembly area (south) to the forest (north)
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        // A low fold south of the road (y ≈ 110) hides the assembly area from the ridge. 5 m: the
        // least height whose dead ground (seen from a kneeling man on the ridge 9 m up and ~320 m
        // away) covers a standing man to ~200 m behind the crest, so the platoons form up unseen
        // and are first seen coming over it at ~320 m. Historically the attackers formed up in and
        // behind Lanzerath village and its road ditches, out of sight of the ridge (docs/03 V1);
        // the fold stands in for that dead ground (grade T: terrain sketch, not survey).
        let fold = 5.0 * (-((y - 110.0) / 30.0).powi(2)).exp();
        t.height_m[k] = (9.0 * ((y - 180.0) / 240.0).clamp(0.0, 1.0) + fold + 0.6 * (x / 70.0).sin()) as f32;
        if y > 420.0 { t.veg_height_m[k] = 14.0; t.veg_extinction[k] = 0.10; } // pines
        if x > 420.0 && y < 200.0 { t.veg_height_m[k] = 6.0; t.veg_extinction[k] = 0.3; } // village edge (no building model yet)
    }}
    // Road ditch: a shallow cut that gives cover to prone men on its north side.
    t.walls.push(Wall { a: V2::new(0.0, 186.0), b: V2::new(520.0, 186.0), height_m: 0.45, thickness_m: 1.0, material: Material::Earth });
    t
}
pub const LANZERATH_OBJ: V2 = V2 { x: 260.0, y: 424.0 };
/// Overhead cover of the I&R platoon's foxholes: logs with earth and snow over them, m (docs/03
/// V1: "log-covered, snow-camouflaged"; the position had been occupied since 11 Dec; thickness
/// grade D: a layer of 6–8 in logs and a little spoil, FM 5-15, 1944, from memory).
pub const LANZERATH_LOG_COVER_M: f64 = 0.3;

pub fn lanzerath(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let q_us = Quality { hold_mrad: 0.8, training_months: 10.0, proficiency: 0.7, cohesion: 0.7 }; // I&R platoon: picked men (grade D)
    let q_fj = Quality { hold_mrad: 1.1, training_months: 3.0, proficiency: 0.35, cohesion: 0.4 }; // 9th FJ Regt: newly raised, ex-Luftwaffe personnel (grade D, docs/03 V1)
    let mut fj_platoons = vec![];
    let mut squad_sectors = vec![];
    let us;
    {
        let mut b = Builder::new(&mut w);
        let sig = pack::current().signals(US);
        us = b.unit("I&R Platoon", US, Echelon::Platoon, None, sig.clone(), q_us);
        let edge_y = 424.0;
        // 18 men + 4-man FO team = 22 (docs/03 V1): HQ of 4 and three squads of 6. Weapons: M1
        // rifles and carbines, 2 BAR, 1 light MG. The HQ starts where the platoon leader's drill
        // places him in a defence (40 m behind the line), so nobody has to move at the start.
        let hq = [(Billet::PlatoonLeader, "M1 carbine", 90), (Billet::PlatoonSergeant, "M1 rifle", 150), (Billet::Messenger, "M1 rifle", 120), (Billet::Rifleman, "M1 carbine", 90)];
        for (i, (bt, wp, sp)) in hq.into_iter().enumerate() {
            let pos = V2::new(252.0 + i as f64 * 5.0, edge_y + 40.0);
            b.person(us, bt, wp, sp, 3, pos, std::f64::consts::FRAC_PI_2, q_us);
            b.w.terrain.excavations.push(Excavation::foxhole(pos, LANZERATH_LOG_COVER_M));
        }
        let squads: [&[(Billet, &str, u32)]; 3] = [
            &[(Billet::SquadLeader, "M1 rifle", 150), (Billet::AutoRifleman, "M1918A2 BAR", 400), (Billet::AsstAutoRifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 carbine", 90)],
            &[(Billet::SquadLeader, "M1 rifle", 150), (Billet::MgGunner, "M1919A4", 1250), (Billet::MgAssistant, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 carbine", 90)],
            &[(Billet::SquadLeader, "M1 rifle", 150), (Billet::AutoRifleman, "M1918A2 BAR", 400), (Billet::AsstAutoRifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 carbine", 90)],
        ];
        for (s, roster) in squads.iter().enumerate() {
            let sq = b.unit(&format!("{} Squad", ["1st", "2nd", "3rd"][s]), US, Echelon::Squad, Some(us), sig.clone(), q_us);
            b.w.unit_mut(sq).formation = Formation::Line;
            let x0 = 130.0 + s as f64 * 92.0;
            squad_sectors.push((sq, V2::new(x0 + (roster.len() - 1) as f64 * 6.5, edge_y + 2.0)));
            for (i, (bt, wp, sp)) in roster.iter().enumerate() {
                let pos = V2::new(x0 + i as f64 * 13.0, edge_y + 2.0);
                b.person(sq, *bt, wp, *sp, 4, pos, std::f64::consts::FRAC_PI_2, q_us);
                // His foxhole, log-covered (docs/03 V1): standing on its floor he shows head and
                // shoulders over the parapet; crouched he is below ground (core `Excavation::foxhole`).
                b.w.terrain.excavations.push(Excavation::foxhole(pos, LANZERATH_LOG_COVER_M));
            }
        }
        // German paratroop platoons, formed up behind the road ditch.
        let fj_cfg = ScenarioConfig { ger_quality: q_fj, ..cfg.clone() };
        for k in 0..4 {
            let x = [170.0, 350.0, 120.0, 400.0][k];
            let y = if k < 2 { 70.0 } else { 40.0 };
            let u = build_unit(&mut b, "german_platoon", V2::new(x, y), std::f64::consts::FRAC_PI_2, Some(140.0), &fj_cfg);
            b.w.unit_mut(u).name = format!("FJ Zug {}", k + 1);
            for c in b.w.unit(u).children.clone() { let n = format!("FJ{} {}", k + 1, b.w.unit(c).name); b.w.unit_mut(c).name = n; }
            fj_platoons.push(u);
        }
    }
    // The US stand in their holes watching their sectors; the paratroopers lie in the assembly area.
    for p in w.persons.iter_mut() { p.posture = if p.side == US { Posture::Standing } else { Posture::Prone }; }
    // Bouck's platoon held fire until the attackers reached the wire ~100 m out (docs/03 V1).
    // The position had been occupied since 11 Dec: every man had been briefed on his squad's
    // sector and on the fire order before the attack, so the orders are in each man's belief
    // from the start (without them a man holds no order and fires at will).
    let south = -std::f64::consts::FRAC_PI_2;
    give_order(&mut w, us, Task::Defend { pos: V2::new(260.0, 426.0), facing: south }, false);
    let po = w.unit(us).orders[0].clone();
    for m in w.unit(us).members.clone() { if !w.person(m).belief.orders.iter().any(|x| x.id == po.id) { w.person_mut(m).belief.orders.push(po.clone()); } }
    for (sq, centre) in squad_sectors {
        give_order(&mut w, sq, Task::Defend { pos: centre, facing: south }, false);
        let o = w.unit(sq).orders[0].clone();
        for m in w.unit(sq).members.clone() { if !w.person(m).belief.orders.iter().any(|x| x.id == o.id) { w.person_mut(m).belief.orders.push(o.clone()); } }
    }
    for (k, u) in fj_platoons.into_iter().enumerate() {
        let obj = V2::new([200.0, 320.0, 160.0, 360.0][k], 424.0);
        give_order(&mut w, u, Task::Assault { obj }, true);
        if k >= 2 {
            // Second wave: 20 minutes later.
            let l = w.unit_leader(u).unwrap();
            for o in w.person_mut(l).belief.orders.iter_mut() { o.trigger = rb_core::c2::Trigger::AtTime(1200.0); }
            for o in w.unit_mut(u).orders.iter_mut() { o.trigger = rb_core::c2::Trigger::AtTime(1200.0); }
        }
    }
    w
}

// ------------------------------------------------------------------ order-trace drills

/// Flat, open, quiet ground 400 × 400 m (ambient 40 dB): nothing between the men.
pub fn relay_terrain() -> Terrain { Terrain::flat(400.0, 400.0, 4.0) }

/// Where the rifleman is sent: 200 m north of his start.
pub const RELAY_POINT: V2 = V2 { x: 230.0, y: 300.0 };
/// The leader's start; the rifleman starts 30 m east of him.
pub const RELAY_LEADER: V2 = V2 { x: 200.0, y: 100.0 };

/// Order-trace drill (docs/01 §9.5, life of an order). One US section: the leader (a
/// platoon-echelon leader) and one rifleman 30 m east of him, who forms a one-man team under
/// him. Orders in this model address units, so "send the rifleman" is an order to the team.
/// The leader holds a move order for the team to `RELAY_POINT`, 200 m north of the rifleman,
/// and must pass it on by voice. No enemy. Everything that happens follows from one shouted
/// order: when it is received, adopted, acknowledged and acted on is fixed in advance by the
/// test `relay_order_trace` (crates/sim/tests/relay.rs).
pub fn relay(cfg: &ScenarioConfig, terrain: &Terrain) -> World { relay_world(cfg, terrain, 1) }

/// Variant of [`relay`] with two riflemen, 30 m east and 30 m north-east of the leader, each a
/// one-man team, and an order for each: the leader can say only one at a time.
pub fn relay2(cfg: &ScenarioConfig, terrain: &Terrain) -> World { relay_world(cfg, terrain, 2) }

fn relay_world(cfg: &ScenarioConfig, terrain: &Terrain, riflemen: usize) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let sec;
    {
        let mut b = Builder::new(&mut w);
        let q = cfg.us_quality;
        let sig = if cfg.no_whistles { SignalPlan::default() } else { pack::current().signals(US) };
        sec = b.unit("Section", US, Echelon::Platoon, None, sig.clone(), q);
        b.person(sec, Billet::PlatoonLeader, "M1 carbine", 45, 2, RELAY_LEADER, std::f64::consts::FRAC_PI_2, q);
        for k in 0..riflemen {
            let team = b.unit(&format!("Team {}", k + 1), US, Echelon::Squad, Some(sec), sig.clone(), q);
            let off = if k == 0 { V2::new(30.0, 0.0) } else { V2::new(21.2, 21.2) };
            b.person(team, Billet::Rifleman, "M1 rifle", 88, 2, RELAY_LEADER + off, std::f64::consts::FRAC_PI_2, q);
        }
    }
    // The leader's order: take the team(s) to the point. With two teams the leader's plan
    // spreads them 40 m apart across the direction of march (doctrine `PassOn`).
    give_order(&mut w, sec, Task::Move { to: RELAY_POINT, formation: Formation::Wedge, pace: Pace::Walk }, true);
    w
}

// ------------------------------------------------------------------ marches (P9 Element tests)

/// Rolling farmland without cover or crops, `width` × `depth` m: gentle hills of a few metres
/// (slopes up to ~3 %), so the march speed law sees slope but no vegetation.
pub fn march_terrain_sized(width: f64, depth: f64, cell: f64) -> Terrain {
    let mut t = Terrain::flat(width, depth, cell);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        t.height_m[j * t.nx + i] = (6.0 * (y / 450.0).sin() * (x / 700.0).cos() + 0.002 * y) as f32;
    }}
    t
}

/// Long approach: the hedgerow position (a German platoon behind a stone wall at a wood edge)
/// at the end of a 3.2 km movement to contact over rolling farmland, 600 × 3600 m. The US platoon is an
/// Element for the first ~1.8 km (beyond the detection bound, `FidelityPolicy::refine_m`).
pub fn approach_terrain() -> Terrain {
    let mut t = march_terrain_sized(600.0, 3600.0, 4.0);
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        if (2820.0..3020.0).contains(&y) { t.veg_height_m[k] = 0.9; t.veg_extinction[k] = 0.04; } // standing wheat
        if y > 3315.0 { t.veg_height_m[k] = 15.0; t.veg_extinction[k] = 0.12; } // wood behind the German line
        if (80.0..160.0).contains(&x) && (3080.0..3160.0).contains(&y) { t.veg_height_m[k] = 6.0; t.veg_extinction[k] = 0.15; } // copse
    }}
    t.walls.push(Wall { a: V2::new(60.0, 3300.0), b: V2::new(540.0, 3300.0), height_m: 0.8, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(200.0, 2960.0), b: V2::new(330.0, 2960.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t
}
pub const APPROACH_OBJ: V2 = V2 { x: 300.0, y: 3300.0 };

pub fn approach(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let (us, ger);
    {
        let mut b = Builder::new(&mut w);
        us = build_unit(&mut b, "us_platoon", V2::new(300.0, 120.0), std::f64::consts::FRAC_PI_2, None, cfg);
        ger = build_unit(&mut b, "german_platoon", V2::new(300.0, 3306.0), -std::f64::consts::FRAC_PI_2, Some(360.0), cfg);
    }
    for p in w.persons.iter_mut().filter(|p| p.side == GER) { p.posture = Posture::Kneeling; }
    // A movement to contact at the walk (FM 7-10, 1942: the approach march), onto the position.
    give_order(&mut w, us, Task::Move { to: APPROACH_OBJ, formation: Formation::Wedge, pace: Pace::Walk }, true);
    give_order(&mut w, ger, Task::Defend { pos: V2::new(300.0, 3306.0), facing: -std::f64::consts::FRAC_PI_2 }, true);
    w
}

/// Platoons abreast of one another on a march front, at most 9 to a row 250 m apart, rows
/// 400 m apart.
pub const MARCH_FRONT_M: f64 = 250.0;
pub const MARCH_ROW_M: f64 = 400.0;

/// Size of the map for `platoons` marching `march_m` (width, depth), m.
pub fn march_extent(platoons: usize, march_m: f64) -> (f64, f64) {
    let cols = platoons.clamp(1, 9);
    let rows = platoons.div_ceil(cols);
    (400.0 + (cols - 1) as f64 * MARCH_FRONT_M, 450.0 + (rows - 1) as f64 * MARCH_ROW_M + march_m)
}

/// `platoons` US rifle platoons (a company is 3, a battalion 9, a regiment 27 rifle
/// platoons) marching north in wedges at the walk, each to a point straight ahead at the far
/// end of the map. No enemy.
pub fn march_world(cfg: &ScenarioConfig, terrain: &Terrain, platoons: usize) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let cols = platoons.clamp(1, 9);
    let rows = platoons.div_ceil(cols);
    let x0 = (terrain.width_m() - (cols - 1) as f64 * MARCH_FRONT_M) / 2.0;
    let mut plts = vec![];
    {
        let mut b = Builder::new(&mut w);
        for k in 0..platoons {
            let c = V2::new(x0 + (k % cols) as f64 * MARCH_FRONT_M, 150.0 + (k / cols) as f64 * MARCH_ROW_M);
            plts.push((build_unit(&mut b, "us_platoon", c, std::f64::consts::FRAC_PI_2, None, cfg), c));
        }
    }
    let end = terrain.depth_m() - 300.0 - (rows - 1) as f64 * MARCH_ROW_M;
    for (u, c) in plts {
        let to = V2::new(c.x, c.y + end - 150.0);
        give_order(&mut w, u, Task::Move { to, formation: Formation::Wedge, pace: Pace::Walk }, true);
    }
    w
}

/// Company road march (3 platoons, 3.25 km), no enemy: arrival times coarse against fine.
pub fn march_terrain() -> Terrain { let (x, y) = march_extent(3, 3250.0); march_terrain_sized(x, y, 4.0) }
pub fn march(cfg: &ScenarioConfig, terrain: &Terrain) -> World { march_world(cfg, terrain, 3) }
pub const MARCH_OBJ: V2 = V2 { x: 450.0, y: 3400.0 };
