//! The control contract (framework section 6): controllers see an Observation and return Acts.
use crate::belief::{Belief, ContactKey};
use crate::body::{Capacities, Consciousness};
use crate::c2::{Addressee, Channel, Content, Receipt, SignalPlan};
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
    /// What his appraisal of the fire chose (rb-senses `appraisal`; `Nerve::choice`).
    pub pin_choice: crate::person::PinChoice,
    pub fatigue: f64,
    pub weapon: Option<WeaponClass>,
    pub loaded: u32,
    pub spare: u32,
    pub capacity: u32,
    pub stoppage: bool,
    pub grenades: u32,
    /// His own hand grenade type (his kit, so P3 holds): fuse from the start of the throw to the
    /// burst, s, and danger radius of the burst, m. What he expects of any grenade he hears
    /// called; 0 if he has been issued none.
    pub grenade_fuse_s: f64,
    pub grenade_danger_m: f64,
    pub busy: Busy,
    pub aiming: Option<AimPoint>,
    /// When aiming at `aiming` began.
    pub aim_since: Option<Time>,
    /// Acts refused since the last decision step, with the reason (section 6.2: an act is a request).
    pub refused: Vec<(Act, &'static str)>,
    /// Noise level the person perceives, dB (sets how far his voice carries).
    pub noise_db: f64,
    pub smoke_grenades: u32,
    pub carrying_message: bool,
    pub carry_to: Option<PersonId>,
    /// Mid-utterance (voice, whistle or briefing a runner) until this time: no new utterance
    /// can start before it unless the current one is broken off with [`Act::Interrupt`].
    pub speaking_until: Option<Time>,
    /// His slung second weapon (docs/15): its class and the rounds for it (loaded + spare).
    pub second: Option<WeaponClass>,
    pub second_rounds: u32,
    /// Battle-sight zero of the weapon in hand and of the slung one, m: what a man knows of
    /// the range his anti-tank weapon is meant for (a Panzerfaust 60's 60 m, a bazooka's 100 m,
    /// a charge placed by hand ~2 m).
    pub weapon_range_m: f64,
    /// How far his thrust reaches from where he stands to the man he strikes, m (his weapon's
    /// `Strike::reach_m`, with `MELEE_REACH` on; else the close-order drill's 2.0 m).
    pub reach_m: f64,
    /// How many friends in the line of his thrust it can pass (over the shoulder of the man in
    /// front: 1, with `MELEE_REACH` on; else no limit, u32::MAX).
    pub thrust_past: u32,
    pub second_range_m: f64,
    /// The net of the radio set he carries, if any.
    pub radio: Option<crate::c2::Net>,
    /// His horse, if he has one (docs/22).
    pub mount: Option<crate::mount::MountView>,
    /// His engineer kit and work (docs/20); all empty for a man without any.
    pub eng: crate::engineering::EngView,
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
    /// Billets of my unit's members (same order as unit_members).
    pub member_roles: Vec<(PersonId, Billet)>,
    /// Billets of each subordinate unit's members, for choosing tasks by weapons.
    pub subordinate_roles: Vec<(UnitId, Vec<Billet>)>,
    /// My unit's place among its parent's units, and how many there are (the briefed order of
    /// battle: a company's place in its battalion's line, for forming square, docs/22).
    pub place_in_parent: Option<(usize, usize)>,
    /// Succession beyond the unit (docs/07 §11.10): I lead my unit, I believe every member of
    /// its parent unit (the commanding officer and the officers of his staff) down or out, and I
    /// am, as I believe, the senior surviving leader of the parent's units (a designated leader,
    /// the first of his roll, before one acting for his fallen leader; then the parent's order of
    /// battle). I take up the parent's decisions until I learn otherwise.
    pub heir_of_parent: bool,
}

pub struct Observation<'a> {
    pub t: Time,
    pub me: &'a SelfView,
    pub percepts: &'a [crate::ports::Percept],
    /// Only what this person understood since the previous decision.
    pub inbox: &'a [Receipt],
    pub belief: &'a Belief,
    pub billet: &'a BilletView,
    /// Map knowledge. M1: everyone has the map.
    pub map: &'a Terrain,
    /// Scenario seed, for any randomness in decisions (P7).
    pub seed: u64,
    /// Wind the person can feel (m/s, toward), for placing smoke.
    pub wind: V2,
    /// The vehicle he sits in, as its crew knows it (docs/14); None on foot.
    pub vehicle: Option<&'a VehicleView>,
}

/// A crewman's view of his own vehicle (P3: what the crew know of it from inside).
#[derive(Clone, Debug)]
pub struct VehicleView {
    pub platform: crate::platform::PlatformId,
    pub type_name: &'static str,
    pub class: crate::platform::PlatformClass,
    /// His slot and its role.
    pub slot: u8,
    pub role: crate::platform::SlotRole,
    pub pos: V2,
    pub heading: f64,
    /// Turret bearing in the world (the hull's for a vehicle without a turret).
    pub turret_bearing: f64,
    pub speed: f64,
    pub moving_to: Option<V2>,
    pub hatch_open: bool,
    pub has_hatch: bool,
    pub can_move: bool,
    pub gun_ok: bool,
    pub burning: bool,
    pub knocked_out: bool,
    /// Crew by slot: role and whether the man there can act.
    pub crew: Vec<(crate::platform::SlotRole, bool)>,
    pub mounts: Vec<MountView>,
    /// Coarse: he decides for the crew.
    pub coarse: bool,
    pub length_m: f64,
    pub width_m: f64,
    /// Last time a round struck it (any hit), and whether that hit came through the armour.
    pub hit_at: Option<crate::Time>,
    /// When a round last went through its armour.
    pub perforated_at: Option<crate::Time>,
    /// Without a turret: its gun is laid by turning the hull.
    pub turretless: bool,
    /// Reversing to `moving_to`.
    pub reversing: bool,
    /// What the crew know of the enemy vehicles they believe in (recognised types, and their
    /// own drill knowledge of armour and guns): per contact, can our best armour-piercing round
    /// defeat its front at its range, can it defeat its side, and can its gun defeat our front.
    pub foes: Vec<FoeAssessment>,
    /// A towed gun's detachment on foot (docs/21): what its men know of their gun; None aboard
    /// a vehicle.
    pub gun: Option<GunView>,
}

/// A towed gun as its detachment knows it (docs/21-anti-tank-guns.md): its mode, the carriage's
/// traverse about the trail's bearing (the vehicle's heading), the men at their posts, his post.
#[derive(Clone, Debug)]
pub struct GunView {
    pub mode: crate::platform::GunMode,
    pub dug_in: bool,
    /// Trail being swung to a new bearing.
    pub shifting: bool,
    /// Being moved by hand.
    pub pushing: bool,
    /// Men serving it now, and its full detachment and the fewest who can work it.
    pub servers: u8,
    pub crew_full: u8,
    pub min_men: u8,
    /// Half width of the carriage's traverse, rad.
    pub arc_half: f64,
    /// His post (world) and whether he is at it.
    pub post: V2,
    pub at_post: bool,
    /// Fire discipline from the type (`GunSpec`): open on armour within, take a flank within, m.
    pub open_fire_m: f64,
    pub effective_m: f64,
    /// When it last fired.
    pub last_fired: crate::Time,
    /// A guided missile's launcher (docs/66): the shortest range its missile can be gathered
    /// at, m (0 for a gun), and whether one of its missiles is in flight (its operator guiding).
    pub min_m: f64,
    pub guiding: bool,
    /// A guided missile's launcher (docs/66 §1.1): the enemy vehicles of this man's belief that
    /// its operator sees now (he can fly a missile only at what he himself sees); None for a gun.
    pub operator_sees: Option<Vec<crate::belief::ContactKey>>,
}

/// The crew's judgement of an enemy vehicle (docs/14 §3): recognised by type when seen, with
/// what every tank crew was taught about the enemy's armour and guns.
#[derive(Clone, Copy, Debug)]
pub struct FoeAssessment { pub key: crate::belief::ContactKey, pub range_m: f64, pub we_beat_front: bool, pub we_beat_side: bool, pub it_beats_our_front: bool,
    /// The crew's judged chance of a first-round hit on it at its range with our best
    /// armour-piercing round, from our gun's laying and ranging (the type's `Gunnery`) and the
    /// round's flight (rb-sim `kernel::platform::first_round_ph`); 1 without a gun.
    pub p_hit: f64,
    /// The rounds he judges it takes for an even chance of a hit on it from here, each seen
    /// round closing the bracket (`bracket_keep`), counted on from those already seen at it;
    /// infinite past 60 or where the gun cannot be laid on it; 1 without a gun (docs/65 §65.18.1).
    pub rounds_even: f64 }

/// A mount as its crew knows it: whether it is a gun, who lays it, what is in it and stowed.
#[derive(Clone, Debug)]
pub struct MountView {
    pub name: &'static str,
    pub gun: bool,
    pub turret: bool,
    pub operator: u8,
    pub operator_able: bool,
    pub loaded: Option<crate::platform::RoundTypeId>,
    /// Rounds stowed by type: (round, its kind, count).
    pub stowed: Vec<(crate::platform::RoundTypeId, crate::platform::RoundKind, u32)>,
    pub belt: u32,
    pub ready: bool,
    /// Bearing of the mount's arc centre in the world and its half width (a hull mount), rad.
    pub arc: Option<(f64, f64)>,
    /// Fired only with the operator's head out (a roof MG); `usable`: he can fire it now.
    pub head_out: bool,
    pub usable: bool,
    /// Its vertical limits from the hull, rad (depression, elevation; None: any), and the
    /// muzzle's height over the ground under the vehicle, m (docs/24 §7).
    pub elev: Option<(f64, f64)>,
    pub muzzle_h: f64,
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
    /// Throw a smoke grenade (screens a move; drifts with the wind).
    ThrowSmoke { at: V2 },
    Say { channel: Channel, to: Addressee, content: Content },
    /// Break off the utterance in progress (listeners get what was said so far). Put it before
    /// a `Say` in the same step to cut in with something urgent.
    Interrupt,
    Treat(PersonId),
    /// Lift a nearby casualty (Some), or put down the casualty currently carried (None).
    Carry(Option<PersonId>),
    /// Take up to `n` rounds for the weapon in hand from the man `from` within reach (a casualty:
    /// all he has of that round; an able comrade or carrier: spare rounds, no more than levels
    /// the two), busy `s` seconds (rb-sim kernel `supply`, docs/53 §2).
    TakeRounds { from: PersonId, n: u32, s: f64 },
    /// Hand up to `n` of his spare rounds to the man `to` within reach, for the weapon in that
    /// man's hand (a carrier's issue), busy `s` seconds (rb-sim kernel `supply`).
    GiveRounds { to: PersonId, n: u32, s: f64 },
    /// Give up: weapon down, hands up. The man is out of the fight from then on, a prisoner of
    /// the enemy who is on him (`Person::out_of_action`; the kernel logs `Event::Surrendered`).
    /// Chosen by the controller like any act (P2): see rb-doctrine `Individual::give_up`.
    Surrender,
    /// Move to `to` in step at a regulated cadence, `speed` m/s (drill's step length times steps
    /// per minute: ordinary, quick or charge time). The kernel moves him at the walk, never faster
    /// than `speed`. A `Move` or `Stop` ends the cadence.
    March { to: V2, speed: f64 },
    /// A melee thrust (bayonet) at a seen contact within his weapon's reach
    /// (`WeaponExtra::bayonet`).
    Strike { at: ContactKey },
    /// Climb into a vehicle's seat (within reach of it).
    Board { platform: crate::platform::PlatformId, slot: u8 },
    /// Get out of the vehicle he is in (busy for his slot's exit time); in the saddle of a horse
    /// at the halt or walk, get off it to fight on foot (rb-sim kernel `cavalry`, docs/22 §10).
    Dismount,
    /// A horse-holder takes a dismounted man's horse; a man gets back on his own (docs/22 §10).
    Horse(crate::mount::HorseAct),
    /// Open (true) or close his hatch.
    Hatch(bool),
    /// Drive the vehicle he is in to `to` at up to `speed` m/s (0: the cross-country speed);
    /// `to` None: halt. Carried out by the driver's slot (refused with no able driver).
    Drive { to: Option<V2>, speed: f64 },
    /// Turn the turret to a world bearing, rad.
    Traverse(f64),
    /// Fire mount `mount` of his vehicle at `at` (laid and fired by the mount's operator slot;
    /// `round`: the round to load next, None the one in the breech or the same type).
    FireMount { mount: u8, at: AimPoint, round: Option<crate::platform::RoundTypeId>, rounds: u32 },
    /// Sling the weapon in hand and take up the second one (docs/15; busy a few seconds).
    SwitchWeapon,
    /// A man of a formed body falls in (true) or leaves the ranks for cover in loose order
    /// (false), on his officer's word (rb-doctrine `close_order`; `Nerve::out_of_ranks`).
    Ranks(bool),
    /// A man of a formed body takes (true) or leaves his place in a square against horse, on his
    /// officer's word (rb-doctrine `close_order`, docs/22; `Nerve::in_square`).
    Square(bool),
    /// A towed gun's detachment (docs/21): bring the gun he serves into action (true: trails
    /// spread, spades in) or limber it up to move (false). Takes the gun type's time, longer
    /// with fewer men at their posts.
    Emplace(bool),
    /// Engineer work (docs/20): cut wire, place a Bangalore, probe or sweep a lane.
    Engineer(crate::engineering::EngAct),
    /// Set the sight of the weapon in hand to a range, m (None: no setting kept): on a fire
    /// order heard, or by his own judgment (docs/42 §29.4; rb-doctrine `fire_order`). Takes no
    /// time of its own here (the setting's delay is the doctrine's).
    Sight(Option<f64>),
}
impl Act {
    /// Short name of the act's kind (event log).
    pub fn kind(&self) -> &'static str {
        match self {
            Act::Move { .. } => "move", Act::Stop => "stop", Act::Posture(_) => "posture", Act::Face(_) => "face",
            Act::Watch(_) => "watch", Act::Aim(_) => "aim", Act::Fire { .. } => "fire", Act::Reload => "reload",
            Act::ClearStoppage => "clear stoppage", Act::ThrowGrenade { .. } => "grenade", Act::ThrowSmoke { .. } => "smoke",
            Act::Say { .. } => "say", Act::Interrupt => "interrupt", Act::Treat(_) => "treat", Act::Surrender => "surrender",
            Act::Carry(_) => "carry", Act::TakeRounds { .. } => "take rounds", Act::GiveRounds { .. } => "give rounds",
            Act::March { .. } => "march", Act::Strike { .. } => "strike", Act::Horse(_) => "horse",
            Act::Board { .. } => "board", Act::Dismount => "dismount", Act::Hatch(_) => "hatch", Act::Drive { .. } => "drive",
            Act::Traverse(_) => "traverse", Act::FireMount { .. } => "fire mount", Act::SwitchWeapon => "switch weapon",
            Act::Ranks(_) => "ranks", Act::Square(_) => "square", Act::Emplace(_) => "emplace", Act::Engineer(_) => "engineer",
            Act::Sight(_) => "sight",
        }
    }
}

pub trait Controller: Send {
    fn step(&mut self, obs: &Observation) -> Vec<Act>;
    fn kind(&self) -> &'static str;
    /// Why the last decision was taken (for the event log and after-action review).
    fn reason(&self) -> &str { "" }
    /// Id of the order the last decision acted on (the one the controller selected among those
    /// held, its trigger considered), if any (for the event log and after-action review).
    fn active_order(&self) -> Option<u64> { None }
    /// Aboard a vehicle and commanding it: the task he is on and what he is engaging (the
    /// contact or point), for the replay (docs/15). None otherwise.
    fn vehicle_task(&self) -> Option<(&'static str, Option<AimPoint>)> { None }
    /// A formed body's drill state as its leader holds it ("line", "square forming", "square",
    /// "charge", "rally", ...), for the replay (docs/22). None where it has no meaning.
    fn formation_state(&self) -> Option<&'static str> { None }
}
