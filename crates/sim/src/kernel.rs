//! The kernel: one tick of framework section 4.3, arbitration (section 6.2) and the
//! physical side of runners, grenades and movement. Subsystems are reached only through
//! the ports in `rb_core::ports` (P8); controllers only through `Controller` (P4).
use crate::fidelity::FidelityPolicy;
use crate::physique;
use crate::profile::{Profile, Stage};
use std::time::Instant;
use crate::stats::Stats;
mod attention;
mod barrel;
mod musket;
mod bodyspace;
mod traffic;
mod protection;
pub mod cavalry;
mod walls;
mod hulls;
pub mod engineering;
pub mod platform;
pub mod platform_route;
mod platform_senses;
mod crew_calls;
pub mod weather;
pub mod atgun;
mod guided;
mod suppress;
mod care;
mod supply;
mod arrival;
mod capture;
/// Threads inside one run and the deterministic parallel map (docs/09 WP 1.4; the thread rule).
pub use rb_senses::par;
use rb_core::belief::{ContactKey, FriendStatus};
use rb_core::body::{Consciousness, Gait};
use rb_core::c2::{Addressee, Channel, Content, Message, Receipt, Received, Reception};
use rb_core::control::{Act, AimPoint, BilletView, Controller, Observation, SelfView};
use rb_core::data::{ThrowableKind, WeaponClass};
use rb_core::events::Event;
use rb_core::org::{Echelon, Fidelity};
use rb_core::person::{Aim, Busy, NerveState, Pace, Posture};
use rb_core::ports::{BallisticsModel, BodyModel, CommsModel, ObscurantModel, Percept, RoundOutcome, SensesModel, ShotRequest, SmokeCloud, SmokeKind, Stimulus};
use rb_core::rng::tag;
use rb_core::world::{Sound, SoundKind, Thrown};
use rb_core::{MsgId, PersonId, Rng, Side, Time, UnitId, World, V2};

/// The swappable subsystem models (P8).
pub struct Models {
    pub senses: Box<dyn SensesModel>,
    pub ballistics: Box<dyn BallisticsModel>,
    pub body: Box<dyn BodyModel>,
    pub comms: Box<dyn CommsModel>,
    pub obscurants: Box<dyn ObscurantModel>,
}

/// Placeholder obscurant model: a static opaque cloud for the burn time (replaced by rb_effects::FieldSmoke).
pub struct StaticSmoke;
impl ObscurantModel for StaticSmoke {
    fn deploy(&self, w: &mut World, source: PersonId, at: V2, kind: SmokeKind, _rng: &mut Rng) {
        w.smoke.push(SmokeCloud { kind, source: Some(source), pos: at, sigma_m: 8.0, height_m: 6.0, centre_depth: 4.0, born: w.t, emit_until: w.t + 90.0 });
    }
    fn step(&self, w: &mut World, _dt: f64) { let t = w.t; w.smoke.retain(|c| t < c.emit_until + 30.0); }
}

/// Time a hand-thrown object is in the air over `d` m: a lob at 45 degrees from about the
/// height it lands at, t = sqrt(2 d / g) (1.0 s at 5 m, 1.4 s at 10 m, 2.0 s at 20 m). Grade A
/// for the physics, D for the 45-degree lob (grenades are lobbed for range and to drop into a
/// hole or over a wall; a flat throw at a few metres is quicker).
pub fn throw_flight_s(d: f64) -> f64 { (2.0 * d.max(0.0) / 9.81).sqrt() }

/// Kernel tuning: periods of the staggered systems (framework section 4.2).
#[derive(Clone, Debug)]
pub struct Periods {
    /// Perception and decision period, ticks.
    pub perceive: u64,
    /// Physiology period, ticks.
    pub physiology: u64,
    /// Fidelity policy period, ticks.
    pub fidelity: u64,
    /// Element dynamics period, ticks (framework §13: the Element tier steps at 1–60 s).
    pub element: u64,
}
impl Default for Periods { fn default() -> Self { Periods { perceive: 5, physiology: 10, fidelity: 50, element: 10 } } }

/// Per-person, per-state rates of perception, belief integration and decision (docs/04 §4,
/// docs/05 §6.1). A man's attention and decision tempo follow his situation: under fire or
/// watching an enemy he looks and reacts every perception period (0.5 s, docs/04 §4 rifleman);
/// alert (fire heard close in the last minute, or an enemy known but not in view) every
/// `alert_s`; quiet (no threat believed) every 2 s. `alert_s` defaults to 0.5 s: at 1 s (docs/04
/// §4 allows it) bocage moved from 50 % to 71 % defender broken over 72 seeds (z 2.6, docs/05
/// §9.2), outside noise; at 0.5 s it is within noise. The state is read from his own body, nerve and belief
/// (P3). Men are staggered by roster index over the periods, so ticks stay balanced. Every
/// period is a multiple of `Periods::perceive`.
///
/// Wakes (due at once, whatever the phase): rounds at him (near miss, hit, blast within
/// `wake_blast_m`), a thrown object landing within `wake_land_m` (whether he takes it in is the
/// senses' call: the wake only lets him look now), a message addressed to him or his unit, a
/// shot within `wake_shot_m` while he is quiet (the onset of fire is a surprise that seizes
/// attention), refinement of his unit.
///
/// Element tier (P9): members of an Element unit other than its leader do not perceive at all
/// (`Schedule::INACTIVE`); the leader perceives for the element at `element_s` or faster,
/// searching for all its able members (`Schedule::eyes`: his detection hazard times their
/// number, i.e. P(some member detects) for men sharing his view), and reads his own men by
/// presence rather than by a sight line each. His controller still decides; members' do not.
#[derive(Clone, Debug)]
pub struct Rates {
    /// Off: everyone perceives, integrates and decides every perception period.
    pub enabled: bool,
    pub contact_s: f64,
    pub alert_s: f64,
    pub quiet_s: f64,
    /// Unit leaders (squad, team, platoon) are never slower than this: they keep watching
    /// their men (docs/04 §4: squad leader 1–2 s).
    pub leader_s: f64,
    /// Leader of an Element unit, perceiving for it.
    pub element_s: f64,
    /// In contact: rounds at him, or he fired, within this many seconds.
    pub contact_fire_s: f64,
    /// In contact: an enemy seen within this many seconds.
    pub contact_seen_s: f64,
    /// In contact: an enemy believed within this distance, however he is known (assault and
    /// grenade distance: seconds decide there).
    pub contact_near_m: f64,
    /// Alert: fire noticed (heard close or at him) within this many seconds.
    pub alert_fire_s: f64,
    pub wake_shot_m: f64,
    pub wake_blast_m: f64,
    pub wake_land_m: f64,
}
impl Default for Rates {
    fn default() -> Self {
        Rates { enabled: true, contact_s: 0.5, alert_s: 0.5, quiet_s: 2.0, leader_s: 1.0, element_s: 2.0,
            contact_fire_s: 10.0, contact_seen_s: 5.0, contact_near_m: 150.0, alert_fire_s: 60.0, wake_shot_m: 200.0, wake_blast_m: 50.0, wake_land_m: 20.0 }
    }
}

/// Engagement state of a man for his perception rate (`Rates`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Engagement { Contact, Alert, Quiet }

/// His engagement state, from his own body, nerve and belief (P3) and the kernel's record of
/// rounds that came at him (`struck_at`).
pub fn engagement(p: &rb_core::person::Person, struck_at: Time, t: Time, r: &Rates) -> Engagement {
    let b = &p.belief;
    let fired = t - p.last_shot_t < r.contact_fire_s || t - struck_at < r.contact_fire_s;
    let rushing = p.pace == Pace::Rush && p.move_to.is_some();
    if fired || rushing || p.nerve.state != NerveState::Steady
        || b.contacts.iter().any(|c| c.side != Some(p.side) && !c.down
            && ((!c.heard_only && t - c.last_seen < r.contact_seen_s) || c.pos.dist(p.pos) < r.contact_near_m)) {
        return Engagement::Contact
    }
    if b.under_fire_at.is_some_and(|x| t - x < r.alert_fire_s) || t - struck_at < r.alert_fire_s || b.contacts.iter().any(|c| c.side != Some(p.side) && !c.down) {
        return Engagement::Alert
    }
    if b.formations.iter().any(|m| m.side != Some(p.side) && t - m.observed_at <= rb_core::belief::FORMATION_MEMORY_S) {
        return Engagement::Alert;
    }
    Engagement::Quiet
}

pub struct Sim {
    pub w: World,
    pub models: Models,
    pub controllers: Vec<Box<dyn Controller>>,
    /// Persons driven by a human seat (the fidelity policy keeps them and their surroundings fine).
    pub seats: Vec<PersonId>,
    pub periods: Periods,
    pub rates: Rates,
    pub policy: FidelityPolicy,
    pub lod: crate::fidelity::LodState,
    pub stats: Stats,
    /// Export-only detail for the existing "horse: ridden down" and
    /// "struck by a falling horse" notes. Never consulted by a controller.
    pub horse_contacts: Vec<cavalry::HorseContact>,
    care: care::CareState,
    pub grounds: Option<Box<crate::drills::grounds::Grounds>>,
    pub relief: Option<Box<crate::battalion::relief::Watch>>,
    stimuli: Vec<Stimulus>,
    percepts: Vec<Vec<Percept>>,
    /// Received since the last perception step (fed to belief integration).
    inbox_belief: Vec<Vec<Received>>,
    /// Received since the last decision step (fed to controllers).
    inbox_ctrl: Vec<Vec<Receipt>>,
    /// Throws made in the run (numbers each `Thrown`).
    throws: u64,
    smokes: Vec<(PersonId, V2, Time, SmokeKind)>,
    leaders: Vec<Option<PersonId>>,
    /// Acts refused since each person's last decision (fed back in SelfView.refused).
    refused: Vec<Vec<(Act, &'static str)>>,
    current_act: Option<Act>,
    /// Utterance in progress per person (voice, whistle, briefing a runner): message, end, channel.
    speaking: Vec<Option<(MsgId, Time, Channel)>>,
    /// Local transmission counts survive interruptions and ignore refused requests.
    sent: Vec<u64>,
    /// Acts proposed in the current decision step: (person index, coarse, act). Reused buffer.
    proposed: Vec<(u32, bool, Act)>,
    /// Rounds fired in the current decision step whose effects wait until every weapon act of
    /// the step is resolved (see `decide`).
    deferred_rounds: Vec<(PersonId, V2, WeaponClass, Vec<RoundOutcome>, Rng)>,
    defer_rounds: bool,
    /// Adoption diff around belief integration: persons with an order in their inbox, and the
    /// order ids they held before. Reused buffers.
    adopt_check: Vec<u32>,
    held_orders: Vec<(u32, u64)>,
    /// Per-observer novelty history for the shared attention experiment.
    attention: Option<Vec<attention::History>>,
    /// Last logged reason and last active order (also maintained for quiet runs).
    last_reason: Vec<String>,
    last_order: Vec<Option<u64>>,
    /// Per-stage timers (`rb run --profile`); None: no timestamps are taken.
    pub prof: Option<Box<Profile>>,
    /// The end rule first met and when (`crate::end`): with a run-on (`run_on_s`, docs/11 §4)
    /// the run goes on after it, and ends with its result. None until one is met.
    pub end_met: Option<crate::stats::EndMet>,
    pub(crate) quiet: crate::inactivity::Watch,
    /// Routes round walls (`walls`; used only on maps where walls block movement).
    walls: walls::WallNav,
    /// Believed maps for controllers (`rb_core::believed`; only with `TerrainRules::believed_maps`).
    believed: Option<Box<rb_core::believed::BelievedMaps>>,
    /// Who perceives, integrates and decides at the current perception step.
    pub sched: rb_core::ports::Schedule,
    /// Per person: time of his last perception step (NaN: never).
    last_perceived: Vec<Time>,
    /// Per person: due at the next perception step whatever his rate (see `Rates`).
    wake: Vec<bool>,
    /// Per person: last time rounds came at him (near miss, hit, blast close).
    struck_at: Vec<Time>,
    /// Per person: his BilletView and the organisation fingerprint it was built for (who can
    /// act, who is a casualty, who carries a message, who leads each unit). Rebuilt only when
    /// that changes.
    billets: Vec<Option<(u64, BilletView)>>,
    org_print: u64,
    /// Persons the per-tick loops (busy, movement, treatment, runners) visit: everyone except the
    /// men an Element carries who are free, unhurt and able (they have nothing to step: the
    /// element moves them, P9). A superset is harmless (each loop keeps its own tests), so the
    /// list is rebuilt only when it may have to grow: a fidelity switch (`loose_switches`), an
    /// act by a man of an Element (speech makes him busy, a runner leaves it), a hit on one.
    /// Cost then scales with the fine men and the elements, not with the force (docs/05 §12).
    loose: Vec<u32>,
    /// Per person: his facing at the start of the current decision step (where his weapon
    /// pointed before this step's acts), and the last swing of his weapon onto a new line
    /// (angle, rad, and when it ended), for the aim error of a snap shot (`swing_onto`).
    facing_prev: Vec<f64>,
    swing: Vec<(f64, Time)>,
    loose_dirty: bool,
    loose_switches: u64,
    loose_n: usize,
    /// Close-order and muzzle-loader mechanisms (`musket`): cadence, fouling, thrusts.
    pub close: musket::CloseState,
    /// Body space (`bodyspace`, docs/29 §9.2): inert unless the pack switches it on.
    pub body: bodyspace::BodySpace,
    traffic: traffic::Traffic,
    /// Vehicles' pending boardings and dismounts (`platform`, docs/14).
    pub plat: platform::PlatState,
    vehicle_sight: platform_senses::VehicleSightCache,
    /// Machine-gun barrel heat (`barrel`, docs/23).
    pub barrel: barrel::BarrelState,
    /// Dust raised by vehicles (`weather`, docs/23).
    pub weather: weather::WeatherState,
    /// Field engineering (`engineering`, docs/20): inert without wire kinds, mines or kit.
    pub eng: engineering::EngState,
}

/// The thrust distance of the close-order drill before reach was the weapon's (`MELEE_REACH`
/// off), m.
pub const CLOSE_REACH_M: f64 = 2.0;
/// With `MELEE_REACH` on, a thrust passes over the shoulder of one friend in its line, not two
/// (docs/29 §9.3: the second rank of spears or bayonets reaches past the first, the third does
/// not); a friend is in the line when he stands within `THRUST_LINE_M` of it.
pub const THRUST_PAST: u32 = 1;
pub const THRUST_LINE_M: f64 = 0.3;

/// Movement speed by pace on level open ground for an unloaded man, m/s.
/// Walk: quick time 120 steps/min × 76 cm; Quick: double time 180 × 91 cm (FM 22-5 cadences; grade A
/// for drill cadence, grade D as field speeds). Crawl and rush are estimates.
/// Speed of a man moving crouched (along a trench, below the parapet) as a fraction of his
/// upright pace. Grade D: a crouched gait is roughly half to two thirds of the upright one, and a
/// 1.2 m trench with traverses slows him further (estimate).
pub const CROUCH_SPEED_F: f64 = 0.6;
/// Time to sling one weapon and take up the other, s (grade D: unsling a bazooka or raise and
/// arm a Panzerfaust's sight, a few seconds; docs/15).
pub const SWITCH_WEAPON_S: f64 = 3.0;
pub fn base_speed(p: Pace) -> f64 { match p { Pace::Crawl => 0.4, Pace::Walk => 1.5, Pace::Quick => 2.7, Pace::Rush => 4.2 } }

/// Apply the same physical limit to a new request and to an existing trip.
fn foot_pace(gait: Gait, requested: Pace) -> Option<Pace> {
    match (gait, requested) {
        (Gait::Immobile, _) => None,
        (Gait::Crawl, _) => Some(Pace::Crawl),
        (Gait::Walk, Pace::Quick | Pace::Rush) => Some(Pace::Walk),
        (Gait::Quick, Pace::Rush) => Some(Pace::Quick),
        _ => Some(requested),
    }
}

/// Metabolic rate while walking with a load, W (Pandolf, Givoni & Goldman 1977).
/// m body kg, l load kg, v m/s, grade %, eta terrain factor (1.0 treadmill … 1.5 light brush … 2.1 swamp).
pub fn pandolf_w(m: f64, l: f64, v: f64, grade_pct: f64, eta: f64) -> f64 {
    1.5 * m + 2.0 * (m + l) * (l / m).powi(2) + eta * (m + l) * (1.5 * v * v + 0.35 * v * grade_pct)
}

impl Sim {
    /// In the controlled field-post exercise each round has independent
    /// space to walk. They share service queues but never impede each
    /// other en route. Keep this local to this simulation instance.
    pub(crate) fn separate_walking_routes(&mut self) {
        self.traffic.separate_routes = true;
    }

    /// A wound's effect on a man's fire and on his will (`WOUND_WILL`, docs/41 §4), once per
    /// wound inflicted in the `span` s up to now: his handling cut by its pain (rb-effects
    /// `body::pain_handling`), and, if he can still walk, a draw of whether he goes back out of
    /// the fight (`body::leave_p`): his gait capped at a walk, which makes him one of the walking
    /// wounded (the 1944 controllers send them to the aid station; a man of a formed body falls
    /// out already when wounded). Its own random stream: no other draw moves.
    fn wound_will(&mut self, span: f64) {
        let (t, seed) = (self.w.t, self.w.seed);
        for p in self.w.persons.iter_mut() {
            if p.body.dead || p.body.wounds.is_empty() { continue }
            let new: Vec<(usize, rb_core::body::Region, u8)> = p.body.wounds.iter().enumerate()
                .filter(|(_, wd)| wd.inflicted_at > t - span + 1e-6 && wd.inflicted_at <= t + 1e-6)
                .map(|(k, wd)| (k, wd.region, wd.ais)).collect();
            for (k, region, ais) in new {
                let caps = &mut p.body.capacities;
                if !caps.can_walk() { continue }
                let h = rb_effects::body::pain_handling(region, ais);
                caps.arm_left *= h;
                caps.arm_right *= h;
                let mut rng = Rng::stream(seed, &[tag::WOUNDS, 0x77, p.id.0 as u64, k as u64]);
                if caps.gait > Gait::Walk && rng.chance(rb_effects::body::leave_p(ais)) { caps.gait = Gait::Walk; }
            }
        }
    }

    pub fn new(mut w: World, models: Models, controllers: Vec<Box<dyn Controller>>) -> Sim {
        // What the men of the pack wear (docs/29 §9.4; nothing without a [protection] table).
        protection::equip(&mut w);
        let n = w.persons.len();
        assert_eq!(controllers.len(), n, "one controller per person");
        let leaders = (0..w.units.len()).map(|u| w.unit_leader(UnitId(u as u32))).collect();
        let mut w = w;
        w.terrain.index_walls();
        let believed = w.terrain.rules.believed_maps.then(Default::default);
        let eng = engineering::EngState::new(&w);
        seed_friend_marks(&mut w);
        // A briefing or an already-held task can influence the very
        // first observation, before any controller has taken a turn.
        for (i,p) in w.persons.iter_mut().enumerate() {
            if w.arrivals.held(i) { continue; }
            let parent = w.units.get(p.unit.0 as usize).and_then(|u| u.parent);
            p.belief.initial_expectation(p.pos, p.unit, parent, w.t);
        }
        Sim { w, models, controllers, seats: vec![], periods: Periods::default(), policy: FidelityPolicy::default(), stats: Stats::new(n),
            horse_contacts: vec![],
            care: care::CareState::default(),
            grounds: None,
            relief: None,
            stimuli: vec![], percepts: vec![vec![]; n], inbox_belief: vec![vec![]; n], inbox_ctrl: vec![vec![]; n], throws: 0, smokes: vec![], leaders, refused: vec![vec![]; n], current_act: None, prof: None, end_met: None, quiet: Default::default(),
            speaking: vec![None; n], sent: vec![0; n], proposed: vec![], deferred_rounds: vec![], defer_rounds: false, adopt_check: vec![], held_orders: vec![], attention: None, last_reason: vec![String::new(); n], last_order: vec![None; n],
            lod: Default::default(), rates: Rates::default(), sched: rb_core::ports::Schedule::default(), last_perceived: vec![f64::NAN; n], wake: vec![false; n], struck_at: vec![-1e9; n], billets: vec![None; n], org_print: 0, loose: vec![], facing_prev: vec![f64::NAN; n], swing: vec![(0.0, -1e9); n], loose_dirty: true, loose_switches: 0, loose_n: 0, close: Default::default(), body: Default::default(), traffic: Default::default(), walls: Default::default(), believed, plat: Default::default(), vehicle_sight: Default::default(), barrel: Default::default(), weather: Default::default(), eng }
    }

    /// Put a controller (for instance a human seat) in a person (P4: same interface as AI).
    pub fn seat(&mut self, who: PersonId, c: Box<dyn Controller>) { self.controllers[who.0 as usize] = c; if !self.seats.contains(&who) { self.seats.push(who); } }

    fn rng(&self, tags: &[u64]) -> Rng { Rng::stream(self.w.seed, tags) }

    /// Start a stage timer (None when profiling is off).
    #[inline]
    pub fn tic(&self) -> Option<Instant> { if self.prof.is_some() { Some(Instant::now()) } else { None } }
    /// Book the time since `t0` to stage `s`.
    #[inline]
    pub fn toc(&mut self, s: Stage, t0: Option<Instant>) { if let (Some(p), Some(t0)) = (self.prof.as_mut(), t0) { p.add(s, t0); } }

    /// One tick.
    pub fn step(&mut self) {
        let dt = self.w.dt;
        let tick = self.w.tick;
        if let Some(p) = self.prof.as_mut() { p.ticks += 1; p.person_ticks += self.w.persons.len() as u64; }
        self.w.noise.prune(self.w.t);
        self.light_step();
        if !self.w.arrivals.is_empty() { self.arrivals(); }

        let t0 = self.tic();
        if tick % self.periods.fidelity == 0 { crate::fidelity::apply(self); }
        self.toc(Stage::Fidelity, t0);

        // Comms delivery (every tick).
        let t0 = self.tic();
        let deliveries = self.models.comms.step(&mut self.w, dt);
        for d in deliveries { self.deliver(d.receiver, d.received); }
        self.toc(Stage::Comms, t0);
        let t0 = self.tic();
        self.runners();
        self.toc(Stage::Runners, t0);

        let decide = tick % self.periods.perceive == 0;
        if decide {
            let stimuli = std::mem::take(&mut self.stimuli);
            let t0 = self.tic();
            self.schedule(&stimuli);
            let sched = std::mem::take(&mut self.sched);
            self.models.senses.perceive_scheduled(&self.w, &stimuli, &sched, &mut self.percepts);
            self.percepts.resize(self.w.persons.len(), vec![]);
            self.toc(Stage::Perceive, t0);
            if let Some(prof) = self.prof.as_mut() {
                (prof.heard, prof.background) = self.models.senses.hearing_counts();
                if self.attention.is_some() { prof.unplaced = self.models.senses.unplaced_count(); }
            }
            let t0 = self.tic();
            // Only the men due integrate; the others' messages wait in their inbox.
            let n = self.w.persons.len();
            let mut inbox: Vec<Vec<Received>> = vec![vec![]; n];
            for (i, ib) in inbox.iter_mut().enumerate() { if sched.due(i) { std::mem::swap(ib, &mut self.inbox_belief[i]); } }
            self.note_held_orders(&inbox);
            self.models.senses.integrate_scheduled(&mut self.w, &self.percepts, &inbox, &sched);
            self.traffic.observe(&self.w, &self.care, &sched, &self.percepts);
            if !self.w.platforms.is_empty() {
                let t_platform = self.tic();
                self.platform_senses(&sched);
                self.toc(Stage::PlatformSenses, t_platform);
            }
            self.log_adoptions(&inbox);
            self.toc(Stage::Integrate, t0);
            self.sched = sched;
            self.decide();
        }

        let t0 = self.tic();
        self.refresh_loose();
        self.finish_busy();
        self.toc(Stage::Busy, t0);
        let t0 = self.tic();
        self.engineering_pre();
        self.movement(dt);
        // Vehicles move after the men, and carry their crews (docs/14).
        if !self.w.platforms.is_empty() { self.platforms_step(dt); }
        if !self.w.riders.is_empty() { self.horses_step(dt); }
        self.carry_step();
        self.airlift_step();
        self.toc(Stage::Movement, t0);
        let t0 = self.tic();
        self.detonations();
        // Guided missiles in flight (docs/66), after the vehicles have moved.
        if !self.w.missiles.is_empty() { self.missiles_step(dt); }
        if !self.w.fires.is_empty() { self.area_fire(); }
        self.engineering(dt);
        self.toc(Stage::Detonations, t0);
        let t0 = self.tic();
        self.smoke_release();
        if tick % self.periods.perceive == 0 { self.models.obscurants.step(&mut self.w, dt * self.periods.perceive as f64); }
        self.toc(Stage::Smoke, t0);
        let t0 = self.tic();
        self.treatments(dt);
        self.toc(Stage::Treatment, t0);
        let t0 = self.tic();
        if tick % self.periods.physiology == 0 {
            self.models.body.physiology(&mut self.w, dt * self.periods.physiology as f64);
            if rb_senses::params::WOUND_WILL.v() >= 0.5 { self.wound_will(dt * self.periods.physiology as f64); }
        }
        self.toc(Stage::Physiology, t0);
        let t0 = self.tic();
        self.succession();
        // the helpless men the enemy has reached are taken (docs/65 §65.18.3)
        self.captures();
        self.toc(Stage::Succession, t0);
        let t0 = self.tic();
        if tick % self.periods.element == 0 { crate::fidelity::element_step(self, dt * self.periods.element as f64); }
        self.toc(Stage::Element, t0);
        self.line_probe();

        self.w.tick += 1;
        self.w.t = self.w.tick as f64 * dt;
        if let Some(mut grounds) = self.grounds.take() {
            grounds.step(self);
            self.grounds = Some(grounds);
        }
        if let Some(mut watch) = self.relief.take() {
            watch.step(self);
            self.relief = Some(watch);
        }
    }

    /// Rebuild `loose` if it may have to grow (see the field).
    fn refresh_loose(&mut self) {
        let n = self.w.persons.len();
        if !self.loose_dirty && self.loose_switches == self.stats.fidelity_switches && self.loose_n == n { return }
        self.loose_dirty = false;
        self.loose_n = n;
        self.loose_switches = self.stats.fidelity_switches;
        self.loose.clear();
        let w = &self.w;
        self.loose.extend((0..n as u32).filter(|&i| {
            let p = &w.persons[i as usize];
            w.units[p.unit.0 as usize].fidelity == Fidelity::Entity || p.carrying.is_some() || !matches!(p.busy, Busy::Free)
                || !p.body.can_act() || p.body.is_wounded()
        }));
    }

    /// Build `self.sched` for this perception step (`Rates`).
    fn schedule(&mut self, stimuli: &[Stimulus]) {
        use rb_core::ports::Schedule;
        let n = self.w.persons.len();
        let t = self.w.t;
        let base = self.w.dt * self.periods.perceive as f64;
        let step = self.w.tick / self.periods.perceive;
        self.last_perceived.resize(n, f64::NAN);
        self.wake.resize(n, false);
        self.struck_at.resize(n, -1e9);
        // Rounds at a man wake him (and put him in contact). Only flags are set, so the men near
        // many blasts are found through a grid of cells at least `wake_blast_m` wide (3 x 3 cells
        // round each blast; same men as the full scan).
        let blasts = stimuli.iter().filter(|s| matches!(s, Stimulus::Blast { .. })).count();
        let r = self.rates.wake_blast_m;
        let grid: Option<(f64, Vec<(i64, i64, u32)>)> = (blasts >= 8 && r.is_finite() && r > 0.0).then(|| {
            let c = r * 1.001;
            let mut v: Vec<(i64, i64, u32)> = self.w.persons.iter().enumerate()
                .filter(|(_, p)| p.pos.x.is_finite() && p.pos.y.is_finite())
                .map(|(i, p)| ((p.pos.x / c).floor() as i64, (p.pos.y / c).floor() as i64, i as u32)).collect();
            v.sort_unstable();
            (c, v)
        });
        for st in stimuli {
            match *st {
                Stimulus::NearMiss { victim, .. } | Stimulus::Hit { victim, .. } => { let v = victim.0 as usize; self.wake[v] = true; self.struck_at[v] = t; }
                Stimulus::Blast { at, .. } => match &grid {
                    Some((c, cells)) if at.x.is_finite() && at.y.is_finite() => {
                        let (cx, cy) = ((at.x / c).floor() as i64, (at.y / c).floor() as i64);
                        for x in cx - 1..=cx + 1 {
                            let lo = cells.partition_point(|e| (e.0, e.1) < (x, cy - 1));
                            for &(ex, ey, i) in &cells[lo..] {
                                if (ex, ey) > (x, cy + 1) { break }
                                let i = i as usize;
                                if self.w.persons[i].pos.dist_le(at, r) { self.wake[i] = true; self.struck_at[i] = t; }
                            }
                        }
                    }
                    _ => { for (i, p) in self.w.persons.iter().enumerate() { if p.pos.dist_le(at, r) { self.wake[i] = true; self.struck_at[i] = t; } } }
                },
                Stimulus::Shot { .. } => {}
            }
        }
        // A grenade landing since the last perception step: men near it look now.
        for g in &self.w.thrown {
            if g.lands_at > t - base && g.lands_at <= t {
                let r = self.rates.wake_land_m;
                for (i, p) in self.w.persons.iter().enumerate() { if p.pos.dist_le(g.land, r) { self.wake[i] = true; } }
            }
        }
        let s = &mut self.sched;
        s.step = step;
        s.state.clear(); s.state.resize(n, Schedule::DUE);
        s.since.clear(); s.since.resize(n, base);
        s.eyes.clear(); s.eyes.resize(n, 1.0);
        let r = &self.rates;
        let calls = |sec: f64| ((sec / base).round() as u64).max(1);
        let max_since = r.quiet_s.max(r.element_s).max(base);
        for i in 0..n {
            let p = &self.w.persons[i];
            let u = &self.w.units[p.unit.0 as usize];
            let coarse = u.fidelity != Fidelity::Entity && p.carrying.is_none();
            let leader = self.leaders[p.unit.0 as usize] == Some(p.id);
            // The crew of a coarse vehicle: its commander perceives for them (docs/14).
            let carried = !self.w.platforms.is_empty() && platform::inactive_crew(&self.w, i);
            // A man still to arrive (rb-core `arrival`) is off the field: he neither perceives nor decides.
            if (coarse && !leader) || carried || self.w.arrivals.held(i) {
                if let Some(pf) = self.prof.as_mut() { pf.by_state[3] += 1; }
                s.state[i] = Schedule::INACTIVE;
                self.last_perceived[i] = f64::NAN;
                self.wake[i] = false;
                continue;
            }
            let last = self.last_perceived[i];
            let e = engagement(p, self.struck_at[i], t, r);
            if let Some(pf) = self.prof.as_mut() { pf.by_state[e as usize] += 1; }
            let due = if !r.enabled || last.is_nan() || self.wake[i] { true } else {
                let mut period = match e { Engagement::Contact => r.contact_s, Engagement::Alert => r.alert_s, Engagement::Quiet => r.quiet_s };
                if leader || p.billet.is_leader() { period = period.min(r.leader_s); }
                if coarse { period = period.max(r.element_s); }
                // The onset of fire close by seizes a quiet man's attention.
                let woken = e == Engagement::Quiet && stimuli.iter().any(|st| matches!(*st, Stimulus::Shot { from, .. } if from.dist_le(p.pos, r.wake_shot_m)));
                let pc = calls(period);
                woken || (step + (i as u64 & 3)) % pc == 0 || t - last >= period - 1e-6
            };
            if !self.w.platforms.is_empty() {
                if let Some(a) = self.w.aboard_of(p.id) { let pl = self.w.platform(a.platform); if pl.coarse { s.eyes[i] = platform::able_aboard(&self.w, pl).max(1) as f64; } }
            }
            if coarse {
                // He searches for the element: every able member not detached.
                s.eyes[i] = u.members.iter().filter(|&&m| { let q = &self.w.persons[m.0 as usize]; q.can_act() && q.carrying.is_none() }).count().max(1) as f64;
            }
            if due {
                s.since[i] = if last.is_nan() { base } else { (t - last).clamp(base, max_since) };
                self.last_perceived[i] = t;
                self.wake[i] = false;
            } else {
                s.state[i] = Schedule::LISTENING;
                s.since[i] = t - last;
            }
        }
        if let Some(pf) = self.prof.as_mut() { pf.perceived += s.state.iter().filter(|&&x| x == Schedule::DUE).count() as u64; }
    }

    /// Before belief integration: who has an order in his inbox, and which orders he holds.
    fn note_held_orders(&mut self, inbox: &[Vec<Received>]) {
        self.adopt_check.clear();
        self.held_orders.clear();
        for (i, ib) in inbox.iter().enumerate() {
            if !ib.iter().any(|r| matches!(r.understood, Content::Order(_))) { continue }
            self.adopt_check.push(i as u32);
            self.held_orders.extend(self.w.persons[i].belief.orders.iter().map(|o| (i as u32, o.id)));
        }
    }

    /// After belief integration: an order now held that was not held before was adopted from
    /// this step's inbox (`OrderAdopted`, with the message it came in). Overheard orders that
    /// integration rightly ignored produce nothing.
    fn log_adoptions(&mut self, inbox: &[Vec<Received>]) {
        let t = self.w.t;
        for &i in &self.adopt_check {
            for o in &self.w.persons[i as usize].belief.orders {
                if self.held_orders.contains(&(i, o.id)) { continue }
                let msg = inbox[i as usize].iter().rev().find(|r| matches!(&r.understood, Content::Order(x) if x.id == o.id)).map_or(MsgId(0), |r| r.msg.id);
                self.w.log.events.push(Event::OrderAdopted { t, who: PersonId(i), order: o.id, msg, task: o.task.describe() });
            }
        }
    }

    fn deliver(&mut self, to: PersonId, r: Received) {
        // Adoption of an order is logged where it enters belief (`log_adoptions`), not here: a
        // bystander who overhears an order receives it but does not adopt it.
        self.stats.msgs_received += 1;
        // Being addressed draws attention: he takes it in at the next perception step.
        let mine = match r.msg.to { Addressee::Person(x) => x == to, Addressee::Unit(u) => u == self.w.person(to).unit, Addressee::All => true };
        if mine { if let Some(x) = self.wake.get_mut(to.0 as usize) { *x = true; } }
        // An order, command or signal reaching a man of an Element refines it: the men react
        // to it as men (P9: decisions are never coarsened).
        let u = self.w.person(to).unit;
        if mine && commands(&r.understood) && self.w.unit(u).fidelity != Fidelity::Entity && self.w.person(to).carrying.is_none() {
            crate::fidelity::refine(self, u, "order");
        }
        if self.eng.on { self.eng_deliver(to, &r); }
        if let Some(watch) = self.relief.as_mut() { watch.receive(to, &r); }
        self.inbox_ctrl[to.0 as usize].push(r.receipt());
        self.inbox_belief[to.0 as usize].push(r);
    }

    // ---------------------------------------------------------------- decisions

    /// Decisions and arbitration (docs/01 §4.3 steps 5–6). Every controller reads the same
    /// post-perception world: all observations are built, and all controllers stepped, before
    /// any act is applied. The proposed acts are then resolved in a fixed, documented order:
    ///
    /// 1. **Claims on another person** (a messenger taken to carry a runner message): one
    ///    claimant per messenger, the most senior billet (`Billet::rank`), ties broken by a draw
    ///    from the seeded ARBITRATION stream (P7); the others are refused.
    /// 2. **Body acts** (move, stop, posture, face, watch, aim, reload, clear stoppage, treat,
    ///    carry), in roster order. The leader of a coarse unit steers its element.
    /// 3. **Speech** (interrupt, voice, whistle, hand signal), in roster order (it numbers the
    ///    messages).
    /// 4. **Weapons** (fire, grenade, smoke), in roster order, with the effects of the rounds on
    ///    the people they hit held back until every weapon act of the step is resolved: a man hit
    ///    in this step still gets off the shot he decided on, whatever his place in the roster.
    ///
    /// Within a phase a person's acts keep the order his controller gave them.
    fn decide(&mut self) {
        let n = self.w.persons.len();
        let mut proposed = std::mem::take(&mut self.proposed);
        proposed.clear();
        for (f, p) in self.facing_prev.iter_mut().zip(&self.w.persons) { *f = p.facing; }
        self.observe_and_propose(n, &mut proposed);
        let t0 = self.tic();
        self.resolve_claims(&mut proposed);
        for phase in 2..=4u8 {
            self.defer_rounds = phase == 4;
            for k in 0..proposed.len() {
                if proposed[k].0 == u32::MAX || act_phase(&proposed[k].2) != phase { continue }
                let i = proposed[k].0 as usize;
                let u = self.w.persons[i].unit;
                // (his unit may have been refined by an earlier act of this step)
                let coarse = proposed[k].1 && self.w.unit(u).fidelity != Fidelity::Entity;
                let a = std::mem::replace(&mut proposed[k].2, Act::Stop);
                if !coarse { self.apply(p_id(i), a); continue }
                // The leader's own movement decisions steer the element (decisions are never coarsened).
                match a {
                    // An order, command or signal to his own men refines the unit first: they
                    // react to it as men (a formation change or a new task is a transient).
                    Act::Say { to, ref content, .. } if commands(content) && self.addresses_unit(to, u) => {
                        crate::fidelity::refine(self, u, "order");
                        self.apply(p_id(i), a);
                    }
                    Act::Say { .. } | Act::Interrupt => self.apply(p_id(i), a),
                    // A move after a halt refines the unit first; the leader then moves as a man.
                    Act::Move { to, .. } if crate::fidelity::starts_from_rest(self, u, Some(to)) => {
                        crate::fidelity::refine(self, u, "move from rest");
                        self.apply(p_id(i), a);
                    }
                    Act::Move { to, pace } => crate::fidelity::steer(self, u, Some(to), pace),
                    Act::Stop => crate::fidelity::steer(self, u, None, Pace::Walk),
                    _ => {}
                }
            }
        }
        self.defer_rounds = false;
        let mut deferred = std::mem::take(&mut self.deferred_rounds);
        for (shooter, from, class, outcomes, mut rng) in deferred.drain(..) { self.resolve_rounds(shooter, from, class, outcomes, &mut rng); }
        self.deferred_rounds = deferred;
        proposed.clear();
        self.proposed = proposed;
        self.toc(Stage::Apply, t0);
    }

    /// Phase 1 of `decide`: settle claims on a messenger, apply the winning runner message and
    /// refuse the others. Resolved entries are marked with person index `u32::MAX`.
    fn resolve_claims(&mut self, proposed: &mut [(u32, bool, Act)]) {
        for k in 0..proposed.len() {
            let Act::Say { channel: Channel::Runner { messenger }, .. } = proposed[k].2 else { continue };
            // Best claimant on this messenger: senior billet first, then the seeded draw.
            let key = |s: &Sim, i: u32| (s.w.persons[i as usize].billet.rank(), Rng::stream(s.w.seed, &[tag::ARBITRATION, s.w.tick, messenger.0 as u64, i as u64]).u64());
            let mut best = (k, key(self, proposed[k].0));
            for j in k + 1..proposed.len() {
                if matches!(proposed[j].2, Act::Say { channel: Channel::Runner { messenger: m }, .. } if m == messenger) {
                    let kj = key(self, proposed[j].0);
                    if kj > best.1 { best = (j, kj); }
                }
            }
            for j in k..proposed.len() {
                if !matches!(proposed[j].2, Act::Say { channel: Channel::Runner { messenger: m }, .. } if m == messenger) { continue }
                let a = std::mem::replace(&mut proposed[j].2, Act::Interrupt);
                proposed[j].1 = false;
                let who = p_id(proposed[j].0 as usize);
                if j == best.0 { self.apply(who, a); } else {
                    self.current_act = Some(a);
                    self.refuse(who, "messenger claimed by another leader");
                    self.current_act = None;
                }
                proposed[j].0 = u32::MAX; // resolved
            }
        }
    }

    /// Phase A of `decide`: build every observation from the same world state and collect the
    /// proposed acts. Nothing is applied here.
    fn observe_and_propose(&mut self, n: usize, proposed: &mut Vec<(u32, bool, Act)>) {
        // Organisation fingerprint for the BilletView cache.
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for p in &self.w.persons {
            let bits = (p.can_act() as u64) | (p.is_casualty() as u64) << 1 | (p.carrying.is_some() as u64) << 2
                | ((p.nerve.state == rb_core::person::NerveState::Broken) as u64) << 3;
            h = (h ^ bits).wrapping_mul(0x0000_0100_0000_01b3);
        }
        // Who leads each unit: it follows the heir's belief as well as the status bits above
        // (`acting_leader`), so a deputy who learns his leader is down gets a leader's view at
        // his next decision, not when someone's status next changes.
        for u in 0..self.w.units.len() {
            let l = self.acting_leader(UnitId(u as u32)).map_or(u64::MAX, |p| p.0 as u64);
            h = (h ^ l).wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.org_print = h;
        if self.billets.len() < n { self.billets.resize(n, None); }
        if let Some(b) = self.believed.as_mut() { b.update(&self.w.terrain, &self.w.persons); }
        let believed = self.believed.as_deref();
        // Phase A in parallel (docs/09 WP 1.4): each controller reads the shared world and his own
        // views and writes only himself and his billet cache; the proposals of the fixed chunks
        // of persons are concatenated in person order (`par::threads_for` the men due).
        let cap = par::threads() * par::PER_THREAD;
        let threads = par::threads_for((0..n).filter(|&i| self.sched.due(i)).take(cap).count());
        let mut controllers = std::mem::take(&mut self.controllers);
        let mut billets = std::mem::take(&mut self.billets);
        let timed = self.prof.is_some();
        let cx = Views { w: &self.w, refused: &self.refused, speaking: &self.speaking };
        let (sched, percepts, inbox_ctrl, org_print) = (&self.sched, &self.percepts, &self.inbox_ctrl, self.org_print);
        let mut slots = vec![(); threads];
        let chunks = controllers.chunks_mut(DECIDE_CHUNK).zip(billets.chunks_mut(DECIDE_CHUNK)).enumerate();
        let wall0 = timed.then(Instant::now);
        let res = par::map(&mut slots, chunks, |_, (ci, (cs, bs))| {
            let (mut acts, mut t_views, mut t_ctrl, mut decided) = (Vec::new(), 0.0, 0.0, Vec::new());
            for (j, (ctrl, bill)) in cs.iter_mut().zip(bs.iter_mut()).enumerate() {
                let i = ci * DECIDE_CHUNK + j;
                if i >= n { break }
                let w = cx.w;
                let p = &w.persons[i];
                // Members of an Element (INACTIVE) neither perceive nor decide; per-person rates.
                if !p.can_act() || !sched.due(i) { continue }
                // P9: command is not coarsened. In an Element unit the leader still decides and
                // speaks; only his body acts are replaced by the element model.
                let coarse = w.unit(p.unit).fidelity != Fidelity::Entity;
                // A member on an independent task (a runner) is detached from the element.
                let detached = p.carrying.is_some();
                let coarse = coarse && !detached;
                let t0 = timed.then(Instant::now);
                let me = cx.self_view(p.id);
                // Cached while the organisation and what he believes of it are unchanged; his
                // runners within call are looked at every time.
                let key = org_print ^ cx.belief_print(p.id).rotate_left(1);
                match bill.as_mut() {
                    Some(b) if b.0 == key => { let m = cx.messengers(p.id, &b.1); b.1.messengers = m; }
                    _ => *bill = Some((key, cx.billet_view(p_id(i)))),
                }
                let t1 = timed.then(Instant::now);
                // A man asleep, at rest or still turning out (docs/37 §10) does not act: his
                // doctrine is not stepped until he is at his post.
                let a = if !p.nerve.readiness.acting(w.t) { Vec::new() } else {
                    let billet = &bill.as_ref().unwrap().1;
                    let vv = if w.platforms.is_empty() { None } else { platform::vehicle_view(w, p.id) };
                    let obs = Observation { t: w.t, me: &me, percepts: &percepts[i], inbox: &inbox_ctrl[i], belief: &p.belief, billet, map: believed.map_or(&w.terrain, |b| b.map_for(i, &w.terrain)), seed: w.seed, wind: w.wind, vehicle: vv.as_ref() };
                    ctrl.step(&obs)
                };
                if let (Some(t0), Some(t1)) = (t0, t1) { t_views += (t1 - t0).as_secs_f64(); t_ctrl += t1.elapsed().as_secs_f64(); }
                decided.push(i as u32);
                acts.extend(a.into_iter().map(|a| (i as u32, coarse, a)));
            }
            (acts, t_views, t_ctrl, decided)
        });
        self.controllers = controllers;
        self.billets = billets;
        // Stage times: the threads' times scaled to the phase's wall time (one thread: as timed).
        let busy: f64 = res.iter().map(|r| r.1 + r.2).sum();
        let scale = match wall0 { Some(t) if threads > 1 && busy > 0.0 => t.elapsed().as_secs_f64() / busy, _ => 1.0 };
        for (acts, t_views, t_ctrl, decided) in res {
            if let Some(pf) = self.prof.as_mut() {
                let k = decided.len() as u64;
                pf.secs[Stage::Views as usize] += t_views * scale; pf.calls[Stage::Views as usize] += k;
                pf.secs[Stage::Controllers as usize] += t_ctrl * scale; pf.calls[Stage::Controllers as usize] += k;
                pf.decisions += k;
            }
            for i in decided {
                let i = i as usize;
                self.note_decision(i);
                self.inbox_ctrl[i].clear();
                self.refused[i].clear();
            }
            proposed.extend(acts);
        }
    }

    /// Only the holder's own decision can turn a pending task into a
    /// search cue. Quiet runs and verbose replays must agree.
    fn note_decision(&mut self, i: usize) {
        let o = self.controllers[i].active_order();
        if self.attention.is_some() { self.attend(i, o); }
        if o != self.last_order[i] {
            self.last_order[i] = o;
            if let Some(id) = o {
                let p = &mut self.w.persons[i];
                p.belief.expectation_on_order(id, p.pos, self.w.t);
            }
            if self.w.log.verbose {
                self.w.log.events.push(Event::ActiveOrder { t: self.w.t, who: p_id(i), order: o });
            }
        }
        if !self.w.log.verbose { return; }
        let r = self.controllers[i].reason();
        if r.is_empty() || r == self.last_reason[i] { return }
        self.last_reason[i].clear();
        self.last_reason[i].push_str(r);
        self.w.log.events.push(Event::Reason { t: self.w.t, who: p_id(i), why: r.to_string() });
    }

    pub fn self_view(&self, id: PersonId) -> SelfView { Views { w: &self.w, refused: &self.refused, speaking: &self.speaking }.self_view(id) }

    pub fn billet_view(&self, id: PersonId) -> BilletView { Views { w: &self.w, refused: &self.refused, speaking: &self.speaking }.billet_view(id) }

    // ---------------------------------------------------------------- arbitration

    fn refuse(&mut self, who: PersonId, why: &'static str) {
        if let Some(a) = self.current_act.clone() { let r = &mut self.refused[who.0 as usize]; if r.len() < 16 { r.push((a, why)); } }
        self.stats.refused += 1;
        *self.stats.refused_by.entry(why).or_default() += 1;
        if self.w.log.verbose { let act = self.current_act.as_ref().map_or("?", |a| a.kind()); self.w.log.push(Event::ActRefused { t: self.w.t, who, act, why }); }
    }

    fn free(&self, who: PersonId) -> bool { matches!(self.w.person(who).busy, Busy::Free) }

    /// Check an act against body, nerve, skill and authority (section 6.2), then start it.
    pub fn apply(&mut self, who: PersonId, act: Act) {
        if self.w.unit(self.w.person(who).unit).fidelity != Fidelity::Entity { self.loose_dirty = true; }
        self.current_act = Some(act.clone());
        self.apply_inner(who, act);
        self.current_act = None;
    }

    fn apply_inner(&mut self, who: PersonId, act: Act) {
        // A man with a horse getting off it, holding horses, getting on again (docs/22 §10).
        if !self.w.riders.is_empty() && self.horse_act(who, &act) { return }
        if !self.w.platforms.is_empty() {
            if !self.w.person(who).can_act() { return self.refuse(who, "cannot act") }
            if self.platform_act(who, &act) { return }
        }
        let t = self.w.t;
        let p = self.w.person(who);
        if !p.can_act() { return self.refuse(who, "cannot act") }
        if matches!(act, Act::Move { .. } | Act::March { .. }) && self.is_being_carried(who) {
            return self.refuse(who, "being carried");
        }
        let nerve = p.nerve.state;
        match act {
            Act::Move { to, pace } => {
                // His wounds and blood loss give the fastest gait left to him (rb-effects `body`
                // GAIT, docs/17 §7): a man who cannot walk crawls, one who cannot run walks.
                let gait = p.body.capacities.gait;
                let Some(mut pace) = foot_pace(gait, pace) else { return self.refuse(who, "immobile") };
                let to = self.w.terrain.clamp(to);
                if nerve == NerveState::Pinned && pace != Pace::Crawl {
                    // A pinned man will crawl, not get up (unless the move takes him away from the fire).
                    let away = p.belief.threat_bearing.map_or(false, |b| (to - p.pos).dot(V2::from_angle(b)) < 0.0);
                    if !away { pace = Pace::Crawl; }
                }
                if nerve == NerveState::Shaken {
                    if let Some(b) = p.belief.threat_bearing { if (to - p.pos).dot(V2::from_angle(b)) > 2.0 { return self.refuse(who, "shaken: will not advance") } }
                }
                // Along a trench (from a cut to a cut) a man moves crouched below the parapet;
                // a crawl there is a crouched walk too (no room to crawl).
                // (a man who cannot walk drags himself along its floor)
                let in_cut = self.w.terrain.excavation_at(p.pos).is_some() && self.w.terrain.excavation_at(to).is_some() && gait >= Gait::Walk;
                if in_cut && pace == Pace::Crawl { pace = Pace::Walk; }
                let need = if in_cut { Posture::Kneeling } else if pace == Pace::Crawl { Posture::Prone } else { Posture::Standing };
                let pm = self.w.person_mut(who);
                pm.move_to = Some(to); pm.pace = pace;
                if pm.posture != need { self.change_posture(who, need); }
            }
            Act::Stop => { let pm = self.w.person_mut(who); pm.move_to = None; pm.vel = V2::ZERO; }
            Act::Posture(ps) => {
                if ps == Posture::Standing && nerve == NerveState::Pinned { return self.refuse(who, "pinned: stays down") }
                if p.posture != ps { self.change_posture(who, ps); let pm = self.w.person_mut(who); if pm.pace != Pace::Crawl || ps != Posture::Prone { pm.move_to = None; } }
            }
            Act::Face(a) => {
                let a = self.traffic.pose(&self.w, &self.care, who.0 as usize, a, false);
                self.swing_onto(who, a);
                self.w.person_mut(who).facing = a;
            }
            Act::Watch(s) => { self.w.person_mut(who).watch = s; }
            Act::Aim(at) => {
                let p = self.w.person(who);
                let pt = match at { AimPoint::Area(x) => Some(x), AimPoint::Contact(k) => p.belief.contact(k).map(|c| c.pos) };
                if let Some(pt) = pt { let b = (pt - p.pos).angle(); self.swing_onto(who, b); }
                let pm = self.w.person_mut(who);
                if pm.aim.as_ref().map(|a| a.at) != Some(at) { pm.aim = Some(Aim { at, since: t }); }
            }
            Act::Fire { at, rounds } => self.fire(who, at, rounds),
            Act::Reload => {
                if !self.free(who) { return self.refuse(who, "busy") }
                let Some(ws) = &p.kit.weapon else { return self.refuse(who, "no weapon") };
                let wt = self.w.catalogue.weapon(ws.ty);
                if ws.spare == 0 || ws.loaded >= wt.capacity { return self.refuse(who, "nothing to reload") }
                let slow = 1.0 + 0.8 * p.nerve.suppression.min(2.0) / 2.0 + (1.0 - p.body.capacities.weapon_handling());
                let until = t + wt.reload_s.v() * slow * self.fouling_factor(who, wt);
                self.w.person_mut(who).busy = Busy::Reloading { until };
            }
            Act::ClearStoppage => {
                if !self.free(who) { return self.refuse(who, "busy") }
                if !p.kit.weapon.as_ref().map_or(false, |w| w.stoppage) { return self.refuse(who, "no stoppage") }
                let s = self.clear_stoppage_s(who);
                self.w.person_mut(who).busy = Busy::ClearingStoppage { until: t + s };
            }
            Act::ThrowGrenade { at } => {
                if !self.free(who) { return self.refuse(who, "busy") }
                if p.kit.grenades == 0 { return self.refuse(who, "no grenades") }
                let Some(gty) = p.kit.grenade_type else { return self.refuse(who, "no grenades") };
                let gt = self.w.catalogue.throwable(gty);
                let (throw_s, fuse_s, danger) = (gt.throw_s.v(), gt.fuse_s.v(), gt.danger_radius_m.v());
                let max = if p.posture == Posture::Prone { gt.max_range_prone_m.v() } else { gt.max_range_standing_m.v() } * p.body.capacities.weapon_handling().max(0.3);
                if at.dist(p.pos) > max { return self.refuse(who, "out of throwing range") }
                if nerve == NerveState::Broken { return self.refuse(who, "broken") }
                // No grenade where he can see a comrade within its danger radius (~10 m casualty radius,
                // docs/03 §4 grade D) of the aim point: men within 40 m of him are seen; others by belief.
                // Fragments reach the type's danger radius; a man (or comrade) closer than that to the
                // burst needs cover between himself and it (a wall or bank, checked as a sight line
                // from the burst).
                let g_at = self.w.terrain.burst_base(at); // the floor of an open cut it drops into
                let exposed = |q: &rb_core::person::Person, w: &World| q.pos.dist(at) < danger && !w.terrain.sight(at.with_z(g_at + 0.3), q.pos.with_z(w.body_base(q) + q.posture.top_m() * 0.6)).blocked;
                if exposed(p, &self.w) { return self.refuse(who, "too close to throw without cover") }
                let near_friend = self.w.persons.iter().any(|q| q.id != who && q.side == p.side && q.can_act() && q.pos.dist(p.pos) < 40.0 && exposed(q, &self.w))
                    || p.belief.friends.iter().any(|f| f.pos.dist(at) < danger * 0.8 && f.status != FriendStatus::Down);
                if near_friend { return self.refuse(who, "friend near grenade target") }
                let side = p.side;
                // Where it lands is settled by the throw, from where he is and as he is now.
                // Before 2026-12-08 the landing was drawn when the grenade burst, 5 s later, from
                // the thrower's place and posture then: a man who threw kneeling and then lay
                // down had his 27 m throw cut to the 19 m of a prone throw, bursting 8 m short
                // (cqb-team: bursts 8-15 m from defenders the aim was within 1 m of).
                let mut rng = self.rng(&[tag::BALLISTICS, 0x6F, who.0 as u64, self.w.tick]);
                let land = self.models.ballistics.land(&self.w, who, at, &mut rng);
                let pm = self.w.person_mut(who);
                pm.kit.grenades -= 1;
                pm.busy = Busy::Throwing { until: t + throw_s };
                let (from, released_at) = (self.w.person(who).pos, t + throw_s);
                let lands_at = (released_at + throw_flight_s(from.dist(land))).min(released_at + fuse_s);
                self.throws += 1;
                self.w.thrown.push(Thrown { thrower: who, ty: gty, from, land, released_at, lands_at, bursts_at: released_at + fuse_s, serial: self.throws });
                self.w.log.push(Event::Grenade { t, thrower: who, at });
                self.stats.grenades[side.0 as usize] += 1;
            }
            Act::ThrowSmoke { at } => {
                if !self.free(who) { return self.refuse(who, "busy") }
                if p.kit.smoke_grenades == 0 { return self.refuse(who, "no smoke grenades") }
                let Some(sty) = p.kit.smoke_type else { return self.refuse(who, "no smoke grenades") };
                let st = self.w.catalogue.throwable(sty);
                let ThrowableKind::Smoke(kind) = st.kind else { return self.refuse(who, "no smoke grenades") };
                let max = if p.posture == Posture::Prone { st.max_range_prone_m.v() } else { st.max_range_standing_m.v() } * p.body.capacities.weapon_handling().max(0.3);
                if at.dist(p.pos) > max { return self.refuse(who, "out of throwing range") }
                let release = t + st.throw_s.v() + st.fuse_s.v();
                let until = t + st.throw_s.v();
                let pm = self.w.person_mut(who);
                pm.kit.smoke_grenades -= 1; pm.busy = Busy::Throwing { until };
                self.smokes.push((who, at, release, kind));
            }
            Act::Say { channel, to, content } => self.say(who, channel, to, content),
            Act::Interrupt => self.interrupt(who),
            Act::Carry(patient) => self.carry(who, patient),
            Act::TakeRounds { from, n, s } => self.take_rounds(who, from, n, s),
            Act::GiveRounds { to, n, s } => self.give_rounds(who, to, n, s),
            Act::Treat(patient) => {
                if !self.free(who) { return self.refuse(who, "busy") }
                let pp = self.w.person(patient);
                if pp.pos.dist(p.pos) > 2.5 { return self.refuse(who, "patient not within reach") }
                if pp.body.dead || !pp.body.is_wounded() { return self.refuse(who, "nothing to treat") }
                let pm = self.w.person_mut(who);
                pm.busy = Busy::Treating { patient, until: t + 60.0 }; pm.move_to = None; pm.vel = V2::ZERO;
                if pm.posture == Posture::Standing { pm.posture = Posture::Kneeling; }
            }
            Act::Surrender => {
                // Weapon down, hands up, where he is: out of the fight from now on (a prisoner).
                // Kneeling with the hands raised; he no longer acts, and the enemy's senses no
                // longer take him for a fighter (rb-senses `present`).
                let pm = self.w.person_mut(who);
                pm.out_of_action = true;
                pm.move_to = None; pm.vel = V2::ZERO; pm.busy = Busy::Free; pm.aim = None;
                if pm.posture == Posture::Standing { pm.posture = Posture::Kneeling; }
                self.w.log.push(Event::Surrendered { t, who });
            }
            Act::March { to, speed } => self.march(who, to, speed),
            Act::Strike { at } => self.strike(who, at),
            Act::Board { .. } | Act::Dismount | Act::Hatch(_) | Act::Drive { .. } | Act::Traverse(_) | Act::FireMount { .. } | Act::Emplace(_) => self.refuse(who, "no vehicle"),
            Act::Horse(_) => self.refuse(who, "no horse"),
            Act::Ranks(fall_in) => { self.w.person_mut(who).nerve.out_of_ranks = !fall_in; }
            Act::Square(on) => {
                let p = self.w.person_mut(who);
                if p.nerve.in_square != on { let s = p.side.0.min(1) as usize; self.stats.line.square[s].push((self.w.t, if on { 1 } else { -1 })); }
                self.w.person_mut(who).nerve.in_square = on;
            }
            Act::Engineer(a) => self.engineer_act(who, a),
            // The sight set on the weapon in hand (docs/42 §29.4): kept until set again.
            Act::Sight(m) => { if let Some(ws) = self.w.person_mut(who).kit.weapon.as_mut() { ws.sight_m = m; } }
            Act::SwitchWeapon => {
                // Sling one weapon, take up the other (a Panzerfaust's sight raised and armed, a
                // bazooka unslung; docs/15): busy for `SWITCH_WEAPON_S`.
                if !self.free(who) { return self.refuse(who, "busy") }
                if p.kit.second.is_none() { return self.refuse(who, "no second weapon") }
                let pm = self.w.person_mut(who);
                std::mem::swap(&mut pm.kit.weapon, &mut pm.kit.second);
                pm.aim = None;
                pm.busy = Busy::ChangingPosture { until: t + SWITCH_WEAPON_S };
            }
        }
    }

    fn change_posture(&mut self, who: PersonId, to: Posture) {
        if to == Posture::Prone && self.w.person(who).posture != Posture::Prone {
            let facing = self.traffic.pose(&self.w, &self.care, who.0 as usize, self.w.person(who).facing, true);
            self.w.person_mut(who).facing = facing;
        }
        let t = self.w.t;
        let p = self.w.person_mut(who);
        // Rising takes longer under a load and tired (docs/19); going down does not.
        let dur = match (p.posture, to) { (Posture::Prone, Posture::Standing) => 1.5 * physique::agility_factor(p), (_, Posture::Prone) => 1.0, (Posture::Prone, _) => 0.7 * physique::agility_factor(p), _ => 0.7 };
        // Getting up from the prone lifts him and his load (into a rush: and sets them moving):
        // a burst of anaerobic work (docs/19).
        if p.posture == Posture::Prone && to == Posture::Standing && !p.body.dead {
            let kj = physique::rise_work_kj(p, if p.pace == Pace::Rush { base_speed(Pace::Rush) * physique::speed_factor(p, Pace::Rush) } else { 0.0 });
            physique::book_work(&mut p.physio, kj, dur);
        }
        p.posture = to;
        if matches!(p.busy, Busy::Free) { p.busy = Busy::ChangingPosture { until: t + dur }; }
    }

    fn fire(&mut self, who: PersonId, at: AimPoint, rounds: u32) {
        let t = self.w.t;
        let p = self.w.person(who);
        if !matches!(p.busy, Busy::Free) { return self.refuse(who, "busy") }
        let Some(ws) = p.kit.weapon.clone() else { return self.refuse(who, "no weapon") };
        if ws.stoppage { return self.refuse(who, "stoppage") }
        if ws.loaded == 0 { return self.refuse(who, "empty") }
        if p.body.capacities.weapon_handling() < 0.2 { return self.refuse(who, "cannot handle weapon") }
        // A man can fire from the hip or shoulder at a walk or at the double (assault fire,
        // FM 7-10, 1944: delivered while advancing; grade C), with the moving penalty on his hold
        // (rb-effects MOVING_FACTOR); not while sprinting (a rush).
        if p.moving() && p.pace == Pace::Rush { return self.refuse(who, "cannot fire on the run") }
        if p.nerve.state == NerveState::Broken { return self.refuse(who, "broken") }
        let wt = self.w.catalogue.weapon(ws.ty).clone();
        if t < p.last_shot_t + wt.min_interval_s.v() { return self.refuse(who, "rate of fire") }
        // Resolve the aim point from belief, never from truth (P3).
        let (aim2, seen, target) = match at {
            AimPoint::Area(a) => (a, false, None),
            AimPoint::Contact(k) => match p.belief.contact(k) {
                Some(c) => (c.pos, c.visible, Some(k)),
                // A vehicle he knows of (docs/14): aimed at its believed position.
                None => match p.belief.vehicle(k) { Some(v) => (v.pos, v.visible, Some(k)), None => return self.refuse(who, "unknown contact") },
            },
        };
        let ground = self.w.ground_at(aim2);
        // What the shooter sees of a visible target is its posture, and of a man in a dug position
        // only the part above the parapet (core `World::exposed_span`): he aims 0.6 of the way up
        // what he sees. Otherwise he aims at ground + 0.5 m. Along the inside of a cut (the same
        // trench, a bay seen from its junction) the parapet hides nothing: the whole body shows
        // and is aimed at, and fire at an unseen man there goes at the height of a man crouched
        // on its floor. Before, a man firing along his trench aimed at the crest of the parapet,
        // half a metre or more over the head of the man crouched in it (cqb-traverse: ~1 200
        // rounds a run along the bay with no hit).
        let eye = self.w.body_base(p) + p.posture.eye_height_m();
        let eye = p.pos.with_z(eye);
        let h = match target {
            // A vehicle: the middle of its hull.
            Some(k) if rb_core::platform::key_platform(k).is_some() => 1.2,
            Some(ContactKey(k)) if seen && (k as usize) < self.w.persons.len() => {
            let q = &self.w.persons[k as usize];
            let (b, top) = self.w.body_span(q);
            let (lo, hi) = self.w.exposed_span(q);
            let inside = lo > b + 1e-6 && !self.w.terrain.sight(eye, q.pos.with_z(b + 0.6 * (top - b))).blocked;
            let (lo, hi) = if inside { (b, top) } else { (lo, hi) };
            lo + 0.6 * (hi - lo).max(0.0) - self.w.ground_at(q.pos)
        } _ => {
            let floor = self.w.terrain.base_z(aim2, Posture::Kneeling);
            let crouched = floor + 0.6 * Posture::Kneeling.top_m();
            if floor < ground - 0.3 && !self.w.terrain.sight(eye, aim2.with_z(crouched)).blocked { crouched - ground } else { 0.5 }
        } };
        // A man sees the comrades in front of his muzzle: no shot through a friend within 40 m (alive or down).
        // Only a body ahead of the muzzle (rb-effects puts it 0.7 m in front of the eye) and inside
        // the cone the rounds can take counts: the body's half width (0.25 m, rb-effects
        // LYING_WIDTH and BODY_RADIUS_*) plus a 0.2 m margin, widening by ~30 mrad (a burst's walk
        // of a few mils per round, rb-effects BURST_STEP_*; grade D). A lying body is taken as its
        // 1.7 m axis along its facing (LYING_LENGTH), an upright one as its centre. So a gun number
        // lying beside the gun and parallel to it to feed the belt (FM 23-45, 1940: the assistant
        // gunner lies at the gunner's side; grade B) is never in its line of fire, while a man lying
        // across it is.
        {
            let dir = (aim2 - p.pos).norm();
            let side = p.side; let range = aim2.dist(p.pos);
            // (Nobody behind the muzzle is in the way: a musket's muzzle reaches past the man in
            // the rank in front, `WeaponExtra::muzzle_ahead_m`.)
            let muzzle = wt.extra.muzzle_ahead_m.map_or(0.7, |m| m.v());
            // (A body whose point lies up to BODY_REACH_M short of the muzzle still reaches past
            // it: the half width of a lying body's box, the radius of an upright one, rb-effects.
            // Before, a comrade lying across the line 0.5 m in front of the shooter, his box over
            // the muzzle, was not in the way, and the round struck him at the muzzle, "at 0 m":
            // Omaha seed 2, an assistant BAR man hit his ammunition bearer 7 times in 90 s.)
            const BODY_REACH_M: f64 = 0.3;
            let in_cone = |c: V2| { let d = c - p.pos; let along = d.dot(dir); along > muzzle - BODY_REACH_M && along < range && d.cross(dir).abs() < 0.45 + 0.03 * along.max(0.0) };
            // A body lying in front blocks only where the line of fire passes low over it: from
            // the muzzle (eye height of the shooter's posture over his base) to the aim point
            // (below), with a 0.15 m margin over the top of the
            // body (`World::body_span`, the span fire is resolved against). A man kneeling or standing fires over a
            // comrade or a casualty lying a few metres ahead of him in the open or on the same
            // trench floor; a prone gunner does not (grade D margin). Before, a body on the
            // trench floor between two men 3 m apart stopped the one from firing at the other
            // for minutes (Brécourt).
            let mz = self.w.body_base(p) + p.posture.eye_height_m();
            let az = ground + h;
            // A missile aimed by elevation (an arrow, docs/49 §3) goes on its arc, not the straight
            // line: a comrade in front blocks only where the arc passes less than the margin over his
            // top (0.15 m, as over a lying body, widening by the cone's 30 mrad: grade D). Short
            // shooting stays as flat as the line, and refused.
            let arc_el = rb_effects::missile::by_elevation(&wt).then(|| rb_effects::missile::launch_el(&wt, range, az - mz));
            let over = |along: f64, top: f64| arc_el.is_some_and(|el| mz + rb_effects::missile::height_at(&wt, el, (along - muzzle).max(0.0)) > top + 0.15 + 0.03 * along.max(0.0));
            let lying_blocks = |c: V2, top: f64| { if arc_el.is_some() { return !over((c - p.pos).dot(dir), top) } let s = ((c - p.pos).dot(dir) / range.max(0.1)).clamp(0.0, 1.0); mz + (az - mz) * s < top + 0.15 };
            let blocked = self.w.persons.iter().any(|q| {
                // A comrade who gave himself up (`out_of_action`) is still a comrade in front of the
                // muzzle, kneeling with his hands up: he blocks as an upright man. (Before, he was
                // skipped, and a German fired at the enemy beyond him every 3 s, hitting him 26
                // times: Brécourt 938cc52 seed 1, 14:27-15:44.)
                if q.id == who || q.side != side { return false }
                if (q.pos - p.pos).len2() > 1600.0 { return false }
                if q.posture == Posture::Prone || (q.is_casualty() && !q.out_of_action) {
                    let ax = V2::from_angle(q.facing) * 0.85;
                    let top = self.w.body_span(q).1;
                    (0..=4).any(|i| { let c = q.pos + ax * (i as f64 / 2.0 - 1.0); in_cone(c) && lying_blocks(c, top) })
                } else { in_cone(q.pos) && !over((q.pos - p.pos).dot(dir), self.w.body_span(q).1) }
            });
            // Farther out he goes by where he believes his comrades are (friend marks), with a wider margin.
            let believed = p.belief.friends.iter().any(|f| {
                let d = f.pos - p.pos;
                let along = d.dot(dir);
                along > 40.0 && along < range + 10.0 && d.cross(dir).abs() < 1.5 + 0.01 * along && f.status != FriendStatus::Down
                    && !over(along, self.w.ground_at(f.pos) + Posture::Standing.top_m())
            });
            if blocked || believed { return self.refuse(who, "friend in line of fire") }
        }
        let aim_time = match &p.aim { Some(a) if a.at == at => (t - a.since).max(0.0), _ => 0.0 } * if p.moving() { 0.0 } else { 1.0 };
        let rounds = if wt.automatic { rounds.clamp(1, ws.loaded) } else { 1 };
        let (swing_rad, swing_age_s) = self.swing_onto(who, (aim2 - p.pos).angle());
        // A flintlock's misfire: the lock fails, nothing leaves the muzzle (`WeaponExtra::misfire`).
        if self.misfired(who, &wt) { return }
        let req = ShotRequest { shooter: who, aim: aim2.with_z(ground + h), aim_time_s: aim_time, rounds, aimed_at_contact: seen, swing_rad, swing_age_s };
        let mut rng = self.rng(&[tag::BALLISTICS, self.w.tick, who.0 as u64]);
        let t0 = self.tic();
        // Blank ammunition (World::blank_fire): the shot is fired, heard and counted, but no round flies.
        let mut outcomes = if self.w.blank_fire { Vec::new() } else { self.models.ballistics.fire(&self.w, &req, &mut rng) };
        self.toc(Stage::Ballistics, t0);
        // A warhead (an anti-tank rocket, docs/14) bursts where its round ends.
        if !self.w.catalogue.rounds.is_empty() {
            if let Some(rt) = self.w.catalogue.round_of_weapon(ws.ty).map(|r| self.w.catalogue.round(r).clone()) {
                if let Some(frag) = rt.frag {
                    let mut extra = vec![];
                    for o in &outcomes { if let Some(end) = o.end { extra.extend(self.he_burst(who, end, &rt, &frag, None, &mut rng)); } }
                    outcomes.extend(extra);
                }
            }
        }
        // Burst duration delays the next trigger pull.
        let burst_s = if wt.automatic && wt.cyclic_rpm.v() > 0.0 { rounds as f64 * 60.0 / wt.cyclic_rpm.v() } else { 0.0 };
        let stop_p = self.barrel_fire(who, &wt, rounds, wt.stoppage_per_round.v());
        let jam = !wt.extra.misfire && (0..rounds).any(|_| rng.chance(stop_p));
        let p = self.w.person(who);
        let pos = p.pos; let side = p.side;
        {
            let pm = self.w.person_mut(who);
            let w = pm.kit.weapon.as_mut().unwrap();
            w.loaded -= rounds; if jam { w.stoppage = true; }
            pm.last_shot_t = t + burst_s;
            // The rounds' mass leaves the load: first from what his crew mates carry for him
            // (`Load::mates_ammo_kg`, belts handed up), then from his own.
            let kg = rounds as f64 * wt.cartridge_kg.v();
            let mates = kg.min(pm.kit.load.mates_ammo_kg);
            pm.kit.load.mates_ammo_kg -= mates;
            pm.kit.carried_kg -= kg - mates;
            if mates > 0.0 { self.draw_crew_ammo(who, mates); }
            let pm = self.w.person_mut(who);
            pm.nerve.last_fire_t = t;
            if let Some(a) = &mut pm.aim { if !wt.automatic { a.since = t - 0.3; } } // recover from recoil, keep sight picture
        }
        self.w.noise.recent.push(Sound { pos, db_1m: wt.report_db.v(), t, source: Some(who), kind: SoundKind::Shot });
        self.stimuli.push(Stimulus::Shot { shooter: who, from: pos, class: wt.class, db_1m: wt.report_db.v() });
        self.after_discharge(who, &wt, pos, aim2);
        self.w.log.push(Event::Shot { t, shooter: who, rounds, from: pos, aim: aim2 });
        self.stats.on_shot(side, wt.class, rounds, pos, aim2, ws.sight_m, &self.w, t);
        // The suppression law (docs/50): one event per trigger pull, at once (nothing in this
        // phase reads it; the nerve step does).
        if rb_core::person::supp_law() { self.supp_pass(who, pos, &wt, &outcomes); }
        if self.defer_rounds { self.deferred_rounds.push((who, pos, wt.class, outcomes, rng)); } else { self.resolve_rounds(who, pos, wt.class, outcomes, &mut rng); }
    }

    /// The weapon of `who` is brought onto bearing `b` now (a turn, an aim, a shot): returns the
    /// swing it took, rad, and the seconds since it ended (rb-effects SWING_ERR_FRAC). His weapon
    /// pointed where he faced at the start of this step, or on the line of his last swing if that
    /// is where he still faces. A change of line within SWING_SAME_RAD is a fine correction, not
    /// a swing; what is left of an earlier swing (settling as the hold, AIM_TIME_TAU) adds to a
    /// new one.
    fn swing_onto(&mut self, who: PersonId, b: f64) -> (f64, f64) {
        /// Half a field of view of fine correction: no swing (grade D).
        const SWING_SAME_RAD: f64 = 0.05;
        let i = who.0 as usize;
        let t = self.w.t;
        let from = if self.facing_prev[i].is_nan() { self.w.persons[i].facing } else { self.facing_prev[i] };
        let (a0, s0) = self.swing[i];
        let d = rb_core::geom::angle_diff(b, from).abs();
        if d <= SWING_SAME_RAD { return (a0, t - s0) }
        let rest = a0 * (-(t - s0).max(0.0) / rb_effects::params::AIM_TIME_TAU.v()).exp();
        self.swing[i] = (d + rest, t);
        self.facing_prev[i] = b;
        (d + rest, 0.0)
    }

    fn resolve_rounds(&mut self, shooter: PersonId, from: V2, class: WeaponClass, outcomes: Vec<RoundOutcome>, rng: &mut Rng) {
        let t = self.w.t;
        let side = self.w.person(shooter).side;
        // Statistics count a man hit once per detonation (fragments), and not at all once he is already
        // a casualty: the field measures (rounds per hit, Hitchman) count men struck, not wounds on bodies.
        let mut counted: Vec<PersonId> = Vec::new();
        for o in outcomes {
            if let Some(ps) = o.platform { self.platform_strike(ps, rng); }
            if let Some(h) = o.horse { self.horse_hit(h, rng); }
            for (victim, miss, supersonic) in o.near {
                // (rounds are searched farther with the suppression law on, `supp_pass`; the
                // near-miss weights still see only the old radius)
                if miss >= rb_effects::params::NEAR_MISS_RADIUS.v() { continue }
                if self.w.log.verbose { self.w.log.push(Event::NearMiss { t, shooter, victim, miss_m: miss }); }
                self.stimuli.push(Stimulus::NearMiss { shooter, victim, miss_m: miss, supersonic, from });
                self.stats.near_misses[side.0 as usize] += 1;
            }
            if let Some(hit) = o.hit {
                self.loose_dirty = true;
                let victim_side = self.w.person(hit.victim).side;
                self.w.log.push(Event::Hit { t, shooter, victim: hit.victim, region: hit.region, energy_j: hit.energy_j, range_m: hit.range_m });
                let already_down = self.w.person(hit.victim).is_casualty() || !self.w.person(hit.victim).can_act();
                let dup = class == WeaponClass::Grenade && counted.contains(&hit.victim);
                if already_down { self.stats.hits_on_casualties += 1 } else if !dup { self.stats.on_hit(side, victim_side, class, hit.range_m); counted.push(hit.victim); }
                self.stimuli.push(Stimulus::Hit { shooter, victim: hit.victim, region: hit.region });
                self.models.body.apply_hit(&mut self.w, &hit, rng);
            }
        }
    }

    fn say(&mut self, who: PersonId, channel: Channel, to: Addressee, content: Content) {
        let t = self.w.t;
        let id = MsgId(self.w.next_msg);
        let sequence = self.sent[who.0 as usize];
        let p = self.w.person(who);
        // One utterance at a time (voice, whistle, briefing a runner): no new one starts, shout
        // or not, until the current one is finished or broken off (`Act::Interrupt`). A hand
        // signal is not an utterance, but a man briefing or being briefed has no hand free.
        let utterance = !matches!(channel, Channel::HandSignal);
        if utterance && self.speaking[who.0 as usize].is_some_and(|s| s.1 > t + 1e-9) { return self.refuse(who, "already speaking") }
        if matches!(p.busy, Busy::Speaking { .. }) { return self.refuse(who, "busy") }
        if matches!(p.busy, Busy::Treating { .. }) && !matches!(channel, Channel::Voice { shout: true }) { return self.refuse(who, "busy") }
        if p.body.consciousness == Consciousness::Impaired && matches!(content, Content::Order(_)) { return self.refuse(who, "too impaired to give orders") }
        let words = content.words() as f64;
        let is_command = matches!(content, Content::Command(_));
        let (p_side, p_pos, p_billet, p_unit) = (p.side, p.pos, p.billet, p.unit);
        let arms = p.body.capacities.arm_left.max(p.body.capacities.arm_right);
        match channel {
            Channel::Runner { messenger } => {
                let m = self.w.person(messenger);
                if !m.billet.traits().messenger || m.unit != p_unit { return self.refuse(who, "not my messenger") }
                // Within call first: only a runner by him is seen able or busy (P3).
                if m.pos.dist(p_pos) > MESSENGER_CALL_M { return self.refuse(who, "messenger not within call") }
                if !m.can_act() || m.carrying.is_some() { return self.refuse(who, "messenger unavailable") }
                // To a unit: to the man the sender believes leads it (the runner hands it to
                // whoever leads there if that man is down when he arrives: `runners`).
                let target = match to { Addressee::Person(x) => Some(x), Addressee::Unit(u) => p.belief.leader_of(u, &self.w.unit(u).members, who), Addressee::All => None };
                let Some(target) = target else { return self.refuse(who, "no addressee") };
                // Briefing the runner takes time: verbal order at ~2.5 words/s.
                let dur = words / 2.5;
                let (order, re) = (content.order_id(), content.answers());
                let msg = Message { id, sequence, sender: who, sender_side: p_side, channel, to, content, emitted_at: t, origin: p_pos, duration_s: dur };
                self.w.log.push(Event::MsgSent { t, id, sender: who, channel, summary: format!("runner to {:?}", to), to, order, re, dur_s: dur });
                self.w.person_mut(who).busy = Busy::Speaking { until: t + dur };
                let mm = self.w.person_mut(messenger);
                mm.carrying = Some((msg, target)); mm.busy = Busy::Speaking { until: t + dur };
                self.speaking[who.0 as usize] = Some((id, t + dur, channel));
                self.stats.msgs_sent += 1;
            }
            Channel::Whistle => {
                if !p_billet.is_leader() { return self.refuse(who, "no whistle") }
                let dur = match content { Content::Code(c) => 0.5 * c as f64, _ => return self.refuse(who, "whistle carries codes only") };
                let msg = Message { id, sequence, sender: who, sender_side: p_side, channel, to, content, emitted_at: t, origin: p_pos, duration_s: dur };
                self.models.comms.emit(&self.w, msg);
                self.speaking[who.0 as usize] = Some((id, t + dur, channel));
                self.stats.msgs_sent += 1;
            }
            Channel::Voice { shout } => {
                let dur = words / if shout { 2.0 } else { 2.5 };
                let msg = Message { id, sequence, sender: who, sender_side: p_side, channel, to, content, emitted_at: t, origin: p_pos, duration_s: dur };
                self.models.comms.emit(&self.w, msg);
                // A drill command shouted ("Enemy front!", "Get down!") takes the voice, not the
                // hands or the eyes: he aims and fires while he shouts it. Talking (an order, a
                // report) keeps him busy. Before 2026-12-08 the "Enemy!" a man shouted when he
                // saw the enemy close made him busy and the kernel refused his first shot, so
                // whoever saw first lost ~1 s to the shout (cqb duels, traverse). Grade D: the
                // immediate action on close contact is to return the fire at once (FM 21-75,
                // 1944; wording not checked) and shouting while firing is common practice.
                let drill_shout = shout && is_command;
                let pm = self.w.person_mut(who);
                if matches!(pm.busy, Busy::Free) && !drill_shout { pm.busy = Busy::Speaking { until: t + dur }; }
                self.speaking[who.0 as usize] = Some((id, t + dur, channel));
                self.stats.msgs_sent += 1;
            }
            Channel::HandSignal => {
                if arms < 0.3 { return self.refuse(who, "cannot signal") }
                let msg = Message { id, sequence, sender: who, sender_side: p_side, channel, to, content, emitted_at: t, origin: p_pos, duration_s: 1.5 };
                self.models.comms.emit(&self.w, msg);
                self.stats.msgs_sent += 1;
            }
            // Radio, the telephone or the hull of a vehicle, target indication (docs/15): the
            // means are checked here, reception in rb-comms.
            Channel::Radio { net } => {
                let aboard = self.w.aboard_of(who).is_some();
                let has = self.w.person(who).kit.radio == Some(net) || (aboard && net == rb_core::c2::Net::Tank);
                if !has { return self.refuse(who, "no set on that net") }
                let dur = rb_comms::expected_duration(&content, channel);
                let msg = Message { id, sequence, sender: who, sender_side: p_side, channel, to, content, emitted_at: t, origin: p_pos, duration_s: dur };
                self.models.comms.emit(&self.w, msg);
                let pm = self.w.person_mut(who);
                if matches!(pm.busy, Busy::Free) { pm.busy = Busy::Speaking { until: t + dur }; }
                self.speaking[who.0 as usize] = Some((id, t + dur, channel));
                self.stats.msgs_sent += 1;
            }
            Channel::Vehicle { platform, phone } => {
                if self.w.aboard_of(who).is_some() { return self.refuse(who, "aboard") }
                let Some(pl) = self.w.platforms.get(platform.0 as usize) else { return self.refuse(who, "no such vehicle") };
                if pl.side != p_side || pl.destroyed { return self.refuse(who, "not a friendly vehicle") }
                let reach = 0.5 * self.w.platform_type(platform).hull.length_m + 2.0;
                if pl.pos.dist(p_pos) > reach { return self.refuse(who, "not at the vehicle") }
                if phone && !self.w.phones.contains(&platform) { return self.refuse(who, "no telephone on it") }
                let dur = rb_comms::expected_duration(&content, channel);
                let msg = Message { id, sequence, sender: who, sender_side: p_side, channel, to, content, emitted_at: t, origin: p_pos, duration_s: dur };
                self.models.comms.emit(&self.w, msg);
                let pm = self.w.person_mut(who);
                if matches!(pm.busy, Busy::Free) { pm.busy = Busy::Speaking { until: t + dur }; }
                // On the hull he stands up on the deck to bang on the turret and shout.
                if !phone { pm.posture = Posture::Standing; pm.move_to = None; }
                self.speaking[who.0 as usize] = Some((id, t + dur, channel));
                self.stats.msgs_sent += 1;
            }
            // A signal flare (docs/16 §2.3): leaders carry the signal pistol; seen by all who look.
            Channel::Flare => {
                if !p_billet.is_leader() { return self.refuse(who, "no signal pistol") }
                if !matches!(content, Content::Code(_)) { return self.refuse(who, "a flare carries codes only") }
                let dur = rb_comms::expected_duration(&content, channel);
                let msg = Message { id, sequence, sender: who, sender_side: p_side, channel, to: Addressee::All, content, emitted_at: t, origin: p_pos, duration_s: dur };
                self.models.comms.emit(&self.w, msg);
                self.speaking[who.0 as usize] = Some((id, t + dur, channel));
                self.stats.msgs_sent += 1;
            }
            Channel::Indicate => {
                let dur = rb_comms::expected_duration(&content, channel);
                let msg = Message { id, sequence, sender: who, sender_side: p_side, channel, to, content, emitted_at: t, origin: p_pos, duration_s: dur };
                self.models.comms.emit(&self.w, msg);
                self.stats.msgs_sent += 1;
            }
        }
        // Every refusal above returns before consuming either counter.
        self.w.next_msg += 1;
        self.sent[who.0 as usize] += 1;
    }

    /// Break off the utterance in progress: comms resolves the part said so far for every
    /// listener (`MsgInterrupted` and the receptions are logged). A runner's briefing cannot be
    /// broken off (the runner is already committed).
    fn interrupt(&mut self, who: PersonId) {
        let t = self.w.t;
        let i = who.0 as usize;
        let Some((id, _, ch)) = self.speaking[i].filter(|s| s.1 > t + 1e-9) else { return self.refuse(who, "not speaking") };
        if matches!(ch, Channel::Runner { .. }) { return self.refuse(who, "cannot break off a runner's briefing") }
        self.speaking[i] = None;
        if matches!(self.w.person(who).busy, Busy::Speaking { .. }) { self.w.person_mut(who).busy = Busy::Free; }
        if let Some(ds) = self.models.comms.interrupt(&mut self.w, id) {
            for d in ds { self.deliver(d.receiver, d.received); }
        }
    }

    // ---------------------------------------------------------------- continuous processes

    fn finish_busy(&mut self) {
        let t = self.w.t;
        for &i in &self.loose {
            let p = &mut self.w.persons[i as usize];
            let done = match p.busy { Busy::Free => false, Busy::Reloading { until } | Busy::ClearingStoppage { until } | Busy::Speaking { until } | Busy::Throwing { until } | Busy::ChangingPosture { until } | Busy::Treating { until, .. } => t >= until };
            if !p.body.can_act() { p.busy = Busy::Free; p.move_to = None; p.vel = V2::ZERO; continue }
            if !done { continue }
            if let Busy::Reloading { .. } = p.busy {
                if let Some(ws) = &mut p.kit.weapon {
                    let cap = self.w.catalogue.weapon(ws.ty).capacity;
                    let n = (cap - ws.loaded).min(ws.spare);
                    // Clip-fed and stripper-fed rifles reload whole clips; the leftover in the weapon is kept (simplification).
                    ws.loaded += n; ws.spare -= n;
                }
            }
            if let Busy::ClearingStoppage { .. } = p.busy { if let Some(ws) = &mut p.kit.weapon { ws.stoppage = false; } }
            p.busy = Busy::Free;
        }
    }

    fn movement(&mut self, dt: f64) {
        let mut litter = self.litter_motion();
        let loose = std::mem::take(&mut self.loose);
        // Vehicles and towed guns: obstacles to men on foot (`hulls`, docs/18 §9).
        let hulls = if self.w.platforms.is_empty() { Vec::new() } else { hulls::obstacles(&self.w) };
        // Body space (docs/29 §9.2): the grid of the men who occupy ground.
        let body_on = rb_senses::params::BODY_SPACE.v() >= 0.5;
        let foot_traffic = self.traffic.enabled();
        if body_on { self.body_space_begin(); }
        for &i in &loose {
            let i = i as usize;
            let p = &self.w.persons[i];
            if self.w.units[p.unit.0 as usize].fidelity != Fidelity::Entity && p.carrying.is_none() { continue }
            // Capacity can change between decisions. Never take a step using
            // the old gait, including the tick in which a crawl must begin.
            if p.move_to.is_some() && p.body.capacities.gait != Gait::Run
                && (self.w.riders.is_empty() || self.w.mounted(p.id).is_none())
            {
                match foot_pace(p.body.capacities.gait, p.pace) {
                    None => self.w.persons[i].move_to = None,
                    Some(pace) => {
                        let p = &mut self.w.persons[i];
                        p.pace = pace;
                        if pace == Pace::Crawl && p.posture != Posture::Prone {
                            let id = p.id;
                            self.change_posture(id, Posture::Prone);
                            self.w.persons[i].vel = V2::ZERO;
                            self.book_energy(i, 0., 0., dt);
                            continue
                        }
                    }
                }
            }
            let p = &self.w.persons[i];
            let can_move = p.body.can_act() && p.body.capacities.can_move() && !matches!(p.busy, Busy::ChangingPosture { .. } | Busy::Treating { .. } | Busy::Throwing { .. })
                && (self.w.riders.is_empty() || !self.trapped(i));
            let handle = litter.as_ref().and_then(|m| m.ids.iter().position(|&id| id == i));
            let held = handle.is_some() && !litter.as_ref().unwrap().ready;
            let Some(dest) = p.move_to.filter(|_| can_move && !held) else {
                let shift = if foot_traffic && p.posture==Posture::Prone && matches!(p.busy,Busy::ChangingPosture { .. }) {
                    self.traffic.settle(&self.w, &self.care, &hulls, i)
                } else { V2::ZERO };
                let p = &mut self.w.persons[i];
                p.rush_s = (p.rush_s - dt * 0.5).max(0.0);
                if shift == V2::ZERO {
                    p.vel = V2::ZERO;
                    self.book_energy(i, 0.0, 0.0, dt);
                } else {
                    p.pos = p.pos + shift;
                    p.vel = shift * (1.0/dt);
                    let v = p.vel.len();
                    self.book_energy_gait(i, v, 0.0, true, dt);
                }
                continue
            };
            let d = dest - p.pos;
            let dist = d.len();
            if dist < 0.3 { let p = &mut self.w.persons[i]; p.move_to = None; p.vel = V2::ZERO; self.book_energy(i, 0.0, 0.0, dt); continue }
            // Walls that block (WP 3.2): steer for the next waypoint round or over them.
            let walls_on = self.walls_block();
            let mut goal = dest;
            let dir = if walls_on {
                let pos = p.pos;
                let Some(aim) = self.wall_waypoint(i, pos, dest) else {
                    // stopped short at a wall: he stays, his destination kept
                    self.w.persons[i].vel = V2::ZERO;
                    self.book_energy(i, 0.0, 0.0, dt);
                    continue
                };
                goal = aim;
                let aim = aim - pos;
                let l = aim.len();
                if l > 1e-9 { aim * (1.0 / l) } else { d * (1.0 / dist) }
            } else { d * (1.0 / dist) };
            // Round a vehicle or gun in his way, along its side when touching it (`hulls`).
            let dir = if hulls.is_empty() { dir } else {
                match self.hull_step(&hulls, i, goal, goal == dest, base_speed(self.w.persons[i].pace) * dt) {
                    None => dir,
                    Some(hulls::HullStep::Go(h)) => h,
                    Some(hulls::HullStep::Hold) => { self.w.persons[i].vel = V2::ZERO; self.book_energy(i, 0.0, 0.0, dt); continue }
                    Some(hulls::HullStep::Arrived) => { let p = &mut self.w.persons[i]; p.move_to = None; p.vel = V2::ZERO; self.book_energy(i, 0.0, 0.0, dt); continue }
                }
            };
            let p = &self.w.persons[i];
            let slope = self.w.terrain.slope(p.pos, dir);
            // Vegetation: the cell's going (rb-core terrain `Going`, the law of before where none is given).
            let veg = self.w.terrain.foot_going(p.pos) * weather::foot_f(&self.w.weather);
            let slope_f = physique::slope_factor(slope);
            // In the saddle: the horse's gait, wind and refusals (docs/22, kernel `cavalry`).
            if !self.w.riders.is_empty() && self.w.mounted(PersonId(i as u32)).is_some() {
                let v = self.horse_speed(i, dest, dir, dist, slope_f, dt);
                let p = &mut self.w.persons[i];
                p.vel = dir * v;
                p.pos = p.pos + p.vel * dt;
                if v > 0.05 { p.facing = dir.angle(); }
                self.book_energy(i, 0.0, 0.0, dt);
                continue;
            }
            let mut pace = p.pace;
            // Rushes are bounded by breath and doctrine: after ~5 s of rushing, a man slows unless rested.
            if pace == Pace::Rush && p.rush_s > 6.0 + 4.0 * (1.0 - p.physio.fatigue) { pace = Pace::Quick; }
            // Load against body mass, fatigue (W' used) and spent endurance (docs/19).
            let phys_f = physique::speed_factor(p, pace);
            let mob = p.body.capacities.mobility;
            // Crouched (kneeling posture on the move: along a trench) a man goes at CROUCH_SPEED_F of
            // his upright pace.
            let crouch = if p.posture == Posture::Kneeling && pace != Pace::Crawl { CROUCH_SPEED_F } else { 1.0 };
            let mut v = (base_speed(pace) * slope_f * veg * phys_f * mob * crouch).min(dist / dt);
            // An obstacle belt (wire) where he is or steps to holds him to its pass speed.
            // (with field engineering, docs/20: caught in wire, cutting, clearing a lane)
            if self.eng.on { v = self.eng_cap(i, p.pos, dir, v, dt); }
            else if !self.w.terrain.obstacles.is_empty() {
                let t = &self.w.terrain;
                if let Some(cap) = t.obstacle_speed(p.pos).or_else(|| t.obstacle_speed(p.pos + dir * (v * dt))) { v = v.min(cap); }
            }
            // On a wall's footprint: no faster than climbing it allows (slower under a load or
            // tired, docs/19); never onto one he cannot climb.
            if walls_on { if let Some(cap) = walls::wall_cap(&self.w.terrain, p.pos, p.pos + dir * (v * dt), dir) { v = v.min(cap / physique::agility_factor(p)); } }
            // Marching in step (`Act::March`): no faster than the cadence.
            if let Some(cap) = self.cadence_cap(i, dest) { v = v.min(cap); }
            let face = dir.angle();
            // Not into another man's ground (body space, docs/29 §9.2).
            let (dir, v) = if body_on { self.body_step(i, dir, v, dt) } else { (dir, v) };
            if let Some(handle) = handle {
                litter.as_mut().unwrap().proposals[handle] = Some((dir, v, slope));
                continue;
            }
            let (step, v, face, blocked) = if foot_traffic {
                self.traffic.step(&self.w, &self.care, &hulls, i, dir, v, dest, dist)
            } else { (dir, v, face, false) };
            if blocked {
                // The spot did not become free. Return the failed move to
                // its owner instead of completing a task at a distance.
                let id = self.w.persons[i].id;
                self.w.persons[i].move_to = None;
                self.current_act = Some(Act::Move { to: dest, pace });
                self.refuse(id, "move obstructed");
                self.current_act = None;
                if let Some(wake) = self.wake.get_mut(i) { *wake = true; }
            }
            let slope = if step == dir { slope } else { self.w.terrain.slope(self.w.persons[i].pos, step) };
            let dir = step;
            let p = &mut self.w.persons[i];
            p.vel = dir * v;
            p.pos = p.pos + p.vel * dt;
            p.facing = face;
            if pace == Pace::Rush && v > 0.0 { p.rush_s += dt } else { p.rush_s = (p.rush_s - dt * 0.5).max(0.0) }
            self.book_energy_gait(i, v, slope * 100.0, pace == Pace::Crawl, dt);
        }
        if let Some(motion) = litter { self.translate_litter(motion, dt); }
        self.loose = loose;
    }

    /// Energy, fatigue and endurance of a man going at `v` (0: at rest) for `dt`
    /// (`physique::book`: metabolic rate against his critical power and VO2max; docs/19).
    fn book_energy(&mut self, i: usize, v: f64, grade_pct: f64, dt: f64) { self.book_energy_gait(i, v, grade_pct, false, dt) }
    fn book_energy_gait(&mut self, i: usize, v: f64, grade_pct: f64, crawling: bool, dt: f64) {
        let p = &mut self.w.persons[i];
        if p.body.dead { return }
        let watts = physique::metabolic_w(p, v, grade_pct, crawling);
        physique::book(&mut p.physio, watts, dt);
    }

    /// `kg` of a gunner's rounds fired from what his crew mates carry for him: taken from his
    /// mates in his unit in proportion to what each still carries.
    fn draw_crew_ammo(&mut self, gunner: PersonId, kg: f64) {
        let g = self.w.person(gunner);
        let (gb, u) = (g.billet, g.unit);
        let mates: Vec<PersonId> = self.w.unit(u).members.iter().copied().filter(|&m| { let p = self.w.person(m); p.billet.traits().assistant_to == Some(gb) && p.kit.load.crew_ammo_kg > 0.0 }).collect();
        let total: f64 = mates.iter().map(|&m| self.w.person(m).kit.load.crew_ammo_kg).sum();
        if total <= 0.0 { return }
        let f = (kg / total).min(1.0);
        for m in mates {
            let p = self.w.person_mut(m);
            let d = p.kit.load.crew_ammo_kg * f;
            p.kit.load.crew_ammo_kg -= d; p.kit.carried_kg -= d;
        }
    }

    fn runners(&mut self) {
        let t = self.w.t;
        self.refresh_loose();
        for k in 0..self.loose.len() {
            let i = self.loose[k] as usize;
            let Some((msg, target)) = self.w.persons[i].carrying.clone() else { continue };
            if !self.w.persons[i].can_act() {
                // Message dies with the runner (a written message could be found; not in M1).
                self.w.persons[i].carrying = None;
                self.w.log.push(Event::MsgLost { t, id: msg.id, receiver: Some(target), why: "runner down" });
                self.stats.msgs_lost += 1;
                continue;
            }
            let mut target = target;
            if !self.w.person(target).can_act() || self.w.person(target).is_casualty() {
                // Hand to whoever now leads the addressee's unit.
                match self.w.unit_leader(self.w.person(target).unit) { Some(n) => { target = n; self.w.persons[i].carrying.as_mut().unwrap().1 = n; } None => { self.w.persons[i].carrying = None; continue } }
            }
            if self.w.persons[i].pos.dist(self.w.person(target).pos) <= 3.0 && matches!(self.w.persons[i].busy, Busy::Free) {
                // Verbal relay of a long order may lose detail (grade D: ~10% for a full order).
                let mut r = self.rng(&[tag::COMMS, msg.sender.0 as u64, msg.sequence, target.0 as u64, 0xBEEF]);
                let partial = matches!(msg.content, Content::Order(_)) && r.chance(0.1);
                let quality = if partial { Reception::Partial } else { Reception::Clear };
                let rec = Received { msg: msg.clone(), at: t, quality, understood: msg.content.clone() };
                self.w.log.push(Event::MsgReceived { t, id: msg.id, receiver: target, quality, addressed: true, reply: rec.understood.reply() });
                self.w.persons[i].carrying = None;
                self.w.persons[i].busy = Busy::Speaking { until: t + msg.duration_s * 0.5 };
                self.deliver(target, rec);
            }
        }
    }

    fn detonations(&mut self) {
        let t = self.w.t;
        if self.w.thrown.is_empty() { return }
        let due: Vec<Thrown> = { let (d, k): (Vec<_>, Vec<_>) = std::mem::take(&mut self.w.thrown).into_iter().partition(|g| g.bursts_at <= t); self.w.thrown = k; d };
        for g in due {
            let mut rng = self.rng(&[tag::BALLISTICS, 0x6E, g.thrower.0 as u64, (g.bursts_at * 10.0) as u64]);
            let t0 = self.tic();
            let burst = g.land;
            let mut outcomes = self.models.ballistics.burst(&self.w, g.thrower, burst, &mut rng);
            if self.w.blank_fire { outcomes.clear(); } // practice grenade: the bang, no fragments
            self.toc(Stage::Ballistics, t0);
            let db_1m = self.w.catalogue.throwable(g.ty).burst_db.v();
            self.w.noise.recent.push(Sound { pos: burst, db_1m, t, source: Some(g.thrower), kind: SoundKind::Explosion });
            self.stimuli.push(Stimulus::Blast { at: burst, db_1m });
            if rb_core::person::supp_law() { self.supp_burst(g.thrower, burst, 0.0); }
            self.w.log.push(Event::Detonation { t, at: burst });
            self.resolve_rounds(g.thrower, burst, WeaponClass::Grenade, outcomes, &mut rng);
        }
    }

    /// Area fire to a timetable (rb-core `AreaFire`): the rounds of each fire landing in this
    /// tick, a Poisson number at its rate, each at a point of its line with the dispersion of the
    /// guns; each bursts at once (its fragments with the munition's data, rb-effects
    /// `detonate_with`), is heard, and cuts a gap in a wire belt it falls in.
    fn area_fire(&mut self) {
        let (t, dt, tick) = (self.w.t, self.w.dt, self.w.tick);
        for k in 0..self.w.fires.len() {
            let f = &self.w.fires[k];
            if t < f.start || t >= f.end { continue }
            let mut rng = self.rng(&[tag::BALLISTICS, 0xA4EA, k as u64, tick]);
            let lambda = f.rounds_per_min / 60.0 * dt;
            let (mut n, mut acc, l) = (0u32, 1.0, (-lambda).exp());
            loop { acc *= rng.f64(); if acc <= l || n >= 20 { break } n += 1; }
            for _ in 0..n {
                let f = &self.w.fires[k];
                let along = (f.b - f.a).norm();
                let across = if along.len2() > 0.0 { along.perp() } else { V2::new(0.0, 1.0) };
                let at = self.w.terrain.clamp(f.a.lerp(f.b, rng.f64()) + along * rng.gauss(0.0, f.sd_along_m) + across * rng.gauss(0.0, f.sd_across_m));
                let (by, frag, db_1m, gap) = (f.by, f.munition.frag, f.munition.burst_db.v(), f.munition.wire_gap_m.v());
                let t0 = self.tic();
                let outcomes = if self.w.blank_fire { vec![] } else { self.models.ballistics.shell(&self.w, by, at, &frag, &mut rng) };
                self.toc(Stage::Ballistics, t0);
                self.w.noise.recent.push(Sound { pos: at, db_1m, t, source: Some(by), kind: SoundKind::Explosion });
                self.stimuli.push(Stimulus::Blast { at, db_1m });
                if rb_core::person::supp_law() { let fk = self.w.fires[k].munition.filler_kg; self.supp_burst(by, at, fk); }
                self.w.log.push(Event::Detonation { t, at });
                if gap > 0.0 { let name = self.w.fires[k].munition.name; self.shell_cut(at, gap, name, &mut rng); }
                // A smoke round releases its filling where it lands (rb-effects `smoke`).
                if let Some(sm) = self.w.fires[k].munition.smoke {
                    if !self.w.blank_fire { self.models.obscurants.shell(&mut self.w, by, at, sm.kind, sm.grenades.v(), &mut rng); }
                }
                // Walls near the burst take its blast (structures, docs/14 §12; only with `walls_damage`).
                let filler = self.w.fires[k].munition.filler_kg;
                if self.w.terrain.rules.walls_damage && filler > 0.0 && !self.w.blank_fire {
                    let z = self.w.terrain.ground(at) + frag.burst_height_m.v();
                    let d = rb_effects::structures::blast(&mut self.w.terrain, at.with_z(z), filler);
                    self.walls_damaged(d);
                }
                let side = self.w.person(by).side.0 as usize;
                self.stats.area_rounds[side] += 1;
                self.resolve_area(by, at, outcomes, &mut rng);
            }
        }
    }

    /// Near misses and hits of a round of area fire (as `resolve_rounds`, counted apart).
    fn resolve_area(&mut self, by: PersonId, from: V2, outcomes: Vec<RoundOutcome>, rng: &mut Rng) {
        let t = self.w.t;
        let side = self.w.person(by).side.0 as usize;
        let mut counted: Vec<PersonId> = Vec::new();
        for o in outcomes {
            if let Some(ps) = o.platform { self.platform_strike(ps, rng); }
            for (victim, miss, supersonic) in o.near {
                self.stimuli.push(Stimulus::NearMiss { shooter: by, victim, miss_m: miss, supersonic, from });
            }
            if let Some(hit) = o.hit {
                self.loose_dirty = true;
                self.w.log.push(Event::Hit { t, shooter: by, victim: hit.victim, region: hit.region, energy_j: hit.energy_j, range_m: hit.range_m });
                let down = self.w.person(hit.victim).is_casualty() || !self.w.person(hit.victim).can_act();
                if !down && !counted.contains(&hit.victim) { self.stats.area_hits[side] += 1; counted.push(hit.victim); }
                self.stimuli.push(Stimulus::Hit { shooter: by, victim: hit.victim, region: hit.region });
                self.models.body.apply_hit(&mut self.w, &hit, rng);
            }
        }
    }

    fn smoke_release(&mut self) {
        let t = self.w.t;
        let due: Vec<_> = { let (d, k): (Vec<_>, Vec<_>) = std::mem::take(&mut self.smokes).into_iter().partition(|s| s.2 <= t); self.smokes = k; d };
        for (who, at, _, kind) in due {
            let mut rng = self.rng(&[tag::BALLISTICS, 0x5E, who.0 as u64, self.w.tick]);
            self.models.obscurants.deploy(&mut self.w, who, at, kind, &mut rng); // logs Event::Smoke at the landing point
            let _ = t;
            self.stats.smoke[self.w.person(who).side.0 as usize] += 1;
        }
    }

    fn treatments(&mut self, dt: f64) {
        let pairs: Vec<(PersonId, PersonId)> = self.loose.iter().map(|&i| &self.w.persons[i as usize]).filter_map(|p| match p.busy { Busy::Treating { patient, .. } if p.body.can_act() => Some((p.id, patient)), _ => None }).collect();
        for (m, pt) in pairs {
            if self.w.person(m).pos.dist(self.w.person(pt).pos) > 3.0 || self.w.person(pt).body.dead { self.w.person_mut(m).busy = Busy::Free; continue }
            self.models.body.treat(&mut self.w, m, pt, dt);
        }
    }

    fn succession(&mut self) {
        for u in 0..self.w.units.len() {
            let now = self.acting_leader(UnitId(u as u32));
            if now != self.leaders[u] {
                if let Some(n) = now { self.w.log.push(Event::Succession { t: self.w.t, unit: UnitId(u as u32), new_leader: n }); }
                self.leaders[u] = now;
            }
        }
    }

    /// Who leads unit `u` as far as its men act on it. The next man in the order of succession
    /// takes command when the leader is lost (FM 7-10, 1944, and FM 21-100, 1941: the assistant
    /// squad leader takes command when the squad leader becomes a casualty; H.Dv. 130/2a: the
    /// Truppführer as deputy of the Gruppenführer; grade C), but only once he knows it: until he
    /// believes the men before him in the order down or wounded, the fallen leader still counts as
    /// leader and the men keep to him, so a unit whose leader falls unseen goes on without
    /// direction for a while (grade D). Before 2026-12-08 the successor led from the instant of
    /// the hit, before anyone had seen it (a truth shortcut against P3). A leader whose nerve
    /// has broken is passed over at once (he is seen not to lead).
    pub fn acting_leader(&self, u: UnitId) -> Option<PersonId> { acting_leader(&self.w, u) }

    /// Is a message to `to` meant for unit `u` (the unit, everyone, or one of its men)?
    fn addresses_unit(&self, to: Addressee, u: UnitId) -> bool {
        match to { Addressee::Unit(x) => x == u, Addressee::All => true, Addressee::Person(x) => self.w.person(x).unit == u }
    }

    /// Last time rounds came at this man (near miss, hit, blast close); far past if never.
    pub fn struck_at(&self, who: PersonId) -> Time { self.struck_at.get(who.0 as usize).copied().unwrap_or(-1e9) }

    pub fn side_able(&self, s: Side) -> usize { self.w.persons.iter().filter(|p| p.side == s && p.can_act() && !p.is_casualty() && p.nerve.state != NerveState::Broken).count() }

    pub fn noise_level_at(&self, p: V2) -> f64 { self.w.noise.level_at(p, self.w.t) }
}

/// Persons per chunk of the parallel decision phase (fixed: results do not depend on it).
const DECIDE_CHUNK: usize = 16;

/// What a man's views are built from (shared, read-only during the decision phase).
struct Views<'a> {
    w: &'a World,
    refused: &'a [Vec<(Act, &'static str)>],
    speaking: &'a [Option<(MsgId, Time, Channel)>],
}

impl Views<'_> {
    fn self_view(&self, id: PersonId) -> SelfView {
        let p = self.w.person(id);
        let (class, loaded, spare, cap, stop) = match &p.kit.weapon {
            Some(ws) => { let wt = self.w.catalogue.weapon(ws.ty); (Some(wt.class), ws.loaded, ws.spare, wt.capacity, ws.stoppage) }
            None => (None, 0, 0, 0, false),
        };
        let (grenade_fuse_s, grenade_danger_m) = p.kit.grenade_type.map_or((0.0, 0.0), |g| { let gt = self.w.catalogue.throwable(g); (gt.throw_s.v() + gt.fuse_s.v(), gt.danger_radius_m.v()) });
        SelfView { id, side: p.side, pos: p.pos, facing: p.facing, posture: p.posture, moving_to: p.move_to, pace: p.pace, rush_s: p.rush_s,
            capacities: p.body.capacities, consciousness: p.body.consciousness, wounded: p.body.is_wounded(), bleeding: p.body.total_bleed_ml_s() > 0.05,
            suppression: p.nerve.suppression, stress: p.nerve.stress, nerve: p.nerve.state, pin_choice: p.nerve.choice, fatigue: p.physio.fatigue,
            weapon: class, loaded, spare, capacity: cap, stoppage: stop, grenades: p.kit.grenades, grenade_fuse_s, grenade_danger_m, busy: p.busy.clone(),
            aiming: p.aim.as_ref().map(|a| a.at), aim_since: p.aim.as_ref().map(|a| a.since),
            refused: self.refused[id.0 as usize].clone(), noise_db: self.w.noise.level_at(p.pos, self.w.t), smoke_grenades: p.kit.smoke_grenades,
            carrying_message: p.carrying.is_some(), carry_to: p.carrying.as_ref().map(|c| c.1),
            speaking_until: self.speaking[id.0 as usize].map(|s| s.1).filter(|&u| u > self.w.t + 1e-9),
            second: p.kit.second.as_ref().map(|ws| self.w.catalogue.weapon(ws.ty).class), second_rounds: p.kit.second.as_ref().map_or(0, |ws| ws.loaded + ws.spare),
            weapon_range_m: p.kit.weapon.as_ref().map_or(0.0, |ws| self.w.catalogue.weapon(ws.ty).battle_zero_m.v()),
            reach_m: if rb_senses::params::MELEE_REACH.v() >= 0.5 { p.kit.weapon.as_ref().and_then(|ws| self.w.catalogue.weapon(ws.ty).extra.bayonet).map_or(0.0, |b| b.reach_m.v()) } else { CLOSE_REACH_M },
            thrust_past: if rb_senses::params::MELEE_REACH.v() >= 0.5 { THRUST_PAST } else { u32::MAX }, second_range_m: p.kit.second.as_ref().map_or(0.0, |ws| self.w.catalogue.weapon(ws.ty).battle_zero_m.v()),
            radio: p.kit.radio, mount: if self.w.riders.is_empty() { None } else { cavalry::mount_view(self.w, id) }, eng: engineering::view(self.w, id) }
    }

    /// Where he sits in the organisation and what he knows of it (docs/01 P3). His own unit's
    /// succession and the roles of its men are the briefed roster; whether he leads is the
    /// kernel's rule (`acting_leader`, which waits for his own belief that those before him are
    /// out). Who leads any other unit, and which of its men can act, come from his beliefs: the
    /// roster, his friend marks and the successions reported to him (`Report::Command`). Before
    /// 2026-12-10 they were the truth (the "M1 shortcut"): a platoon leader learnt of a squad's
    /// succession, or of who in it could still act, before any report or sight of it (review
    /// 938cc52 §1; test `observations`).
    fn billet_view(&self, id: PersonId) -> BilletView {
        let w = &self.w;
        let p = w.person(id);
        let b = &p.belief;
        let u = w.unit(p.unit);
        let is_leader = acting_leader(w, u.id) == Some(id);
        let believed = |c: UnitId| b.leader_of(c, &w.unit(c).members, id);
        // My own leader as I believe; if I would be next but am not leading, the man before me
        // whom I wrongly believe out still leads (the kernel's rule; he is of my own unit).
        let leader = if is_leader { Some(id) } else { match believed(u.id) { Some(l) if l == id => acting_leader(w, u.id), l => l } };
        let superior = if is_leader { u.parent.and_then(|pu| believed(pu)) } else { leader };
        let subordinates = u.children.iter().map(|&c| (c, believed(c))).collect();
        let mut v = BilletView { unit: u.id, echelon: u.echelon, role: p.billet, is_leader, unit_leader: leader, superior,
            parent_unit: u.parent, subordinates, unit_members: u.members.clone(), formation: u.formation, interval_m: u.interval_m,
            signals: u.signals.clone(), messengers: vec![], proficiency: u.proficiency,
            member_roles: u.members.iter().map(|&m| (m, w.person(m).billet)).collect(),
            subordinate_roles: u.children.iter().map(|&c| (c, w.unit(c).members.iter().filter(|&&m| !b.believes_out(m)).map(|&m| w.person(m).billet).collect())).collect(),
            place_in_parent: u.parent.and_then(|pu| { let ch = &w.unit(pu).children; ch.iter().position(|&c| c == u.id).map(|i| (i, ch.len())) }),
            heir_of_parent: is_leader && superior.is_none() && u.parent.is_some_and(|pu| heir(w, &believed, id, u.id, pu)) };
        v.messengers = self.messengers(id, &v);
        v
    }

    /// The messengers a platoon leader can call on: his HQ's runners he has seen close by
    /// (within call, `MESSENGER_CALL_M`, in the last `MESSENGER_SEEN_S`) and does not believe
    /// down or wounded. Before 2026-12-10, every runner of his HQ able and not carrying,
    /// wherever he was (truth: a runner far off who had delivered his message was offered as
    /// soon as he had).
    fn messengers(&self, id: PersonId, v: &BilletView) -> Vec<PersonId> {
        if !v.is_leader || v.echelon != Echelon::Platoon { return vec![] }
        let (w, me) = (&self.w, self.w.person(id));
        v.unit_members.iter().copied().filter(|&m| m != id && w.person(m).billet.traits().messenger && me.belief.friend(m).is_some_and(|f| {
            !matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) && w.t - f.at <= MESSENGER_SEEN_S && f.pos.dist_le(me.pos, MESSENGER_CALL_M)
        })).collect()
    }

    /// What a billet view is built from in his beliefs (the status of each friend he knows of,
    /// the successions reported to him), hashed: with `Sim::org_print`, its cache key.
    fn belief_print(&self, id: PersonId) -> u64 {
        let b = &self.w.person(id).belief;
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |x: u64| h = (h ^ x).wrapping_mul(0x0000_0100_0000_01b3);
        for f in &b.friends { mix((f.who.0 as u64) << 3 | f.status as u64); }
        // A repeated report can reverse the order of the two claims without
        // changing either the speaker or the Wounded mark.
        for &(unit, who, at) in &b.commands {
            mix(0xC0 << 40 | (unit.0 as u64) << 20 | who.0 as u64);
            mix(at.to_bits());
        }
        for &(who, at) in &b.wound_reports {
            mix(0xC1 << 40 | who.0 as u64);
            mix(at.to_bits());
        }
        h
    }
}

/// Is `me`, leader of `mine`, the senior surviving leader of the units of `parent` as he
/// believes (`BilletView::heir_of_parent`)? Seniority: a unit's designated leader (the first of
/// its roll) before a man acting for him, then the parent's order of battle (the senior captain
/// takes command of a battalion whose field officers have fallen: Dundas 1798 and the Règlement
/// 1791 give command to the senior officer present, grade C; the order of battle as seniority, D).
fn heir(w: &World, believed: &dyn Fn(UnitId) -> Option<PersonId>, me: PersonId, mine: UnitId, parent: UnitId) -> bool {
    let key = |c: UnitId, l: PersonId| (w.unit(c).members.first() != Some(&l), w.unit(parent).children.iter().position(|&x| x == c).unwrap_or(usize::MAX));
    let my = key(mine, me);
    w.unit(parent).children.iter().all(|&c| c == mine || believed(c).map_or(true, |l| key(c, l) > my))
}

/// A runner is within call of his leader at this distance, m (the kernel refuses one farther
/// off: `Sim::say`).
const MESSENGER_CALL_M: f64 = 40.0;
/// A runner is offered to his leader if seen within call this recently, s.
const MESSENGER_SEEN_S: f64 = 30.0;

/// `Sim::acting_leader` on a world.
pub fn acting_leader(w: &World, u: UnitId) -> Option<PersonId> {
        use rb_core::belief::FriendStatus;
        let next = w.unit_leader(u)?;
        let heir = w.person(next);
        let unknown = w.unit(u).members.iter().copied().take_while(|&m| m != next).find(|&m| {
            let p = w.person(m);
            let fallen = !p.can_act() || p.is_casualty();
            fallen && !heir.belief.friend(m).is_some_and(|f| matches!(f.status, FriendStatus::Down | FriendStatus::Wounded))
        });
        Some(unknown.unwrap_or(next))
    }

fn p_id(i: usize) -> PersonId { PersonId(i as u32) }

/// Does this content tell its listeners to do something (an order, a command, a signal code)?
fn commands(c: &Content) -> bool { matches!(c, Content::Order(_) | Content::Command(_) | Content::Code(_)) }

/// Resolution phase of an act in `Sim::decide` (1 claims, 2 body, 3 speech, 4 weapons).
fn act_phase(a: &Act) -> u8 {
    match a {
        Act::Say { channel: Channel::Runner { .. }, .. } => 1,
        Act::Say { .. } | Act::Interrupt => 3,
        Act::Fire { .. } | Act::ThrowGrenade { .. } | Act::ThrowSmoke { .. } => 4,
        _ => 2,
    }
}

/// A shared briefing is a snapshot. A person waiting off the map neither contributes
/// to it nor receives it. Later arrivals learn from their own observations.
fn seed_friend_marks(w: &mut World) {
    use rb_core::belief::{FriendMark, FriendStatus};
    use rb_core::world::InitialPositions;
    if w.initial_positions == InitialPositions::None { return }
    // Group once, in roster order. Work is proportional to the entries actually shared.
    let mut groups = vec![Vec::new(); w.units.len()];
    for p in &w.persons {
        if w.arrivals.held(p.id.0 as usize) { continue }
        let mut u = p.unit;
        if w.initial_positions == InitialPositions::Organization {
            while let Some(parent) = w.unit(u).parent { u = parent; }
        }
        groups[u.0 as usize].push(FriendMark { who: p.id, pos: p.pos, at: w.t, status: FriendStatus::Ok, aboard: w.aboard_of(p.id).is_some() });
    }
    for group in groups {
        for (i, me) in group.iter().enumerate() {
            // We know the exact count. Growing by doubling left hundreds of
            // unused entries per person on the larger shared briefings.
            let mut marks = Vec::with_capacity(group.len() - 1);
            marks.extend_from_slice(&group[..i]);
            marks.extend_from_slice(&group[i + 1..]);
            w.person_mut(me.who).belief.friends = marks;
        }
    }
}
