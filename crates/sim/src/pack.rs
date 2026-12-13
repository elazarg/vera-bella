//! The era pack a process runs (docs/06 §3.1, steps 4-5): loaded and checked once, before the
//! first scenario is built, then read by the scenario builders (catalogue, organisation tables,
//! signal plans, grenade issue) and by [`default_controllers`](crate::default_controllers)
//! (doctrine by side). The kernel never reads it (P7: no I/O in the kernel).
//!
//! [`select`] chooses a pack (the harness's `--pack DIR`); without it the built-in 1944 pack
//! is used. One pack per process: the role traits it installs into rb-core are process-wide.
//!
//! Every scenario names its pack (`Scenario::pack`, a built-in pack id). [`select_for`] selects
//! it before the scenario is built; [`in_use`] tells whether a scenario can run in this process.
//! The harness runs the scenarios of other packs in child processes (docs/06 §3.1, "Scenarios
//! name their pack").
use rb_core::c2::SignalPlan;
use rb_core::data::{Catalogue, Param};
use rb_core::Side;
use rb_data::org::{Army, OrgUnit};
use rb_data::Pack;
use rb_doctrine::DoctrineParams;
use std::sync::{Arc, OnceLock};

/// A loaded era pack, in the typed form the scenario layer reads.
pub struct Era {
    pub pack: &'static Pack,
    pub catalogue: Catalogue,
    /// The army of each scenario side, by side index.
    pub sides: Vec<Army>,
    /// Doctrine and signal plan of each side's army, by side index.
    doctrines: Vec<Arc<DoctrineParams>>,
    signals: Vec<SignalPlan>,
    /// Allied armies (an `[army.*]` with `side`), with their doctrine and signal plan: a unit's
    /// `army` k > 0 is the (k-1)-th of these.
    pub allies: Vec<(rb_data::org::Army, Arc<DoctrineParams>, SignalPlan)>,
    pub units: Vec<OrgUnit>,
    /// Area-fire munitions (`[[munition]]`, rb-core `Munition`).
    pub munitions: Vec<rb_core::data::Munition>,
    /// Physique by troop quality, loads by role and the selection rule (`crate::physique`).
    pub physique: crate::physique::PackPhysique,
    /// Field engineering (`engineering.toml`, docs/20): wire kinds, mine types, tools.
    pub eng: rb_core::engineering::Engineering,
}

static ERA: OnceLock<Era> = OnceLock::new();

/// Model parameters a pack may name instead of giving a value (`{ param = "FRAG_RADIUS" }`):
/// the registered rb-effects parameters.
fn model_param(name: &str) -> Option<Param> { rb_effects::params::all().into_iter().find(|(n, _)| *n == name).map(|(_, p)| p) }

fn load(pack: &'static Pack) -> Result<Era, rb_data::Error> {
    rb_data::install_roles(Some(pack))?;
    let mut catalogue = rb_data::catalogue::catalogue(pack, &model_param)?;
    rb_data::platform::load(pack, &mut catalogue)?;
    let sides = rb_data::org::sides(pack)?;
    let mut doctrines = vec![];
    let mut signals = vec![];
    for a in &sides {
        doctrines.push(Arc::new(DoctrineParams::from_pack(pack, a.doctrine)?));
        signals.push(rb_data::org::signals(pack, a.doctrine)?);
        for t in [a.grenade, a.smoke] {
            if !t.is_empty() && catalogue.find_throwable(t).is_none() { return Err(rb_data::Error(format!("army.{}: no throwable {t:?} in the catalogue", a.id))) }
        }
    }
    let mut allies = vec![];
    for a in rb_data::org::allies(pack)? {
        let d = Arc::new(DoctrineParams::from_pack(pack, a.doctrine)?);
        let sig = rb_data::org::signals(pack, a.doctrine)?;
        allies.push((a, d, sig));
    }
    let units = rb_data::org::unit_ids(pack).into_iter().map(|id| rb_data::org::unit(pack, id)).collect::<Result<Vec<_>, _>>()?;
    for u in &units {
        for m in u.hq.group.members.iter().chain(&u.squads.group.members) {
            if catalogue.find(m.weapon).is_none() { return Err(rb_data::Error(format!("unit.{}: no weapon {:?} in the catalogue", u.id, m.weapon))) }
        }
    }
    let munitions = rb_data::catalogue::munitions(pack, &model_param)?;
    apply_params(pack)?;
    let physique = crate::physique::load(pack)?;
    let names: Vec<&str> = munitions.iter().map(|m| m.name).collect();
    let eng = rb_data::engineering::load(pack, &names)?;
    Ok(Era { pack, catalogue, sides, doctrines, signals, allies, units, munitions, physique, eng })
}

/// Model-parameter overrides of a pack: its `[params]` table, `NAME = { value, unit, grade,
/// source }` (every part required: an override carries its own provenance), in file order.
fn params(pack: &'static Pack) -> Result<Vec<(&'static str, Param)>, rb_data::Error> {
    let Some(v) = pack.root.get("params") else { return Ok(vec![]) };
    let t = v.as_table().ok_or_else(|| rb_data::Error(format!("params: expected a table, found {}", v.type_name())))?;
    let mut out = vec![];
    for k in t.keys() {
        if t.get(k).and_then(rb_data::Value::as_table).is_none() { return Err(rb_data::Error(format!("params.{k}: expected a {{ value, unit, grade, source }} record"))) }
        out.push((k, rb_data::read::param(t, k, None, &|_| None, "params")?));
    }
    Ok(out)
}

/// Set the pack's model-parameter overrides (`[params]`, docs/10 §4) on the overridable
/// parameters (rb-senses `params::tunables`); every other one gets its compiled-in value. An
/// unknown name, or a unit other than the parameter's, is an error (`rb check-pack`).
fn apply_params(pack: &'static Pack) -> Result<(), rb_data::Error> {
    let mut all = rb_senses::params::tunables();
    all.extend(rb_effects::cover::tunables());
    all.extend(rb_effects::missile::tunables());
    all.extend(rb_effects::suppress::tunables());
    // the doctrine's named rules (rb-doctrine util: I5_*, I6_*, I7_*; 1 on, 0 off)
    all.extend(rb_doctrine::tunables());
    let given = params(pack)?;
    for (name, p) in &given {
        let t = all.iter().find(|t| t.name == *name).ok_or_else(|| rb_data::Error(format!("params.{name}: no such overridable parameter (rb-senses params::tunables, rb-effects cover::tunables, missile::tunables, suppress::tunables, rb-doctrine tunables)")))?;
        if p.unit != t.default.unit { return Err(rb_data::Error(format!("params.{name}: unit {:?}, the parameter's is {:?}", p.unit, t.default.unit))) }
    }
    for t in &all {
        match given.iter().find(|(n, _)| *n == t.name) { Some((_, p)) => t.set(p.value), None => t.reset() }
    }
    Ok(())
}

/// Use `pack` for this process. It must come before the first scenario is built; choosing
/// the pack already in use again is allowed.
pub fn select(pack: &'static Pack) -> Result<&'static Era, rb_data::Error> {
    if let Some(e) = ERA.get() {
        return if std::ptr::eq(e.pack, pack) || e.pack.hash == pack.hash { Ok(e) } else { Err(rb_data::Error(format!("pack {} already in use in this process", e.pack.stamp()))) };
    }
    let era = load(pack)?;
    Ok(ERA.get_or_init(|| era))
}

/// Select the built-in pack a scenario names (`Scenario::pack`), unless a pack with that id is
/// already in use (a pack read from a directory with `--pack DIR` replaces the built-in pack of
/// the same id). Errors if another pack is in use: one pack per process.
pub fn select_for(sc: &crate::scenario::Scenario) -> Result<&'static Era, rb_data::Error> {
    if let Some(e) = ERA.get() {
        return if e.pack.id == sc.pack { Ok(e) } else { Err(rb_data::Error(format!("scenario {} runs in pack {}, but pack {} is in use in this process", sc.name, sc.pack, e.pack.stamp()))) };
    }
    select(rb_data::builtin(sc.pack).ok_or_else(|| rb_data::Error(format!("scenario {}: no built-in pack {} (rb-data BUILTIN)", sc.name, sc.pack)))?)
}

/// Can the scenario run in this process: is its pack the one in use (or, before any pack is
/// chosen, the default 1944)?
pub fn in_use(sc: &crate::scenario::Scenario) -> bool { ERA.get().map_or("1944", |e| e.pack.id.as_str()) == sc.pack }

/// The pack in use: the one [`select`]ed, else the built-in 1944 pack.
pub fn current() -> &'static Era {
    ERA.get_or_init(|| load(rb_data::builtin("1944").expect("built-in pack 1944")).unwrap_or_else(|e| panic!("built-in pack 1944: {e}")))
}

/// A fresh copy of the catalogue of the pack in use (a world owns its catalogue).
pub fn catalogue() -> Catalogue { current().catalogue.clone() }

impl Era {
    fn side_ix(&self, side: Side) -> usize {
        let i = side.0 as usize;
        assert!(i < self.sides.len(), "side {i} has no army in pack {} (pack.toml sides)", self.pack.id);
        i
    }
    /// The army of a scenario side.
    pub fn army(&self, side: Side) -> &Army { &self.sides[self.side_ix(side)] }
    /// The doctrine of a side's army.
    pub fn doctrine(&self, side: Side) -> &Arc<DoctrineParams> { &self.doctrines[self.side_ix(side)] }
    /// The signal plan of a side's army (its doctrine's).
    pub fn signals(&self, side: Side) -> SignalPlan { self.signals[self.side_ix(side)].clone() }
    /// The army index (rb-core `Unit::army`) of army `id`: 0 for an army of `sides`, k for the
    /// (k-1)-th ally.
    pub fn army_ix(&self, id: &str) -> u8 { self.allies.iter().position(|a| a.0.id == id).map_or(0, |i| i as u8 + 1) }
    /// The doctrine of army `army` (rb-core `Unit::army`) of side `side`.
    pub fn doctrine_of(&self, side: Side, army: u8) -> &Arc<DoctrineParams> {
        if army == 0 { self.doctrine(side) } else { &self.allies[army as usize - 1].1 }
    }
    /// The signal plan of army `army` of side `side`.
    pub fn signals_of(&self, side: Side, army: u8) -> SignalPlan {
        if army == 0 { self.signals(side) } else { self.allies[army as usize - 1].2.clone() }
    }
    /// Hand grenade and smoke grenade types a side's men are issued.
    pub fn throwables_of(&self, side: Side) -> (&'static str, &'static str) { let a = self.army(side); (a.grenade, a.smoke) }
    /// An area-fire munition by name.
    pub fn munition(&self, name: &str) -> &rb_core::data::Munition { self.munitions.iter().find(|m| m.name == name).unwrap_or_else(|| panic!("no munition {name} in pack {}", self.pack.id)) }
    /// An organisation table by id.
    pub fn unit(&self, id: &str) -> &OrgUnit { self.units.iter().find(|u| u.id == id).unwrap_or_else(|| panic!("no organisation table {id} in pack {}", self.pack.id)) }
    /// The variant flags the organisation tables test (`unless`, `only`), sorted, once each.
    pub fn variant_flags(&self) -> Vec<&'static str> {
        let mut v: Vec<&'static str> = self.units.iter().flat_map(|u| u.hq.group.members.iter().chain(&u.squads.group.members)).flat_map(|m| [m.unless, m.only]).flatten().collect();
        v.sort();
        v.dedup();
        v
    }
    /// The side whose army is `army`.
    pub fn side_of(&self, army: &str) -> Side {
        let army = self.allies.iter().find(|a| a.0.id == army).map_or(army, |a| a.0.side);
        Side(self.sides.iter().position(|a| a.id == army).unwrap_or_else(|| panic!("army {army} fights on no side (pack.toml sides)")) as u8) }
}
