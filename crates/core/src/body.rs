//! Body record: wounds and the functional capacities they leave. No hit points (P1).
use crate::Time;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Region { Head, Neck, Thorax, Abdomen, Pelvis, ArmL, ArmR, LegL, LegR }

impl Region {
    pub const ALL: [Region; 9] = [Region::Head, Region::Neck, Region::Thorax, Region::Abdomen, Region::Pelvis, Region::ArmL, Region::ArmR, Region::LegL, Region::LegR];
    pub fn is_limb(self) -> bool { matches!(self, Region::ArmL | Region::ArmR | Region::LegL | Region::LegR) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mechanism { Bullet, Fragment, Blunt, Blade,
    /// Burns (a vehicle on fire, docs/14): rb-effects `body` AIS_BURN; no bleeding.
    Burn,
    /// Struck by the projectile itself or a shaped-charge jet (inside a vehicle it has gone
    /// through, docs/13 §4.1): rb-effects `body` AIS_SHOT.
    Shot,
    /// The blast and flash of a vehicle's own ammunition exploding around the men inside:
    /// rb-effects `body` AIS_BLAST.
    Blast }

#[derive(Clone, Debug)]
pub struct Wound {
    pub region: Region,
    pub mechanism: Mechanism,
    /// Abbreviated Injury Scale style severity, 1 (minor) .. 6 (unsurvivable).
    pub ais: u8,
    /// Bleeding rate, ml/s, before treatment.
    pub bleed_ml_s: f64,
    /// Fraction of bleeding stopped by treatment so far, 0..1.
    pub haemostasis: f64,
    pub inflicted_at: Time,
    /// Kinetic energy delivered, J (for analysis).
    pub energy_j: f64,
    /// A field dressing has been applied.
    pub dressed: bool,
}

/// The fastest way a man can still get about, as his wounds and blood loss leave him (rb-effects
/// `body`, docs/17 §7): ordered, so the least of several limits is `min`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Gait {
    /// Cannot move himself at all.
    Immobile,
    /// Can only crawl or drag himself (no weight on a leg, or too weak to stand).
    Crawl,
    /// Can walk, limping or bent, but not run.
    Walk,
    /// Can jog (quick time) but not rush.
    Quick,
    /// Unimpaired.
    Run,
}

/// What the body can still do, each 0 (none) .. 1 (unimpaired).
#[derive(Clone, Copy, Debug)]
pub struct Capacities {
    /// Speed at whatever gait he can still use, as a fraction of a sound man's.
    pub mobility: f64,
    /// The fastest gait left to him.
    pub gait: Gait,
    pub arm_left: f64,
    pub arm_right: f64,
    pub vision: f64,
    pub hearing: f64,
}
impl Default for Capacities {
    fn default() -> Self { Capacities { mobility: 1.0, gait: Gait::Run, arm_left: 1.0, arm_right: 1.0, vision: 1.0, hearing: 1.0 } }
}
impl Capacities {
    /// Ability to operate a two-handed weapon.
    pub fn weapon_handling(&self) -> f64 { (self.arm_left.min(self.arm_right) * 0.6 + self.arm_left.max(self.arm_right) * 0.4).clamp(0.0, 1.0) }
    /// Can he get about on his feet (walk at least)? A man who cannot is a casualty
    /// (`Person::is_casualty`): down where he fell, at most crawling.
    pub fn can_walk(&self) -> bool { self.gait >= Gait::Walk }
    /// Can he move himself at all (crawl at least)?
    pub fn can_move(&self) -> bool { self.gait >= Gait::Crawl }
    /// Out of action at once: no faster than a crawl, at `speed` of a sound man's.
    pub fn down(&mut self, speed: f64) { self.gait = self.gait.min(Gait::Crawl); self.mobility = self.mobility.min(speed); }
    /// Nothing left: no movement, no use of the arms.
    pub fn none(&mut self) { self.gait = Gait::Immobile; self.mobility = 0.0; self.arm_left = 0.0; self.arm_right = 0.0; }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Consciousness { Alert, Impaired, Unconscious }

#[derive(Clone, Debug)]
pub struct Body {
    /// Normal blood volume, ml.
    pub blood_volume_ml: f64,
    /// Current circulating blood, ml.
    pub blood_ml: f64,
    pub wounds: Vec<Wound>,
    pub capacities: Capacities,
    pub consciousness: Consciousness,
    pub dead: bool,
    pub died_at: Option<Time>,
    /// Hearing threshold shift from gunfire, dB (temporary deafness).
    pub hearing_shift_db: f64,
    /// What he wears or carries that covers parts of him (a shield, a cuirass, a helmet,
    /// greaves; docs/29 §9.4). Empty: nothing between a blow or a missile and the body (every
    /// pack before docs/29 §9.4).
    pub cover: Vec<Cover>,
}
impl Default for Body {
    fn default() -> Self {
        Body { blood_volume_ml: 5000.0, blood_ml: 5000.0, wounds: vec![], capacities: Capacities::default(), consciousness: Consciousness::Alert, dead: false, died_at: None, hearing_shift_db: 0.0, cover: vec![] }
    }
}

/// An item of protection (docs/29 §9.4; a pack's `[protection.<item>]`): the regions it covers,
/// the share of the blows or missiles reaching those regions within its arc that meet it, the
/// arc (half-angle about his facing, rad; pi: all round), and the energy it takes out of a
/// blade (thrust or cut) and of a missile (bullet, fragment), J. A blow of energy E meets it
/// with E x u, u uniform in [0.5, 1.5] (how square it lands); it goes through when that is
/// more than the item stops, and wounds with the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Cover {
    pub name: &'static str,
    /// Bit i set: `Region::ALL[i]` covered.
    pub regions: u16,
    pub coverage: f64,
    pub arc_rad: f64,
    pub stop_blade_j: f64,
    pub stop_missile_j: f64,
    /// A rigid surface (plate, a helm, a shield's face): a missile arriving obliquely meets it
    /// with the share cos(obliquity) of its energy and may glance off (rb-effects `missile`,
    /// docs/49 §4). False (mail, padding, cloth): the angle of arrival is not weighed.
    pub rigid: bool,
}
impl Body {
    pub fn blood_loss_fraction(&self) -> f64 { 1.0 - self.blood_ml / self.blood_volume_ml }
    pub fn total_bleed_ml_s(&self) -> f64 { self.wounds.iter().map(|w| w.bleed_ml_s * (1.0 - w.haemostasis)).sum() }
    /// Physically able to act at all.
    pub fn can_act(&self) -> bool { !self.dead && self.consciousness != Consciousness::Unconscious }
    pub fn is_wounded(&self) -> bool { !self.wounds.is_empty() }
}
