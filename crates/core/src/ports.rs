//! Ports: the subsystem interfaces (P8). Each model implements one; the kernel only calls these.
use crate::belief::ContactKey;
use crate::body::{Mechanism, Region};
use crate::c2::{Message, Received};
use crate::data::WeaponClass;
use crate::person::Posture;
use crate::{PersonId, Side, Time, UnitId, World, V2, V3};

/// What the senses delivered to one person this perception step.
#[derive(Clone, Debug, PartialEq)]
pub enum Percept {
    /// Saw someone not of my own side (or not identified).
    /// `class`: the weapon class if recognisable by sight (an MG on its bipod, at short range).
    /// `cues`: what could be made out of him (docs/04 §2.1); `motion.dir` is relative to the
    /// observer (Toward = coming at me, Rearward = going away from me).
    Saw { key: ContactKey, pos: V2, err_m: f64, side: Option<Side>, posture: Posture, firing: bool, down: bool, class: Option<WeaponClass>, cues: PersonCues },
    /// Saw a member of my own side. `cues.motion.dir` is relative to the observer's believed
    /// threat direction (Toward = toward the enemy; None if he believes in no threat).
    SawFriend { who: PersonId, pos: V2, down: bool, cues: PersonCues },
    /// Saw a friendly unit moving as one body (an Element, P9): its men other than its leader
    /// as a group, not man by man. Seen by the leader of another Element (rb-senses
    /// `friend_pass`); the leader of the unit seen is a man and is seen as one (`SawFriend`).
    /// `pos`: centre of the group; `extent_m`: its radius about that centre; `strength`: men in
    /// it (`down` of them casualties); `posture`: that of most of them.
    SawElement { unit: UnitId, pos: V2, extent_m: f64, strength: u16, down: u16, posture: Posture },
    /// Saw a formed body as one impression, with a rough extent and quantity.
    SawFormation(crate::belief::FormationMark),
    /// Saw a line of fire: a tracer line (`from` = where it starts, roughly) or only strikes
    /// kicking up dust around `toward` (`from` = None: the shooter is not placed).
    SawFire { from: Option<V2>, toward: V2, class: Option<WeaponClass> },
    /// Saw someone throw (grenade or smoke), roughly toward `toward`.
    SawThrow { by: Sighted, toward: V2 },
    /// Heard a shot: bearing (radians) with 1-sd error, rough range, weapon class if recognised.
    /// `key` is set if the shooter is a known contact the listener could associate the sound with.
    /// `foe`: whether the report is of an enemy weapon (true) or one of his own side's (false),
    /// when he recognised it (the same recognition as `class`: an MG 42 does not sound like a BAR).
    HeardShot { bearing: f64, bearing_err: f64, range_est_m: f64, class: Option<WeaponClass>, key: Option<ContactKey>, foe: Option<bool> },
    /// Familiar distant firing continues. No new bearing, identity or
    /// count was distinguished. It still counts as fire for readiness.
    BackgroundFire,
    /// Heard firing while occupied, without localising it. Time is the
    /// listening pass, which can precede the next belief update.
    UnplacedFire { at: Time, during: crate::belief::AttentionKind },
    /// Heard someone moving (footfalls, brush, kit; rb-senses `sound`, docs/37 §1): a bearing
    /// (radians) with its 1-sd error and a rough range. Not who, nor which side: the listener
    /// judges that from where he believes his own men are. Only with the pack switch HEAR_MOVE.
    HeardMove { bearing: f64, bearing_err: f64, range_est_m: f64 },
    /// A bullet passed close (supersonic crack) or struck near me.
    NearMiss { miss_m: f64, from_bearing: Option<f64>, supersonic: bool },
    /// I have been hit.
    Hit { region: Region },
    /// An explosion nearby.
    Blast { at: V2, dist_m: f64 },
    /// A loud burst (a shell, a bomb, a mine: not a grenade) seen or heard at a distance, its
    /// place known. Sent as well as `Blast` when it is close. What it is for: knowing that a
    /// place is being shelled without being under the fire oneself (docs/24 §7).
    Burst { at: V2 },
    /// A thrown object (a grenade; later a bomb or a fire pot) coming down or lying close by:
    /// seen in the air (`landed` false), seen lying, or heard landing (`heard`). `at`: where he
    /// makes out it comes down or lies, with his error. Whose it is and what it is are not
    /// told: a man takes anything thrown at him for a grenade.
    Incoming { at: V2, landed: bool, heard: bool },
    /// Saw a vehicle (docs/14): its contact key, where, its side if made out, what kind of
    /// vehicle (recognised at shorter range), hull heading, turret bearing, whether it moves or
    /// fires, and whether it looks knocked out (burning, abandoned).
    SawPlatform { key: ContactKey, pos: V2, err_m: f64, side: Option<Side>, class: Option<crate::platform::PlatformClass>, heading: f64, turret_bearing: Option<f64>, moving: bool, firing: bool, knocked_out: bool },
    /// Heard a vehicle's engine and tracks: bearing, rough range, moving or idling.
    HeardPlatform { key: ContactKey, bearing: f64, range_est_m: f64, moving: bool },
}

/// Detail level reached on a sighted person, after the Johnson criteria (docs/04 §2.1):
/// L0 present, L1 posture and motion, L2 activity (firing, throwing, cowering), L3 fine detail
/// (aim bearing, facing, weapon state).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Detail { #[default] L0, L1, L2, L3 }

/// How a seen man moves. A jog (`Pace::Quick`) reads as a walk; only a sprint reads as a rush.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Gait { #[default] Still, Walk, Rush, Crawl }

/// Coarse direction of a seen man's motion (see `Percept::Saw` / `SawFriend` for the frame).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RelDir { #[default] None, Toward, Lateral, Rearward }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct MotionCue { pub gait: Gait, pub dir: RelDir }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireRate { Single, Rapid, Burst }

/// A seen man firing. `bearing`: direction of his fire (radians, world frame), known only at
/// L3 (his aim) or from tracer; otherwise only "he is firing".
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireCue { pub class: Option<WeaponClass>, pub rate: FireRate, pub bearing: Option<f64> }

/// What a seen man is busy with (L2), the most salient one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Activity { #[default] None, Throwing, Reloading, ClearingStoppage, Treating, CarryingCasualty }

/// Nerve visible on a man at close range (L2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Display { #[default] None, Cowering, Fleeing }

/// Cues read off a sighted person. Fields beyond the reached `level` are None / default.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PersonCues {
    pub level: Detail,
    /// L1.
    pub posture: Option<Posture>,
    /// L1 (range depends on the gait).
    pub motion: Option<MotionCue>,
    /// L3: the way he faces, radians.
    pub facing: Option<f64>,
    /// L2 (muzzle flash carries further than other L2 cues).
    pub firing: Option<FireCue>,
    /// L2 (reloading and stoppages: L3).
    pub activity: Activity,
    /// L2, close range only.
    pub display: Display,
    /// L2: no weapon in his hands.
    pub unarmed: bool,
    /// L1: on a horse (docs/22).
    pub mounted: bool,
    /// In or on a vehicle (its crew or men riding it): a friend's, set whenever he is perceived
    /// at all (he is where his vehicle is; a comrade knows his tank's crew are in it).
    pub aboard: bool,
}

/// Who was seen doing something: a friend by identity, anyone else by contact key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sighted { Friend(PersonId), Contact(ContactKey) }

/// Perception, belief and nerve (sections 3.2, 3.5 of the platoon document).
pub trait SensesModel: Send {
    /// Listener reports heard and those left in the background, for profiling.
    fn hearing_counts(&self) -> (u64,u64) { (0,0) }
    /// Individual reports left unplaced by shared attention, distinct from familiar fire.
    fn unplaced_count(&self) -> u64 { 0 }
    /// Compute percepts for every person (index = PersonId) for this step. `events` are the
    /// physical stimuli produced during the last tick (shots, near misses, hits, blasts).
    fn perceive(&mut self, w: &World, stimuli: &[Stimulus], dt: f64, out: &mut Vec<Vec<Percept>>);
    /// Fold percepts and received messages into each person's belief, and update nerve
    /// (suppression, stress, state). Writes NerveChange events into w.log.
    fn integrate(&mut self, w: &mut World, percepts: &[Vec<Percept>], inbox: &[Vec<Received>], dt: f64);

    /// `perceive` with per-person rates (docs/05 §6.1): only persons with `s.state[i] == DUE`
    /// look (vision, friends, fire seen) and have their percept list restarted; `LISTENING`
    /// persons keep their list and only append what they hear (it waits for their next due
    /// step); `INACTIVE` persons (members of an Element unit) perceive nothing. The default
    /// treats everyone as due.
    fn perceive_scheduled(&mut self, w: &World, stimuli: &[Stimulus], s: &Schedule, out: &mut Vec<Vec<Percept>>) {
        let dt = s.since.iter().zip(&s.state).filter(|x| *x.1 == Schedule::DUE).map(|x| *x.0).fold(0.0, f64::max);
        self.perceive(w, stimuli, dt, out)
    }
    /// `integrate` for the persons due in `s`, each over his own interval `s.since[i]`.
    fn integrate_scheduled(&mut self, w: &mut World, percepts: &[Vec<Percept>], inbox: &[Vec<Received>], s: &Schedule) {
        let dt = s.since.iter().zip(&s.state).filter(|x| *x.1 == Schedule::DUE).map(|x| *x.0).fold(0.0, f64::max);
        self.integrate(w, percepts, inbox, dt)
    }
}

/// Who perceives, integrates and decides at this perception step (per-person and per-state
/// rates, docs/05 §6.1). Built by the kernel; deterministic (P7).
#[derive(Clone, Debug, Default)]
pub struct Schedule {
    /// Per person: DUE, LISTENING or INACTIVE.
    pub state: Vec<u8>,
    /// Per person: seconds since he last perceived and integrated (his interval when due).
    pub since: Vec<f64>,
    /// Perception step counter (staggers per-pair refreshes).
    pub step: u64,
    /// Per person: how many observers his search stands for (empty: 1 each). The leader of an
    /// Element unit searches for all its able members (element-level perception): his
    /// detection hazard is multiplied by their number, P(some member detects) for members
    /// with the same view.
    pub eyes: Vec<f64>,
}
impl Schedule {
    pub const DUE: u8 = 0;
    pub const LISTENING: u8 = 1;
    pub const INACTIVE: u8 = 2;
    #[inline]
    pub fn due(&self, i: usize) -> bool { self.state.get(i).is_none_or(|&x| x == Self::DUE) }
    #[inline]
    pub fn active(&self, i: usize) -> bool { self.state.get(i).is_none_or(|&x| x != Self::INACTIVE) }
    /// Everyone due with interval `dt`.
    pub fn all(n: usize, dt: f64) -> Schedule { Schedule { state: vec![Self::DUE; n], since: vec![dt; n], step: 0, eyes: vec![] } }
    #[inline]
    pub fn eyes(&self, i: usize) -> f64 { self.eyes.get(i).copied().unwrap_or(1.0) }
}

/// Physical stimuli generated by action resolution, consumed by senses.
#[derive(Clone, Debug)]
pub enum Stimulus {
    Shot { shooter: PersonId, from: V2, class: WeaponClass, db_1m: f64 },
    NearMiss { shooter: PersonId, victim: PersonId, miss_m: f64, supersonic: bool, from: V2 },
    Hit { shooter: PersonId, victim: PersonId, region: Region },
    Blast { at: V2, db_1m: f64 },
}

#[derive(Clone, Debug)]
pub struct ShotRequest {
    pub shooter: PersonId,
    /// Point aimed at (believed target position, at the believed target's centre height).
    pub aim: V3,
    /// Seconds spent aiming at this point before the shot.
    pub aim_time_s: f64,
    pub rounds: u32,
    /// The aim point was a seen contact (true) or an area/remembered point (false).
    pub aimed_at_contact: bool,
    /// Angle the weapon was swung through onto this aim point, rad, and the seconds since the
    /// swing ended (the ballistics model turns it into an aim error that settles with time).
    pub swing_rad: f64,
    pub swing_age_s: f64,
}

#[derive(Clone, Debug)]
pub struct Hit {
    pub shooter: PersonId,
    pub victim: PersonId,
    pub region: Region,
    pub mechanism: Mechanism,
    /// Kinetic energy at impact, J.
    pub energy_j: f64,
    /// Velocity at impact, m/s.
    pub velocity: f64,
    pub range_m: f64,
}

#[derive(Clone, Debug, Default)]
pub struct RoundOutcome {
    pub hit: Option<Hit>,
    /// Where the round ended (ground, wall, or out of range), m.
    pub end: Option<V3>,
    /// People the round passed close to: (who, miss distance m, supersonic there).
    pub near: Vec<(PersonId, f64, bool)>,
    /// The round struck a vehicle (docs/14): where and how; the kernel resolves the armour.
    pub platform: Option<PlatformStrike>,
    /// The round struck a horse (docs/22); the kernel resolves the wound.
    pub horse: Option<crate::mount::HorseStrike>,
}

/// A round striking a vehicle: the point in the frame of the part struck, the face, the
/// round's direction in that frame and its speed there, and what it was.
#[derive(Clone, Debug)]
pub struct PlatformStrike {
    pub platform: crate::platform::PlatformId,
    pub shooter: PersonId,
    pub part: crate::platform::Part,
    pub face: crate::platform::Face,
    pub local: V3,
    pub dir_local: V3,
    pub velocity: f64,
    pub range_m: f64,
    /// The round with terminal data (a gun's, an anti-tank weapon's, a bullet's with a
    /// penetration table), or None: a bullet with none (ball: stopped by any armour).
    pub round: Option<crate::platform::RoundTypeId>,
    pub mass_kg: f64,
    /// The weapon that fired it (a mount's gun or MG, or a man's own weapon): the bullet's name
    /// in the record when it has no round with terminal data.
    pub weapon: &'static str,
}

/// Rounds fired from a vehicle's mount (docs/14): the weapon (a gun's round as a weapon type,
/// or the MG of the catalogue) under the id its zero table is kept by, the muzzle and the point
/// laid on (world, m above datum), the layer's range estimate, his laying error (1 sd, mrad,
/// each axis), rounds in the burst and the walk per round of a burst (mrad).
#[derive(Clone, Debug)]
pub struct MountShot {
    pub shooter: PersonId,
    pub platform: crate::platform::PlatformId,
    pub weapon: crate::data::WeaponType,
    pub weapon_id: crate::data::WeaponTypeId,
    pub muzzle: V3,
    pub aim: V3,
    pub range_est_m: f64,
    pub sd_mrad: f64,
    pub rounds: u32,
    pub burst_step_mrad: f64,
    /// A shell that bursts on the first thing it strikes (HE), never passing through a wall.
    pub impact_fuze: bool,
}

/// Fire and its physical effects on bodies (sections 3.3, 3.4).
pub trait BallisticsModel: Send {
    /// Rounds from a vehicle's mount (docs/14). Default: none fly.
    fn fire_mount(&self, _w: &World, _req: &MountShot, _rng: &mut crate::Rng) -> Vec<RoundOutcome> { Vec::new() }
    /// Resolve the rounds of one trigger pull or burst. Pure: does not modify the world.
    fn fire(&self, w: &World, req: &ShotRequest, rng: &mut crate::Rng) -> Vec<RoundOutcome>;
    /// Resolve a hand grenade landing at `at` (thrower's aim point; error applied inside).
    fn grenade(&self, w: &World, thrower: PersonId, at: V2, rng: &mut crate::Rng) -> (V2, Vec<RoundOutcome>);
    /// Where a grenade thrown now at `at` lands: the throw as the thrower makes it, from where he
    /// is, in his posture and state at the throw. Default: on the aim point.
    fn land(&self, _w: &World, _thrower: PersonId, at: V2, _rng: &mut crate::Rng) -> V2 { at }
    /// Fragments of a grenade of `thrower` bursting where it landed. Default: `grenade` with no
    /// further error (a model that overrides `land` should override this too).
    fn burst(&self, w: &World, thrower: PersonId, land: V2, rng: &mut crate::Rng) -> Vec<RoundOutcome> { self.grenade(w, thrower, land, rng).1 }
    /// Fragments of a round of area fire (a shell, rb-core `AreaFire`) bursting at `at`, with
    /// its munition's fragment data; `by` answers for it. Default: a grenade burst.
    fn shell(&self, w: &World, by: PersonId, at: V2, _frag: &crate::data::FragSpec, rng: &mut crate::Rng) -> Vec<RoundOutcome> { self.burst(w, by, at, rng) }
}

pub trait BodyModel: Send {
    /// Turn a hit into a wound on the victim. Writes Wounded/Incapacitated events.
    fn apply_hit(&self, w: &mut World, hit: &Hit, rng: &mut crate::Rng);
    /// A wound whose severity is known (a mine's blast taking off a foot, docs/20 §3): as
    /// `apply_hit` with the severity `ais` given instead of drawn. Default: `apply_hit`.
    fn apply_wound(&self, w: &mut World, hit: &Hit, _ais: u8, rng: &mut crate::Rng) { self.apply_hit(w, hit, rng) }
    /// Advance bleeding, shock, consciousness, death, and hearing recovery for everyone (fatigue is booked with energy, rb-sim `physique`).
    fn physiology(&self, w: &mut World, dt: f64);
    /// One step of first aid by `medic` on `patient` (dt seconds of work).
    fn treat(&self, w: &mut World, medic: PersonId, patient: PersonId, dt: f64);
}

#[derive(Clone, Debug)]
pub struct Delivery { pub receiver: PersonId, pub received: Received }

/// Voice, whistle and hand signals (runners are handled physically by the kernel).
/// Obscurants (smoke) and their effect on sight (P8: replaceable cloud model).
pub trait ObscurantModel: Send {
    /// A smoke grenade (or other source) starts emitting at `at`.
    fn deploy(&self, w: &mut World, source: PersonId, at: V2, kind: SmokeKind, rng: &mut crate::Rng);
    /// Advance clouds: build-up, drift with the wind, dispersion, burn-out.
    fn step(&self, w: &mut World, dt: f64);
    /// A firearm discharge at `at` (the muzzle) put `solids_kg` of smoke into the air (black
    /// powder, `WeaponExtra::smoke_kg`). Default: no smoke.
    fn discharge(&self, _w: &mut World, _source: PersonId, _at: V2, _solids_kg: f64) {}
    /// A smoke shell or mortar bomb fired by `source` burst at `at` (where it landed, no throw):
    /// `grenades` grenade fillings of `kind`. Default: no smoke.
    fn shell(&self, _w: &mut World, _source: PersonId, _at: V2, _kind: SmokeKind, _grenades: f64, _rng: &mut crate::Rng) {}
}

pub use crate::world::{SmokeCloud, SmokeKind};

pub trait CommsModel: Send {
    /// A message begins transmission now.
    fn emit(&mut self, w: &World, msg: Message);
    /// Advance transmissions; return deliveries completed this step. Writes Msg* events.
    fn step(&mut self, w: &mut World, dt: f64) -> Vec<Delivery>;
    /// The sender broke off message `id` now: resolve it at once with only the part said so far
    /// (logs `MsgInterrupted` and the receptions). Returns the deliveries, or None if the
    /// message is not in flight (already finished, or not this model's).
    fn interrupt(&mut self, _w: &mut World, _id: crate::MsgId) -> Option<Vec<Delivery>> { None }
}

/// Time helper for models.
pub fn since(t: Time, then: Time) -> f64 { t - then }
