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

/// A man's readiness before he knows he is attacked (docs/37 §10): at his post (the default:
/// every man of every file before O3, alert and acting from t = 0), awake but at rest (round a
/// fire, in a dug-out, at work: perceives, does not act until alarmed), asleep (perceives only
/// what wakes him), or turning out after an alarm (perceives; acts from `ready_at`). Set by the
/// scenario's `readiness` key only while rb-senses' READINESS switch is on; read by rb-senses
/// (`readiness`: the transitions) and the kernel (a man not acting is not stepped).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Readiness {
    #[default]
    Posts,
    Rest,
    Asleep,
    TurningOut { ready_at: Time },
    /// Awake at rest and roused by a cue he could not place (a figure or a movement of no known
    /// side) at `since`: listening, not yet alarmed (rb-senses READINESS_ROUSE, docs/37 §11.2).
    Roused { since: Time },
}
impl Readiness {
    /// The scenario's names: "posts", "rest", "asleep".
    pub fn named(s: &str) -> Option<Readiness> {
        match s { "posts" => Some(Readiness::Posts), "rest" => Some(Readiness::Rest), "asleep" => Some(Readiness::Asleep), _ => None }
    }
    /// Does he act (his doctrine decides) at `t`?
    pub fn acting(self, t: Time) -> bool {
        match self { Readiness::Posts => true, Readiness::TurningOut { ready_at } => t >= ready_at, _ => false }
    }
    pub fn asleep(self) -> bool { self == Readiness::Asleep }
}

/// The switch of the suppression law (pack `[params]` `SUPP_LAW`; the law is rb-effects
/// `suppress`, docs/50): 1 = a man is `Pinned` while `Nerve::down_until` lasts, set by the
/// kernel from each event at its miss distance; 0 = the near-miss weights and the PIN_ON
/// threshold of rb-senses (as before, bit for bit).
pub static SUPP_LAW: crate::data::Tunable = crate::data::Tunable::new("SUPP_LAW", 0.0, "1", crate::data::Grade::T, "switch (docs/50): suppression by the CDEC log law per event with a hold; off = near-miss weights and the PIN_ON threshold");

/// Is the suppression law on in this process?
#[inline]
pub fn supp_law() -> bool { SUPP_LAW.v() > 0.5 }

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
    /// The part of `suppression` from rounds that passed within `AIMED_MISS_M` of him (decaying
    /// alike): fire aimed at him rather than at the area (rb-senses `appraisal`, docs/10 §6).
    pub aimed: f64,
    /// The fine pinning appraisal's factor on suppression (1: the coarse threshold model; docs/10
    /// §6) at his last nerve step, and what he chose to do about the fire.
    pub pin_g: f64,
    pub choice: PinChoice,
    /// A man of a formed body out of its ranks: dispersed to cover in loose order on his
    /// officer's word (rb-doctrine `close_order`, docs/07 §11). His nerve then follows the
    /// open-order rules; set by `Act::Ranks`.
    pub out_of_ranks: bool,
    /// In a square against horse (docs/22): his fear of horsemen coming at him is the square's,
    /// not the line's (rb-senses `CAV_SQUARE_K`); set by `Act::Square`.
    pub in_square: bool,
    /// Readiness before the alarm (docs/37 §10); `Posts` unless the scenario says otherwise.
    pub readiness: Readiness,
    /// Down under fire until this time (rb-effects `suppress`, docs/50; only with `SUPP_LAW`):
    /// each perceived event that puts him down holds him `HOLD_S` longer. While it lasts he is
    /// `Pinned` (unless worse). -1e9: never.
    pub down_until: Time,
    /// Bearing from him to the source of the last event that put him down (the shooter, or the
    /// burst), rad (docs/50 §5, for doctrine).
    pub down_bearing: Option<f64>,
}
impl Default for Nerve { fn default() -> Self { Nerve { suppression: 0.0, stress: 0.0, state: NerveState::Steady, last_fire_t: -1e9, last_struck_t: -1e9, aimed: 0.0, pin_g: 1.0, choice: PinChoice::Go, out_of_ranks: false, in_square: false, readiness: Readiness::Posts, down_until: -1e9, down_bearing: None } } }

/// What a man under fire chooses to do about it (rb-senses `appraisal`, docs/10 §6): the first
/// two are `Pinned`, the rest are not. The coarse model records only `StayDown` and `Go`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PinChoice {
    /// Stays down where he is.
    StayDown,
    /// Crawls to better cover a few metres off.
    Crawl,
    /// Fights from the cover he is in.
    ReturnFire,
    /// Rushes to cover within a short bound.
    Bound,
    /// Gets on with his task.
    #[default]
    Go,
}
impl PinChoice {
    /// Does this choice keep him down (the `Pinned` state)?
    pub fn pinned(self) -> bool { matches!(self, PinChoice::StayDown | PinChoice::Crawl) }
}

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
    /// The range his sight is set to, m (docs/42 §29.4, docs/31 §13): set by the man on his
    /// leader's fire order or by himself (rb-doctrine `fire_order`, `Act::Sight`), kept between
    /// shots until set again. None: no setting kept; each shot is sighted from a fresh judgment
    /// of the range (rb-effects `ballistics`), as before the rule (`I9_SIGHT` off).
    pub sight_m: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct Kit {
    pub weapon: Option<WeaponState>,
    pub grenades: u32,
    pub smoke_grenades: u32,
    /// Type of his hand grenades and smoke grenades (catalogue `throwables`). A man is issued
    /// a type even when he carries none of it: it is what he knows of such an item.
    pub grenade_type: Option<ThrowableTypeId>,
    pub smoke_type: Option<ThrowableTypeId>,
    /// Everything carried, kg (clothing, equipment, weapon, ammunition): the total that the
    /// speed and energy laws read. Its parts besides the weapons, rounds and grenades are in
    /// `load`.
    pub carried_kg: f64,
    /// What the load is made of, beyond weapons and their rounds (rb-sim `physique`, docs/19).
    pub load: Load,
    pub first_aid_dressings: u32,
    /// A second weapon carried slung (an anti-tank weapon besides his rifle: a Panzerfaust, a
    /// bazooka, a rifle grenade, a close-assault charge; docs/15). `Act::SwitchWeapon` takes it
    /// in hand and slings the other.
    pub second: Option<WeaponState>,
    /// The radio set he carries (or works, aboard a vehicle the vehicle's), by the net it is on.
    pub radio: Option<crate::c2::Net>,
}

/// The parts of a man's load besides his weapons, their rounds and his grenades, kg
/// (docs/19). All are included in `Kit::carried_kg`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Load {
    /// Clothing and personal equipment: the fighting load's helmet, belt, water, entrenching
    /// tool, haversack; with the approach-march load, the pack, blanket and rations too.
    pub equipment_kg: f64,
    /// Equipment of his role: a spare-barrel case, a tool roll, magazines for the team's
    /// automatic rifle he cannot fire himself.
    pub role_kg: f64,
    /// Rounds he carries for a crew mate's weapon (an MG's belts and boxes); they go as the
    /// gunner fires them.
    pub crew_ammo_kg: f64,
    /// A gunner: the part of his spare rounds' mass his crew mates carry (`crew_ammo_kg`), not
    /// in his own `carried_kg`.
    pub mates_ammo_kg: f64,
}

#[derive(Clone, Debug)]
pub struct Physio {
    /// Body mass, kg.
    pub mass_kg: f64,
    /// Energy spent since start, kJ.
    pub energy_kj: f64,
    /// Fatigue 0..1: the fraction of his anaerobic work capacity (`w_prime_kj`) used. Fills
    /// while he works above his critical power, recovers below it, faster the further below
    /// (rb-sim `physique`, docs/19).
    pub fatigue: f64,
    /// Aerobic capacity: maximal oxygen uptake, ml O2 per kg body mass per minute.
    pub vo2max: f64,
    /// Anaerobic work capacity above critical power (W'), kJ of metabolic energy.
    pub w_prime_kj: f64,
    /// Endurance used 0..1: the fraction of the time he could keep up his work rate spent at it
    /// (Bink 1962); recovers slowly at rest.
    pub endurance: f64,
}
impl Physio {
    /// A man of `mass_kg` with the reference fitness of rb-sim `physique` (a trained soldier).
    pub fn new(mass_kg: f64) -> Physio { Physio { mass_kg, energy_kj: 0.0, fatigue: 0.0, vo2max: 48.0, w_prime_kj: 80.0, endurance: 0.0 } }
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
    pub fn is_casualty(&self) -> bool { self.body.dead || self.body.consciousness == crate::body::Consciousness::Unconscious || !self.body.capacities.can_walk() || self.out_of_action }
    pub fn eye(&self, ground: f64) -> crate::V3 { self.pos.with_z(ground + self.posture.eye_height_m()) }
    pub fn moving(&self) -> bool { self.vel.len() > 0.2 }
}
