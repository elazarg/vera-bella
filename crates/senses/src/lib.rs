//! rb-senses: human perception (sight, hearing), belief maintenance and nerve
//! (suppression, stress, state). Implements `rb_core::ports::SensesModel`.
//!
//! See docs/02-platoon.md sections 3.2 and 3.5. Constants with provenance are in [`params`].
pub mod params;
mod integrate;
mod clearance;

#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod tests;

use params as k;
use rb_core::belief::ContactKey;
use rb_core::data::WeaponClass;
use rb_core::events::Event;
use rb_core::geom::angle_diff;
use rb_core::person::{NerveState, Pace, Person, Posture};
use rb_core::ports::{Percept, SensesModel, Stimulus};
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
    side: rb_core::Side,
    present: bool,
    down: bool,
    /// Effective posture (down = prone) and its code.
    posture: Posture,
    pc: u8,
    friend_lim2: f64,
    firing: bool,
    /// Target factor (motion, signature, fieldcraft).
    tf: f64,
    /// Attention base as an observer.
    att: f64,
    ground: f64,
    /// Weapon class carried, and whether it is an MG set up on its bipod (prone, still).
    wclass: Option<WeaponClass>,
    deployed: bool,
    /// Position quantized for the sight cache at levels 0, 1, 2 (cells 2, 4, 8 m).
    qk: [(i32, i32); 3],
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
    n: usize,
    /// n*n, index observer*n + target.
    tracks: Vec<Option<Track>>,
    /// n*n sight cache.
    sight: Vec<Option<SightEntry>>,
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
    others: Vec<(V2, f64, Time)>,
    /// Detection events waiting to be written in `integrate`.
    pending: Vec<Event>,
    /// Counter for synthetic contact keys (heard-only and reported contacts).
    next_key: u32,
    /// Terrain fingerprint (wall count) the sight cache was built against.
    walls_seen: usize,
    clearance: clearance::Clearance,
    /// Number of perceive calls (staggers sight re-validation of tracked pairs).
    calls: u64,
    /// Diagnostics: sight-line computations requested.
    pub(crate) los_queries: u64,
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

/// Transmittance of the sight line to the top of the target's silhouette, or None if there is
/// no usable line of sight.
///
/// Only the top point is needed: any line from the same eye to a lower point of the same target
/// lies below it at every sample, so it is blocked wherever the top line is, and inside
/// vegetation or a hedge wherever the top line is. It can never be clearer.
fn line_of_sight(clr: &mut clearance::Clearance, terrain: &Terrain, eye: V3, pos: V2, ground: f64, posture: Posture) -> Option<f64> {
    clr.sight(terrain, eye, pos.with_z(ground + posture.top_m()), k::MIN_TRANSMITTANCE.v())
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
fn target_factor(w: &World, tgt: &Person, down: bool) -> f64 {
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
    k::LAMBDA0.v() * size_response(posture, r) * tau * target_factor(w, tgt, down) * attention_base(obs) * sector_factor(obs, bearing)
}

impl HumanSenses {
    pub fn new() -> Self { Self::default() }

    /// Is `observer` currently visually tracking `target`?
    pub fn is_tracking(&self, observer: PersonId, target: PersonId) -> bool {
        let (o, t) = (observer.0 as usize, target.0 as usize);
        o < self.n && t < self.n && self.tracks[o * self.n + t].is_some()
    }

    /// Forget all cached sight lines (call after terrain changes other than adding walls;
    /// a change in wall count is detected automatically).
    pub fn clear_sight_cache(&mut self) {
        for e in self.sight.iter_mut() { *e = None; }
        self.clearance.invalidate();
    }

    fn ensure(&mut self, n: usize) {
        if n != self.n {
            // Rebuild preserving entries for indices that survive.
            let mut tracks = vec![None; n * n];
            let mut sight = vec![None; n * n];
            let m = self.n.min(n);
            for o in 0..m { for t in 0..m {
                tracks[o * n + t] = self.tracks[o * self.n + t];
                sight[o * n + t] = self.sight[o * self.n + t];
            } }
            self.tracks = tracks;
            self.sight = sight;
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
        if snr < 10.0 { sd * k::BEARING_LOW_SNR.v() } else { sd }
    }

    #[allow(clippy::needless_range_loop)] // o, t index several parallel n*n tables
    fn vision(&mut self, w: &World, dt: f64, out: &mut [Vec<Percept>]) {
        let n = self.n;
        let max2 = k::MAX_VISUAL_RANGE.v().powi(2);
        let sig_win = k::SIGNATURE_WINDOW_S.v();
        // Per-person precomputation (reused buffers, no allocation in steady state).
        self.tg.clear();
        for (i, p) in w.persons.iter().enumerate() {
            let down = p.is_casualty();
            let posture = if down { Posture::Prone } else { p.posture };
            let wclass = weapon_class(w, p);
            let bipod = wclass.is_some_and(|c| matches!(c, WeaponClass::Lmg | WeaponClass::Gpmg))
                || p.kit.weapon.as_ref().and_then(|ws| w.catalogue.weapons.get(ws.ty.0 as usize)).is_some_and(|t| t.bipod);
            self.tg.push(Tgt {
                pos: p.pos,
                side: p.side,
                present: !p.out_of_action,
                down,
                posture,
                pc: posture_code(posture),
                friend_lim2: if !down && p.posture == Posture::Standing { k::FRIEND_RANGE_STANDING.v().powi(2) } else { k::FRIEND_RANGE.v().powi(2) },
                firing: !down && w.t - p.last_shot_t <= sig_win,
                tf: target_factor(w, p, down),
                att: if p.can_act() { attention_base(p) } else { 0.0 },
                ground: self.ground[i],
                wclass,
                deployed: bipod && !down && p.posture == Posture::Prone && !p.moving(),
                qk: [quant(p.pos, 0.5), quant(p.pos, 0.25), quant(p.pos, 0.125)],
            });
        }
        let l0 = k::LAMBDA0.v();
        let floor = k::POS_ERR_TRACK_FLOOR.v();
        // Taken out of self for the loop, so targets are read by reference while the track and
        // sight tables are written.
        let tg = std::mem::take(&mut self.tg);
        for o in 0..n {
            let obs = &w.persons[o];
            let row = o * n;
            if !obs.can_act() {
                for t in 0..n { self.tracks[row + t] = None; }
                continue;
            }
            // Counter-based draw per pair (common random numbers: a pair's draw does not depend on
            // which other pairs were evaluated), made only for enemy pairs.
            let key_o = Rng::stream(w.seed, &[tag::PERCEPTION, w.tick, o as u64]).u64();
            let eye = obs.eye(self.ground[o]);
            let att_o = tg[o].att;
            let qk_o = tg[o].qk;
            let po = posture_code(obs.posture);
            for t in 0..n {
                let idx = row + t;
                let tgt = &tg[t];
                if t == o || !tgt.present { self.tracks[idx] = None; continue }
                let d = tgt.pos - obs.pos;
                let r2 = d.len2();
                let down = tgt.down;
                if tgt.side == obs.side {
                    if r2 <= tgt.friend_lim2 { out[o].push(Percept::SawFriend { who: PersonId(t as u32), pos: tgt.pos, down }); }
                    continue;
                }
                if r2 > max2 { self.tracks[idx] = None; continue }
                let u = pair_draw(key_o, t);
                let r = r2.sqrt().max(0.5);
                let posture = tgt.posture;
                let tracked = self.tracks[idx].is_some();
                // Upper bound of the hazard (transmittance 1): if the draw fails even that,
                // no sight line is needed. Exact, since transmittance <= 1.
                let lam_max = if tracked { 0.0 } else {
                    let sector = if obs.watch.is_some() { sector_factor(obs, d.angle()) } else { k::ATT_ALL_ROUND.v() };
                    l0 * size_response(posture, r) * tgt.tf * att_o * sector
                };
                if !tracked && fails(u, lam_max * dt) { continue }
                // Sight line, cached on positions quantized to 2 m (coarser at long range).
                let qlev: u8 = if r < 200.0 { 0 } else if r < 400.0 { 1 } else { 2 };
                let key = SightKey { o: qk_o[qlev as usize], t: tgt.qk[qlev as usize], po, pt: tgt.pc, q: qlev };
                // A pair whose key changed is re-validated at most every STALE_CALLS calls (a
                // sight line may lag by one perception step), halving sight queries for movers.
                let calls = self.calls;
                let stale = if r < 200.0 { STALE_CALLS } else if r < 400.0 { STALE_CALLS + 1 } else { STALE_CALLS + 2 };
                let tau = match self.sight[idx] {
                    Some(e) if e.key == key || calls - e.call < stale => e.tau,
                    _ => {
                        self.los_queries += 1;
                        let tau = line_of_sight(&mut self.clearance, &w.terrain, eye, tgt.pos, tgt.ground, posture);
                        self.sight[idx] = Some(SightEntry { key, tau, call: calls });
                        tau
                    }
                };
                let Some(mut tau) = tau else {
                    // A tracked man who drops out of sight as he falls hit is seen to go down: the
                    // observer was watching him (P4: perceived, not omniscient — a man who ducks
                    // unhurt is merely lost from view).
                    if tracked && down {
                        let err = k::POS_ERR_BASE_M.v() + k::POS_ERR_RANGE_FRAC.v() * r;
                        out[o].push(Percept::Saw { key: ContactKey(t as u32), pos: tgt.pos, err_m: err, side: None, posture, firing: false, down: true, class: None });
                    }
                    self.tracks[idx] = None;
                    continue
                };
                // Smoke is never cached: clouds drift and grow every step.
                if !w.smoke.is_empty() {
                    let aim = tgt.pos.with_z(tgt.ground + k::AIM_HEIGHT_FRAC.v() * posture.top_m());
                    let ts = w.smoke_transmittance(eye, aim);
                    if ts < k::SMOKE_OPAQUE.v() { self.tracks[idx] = None; continue }
                    // A muzzle flash is a bright point source: it loses only intensity, whereas a
                    // man's contrast is also washed out by light scattered in the smoke.
                    tau *= if tgt.firing { ts.sqrt() } else { ts };
                    if tau <= k::MIN_TRANSMITTANCE.v() { self.tracks[idx] = None; continue }
                }
                if !tracked {
                    if fails(u, lam_max * tau * dt) { continue }
                    let mut b = Rng::stream(w.seed, &[tag::PERCEPTION, 0xB1A5, o as u64, t as u64, w.tick]);
                    self.tracks[idx] = Some(Track { since: w.t, bias: (b.normal(), b.normal()) });
                    self.pending.push(Event::Detected { t: w.t, observer: obs.id, target: PersonId(t as u32), range_m: r });
                }
                let tr = self.tracks[idx].unwrap();
                let dur = w.t - tr.since;
                let err = (k::POS_ERR_BASE_M.v() + k::POS_ERR_RANGE_FRAC.v() * r) * (floor + (1.0 - floor) * (-dur / k::TRACK_TAU_S.v()).exp());
                // Persistent placement bias of this track, shrinking with observation time.
                let s = err * std::f64::consts::FRAC_1_SQRT_2;
                let pos = tgt.pos + V2::new(tr.bias.0 * s, tr.bias.1 * s);
                let firing = tgt.firing;
                let side = if r < k::IDENT_RANGE.v() {
                    Some(tgt.side)
                } else if firing {
                    let reference = obs.belief.threat_bearing.or(obs.watch.map(|x| x.0)).unwrap_or(obs.facing);
                    (angle_diff(d.angle(), reference).abs() < k::ENEMY_CONE_RAD.v()).then_some(tgt.side)
                } else { None };
                let class = sight_class(tgt, r);
                out[o].push(Percept::Saw { key: ContactKey(t as u32), pos, err_m: err, side, posture, firing, down, class });
            }
        }
        self.tg = tg;
    }

    #[allow(clippy::needless_range_loop)]
    fn hearing(&mut self, w: &World, stimuli: &[Stimulus], out: &mut [Vec<Percept>]) {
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
                self.din.extend(w.persons.iter().map(|p| if p.can_act() { Self::din_index(w.noise.level_parts(p.pos, w.t).1) } else { 0.0 }));
                self.din_call = self.calls;
            }
        }
        // SNR of each shot at each listener (NaN: not heard).
        self.snr.clear();
        self.snr.resize(self.shots.len() * n, f64::NAN);
        let ln_f = k::RANGE_EST_FACTOR.v().ln();
        let (c, win) = (k::SOUND_SPEED.v(), k::IMPULSE_MASK_WINDOW_S.v());
        for si in 0..self.shots.len() {
            let sh = self.shots[si];
            // Impulses that can arrive within the masking window of this shot at any listener:
            // |dt_emit| <= window + distance between the sources / c. Excludes the shot itself.
            self.others.clear();
            self.others.extend(w.noise.recent.iter().filter(|x| {
                matches!(x.kind, SoundKind::Shot | SoundKind::Explosion | SoundKind::Crack)
                    && !(x.source == Some(sh.shooter) && x.t == sh.t_emit)
                    && (x.t - sh.t_emit).abs() <= win + (x.pos - sh.from).len2().sqrt() / c
            }).map(|x| (x.pos, x.db_1m, x.t)));
            for l in 0..n {
                let lp = &w.persons[l];
                if l == sh.shooter.0 as usize || !lp.can_act() { continue }
                let Some(snr) = Self::shot_snr(w, lp, self.rise[l], sh.from, sh.db_1m, sh.t_emit, &self.others) else { continue };
                self.snr[si * n + l] = snr;
                let din = self.din[l];
                let mut rng = Rng::stream(w.seed, &[tag::PERCEPTION, w.tick, l as u64]).fork(0x4845_0000 ^ sh.shooter.0 as u64);
                let r = sh.from.dist(lp.pos).max(1.0);
                let sd = Self::bearing_sd(lp, snr, din);
                let bearing = (sh.from - lp.pos).angle() + rng.normal() * sd;
                let range_est_m = r * (rng.normal() * ln_f).exp();
                let e = experience(lp);
                let pc = (k::CLASS_P_NOVICE.v() + (k::CLASS_P_VETERAN.v() - k::CLASS_P_NOVICE.v()) * e) * (1.0 - k::DIN_CLASS_K.v() * din);
                let class = rng.chance(pc).then_some(sh.class);
                let key = self.is_tracking(lp.id, sh.shooter).then_some(ContactKey(sh.shooter.0));
                out[l].push(Percept::HeardShot { bearing, bearing_err: sd, range_est_m, class, key });
            }
        }
        for (i, s) in stimuli.iter().enumerate() {
            match *s {
                Stimulus::NearMiss { shooter, victim, miss_m, supersonic, from } => {
                    let v = &w.persons[victim.0 as usize];
                    if !v.can_act() { continue }
                    let mut rng = Rng::stream(w.seed, &[tag::PERCEPTION, w.tick, victim.0 as u64]).fork(0x4E4D_0000 ^ i as u64);
                    let vi = victim.0 as usize;
                    let heard = self.shots.iter().position(|x| x.shooter == shooter).map(|si| self.snr[si * n + vi]).filter(|x| !x.is_nan());
                    let sd = match heard { Some(snr) => Some(Self::bearing_sd(v, snr, self.din[vi])), None if supersonic => Some(k::CRACK_BEARING_SD.v()), None => None };
                    let from_bearing = sd.map(|sd| (from - v.pos).angle() + rng.normal() * sd);
                    out[victim.0 as usize].push(Percept::NearMiss { miss_m, from_bearing, supersonic });
                }
                Stimulus::Hit { victim, region, .. } => {
                    if !w.persons[victim.0 as usize].body.dead { out[victim.0 as usize].push(Percept::Hit { region }); }
                }
                Stimulus::Blast { at, .. } => {
                    let r = k::BLAST_RANGE_M.v();
                    for (l, p) in w.persons.iter().enumerate() {
                        if !p.can_act() { continue }
                        let d = p.pos.dist(at);
                        if d <= r { out[l].push(Percept::Blast { at, dist_m: d }); }
                    }
                }
                Stimulus::Shot { .. } => {}
            }
        }
    }
}

impl SensesModel for HumanSenses {
    fn perceive(&mut self, w: &World, stimuli: &[Stimulus], dt: f64, out: &mut Vec<Vec<Percept>>) {
        let n = w.persons.len();
        self.ensure(n);
        if w.terrain.walls.len() != self.walls_seen {
            self.walls_seen = w.terrain.walls.len();
            self.clear_sight_cache();
        }
        out.resize_with(n, Vec::new);
        for v in out.iter_mut() { v.clear(); }
        self.ground.clear();
        self.ground.extend(w.persons.iter().map(|p| w.terrain.ground(p.pos)));
        self.calls += 1;
        self.vision(w, dt, out);
        self.hearing(w, stimuli, out);
    }

    fn integrate(&mut self, w: &mut World, percepts: &[Vec<Percept>], inbox: &[Vec<Received>], dt: f64) {
        for e in self.pending.drain(..) { w.log.push(e); }
        integrate::integrate(w, percepts, inbox, dt, &mut self.next_key);
    }
}
