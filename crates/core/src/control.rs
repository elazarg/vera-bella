//! The control contract (framework section 6): controllers see an Observation and return Acts.
use crate::belief::{Belief, ContactKey};
use crate::body::{Capacities, Consciousness};
use crate::c2::{Addressee, Channel, Content, Received, SignalPlan};
use crate::data::WeaponClass;
use crate::org::{Billet, Echelon, Formation};
use crate::person::{Busy, NerveState, Pace, Posture};
use crate::terrain::Terrain;
use crate::{PersonId, Side, Time, UnitId, V2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AimPoint {
    /// A perceived contact; aiming uses the believed position, never the true one.
    Contact(ContactKey),
    /// A point on the ground (area fire).
    Area(V2),
}

/// The person's view of their own body and kit, as felt.
#[derive(Clone, Debug)]
pub struct SelfView {
    pub id: PersonId,
    pub side: Side,
    pub pos: V2,
    pub facing: f64,
    pub posture: Posture,
    pub moving_to: Option<V2>,
    pub pace: Pace,
    pub rush_s: f64,
    pub capacities: Capacities,
    pub consciousness: Consciousness,
    pub wounded: bool,
    pub bleeding: bool,
    pub suppression: f64,
    pub stress: f64,
    pub nerve: NerveState,
    pub fatigue: f64,
    pub weapon: Option<WeaponClass>,
    pub loaded: u32,
    pub spare: u32,
    pub capacity: u32,
    pub stoppage: bool,
    pub grenades: u32,
    pub busy: Busy,
    pub aiming: Option<AimPoint>,
    pub carrying_message: bool,
    pub carry_to: Option<PersonId>,
}

/// Where this person sits in the organisation and what they know of it.
#[derive(Clone, Debug)]
pub struct BilletView {
    pub unit: UnitId,
    pub echelon: Echelon,
    pub role: Billet,
    /// Am I currently the acting leader of my unit?
    pub is_leader: bool,
    /// Acting leader of my unit (may be me).
    pub unit_leader: Option<PersonId>,
    /// Acting leader of the parent unit (my superior if I am a unit leader).
    pub superior: Option<PersonId>,
    pub parent_unit: Option<UnitId>,
    /// Subordinate units and their acting leaders as I know them.
    pub subordinates: Vec<(UnitId, Option<PersonId>)>,
    /// Members of my own unit (succession order).
    pub unit_members: Vec<PersonId>,
    pub formation: Formation,
    pub interval_m: f64,
    pub signals: SignalPlan,
    /// Messengers available to me (platoon HQ), if any.
    pub messengers: Vec<PersonId>,
    /// Unit proficiency in drills 0..1.
    pub proficiency: f64,
}

pub struct Observation<'a> {
    pub t: Time,
    pub me: &'a SelfView,
    pub percepts: &'a [crate::ports::Percept],
    pub inbox: &'a [Received],
    pub belief: &'a Belief,
    pub billet: &'a BilletView,
    /// Map knowledge. M1: everyone has the map.
    pub map: &'a Terrain,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    Move { to: V2, pace: Pace },
    Stop,
    Posture(Posture),
    Face(f64),
    /// Watch a sector: centre bearing and half-width, radians. None: scan all round.
    Watch(Option<(f64, f64)>),
    Aim(AimPoint),
    /// Fire `rounds` (1 for single shot; a burst for automatic weapons).
    Fire { at: AimPoint, rounds: u32 },
    Reload,
    ClearStoppage,
    ThrowGrenade { at: V2 },
    Say { channel: Channel, to: Addressee, content: Content },
    Treat(PersonId),
}

pub trait Controller: Send {
    fn step(&mut self, obs: &Observation) -> Vec<Act>;
    fn kind(&self) -> &'static str;
}
