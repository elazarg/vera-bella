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

/// A model parameter an era pack may override by name (`[params]` in the pack, docs/10 §4;
/// docs/09 D6, WP 2.3). The compiled-in value is the default; the scenario layer sets the
/// pack's value once, when the pack is selected, before anything is built (one pack per
/// process, like the role table). Reading it is one relaxed atomic load.
pub struct Tunable {
    pub name: &'static str,
    /// The compiled-in value with its unit, grade and source.
    pub default: Param,
    bits: std::sync::atomic::AtomicU64,
}
impl Tunable {
    pub const fn new(name: &'static str, value: f64, unit: &'static str, grade: Grade, source: &'static str) -> Tunable {
        Tunable { name, default: Param::new(value, unit, grade, source), bits: std::sync::atomic::AtomicU64::new(value.to_bits()) }
    }
    /// The value in force.
    #[inline]
    pub fn v(&self) -> f64 { f64::from_bits(self.bits.load(std::sync::atomic::Ordering::Relaxed)) }
    /// Override the value for the rest of the process (or until the next `set`/`reset`).
    pub fn set(&self, v: f64) { self.bits.store(v.to_bits(), std::sync::atomic::Ordering::Relaxed) }
    /// Back to the compiled-in value.
    pub fn reset(&self) { self.set(self.default.value) }
    /// The value in force as a `Param` (unit, grade and source of the default).
    pub fn param(&self) -> Param { Param { value: self.v(), ..self.default } }
}
impl std::fmt::Debug for Tunable {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{} = {}", self.name, self.v()) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WeaponTypeId(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponClass { Rifle, Carbine, Smg, Lmg, Gpmg, Pistol, Grenade,
    /// An infantry anti-tank weapon (rocket launcher, recoilless projector, rifle grenade
    /// launcher, anti-tank rifle): fired at vehicles (docs/14).
    AntiTank,
    /// A vehicle's main gun (fired from a mount, never from a man's kit).
    Cannon }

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
    /// What the cartridge-firearm schema above leaves out: drag law, muzzle reach, black-powder
    /// smoke, flintlock misfires, fouling, bayonet (docs/07 §8). The default is the 1944
    /// behaviour.
    pub extra: WeaponExtra,
}

/// Drag law of a projectile (docs/06 §3.2).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Drag {
    /// The G1 standard projectile scaled by `WeaponType::bc_g1`.
    #[default]
    G1,
    /// A sphere (round ball) of this diameter, m, with the sphere's drag coefficient against Mach.
    Sphere { diameter_m: f64 },
    /// A constant drag coefficient `cd` on the frontal area of this diameter, m: a slow missile
    /// (an arrow, a bolt, a javelin, a sling bullet: Mach < 0.3, where the coefficient of a
    /// shape does not change with speed; docs/49 §2).
    Form { cd: f64, diameter_m: f64 },
}

/// How a man gives his weapon its elevation (docs/49 §3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Aim {
    /// A sight on a flat-shooting weapon: battle sight within its zero, or the sight set for
    /// the range he estimates beyond (rb-effects `ballistics`; every firearm before docs/49).
    #[default]
    Sight,
    /// Elevation given by eye for the range he judges, on a high arc (a bow, a sling, a thrown
    /// javelin; a rifle's volley sight, a grenade launcher): the launch angle that carries the
    /// missile to his estimate of the range (rb-effects `missile::ArcTable`).
    Elevation,
}

/// A melee strike with a weapon (a bayonet on a musket; later a sword or a pike): the generic
/// strike of docs/06 §3.2, with the smallest parameter set that resolves a thrust.
#[derive(Clone, Copy, Debug)]
pub struct Strike {
    /// Reach from the striker's position to the target's, m.
    pub reach_m: Param,
    /// Time from one thrust to the next (thrust, recover), s.
    pub interval_s: Param,
    /// Chance that a thrust at a standing, facing man who defends himself wounds him.
    pub p_wound: Param,
    /// Kinetic energy the wound table is entered with, J (mechanism `Blade`).
    pub energy_j: Param,
}

/// Weapon facts beyond the cartridge firearm (see `WeaponType::extra`). `None` and `false`
/// keep the 1944 behaviour exactly.
#[derive(Clone, Copy, Debug, Default)]
pub struct WeaponExtra {
    pub drag: Drag,
    /// Muzzle ahead of the firer's eye when he presents, m (None: the 0.7 m of a rifle). A
    /// musket's muzzle reaches past the man in the rank in front of the firer.
    pub muzzle_ahead_m: Option<Param>,
    /// Solid smoke products of one discharge (charge and priming), kg: a black-powder puff at
    /// the muzzle (rb-core `ObscurantModel::discharge`).
    pub smoke_kg: Option<Param>,
    /// A stoppage is a misfire: the lock fails and the piece does not go off (a flintlock's
    /// flash in the pan, a misfire of the flint); the charge stays in the barrel. Otherwise a
    /// stoppage follows the shot (a cartridge weapon's jam).
    pub misfire: bool,
    /// Fouling: loading takes this fraction longer for every round fired since the piece was
    /// last cleaned (black-powder residue in the bore).
    pub fouling_per_round: Option<Param>,
    pub bayonet: Option<Strike>,
    /// Barrel heat (docs/23): the rounds of continuous fire that make the barrel hot (then it
    /// jams and cooks off far more often), the time constant of its cooling, s, and the time a
    /// crew takes to change it, s (None: no quick-change barrel; the hot one stays).
    pub barrel_hot_rounds: Option<Param>,
    pub barrel_cool_s: Option<Param>,
    pub barrel_change_s: Option<Param>,
    /// Bullet diameter, mm: the width it strikes a stem in a hedge with (None: 8 mm, the
    /// 1944 figure for every bullet; docs/12 §7a).
    pub calibre_mm: Option<Param>,
    /// How it is aimed (docs/49 §3): a sight (default) or by elevation for the range judged.
    pub aim: Aim,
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
    /// Vehicle types and the rounds of their guns and of infantry anti-tank weapons (rb-core
    /// `platform`, docs/14); empty in packs without vehicles.
    pub platforms: Vec<crate::platform::PlatformType>,
    pub rounds: Vec<crate::platform::RoundType>,
}
impl Catalogue {
    pub fn weapon(&self, id: WeaponTypeId) -> &WeaponType { &self.weapons[id.0 as usize] }
    pub fn find(&self, name: &str) -> Option<WeaponTypeId> {
        self.weapons.iter().position(|w| w.name == name).map(|i| WeaponTypeId(i as u16))
    }
    pub fn throwable(&self, id: ThrowableTypeId) -> &ThrowableType { &self.throwables[id.0 as usize] }
    pub fn platform(&self, id: crate::platform::PlatformTypeId) -> &crate::platform::PlatformType { &self.platforms[id.0 as usize] }
    pub fn round(&self, id: crate::platform::RoundTypeId) -> &crate::platform::RoundType { &self.rounds[id.0 as usize] }
    pub fn find_platform(&self, name: &str) -> Option<crate::platform::PlatformTypeId> { self.platforms.iter().position(|t| t.name == name).map(|i| crate::platform::PlatformTypeId(i as u16)) }
    pub fn find_round(&self, name: &str) -> Option<crate::platform::RoundTypeId> { self.rounds.iter().position(|t| t.name == name).map(|i| crate::platform::RoundTypeId(i as u16)) }
    /// The round a man's weapon fires, when it has terminal data (an anti-tank weapon, or a
    /// bullet with a penetration table).
    pub fn round_of_weapon(&self, w: WeaponTypeId) -> Option<crate::platform::RoundTypeId> { self.rounds.iter().position(|r| r.weapon == Some(w)).map(|i| crate::platform::RoundTypeId(i as u16)) }
    pub fn find_throwable(&self, name: &str) -> Option<ThrowableTypeId> {
        self.throwables.iter().position(|t| t.name == name).map(|i| ThrowableTypeId(i as u16))
    }
}

/// The fragments of a burst (rb-effects `detonate_with`): an effective number of wounding
/// fragments spread evenly over 4π, a lognormal mass, an initial speed falling off with
/// distance (e-folding distance scaled by mass^(1/3)), the burst's height above the surface it
/// lies on, and the distance beyond which hits are ignored.
#[derive(Clone, Copy, Debug)]
pub struct FragSpec {
    pub count: Param,
    pub mass_median_kg: Param,
    pub mass_logsd: Param,
    pub v0_mps: Param,
    pub decay_m: Param,
    pub e_max_j: Param,
    pub burst_height_m: Param,
    pub radius_m: Param,
}

/// A munition fired as area fire (an artillery shell, a mortar bomb): the burst it makes when
/// it lands (docs/06 §3.2, `Mode::Area`).
#[derive(Clone, Debug)]
pub struct Munition {
    pub name: &'static str,
    /// Mass of the round, kg.
    pub mass_kg: Param,
    /// Sound level of the burst at 1 m, dB.
    pub burst_db: Param,
    pub frag: FragSpec,
    /// Width of the gap a burst cuts in a wire belt it lands in, m (0: none).
    pub wire_gap_m: Param,
    /// High-explosive filling, kg TNT equivalent (0: unknown; walls take no damage from it;
    /// structures, docs/14 §12).
    pub filler_kg: f64,
    /// A smoke round: the obscurant it releases where it lands (None: a plain HE round).
    pub smoke: Option<ShellSmoke>,
}

/// The smoke filling of a shell or mortar bomb: its kind (the cloud model of a smoke grenade of
/// that kind, rb-effects `smoke`) and its size in grenade fillings of that kind.
#[derive(Clone, Copy, Debug)]
pub struct ShellSmoke {
    pub kind: SmokeKind,
    /// Filling as a multiple of one grenade's (WP: the M15's ~0.4 kg; HC: the M8's; Nb39: the
    /// Nb.Hgr. 39's).
    pub grenades: Param,
}
