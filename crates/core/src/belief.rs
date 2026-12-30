//! A person's private picture of the world (framework section 7).
use crate::c2::Order;
use crate::data::WeaponClass;
use crate::{PersonId, Side, Time, V2};

pub mod places;
mod attention;
pub use attention::{AttendedMessage, AttendedSound, Attention, AttentionKind, Focus};
mod expectation;
pub use expectation::{EnemyExpectation, ExpectedEnemy};

/// Opaque handle for something perceived. Controllers must treat it as a label only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContactKey(pub u32);

#[derive(Clone, Debug)]
pub struct Contact {
    pub key: ContactKey,
    /// Believed position, m, and its 1-sd error radius, m.
    pub pos: V2,
    pub err_m: f64,
    pub last_seen: Time,
    /// Currently in view.
    pub visible: bool,
    pub side: Option<Side>,
    pub class: Option<WeaponClass>,
    /// Last time seen or heard firing.
    pub last_fired: Time,
    /// Believed hit or down.
    pub down: bool,
    /// Known only from sound (never seen).
    pub heard_only: bool,
    /// Where this belief came from most recently.
    pub source: ContactSource,
    /// Seen on a horse (docs/22).
    pub mounted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactSource { Seen, Heard, Reported(PersonId) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FriendStatus { Ok, Pinned, Wounded, Down }

#[derive(Clone, Debug)]
pub struct FriendMark {
    pub who: PersonId,
    pub pos: V2,
    pub at: Time,
    pub status: FriendStatus,
    /// In or on a vehicle when last perceived (its crew): not a man on foot.
    pub aboard: bool,
}

/// Where a friendly unit seen as a group (`Percept::SawElement`) was: centre, radius about it,
/// men in it and of them down, their posture, when.
#[derive(Clone, Debug, PartialEq)]
pub struct ElementMark {
    pub unit: crate::UnitId,
    pub pos: V2,
    pub extent_m: f64,
    pub strength: u16,
    pub down: u16,
    pub posture: crate::person::Posture,
    pub at: Time,
}

/// Rough visual magnitude for an unresolved group. Individual contacts represent people
/// who can be picked out separately.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApparentSize {
    Unclear,
    Several,
    Dozens,
    Many,
}

/// A remembered visual impression, possibly relayed by someone else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FormationMark {
    pub pos: V2,
    pub extent_m: f64,
    pub err_m: f64,
    pub side: Option<crate::Side>,
    pub size: ApparentSize,
    /// Motion relative to the original observer.
    pub motion: crate::ports::RelDir,
    pub observed_at: Time,
    pub reported_by: Option<PersonId>,
}

pub const FORMATION_MEMORY_S: f64 = 8.0;

/// An enemy body as a witness made it out and reported it (docs/30): what he saw (how many, of
/// which arm), where it was and which way it went, and WHEN he saw it, not when the report came.
/// The receiver keeps one per witness, the latest observed (a later report from the same man
/// corrects his earlier one; two reports from one witness are one witness, docs/18 §4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sighting {
    /// Who saw it (the man who made the count), and the man who sent the report.
    pub witness: PersonId,
    pub sender: PersonId,
    /// Where the body was when last seen (the middle of the men counted), and its 1-sd error, m.
    pub at: V2,
    pub err_m: f64,
    /// Its head (the man counted farthest along its way), m.
    pub head: V2,
    /// Men he believes he saw (his estimate, with his eye's error), and of them on horses.
    pub count: u32,
    pub mounted: u32,
    /// The way it was going (radians), if he saw it move.
    pub heading: Option<f64>,
    /// First and last time the witness saw it (the report covers that span).
    pub first_seen: Time,
    pub observed_at: Time,
    /// He saw its end go by (no new man for a while): the count is all he expects to see.
    pub complete: bool,
    /// When this report reached the holder (the witness himself: when he made it).
    pub received_at: Time,
}

#[derive(Clone, Default)]
pub struct Belief {
    pub contacts: Vec<Contact>,
    pub friends: Vec<FriendMark>,
    /// Friendly units last seen as groups (one mark per unit).
    pub elements: Vec<ElementMark>,
    /// Recent group sightings and reports, with their original observation times.
    pub formations: Vec<FormationMark>,
    /// What other people said about a place, kept apart from the holder's own map.
    pub places: places::PlaceReports,
    /// Orders this person holds (as received, possibly incomplete).
    pub orders: Vec<Order>,
    /// Time of the last incoming fire noticed.
    pub under_fire_at: Option<Time>,
    /// Most recent familiar distant fire. No direction, range, side or
    /// identity. Distinct from incoming fire and from a located contact.
    pub background_fire_at: Option<Time>,
    /// A short personal commitment, allocated only for the shared attention experiment.
    pub attention: Option<Box<Attention>>,
    /// Bearing of the most recent incoming fire, radians, if known.
    pub threat_bearing: Option<f64>,
    /// What this man makes of the fight from what he has seen and heard (docs/04 §3).
    pub situation: SituationEstimate,
    /// Broad, possibly mistaken expectation. Never a located contact.
    pub expectation: Option<EnemyExpectation>,
    /// Thrown objects (grenades) he has seen coming down or lying, or heard land, near him and
    /// not yet burst as far as he knows.
    pub incoming: Vec<IncomingMark>,
    /// Vehicles he knows of (docs/14): seen or heard, his own side's and the enemy's.
    pub vehicles: Vec<VehicleContact>,
    /// Latest understood claim per unit (unit, speaker, when spoken).
    pub commands: Vec<(crate::UnitId, PersonId, Time)>,
    /// Last wound report heard from each speaker, dated when spoken. Seeing the same
    /// person again refreshes FriendMark::at without dating the injury anew.
    pub wound_reports: Vec<(PersonId, Time)>,
    /// Ground he believes mined, and lanes through it he believes clear (docs/20 §4): from a
    /// sign, a mine fired in his sight or hearing, a mine found, a warning told; tape seen, a
    /// lane he cleared, a report.
    pub mines: Vec<crate::engineering::MineMark>,
    pub lanes: Vec<crate::engineering::LaneMark>,
    /// Where he has noticed shells bursting lately, and when last (`Percept::Burst`): one mark
    /// per place (`note_burst`), forgotten after `BURST_MEMORY_S`.
    pub bursts: Vec<(Time, V2)>,
    /// Enemy bodies reported to him, one per witness, the latest observed (docs/30).
    pub sightings: Vec<Sighting>,
    /// How far his senses reach now (docs/37 §4: for keeping touch in a file and the interval
    /// and pace by light). Set by rb-senses only while the pack's CANOPY_LIGHT or HEAR_MOVE is
    /// on; None otherwise.
    pub reach: Option<Reach>,
}

/// How far a man's senses reach where he is (docs/37 §4): `sight_m`, the farthest a standing
/// man is made out at all in the light on him (rb-senses `lit_ranges`: MAX_VISUAL_RANGE x light,
/// the canopy over him included); `hear_m`, the farthest a man walking on clear ground is heard
/// by him now, his own movement and the noise round him included, at the threshold of a man halted and listening (rb-senses `sound`; the flat FRIEND_HEAR_M with HEAR_MOVE
/// off); `at`, when last set.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach { pub sight_m: f64, pub hear_m: f64, pub at: Time }

/// Bursts within this of a place he already has marked refresh that mark, m.
pub const BURST_MERGE_M: f64 = 80.0;
/// A burst mark is forgotten after this long without another there, s.
pub const BURST_MEMORY_S: f64 = 180.0;

impl Belief {
    /// A report of an enemy body: kept as the witness's latest (an older observation from the same
    /// witness does not replace a newer one). True if it changed what he believes.
    pub fn note_sighting(&mut self, s: Sighting) -> bool {
        match self.sightings.iter_mut().find(|x| x.witness == s.witness) {
            Some(x) if s.observed_at > x.observed_at || (s.observed_at == x.observed_at && s.count != x.count) => { *x = s; true }
            Some(_) => false,
            None => { self.sightings.push(s); true }
        }
    }
    /// A shell burst noticed at `at` at time `t`.
    pub fn note_burst(&mut self, t: Time, at: V2) {
        self.bursts.retain(|b| t - b.0 < BURST_MEMORY_S);
        match self.bursts.iter_mut().find(|b| b.1.dist(at) < BURST_MERGE_M) { Some(b) => { b.0 = t; } None => self.bursts.push((t, at)) }
    }
    /// Has he noticed a burst within `r` m of `at` in the last `within` s?
    pub fn shelled_near(&self, t: Time, at: V2, r: f64, within: f64) -> bool { self.bursts.iter().any(|b| t - b.0 < within && b.1.dist(at) < r + 0.5 * BURST_MERGE_M) }
}

// Written out (not derived) so that a belief with no vehicles prints exactly as before the
// field existed: the run digests (`rb fingerprint`) of scenarios without vehicles stay equal.
impl std::fmt::Debug for Belief {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut d = f.debug_struct("Belief");
        d.field("contacts", &self.contacts).field("friends", &self.friends).field("elements", &self.elements).field("orders", &self.orders)
            .field("under_fire_at", &self.under_fire_at).field("threat_bearing", &self.threat_bearing).field("situation", &self.situation).field("incoming", &self.incoming);
        if let Some(a) = &self.attention { d.field("attention", a); }
        if let Some(at) = self.background_fire_at { d.field("background_fire_at", &at); }
        if !self.formations.is_empty() { d.field("formations", &self.formations); }
        if !self.places.is_empty() { d.field("places", &self.places); }
        if !self.vehicles.is_empty() { d.field("vehicles", &self.vehicles); }
        if !self.commands.is_empty() { d.field("commands", &self.commands); }
        if !self.wound_reports.is_empty() { d.field("wound_reports", &self.wound_reports); }
        if !self.mines.is_empty() { d.field("mines", &self.mines); }
        if !self.bursts.is_empty() { d.field("bursts", &self.bursts); }
        if !self.lanes.is_empty() { d.field("lanes", &self.lanes); }
        if !self.sightings.is_empty() { d.field("sightings", &self.sightings); }
        if let Some(r) = &self.reach { d.field("reach", r); }
        d.finish()
    }
}

/// The information a crew or radio warning can convey. Its position and
/// uncertainty include the speaker's error in describing the place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleReport {
    pub key: ContactKey,
    pub sender: PersonId,
    pub side: Side,
    pub class: crate::platform::PlatformClass,
    pub pos: V2,
    pub err_m: f64,
    pub observed_at: Time,
}

/// A vehicle known to him: by contact key (rb-core `platform::platform_key`), believed
/// position and error, side if made out, kind if recognised, heading and turret bearing when
/// seen, whether it moved or fired, when last seen and heard.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleContact {
    pub key: ContactKey,
    /// The observer has personally made out the silhouette. A radio
    /// classification alone gives no knowledge of hull or turret orientation.
    pub visually_identified: bool,
    /// Source of the position. Hearing an engine does not update the vehicle's orientation.
    pub source: ContactSource,
    pub pos: V2,
    pub err_m: f64,
    pub side: Option<Side>,
    pub class: Option<crate::platform::PlatformClass>,
    pub heading: f64,
    pub turret_bearing: Option<f64>,
    pub moving: bool,
    pub visible: bool,
    pub heard_only: bool,
    pub last_seen: Time,
    pub last_heard: Time,
    pub last_fired: Time,
    pub knocked_out: bool,
    /// Its type, once recognised (seen within `RECOGNISE_M`, docs/14 §2).
    pub type_name: Option<&'static str>,
}
impl VehicleContact {
    /// A contact for direct laying has to be in sight or at the last place
    /// the observer personally saw and identified it. A new report or sound
    /// can update that position without making it a point target.
    pub fn own_firing_mark(&self) -> bool {
        self.source == ContactSource::Seen && !self.heard_only && (self.visible || self.visually_identified)
    }

    /// An indistinct shape and a warning have to agree to within twice the
    /// combined position error before the warning can classify the shape.
    pub fn matches_position(&self, at: V2, err_m: f64) -> bool {
        self.pos.dist(at) <= 2.0 * self.err_m.hypot(err_m)
    }

    /// A bearing and a rough range, with no access to the vehicle itself.
    /// Prefer a recent sight or report to a less precise sound.
    pub fn by_sound(key: ContactKey, t: Time, pos: V2, err_m: f64, prior: Option<&Self>) -> Self {
        if let Some(prev) = prior {
            let mut next = prev.clone();
            next.visible = false;
            next.last_heard = t;
            if t - prev.last_seen >= 20.0 {
                next.pos = pos;
                next.err_m = err_m;
                next.source = ContactSource::Heard;
            }
            return next;
        }
        Self {
            key, visually_identified: false, source: ContactSource::Heard, pos, err_m,
            side: None, class: None, heading: 0.0, turret_bearing: None,
            moving: false, visible: false, heard_only: true, last_seen: -1e9,
            last_heard: t, last_fired: -1e9, knocked_out: false, type_name: None,
        }
    }
}
impl Belief {
    pub fn vehicle(&self, k: ContactKey) -> Option<&VehicleContact> { self.vehicles.iter().find(|v| v.key == k) }

    /// A warning can identify an indistinct shape. Keep the receiver's own
    /// sight or newer fix and never copy another observer's visual detail.
    pub fn note_vehicle_report(&mut self, r: VehicleReport) {
        let source = ContactSource::Reported(r.sender);
        if let Some(v) = self.vehicles.iter_mut().find(|v| v.key == r.key) {
            let keep = v.visible || v.last_seen >= r.observed_at;
            if v.knocked_out || v.side.is_some_and(|s| s != r.side) || (keep && !v.matches_position(r.pos, r.err_m)) { return }
            v.side.get_or_insert(r.side);
            v.class.get_or_insert(r.class);
            v.heard_only = false;
            if !keep {
                v.pos = r.pos;
                v.err_m = r.err_m;
                v.last_seen = r.observed_at;
                v.source = source;
            }
        } else {
            self.vehicles.push(VehicleContact {
                key: r.key, source, side: Some(r.side), class: Some(r.class), pos: r.pos,
                err_m: r.err_m, last_seen: r.observed_at, visually_identified: false,
                heading: 0.0, turret_bearing: None, moving: false, visible: false, heard_only: false,
                last_heard: -1e9, last_fired: -1e9, knocked_out: false, type_name: None,
            });
        }
    }
}

/// A grenade (or other thrown object) known to be coming down or lying at `at`, from his own
/// senses (rb-senses `Percept::Incoming`). `noticed_at`: when he first took it in; `seen_at`:
/// the last time he saw or heard it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IncomingMark { pub at: V2, pub landed: bool, pub noticed_at: Time, pub seen_at: Time }

/// Accumulated evidence for a proposition, in log-odds, decaying toward a prior
/// (docs/04 §3.1). `v`: log-odds; `conf`: decayed sum of |weight| received (how much has been
/// seen, either way); `at`: time of the last update with a non-zero weight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Evidence { pub v: f64, pub conf: f64, pub at: Time }
impl Evidence {
    /// Log-odds bound: evidence saturates (p ~ 0.998).
    pub const CAP: f64 = 6.0;
    pub const fn prior(v: f64) -> Evidence { Evidence { v, conf: 0.0, at: -1e9 } }
    /// Probability of the proposition.
    pub fn p(&self) -> f64 { 1.0 / (1.0 + (-self.v).exp()) }
    /// Strength above `prior`, 0..1, saturating `sat` log-odds above it.
    pub fn above(&self, prior: f64, sat: f64) -> f64 { ((self.v - prior) / sat).clamp(0.0, 1.0) }
    /// Relax toward `prior` with time constant `tau_s` over `dt` s.
    pub fn decay(&mut self, prior: f64, tau_s: f64, dt: f64) {
        let k = (-dt / tau_s.max(1e-6)).exp();
        self.v = prior + (self.v - prior) * k;
        self.conf *= k;
    }
    /// Add `w` log-odds of evidence (negative: against) at time `t`.
    pub fn add(&mut self, w: f64, t: Time) {
        if w == 0.0 { return }
        self.v = (self.v + w).clamp(-Self::CAP, Self::CAP);
        self.conf += w.abs();
        self.at = t;
    }
}
impl Default for Evidence { fn default() -> Self { Evidence::prior(0.0) } }

/// Number of bearing sectors in `SituationEstimate::threat` (22.5 degrees each, sector 0 centred
/// on bearing 0 = east, counter-clockwise).
pub const THREAT_SECTORS: usize = 16;

/// Believed enemy threat from one bearing sector.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ThreatSector {
    /// 0 quiet .. 1 heavy, decaying.
    pub intensity: f64,
    /// Nearest range estimate of the threat in this sector, m (None: unknown).
    pub range_m: Option<f64>,
    pub at: Time,
    /// Share of the intensity from his own senses (fire heard, seen or felt), as opposed to
    /// inferred from what friends do (their fire, their falling, their going to ground), 0..1.
    pub direct: f64,
}

/// What a man believes of his leader.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum LeaderState {
    #[default]
    Unknown,
    /// I am the acting leader as far as I know.
    Myself,
    Active,
    Pinned,
    /// Seen down at `since`.
    Down { since: Time },
    /// Not seen or heard since `since` for longer than the leader-contact time.
    NotSeen { since: Time },
}

/// Belief about the phase of the action. Until plans exist (docs/04 §5) this holds only the
/// drill-level inference "our advance or assault has started".
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PhaseBelief {
    pub advance_started: Evidence,
}

/// A man's estimate of the situation (docs/04 §3.1). Built only from percepts and messages
/// (P3), updated by rb-senses `integrate`. Evidence priors and decays are senses parameters.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SituationEstimate {
    /// Threat by bearing sector (THREAT_SECTORS entries once updated; empty = nothing yet).
    pub threat: Vec<ThreatSector>,
    pub enemy_assaulting: Evidence,
    pub flank_or_rear_threat: Evidence,
    /// Friends seen at L1 or better this step (not down).
    pub friends_visible: u16,
    /// A friend has recently been seen struck or going down.
    pub friends_down: Evidence,
    /// Fraction of the members of my unit I know of whom I believe down, 0..1.
    pub unit_down_frac: f64,
    pub friends_pinned: Evidence,
    pub friends_falling_back: Evidence,
    pub friends_engaging: Evidence,
    pub leader: LeaderState,
    /// Who I take to be my leader (designated, or next in succession once he is believed down).
    pub leader_id: Option<PersonId>,
    pub phase: PhaseBelief,
    /// Own machine gun or automatic rifle last seen firing, and whether one is known at all.
    pub own_mg_fired_at: Option<Time>,
    /// Last time a friend was seen throwing (a burst soon after is ours).
    pub friend_throw_at: Option<Time>,
    /// 0 quiet .. 1 desperate.
    pub severity: f64,
    /// The part of `severity` that is appraisal of what others do and what is coming
    /// (excludes his own wounds and isolation, which are stress inputs in their own right).
    pub severity_appraisal: f64,
    /// -1 losing .. +1 winning.
    pub momentum: f64,
    /// Log-odds behind `momentum` (momentum = tanh(v / 2)).
    pub momentum_ev: Evidence,
    /// Friends' postures as last seen, and when (for "goes prone"); only those seen last step kept.
    pub seen_postures: Vec<(PersonId, crate::person::Posture, Time)>,
    pub updated_at: Time,
}
impl SituationEstimate {
    /// Sector index of a bearing (radians).
    pub fn sector(bearing: f64) -> usize {
        let w = std::f64::consts::TAU / THREAT_SECTORS as f64;
        (((bearing / w).round() as i64).rem_euclid(THREAT_SECTORS as i64)) as usize
    }
    /// Centre bearing of a sector, radians.
    pub fn sector_bearing(i: usize) -> f64 { i as f64 * std::f64::consts::TAU / THREAT_SECTORS as f64 }
    /// Threat intensity at a bearing (0 if nothing known).
    pub fn threat_at(&self, bearing: f64) -> f64 { self.threat.get(Self::sector(bearing)).map_or(0.0, |s| s.intensity) }
    /// The most threatening sector: (centre bearing, sector), if any has intensity > 0.
    pub fn main_threat(&self) -> Option<(f64, &ThreatSector)> {
        self.threat.iter().enumerate().filter(|(_, s)| s.intensity > 0.0)
            .max_by(|a, b| a.1.intensity.total_cmp(&b.1.intensity))
            .map(|(i, s)| (Self::sector_bearing(i), s))
    }
}
impl Belief {
    pub fn contact(&self, k: ContactKey) -> Option<&Contact> { self.contacts.iter().find(|c| c.key == k) }
    pub fn friend(&self, who: PersonId) -> Option<&FriendMark> { self.friends.iter().find(|f| f.who == who) }
    /// Does he believe `who` out of the fight (seen down or wounded)?
    pub fn believes_out(&self, who: PersonId) -> bool { self.friend(who).is_some_and(|f| matches!(f.status, FriendStatus::Down | FriendStatus::Wounded)) }
    /// Start with the last reported leader, else the head of the roster. "I have command"
    /// after "I'm wounded" is evidence of leadership in that unit alone. It neither
    /// clears the injury nor overrides seeing the speaker down. Never pass over `me`.
    pub fn leader_of(&self, u: crate::UnitId, members: &[PersonId], me: PersonId) -> Option<PersonId> {
        let claim = self.commands.iter().find(|c| c.0 == u);
        let from = claim.and_then(|c| members.iter().position(|&m| m == c.1)).unwrap_or(0);
        members[from..].iter().copied().find(|&m| m == me || match self.friend(m).map(|f| f.status) {
            Some(FriendStatus::Down) => false,
            Some(FriendStatus::Wounded) => claim.is_some_and(|&(_, who, said)| {
                who == m && self.wound_reports.iter().any(|&(p, at)| p == m && at < said)
            }),
            _ => true,
        })
    }
    /// Enemy contacts (known enemy side or unknown) not believed down.
    pub fn hostiles(&self, my_side: Side) -> impl Iterator<Item = &Contact> {
        self.contacts.iter().filter(move |c| c.side != Some(my_side) && !c.down)
    }
}
