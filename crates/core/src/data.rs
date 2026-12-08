//! Data with provenance (framework section 14). Every parameter used by a model should be
//! reachable from a `Param` so the harness can list what a run depended on.
use crate::world::SmokeKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    /// Engineering measurement.
    A,
    /// Trials and controlled studies.
    B,
    /// Derived from combat records.
    C,
    /// Informed estimate.
    D,
    /// Tuned calibration parameter.
    T,
}

#[derive(Clone, Copy, Debug)]
pub struct Param {
    pub value: f64,
    pub unit: &'static str,
    pub grade: Grade,
    pub source: &'static str,
}
impl Param {
    pub const fn new(value: f64, unit: &'static str, grade: Grade, source: &'static str) -> Param { Param { value, unit, grade, source } }
    pub fn v(&self) -> f64 { self.value }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WeaponTypeId(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponClass { Rifle, Carbine, Smg, Lmg, Gpmg, Pistol, Grenade }

#[derive(Clone, Debug)]
pub struct WeaponType {
    pub name: &'static str,
    pub class: WeaponClass,
    /// Bullet mass, kg.
    pub bullet_kg: Param,
    /// Muzzle velocity, m/s.
    pub muzzle_v: Param,
    /// G1 ballistic coefficient, lb/in² (imperial convention of the firing tables).
    pub bc_g1: Param,
    /// Intrinsic dispersion of weapon + ammunition, mrad (1 sd per axis).
    pub dispersion_mrad: Param,
    /// Rounds per magazine, clip or belt section.
    pub capacity: u32,
    /// Cyclic rate in automatic, rounds/min (0 if not automatic).
    pub cyclic_rpm: Param,
    /// Minimum interval between aimed semi-automatic or bolt shots, s (manipulation only).
    pub min_interval_s: Param,
    /// Time for a trained man to reload, s.
    pub reload_s: Param,
    /// Loaded weapon mass, kg.
    pub mass_kg: Param,
    /// Can fire bursts.
    pub automatic: bool,
    /// Fired from bipod when prone.
    pub bipod: bool,
    /// Sound level at 1 m, dB (for hearing and noise field).
    pub report_db: Param,
    /// Range at which the battle sight is zeroed, m.
    pub battle_zero_m: Param,
    /// Fraction of rounds that are tracer as usually loaded (0 = none). Seen tracer tells
    /// observers where the fire goes (docs/04 §2.1).
    pub tracer_ratio: f64,
    /// Probability of a stoppage per round fired, 1/round.
    pub stoppage_per_round: Param,
    /// Mass of one round of its ammunition as carried, kg (taken off the load when fired).
    pub cartridge_kg: Param,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ThrowableTypeId(pub u16);

/// What a thrown item does when it goes off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThrowableKind {
    /// Fragmentation: a burst of fragments (rb-effects `detonate`) and a blast.
    Frag,
    /// A smoke source of the given kind at the landing point (rb-effects `FieldSmoke`).
    Smoke(SmokeKind),
}

/// A hand-thrown item (hand grenade, smoke grenade; later a bomb, javelin or stone): the
/// munition facts the kernel and the thrower's doctrine read from one entry (docs/06 step 1).
#[derive(Clone, Debug)]
pub struct ThrowableType {
    pub name: &'static str,
    pub kind: ThrowableKind,
    /// Mass carried per item, kg.
    pub mass_kg: Param,
    /// Time the throw takes (the man is busy), s; the item leaves the hand at its end.
    pub throw_s: Param,
    /// Fuse from release to the burst, s (0 for an item that acts on landing).
    pub fuse_s: Param,
    /// Longest throw the kernel accepts standing or kneeling, and lying down, m (scaled by the
    /// thrower's weapon handling).
    pub max_range_standing_m: Param,
    pub max_range_prone_m: Param,
    /// Sound level of the burst at 1 m, dB (0 if it does not burst).
    pub burst_db: Param,
    /// Radius within which the burst endangers a man in the open, m (0 if it does not burst).
    pub danger_radius_m: Param,
    /// Sound level of the item striking hard ground (a trench floor, duckboards, a road), at
    /// 1 m, dB: the thud or clatter that tells a man close by that something has landed.
    pub land_db: Param,
}

#[derive(Clone, Debug, Default)]
pub struct Catalogue {
    pub weapons: Vec<WeaponType>,
    pub throwables: Vec<ThrowableType>,
}
impl Catalogue {
    pub fn weapon(&self, id: WeaponTypeId) -> &WeaponType { &self.weapons[id.0 as usize] }
    pub fn find(&self, name: &str) -> Option<WeaponTypeId> {
        self.weapons.iter().position(|w| w.name == name).map(|i| WeaponTypeId(i as u16))
    }
    pub fn throwable(&self, id: ThrowableTypeId) -> &ThrowableType { &self.throwables[id.0 as usize] }
    pub fn find_throwable(&self, name: &str) -> Option<ThrowableTypeId> {
        self.throwables.iter().position(|t| t.name == name).map(|i| ThrowableTypeId(i as u16))
    }
}
