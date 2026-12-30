//! rb-senses: human perception (sight, hearing), belief maintenance and nerve
//! (suppression, stress, state). Implements `rb_core::ports::SensesModel`.
//!
//! See docs/02-platoon.md sections 3.2 and 3.5. Constants with provenance are in [`params`].
pub mod params;
mod integrate;
pub mod appraisal;
mod clearance;
mod cues;
mod situation;
mod pairs;
mod rows;
pub mod par;
mod thrown;
mod formations;
mod habituation;
mod canopy;
mod sound;
mod readiness;
pub mod optics;

#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod terrain_tests;

use params as k;
use rb_core::belief::ContactKey;
use rb_core::data::WeaponClass;
use rb_core::events::Event;
use rb_core::geom::angle_diff;
use rb_core::person::{NerveState, Pace, Person, Posture};
use rb_core::ports::{Activity, Display, FireRate, Gait, Percept, PersonCues, Schedule, SensesModel, Sighted, Stimulus};
use rb_core::rng::tag;
use rb_core::terrain::Terrain;
use rb_core::world::SoundKind;
use rb_core::{PersonId, Rng, Time, World, V2, V3};
use rb_core::c2::Received;

/// Active visual track of one target by one observer.
#[derive(Clone, Copy, Debug)]
struct Track {
    since: Time,
    /// Standard-normal placement bias (x, y) drawn when the track started.
    bias: (f64, f64),
}

/// Cached sight-line result for an ordered (observer, target) pair.
#[derive(Clone, Copy, Debug, PartialEq)]
struct SightKey {
    o: (i32, i32),
    t: (i32, i32),
    po: u8,
    pt: u8,
    /// Quantization level (cell 2 m << q).
    q: u8,
}
#[derive(Clone, Copy, Debug)]
struct SightEntry {
    key: SightKey,
    /// Best transmittance, or None if blocked / below threshold.
    tau: Option<f64>,
    /// Perceive call on which it was computed.
    call: u64,
}

/// Per-person data used in the pair loop.
#[derive(Clone, Copy, Debug)]
struct Tgt {
    pos: V2,
    /// Light on him (`light_on`): the range scale of the search for him.
    light: f64,
    side: rb_core::Side,
    down: bool,
    /// Effective posture (down = prone) and its code.
    posture: Posture,
    pc: u8,
    firing: bool,
    /// Target factor (motion, signature, fieldcraft).
    tf: f64,
    /// Fraction of his height shown above his parapet (`World::exposed_fraction`), applied
    /// through the size response per pair (`shown_ratio`).
    shown: f64,
    /// 1 + index of the excavation he is in (0: none): to a man in the same excavation the
    /// whole body shows (the parapet hides a man from outside the cut, not from along it; the
    /// cut's walls and traverses are in the sight line).
    cut: u32,
    /// Attention base as an observer.
    att: f64,
    ground: f64,
    /// Weapon class carried, and whether it is an MG set up on its bipod (prone, still).
    wclass: Option<WeaponClass>,
    deployed: bool,
    /// Position quantized for the sight cache at levels 0, 1, 2 (cells 2, 4, 8 m).
    qk: [(i32, i32); 3],
    // ---- person cues (docs/04 §2.1)
    /// Unit vector of his motion (zero when still).
    vdir: V2,
    gait: Gait,
    activity: Activity,
    display: Display,
    unarmed: bool,
    facing: f64,
    /// Where his fire goes (aim point resolved from his own belief, else ahead), when firing.
    aim_pt: V2,
    rate: FireRate,
    /// A tracer of his was in the air this step.
    tracer: bool,
    /// Still, not firing, no activity, display or missing weapon: only posture and facing to read.
    idle: bool,
    /// On a horse (docs/22).
    mounted: bool,
    /// In or on a vehicle (docs/14).
    aboard: bool,
}

/// One distinct shooter heard this step.
#[derive(Clone, Copy, Debug)]
struct ShotSrc {
    shooter: PersonId,
    from: V2,
    class: WeaponClass,
    db_1m: f64,
    /// Emission time of the report.
    t_emit: Time,
}

/// Human senses model: hazard-rate visual search with tracking, gunfire hearing, belief
/// update, and suppression/stress nerve dynamics.
#[derive(Debug, Default)]
pub struct HumanSenses {
    formation_perception: bool,
    auditory_habituation: bool,
    formations: formations::Formations,
    n: usize,
    /// Per observer: his pair state (tracks, sight cache, friend cues; sparse, `rows`) and
    /// vision bookkeeping.
    obs: Vec<ObsState>,
    ground: Vec<f64>,
    /// Compact per-person view rebuilt each call (locality in the O(n^2) loop).
    tg: Vec<Tgt>,
    shots: Vec<ShotSrc>,
    /// Per-listener battle-din index and threshold rise for this call (filled only when
    /// something is heard), the shots x listeners SNR table, and a scratch list of maskers.
    din: Vec<f64>,
    din_call: u64,
    rise: Vec<f64>,
    snr: Vec<f64>,
    others: Vec<Vec<(V2, f64, Time)>>,
    /// Detection events waiting to be written in `integrate`.
    pending: Vec<Event>,
    /// Counter for synthetic contact keys (heard-only and reported contacts).
    next_key: u32,
    /// Terrain the sight cache was built against: (`Terrain::sight_version`, wall count). The
    /// version catches every change made through the terrain's mutation API (a wall moved or
    /// breached in place, a hole dug); the count catches walls pushed directly.
    terrain_seen: (u64, usize),
    clearance: clearance::Clearance,
    /// Number of perceive calls (staggers sight re-validation of tracked pairs).
    calls: u64,
    /// Diagnostics: sight-line computations requested.
    pub(crate) los_queries: u64,
    /// Per person: (last shot time, previous shot time), for the rate of fire seen.
    shot_hist: Vec<(Time, Time)>,
    /// Per-thread scratch of the belief step and of the observer loop (`par`).
    iscratch: Vec<integrate::Scratch>,
    vscratch: Vec<Scratch>,
    event_rays: Vec<clearance::RayMemo>,
    /// Smoke clouds indexed this call (ground under each, grid; rb_core::smokeindex).
    smoke_ix: rb_core::smokeindex::SmokeIndex,
    /// Optical depth beyond which a line is surely opaque (-ln SMOKE_OPAQUE, plus a margin).
    opaque_depth: f64,
    /// Scratch: shooters with a tracer in the air this step, and near-miss victims (strikes).
    tracers: Vec<PersonId>,
    victims: Vec<PersonId>,
    /// Per person: was due at the previous call (his percept list was consumed and restarts).
    was_due: Vec<bool>,
    /// Latest birth time of a smoke emitter (a canister landing invalidates the pair caches).
    smoke_born: f64,
    /// Per person: (position, posture code, body base, exposed fraction, 1 + index of the
    /// excavation he is in or 0), recomputed only when he moved or changed posture (terrain
    /// lookups).
    body: Vec<(V2, u8, f64, f64, u32)>,
    /// Per-step structure-of-arrays snapshot and spatial hash for the pair loop (pairs.rs).
    pairs: pairs::PairIndex,
    /// Per Element group of this step (`PairIndex::elems`): how its men are read man by man at
    /// this step. `NEED_NONE`: by no one; their cached body and target data are not refreshed.
    /// `NEED_PRESENCE`: only by their own leader, by presence (`cues::read` uses neither the
    /// body cache nor the target factor, which are left unrefreshed). `NEED_FULL`: by a man at
    /// Entity fidelity within the friend ranges, an enemy within visual range, or as a man
    /// struck (docs/05 §12).
    gneed: Vec<u8>,
    /// Per Element group: men not down, men down, the posture of most (aggregate cue).
    gstat: Vec<(u16, u16, Posture)>,
    /// Time of the previous perceive call (window for sounds of thrown objects landing).
    last_t: Option<Time>,
    /// Scratch: impulses that may mask a landing (position, level at 1 m, emission time).
    land_maskers: Vec<(V2, f64, Time)>,
    /// The sound of men moving this step (`HEAR_MOVE` on; docs/37 §1).
    snd: sound::MoveSounds,
}

/// Cached friend reading of one (observer, friend) pair.
#[derive(Clone, Copy, Debug)]
struct FriendCue {
    /// When it was read (NaN: never).
    at: f64,
    /// Was he in the observer's watched sector then?
    sec: bool,
    /// How he knew of him then: 0 not at all (out of sight and earshot), 1 heard (within
    /// FRIEND_HEAR_M, no sight line), 2 seen.
    pres: u8,
    cues: PersonCues,
}
impl Default for FriendCue { fn default() -> Self { FriendCue { at: f64::NAN, sec: false, pres: 0, cues: PersonCues::default() } } }

/// Cached smoke transmittance of one (observer, target) pair.
#[derive(Clone, Copy, Debug)]
struct PairSmoke { ts: f32, at: f64, ko: (i32, i32), kt: (i32, i32) }
impl Default for PairSmoke { fn default() -> Self { PairSmoke { ts: f32::NAN, at: f64::NAN, ko: (0, 0), kt: (0, 0) } } }

/// Per observer: his pairs and the bookkeeping of his vision steps. Written only by his own
/// vision step (and the roster resize), so observers can be processed independently.
#[derive(Clone, Debug, Default)]
struct ObsState {
    listening: habituation::Listener,
    /// His pair state (`rows::Pair`: track, sight cache, friend in-view time, friend cues as
    /// last read, pair smoke, friend last-in-range step), sparse: pairs never written read as
    /// the defaults. Friend cues are re-read at FRIEND_REFRESH_S (near or attended friends at
    /// FRIEND_REFRESH_NEAR_S; docs/05 §6.1); enemy pair smoke is reused for
    /// SMOKE_PAIR_REFRESH_S while both ends stay in their 2-m cells and no new canister landed.
    row: rows::Row,
    group_rays: clearance::RayMemo,
    /// Vision steps taken (due and able to act). A friend whose `fseen` is not the previous
    /// step was not within the friend range then: his in-view time (`fdwell`) restarts, as the
    /// full pair loop did by clearing it at every step he was out of range.
    ostep: u32,
    /// His track row is all None (cleared once when he could no longer act; the row is
    /// written only while he can act, so it stays clear until then).
    row_clear: bool,
    /// The men he may have a track on (a superset), kept while his enemies come from the
    /// enemy grid (`drop_far_tracks`), and whether it is valid.
    etracked: Vec<u32>,
    etracked_ok: bool,
}

/// Scratch of one thread of the observer loop, and what it collects for the merge.
#[derive(Clone, Debug, Default)]
struct Scratch {
    tracks: Vec<u32>,
    pairs: pairs::Scratch,
    /// Friends of the current observer within the friend ranges (index, range²).
    fnear: Vec<(u32, f64)>,
    /// Detection events, in observer order.
    pending: Vec<Event>,
    /// Sight-line computations.
    los: u64,
}

/// How the men of an Element group are read at a step (`HumanSenses::gneed`).
const NEED_NONE: u8 = 0;
const NEED_PRESENCE: u8 = 1;
const NEED_FULL: u8 = 2;

/// Persons per chunk of the parallel observer loop (fixed: results do not depend on it).
const CHUNK: usize = 16;

/// Threads for a step with schedule `sched` over `n` persons (`par::threads_for` the men due).
fn threads_for(sched: &Schedule, n: usize) -> usize {
    let cap = par::threads() * par::PER_THREAD;
    par::threads_for((0..n).filter(|&i| sched.due(i)).take(cap).count())
}

/// Synthetic contact keys live in the upper half of the u32 space; seen contacts use the
/// target's person id (opaque to controllers).
pub(crate) const SYNTH_KEY_BASE: u32 = 0x8000_0000;

/// A cached sight line whose endpoints moved is reused for this many perceive calls (incl. the
/// one it was computed on) before it is recomputed. 2 = at most one step (0.5 s) of lag. Pairs
/// beyond 200 m (400 m) allow one (two) more steps: hazards there are low, and a man needs
/// seconds to cross a fold of ground at that range.
const STALE_CALLS: u64 = 2;

/// The battle-din index is refreshed every this many perceive calls (1 s at 0.5 s steps: its
/// own averaging window).
const DIN_REFRESH_CALLS: u64 = 2;

/// Uniform [0,1) draw for target `t` from the observer's per-step key (splitmix64).
#[inline]
fn pair_draw(key_o: u64, t: usize) -> f64 {
    let z = rb_core::rng::mix64(key_o.wrapping_add((t as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    (z >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
}

/// Does draw `u` fail a detection with hazard integral `x` (P = 1 - exp(-x))? Since
/// 1 - exp(-x) <= x, the exponential is evaluated only when u < x.
#[inline]
fn fails(u: f64, x: f64) -> bool { u >= x || u >= 1.0 - (-x).exp() }

fn posture_code(p: Posture) -> u8 {
    match p { Posture::Standing => 0, Posture::Kneeling => 1, Posture::Prone => 2 }
}
/// Cache-key quantization. Truncation (not floor: floor is a libm call on baseline x86-64);
/// the cell straddling 0 is merely twice as wide, which is harmless for a cache key.
fn quant(p: V2, inv_cell: f64) -> (i32, i32) { ((p.x * inv_cell) as i32, (p.y * inv_cell) as i32) }

/// Within this distance a comrade is seen and felt whatever the sight-line trace says (the
/// trace from eye to head can graze a parapet between two men side by side), m.
const FRIEND_TOUCH_M: f64 = 2.0;

/// Range² within which a comrade is seen (FRIEND_RANGE, FRIEND_RANGE_STANDING for a man upright).
fn friend_lim2(p: &Person) -> f64 {
    if !p.is_casualty() && p.posture == Posture::Standing { k::FRIEND_RANGE_STANDING.v().powi(2) } else { k::FRIEND_RANGE.v().powi(2) }
}

/// Does `p` perceive for an Element (his unit is at Element fidelity and he is not detached)?
/// Such a man sees other Elements as groups (P9, docs/05 §12).
fn coarse_observer(w: &World, p: &Person) -> bool {
    w.units.get(p.unit.0 as usize).is_some_and(|u| u.fidelity != rb_core::org::Fidelity::Entity) && p.carrying.is_none()
}

/// Experience 0..1 from training and days in combat.
pub(crate) fn experience(p: &Person) -> f64 {
    0.5 * (p.skills.training_months / 12.0).clamp(0.0, 1.0) + 0.5 * (p.skills.combat_days / 14.0).clamp(0.0, 1.0)
}

pub(crate) fn weapon_class(w: &World, p: &Person) -> Option<WeaponClass> {
    let ws = p.kit.weapon.as_ref()?;
    w.catalogue.weapons.get(ws.ty.0 as usize).map(|t| t.class)
}

/// Size response g(apparent size): x = sqrt(frontal area)/range in mrad.
pub fn size_response(posture: Posture, range_m: f64) -> f64 {
    let x = posture.frontal_area_m2().sqrt() / range_m.max(1.0) * 1000.0 / k::SIZE50_MRAD.v();
    // x^2.5 without powf (SIZE_EXP = 2.5); general exponent otherwise.
    let kx = if k::SIZE_EXP.v() == 2.5 { x * x * x.sqrt() } else { x.powf(k::SIZE_EXP.v()) };
    kx / (kx + 1.0)
}

/// Is a man of `posture` at (effective) range `range_m` seen through smoke of transmittance `ts`:
/// his apparent contrast (inherent x ts, Koschmieder) above the threshold for his angular size
/// (Blackwell 1946, Ricco's law; k::SMOKE_MAN_CONTRAST).
pub fn smoke_contrast_seen(posture: Posture, range_m: f64, ts: f64) -> bool {
    let x = posture.frontal_area_m2().sqrt() / range_m.max(1.0) * 1000.0;
    let q = k::SMOKE_RICCO_MRAD.v() / x.max(1e-6);
    k::SMOKE_MAN_CONTRAST.v() * ts >= k::SMOKE_CONTRAST_INF.v() * (1.0 + q * q)
}

/// Cues of a tracked enemy (attended: he is looking at him), out of the hot pair loop.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn enemy_cues(tgt: &Tgt, r: f64, obs_pos: V2, light: f64, smoke_ts: f64, dwell: f64, key_f: u64, t: usize) -> PersonCues {
    let view = cues::View { att: 1.0, scale: light * smoke_ts, flash: light * smoke_ts.sqrt(), dwell };
    cues::read(tgt, r, &view, (obs_pos - tgt.pos) * (1.0 / r), || cues::normal(pair_draw(key_f, t), pair_draw(key_f ^ 1, t)))
}

/// Transmittance of the sight line to the top of the target's silhouette, or None if there is
/// no usable line of sight.
///
/// Only the top point is needed: any line from the same eye to a lower point of the same target
/// lies below it at every sample, so it is blocked wherever the top line is, and inside
/// vegetation or a hedge wherever the top line is. It can never be clearer.
///
/// Not through a loophole (K7, docs/36 §14): there the wall above the hole stops the top line
/// while a lower one passes the hole. On a map with loopholes a blocked top line is tried again
/// at his eye's height and at mid-height (the head and the body a man at a hole or across from
/// one shows through it); on any other map nothing changes.
fn line_of_sight(clr: &clearance::Clearance, terrain: &Terrain, eye: V3, pos: V2, ground: f64, posture: Posture) -> Option<f64> {
    let top = clr.sight(terrain, eye, pos.with_z(ground + posture.top_m()), k::MIN_TRANSMITTANCE.v());
    if top.is_some() || terrain.loopholes.is_empty() { return top }
    [posture.eye_height_m(), 0.5 * posture.top_m()].into_iter().find_map(|z| clr.sight(terrain, eye, pos.with_z(ground + z), k::MIN_TRANSMITTANCE.v()))
}

/// Weapon class recognisable by sight at range r (section 3.2): an MG is a distinctive long
/// weapon on a bipod with a crew, firing bursts; a rifle and an SMG differ only close up.
fn sight_class(tgt: &Tgt, r: f64) -> Option<WeaponClass> {
    let c = tgt.wclass?;
    if tgt.down { return None }
    let lim = match c {
        WeaponClass::Lmg | WeaponClass::Gpmg => {
            if tgt.firing { k::CLASS_SIGHT_MG_FIRING_M } else if tgt.deployed { k::CLASS_SIGHT_MG_M } else { k::CLASS_SIGHT_MG_CARRIED_M }
        }
        WeaponClass::Grenade => return None,
        _ => k::CLASS_SIGHT_SMALL_M,
    };
    (r < lim.v()).then_some(c)
}

/// Attention to a bearing from the watched sector.
fn sector_factor(obs: &Person, bearing: f64) -> f64 {
    match obs.watch {
        Some((c, hw)) => if angle_diff(bearing, c).abs() <= hw { k::ATT_IN_SECTOR.v() } else { k::ATT_OUT_SECTOR.v() },
        None => k::ATT_ALL_ROUND.v(),
    }
}

/// Effort left for acquiring people and vehicles, as a base and a directional bias.
/// An assigned watch takes precedence. When one observer stands for several, keep the
/// group's original search pattern: his own distraction does not occupy the other eyes.
pub fn visual_search(obs: &Person, t: Time, dt: f64, eyes: f64) -> (f64, V2) {
    if obs.watch.is_some() {
        (1.0, V2::ZERO)
    } else if eyes > 1.0 {
        (1.0, obs.belief.search_bias(t, obs.side))
    } else {
        obs.belief.free_search(t, dt, obs.side)
    }
}

/// Observer attention independent of bearing (suppression, vision capacity, skill, state).
fn attention_base(obs: &Person) -> f64 {
    let mut a = obs.body.capacities.vision.clamp(0.0, 1.0);
    a *= 0.7 + 0.6 * obs.skills.fieldcraft.clamp(0.0, 1.0);
    a /= 1.0 + k::ATT_SUPPRESSION_K.v() * obs.nerve.suppression.max(0.0);
    match obs.nerve.state {
        NerveState::Pinned => a *= k::ATT_PINNED.v(),
        NerveState::Broken => a *= 0.3,
        _ => {}
    }
    if obs.body.consciousness == rb_core::body::Consciousness::Impaired { a *= 0.5; }
    a
}

/// Target-side factors: motion, firing signature, fieldcraft.
fn target_factor(w: &World, tgt: &Person, down: bool) -> f64 { target_factor_shown(w, tgt, down) }

/// Near-field detection of a man of whom only `shown` of his height shows above his parapet,
/// relative to the whole man at range r: the size response of the part shown over that of the
/// whole, g(x sqrt(shown)) / g(x) (apparent size ~ sqrt of area). Close in, where even head and
/// shoulders are tens of mrad across, the response is saturated and the ratio tends to 1: a head
/// over a parapet 10 m off is as plain as the whole man (at 10 m and 25 % shown, 0.99 against
/// the 0.18 of the far-field factor `shown_far`, which made a defender at a parapet all but
/// invisible to attackers rushing at him from 20 m while they, upright and moving, were seen at
/// once; cqb-pair, cqb-team). Same Johnson-criteria shape as `size_response` (grade T
/// parameters, SIZE50_MRAD and SIZE_EXP); no new parameter. Used for the near-field term only:
/// the search term (LAMBDA0, SIZE50_MRAD, SIZE_EXP) was tuned with `shown_far` against the
/// calibration cases, and applying this ratio to it as well made dug-in men 2-3x easier to find
/// at 100-300 m and broke the Lanzerath band (defender broken 4 % -> 46 %, 24 runs).
#[inline]
pub fn shown_far(shown: f64) -> f64 { if shown >= 1.0 { 1.0 } else { shown.max(0.0).powf(0.5 * k::SIZE_EXP.v()) } }

/// See `shown_far` (search term) and the doc comment above (near-field term).
#[inline]
pub fn shown_ratio(posture: Posture, range_m: f64, shown: f64) -> f64 {
    if shown >= 1.0 { return 1.0 }
    if shown <= 0.0 { return 0.0 }
    let full = size_response(posture, range_m);
    if full <= 0.0 { return 0.0 }
    let x = posture.frontal_area_m2().sqrt() / range_m.max(1.0) * 1000.0 / k::SIZE50_MRAD.v() * shown.sqrt();
    let kx = x.powf(k::SIZE_EXP.v());
    kx / (kx + 1.0) / full
}

/// Near-field detection hazard per unit target factor and attention at range r, 1/s
/// (k::LAMBDA_NEAR).
#[inline]
fn near_field(r: f64) -> f64 {
    if r > 8.0 * k::NEAR_FIELD_M.v() { return 0.0 }
    k::LAMBDA_NEAR.v() * (-r / k::NEAR_FIELD_M.v()).exp()
}

/// 1 + index of the excavation `p` is in (the deepest where two overlap, as
/// `Terrain::excavation_at`), 0 outside any.
fn excavation_ix(t: &Terrain, p: V2) -> u32 {
    if t.excavations.is_empty() { return 0 }
    t.excavations.iter().enumerate().filter(|(_, e)| e.contains(p)).max_by(|a, b| a.1.depth_m.total_cmp(&b.1.depth_m)).map_or(0, |(i, _)| i as u32 + 1)
}

/// Target-side factors without the part of him shown (`shown_ratio`).
fn target_factor_shown(w: &World, tgt: &Person, down: bool) -> f64 {
    let firing = !down && w.t - tgt.last_shot_t <= k::SIGNATURE_WINDOW_S.v();
    let fc = tgt.skills.fieldcraft.clamp(0.0, 1.0);
    let moving = !down && tgt.moving();
    let mut f = if moving {
        let m = match tgt.pace { Pace::Crawl => k::MOTION_CRAWL, Pace::Walk => k::MOTION_WALK, Pace::Quick => k::MOTION_QUICK, Pace::Rush => k::MOTION_RUSH }.v();
        m * (1.0 - k::FIELDCRAFT_MOVING.v() * fc)
    } else { 1.0 };
    if firing {
        f *= match weapon_class(w, tgt) {
            Some(WeaponClass::Lmg | WeaponClass::Gpmg) => k::SIGNATURE_MG.v(),
            Some(WeaponClass::Pistol) => k::SIGNATURE_PISTOL.v(),
            _ => k::SIGNATURE_RIFLE.v(),
        };
    } else if !moving {
        f *= 1.0 - k::FIELDCRAFT_STILL.v() * fc;
    }
    f
}

/// Detection hazard (1/s) of `tgt` by `obs` at range r with transmittance tau (for analysis;
/// `perceive` computes the same product from precomputed per-person factors).
pub fn hazard(w: &World, obs: &Person, tgt: &Person, r: f64, tau: f64) -> f64 {
    let down = tgt.is_casualty();
    let posture = if down { Posture::Prone } else { tgt.posture };
    let bearing = (tgt.pos - obs.pos).angle();
    let cut = excavation_ix(&w.terrain, tgt.pos);
    let shown = if cut != 0 && cut == excavation_ix(&w.terrain, obs.pos) { 1.0 } else { w.exposed_fraction(tgt) };
    let tf = target_factor(w, tgt, down);
    let firing = !down && w.t - tgt.last_shot_t <= k::SIGNATURE_WINDOW_S.v();
    let (rl, rn, gl) = lit_ranges_posture(r, light_on(w, tgt, firing), posture);
    let sun = sun_now(w).map_or(1.0, |s| sun_factor(s, (tgt.pos - obs.pos) * (1.0 / r.max(1e-9)), k::SUN_GLARE_EYE.v()));
    let (search, bias) = visual_search(obs, w.t, 0.0, 1.0);
    let focus = search + bias.dot(tgt.pos - obs.pos) / r.max(0.5);
    (k::LAMBDA0.v() * gl * size_response(posture, rl) * sector_factor(obs, bearing) * focus * shown_far(shown) + near_field(rn) * shown_ratio(posture, rn, shown)) * tau * tf * attention_base(obs) * sun
}

/// Light on a man (rb-core `Light::at`, a fraction of daylight's reach of the eye): the ambient
/// level or a flare's, and at least LIGHT_FLASH while he is firing (his muzzle flash shows him).
#[inline]
fn light_on(w: &World, p: &Person, firing: bool) -> f64 {
    let mut l = w.light.at(p.pos, w.t);
    // Under a canopy (docs/37 §3): what the vegetation over him lets through.
    if k::CANOPY_LIGHT.v() != 0.0 { l = canopy::under(l, canopy::transmittance(&w.terrain, p.pos)); }
    if firing { l.max(k::LIGHT_FLASH.v()) } else { l }
}

/// The search for a man lit by `light` (< 1), as by day at other ranges (grade D): the search
/// term (apparent size, Johnson criteria) as at r / light, and nil where r / light is beyond
/// MAX_VISUAL_RANGE (below the contrast threshold the eye finds nothing however long it
/// searches); the near-field term as at r / sqrt(light) (a man close by is made out as a shape
/// against the sky). Returns (search range, near-field range, search gain 0 or 1); in daylight
/// (r, r, 1).
#[inline]
fn lit_ranges(r: f64, light: f64) -> (f64, f64, f64) {
    if light >= 1.0 { return (r, r, 1.0) }
    let l = light.max(1e-3);
    let rl = r / l;
    (rl, r / l.sqrt(), if rl > k::MAX_VISUAL_RANGE.v() { 0.0 } else { 1.0 })
}

/// `lit_ranges` for a man of `posture`: with NIGHT_EDGE_POSTURE the edge (search gain 0) is at
/// MAX_VISUAL_RANGE x light x his critical dimension over a standing man's (the root of the
/// frontal area, as `size_response` reads size; Johnson 1958, B: the range of a task scales with
/// the critical dimension; the vehicles' `optics::night_edge_m` is the same law). Prone 0.45,
/// kneeling 0.82 of a standing man's edge; nothing changes by day (docs/37 §11.3).
#[inline]
fn lit_ranges_posture(r: f64, light: f64, posture: Posture) -> (f64, f64, f64) {
    if k::NIGHT_EDGE_POSTURE.v() == 0.0 { lit_ranges(r, light) } else { lit_ranges_edge(r, light, posture) }
}

/// `lit_ranges` with the night edge scaled by the posture shown (NIGHT_EDGE_POSTURE on).
#[inline]
pub(crate) fn lit_ranges_edge(r: f64, light: f64, posture: Posture) -> (f64, f64, f64) {
    let (rl, rn, gl) = lit_ranges(r, light);
    if gl == 0.0 || light >= 1.0 || posture == Posture::Standing { return (rl, rn, gl) }
    let scale = (posture.frontal_area_m2() / Posture::Standing.frontal_area_m2()).sqrt();
    (rl, rn, if rl > k::MAX_VISUAL_RANGE.v() * scale { 0.0 } else { 1.0 })
}

/// Within ENEMY_CONE_RAD of the observer's reference bearing (the threat's, his watch's, his
/// facing), by dot product (no atan2): offset `d` at range `r`.
#[inline]
pub(crate) fn in_front(obs: &Person, d: V2, r: f64) -> bool {
    let reference = obs.belief.threat_bearing.or(obs.watch.map(|x| x.0)).unwrap_or(obs.facing);
    let cone = k::ENEMY_CONE_RAD.v();
    if cone >= std::f64::consts::PI { true } else { d.dot(V2::from_angle(reference)) > r * cone.cos() }
}

/// Is he in the fight: fire at or near him noticed, or an enemy he knows for one (a contact of
/// the other side not down)? Before it, by night, a figure in front of him is a figure, not the
/// enemy (IDENT_FRONT_NIGHT, docs/37 §11.1).
#[inline]
pub(crate) fn in_fight(obs: &Person) -> bool {
    obs.belief.under_fire_at.is_some() || obs.belief.contacts.iter().any(|c| c.side.is_some_and(|s| s != obs.side) && !c.down)
}

/// None of his own believed where a man is seen at offset `d`, range `r` (the test of a shot
/// heard from where his own men are known to be, `integrate::friends_there`, with a sighting's
/// bearing error): a man there is taken for the enemy (docs/37 §8.11 rule 4, §10).
#[inline]
pub(crate) fn believed_clear(obs: &Person, d: V2, r: f64, t: Time) -> bool {
    !integrate::friends_there(&obs.belief, obs.pos, d.angle(), k::POS_ERR_BEARING_MRAD.v() * 1e-3, r, t)
}

/// The side he takes a stranger for: the other one (two sides).
#[inline]
pub(crate) fn enemy_of(s: rb_core::Side) -> rb_core::Side { rb_core::Side(1 - s.0.min(1)) }

/// Glare and frontal light of the sun on a sight line (k::SUN_GLARE_EYE): the factor on the
/// detection of a target in horizontal direction `d` (unit vector, observer to target) with the
/// sun toward `sun` (unit vector, map frame, z up; rb-core `sun::Sun::at`). `glare` is the
/// observer's gain, k::SUN_GLARE_EYE or, through sights and periscopes, k::SUN_GLARE_BUTTONED.
/// 1 with the sun below the horizon.
#[inline]
pub fn sun_factor(sun: V3, d: V2, glare: f64) -> f64 {
    // The sun's disc rising or setting: elevation -1° to +1° (sin ±0.01745).
    let f = ((sun.z + 0.017_452) / 0.034_904).clamp(0.0, 1.0);
    if f == 0.0 { return 1.0 }
    let c = d.x * sun.x + d.y * sun.y;
    if c > 0.0 {
        let c0 = 1.0 - k::SUN_GLARE_DEG.v().to_radians().cos();
        1.0 - glare * f * (-(1.0 - c) / c0).exp()
    } else {
        1.0 + k::SUN_FRONT_LIT.v() * f * c * c
    }
}

/// The sun's direction now (map frame, z up), if the world has a sun.
#[inline]
fn sun_now(w: &World) -> Option<V3> { w.light.sun.as_ref().map(|s| s.at(w.t).dir) }

/// A man's movement heard by listener `obs` (index `o`) from `t`, at offset `d` (range `r`),
/// `snr` dB over the masker, din index `din`: bearing with its error, range by ear (docs/37 §1).
#[allow(clippy::too_many_arguments)]
fn heard_move(w: &World, obs: &Person, o: usize, t: usize, d: V2, r: f64, snr: f64, din: f64) -> Percept {
    let mut rng = Rng::stream(w.seed, &[tag::PERCEPTION, 0x4D0E, w.tick, o as u64, t as u64]);
    let sd = HumanSenses::bearing_sd(obs, snr, din);
    let bearing = d.angle() + rng.normal() * sd;
    let range_est_m = r.max(1.0) * (rng.normal() * k::range_est_ln_sd(r.max(1.0))).exp();
    Percept::HeardMove { bearing, bearing_err: sd, range_est_m }
}

/// Where a comrade heard and not seen is placed: his bearing with the error of a faint sound and
/// his range by ear (docs/37 §1), from the pair's draws of this step.
fn heard_place(w: &World, obs: &Person, d: V2, r: f64, key_f: u64, t: usize) -> V2 {
    let _ = w;
    let sd = HumanSenses::bearing_sd(obs, 0.0, 0.0);
    let (n1, n2) = (cues::normal(pair_draw(key_f ^ 0x4845, t), pair_draw(key_f ^ 0x4846, t)), cues::normal(pair_draw(key_f ^ 0x4847, t), pair_draw(key_f ^ 0x4848, t)));
    let r = r.max(1.0);
    let re = r * (n2 * k::range_est_ln_sd(r)).exp();
    obs.pos + V2::from_angle(d.angle() + n1 * sd) * re
}

impl HumanSenses {
    pub fn auditory_habituation(mut self, enabled: bool) -> Self {
        self.auditory_habituation = enabled;
        self
    }

    pub fn with_formation_perception(enabled: bool) -> Self {
        Self { formation_perception: enabled, ..Self::default() }
    }

    pub fn new() -> Self { Self::default() }

    /// Same as `World::smoke_transmittance`, with the clouds' ground heights cached per call.
    #[inline]
    fn smoke_ts(&self, w: &World, a: V3, b: V3) -> f64 {
        if w.smoke.is_empty() { return 1.0 }
        // Every caller tests the result against SMOKE_OPAQUE before using it, and depth only
        // grows: the sum may stop as soon as the line is surely opaque.
        w.smoke_transmittance_on(a, b, &self.smoke_ix, self.opaque_depth)
    }

    /// Is `observer` currently visually tracking `target`?
    pub fn is_tracking(&self, observer: PersonId, target: PersonId) -> bool {
        let (o, t) = (observer.0 as usize, target.0 as usize);
        o < self.n && t < self.n && self.obs[o].row.track(t).is_some()
    }

    /// Forget all cached sight lines. Terrain changed through its mutation API
    /// (`Terrain::sight_version`) and a change in wall count are detected automatically; call
    /// this after editing the rasters or features in place by hand.
    pub fn clear_sight_cache(&mut self) {
        for st in &mut self.obs {
            st.row.sight.fill(None);
            st.group_rays.clear();
        }
        for rays in &mut self.event_rays { rays.clear(); }
        self.clearance.invalidate();
        self.body.clear();
    }

    /// Heap bytes held by the pair rows (diagnostics).
    pub fn pair_bytes(&self) -> usize { self.obs.iter().map(|s| s.row.bytes() + s.etracked.capacity() * 4).sum() }

    fn ensure(&mut self, n: usize) {
        if n != self.n {
            // Pairs of indices that survive are kept (a pair never written reads as default).
            self.obs.truncate(n);
            for st in self.obs.iter_mut() { st.row.truncate_targets(n); }
            self.obs.resize_with(n, ObsState::default);
            self.shot_hist.resize(n, (-1e9, -1e9));
            self.was_due.resize(n, true);
            for st in self.obs.iter_mut() { st.etracked.clear(); st.etracked_ok = false; }
            self.n = n;
        }
    }

    /// Threshold rise of listener `l` from temporary threshold shift and hearing damage, dB.
    fn threshold_rise_db(l: &Person) -> f64 {
        l.body.hearing_shift_db.max(0.0) + (1.0 - l.body.capacities.hearing.clamp(0.0, 1.0)) * k::HEARING_LOSS_DB.v()
    }

    /// Battle-din index 0..1 from the impulsive equivalent level at the listener (the 1-s
    /// energy average of recent reports, `NoiseField::level_parts`).
    fn din_index(impulsive_db: f64) -> f64 {
        ((impulsive_db - k::DIN_LO_DB.v()) / (k::DIN_HI_DB.v() - k::DIN_LO_DB.v())).clamp(0.0, 1.0)
    }

    /// Peak level of a shot at the listener minus its masker (dB), if audible. A report is an
    /// impulse: it is masked not by the 1-s average but by ambient noise and by other impulses
    /// arriving within ~50 ms of it (`others`: position, level at 1 m, emission time), each
    /// reduced by `IMPULSE_MASK_DECAY_DB_PER_MS` per ms of separation.
    fn shot_snr(w: &World, l: &Person, rise: f64, from: V2, db_1m: f64, t_emit: Time, others: &[(V2, f64, Time)]) -> Option<f64> {
        if l.body.capacities.hearing <= 0.0 { return None }
        let atm = k::ATM_DB_PER_M.v();
        // sqrt of the squared length: `V2::dist` uses hypot, several times slower.
        let dist = |p: V2| (p - l.pos).len2().sqrt().max(1.0);
        let r = dist(from);
        let level = db_1m - 20.0 * r.log10() - atm * r;
        let arrive = t_emit + r / k::SOUND_SPEED.v();
        let win = k::IMPULSE_MASK_WINDOW_S.v();
        let mut masker = w.noise.ambient_db;
        for &(p, db, te) in others {
            let ro = dist(p);
            let gap = (te + ro / k::SOUND_SPEED.v() - arrive).abs();
            if gap > win { continue }
            let m = db - 20.0 * ro.log10() - atm * ro - k::IMPULSE_MASK_DECAY_DB_PER_MS.v() * gap * 1000.0;
            if m > masker { masker = m; }
        }
        let snr = level - masker - rise;
        (snr > 0.0).then_some(snr)
    }

    /// Bearing error (1 sd, rad): experience, faint sounds, and the din of battle.
    fn bearing_sd(l: &Person, snr: f64, din: f64) -> f64 {
        let e = experience(l);
        let sd = k::BEARING_SD_NOVICE.v() + (k::BEARING_SD_VETERAN.v() - k::BEARING_SD_NOVICE.v()) * e;
        let sd = sd * (1.0 + k::DIN_BEARING_K.v() * din);
        if snr < habituation::LOW_SNR_DB { sd * k::BEARING_LOW_SNR.v() } else { sd }
    }

    /// Element groups of this step (P9): the carried members (INACTIVE) of each Element unit, by
    /// unit, in the pair index, and which groups anyone reads man by man (`gneed`).
    fn groups(&mut self, w: &World, sched: &Schedule, stimuli: &[Stimulus], pi: &mut pairs::PairIndex) {
        let cell = k::FRIEND_RANGE.v().max(k::FRIEND_RANGE_STANDING.v()) * (1.0 + 1e-6) + 1e-3;
        pi.build(w.persons.iter().enumerate().map(|(i, p)| {
            let key = if sched.active(i) { 0 } else { p.unit.0 + 1 };
            (true, p.pos.x, p.pos.y, p.side.0, friend_lim2(p), key)
        }), cell);
        let ng = pi.elems.len();
        self.gneed.clear(); self.gneed.resize(ng, NEED_NONE);
        self.gstat.clear();
        if ng == 0 { return }
        let max_r = k::MAX_VISUAL_RANGE.v();
        for o in 0..w.persons.len() {
            let obs = &w.persons[o];
            if !sched.due(o) || !obs.can_act() { continue }
            let own = coarse_observer(w, obs).then_some(obs.unit.0 + 1);
            for (g, e) in pi.elems.iter().enumerate() {
                if self.gneed[g] == NEED_FULL { continue }
                let need = if e.side != obs.side.0 { pi.elem_within(e, o, max_r) as u8 * NEED_FULL } else {
                    match own { Some(key) => (e.key == key) as u8 * NEED_PRESENCE, None => pi.elem_within(e, o, cell) as u8 * NEED_FULL }
                };
                self.gneed[g] = self.gneed[g].max(need);
            }
        }
        // A man struck is looked at (strikes around him, `fire_seen`).
        for s in stimuli {
            if let Stimulus::NearMiss { victim, .. } = *s { let g = pi.elem_of[victim.0 as usize]; if g != 0 { self.gneed[g as usize - 1] = NEED_FULL; } }
        }
        for e in &pi.elems {
            let (mut up, mut down, mut pc) = (0u16, 0u16, [0u16; 3]);
            for &m in &pi.emembers[e.start as usize..e.end as usize] {
                let p = &w.persons[m as usize];
                if p.is_casualty() { down += 1 } else { up += 1; pc[posture_code(p.posture) as usize] += 1; }
            }
            let posture = if pc[0] >= pc[1].max(pc[2]) && up > 0 { Posture::Standing } else if pc[1] >= pc[2] && up > 0 { Posture::Kneeling } else { Posture::Prone };
            self.gstat.push((up, down, posture));
        }
    }

    /// How person `i` is read man by man at this step (`gneed`; NEED_FULL for a man not carried
    /// by an Element).
    #[inline]
    fn needed(&self, pi: &pairs::PairIndex, i: usize) -> u8 {
        match pi.elem_of.get(i) { Some(&g) if g != 0 => self.gneed[g as usize - 1], _ => NEED_FULL }
    }

        fn vision(&mut self, w: &World, stimuli: &[Stimulus], sched: &Schedule, pi: &mut pairs::PairIndex, out: &mut [Vec<Percept>]) {
        let n = self.n;
        let sig_win = k::SIGNATURE_WINDOW_S.v();
        // Shooters with a tracer in the air this step: P(at least one tracer in the burst).
        self.tracers.clear();
        for s in stimuli {
            if let Stimulus::Shot { shooter, .. } = *s {
                let p = &w.persons[shooter.0 as usize];
                let Some(wt) = p.kit.weapon.as_ref().and_then(|ws| w.catalogue.weapons.get(ws.ty.0 as usize)) else { continue };
                if wt.tracer_ratio <= 0.0 || self.tracers.contains(&shooter) { continue }
                let rounds = if wt.automatic && wt.cyclic_rpm.v() > 0.0 { ((p.last_shot_t - w.t) * wt.cyclic_rpm.v() / 60.0).round().max(1.0) } else { 1.0 };
                let pt = 1.0 - (1.0 - wt.tracer_ratio.min(1.0)).powf(rounds);
                if Rng::stream(w.seed, &[tag::PERCEPTION, 0x7AC3, w.tick, shooter.0 as u64]).chance(pt) { self.tracers.push(shooter); }
            }
        }
        // Per-person precomputation (reused buffers, no allocation in steady state). A man carried
        // in a group no one reads man by man keeps his entry of an earlier step, with his
        // position kept current (it is never read otherwise; docs/05 §12).
        let mut tg = std::mem::take(&mut self.tg);
        let full = tg.len() != w.persons.len();
        if full { tg.clear(); }
        for (i, p) in w.persons.iter().enumerate() {
            let h = &mut self.shot_hist[i];
            if p.last_shot_t != h.0 { *h = (p.last_shot_t, h.0); }
            let need = if full { NEED_FULL } else { self.needed(pi, i) };
            if need == NEED_NONE { tg[i].pos = p.pos; continue }
            let down = p.is_casualty();
            let posture = if down { Posture::Prone } else { p.posture };
            let wclass = weapon_class(w, p);
            let bipod = wclass.is_some_and(|c| matches!(c, WeaponClass::Lmg | WeaponClass::Gpmg))
                || p.kit.weapon.as_ref().and_then(|ws| w.catalogue.weapons.get(ws.ty.0 as usize)).is_some_and(|t| t.bipod);
            let firing = !down && w.t - p.last_shot_t <= sig_win;
            let moving = !down && p.moving();
            let aim_pt = if !firing { p.pos } else {
                let a = p.aim.as_ref().and_then(|a| match a.at {
                    rb_core::control::AimPoint::Area(x) => Some(x),
                    rb_core::control::AimPoint::Contact(key) => p.belief.contact(key).map(|c| c.pos),
                });
                a.unwrap_or(p.pos + V2::from_angle(p.facing) * k::FRIEND_TARGET_RANGE_M.v())
            };
            let automatic = matches!(wclass, Some(WeaponClass::Lmg | WeaponClass::Gpmg | WeaponClass::Smg));
            let h = self.shot_hist[i];
            let x = Tgt {
                pos: p.pos,
                light: light_on(w, p, firing),
                side: p.side,
                // A prisoner (Act::Surrender) is still there to be seen, kneeling with his hands
                // up: he reads as out of the fight, like a casualty (`down`, from is_casualty).
                down,
                posture,
                pc: posture_code(posture),
                firing: !down && w.t - p.last_shot_t <= sig_win,
                tf: if need == NEED_FULL { target_factor_shown(w, p, down) } else { 0.0 },
                shown: self.body[i].3,
                cut: self.body[i].4,
                att: if p.can_act() { attention_base(p) } else { 0.0 },
                ground: self.ground[i],
                wclass,
                deployed: bipod && !down && p.posture == Posture::Prone && !p.moving(),
                qk: [quant(p.pos, 0.5), quant(p.pos, 0.25), quant(p.pos, 0.125)],
                vdir: if moving { let l2 = p.vel.len2(); if l2 > 1e-12 { p.vel * (1.0 / l2.sqrt()) } else { V2::ZERO } } else { V2::ZERO },
                gait: cues::gait(moving, p.pace),
                activity: match p.busy {
                    rb_core::person::Busy::Throwing { .. } => Activity::Throwing,
                    rb_core::person::Busy::Reloading { .. } => Activity::Reloading,
                    rb_core::person::Busy::ClearingStoppage { .. } => Activity::ClearingStoppage,
                    rb_core::person::Busy::Treating { .. } => Activity::Treating,
                    _ => Activity::None,
                },
                display: if down || !p.can_act() { Display::None } else { cues::display(p, firing) },
                unarmed: p.kit.weapon.is_none(),
                facing: p.facing,
                aim_pt,
                rate: if automatic { FireRate::Burst } else if h.0 - h.1 < k::RAPID_INTERVAL_S.v() { FireRate::Rapid } else { FireRate::Single },
                tracer: firing && self.tracers.contains(&p.id),
                idle: false,
                mounted: false,
                aboard: !w.aboard.is_empty() && w.aboard_of(p.id).is_some(),
            };
            if full { tg.push(x) } else { tg[i] = x }
            let x = &mut tg[i];
            // A man on a horse (docs/22): seen as a horseman, and at a trot or faster his gait is a run.
            if !w.riders.is_empty() && w.mounted(p.id).is_some() { x.mounted = true; if p.vel.len() > 2.5 { x.gait = Gait::Rush; } }
            x.idle = x.gait == Gait::Still && !x.firing && x.activity == Activity::None && x.display == Display::None && !x.unarmed;
        }
        // `tg` is out of self for the loop, so targets are read by reference while each
        // observer's pairs are written. The structure-of-arrays snapshot and spatial hash
        // (pairs.rs, built in `groups`): per observer only the men of the other sides and the
        // comrades within the friend ranges are visited, in ascending index as in the full loop.
        let max_r = k::MAX_VISUAL_RANGE.v();
        pi.build_enemy_grid(max_r);
        if self.formation_perception { self.formations.rebuild(w, sched, &tg, pi, stimuli); }
        self.clearance.prepare(&w.terrain);
        let light = k::LIGHT_DAY.v();
        let cx = Look {
            w, sched, tg: &tg, pi, ground: &self.ground, clr: &self.clearance, smoke_ix: &self.smoke_ix, gstat: &self.gstat,
            formations: &self.formations,
            snd: (k::HEAR_MOVE.v() != 0.0).then_some(&self.snd),
            opaque_depth: self.opaque_depth, smoke_born: self.smoke_born, calls: self.calls,
            light,
            sun: sun_now(w),
            atm: optics::Atmosphere::of_world(w),
            // No cue on a man is read beyond this range (posture, rush: 400 m; an MG firing: 350 m).
            cue_max: k::CUE_POSTURE_M.v().max(k::CUE_RUSH_M.v()).max(k::CUE_FIRE_MG_M.v()) * light,
            max_r, max2: max_r.powi(2),
        };
        // Observers in fixed chunks, on `par::threads()` threads: each writes only his own
        // state and percepts; the chunks' detection events are merged in observer order.
        let threads = threads_for(sched, n);
        if self.vscratch.len() < threads { self.vscratch.resize_with(threads, Scratch::default); }
        let chunks = self.obs[..n].chunks_mut(CHUNK).zip(out[..n].chunks_mut(CHUNK)).enumerate();
        let events = par::map(&mut self.vscratch[..threads], chunks, |sc, (ci, (sts, outs))| {
            for (j, (st, out)) in sts.iter_mut().zip(outs.iter_mut()).enumerate() { cx.look(ci * CHUNK + j, st, sc, out); }
            std::mem::take(&mut sc.pending)
        });
        for mut e in events { self.pending.append(&mut e); }
        for sc in self.vscratch.iter_mut() { self.los_queries += std::mem::take(&mut sc.los); }
        self.tg = tg;
    }
}

/// What every observer's vision step reads (shared, immutable during the observer loop).
struct Look<'a> {
    w: &'a World,
    sched: &'a Schedule,
    tg: &'a [Tgt],
    pi: &'a pairs::PairIndex,
    ground: &'a [f64],
    clr: &'a clearance::Clearance,
    smoke_ix: &'a rb_core::smokeindex::SmokeIndex,
    gstat: &'a [(u16, u16, Posture)],
    formations: &'a formations::Formations,
    /// The sound of men moving (`HEAR_MOVE` on), else None (FRIEND_HEAR_M; no enemy heard moving).
    snd: Option<&'a sound::MoveSounds>,
    opaque_depth: f64,
    smoke_born: f64,
    calls: u64,
    light: f64,
    /// The sun's direction this step (`sun_now`), for glare; None without a sun.
    sun: Option<V3>,
    /// The air this step (docs/37 §8): clear (the calibrated case) or an obscurant by channel.
    atm: optics::Atmosphere,
    cue_max: f64,
    max_r: f64,
    max2: f64,
}

impl Look<'_> {
    /// Same as `World::smoke_transmittance`, with the clouds' ground heights cached per call.
    #[inline]
    fn smoke_ts(&self, a: V3, b: V3) -> f64 {
        if self.w.smoke.is_empty() { return 1.0 }
        self.w.smoke_transmittance_on(a, b, self.smoke_ix, self.opaque_depth)
    }

    /// Vision step of observer `o`: writes only his state `st` and his percepts `out`, and
    /// appends his detection events to `sc.pending`.
    fn look(&self, o: usize, st: &mut ObsState, sc: &mut Scratch, out: &mut Vec<Percept>) {
        let (w, sched, tg, pi) = (self.w, self.sched, self.tg, self.pi);
        let obs = &w.persons[o];
        if !obs.can_act() {
            if !st.row_clear {
                // A dead man never looks again: his pairs are never read (`is_tracking` finds
                // no track either way). Otherwise only his tracks end.
                if obs.body.dead { st.row = rows::Row::default(); } else { st.row.clear_tracks(); }
                st.row_clear = true;
            }
            return
        }
        st.row_clear = false;
        // Per-person rates: only a man due this step looks; his tracks and caches wait.
        if !sched.due(o) { return }
        let dt = sched.since[o];
        let (light, cue_max, max_r, max2) = (self.light, self.cue_max, self.max_r, self.max2);
        let l0 = k::LAMBDA0.v();
        let floor = k::POS_ERR_TRACK_FLOOR.v();
        // Element-level perception: an Element's leader searches for its members.
        let eyes = sched.eyes(o);
        let att_o = tg[o].att * eyes;
        // Counter-based draw per pair (common random numbers: a pair's draw does not depend on
        // which other pairs were evaluated), made only for enemy pairs.
        let key_o = Rng::stream(w.seed, &[tag::PERCEPTION, w.tick, o as u64]).u64();
        let eye = obs.eye(self.ground[o]);
        // A crewman buttoned up in a vehicle sees men only through his ports, each searched
        // less well than with his head out and magnified by its glass (rb-core
        // `platform::view_ports`, `BUTTONED_SEARCH`; docs/14 §2). None in a world without vehicles.
        // Each port names its sight (docs/37 §8.4): a thermal or night sight sees men by its own
        // channel (rb-senses `optics::best_sight`).
        let ports = if w.aboard.is_empty() { None } else { rb_core::platform::view_sights(w, obs) };
        let qk_o = tg[o].qk;
        let cut_o = tg[o].cut;
        let po = posture_code(obs.posture);
        let key_f = key_o ^ 0xF1E2_D3C4_B5A6_9788;
        // Watched sector as (unit centre, cos half-width): the in-sector test by dot product,
        // no atan2 per pair (as in friend_pass).
        // Only the long-range search term draws on this effort. The near-field reflex,
        // tracking and recognition have their own rules.
        let (search, bias) = visual_search(obs, w.t, dt, eyes);
        let watch_v = obs.watch.map(|(c, hw)| (V2::from_angle(c), if hw >= std::f64::consts::PI { -1.0 } else { hw.cos() }));
        st.ostep = st.ostep.wrapping_add(1);
        let step = st.ostep;
        let row = &mut st.row;
        // A man out of action is never a target (and a comrade out of action keeps his
        // in-view time, as in the full loop, which skipped him).
        for &t in &pi.absent {
            match row.ix(t as usize) {
                Some(i) => { row.trk.remove(i); if row.fseen[i] == step.wrapping_sub(1) { row.fseen[i] = step; } }
                // (a pair never written has fseen u32::MAX)
                None => if step.wrapping_sub(1) == u32::MAX { let i = row.slot(t as usize); row.fseen[i] = step; },
            }
        }
        let own = coarse_observer(w, obs).then_some(obs.unit.0 + 1);
        let carried = own.map_or(pairs::Carried::All, pairs::Carried::Own);
        let formed = self.formations.available(self, o);
        let all = pi.enemies.get(obs.side.0 as usize).map_or(&[][..], Vec::as_slice);
        let mut near = false;
        let enemies = if formed {
            self.formations.candidates(self, o, eye, carried, &mut sc.fnear, &mut sc.pairs.ecand, &mut st.group_rays, &mut sc.los, out);
            sc.tracks.clear();
            sc.pairs.ecand.as_slice()
        } else {
            pi.friends_near(o, &mut sc.fnear, carried);
            let elements = pi.enemies_with_groups(o, max_r, &mut sc.pairs);
            near = !elements && pi.enemies_near(o, all.len(), &mut sc.pairs);
            if elements { sc.pairs.escratch.as_slice() } else if near { sc.pairs.ecand.as_slice() } else { all }
        };
        for &(t, _) in &sc.fnear {
            let i = row.slot(t as usize);
            if row.fseen[i] != step.wrapping_sub(1) { row.fdwell[i] = f64::NAN; }
            row.fseen[i] = step;
        }
        let rank_screen = self.formations.has_rank_screen(o);
        for &id in enemies {
            let t = id as usize;
            let tgt = &tg[t];
            let d = tgt.pos - obs.pos;
            let r2 = d.len2();
            let down = tgt.down;
            // The entry of this pair (found once; refreshed when one is inserted).
            let mut ix = row.ix(t);
            if r2 > max2 { if let Some(i) = ix { row.trk.remove(i); } continue }
            let tracked = ix.is_some_and(|i| row.trk.has(i));
            // Heard moving (docs/37 §1): a bearing and a rough range, not a position.
            if let Some(snd) = self.snd {
                if !tracked && r2 < snd.reach2[o] {
                    let r = r2.sqrt();
                    if let Some(snr) = snd.heard(o, t, r) {
                        out.push(heard_move(w, obs, o, t, d, r, snr, snd.din(o)));
                    }
                }
            }
            if rank_screen && !tracked && self.formations.defer_search(o, d, r2) { continue }
            let u = pair_draw(key_o, t);
            let r = r2.sqrt().max(0.5);
            let posture = tgt.posture;
            // Through the air (docs/37 §8): the eye, or the best of the sights that hold the
            // bearing, by channel; its resolving power at this range is the factor on range
            // (R_eff = R / gain) and its light the light the law reads (an intensifier's, or
            // none needed by a thermal sight); below its threshold nothing is found. Clear air
            // and plain optics: the magnification and the target's light (the calibrated case).
            let (pmag, pk, tlight) = match &ports {
                None if !self.atm.active() => (1.0, 1.0, tgt.light),
                None => match optics::view(optics::eye(), &self.atm, tgt.light, r, optics::DT0_MAN_K) {
                    Some(v) => (v.gain, 1.0, v.light),
                    None => { if let Some(i) = ix { row.trk.remove(i); } continue }
                },
                Some(v) => match optics::best_sight(v, d.angle(), &self.atm, tgt.light, r, optics::DT0_MAN_K, 1.0) {
                    Some(x) => (x.gain, rb_core::platform::BUTTONED_SEARCH, x.light),
                    None => { if let Some(i) = ix { row.trk.remove(i); } continue }
                },
            };
            // Upper bound of the hazard (transmittance 1): if the draw fails even that,
            // no sight line is needed. Exact, since transmittance <= 1.
            let lam_max = if tracked { 0.0 } else {
                let sector = match watch_v { Some((u, ch)) => if d.dot(u) >= r2.sqrt() * ch { k::ATT_IN_SECTOR.v() } else { k::ATT_OUT_SECTOR.v() }, None => k::ATT_ALL_ROUND.v() * (search + bias.dot(d) / r) };
                let (rl, rn, gl) = lit_ranges_posture(r, tlight, posture);
                let (far, near) = if (tgt.cut != 0 && tgt.cut == cut_o) || tgt.shown >= 1.0 { (1.0, 1.0) } else { (shown_far(tgt.shown), shown_ratio(posture, rn, tgt.shown)) };
                let mut x = (l0 * gl * size_response(posture, if pmag == 1.0 { rl } else { rl / pmag }) * sector * far + near_field(rn) * near) * tgt.tf * att_o;
                // Sun glare or frontal light (only in a world with a sun).
                if let Some(s) = self.sun { x *= sun_factor(s, d * (1.0 / r), if pk == 1.0 { k::SUN_GLARE_EYE.v() } else { k::SUN_GLARE_BUTTONED.v() }); }
                if pk == 1.0 { x } else { x * pk }
            };
            if !tracked && fails(u, lam_max * dt) { continue }
            // Sight line, cached on positions quantized to 2 m (coarser at long range).
            let qlev: u8 = if r < 200.0 { 0 } else if r < 400.0 { 1 } else { 2 };
            let key = SightKey { o: qk_o[qlev as usize], t: tgt.qk[qlev as usize], po, pt: tgt.pc, q: qlev };
            // A pair whose key changed is re-validated at most every STALE_CALLS calls (a
            // sight line may lag by one perception step), halving sight queries for movers.
            let calls = self.calls;
            let stale = if r < 200.0 { STALE_CALLS } else if r < 400.0 { STALE_CALLS + 1 } else { STALE_CALLS + 2 };
            let tau = match ix.and_then(|i| row.sight[i]) {
                Some(e) if e.key == key || calls - e.call < stale => e.tau,
                _ => {
                    sc.los += 1;
                    let tau = line_of_sight(self.clr, &w.terrain, eye, tgt.pos, tgt.ground, posture);
                    let i = row.slot(t);
                    ix = Some(i);
                    row.sight[i] = Some(SightEntry { key, tau, call: calls });
                    tau
                }
            };
            let mut smoke_ts = 1.0;
            let Some(mut tau) = tau else {
                // A tracked man who drops out of sight as he falls hit is seen to go down: the
                // observer was watching him (P4: perceived, not omniscient — a man who ducks
                // unhurt is merely lost from view).
                if tracked && down {
                    let err = k::POS_ERR_BASE_M.v() + k::POS_ERR_RANGE_FRAC.v() * r;
                    out.push(Percept::Saw { key: ContactKey(t as u32), pos: tgt.pos, err_m: err, side: None, posture, firing: false, down: true, class: None, cues: Default::default() });
                }
                if let Some(i) = ix { row.trk.remove(i); }
                continue
            };
            // Smoke per pair, reused for SMOKE_PAIR_REFRESH_S while both ends stay in their
            // 2-m cells (clouds drift a few metres in that time; a new canister resets it).
            if !w.smoke.is_empty() {
                let c = ix.map_or_else(PairSmoke::default, |i| row.esmoke[i]);
                let fresh = !c.ts.is_nan() && c.ko == qk_o[0] && c.kt == tgt.qk[0] && w.t - c.at < k::SMOKE_PAIR_REFRESH_S.v() - 1e-6 && c.at >= self.smoke_born;
                let ts = if fresh { c.ts as f64 } else {
                    let aim = tgt.pos.with_z(tgt.ground + k::AIM_HEIGHT_FRAC.v() * posture.top_m());
                    let x = self.smoke_ts(eye, aim);
                    let i = row.slot(t);
                    ix = Some(i);
                    row.esmoke[i] = PairSmoke { ts: x as f32, at: w.t, ko: qk_o[0], kt: tgt.qk[0] };
                    x
                };
                if ts < k::SMOKE_OPAQUE.v() { if let Some(i) = ix { row.trk.remove(i); } continue }
                // A man through smoke: his contrast against the eye's threshold for his angular
                // size (k::SMOKE_MAN_CONTRAST). Firing in the dark, his flash is a point source
                // and shows through; by day a rifle's flash is faint and what shows is the dust
                // and smoke of the shot round him, subject to the same rule (k::SMOKE_FLASH_LIGHT).
                let flash = tgt.firing && tgt.light < k::SMOKE_FLASH_LIGHT.v();
                if !flash && ts < 1.0 && !smoke_contrast_seen(posture, r / pmag, ts) { if let Some(i) = ix { row.trk.remove(i); } continue }
                // A muzzle flash is a bright point source: it loses only intensity, whereas a
                // man's contrast is also washed out by light scattered in the smoke.
                tau *= if tgt.firing { ts.sqrt() } else { ts };
                if tau <= k::MIN_TRANSMITTANCE.v() { if let Some(i) = ix { row.trk.remove(i); } continue }
                smoke_ts = ts;
            }
            if !tracked {
                if fails(u, lam_max * tau * dt) { continue }
                let mut b = Rng::stream(w.seed, &[tag::PERCEPTION, 0xB1A5, o as u64, t as u64, w.tick]);
                let i = row.slot(t);
                ix = Some(i);
                row.trk.store(i, Track { since: w.t, bias: (b.normal(), b.normal()) });
                sc.pending.push(Event::Detected { t: w.t, observer: obs.id, target: PersonId(t as u32), range_m: r });
            }
            if formed { sc.tracks.push(id); }
            let tr = *ix.and_then(|i| row.trk.get(i)).unwrap();
            let dur = w.t - tr.since;
            let err = (k::POS_ERR_BASE_M.v() + k::POS_ERR_RANGE_FRAC.v() * r) * (floor + (1.0 - floor) * (-dur / k::TRACK_TAU_S.v()).exp());
            // Persistent placement bias of this track, shrinking with observation time: along
            // the line of sight (range by eye) as `err`, across it (bearing) only
            // POS_ERR_BEARING_MRAD, never more than `err` (k::POS_ERR_BEARING_MRAD).
            let s = err * std::f64::consts::FRAC_1_SQRT_2;
            let lat = (k::POS_ERR_BEARING_MRAD.v() * 1e-3 * r).min(s);
            let los = d * (1.0 / r);
            let pos = tgt.pos + los * (tr.bias.0 * s) + los.perp() * (tr.bias.1 * lat);
            let firing = tgt.firing;
            // A horseman's coat and his horse read farther than a man on foot, unless he rides in
            // standing corn above the horse's withers: then only his head and shoulders show.
            let coat_seen = tgt.mounted && r < k::IDENT_RANGE_MOUNTED.v()
                && w.rider(PersonId(t as u32)).is_some_and(|rd| w.terrain.veg_at(tgt.pos).0 < rd.horse.ty.withers_m);
            // Knowing him as the enemy (docs/37 §10): his detail read (IDENT_RANGE; with
            // IDENT_BY_LIGHT at the light on him and through the sight, as detection reads
            // range), his coat, his fire from the enemy's side, or (IDENT_BY_FRONT) a man coming
            // from the enemy's side where none of one's own is believed to be.
            let detail = if k::IDENT_BY_LIGHT.v() != 0.0 { lit_ranges(r, tlight).0 / pmag } else { r };
            let side = if detail < k::IDENT_RANGE.v() || coat_seen {
                Some(tgt.side)
            } else if firing || k::IDENT_BY_FRONT.v() != 0.0 {
                let inside = in_front(obs, d, r2.sqrt());
                // (IDENT_FRONT_NIGHT: by night only once he is in the fight; docs/37 §11.1)
                let by_front = k::IDENT_FRONT_NIGHT.v() == 0.0 || tlight >= 1.0 || in_fight(obs);
                if firing { inside.then_some(tgt.side) } else { (by_front && inside && !down && believed_clear(obs, d, r, w.t)).then_some(enemy_of(obs.side)) }
            } else { None };
            let class = sight_class(tgt, r);
            // A tracked man is attended (he is looking at him).
            let cues = if r > cue_max { PersonCues::default() } else { enemy_cues(tgt, r, obs.pos, light * tgt.light, smoke_ts, dur, key_f, t) };
            out.push(Percept::Saw { key: ContactKey(t as u32), pos, err_m: err, side, posture, firing, down, class, cues });
            if cues.activity == Activity::Throwing {
                out.push(Percept::SawThrow { by: Sighted::Contact(ContactKey(t as u32)), toward: tgt.pos + V2::from_angle(tgt.facing) * 20.0 });
            }
        }
        if formed {
            if !st.etracked_ok { st.row.tracked(&mut st.etracked); }
            let mut next = sc.tracks.iter().peekable();
            for &old in &st.etracked {
                while next.peek().is_some_and(|&&id| id < old) { next.next(); }
                if next.peek().is_none_or(|&&id| id != old) { st.row.drop_track(old as usize); }
            }
            std::mem::swap(&mut st.etracked, &mut sc.tracks);
            st.etracked_ok = true;
        } else if near {
            Self::drop_far_tracks(st, all, &sc.pairs.ecand, &pi.listed, obs.side.0, &pi.side);
        } else {
            st.etracked_ok = false;
        }
        self.friend_pass(o, &mut st.row, eye, qk_o, po, key_f, sched.eyes(o) > 1.0, &sc.fnear, &mut sc.los, out);
        if let Some(key) = own { self.element_cues(o, key, obs.side.0, out); }
    }

    /// After observer `st`'s enemy loop over the grid candidates `cand` (ascending): drop his
    /// tracks of the men of his enemy list `all` who were not candidates (all beyond visual
    /// range, where the list loop drops them), and keep `etracked`, a superset of the men he
    /// has a track on. While it is valid (`etracked_ok`) only that list is visited; else the
    /// whole list and row once.
    fn drop_far_tracks(st: &mut ObsState, all: &[u32], cand: &[u32], listed: &[bool], side: u8, sides: &[u8]) {
        let row = &mut st.row;
        let has = |row: &rows::Row, t: usize| row.track(t).is_some();
        let mut list = std::mem::take(&mut st.etracked);
        if st.etracked_ok {
            for &t in &list {
                let t = t as usize;
                if has(row, t) && listed[t] && sides[t] != side && cand.binary_search(&(t as u32)).is_err() { row.drop_track(t); }
            }
            list.retain(|&t| has(row, t as usize));
            list.extend(cand.iter().copied().filter(|&t| has(row, t as usize)));
            list.sort_unstable();
            list.dedup();
        } else {
            let mut j = 0;
            for &t in all {
                while j < cand.len() && cand[j] < t { j += 1; }
                if j < cand.len() && cand[j] == t { continue }
                row.drop_track(t as usize);
            }
            row.tracked(&mut list);
        }
        st.etracked = list;
        st.etracked_ok = true;
    }

    /// The leader of an Element sees each other Element of his side within the friend range
    /// (bounding circle) and heard or in sight (a sight line to its centre) as one group: centre, extent, men, posture (`Percept::SawElement`).
    fn element_cues(&self, o: usize, own: u32, side: u8, out: &mut Vec<Percept>) {
        let pi = self.pi;
        for (g, e) in pi.elems.iter().enumerate() {
            if e.side != side || e.key == own { continue }
            let (up, down, posture) = self.gstat[g];
            let lim = if posture == Posture::Standing { k::FRIEND_RANGE_STANDING.v() } else { k::FRIEND_RANGE.v() };
            if !pi.elem_within(e, o, lim) { continue }
            // Heard (within FRIEND_HEAR_M of its edge) or seen: a sight line to its centre.
            let c = V2::new(e.cx, e.cy);
            if !pi.elem_within(e, o, k::FRIEND_HEAR_M.v()) {
                let eye = self.w.persons[o].eye(self.ground[o]);
                if line_of_sight(self.clr, &self.w.terrain, eye, c, self.w.terrain.ground(c), posture).is_none() { continue }
            }
            out.push(Percept::SawElement { unit: rb_core::UnitId(e.key - 1), pos: V2::new(e.cx, e.cy), extent_m: e.r, strength: up, down, posture });
        }
    }

    /// Friend percepts of observer `o`. The candidates are the comrades within FRIEND_RANGE
    /// (FRIEND_RANGE_STANDING for a man upright); each is perceived only through a sense
    /// (P3): heard within FRIEND_HEAR_M (presence and a fall, no cues), else seen (a sight
    /// line, light enough for his range, no screening smoke). A comrade out of sight and
    /// earshot gives no percept: his friend mark keeps its last position until he is seen,
    /// heard or reports. The reading (presence and cues) is refreshed at FRIEND_REFRESH_S
    /// (FRIEND_REFRESH_NEAR_S near or in the watched sector); between readings a comrade
    /// perceived at the last one is followed (position and fall current).
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn friend_pass(&self, o: usize, row: &mut rows::Row, eye: V3, qk_o: [(i32, i32); 3], po: u8, key_f: u64, element_eye: bool, fnear: &[(u32, f64)], los: &mut u64, out: &mut Vec<Percept>) {
        let (w, tg) = (self.w, self.tg);
        let obs = &w.persons[o];
        let me = tg[o];
        // "Toward" for a friend's motion: toward the enemy as this observer believes.
        // With no threat believed (none located, no fire in the last minute) there is no
        // direction to read his motion against: RelDir::None.
        let recent_fire = obs.belief.under_fire_at.is_some_and(|x| w.t - x < 60.0);
        let threat_ref = obs.belief.situation.main_threat().filter(|x| x.1.intensity > 0.1).map(|x| x.0)
            .or(obs.belief.threat_bearing.filter(|_| recent_fire));
        let toward = threat_ref.map_or(V2::ZERO, V2::from_angle);
        let watch_v = obs.watch.map(|(c, hw)| (V2::from_angle(c), if hw >= std::f64::consts::PI { -1.0 } else { hw.cos() }));
        for &(t, r2) in fnear {
            let t = t as usize;
            let tgt = &tg[t];
            let d = tgt.pos - me.pos;
            let r = r2.sqrt().max(0.5);
            // Attention on his bearing (sector test by dot product: no atan2 per pair).
            let in_sector = watch_v.is_some_and(|(u, ch)| d.dot(u) >= r * ch);
            let sec = match watch_v { Some(_) => if in_sector { k::ATT_IN_SECTOR.v() } else { k::ATT_OUT_SECTOR.v() }, None => k::ATT_ALL_ROUND.v() };
            let every = if in_sector || r <= k::FRIEND_NEAR_M.v() { k::FRIEND_REFRESH_NEAR_S.v() } else { k::FRIEND_REFRESH_S.v() };
            // Only the reading's time and sector are needed to decide (the presence and cues
            // are copied out only when reused).
            let reading = row.ix(t).and_then(|i| row.fcue.get(i));
            let (c_at, c_sec) = reading.map_or((f64::NAN, false), |c| (c.at, c.sec));
            // Attention moving onto him or away from him is a fresh look; so is a comrade
            // throwing (the throwing motion draws the eye, and a grenade must not go unseen).
            let salient = tgt.activity == Activity::Throwing;
            let refresh = c_at.is_nan() || w.t - c_at >= every - 1e-6 || c_sec != in_sector || salient;
            let (pres, cues) = if refresh {
                let (pres, cues) = self.friend_look(o, tgt, cues::attended(me.att * sec), row, t, r, eye, qk_o, po, toward, key_f, los, element_eye);
                // First reading: stagger the pair's refresh phase (ticks stay balanced).
                let at = if c_at.is_nan() { w.t - every * (((o + 3 * t) & 3) as f64 * 0.25) } else { w.t };
                let i = row.slot(t);
                row.fcue.store(i, FriendCue { at, sec: in_sector, pres, cues });
                (pres, cues)
            } else { reading.map_or((0, PersonCues::default()), |c| (c.pres, c.cues)) };
            if pres == 0 { continue }
            // Heard, not seen (docs/37 §1): placed where the ear puts him.
            let pos = if pres == 1 && self.snd.is_some() { heard_place(w, obs, d, r, key_f, t) } else { tgt.pos };
            let cues = PersonCues { aboard: tgt.aboard, ..cues };
            out.push(Percept::SawFriend { who: PersonId(t as u32), pos, down: tgt.down, cues });
            if refresh && cues.activity == Activity::Throwing {
                out.push(Percept::SawThrow { by: Sighted::Friend(PersonId(t as u32)), toward: tgt.pos + V2::from_angle(tgt.facing) * 20.0 });
            }
        }
    }

    /// One reading of friend `t` by the observer of `row`: how he perceives him (0 not at
    /// all, 1 heard, 2 seen; `FriendCue::pres`) and the cues he reads. Within FRIEND_HEAR_M
    /// he is heard whatever the sight line (presence only); seen, with cues, needs a sight
    /// line beyond FRIEND_TOUCH_M (re-traced at most every
    /// FRIEND_REFRESH_S), light for his range (`lit_ranges`, as for an enemy) and no
    /// screening smoke. An Element's leader (searching for its members, `Schedule::eyes`)
    /// reads a seen member's cues at full dwell (he knows his marching men).
    #[allow(clippy::too_many_arguments)]
    fn friend_look(&self, o: usize, tgt: &Tgt, att: f64, row: &mut rows::Row, t: usize, r: f64, eye: V3, qk_o: [(i32, i32); 3], po: u8, toward: V2, key_f: u64, los: &mut u64, element_eye: bool) -> (u8, PersonCues) {
        let (w, light) = (self.w, self.light);
        // With the physics (docs/37 §1, §8.1): his footfalls heard, or his shots (a report is
        // located by ear at any range the friend pass reaches).
        let heard = match self.snd { Some(s) => tgt.firing || s.heard(o, t, r).is_some(), None => r <= k::FRIEND_HEAR_M.v() };
        // (CO_RANKS_FELT, docs/41 §14.4: in the ranks of a formed body he knows the men of his
        // body round him, within CO_SHOCK_R_M, by touch, the gap that opens and their voices,
        // whatever the din and the sight line: their presence and their falls)
        let heard = heard || (k::CO_RANKS_FELT.v() >= 0.5 && r <= k::CO_SHOCK_R_M.v() && in_ranks_together(w, o, t));
        let unseen = |row: &mut rows::Row| { let i = row.slot(t); row.fdwell[i] = f64::NAN; (heard as u8, PersonCues::default()) };
        // (within arm's reach he is felt and seen whatever the trace says)
        if r > FRIEND_TOUCH_M {
            if lit_ranges(r, tgt.light).2 == 0.0 { return unseen(row) }
            if self.atm.active() && optics::view(optics::eye(), &self.atm, 1.0, r, 0.0).is_none() { return unseen(row) }
            let qlev: u8 = if r < 200.0 { 0 } else { 1 };
            let key = SightKey { o: qk_o[qlev as usize], t: tgt.qk[qlev as usize], po, pt: tgt.pc, q: qlev };
            let calls = self.calls;
            // A comrade's sight line is re-traced at most every FRIEND_REFRESH_S (perception
            // calls are 0.5 s apart), sooner only if it never was.
            let refresh_calls = (k::FRIEND_REFRESH_S.v() / 0.5).round() as u64;
            let tau = match row.ix(t).and_then(|i| row.sight[i]) {
                Some(e) if e.key == key || calls - e.call < refresh_calls => e.tau,
                _ => {
                    *los += 1;
                    let tau = line_of_sight(self.clr, &w.terrain, eye, tgt.pos, tgt.ground, tgt.posture);
                    let i = row.slot(t);
                    row.sight[i] = Some(SightEntry { key, tau, call: calls });
                    tau
                }
            };
            if tau.is_none() { return unseen(row) }
        }
        let mut ts = 1.0;
        if !w.smoke.is_empty() {
            // Smoke between comrades is re-read at the far-friend refresh (FRIEND_REFRESH_S).
            let c = row.ix(t).map_or_else(PairSmoke::default, |i| row.esmoke[i]);
            ts = if !c.ts.is_nan() && w.t - c.at < k::FRIEND_REFRESH_S.v() - 1e-6 && c.at >= self.smoke_born { c.ts as f64 } else {
                let aim = tgt.pos.with_z(tgt.ground + k::AIM_HEIGHT_FRAC.v() * tgt.posture.top_m());
                let x = self.smoke_ts(eye, aim);
                let i = row.slot(t);
                row.esmoke[i] = PairSmoke { ts: x as f32, at: w.t, ko: qk_o[0], kt: tgt.qk[0] };
                x
            };
            if ts < k::SMOKE_OPAQUE.v() { return unseen(row) }
        }
        if element_eye {
            let view = cues::View { att, scale: light * ts, flash: light * ts.sqrt(), dwell: f64::INFINITY };
            return (2, cues::read(tgt, r, &view, toward, || cues::normal(pair_draw(key_f, t), pair_draw(key_f ^ 1, t))))
        }
        let i = row.slot(t);
        let since = if row.fdwell[i].is_nan() { row.fdwell[i] = w.t; w.t } else { row.fdwell[i] };
        let view = cues::View { att, scale: light * ts, flash: light * ts.sqrt(), dwell: w.t - since };
        (2, cues::read(tgt, r, &view, toward, || cues::normal(pair_draw(key_f, t), pair_draw(key_f ^ 1, t))))
    }
}

impl HumanSenses {

    /// Fire seen as such: tracer lines (even with the shooter unseen) and strikes kicking up
    /// dust around a man (docs/04 §2.1 "Fire direction").
    fn fire_seen(&mut self, w: &World, stimuli: &[Stimulus], sched: &Schedule, out: &mut [Vec<Percept>]) {
        self.victims.clear();
        for s in stimuli {
            if let Stimulus::NearMiss { victim, .. } = *s { if !self.victims.contains(&victim) { self.victims.push(victim); } }
        }
        if self.tracers.is_empty() && self.victims.is_empty() { return }
        let mut slots = vec![(); threads_for(sched, self.n)];
        let mut event_rays = std::mem::take(&mut self.event_rays);
        if self.formation_perception { event_rays.resize_with(self.n, Default::default); }
        let mut rays = event_rays.chunks_mut(CHUNK);
        let chunks = out[..self.n].chunks_mut(CHUNK).map(|chunk| (chunk, rays.next())).enumerate();
        par::map(&mut slots, chunks, |_, (ci, (observers, mut rays))| {
            for (j, percepts) in observers.iter_mut().enumerate() {
                let o = ci * CHUNK + j;
                if w.persons[o].can_act() && sched.due(o) {
                    let rays = rays.as_deref_mut().map(|r| &mut r[j]);
                    self.fire_seen_by(w, o, rays, percepts);
                }
            }
        });
        self.event_rays = event_rays;
    }

    // For a dust strike, smoke shortens the visible range by exp(-depth).
    // Once depth exceeds ln(clear / distance), even a clear rest of the
    // path cannot rescue the observation. Use ln(x) <= x-1 and leave a
    // margin for rounding. Never use the shortened sum for a visible cue.
    #[inline]
    fn strike_depth_limit(opaque: f64, clear: f64, distance: f64) -> f64 {
        if distance <= 0.0 { opaque } else { opaque.min(clear / distance - 1.0 + 1e-9) }
    }

    // Observers own disjoint outputs. Each receives tracers and then strikes in emission order.
    fn fire_seen_by(&self, w: &World, o: usize, mut rays: Option<&mut clearance::RayMemo>, percepts: &mut Vec<Percept>) {
        let obs = &w.persons[o];
        let light = k::LIGHT_DAY.v();
        for &id in &self.tracers {
            let sh = id.0 as usize;
            if o == sh { continue }
            let tg = &self.tg[sh];
            let (from, to) = (tg.pos, tg.aim_pt);
            let class = tg.wclass;
            let (d, u) = rb_core::geom::point_segment(obs.pos, from, to);
            let near_pt = from.lerp(to, u);
            let f = cues::attended(self.tg[o].att * sector_factor(obs, (near_pt - obs.pos).angle()));
            let lim = k::CUE_TRACER_PERIPH_M.v() + (k::CUE_TRACER_M.v() - k::CUE_TRACER_PERIPH_M.v()) * f;
            if d > lim * light { continue }
            let mut scale = light;
            if !w.smoke.is_empty() {
                let ts = self.smoke_ts(w, obs.eye(self.ground[o]), near_pt.with_z(self.ground[sh] + 1.0));
                if ts < k::SMOKE_OPAQUE.v() { continue }
                scale *= ts.sqrt();
            }
            if d > lim * scale { continue }
            // Where the line starts is placed with an across-line error growing with range.
            let mut rng = Rng::stream(w.seed, &[tag::PERCEPTION, 0x7AC4, w.tick, o as u64, sh as u64]);
            let err = k::FIRE_BEARING_SD_TRACER.v() * obs.pos.dist(from) * rng.normal();
            let across = (to - from).norm().perp();
            percepts.push(Percept::SawFire { from: Some(from + across * err), toward: to, class });
        }
        let near2 = FRIEND_TOUCH_M.powi(2);
        for &id in &self.victims {
            let v = id.0 as usize;
            if o == v { continue }
            let vp = self.tg[v].pos;
            let dv = vp - obs.pos;
            let r2 = dv.len2();
            if r2 > k::CUE_STRIKES_M.v().powi(2) { continue }
            // Seen ground near him: a sight line to him known from the cache.
            let f = cues::attended(self.tg[o].att * sector_factor(obs, dv.angle()));
            let lim = k::CUE_STRIKES_PERIPH_M.v() + (k::CUE_STRIKES_M.v() - k::CUE_STRIKES_PERIPH_M.v()) * f;
            // A line that fails in clear air or is known to be blocked
            // by terrain never needs a walk through the smoke clouds.
            if r2 > (lim * light).powi(2) { continue }
            if r2 > near2 {
                let sight = if let Some(rays) = rays.as_deref_mut() {
                    let eye = obs.eye(self.ground[o]);
                    let end = vp.with_z(self.ground[v] + self.tg[v].posture.top_m());
                    rays.trace(eye, v, end, || self.clearance.sight(&w.terrain, eye, end, k::MIN_TRANSMITTANCE.v())).is_some()
                } else {
                    self.obs[o].row.ix(v).and_then(|i| self.obs[o].row.sight[i]).is_some_and(|e| e.tau.is_some())
                };
                if !sight { continue }
            }
            if !w.smoke.is_empty() {
                let stop = Self::strike_depth_limit(self.opaque_depth, lim * light, r2.sqrt());
                let ts = w.smoke_transmittance_on(obs.eye(self.ground[o]), vp.with_z(self.ground[v] + 0.3), &self.smoke_ix, stop);
                if ts < k::SMOKE_OPAQUE.v() || r2 > (lim * (light * ts)).powi(2) { continue }
            }
            percepts.push(Percept::SawFire { from: None, toward: vp, class: None });
        }
    }

    #[allow(clippy::needless_range_loop)]
    fn hearing(&mut self, w: &World, stimuli: &[Stimulus], sched: &Schedule, out: &mut [Vec<Percept>]) {
        self.shots.clear();
        for s in stimuli {
            if let Stimulus::Shot { shooter, from, class, db_1m } = *s {
                match self.shots.iter_mut().find(|x| x.shooter == shooter) {
                    Some(x) => if db_1m > x.db_1m { x.db_1m = db_1m },
                    None => {
                        // Emission time: the shooter's latest report in the noise field.
                        let t_emit = w.noise.recent.iter().rev()
                            .find(|x| x.source == Some(shooter) && x.kind == SoundKind::Shot && x.t <= w.t)
                            .map_or(w.t, |x| x.t);
                        self.shots.push(ShotSrc { shooter, from, class, db_1m, t_emit })
                    }
                }
            }
        }
        let n = self.n;
        let near_misses = stimuli.iter().any(|s| matches!(s, Stimulus::NearMiss { .. }));
        // Per listener: threshold rise, and the din index. The din is a 1-s average, so it is
        // refreshed when at least DIN_REFRESH_CALLS calls old (it costs one pass over the noise
        // field per listener).
        self.rise.clear();
        if !self.shots.is_empty() || near_misses {
            self.rise.extend(w.persons.iter().map(Self::threshold_rise_db));
            if self.din.len() != n || self.calls >= self.din_call + DIN_REFRESH_CALLS {
                self.din.clear();
                // Footsteps also need the impulsive level. Their cache
                // has an independent refresh phase, so share only if
                // it was computed for these listeners on this very pass.
                if k::HEAR_MOVE.v()!=0.0 && self.calls!=0 && self.snd.imp_call==self.calls && self.snd.mask.len()==n {
                    self.din.extend((0..n).map(|i| if w.persons[i].can_act() { self.snd.din(i) } else { 0.0 }));
                } else {
                    self.din.extend(w.persons.iter().map(|p| if p.can_act() { Self::din_index(w.noise.level_parts(p.pos, w.t).1) } else { 0.0 }));
                }
                self.din_call = self.calls;
            }
        }
        // SNR of each shot at each listener (NaN: not heard), by listener: [l * shots + si].
        let ns = self.shots.len();
        self.snr.clear();
        self.snr.resize(ns * n, f64::NAN);
        let (c, win) = (k::SOUND_SPEED.v(), k::IMPULSE_MASK_WINDOW_S.v());
        // Impulses that can arrive within the masking window of each shot at any listener:
        // |dt_emit| <= window + distance between the sources / c. Excludes the shot itself.
        self.others.resize_with(ns.max(self.others.len()), Vec::new);
        for (sh, others) in self.shots.iter().zip(self.others.iter_mut()) {
            others.clear();
            others.extend(w.noise.recent.iter().filter(|x| {
                matches!(x.kind, SoundKind::Shot | SoundKind::Explosion | SoundKind::Crack)
                    && !(x.source == Some(sh.shooter) && x.t == sh.t_emit)
                    && (x.t - sh.t_emit).abs() <= win + (x.pos - sh.from).len2().sqrt() / c
            }).map(|x| (x.pos, x.db_1m, x.t)));
        }
        if ns > 0 {
            // Listeners in fixed chunks on `par::threads()` threads; each hears the shots in
            // their order and writes only his own list and SNR row.
            let (shots, others, rise, din) = (&self.shots, &self.others, &self.rise, &self.din);
            let habituate = self.auditory_habituation;
            let mut slots = vec![(); threads_for(sched, n)];
            let chunks = out[..n].chunks_mut(CHUNK).zip(self.snr.chunks_mut(CHUNK * ns))
                .zip(self.obs[..n].chunks_mut(CHUNK)).enumerate();
            par::map(&mut slots, chunks, |_, (ci, ((outs, snrs), states))| {
                for (j, out) in outs.iter_mut().enumerate() {
                    let l = ci * CHUNK + j;
                    let lp = &w.persons[l];
                    if !lp.can_act() || !sched.active(l) { continue }
                    let state = &mut states[j];
                    let mut background = false;
                    let mut unplaced = None;
                    let focus = lp.belief.attention.as_deref().and_then(|a| a.active(w.t))
                        .filter(|_| sched.eyes(l) <= 1.0);
                    for (si, sh) in shots.iter().enumerate() {
                        if l == sh.shooter.0 as usize { continue }
                        let Some(snr) = Self::shot_snr(w, lp, rise[l], sh.from, sh.db_1m, sh.t_emit, &others[si]) else { continue };
                        snrs[j * ns + si] = snr;
                        let din = din[l];
                        let mut rng = Rng::stream(w.seed, &[tag::PERCEPTION, w.tick, l as u64]).fork(0x4845_0000 ^ sh.shooter.0 as u64);
                        let r = sh.from.dist(lp.pos).max(1.0);
                        let sd = Self::bearing_sd(lp, snr, din);
                        let bearing = (sh.from - lp.pos).angle() + rng.normal() * sd;
                        let range_est_m = r * (rng.normal() * k::range_est_ln_sd(r)).exp();
                        let e = experience(lp);
                        let pc = (k::CLASS_P_NOVICE.v() + (k::CLASS_P_VETERAN.v() - k::CLASS_P_NOVICE.v()) * e) * (1.0 - k::DIN_CLASS_K.v() * din);
                        let class = rng.chance(pc).then_some(sh.class);
                        // Ours or theirs: each side's weapons have their own sound (the MG 42's
                        // tearing burst against the BAR's or M1919's slower beat, the M1's
                        // semi-automatic cadence and clip ping against the bolt action's single
                        // shots); telling them apart by ear is a staple of memoirs of both sides.
                        // It is easier than naming the weapon (a man knows his own squad's rifles
                        // from months of hearing them), so a recognised class is always placed,
                        // and otherwise the side is told with the remaining chance of SIDE_P
                        // (novice..veteran, less in the din). Grade D.
                        let ps = (k::SIDE_P_NOVICE.v() + (k::SIDE_P_VETERAN.v() - k::SIDE_P_NOVICE.v()) * e) * (1.0 - k::DIN_CLASS_K.v() * din);
                        let told = class.is_some() || rng.chance(((ps - pc) / (1.0 - pc).max(1e-6)).clamp(0.0, 1.0));
                        let foe = told.then(|| w.persons[sh.shooter.0 as usize].side != lp.side);
                        let target = sh.shooter.0 as usize;
                        let key = (target<n && state.row.track(target).is_some()).then_some(ContactKey(sh.shooter.0));
                        state.listening.heard += 1;
                        // The SNR row above remains intact for the independent near-miss pass.
                        let cue = habituation::Cue { bearing, range:range_est_m, snr, class, foe };
                        if habituate && state.listening.familiar(w.t, cue, key.is_some(), lp.watch) {
                            background = true;
                            continue;
                        }
                        if let Some(f) = focus.filter(|&f| cue.unplaced(f, key.is_some(), lp.watch)) {
                            state.listening.unplaced += 1;
                            unplaced = Some(f.kind);
                            continue;
                        }
                        out.push(Percept::HeardShot { bearing, bearing_err: sd, range_est_m, class, key, foe });
                    }
                    if background { out.push(Percept::BackgroundFire); }
                    if let Some(during) = unplaced { out.push(Percept::UnplacedFire { at: w.t, during }); }
                }
            });
        }
        for (i, s) in stimuli.iter().enumerate() {
            match *s {
                Stimulus::NearMiss { shooter, victim, miss_m, supersonic, from } => {
                    let v = &w.persons[victim.0 as usize];
                    if !v.can_act() { continue }
                    // Outgoing fire: a comrade's round whose closest approach is at his muzzle (the
                    // man is beside or behind the shooter, so the round is travelling away from
                    // him) is his own side's fire going out, not fire at him (k::OUTGOING_SLACK_M).
                    let sh = &w.persons[shooter.0 as usize];
                    if sh.side == v.side && from.dist(v.pos) <= miss_m + k::OUTGOING_SLACK_M.v() { continue }
                    // In square (docs/22) every face fires outward, its rear ranks over its front
                    // ranks (Dundas): a ball of his own square is its fire going out, not fire at him.
                    if sh.side == v.side && v.nerve.in_square && sh.nerve.in_square { continue }
                    let mut rng = Rng::stream(w.seed, &[tag::PERCEPTION, w.tick, victim.0 as u64]).fork(0x4E4D_0000 ^ i as u64);
                    let vi = victim.0 as usize;
                    let heard = self.shots.iter().position(|x| x.shooter == shooter).map(|si| self.snr[vi * ns + si]).filter(|x| !x.is_nan());
                    let sd = match heard { Some(snr) => Some(Self::bearing_sd(v, snr, self.din[vi])), None if supersonic => Some(k::CRACK_BEARING_SD.v()), None => None };
                    let from_bearing = sd.map(|sd| (from - v.pos).angle() + rng.normal() * sd);
                    out[victim.0 as usize].push(Percept::NearMiss { miss_m, from_bearing, supersonic });
                }
                Stimulus::Hit { victim, region, .. } => {
                    if !w.persons[victim.0 as usize].body.dead { out[victim.0 as usize].push(Percept::Hit { region }); }
                }
                Stimulus::Blast { at, db_1m } => {
                    let r = k::BLAST_RANGE_M.v();
                    let far = if db_1m >= k::BURST_SHELL_DB.v() { 10f64.powf((db_1m - k::BURST_NOTICE_DB.v()) / 20.0) } else { 0.0 };
                    for (l, p) in w.persons.iter().enumerate() {
                        if !p.can_act() || !sched.active(l) { continue }
                        let d = p.pos.dist(at);
                        if d <= r { out[l].push(Percept::Blast { at, dist_m: d }); }
                        if d <= far { out[l].push(Percept::Burst { at }); }
                    }
                }
                Stimulus::Shot { .. } => {}
            }
        }
    }
}

impl SensesModel for HumanSenses {
    fn unplaced_count(&self) -> u64 {
        self.obs.iter().map(|o| o.listening.unplaced).sum()
    }

    fn hearing_counts(&self) -> (u64,u64) {
        self.obs.iter().fold((0,0), |(heard,background),o|
            (heard + o.listening.heard, background + o.listening.background))
    }

    fn perceive(&mut self, w: &World, stimuli: &[Stimulus], dt: f64, out: &mut Vec<Vec<Percept>>) {
        self.perceive_scheduled(w, stimuli, &Schedule::all(w.persons.len(), dt), out)
    }

    fn perceive_scheduled(&mut self, w: &World, stimuli: &[Stimulus], sched: &Schedule, out: &mut Vec<Vec<Percept>>) {
        let n = w.persons.len();
        self.ensure(n);
        let seen = (w.terrain.sight_version, w.terrain.walls.len());
        if seen != self.terrain_seen {
            self.terrain_seen = seen;
            self.clear_sight_cache();
        }
        out.resize_with(n, Vec::new);
        // A list restarts after the step that consumed it (its owner was due); a listening man's
        // list keeps what he heard since, for his next due step.
        for (i, v) in out.iter_mut().enumerate() {
            if self.was_due[i] || !sched.active(i) { v.clear(); }
            self.was_due[i] = sched.due(i);
        }
        // A canister landing invalidates the cached smoke of every pair.
        for c in &w.smoke { if c.emit_until > c.born && c.born > self.smoke_born { self.smoke_born = c.born; } }
        let mut pi = std::mem::take(&mut self.pairs);
        self.groups(w, sched, stimuli, &mut pi);
        self.ground.clear();
        // Base of each body: the ground, or the floor / fire step of his excavation (core
        // `World::body_base`), so eyes and silhouettes in a hole sit lower. Cached per man
        // until he moves or changes posture (same values); not refreshed for a man in a group
        // no one reads man by man (`groups`).
        self.body.resize(n, (V2::new(f64::NAN, f64::NAN), 0, 0.0, 1.0, 0));
        for (i, p) in w.persons.iter().enumerate() {
            if self.needed(&pi, i) != NEED_FULL { self.ground.push(self.body[i].2); continue }
            let pc = posture_code(p.posture) | if p.is_casualty() { 4 } else { 0 };
            let c = &mut self.body[i];
            if c.0 != p.pos || c.1 != pc { *c = (p.pos, pc, w.body_base(p), w.exposed_fraction(p), excavation_ix(&w.terrain, p.pos)); }
            self.ground.push(c.2);
        }
        w.index_smoke(&mut self.smoke_ix);
        self.opaque_depth = -k::SMOKE_OPAQUE.v().ln() + 1e-4;
        self.calls += 1;
        if k::HEAR_MOVE.v() != 0.0 { self.snd.prepare(w, self.calls, |i| Self::threshold_rise_db(&w.persons[i])); }
        self.vision(w, stimuli, sched, &mut pi, out);
        self.pairs = pi;
        self.fire_seen(w, stimuli, sched, out);
        self.hearing(w, stimuli, sched, out);
        self.thrown(w, sched, out);
    }

    fn integrate(&mut self, w: &mut World, percepts: &[Vec<Percept>], inbox: &[Vec<Received>], dt: f64) {
        self.integrate_scheduled(w, percepts, inbox, &Schedule::all(w.persons.len(), dt))
    }

    fn integrate_scheduled(&mut self, w: &mut World, percepts: &[Vec<Percept>], inbox: &[Vec<Received>], sched: &Schedule) {
        for e in self.pending.drain(..) { w.log.push(e); }
        let threads = threads_for(sched, w.persons.len());
        if self.iscratch.len() < threads { self.iscratch.resize_with(threads, Default::default); }
        integrate::integrate(w, percepts, inbox, sched, &mut self.next_key, &mut self.iscratch[..threads]);
        // How far each man's senses reach (docs/37 §4), for doctrine: only with a switch on.
        let (hear, canopy) = (k::HEAR_MOVE.v() != 0.0, k::CANOPY_LIGHT.v() != 0.0);
        if hear || canopy {
            let hear_ok = hear && self.snd.mask.len() == w.persons.len();
            let reach: Vec<Option<rb_core::belief::Reach>> = w.persons.iter().enumerate().map(|(i, p)| {
                if !sched.due(i) || !p.can_act() { return None }
                let sight_m = k::MAX_VISUAL_RANGE.v() * light_on(w, p, false).min(1.0);
                let hear_m = if hear_ok { sound::range_m(k::MOVE_WALK_DB_1M.v(), self.snd.mask[i], k::HEAR_SNR_STILL_DB.v(), self.snd.foliage[i]) } else { k::FRIEND_HEAR_M.v() };
                Some(rb_core::belief::Reach { sight_m, hear_m, at: w.t })
            }).collect();
            for (p, r) in w.persons.iter_mut().zip(reach) { if r.is_some() { p.belief.reach = r; } }
        }
    }
}

/// Both men of one side in the ranks of formed bodies (`Unit::close_order`, neither out of his
/// ranks): the files of the next company are as near as his own.
fn in_ranks_together(w: &World, o: usize, t: usize) -> bool {
    let (a, b) = (&w.persons[o], &w.persons[t]);
    let formed = |u: rb_core::UnitId| w.units.get(u.0 as usize).is_some_and(|u| u.close_order);
    a.side == b.side && !a.nerve.out_of_ranks && !b.nerve.out_of_ranks && formed(a.unit) && formed(b.unit)
}

