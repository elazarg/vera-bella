//! The era pack a process runs (docs/06 §3.1, steps 4-5): loaded and checked once, before the
//! first scenario is built, then read by the scenario builders (catalogue, organisation tables,
//! signal plans, grenade issue) and by [`default_controllers`](crate::default_controllers)
//! (doctrine by side). The kernel never reads it (P7: no I/O in the kernel).
//!
//! [`select`] chooses a pack (the harness's `--pack DIR`); without it the built-in 1944 pack
//! is used. One pack per process: the role traits it installs into rb-core are process-wide.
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
    pub units: Vec<OrgUnit>,
}

static ERA: OnceLock<Era> = OnceLock::new();

/// Model parameters a pack may name instead of giving a value (`{ param = "FRAG_RADIUS" }`):
/// the registered rb-effects parameters.
fn model_param(name: &str) -> Option<Param> { rb_effects::params::all().into_iter().find(|(n, _)| *n == name).map(|(_, p)| p) }

fn load(pack: &'static Pack) -> Result<Era, rb_data::Error> {
    rb_data::install_roles(Some(pack))?;
    let catalogue = rb_data::catalogue::catalogue(pack, &model_param)?;
    let sides = rb_data::org::sides(pack)?;
    let mut doctrines = vec![];
    let mut signals = vec![];
    for a in &sides {
        doctrines.push(Arc::new(DoctrineParams::from_pack(pack, a.doctrine)?));
        signals.push(rb_data::org::signals(pack, a.doctrine)?);
        for t in [a.grenade, a.smoke] {
            if catalogue.find_throwable(t).is_none() { return Err(rb_data::Error(format!("army.{}: no throwable {t:?} in the catalogue", a.id))) }
        }
    }
    let units = rb_data::org::unit_ids(pack).into_iter().map(|id| rb_data::org::unit(pack, id)).collect::<Result<Vec<_>, _>>()?;
    for u in &units {
        for m in u.hq.group.members.iter().chain(&u.squads.group.members) {
            if catalogue.find(m.weapon).is_none() { return Err(rb_data::Error(format!("unit.{}: no weapon {:?} in the catalogue", u.id, m.weapon))) }
        }
    }
    Ok(Era { pack, catalogue, sides, doctrines, signals, units })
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
    /// Hand grenade and smoke grenade types a side's men are issued.
    pub fn throwables_of(&self, side: Side) -> (&'static str, &'static str) { let a = self.army(side); (a.grenade, a.smoke) }
    /// An organisation table by id.
    pub fn unit(&self, id: &str) -> &OrgUnit { self.units.iter().find(|u| u.id == id).unwrap_or_else(|| panic!("no organisation table {id} in pack {}", self.pack.id)) }
    /// The side whose army is `army`.
    pub fn side_of(&self, army: &str) -> Side { Side(self.sides.iter().position(|a| a.id == army).unwrap_or_else(|| panic!("army {army} fights on no side (pack.toml sides)")) as u8) }
}
