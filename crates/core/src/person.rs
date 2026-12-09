//! Person record.
use crate::belief::Belief;
use crate::body::Body;
use crate::c2::Message;
use crate::control::AimPoint;
use crate::data::{ThrowableTypeId, WeaponTypeId};
use crate::org::Billet;
use crate::{PersonId, Side, Time, UnitId, V2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Posture { Standing, Kneeling, Prone }
impl Posture {
    /// Height of the eye above ground, m.
    pub fn eye_height_m(self) -> f64 { match self { Posture::Standing => 1.6, Posture::Kneeling => 1.0, Posture::Prone => 0.3 } }
    /// Height of the body's top above ground, m (exposed silhouette).
    pub fn top_m(self) -> f64 { match self { Posture::Standing => 1.75, Posture::Kneeling => 1.15, Posture::Prone => 0.35 } }
    /// Presented frontal area to fire from the front, m² (rough body-profile values).
    pub fn frontal_area_m2(self) -> f64 { match self { Posture::Standing => 0.75, Posture::Kneeling => 0.5, Posture::Prone => 0.15 } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace { Crawl, Walk, Quick, Rush }

/// A man's nerve (docs/10): graded, each state with a way back.
/// - `Pinned`: suppressed, down where he is (seconds; suppression).
/// - `Shaken`: gone to ground (stress): stays in or crawls to cover, will not advance, fires little.
/// - `FallingBack`: goes back to cover in the rear, toward his leader or friends; recovers and rejoins.
/// - `Broken`: routed, has left the fight (runs from it, gives himself up if caught); recovers
///   rarely. (Before docs/10 this was the only response to stress, and permanent.)
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NerveState { Steady, Pinned, Shaken, FallingBack, Broken }
impl NerveState {
    /// Out of the fight: not counted as able (outcomes, succession, the body's strength).
    pub fn routed(self) -> bool { self == NerveState::Broken }
    /// Shaken, falling back or routed: stress, not suppression, rules him.
    pub fn stressed(self) -> bool { matches!(self, NerveState::Shaken | NerveState::FallingBack | NerveState::Broken) }
    /// Replay code (render/SCHEMA.md): 0 steady, 1 pinned, 2 shaken, 3 routed (the former
    /// permanent "broken"), 4 falling back.
    pub fn code(self) -> u8 { match self { NerveState::Steady => 0, NerveState::Pinned => 1, NerveState::Shaken => 2, NerveState::Broken => 3, NerveState::FallingBack => 4 } }
    pub const ALL: [NerveState; 5] = [NerveState::Steady, NerveState::Pinned, NerveState::Shaken, NerveState::Broken, NerveState::FallingBack];
}

#[derive(Clone, Debug)]
pub struct Nerve {
    /// Short-term suppression, dimensionless intensity (near-miss equivalents, decaying, tau of seconds).
    pub suppression: f64,
    /// Accumulated combat stress, 0..1 (calibrated index; slow dynamics, minutes).
    pub stress: f64,
    pub state: NerveState,
    pub last_fire_t: Time,
    /// Last time rounds or a burst came at him (near miss, hit, blast): out of the fire since then
    /// even if he still hears it (docs/10, STRESS_RELIEF_RATE).
    pub last_struck_t: Time,
}
impl Default for Nerve { fn default() -> Self { Nerve { suppression: 0.0, stress: 0.0, state: NerveState::Steady, last_fire_t: -1e9, last_struck_t: -1e9 } } }

#[derive(Clone, Debug)]
pub struct Skills {
    /// Aim-hold error for this man, prone supported, unstressed, after full aiming time, mrad (1 sd per axis).
    pub hold_mrad: f64,
    /// Fieldcraft index 0..1: use of cover, concealment in movement, observation skill.
    pub fieldcraft: f64,
    /// Leadership index 0..1: effect of presence on others' nerve, speed of decisions.
    pub leadership: f64,
    /// Months of training (drives proficiency; data).
    pub training_months: f64,
    /// Days in combat (experience and wear).
    pub combat_days: f64,
}

#[derive(Clone, Debug)]
pub struct WeaponState {
    pub ty: WeaponTypeId,
    /// Rounds in the weapon.
    pub loaded: u32,
    /// Spare rounds carried for it.
    pub spare: u32,
    pub stoppage: bool,
}

#[derive(Clone, Debug)]
pub struct Kit {
    pub weapon: Option<WeaponState>,
    pub grenades: u32,
    pub smoke_grenades: u32,
    /// Type of his hand grenades and smoke grenades (catalogue `throwables`). A man is issued
    /// a type even when he carries none of it: it is what he knows of such an item.
    pub grenade_type: Option<ThrowableTypeId>,
    pub smoke_type: Option<ThrowableTypeId>,
    /// Everything carried, kg (clothing, equipment, weapon, ammunition).
    pub carried_kg: f64,
    pub first_aid_dressings: u32,
    /// A second weapon carried slung (an anti-tank weapon besides his rifle: a Panzerfaust, a
    /// bazooka, a rifle grenade, a close-assault charge; docs/15). `Act::SwitchWeapon` takes it
    /// in hand and slings the other.
    pub second: Option<WeaponState>,
    /// The radio set he carries (or works, aboard a vehicle the vehicle's), by the net it is on.
    pub radio: Option<crate::c2::Net>,
}

#[derive(Clone, Debug)]
pub struct Physio {
    /// Body mass, kg.
    pub mass_kg: f64,
    /// Energy spent since start, kJ.
    pub energy_kj: f64,
    /// Fatigue 0..1 (fraction of short-term work capacity used; recovers at rest).
    pub fatigue: f64,
}

/// What the body is busy with. Started and ended by arbitration.
#[derive(Clone, Debug, PartialEq)]
pub enum Busy {
    Free,
    Reloading { until: Time },
    ClearingStoppage { until: Time },
    Speaking { until: Time },
    Throwing { until: Time },
    Treating { patient: PersonId, until: Time },
    ChangingPosture { until: Time },
}

#[derive(Clone, Debug)]
pub struct Aim {
    pub at: AimPoint,
    pub since: Time,
}

#[derive(Clone, Debug)]
pub struct Person {
    pub id: PersonId,
    pub name: String,
    pub side: Side,
    pub unit: UnitId,
    pub billet: Billet,
    pub pos: V2,
    /// Facing, radians (0 = east).
    pub facing: f64,
    pub posture: Posture,
    /// Current ground velocity, m/s.
    pub vel: V2,
    pub move_to: Option<V2>,
    pub pace: Pace,
    /// Seconds spent continuously up and moving at Rush pace.
    pub rush_s: f64,
    pub body: Body,
    pub nerve: Nerve,
    pub skills: Skills,
    pub kit: Kit,
    pub physio: Physio,
    pub busy: Busy,
    pub aim: Option<Aim>,
    /// Time the last shot was fired, s.
    pub last_shot_t: Time,
    /// Direction this person is looking at most (attention), radians; None = all-round scan.
    pub watch: Option<(f64, f64)>,
    pub belief: Belief,
    /// A message this person is carrying as a runner, and to whom.
    pub carrying: Option<(Message, PersonId)>,
    /// Person is a prisoner or has fled the field.
    pub out_of_action: bool,
}

impl Person {
    pub fn can_act(&self) -> bool { self.body.can_act() && !self.out_of_action }
    pub fn is_casualty(&self) -> bool { self.body.dead || self.body.consciousness == crate::body::Consciousness::Unconscious || self.body.capacities.mobility < 0.3 || self.out_of_action }
    pub fn eye(&self, ground: f64) -> crate::V3 { self.pos.with_z(ground + self.posture.eye_height_m()) }
    pub fn moving(&self) -> bool { self.vel.len() > 0.2 }
}
