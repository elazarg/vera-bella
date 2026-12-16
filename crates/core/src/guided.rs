//! Guided missiles in flight (docs/66-guided-missiles.md): truth, as `Thrown` is for a grenade.
//! The kernel flies them tick by tick under their operators' control (rb-sim `kernel/guided`)
//! and resolves the strike at the end with the rounds' own code; the senses decide who sees
//! them. Empty in every scenario without missiles, and then nothing looks at it.
use crate::platform::{PlatformId, RoundTypeId};
use crate::{PersonId, Time, V2, V3};

/// What the operator steers at: a vehicle, or a point on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MissileTarget { Platform(PlatformId), Point(V2) }

/// A missile in flight. The operator's line runs from his eye `eye` to the target; across it
/// (`n0`, the horizontal normal of the line at the launch) and in height the missile's offset is
/// the sum of the gather (`gather`, decaying while he can see), his steering error (`steer`
/// against the target's place `tgt_lat`, both along `n0`, m) and his tracking noise (`noise`).
#[derive(Clone, Debug)]
pub struct Missile {
    pub serial: u32,
    pub platform: PlatformId,
    pub mount: u8,
    pub operator: PersonId,
    pub round: RoundTypeId,
    pub target: MissileTarget,
    pub launched: Time,
    /// Where it left the rails (world, z above datum).
    pub from: V3,
    /// Its place and velocity now (world).
    pub pos: V3,
    pub vel: V3,
    /// Distance flown along the operator's line from his eye, m.
    pub along: f64,
    /// The operator's eye at the launch, and the across-line axis then.
    pub eye: V3,
    pub n0: V2,
    /// Gather offsets left (across, height), m; the steered point across the line, m (along `n0`);
    /// what he perceives of the target's place and crossing speed along `n0`, m and m/s; his
    /// error in judging the lead (a share of it, drawn at the launch); tracking noise (across,
    /// height), m; the target's place along `n0` now, m.
    pub gather: (f64, f64),
    pub steer: f64,
    pub seen_lat: f64,
    pub seen_vlat: f64,
    pub lead_err: f64,
    pub noise: (f64, f64),
    pub tgt_lat: f64,
    /// The last point he steered at (world, z above datum): kept while he cannot see the target.
    pub aim: V3,
    /// Under control (None) or lost (when, why).
    pub lost: Option<(Time, &'static str)>,
    /// Sampled flight for the replay: (t, place).
    pub track: Vec<(Time, V3)>,
}

/// A missile's flight once over (the replay draws it and its wire; docs/66 §1).
#[derive(Clone, Debug)]
pub struct MissileFlight {
    pub serial: u32,
    pub platform: PlatformId,
    pub mount: u8,
    pub operator: PersonId,
    pub round: &'static str,
    pub target: MissileTarget,
    pub launched: Time,
    pub from: V3,
    pub track: Vec<(Time, V3)>,
    pub ended: Time,
    pub end: V3,
    /// "hit" (struck a vehicle), "miss" (passed it and struck beyond), "ground", "wall", "in flight".
    pub how: &'static str,
    pub lost: Option<(Time, &'static str)>,
}

/// The missiles of a run: in flight, and flown.
#[derive(Clone, Debug, Default)]
pub struct Missiles {
    pub flying: Vec<Missile>,
    pub done: Vec<MissileFlight>,
    /// Missiles launched so far (the next serial).
    pub launched: u32,
}
impl Missiles {
    pub fn is_empty(&self) -> bool { self.flying.is_empty() }
    /// Is a missile of this mount in flight (its operator is guiding it)?
    pub fn guiding(&self, platform: PlatformId, mount: u8) -> bool { self.flying.iter().any(|m| m.platform == platform && m.mount == mount) }
}
