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
use rb_core::terrain::Terrain;
use rb_core::world::{NoiseField, SideInfo, World};
use rb_core::{PersonId, Rng, Side, UnitId, V2};
use std::sync::Arc;

/// Time limit of a scenario run unless one is given (`ScenarioConfig::default`), s.
pub const DEFAULT_LIMIT_S: f64 = 1800.0;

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
    /// The named presets, as the command line takes them (`--quality SIDE=NAME`).
    pub const PRESETS: [(&'static str, Quality); 3] = [("trained", Quality::TRAINED), ("green", Quality::GREEN), ("veteran", Quality::VETERAN)];
    pub fn named(name: &str) -> Option<Quality> { Quality::PRESETS.iter().find(|p| p.0 == name).map(|p| p.1) }
    /// The preset this is, if any.
    pub fn name(&self) -> Option<&'static str> {
        Quality::PRESETS.iter().find(|(_, q)| q.hold_mrad == self.hold_mrad && q.training_months == self.training_months && q.proficiency == self.proficiency && q.cohesion == self.cohesion).map(|p| p.0)
    }
}

/// The knobs of one run of a scenario. Sides are indices (`Side(i)`), with no nation in them:
/// which army fights on which side is the pack's (`pack.toml` `sides`).
#[derive(Clone, Debug)]
pub struct ScenarioConfig {
    pub seed: u64,
    /// Troop quality of each side, by side index (a side past the end takes the last).
    pub quality: [Quality; 2],
    /// Variant flags of this run: names an organisation table's members test (`unless`, `only`,
    /// e.g. the 1944 pack's `no_bar`, `no_mg`) or a scenario builder reads. A flag nothing reads
    /// changes nothing.
    pub variants: std::collections::BTreeSet<String>,
    /// Disable whistle signals (signal plans emptied).
    pub no_whistles: bool,
    /// Scenario time limit, s.
    pub time_limit_s: f64,
}
impl Default for ScenarioConfig {
    fn default() -> Self { ScenarioConfig { seed: 1, quality: [Quality::TRAINED; 2], variants: Default::default(), no_whistles: false, time_limit_s: DEFAULT_LIMIT_S } }
}
impl ScenarioConfig {
    /// Troop quality of a side.
    pub fn quality(&self, side: Side) -> Quality { self.quality[(side.0 as usize).min(self.quality.len() - 1)] }
    /// Is a variant flag set (`false` for any name not set, known or not).
    pub fn variant(&self, flag: &str) -> bool { self.variants.contains(flag) }
    /// Set a variant flag.
    pub fn set_variant(&mut self, flag: &str) { self.variants.insert(flag.to_string()); }
}

pub struct Builder<'a> {
    pub w: &'a mut World,
    rng: Rng,
    /// Men built from now on carry the approach-march load (the pack's `load.approach_kg` on
    /// top of the fighting load's equipment): a march, not an assault.
    pub approach_load: bool,
}

impl<'a> Builder<'a> {
    pub fn new(w: &'a mut World) -> Self { let rng = Rng::stream(w.seed, &[tag::SETUP]); Builder { w, rng, approach_load: false } }

    pub fn unit(&mut self, name: &str, side: Side, echelon: Echelon, parent: Option<UnitId>, signals: SignalPlan, q: Quality) -> UnitId {
        let id = UnitId(self.w.units.len() as u32);
        self.w.units.push(Unit { id, name: name.into(), side, echelon, parent, children: vec![], members: vec![], formation: Formation::Wedge, interval_m: 10.0, orders: vec![], signals, proficiency: q.proficiency, cohesion: q.cohesion, fidelity: Fidelity::Entity, element: None, close_order: false, army: 0 });
        if let Some(p) = parent { self.w.unit_mut(p).children.push(id); }
        id
    }

    pub fn person(&mut self, unit: UnitId, billet: Billet, weapon: &str, spare: u32, grenades: u32, pos: V2, facing: f64, q: Quality) -> PersonId {
        let side = self.w.unit(unit).side;
        let wt = self.w.catalogue.find(weapon).unwrap_or_else(|| panic!("unknown weapon {weapon}"));
        let cap = self.w.catalogue.weapon(wt).capacity;
        let wmass = self.w.catalogue.weapon(wt).mass_kg.v();
        let cartridge_kg = self.w.catalogue.weapon(wt).cartridge_kg.v();
        let (grenade_name, smoke_name) = pack::current().throwables_of(side);
        let grenade_type = self.w.catalogue.find_throwable(grenade_name);
        let smoke_type = self.w.catalogue.find_throwable(smoke_name);
        let grenade_kg = grenade_type.map_or(0.0, |g| self.w.catalogue.throwable(g).mass_kg.v());
        let phy = &pack::current().physique;
        let role_kg = phy.role(billet).map_or(0.0, |r| r.kg);
        // the load of the man's army (`[load.army.<id>]`), else the pack's
        let army = match self.w.unit(unit).army { 0 => pack::current().army(side).id, k => pack::current().allies[k as usize - 1].0.id };
        let (eq_kg, ap_kg) = phy.load_of(army);
        let equipment_kg = eq_kg + if self.approach_load { ap_kg } else { 0.0 };
        // Carried load (docs/19): clothing and equipment of the fighting (or approach-march)
        // load and his role's equipment from the pack (`[load]`), weapon, ammunition
        // (WeaponType::cartridge_kg), grenades. A crew's ammunition is shared out and the
        // heavy roles go to the stronger men after the world is built (`physique::assign`).
        let kit = Kit { weapon: Some(WeaponState { ty: wt, loaded: cap, spare, stoppage: false, sight_m: None }), grenades, smoke_grenades: if billet.is_leader() { 1 } else { 0 }, grenade_type, smoke_type,
            carried_kg: equipment_kg + role_kg + wmass + spare as f64 * cartridge_kg + grenades as f64 * grenade_kg,
            load: Load { equipment_kg, role_kg, crew_ammo_kg: 0.0, mates_ammo_kg: 0.0 }, first_aid_dressings: 1, second: None, radio: None };
        self.person_with_kit(unit, billet, kit, pos, facing, q)
    }

    /// Build an unarmed staff member with Kit::default(), or supply a custom load.
    pub fn person_with_kit(&mut self, unit: UnitId, billet: Billet, kit: Kit, pos: V2, facing: f64, q: Quality) -> PersonId {
        let id = PersonId(self.w.persons.len() as u32);
        let side = self.w.unit(unit).side;
        let build = pack::current().physique.build(q.name());
        let seed = self.w.seed;
        let r = &mut self.rng;
        let hold = (q.hold_mrad * (1.0 + 0.25 * r.normal())).clamp(0.4, 3.0);
        let leader = billet.is_leader();
        let p = Person {
            id, name: format!("{:?} {}", billet, id.0), side, unit, billet,
            pos, facing, posture: Posture::Standing, vel: V2::ZERO, move_to: None, pace: Pace::Walk, rush_s: 0.0,
            body: Body::default(), nerve: Nerve::default(),
            skills: Skills { hold_mrad: hold, fieldcraft: (0.5 + 0.15 * r.normal()).clamp(0.1, 0.95), leadership: if leader { (0.65 + 0.15 * r.normal()).clamp(0.2, 1.0) } else { (0.35 + 0.1 * r.normal()).clamp(0.0, 0.8) }, training_months: q.training_months, combat_days: 0.0 },
            kit,
            // (the body-mass draw stays at its place in the setup stream; fitness has its own)
            physio: crate::physique::draw(build, r.normal(), seed, id.0),
            busy: Busy::Free, aim: None, last_shot_t: -1e9, watch: None, belief: Belief::default(), carrying: None, out_of_action: false,
        };
        self.w.persons.push(p);
        self.w.unit_mut(unit).members.push(id);
        id
    }

    /// Give a man a second weapon slung (with its spare rounds) and a radio set (docs/15); his
    /// load grows by their mass. Nothing changes when neither is given.
    pub fn issue(&mut self, id: PersonId, second: Option<(&str, u32)>, radio: Option<&str>) {
        if let Some((w, spare)) = second {
            let wt = self.w.catalogue.find(w).unwrap_or_else(|| panic!("unknown weapon {w}"));
            let t = self.w.catalogue.weapon(wt);
            let (cap, kg) = (t.capacity, t.mass_kg.v() + spare as f64 * t.cartridge_kg.v());
            let p = self.w.person_mut(id);
            p.kit.second = Some(WeaponState { ty: wt, loaded: cap, spare, stoppage: false, sight_m: None });
            p.kit.carried_kg += kg;
        }
        if let Some(n) = radio {
            let net = rb_data::org::net(n, "radio").unwrap_or_else(|e| panic!("{e}"));
            let p = self.w.person_mut(id);
            p.kit.radio = Some(net);
            // SCR-536 with its batteries ~2.3 kg (5 lb; TM 11-235 as commonly quoted, grade B).
            p.kit.carried_kg += if net == rb_core::c2::Net::Infantry { 2.3 } else { 0.0 };
        }
    }

    pub fn jitter(&mut self, sd: f64) -> V2 { V2::new(self.rng.gauss(0.0, sd), self.rng.gauss(0.0, sd)) }
}

pub fn empty_world(seed: u64, terrain: Terrain, catalogue: Catalogue) -> World {
    World { t: 0.0, tick: 0, dt: 0.1, seed, terrain, catalogue, sides: vec![SideInfo { name: "US".into() }, SideInfo { name: "German".into() }], persons: vec![], units: vec![], noise: NoiseField { ambient_db: 40.0, recent: vec![], memory_s: 2.0 }, log: EventLog::default(), initial_positions: Default::default(), next_msg: 1, wind: V2::new(3.0, 0.0), smoke: vec![], thrown: vec![], blank_fire: false, fires: vec![], light: Default::default(), weather: Default::default(), platforms: vec![], aboard: vec![], phones: vec![], riders: vec![], eng: Default::default(), arrivals: Default::default(), missiles: Default::default() }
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
    build_platoon(b, org, centre, facing, frontage, false, cfg)
}

pub(crate) fn build_platoon(b: &mut Builder, org: &str, centre: V2, facing: f64, frontage: Option<f64>, fit: bool, cfg: &ScenarioConfig) -> UnitId {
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
        let id = b.person(plt, m.role, m.weapon, m.spare, m.grenades.unwrap_or(h.group.grenades), hq + left * (i as f64 * h.step_m + h.first_m) + j, facing, q);
        b.issue(id, m.second, m.radio);
    }
    let mid = (sqs.names.len() as f64 - 1.0) / 2.0;
    let roster = sqs.group.roster(&flag);
    // The frontage layout allots an equal strip to each line squad.
    // Centre even ranks between the middle two places. Preserve the
    // table interval when it fits and leave half a place at each end.
    let strip = if fit { frontage.unwrap() / sqs.names.len() as f64 } else { 0.0 };
    let interval = if fit {
        sqs.place_interval_m.min(strip / roster.len().max(1) as f64)
    } else { sqs.place_interval_m };
    for (s, name) in sqs.names.iter().enumerate() {
        let sq = b.unit(name, side, sqs.echelon, Some(plt), sig.clone(), q);
        b.w.unit_mut(sq).formation = sqs.formation;
        let lateral = match sqs.spacing {
            _ if fit => (s as f64 - mid) * strip,
            Spacing::Fixed(d) => (s as f64 - mid) * d,
            Spacing::FrontageShare(k) => (s as f64 - mid) * frontage.unwrap_or_else(|| panic!("{org}: its squads share a frontage; give one")) / k,
        };
        let base = centre + left * lateral;
        for (i, m) in roster.iter().enumerate() {
            let mut o = formation_offset(sqs.formation, i, interval);
            let mut j = b.jitter(sqs.group.jitter_m);
            if fit {
                if roster.len() % 2 == 0 { o.y -= interval * 0.5; }
                // Keep longitudinal scatter and the original random stream.
                // Lateral scatter stays in the middle two thirds of a place.
                let across = j.dot(left);
                j = j + left * (across.clamp(-interval / 3.0, interval / 3.0) - across);
            }
            let id = b.person(sq, m.role, m.weapon, m.spare, m.grenades.unwrap_or(sqs.group.grenades), base + fwd * o.x + left * o.y + j, facing, q);
            b.issue(id, m.second, m.radio);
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

/// Where a scenario is listed (the replay browser's sections, `rb gallery` manifest `section`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// Recreations of documented fights, checked against their records.
    History,
    /// Engagements on representative ground.
    Battle,
    /// Training field: no live enemy (rb-sim `drills`).
    Drill,
    /// Close-combat exercises (rb-sim `exercises`).
    Cqb,
    /// Marches and command tests.
    Other,
}
impl Section {
    pub fn id(self) -> &'static str {
        match self { Section::History => "history", Section::Battle => "battle", Section::Drill => "drill", Section::Cqb => "cqb", Section::Other => "other" }
    }
    /// The gallery manifest's older `kind` label (viewers before the `section` field).
    pub fn legacy_kind(self) -> &'static str {
        match self { Section::History => "historical vignette", Section::Battle => "battle", Section::Drill => "training drill", Section::Cqb => "close-combat exercise", Section::Other => "other" }
    }
}

/// Whether a scenario is finished. `Wip` scenarios are left out of every list that runs all
/// scenarios (`registry`, `ready`: tests, fingerprint, validate, gallery) unless `RB_WIP=1`;
/// they still run by name (`find`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Ready, Wip }

/// Makes a scenario's terrain.
pub type TerrainFn = Arc<dyn Fn() -> Terrain + Send + Sync>;
/// Builds a scenario's world (forces, kit, orders) on its terrain.
pub type BuildFn = Arc<dyn Fn(&ScenarioConfig, &Terrain) -> World + Send + Sync>;

/// A scenario: terrain, forces, orders and the end condition, and how it is presented. Either a
/// data file of its pack (`data/eras/<pack>/scenarios/<name>.toml`, [`crate::scenario_data`],
/// docs/11) or, for what needs code, one Rust file under `crates/sim/src/scenarios/<era>/`
/// with `pub fn scenario() -> Scenario`, registered by crates/sim/build.rs (no list to edit).
#[derive(Clone)]
pub struct Scenario {
    pub name: &'static str,
    /// Position in every list (`all`): lists are sorted by it, then by name. Any free number.
    pub order: u32,
    pub status: Status,
    /// Presentation: a short title, a place/date line, the section and a sub-group within it
    /// (`""`: none), and the viewer's biome (`None`: the era's default).
    pub title: &'static str,
    pub subtitle: &'static str,
    pub section: Section,
    pub group: &'static str,
    pub biome: Option<&'static str>,
    pub summary: &'static str,
    pub terrain: TerrainFn,
    pub build: BuildFn,
    pub kind: Kind,
    pub casualty_transfer: Option<rb_data::scenario::CasualtyTransfer>,
    pub course: Option<rb_data::scenario::Course>,
    pub battalion_relief: Option<rb_data::scenario::ReliefDef>,
    /// Named end conditions (a data scenario's `[[outcome.end]]`) that replace the built-in
    /// rules of `kind` (`crate::outcome`); `None`: those rules.
    pub ends: Option<Arc<Vec<rb_data::scenario::End>>>,
    /// Seconds the run goes on after the built-in rules of `kind` are met, other than at the
    /// time limit (`[outcome] run_on_s`; named rules carry their own). 0: it ends then.
    pub run_on_s: f64,
    pub attacker: Side,
    pub objective: V2,
    /// Id of the era pack the scenario is built from (a built-in pack, rb-data `BUILTIN`; docs/06
    /// §3.1 "Scenarios name their pack"). One pack per process: the harness selects this pack
    /// before the scenario is built (`pack::select_for`), and runs scenarios of other packs in a
    /// child process each.
    pub pack: &'static str,
    /// `rb gallery`: time limit (s), track rate (`None`: the gallery's), and number of seeds
    /// (`None`: the gallery's `--runs-per`).
    pub gallery_limit_s: f64,
    pub gallery_hz: Option<u32>,
    pub gallery_seeds: Option<u32>,
}

/// Every scenario, `Wip` ones included, in `order`: the Rust ones and the data files of the
/// packs (`scenario_data::scenarios`).
pub fn all() -> Vec<Scenario> {
    let mut v = crate::scenarios::collect();
    v.extend(crate::scenario_data::scenarios());
    v.sort_by(|a, b| a.order.cmp(&b.order).then(a.name.cmp(b.name)));
    // Force generation after every build: crew ammunition shared out, heavy roles to the
    // stronger men (`physique::assign`, the pack's `[load]`).
    for s in &mut v { assign_physique(s); }
    v
}

/// `all` for one pack, without reading any other: the Rust scenarios of `pack` and those of its
/// scenario files, `Wip` ones included, in `order`; and the files that did not load. For a host
/// that holds a single pack (the browser build), where `all` would ask for every built-in one.
pub fn of_pack(pack: &'static rb_data::Pack) -> (Vec<Scenario>, Vec<rb_data::Error>) {
    let mut v: Vec<Scenario> = crate::scenarios::collect().into_iter().filter(|s| s.pack == pack.id).collect();
    let (data, errors) = crate::scenario_data::load(pack);
    v.extend(data);
    v.sort_by(|a, b| a.order.cmp(&b.order).then(a.name.cmp(b.name)));
    for s in &mut v { assign_physique(s); }
    (v, errors)
}

/// Apply the same initialization when loading a single pack in isolation.
pub fn assign_physique(s: &mut Scenario) {
    let build = s.build.clone();
    s.build = Arc::new(move |cfg: &ScenarioConfig, t: &Terrain| { let mut w = build(cfg, t); crate::physique::assign(&mut w, &pack::current().physique); w });
}

/// Whether `Wip` scenarios are listed too (`RB_WIP=1`).
pub fn with_wip() -> bool { std::env::var("RB_WIP").is_ok_and(|v| v == "1") }

/// Every finished scenario (`Status::Ready`; all with `RB_WIP=1`), in `order`.
pub fn ready() -> Vec<Scenario> { all().into_iter().filter(|s| s.status == Status::Ready || with_wip()).collect() }

/// The finished scenarios other than the close-combat exercises and the training-field drills
/// (`exercises::registry`, `drills::registry`): battles, historical actions, marches and
/// command tests, the set `--scenario all`, `validate` and the scenario tests run.
pub fn registry() -> Vec<Scenario> { ready().into_iter().filter(|s| !matches!(s.section, Section::Cqb | Section::Drill)).collect() }

/// A scenario by name, `Wip` or not.
pub fn find(name: &str) -> Option<Scenario> { all().into_iter().find(|s| s.name == name) }

/// What a scenario file needs, in one import (`use crate::scenario::prelude::*;`).
pub mod prelude {
    pub use super::{build_unit, empty_world, formation_offset, give_order, Builder, Kind, Quality, Scenario, ScenarioConfig, Section, Status, DEFAULT_LIMIT_S, RAID_CLEAR_M};
    pub use crate::pack;
    pub use rb_core::c2::{Order, SignalPlan, Task, Trigger};
    pub use rb_core::org::{Billet, Echelon, Formation};
    pub use rb_core::person::{Pace, Posture};
    pub use rb_core::terrain::{Excavation, Material, Obstacle, Terrain, Wall};
    pub use rb_core::world::{AreaFire, SideInfo, World};
    pub use rb_core::{PersonId, Side, UnitId, V2};
    pub use std::f64::consts::FRAC_PI_2;
    pub use std::sync::Arc;
}
