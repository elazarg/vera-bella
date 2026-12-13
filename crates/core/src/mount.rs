//! Horses and riders (docs/22): a horse is a living mount with its own gaits, physique
//! (energy, W' and endurance by the laws of rb-sim `physique`), wounds and death; the man on it
//! sees from higher up and is a higher target; a horse that goes down throws or traps him.
//!
//! The record is a side table of the world (`World::riders`, one `Option<Rider>` per person,
//! empty when no one is mounted), so the person record and its digest are unchanged and worlds
//! without horses take none of these paths. The laws that move, tire and wound a horse are in
//! rb-sim `kernel/cavalry.rs`; the horse as a target of fire is in rb-effects `ballistics`.
use crate::person::Physio;
use crate::Time;

/// A horse's gait, from its speed (`Gait::of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Gait { #[default] Halt, Walk, Trot, Canter, Gallop }
impl Gait {
    /// Replay code (render/SCHEMA.md `horses`): 0 halt, 1 walk, 2 trot, 3 canter, 4 gallop.
    pub fn code(self) -> u8 { self as u8 }
    /// The gait of a horse going at `v` m/s, by the boundaries between the type's gait speeds
    /// (half-way between one gait's speed and the next).
    pub fn of(v: f64, ty: &HorseType) -> Gait {
        if v < 0.3 { Gait::Halt }
        else if v < 0.5 * (ty.walk_m_s + ty.trot_m_s) { Gait::Walk }
        else if v < 0.5 * (ty.trot_m_s + ty.canter_m_s) { Gait::Trot }
        else if v < 0.5 * (ty.canter_m_s + ty.gallop_m_s) { Gait::Canter }
        else { Gait::Gallop }
    }
}

/// What a horse can do, for the replay and the rider's view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorseState { Fresh, Tired, Blown, Lame, Down, Dead }
impl HorseState {
    /// Replay code (render/SCHEMA.md `horses`): 0 fresh, 1 tired, 2 blown, 3 lame, 4 down
    /// (fallen, alive), 5 dead.
    pub fn code(self) -> u8 { self as u8 }
}

/// A kind of horse (pack `[horse.<id>]`, docs/22 §2): every value a pack Param, values here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorseType {
    pub id: &'static str,
    /// Body mass, kg; height at the withers, m; length and width of the body as a target, m.
    pub mass_kg: f64,
    pub withers_m: f64,
    pub length_m: f64,
    pub width_m: f64,
    /// Speed at each gait, m/s, and the fastest a fresh horse can be pushed (the charge).
    pub walk_m_s: f64,
    pub trot_m_s: f64,
    pub canter_m_s: f64,
    pub gallop_m_s: f64,
    pub charge_m_s: f64,
    /// Aerobic capacity, ml O2/kg/min; anaerobic capacity above critical power (W'), kJ; critical
    /// power as a fraction of VO2max; recovery of W' slowed by this factor against the human law.
    pub vo2max: f64,
    pub w_prime_kj: f64,
    pub cp_fraction: f64,
    pub recovery_k: f64,
    /// Metabolic rate per kg of horse and load: a + b v + c v², W/kg (v in m/s).
    pub cost_a: f64,
    pub cost_b: f64,
    pub cost_c: f64,
    /// Blown at this share of W' used: no faster than the trot until it falls to `recover_at`.
    pub blown_at: f64,
    pub recover_at: f64,
}

/// The rider's blade (pack `[blade.<id>]`): the arm he strikes with from the saddle, resolved
/// as the bayonet's thrust is (rb-sim `kernel/musket` `strike`) with its own reach, interval,
/// chance and energy.
#[derive(Clone, Copy, Debug)]
pub struct Blade {
    pub id: &'static str,
    /// A lance (it outreaches the bayonet).
    pub lance: bool,
    /// Reach from the horse's centre to the man struck, m; time between strikes, s; chance a
    /// strike wounds a man on foot facing it on guard; energy into the wound table, J.
    pub strike: crate::data::Strike,
}

/// A horse in the field.
#[derive(Clone, Debug)]
pub struct Horse {
    pub ty: HorseType,
    /// Energy, W' used (`fatigue`) and endurance, booked by rb-sim `physique::book_with` at the
    /// horse's own critical power; `mass_kg` is the horse's.
    pub physio: Physio,
    /// Rider, saddle, arms and kit carried, kg.
    pub load_kg: f64,
    pub alive: bool,
    /// Fallen (dead, or down with its wounds).
    pub down: bool,
    /// A leg wound: no faster than the trot.
    pub lame: bool,
    /// Blown: no faster than the trot until W' has come back to `recover_at`.
    pub blown: bool,
    /// A body wound that will bring it down at this time (bleeding), if it is not killed first.
    pub fails_at: Option<Time>,
    pub wounds: u8,
    /// Ground speed and heading this tick, m/s and rad (0 = east).
    pub speed: f64,
    pub heading: f64,
    /// Last time it refused to go on into a line of men (rb-sim `cavalry`).
    pub refused_at: Time,
    /// Where it is: under its rider, or where it fell or was left, m.
    pub pos: crate::V2,
    /// Its rider got off it by choice to fight on foot (docs/22 §10, `Act::Dismount`): it stands,
    /// or is led by `led_by`, a horse-holder in the saddle (`Act::HoldHorse`). The holder's own
    /// horse counts the horses he leads in `leading`.
    pub left: bool,
    pub led_by: Option<crate::PersonId>,
    pub leading: u8,
}

impl Horse {
    pub fn new(ty: HorseType, load_kg: f64) -> Horse {
        let mut physio = Physio::new(ty.mass_kg);
        physio.vo2max = ty.vo2max;
        physio.w_prime_kj = ty.w_prime_kj;
        Horse { ty, physio, load_kg, alive: true, down: false, lame: false, blown: false, fails_at: None, wounds: 0, speed: 0.0, heading: 0.0, refused_at: -1e9, pos: crate::V2::ZERO, left: false, led_by: None, leading: 0 }
    }
    pub fn gait(&self) -> Gait { Gait::of(self.speed, &self.ty) }
    pub fn state(&self) -> HorseState {
        if !self.alive { HorseState::Dead } else if self.down { HorseState::Down } else if self.lame { HorseState::Lame }
        else if self.blown { HorseState::Blown } else if self.physio.fatigue > 0.5 * self.ty.blown_at { HorseState::Tired } else { HorseState::Fresh }
    }
    /// The fastest it can go now, m/s: the charge when fresh; the trot when lame or blown; slower
    /// as W' and endurance are used (the man's laws, docs/19: × (1 − 0.4 fatigue)).
    pub fn max_speed(&self) -> f64 {
        if self.down || !self.alive { return 0.0 }
        let top = if self.lame || self.blown { self.ty.trot_m_s } else { self.ty.charge_m_s };
        let e = ((self.physio.endurance - 0.5) / 0.5).clamp(0.0, 1.0);
        top * (1.0 - 0.4 * self.physio.fatigue) * (1.0 - 0.4 * e)
    }
}

/// What a mounted rifleman does with horses (docs/22 §10; `Act::Horse`). Getting off his own horse
/// to fight on foot is `Act::Dismount` (the vehicle act: a man leaves what carries him).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorseAct {
    /// A horse-holder in the saddle takes the horse of the dismounted man `PersonId` (within
    /// reach of it) to lead with his own.
    Hold(crate::PersonId),
    /// Get back on his own horse (within reach of it; a holder lets it go).
    Mount,
}

/// A mounted man: his horse, whether he is on it, his blade, and how he came off it.
#[derive(Clone, Debug)]
pub struct Rider {
    pub horse: Horse,
    pub mounted: bool,
    pub blade: Option<Blade>,
    /// Pinned under his fallen horse until this time.
    pub trapped_until: Time,
    /// When he came off (thrown or trapped), if he did.
    pub fell_at: Option<Time>,
}

/// What a rider knows of his own horse (P3: he feels its gait, its breath and its wounds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MountView {
    pub mounted: bool,
    pub gait: Gait,
    pub state: HorseState,
    /// Its speed now and the fastest it can go, m/s; W' used, 0..1.
    pub speed: f64,
    pub max_speed: f64,
    pub fatigue: f64,
    /// The type's gait speeds, m/s (his drill knows them).
    pub walk_m_s: f64,
    pub trot_m_s: f64,
    pub gallop_m_s: f64,
    pub charge_m_s: f64,
    /// His blade: reach, m (0: none) and whether it is a lance.
    pub reach_m: f64,
    pub lance: bool,
    /// Pinned under his horse.
    pub trapped: bool,
    /// The horse refused to go on into a line of men within the last 3 s.
    pub refusing: bool,
    /// He got off to fight on foot and his horse is alive and up (standing or led): not unhorsed.
    pub dismounted: bool,
    /// Horses he leads as a horse-holder (docs/22 §10).
    pub leading: u8,
    /// Where his own horse is (under him, standing, led or fallen), m.
    pub horse_at: crate::V2,
}

/// How far the saddle lifts a mounted man's body above where it would stand, m: his seat is
/// `SEAT_BELOW_WITHERS_M` below the withers and his eye `SEATED_EYE_M` above the seat, against
/// 1.6 m standing (`Posture::Standing`). For a horse of 1.55 m: seat 1.30 m, eye 2.06 m, top of
/// the head 2.2 m (docs/22 §2; grade D, anthropometry of a seated man of 1.67 m).
pub const SEAT_BELOW_WITHERS_M: f64 = 0.25;
pub const SEATED_EYE_M: f64 = 0.76;
pub fn rider_raise_m(ty: &HorseType) -> f64 { (ty.withers_m - SEAT_BELOW_WITHERS_M + SEATED_EYE_M - 1.6).max(0.0) }

/// The horse's body as a target: a box `length_m` × `width_m` centred on the rider's position,
/// from `belly_m` to `top_m` above the ground (neck and head forward of the withers reach above
/// them; the legs are left out: thin, most balls pass between them, and leg hits are drawn as a
/// share of the low hits, rb-sim `cavalry`).
pub fn horse_belly_m(ty: &HorseType) -> f64 { 0.45 * ty.withers_m }
pub fn horse_top_m(ty: &HorseType) -> f64 { ty.withers_m + 0.2 }

/// A round striking a horse: whose horse, where along it (0 tail .. 1 head) and how high in
/// the box (0 belly .. 1 top), and the ball's energy.
#[derive(Clone, Copy, Debug)]
pub struct HorseStrike {
    pub rider: crate::PersonId,
    pub shooter: crate::PersonId,
    pub along: f64,
    pub height: f64,
    pub energy_j: f64,
    pub range_m: f64,
}
