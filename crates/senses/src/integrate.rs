//! Belief update and nerve dynamics.
use crate::params as k;
use crate::SYNTH_KEY_BASE;
use rb_core::belief::{Belief, Contact, ContactKey, ContactSource, ElementMark, FriendMark, FriendStatus, IncomingMark};
use rb_core::c2::{Addressee, Content, Received, Report};
use rb_core::events::Event;
use rb_core::person::{NerveState, Person};
use rb_core::ports::Percept;
use rb_core::{PersonId, Time, World, V2};
use crate::situation::Noticed;
#[path = "close_nerve.rs"]
pub(crate) mod close_nerve;

/// What the belief step tells the nerve step.
#[derive(Default)]
struct Cues {
    hostile_fire_near: bool,
    hit: bool,
    isolated: bool,
    /// Friends he saw fall this step within CO_SHOCK_R_M, and the share of the friends he saw
    /// there who are fleeing (read only in close order).
    friends_fell_near: u32,
    friends_fleeing: f64,
    /// Share of the friends he saw within ROUT_SEE_R_M who are fleeing (routed and on the move):
    /// the contagion of flight that drives a rout (docs/10).
    friends_routing: f64,
}

#[derive(Default)]
struct FlightCount {
    seen: u32,
    fleeing: u32,
}

impl FlightCount {
    fn observe(&mut self, fleeing: bool) {
        self.seen += 1;
        self.fleeing += u32::from(fleeing);
    }

    fn fraction(&self) -> f64 {
        if self.seen == 0 { 0.0 } else { self.fleeing as f64 / self.seen as f64 }
    }
}

/// Context about a person's surroundings read from the world before mutating them.
struct Ctx {
    /// Rallying weight (leadership, halved if the leader is pinned himself) of the best leader
    /// close enough to be seen and heard, if any.
    leader_near: Option<f64>,
    cohesion: f64,
    proficiency: f64,
    /// Behind a parapet facing the threat (foxhole, bank, wall), within reach.
    protected: bool,
    /// His unit is a formed body in close order (`Unit::close_order`) and he is in its ranks
    /// (not dispersed to cover: `Nerve::out_of_ranks`).
    close_order: bool,
    /// He is on a horse (docs/22): no fear of horsemen as a man on foot's.
    mounted: bool,
}

/// Synthetic keys made during the parallel belief step are placeholders: the man's own count
/// above PLACEHOLDER (in the synthetic half), renumbered from the global counter afterwards,
/// men in index order and each man's keys in the order he made them (`assign_keys`): the keys
/// the sequential step gave. No key made in a step is compared with another within that step
/// (percepts carry person keys; reports and heard shots are associated by position), so the
/// placeholders change nothing but the numbers, which are then those of the sequential step.
const PLACEHOLDER: u32 = 0x7FF0_0000;

fn new_key(made: &mut u32) -> ContactKey {
    assert!(*made < SYNTH_KEY_BASE - PLACEHOLDER, "too many synthetic contact keys in one step");
    let k = ContactKey(SYNTH_KEY_BASE | (PLACEHOLDER + *made));
    *made += 1;
    k
}

/// Replace man `p`'s `made` placeholder keys by global ones from `next` (as the sequential
/// counter: SYNTH_KEY_BASE | next, next + 1, ...).
fn assign_keys(p: &mut Person, made: u32, next: &mut u32) {
    assert!(*next & !SYNTH_KEY_BASE < PLACEHOLDER, "synthetic contact keys exhausted");
    let base = *next;
    for c in p.belief.contacts.iter_mut() {
        let v = c.key.0 & !SYNTH_KEY_BASE;
        if c.key.0 & SYNTH_KEY_BASE != 0 && v >= PLACEHOLDER {
            c.key = ContactKey(SYNTH_KEY_BASE | (base.wrapping_add(v - PLACEHOLDER) & !SYNTH_KEY_BASE));
        }
    }
    *next = base.wrapping_add(made);
}

/// Position of the first contact keyed `key` (as `contacts.iter().position`), through the
/// scratch index for person keys.
#[inline]
fn contact_ix(cidx: &[u32], contacts: &[Contact], key: ContactKey) -> Option<usize> {
    match cidx.get(key.0 as usize) {
        Some(&i) => (i != u32::MAX).then_some(i as usize),
        None => contacts.iter().position(|c| c.key == key),
    }
}

/// Inverse-variance fusion of two position estimates (1-sd radii).
fn fuse(p1: V2, e1: f64, p2: V2, e2: f64) -> (V2, f64) {
    let w1 = 1.0 / (e1 * e1).max(1e-6);
    let w2 = 1.0 / (e2 * e2).max(1e-6);
    let s = w1 + w2;
    (p1 * (w1 / s) + p2 * (w2 / s), (1.0 / s).sqrt())
}

// A volley can trigger millions of these comparisons. Reject only
// impossible associations before the exact log-range and bearing tests.
// |ln(a/b)| >= 2 |a-b|/(a+b) for positive a,b, and cos(x) >= 1-x²/2.
// Leave a wide rounding margin and use the original test near the edge.
#[inline]
fn outside_sound(d: V2, distance: f64, r: f64, axis: V2, z: f64, sl: f64, sa: f64, u: f64) -> bool {
    let rf = distance.max(1.0);
    let z2 = z*z;
    let delta = rf-r;
    let sum = rf+r;
    let range = z2*(sl*sl+u*u).max(1e-12);
    if 4.0*delta*delta > (range+1e-9)*sum*sum { return true; }
    let ua = u.min(1.4);
    let angle = z2*(sa*sa+ua*ua).max(1e-12);
    d.dot(axis) < distance*(1.0-0.5*angle-1e-9)
}

#[test]
fn fast_sound_rejections_leave_borderline_marks_for_the_original_tests() {
    let (sl,sa) = (0.17_f64, 0.08_f64);
    for bearing in [-3.12_f64, -0.35, 0.0, 2.56] {
        let axis = V2::from_angle(bearing);
        for r in [1.0, 3.0, 125.0, 2400.0] {
            for u in [0.0_f64, 0.05, 0.6, 3.5] {
                for z in [0.01, 1.0, 2.5, 3.0] {
                    let (dr,da) = (z * sl.hypot(u), z * sa.hypot(u.min(1.4)));
                    for a in [-1.001, -1.0, -0.9999999999, 0.0, 0.9999999999, 1.0, 2.0] {
                        for f in [-2.0, -1.0, -0.9999999999, 0.0, 0.9999999999, 1.0, 1.1] {
                            let d = V2::from_angle(bearing+a*da) * (r*(f*dr).exp());
                            if outside_sound(d,d.len(),r,axis,z,sl,sa,u) {
                                assert!((d.len().max(1.0)/r).ln().abs() >= dr
                                    || rb_core::geom::angle_diff(d.angle(), bearing).abs() >= da);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Is a shot heard at `bearing` (1-sd `bearing_err`), range by ear `r`, from where his own men
/// are known to be? A friend mark, or a friendly group's mark, seen within FRIEND_SHOT_AGE_S,
/// within FRIEND_SHOT_Z sd in bearing and in log-range, the sd widened by the uncertainty of the
/// mark's position (FRIEND_SLACK_M plus walking since it was seen, plus a group's extent) seen
/// from him. A test at 2 sd without the mark's own uncertainty (it was) let ~5 % of a close
/// neighbour's shots through as hostile, and they were fused into a "contact" beside the man,
/// who then faced and reported it. In polar terms, because the range error is a factor: a test
/// on the Cartesian distance takes every friend beside him for the source of a far shot.
pub(crate) fn friends_there(b: &Belief, me: V2, bearing: f64, bearing_err: f64, r: f64, t: Time) -> bool {
    let (age, z) = (k::FRIEND_SHOT_AGE_S.v(), k::FRIEND_SHOT_Z.v());
    let sl = k::range_est_ln_sd(r);
    let axis = V2::from_angle(bearing);
    let at = |p: V2, seen: Time, extent: f64| {
        let d = p - me;
        let distance = d.len();
        let rf = distance.max(1.0);
        let u = (k::FRIEND_SLACK_M.v() + k::AGE_ERR_RATE.v() * (t - seen).max(0.0) + extent) / rf;
        if outside_sound(d,distance,r,axis,z,sl,bearing_err,u) { return false; }
        (rf / r).ln().abs() < z * sl.hypot(u) && rb_core::geom::angle_diff(d.angle(), bearing).abs() < z * bearing_err.hypot(u.min(1.4))
    };
    b.friends.iter().any(|f| t - f.at < age && f.status != FriendStatus::Down && at(f.pos, f.at, 0.0))
        || b.elements.iter().any(|e| t - e.at < age && at(e.pos, e.at, e.extent_m))
}

/// Fuse a shot heard at `bearing` (1-sd `bearing_err`, rad), range by ear `r`, into a believed
/// position `pos` (RMS radial error `err`), in bearing and log-range from the listener at `me`.
/// The believed position's error is split evenly between the two (err / (rc sqrt 2) each). The
/// shot's errors are what they are in those terms (bearing normal, range log-normal), so the
/// result is unbiased; averaging the shots' Cartesian points (it was) pulled the fix toward the
/// listener (points scattered round an arc average inside it) while its error shrank as 1/sqrt n:
/// 470 m fire became a confident "contact" 120 m out, which men faced and reported.
fn fuse_heard(me: V2, pos: V2, err: f64, bearing: f64, bearing_err: f64, r: f64) -> (V2, f64) {
    let d = pos - me;
    let rc = d.len().max(1.0);
    let sc = (err / (rc * std::f64::consts::SQRT_2)).max(1e-6);
    let (sa_c, sa_s) = (sc.min(1.4), bearing_err.clamp(1e-6, 1.4));
    let wa = sa_c * sa_c / (sa_c * sa_c + sa_s * sa_s);
    let a = d.angle() + rb_core::geom::angle_diff(bearing, d.angle()) * wa;
    let sa = (sa_c * sa_c * sa_s * sa_s / (sa_c * sa_c + sa_s * sa_s)).sqrt();
    let sl_s = k::range_est_ln_sd(r).max(1e-6);
    let wl = sc * sc / (sc * sc + sl_s * sl_s);
    let lr = rc.ln() + (r.max(1.0).ln() - rc.ln()) * wl;
    let sl = (sc * sc * sl_s * sl_s / (sc * sc + sl_s * sl_s)).sqrt();
    let rf = lr.exp();
    (me + V2::from_angle(a) * rf, rf * sa.hypot(sl))
}

/// The hostile (or unknown) contact a sound heard at `bearing` (1-sd `bearing_err`), range by ear
/// `r`, is most consistent with, in bearing and log-range from him (the axes its errors live on:
/// bearing normal, range a factor), each sd widened by the contact's own error (split evenly
/// between the two): within HEARD_ASSOC_Z (chi with 2 degrees of freedom; a calibrated pair
/// passes ~99 %), the closest. A Cartesian gate split one source's shots by range into several
/// contacts, the short ones confident and wrong.
fn heard_assoc(b: &Belief, my_side: rb_core::Side, me: V2, bearing: f64, bearing_err: f64, r: f64) -> Option<usize> {
    let sl = k::range_est_ln_sd(r);
    let mut best: Option<(usize, f64)> = None;
    let axis = V2::from_angle(bearing);
    for (j, c) in b.contacts.iter().enumerate() {
        if c.side == Some(my_side) || c.down { continue }
        let d = c.pos - me;
        let distance = d.len();
        let rc = distance.max(1.0);
        let sc = c.err_m / (rc * std::f64::consts::SQRT_2);
        let limit = best.map_or(k::HEARD_ASSOC_Z.v(), |(_,z)| z);
        if outside_sound(d,distance,r,axis,limit,sl,bearing_err.min(1.4),sc) { continue; }
        let zl = (rc / r).ln() / sl.hypot(sc).max(1e-6);
        // z >= |zl| (hypot is never below either argument): a contact out
        // of the gate in log-range alone needs no bearing (atan2).
        if zl.abs() >= k::HEARD_ASSOC_Z.v() { continue }
        let za = rb_core::geom::angle_diff(d.angle(), bearing) / bearing_err.min(1.4).hypot(sc.min(1.4)).max(1e-6);
        let z = za.hypot(zl);
        if z < k::HEARD_ASSOC_Z.v() && best.is_none_or(|(_, bz)| z < bz) { best = Some((j, z)); }
    }
    best.map(|(j, _)| j)
}

/// Someone heard but not seen (docs/37 §1-2): a man moving (`HeardMove`) or a voice of the other
/// side, at `bearing` (1-sd `bearing_err`), range by ear `r`; `side` when he made it out (a foreign
/// tongue close by). A sound from where his own men are believed to be is taken for theirs and
/// changes nothing; else it refreshes the contact it is consistent with, or is a new heard-only
/// contact. It warns (a threat bearing if he had none) but is not fire: no `last_fired`.
#[allow(clippy::too_many_arguments)]
fn heard_someone(b: &mut Belief, nt: &mut Noticed, made: &mut u32, my_side: rb_core::Side, me: V2, bearing: f64, bearing_err: f64, r: f64, side: Option<rb_core::Side>, t: Time) {
    let r = r.max(1.0);
    if side.is_none() && friends_there(b, me, bearing, bearing_err, r, t) { return }
    let placed = bearing_err <= k::HEARD_PLACE_MAX_RAD.v();
    if b.threat_bearing.is_none() { b.threat_bearing = Some(bearing); }
    let sl = k::range_est_ln_sd(r);
    let rms_range = ((2.0 * sl * sl).exp() - 2.0 * (0.5 * sl * sl).exp() + 1.0).max(0.0).sqrt();
    let err = (r * rms_range).hypot(r * bearing_err.min(1.4).sin());
    match heard_assoc(b, my_side, me, bearing, bearing_err, r) {
        Some(j) => {
            let c = &mut b.contacts[j];
            if c.side.is_none() { c.side = side; }
            if !c.visible && placed {
                let (np, ne) = fuse_heard(me, c.pos, c.err_m, bearing, bearing_err, r);
                let floor = k::HEARD_FLOOR_FRAC.v() * np.dist(me);
                c.pos = np; c.err_m = ne.max(floor.min(c.err_m));
                if c.heard_only { c.last_seen = t; }
            }
        }
        None if !placed => {}
        None => {
            let key = new_key(made);
            nt.synth.push(b.contacts.len() as u32);
            b.contacts.push(Contact { key, pos: me + V2::from_angle(bearing) * r, err_m: err, last_seen: t, visible: false, side, class: None, last_fired: -1e9, down: false, heard_only: true, source: ContactSource::Heard, mounted: false });
        }
    }
}

/// A leader able to rally men near him: (id, side, position, weight).
type Rallier = (PersonId, rb_core::Side, V2, f64);

/// Per-thread scratch of the belief step.
#[derive(Default, Debug)]
pub(crate) struct Scratch {
    nt: Noticed,
    kcs: Vec<crate::situation::Consts>,
    rcand: Vec<u32>,
}

/// Persons per chunk of the parallel belief step (fixed: results do not depend on it).
const CHUNK: usize = 16;

pub(crate) fn integrate(w: &mut World, percepts: &[Vec<Percept>], inbox: &[Vec<Received>], sched: &rb_core::ports::Schedule, next_key: &mut u32, scratch: &mut [Scratch]) {
    let t = w.t;
    let n = w.persons.len();
    // Leaders as they stand before this step's nerve updates (order-independent).
    let ralliers = ralliers(w);
    let rgrid = RallierGrid::new(&ralliers, k::LEADER_R_M.v());
    // Designated unit leaders (first in each unit's succession list), by person index.
    let mut unit_leaders = vec![false; n];
    for u in &w.units { if let Some(&l) = u.members.first() { if let Some(x) = unit_leaders.get_mut(l.0 as usize) { *x = true; } } }
    for sc in scratch.iter_mut() {
        let nt = &mut sc.nt;
        nt.fidx.clear(); nt.fidx.resize(n, u32::MAX);
        nt.spidx.clear(); nt.spidx.resize(n, u32::MAX);
        nt.cidx.clear(); nt.cidx.resize(n, u32::MAX);
    }
    // Each man's context, belief, situation and nerve: he writes only himself. His context
    // reads only himself (before his own update, as the sequential loop did), the units, the
    // noise field and the map, none of which this step changes.
    let seed = w.seed;
    let env = Env { units: &w.units, noise: &w.noise, terrain: &w.terrain, t, riders: &w.riders, rain: w.weather.rain_mm_h };
    let (units, persons) = (env.units, &mut w.persons);
    let chunks = persons.chunks_mut(CHUNK).enumerate();
    let out = crate::par::map(scratch, chunks, |sc, (ci, ps_)| {
        let mut events = Vec::new();
        let mut made = Vec::new();
        for (j, p) in ps_.iter_mut().enumerate() {
            let i = ci * CHUNK + j;
            if p.body.dead || !sched.due(i) { continue }
            let ctx = &context(&env, p, &ralliers, &rgrid, &mut sc.rcand);
            let dt = sched.since.get(i).copied().unwrap_or(0.5);
            let kc = match sc.kcs.iter().position(|c| c.dt() == dt) {
                Some(j) => sc.kcs[j],
                None => { let c = crate::situation::Consts::new(dt); if sc.kcs.len() < 8 { sc.kcs.push(c); } c }
            };
            let ps: &[Percept] = percepts.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
            let ib: &[Received] = inbox.get(i).map(|v| v.as_slice()).unwrap_or(&[]);
            let nt = &mut sc.nt;
            // Readiness (docs/37 §10): a man asleep perceives only what wakes him.
            let asleep = p.nerve.readiness != rb_core::person::Readiness::Posts && crate::readiness::before(p, ps, ib, t, seed);
            let cues = if p.can_act() && !asleep {
                nt.clear();
                crate::situation::index_friends(&mut nt.fidx, &p.belief.friends, true);
                let mut keys = 0u32;
                let mut cues = update_belief(p, ps, ib, t, dt, &mut keys, nt, ctx.close_order, seed, &env);
                if keys > 0 { made.push((i, keys)); }
                if ctx.close_order {
                    cues.friends_fell_near = nt.friends_newly_down.iter().filter(|x| x.1.dist_le(p.pos, k::CO_SHOCK_R_M.v())).count() as u32;
                }
                let members: &[PersonId] = units.get(p.unit.0 as usize).map_or(&[], |u| u.members.as_slice());
                crate::situation::update(p, ps, nt, members, &unit_leaders, ctx.cohesion, cues.isolated, t, &kc);
                crate::situation::index_friends(&mut nt.fidx, &p.belief.friends, false);
                if p.nerve.readiness != rb_core::person::Readiness::Posts { crate::readiness::after(p, ps, ib, t, seed); }
                cues
            } else {
                Cues { hit: ps.iter().any(|x| matches!(x, Percept::Hit { .. })), ..Cues::default() }
            };
            if let Some(e) = update_nerve(p, ps, &cues, ctx, env.terrain, t, dt) { events.push(e); }
        }
        (events, made)
    });
    // Merge in person order: the nerve events, and the synthetic keys numbered.
    for (events, made) in out {
        for e in events { w.log.push(e); }
        for (i, m) in made { assign_keys(&mut w.persons[i], m, next_key); }
    }
}

/// Leaders (by billet, or acting unit leaders by succession) who can act, are not casualties,
/// and are neither shaken nor broken. A pinned leader rallies at half weight (he shouts from the
/// ground but does not show himself).
fn ralliers(w: &World) -> Vec<Rallier> {
    // Acting unit leaders by person index (one pass over the units, not one per person).
    let mut acting = vec![false; w.persons.len()];
    for u in 0..w.units.len() { if let Some(l) = w.unit_leader(rb_core::UnitId(u as u32)) { if let Some(x) = acting.get_mut(l.0 as usize) { *x = true; } } }
    w.persons.iter().filter_map(|p| {
        if !(p.billet.is_leader() || acting[p.id.0 as usize]) || !p.can_act() || p.is_casualty() { return None }
        let state = match p.nerve.state { NerveState::Steady => 1.0, NerveState::Pinned => 0.5, _ => return None };
        let l = p.skills.leadership.clamp(0.0, 1.0) * state;
        (l > 0.0).then_some((p.id, p.side, p.pos, l))
    }).collect()
}

/// Distance (m) at which a leader's shout is heard by a man at `p`: the shout against the
/// ambient noise plus the impulsive part reduced by the gaps between shots.
#[cfg(test)]
pub(crate) fn rally_voice_reach_m(w: &World, p: V2) -> f64 { rally_reach(&w.noise, w.t, p) }

fn rally_reach(noise: &rb_core::world::NoiseField, t: Time, p: V2) -> f64 {
    let (amb, imp) = noise.level_parts(p, t);
    let mask = 10.0 * (10f64.powf(amb / 10.0) + 10f64.powf((imp - k::RALLY_GLIMPSE_DB.v()) / 10.0)).log10();
    10f64.powf((k::RALLY_SHOUT_DB_1M.v() - mask) / 20.0)
}

/// Ralliers bucketed in square cells of side LEADER_R_M (a sorted list of (cell, index)): the
/// ralliers within LEADER_R_M of a point are among those of the 3 x 3 cells around it.
struct RallierGrid { cell: f64, items: Vec<(i64, i64, u32)> }

impl RallierGrid {
    fn cell_of(&self, p: V2) -> (i64, i64) { ((p.x / self.cell).floor() as i64, (p.y / self.cell).floor() as i64) }
    fn new(ralliers: &[Rallier], cell: f64) -> RallierGrid {
        // A margin over the reach, so float rounding in the distance test cannot reach past a cell.
        let mut g = RallierGrid { cell: (cell * 1.001).max(1.0), items: Vec::with_capacity(ralliers.len()) };
        for (j, r) in ralliers.iter().enumerate() { let (cx, cy) = g.cell_of(r.2); g.items.push((cx, cy, j as u32)); }
        g.items.sort_unstable();
        g
    }
    /// Indices (ascending) of the ralliers in the 3 x 3 cells around `p`: a superset of those
    /// within `cell` of it (a cell is at least as wide as the reach; floor is monotone).
    fn near(&self, p: V2, out: &mut Vec<u32>) {
        out.clear();
        let (cx, cy) = self.cell_of(p);
        for x in cx - 1..=cx + 1 {
            let lo = self.items.partition_point(|e| (e.0, e.1) < (x, cy - 1));
            for e in &self.items[lo..] { if (e.0, e.1) > (x, cy + 1) { break } out.push(e.2); }
        }
        out.sort_unstable();
    }
}

/// What a man's context reads besides himself: none of it changes during the belief step.
struct Env<'a> {
    units: &'a [rb_core::org::Unit],
    noise: &'a rb_core::world::NoiseField,
    terrain: &'a rb_core::terrain::Terrain,
    t: Time,
    /// Riders and horses (docs/22; empty in a world without horses).
    riders: &'a [Option<rb_core::mount::Rider>],
    /// Rain rate, mm/h (the masker of a sound heard, docs/37).
    rain: f64,
}

fn context(env: &Env, p: &Person, all: &[Rallier], grid: &RallierGrid, cand: &mut Vec<u32>) -> Ctx {
    let unit = env.units.get(p.unit.0 as usize);
    let r_max = k::LEADER_R_M.v();
    let mut reach: Option<f64> = None; // computed only if a leader is within LEADER_R_M
    let mut leader_near: Option<f64> = None;
    // Only ralliers within LEADER_R_M count, so those of the nearby cells (in the same order
    // as the full list) give the same answer.
    grid.near(p.pos, cand);
    for &(id, side, pos, l) in cand.iter().map(|&j| &all[j as usize]) {
        if id == p.id || side != p.side || leader_near.is_some_and(|b| b >= l) { continue }
        if !pos.dist_le(p.pos, r_max) { continue }
        let d = pos.dist(p.pos);
        let heard = reach.get_or_insert_with(|| rally_reach(env.noise, env.t, p.pos)).max(k::RALLY_TOUCH_M.v());
        if d <= heard { leader_near = Some(l); }
    }
    Ctx { leader_near, cohesion: unit.map_or(0.5, |u| u.cohesion), proficiency: unit.map_or(0.5, |u| u.proficiency), protected: protected_on(env.terrain, p), close_order: unit.is_some_and(|u| u.close_order) && !p.nerve.out_of_ranks,
        mounted: env.riders.get(p.id.0 as usize).and_then(|r| r.as_ref()).is_some_and(|r| r.mounted && !r.horse.down) }
}

/// Is the man behind a parapet toward the threat he believes in (or toward his front if he
/// knows of none): a wall at least PROTECT_MIN_H_M high, facing that direction, whose near face
/// is within PROTECT_REACH_M of him? He can drop behind it whenever rounds come in. Or is he in
/// an excavation (core `Terrain::excavation_at`)?
#[cfg(test)]
pub(crate) fn protected(w: &World, p: &Person) -> bool { protected_on(&w.terrain, p) }

fn protected_on(terrain: &rb_core::terrain::Terrain, p: &Person) -> bool {
    // In a dug position (foxhole, trench, weapon pit) he is protected all round: he can drop
    // below ground level whenever rounds come in.
    if terrain.excavation_at(p.pos).is_some() { return true }
    let dir = V2::from_angle(p.belief.threat_bearing.unwrap_or(p.facing));
    // Only walls within reach can qualify (wall index: a superset, same answer).
    let mut any = false;
    terrain.for_walls_near(p.pos, k::PROTECT_REACH_M.v() + terrain.max_wall_half_thickness(), |_, wl| {
        if any || wl.height_m < k::PROTECT_MIN_H_M.v() { return }
        let (d, u) = rb_core::geom::point_segment(p.pos, wl.a, wl.b);
        let n = (wl.b - wl.a).norm().perp();
        any = n.dot(dir).abs() >= 0.7 && (wl.a.lerp(wl.b, u) - p.pos).dot(dir) > 0.0 && d - 0.5 * wl.thickness_m <= k::PROTECT_REACH_M.v();
    });
    any
}

fn remember_formation(b: &mut Belief, mark: rb_core::belief::FormationMark) {
    // A repeated glimpse refreshes one impression. Coincident marks in the same glance
    // share a location, and repeated reports cannot tighten the original error.
    let previous = b.formations.iter_mut()
        .filter(|m| m.side.is_none() || mark.side.is_none() || m.side == mark.side)
        .filter(|m| {
            let same_glance = m.observed_at == mark.observed_at && m.reported_by.is_none() && mark.reported_by.is_none();
            if same_glance { m.pos == mark.pos }
            else { m.pos.dist_le(mark.pos, m.err_m.max(mark.err_m)) }
        })
        .min_by(|a, c| a.pos.dist(mark.pos).total_cmp(&c.pos.dist(mark.pos)));
    match previous {
        Some(old) if mark.observed_at > old.observed_at
            || (mark.observed_at == old.observed_at && mark.reported_by.is_none() && old.reported_by.is_some()) => *old = mark,
        Some(_) => {}
        None => b.formations.push(mark),
    }
}

fn upsert_friend(b: &mut Belief, fidx: &mut [u32], who: PersonId, pos: V2, at: Time, status: Option<FriendStatus>, aboard: Option<bool>) -> Option<FriendStatus> {
    match crate::situation::friend_ix(fidx, &b.friends, who).map(|i| &mut b.friends[i]) {
        Some(f) => {
            let prev = f.status;
            f.pos = pos;
            f.at = at;
            if let Some(s) = status { f.status = s; }
            if let Some(a) = aboard { f.aboard = a; }
            Some(prev)
        }
        None => {
            if let Some(x) = fidx.get_mut(who.0 as usize) { *x = b.friends.len() as u32; }
            b.friends.push(FriendMark { who, pos, at, status: status.unwrap_or(FriendStatus::Ok), aboard: aboard.unwrap_or(false) });
            None
        }
    }
}

fn update_belief(p: &mut Person, ps: &[Percept], ib: &[Received], t: Time, dt: f64, made: &mut u32, nt: &mut Noticed, close_order: bool, seed: u64, env: &Env) -> Cues {
    let exp = crate::experience(p);
    let me = p.pos;
    let my_side = p.side;
    let my_id = p.id;
    let my_unit = p.unit;
    let b = &mut p.belief;
    let mut cues = Cues::default();
    b.formations.retain(|m| t - m.observed_at <= rb_core::belief::FORMATION_MEMORY_S);
    for c in b.contacts.iter_mut() { c.visible = false; }
    // Contact index (person keys, first wins) and the synthetic contacts in ascending order.
    nt.synth.clear();
    for (j, c) in b.contacts.iter().enumerate().rev() {
        if let Some(x) = nt.cidx.get_mut(c.key.0 as usize) { *x = j as u32; }
    }
    for (j, c) in b.contacts.iter().enumerate() {
        if c.key.0 & SYNTH_KEY_BASE != 0 { nt.synth.push(j as u32); }
    }

    let (mut routing, mut shock) = (FlightCount::default(), FlightCount::default());
    for x in ps {
        match *x {
            Percept::Saw { key, pos, err_m, side, posture: _, firing, down, class, cues: pcues } => {
                let idx = contact_ix(&nt.cidx, &b.contacts, key).or_else(|| {
                    // Merge with a heard-only or reported contact that this sighting explains
                    // (the synthetic contacts in ascending order: the first of equal distance).
                    let cs = &b.contacts;
                    nt.synth.iter().map(|&j| (j as usize, &cs[j as usize]))
                        .filter(|(_, c)| c.key.0 & SYNTH_KEY_BASE != 0 && c.pos.dist(pos) < 2.0 * c.err_m.hypot(err_m))
                        .min_by(|a, b2| a.1.pos.dist(pos).total_cmp(&b2.1.pos.dist(pos)))
                        .map(|(j, _)| j)
                });
                match idx {
                    Some(j) => {
                        if b.contacts[j].key != key {
                            // A synthetic contact takes the person's key.
                            if let Some(s) = nt.synth.iter().position(|&x| x as usize == j) { nt.synth.remove(s); }
                            if let Some(x) = nt.cidx.get_mut(key.0 as usize) { if *x == u32::MAX || *x as usize > j { *x = j as u32; } }
                        }
                        let c = &mut b.contacts[j];
                        if down && !c.down && c.side != Some(my_side) { nt.enemies_newly_down += 1; }
                        c.key = key;
                        c.pos = pos;
                        c.err_m = err_m;
                        c.last_seen = t;
                        c.visible = true;
                        if side.is_some() { c.side = side; }
                        if firing { c.last_fired = t; }
                        c.down = down;
                        c.heard_only = false;
                        if class.is_some() { c.class = class; }
                        c.source = ContactSource::Seen;
                        if pcues.mounted { c.mounted = true; }
                    }
                    None => {
                        if let Some(x) = nt.cidx.get_mut(key.0 as usize) { if *x == u32::MAX { *x = b.contacts.len() as u32; } }
                        if key.0 & SYNTH_KEY_BASE != 0 { nt.synth.push(b.contacts.len() as u32); }
                        b.contacts.push(Contact { key, pos, err_m, last_seen: t, visible: true, side, class, last_fired: if firing { t } else { -1e9 }, down, heard_only: false, source: ContactSource::Seen, mounted: pcues.mounted })
                    }
                }
            }
            Percept::SawFriend { who, pos, down, cues: friend } => {
                if !down {
                    let fleeing = friend.display == rb_core::ports::Display::Fleeing;
                    if pos.dist_le(me, k::ROUT_SEE_R_M.v()) { routing.observe(fleeing); }
                    if close_order && pos.dist_le(me, k::CO_SHOCK_R_M.v()) { shock.observe(fleeing); }
                }
                let prevs = crate::situation::friend_ix(&nt.fidx, &b.friends, who).map(|i| b.friends[i].status);
                let status = if down { Some(FriendStatus::Down) } else if prevs == Some(FriendStatus::Down) { Some(FriendStatus::Ok) } else { None };
                upsert_friend(b, &mut nt.fidx, who, pos, t, status, Some(friend.aboard));
                if down && prevs != Some(FriendStatus::Down) && who != my_id { nt.friends_newly_down.push((who, pos)); }
            }
            // Ongoing background still wakes a listener (readiness). It
            // carries no new position to associate, report or fire on.
            Percept::BackgroundFire => b.background_fire_at = Some(t),
            Percept::UnplacedFire { at, during } => {
                if let Some(a) = &mut b.attention { a.unplaced = Some((at, during)); }
            }
            Percept::HeardShot { bearing, bearing_err, range_est_m, class, key, foe } => {
                let r = range_est_m.max(1.0);
                // Friend or foe: a report recognised as one of ours or theirs settles it; else a
                // shot from a contact known to be friendly; else one from where his own men are
                // known to be (a friend or a friendly group seen there lately).
                let friendly = match foe {
                    Some(f) => !f,
                    None => key.is_some_and(|kk| contact_ix(&nt.cidx, &b.contacts, kk).is_some_and(|j| b.contacts[j].side == Some(my_side)))
                        || (key.is_none() && friends_there(b, me, bearing, bearing_err, r, t)),
                };
                let near = r < k::HEARD_FIRE_NEAR_M.v();
                if friendly && matches!(class, Some(rb_core::data::WeaponClass::Lmg | rb_core::data::WeaponClass::Gpmg)) { nt.friendly_mg_heard = true; }
                if !friendly {
                    nt.hostile_heard.push((bearing, r, bearing_err));
                    if near { cues.hostile_fire_near = true; b.under_fire_at = Some(t); }
                    // A shot he could place only vaguely (bearing sd over HEARD_PLACE_MAX_RAD: faint,
                    // in the din, by a novice) tells him there is fire from that general quarter
                    // (the threat sectors take it) but not where: it neither swings his believed
                    // threat bearing nor puts down or moves a contact. Fused, such shots split
                    // into several confident false "contacts" round the true one.
                    let placed = bearing_err <= k::HEARD_PLACE_MAX_RAD.v();
                    if placed || b.threat_bearing.is_none() { b.threat_bearing = Some(bearing); }
                    // The shooter if he is a contact being tracked; else the hostile contact the
                    // sound is most consistent with, in bearing and log-range from him (the axes
                    // its errors live on: bearing normal, range a factor), each sd widened by the
                    // contact's own error (split evenly between the two): within HEARD_ASSOC_Z
                    // (chi with 2 degrees of freedom; a calibrated pair passes ~99 %), the
                    // closest. A Cartesian gate split one source's shots by range into several
                    // contacts, the short ones confident and wrong.
                    let idx = key.and_then(|kk| contact_ix(&nt.cidx, &b.contacts, kk)).or_else(|| heard_assoc(b, my_side, me, bearing, bearing_err, r));
                    match idx {
                        Some(j) => {
                            let c = &mut b.contacts[j];
                            c.last_fired = t;
                            if class.is_some() { c.class = class; }
                            if !c.visible && placed {
                                // Sound newer than a sighting, or another fix on a heard contact.
                                // Repeated shots do not place a source by ear better than a
                                // fraction of its range (HEARD_FLOOR_FRAC: echoes and the
                                // listener's own bias do not average out, and the shots heard as
                                // "one" are often several men along a hedge), unless a sighting
                                // already placed it better.
                                let (np, ne) = fuse_heard(me, c.pos, c.err_m, bearing, bearing_err, r);
                                let floor = k::HEARD_FLOOR_FRAC.v() * np.dist(me);
                                c.pos = np; c.err_m = ne.max(floor.min(c.err_m));
                                if c.heard_only { c.last_seen = t; }
                                c.source = ContactSource::Heard;
                            }
                        }
                        None if !placed => {}
                        None => {
                            let est = me + V2::from_angle(bearing) * r;
                            // RMS radial error: in range, the true range is the estimate times a log-normal
                            // factor (sd s), whose RMS departure from 1 is sqrt(e^{2s^2} - 2e^{s^2/2} + 1)
                            // (0.47 for s = ln 1.5, not s = 0.41: a short estimate is further off than s
                            // times itself); across, the chord of the bearing error.
                            let sl = k::range_est_ln_sd(r);
                            let rms_range = ((2.0 * sl * sl).exp() - 2.0 * (0.5 * sl * sl).exp() + 1.0).max(0.0).sqrt();
                            let err = (r * rms_range).hypot(r * bearing_err.min(1.4).sin());
                            let key = new_key(made);
                            nt.synth.push(b.contacts.len() as u32);
                            b.contacts.push(Contact { key, pos: est, err_m: err, last_seen: t, visible: false, side: None, class, last_fired: t, down: false, heard_only: true, source: ContactSource::Heard, mounted: false });
                        }
                    }
                }
            }
            Percept::HeardMove { bearing, bearing_err, range_est_m } => heard_someone(b, nt, made, my_side, me, bearing, bearing_err, range_est_m, None, t),
            Percept::NearMiss { from_bearing, .. } => {
                b.under_fire_at = Some(t);
                if from_bearing.is_some() { b.threat_bearing = from_bearing; }
                cues.hostile_fire_near = true;
            }
            Percept::Hit { .. } => { b.under_fire_at = Some(t); cues.hit = true; cues.hostile_fire_near = true; }
            Percept::Burst { at } => b.note_burst(t, at),
            Percept::Blast { at, dist_m } => {
                if dist_m < 30.0 { b.under_fire_at = Some(t); cues.hostile_fire_near = true; }
                // The grenade he knew of there has gone off.
                b.incoming.retain(|m| m.at.dist(at) > k::INCOMING_CLEAR_M.v());
            }
            // A grenade coming down or lying close: one mark per object, refreshed while he
            // still sees it (the first sight places it in the air, a later one on the ground).
            Percept::Incoming { at, landed, .. } => {
                b.under_fire_at = Some(t);
                match b.incoming.iter_mut().find(|m| m.at.dist(at) <= k::INCOMING_MERGE_M.v()) {
                    Some(m) => { if landed || !m.landed { m.at = at; } m.landed |= landed; m.seen_at = t; }
                    None => b.incoming.push(IncomingMark { at, landed, noticed_at: t, seen_at: t }),
                }
            }
            Percept::SawFire { .. } | Percept::SawThrow { .. } => {}
            // Vehicles: rb-senses `platforms` (their own list in the belief).
            Percept::SawPlatform { .. } | Percept::HeardPlatform { .. } => {}
            Percept::SawFormation(mark) => remember_formation(b, mark),
            Percept::SawElement { unit, pos, extent_m, strength, down, posture } => {
                let m = ElementMark { unit, pos, extent_m, strength, down, posture, at: t };
                match b.elements.iter_mut().find(|e| e.unit == unit) { Some(e) => *e = m, None => b.elements.push(m) }
            }
        }
    }

    cues.friends_routing = routing.fraction();
    cues.friends_fleeing = shock.fraction();

    for r in ib {
        if r.msg.sender_side != my_side {
            // A voice or whistle of the other side (docs/37 §2): a sound with a bearing, the side
            // told when the words were made out as foreign (Partial: close by), else unknown.
            // Heard at all by the same physics as a man moving (rb-senses `sound`: spreading, air,
            // foliage, his masker and the threshold of a man listening); comms reaches as over
            // open ground and does not know the foliage.
            let level = match r.msg.channel { rb_core::c2::Channel::Voice { shout: true } => k::RALLY_SHOUT_DB_1M.v(), rb_core::c2::Channel::Voice { .. } => crate::sound::VOICE_DB_1M, _ => crate::sound::WHISTLE_DB_1M };
            if k::HEAR_FOE_VOICE.v() != 0.0 && matches!(r.msg.channel, rb_core::c2::Channel::Voice { .. } | rb_core::c2::Channel::Whistle)
                && crate::sound::heard_from(env.terrain, env.noise, env.rain, t, r.msg.origin, me, level) {
                let d = r.msg.origin - me;
                let rr = d.len().max(1.0);
                let mut rng = rb_core::Rng::stream(seed, &[rb_core::rng::tag::PERCEPTION, 0x5600, r.msg.sender.0 as u64, r.msg.sequence, my_id.0 as u64]);
                // As a shot heard (`HumanSenses::bearing_sd`): experience; a faint (garbled) voice worse.
                let sd = (k::BEARING_SD_NOVICE.v() + (k::BEARING_SD_VETERAN.v() - k::BEARING_SD_NOVICE.v()) * exp)
                    * if r.quality == rb_core::c2::Reception::Garbled { k::BEARING_LOW_SNR.v() } else { 1.0 };
                let bearing = d.angle() + rng.normal() * sd;
                let est = rr * (rng.normal() * k::range_est_ln_sd(rr)).exp();
                let side = (r.quality == rb_core::c2::Reception::Partial).then_some(r.msg.sender_side);
                heard_someone(b, nt, made, my_side, me, bearing, sd, est, side, t);
            }
            continue
        }
        let sender = r.msg.sender;
        // A comrade heard speaking or shouting is placed where he spoke (docs/23 §1), unless
        // he was seen or heard since.
        if matches!(r.msg.channel, rb_core::c2::Channel::Voice { .. }) && sender != my_id && r.quality != rb_core::c2::Reception::Garbled {
            let newer = crate::situation::friend_ix(&nt.fidx, &b.friends, sender).is_some_and(|i| b.friends[i].at >= r.msg.emitted_at);
            if !newer { upsert_friend(b, &mut nt.fidx, sender, r.msg.origin, r.msg.emitted_at, None, None); }
        }
        match &r.understood {
            Content::Report(rep) => match *rep {
                Report::Place(_) if sender != my_id => {
                    b.places.hear(&r.receipt());
                }
                Report::Formation(mut mark) if sender != my_id
                    && r.quality != rb_core::c2::Reception::Garbled
                    && (0.0..=rb_core::belief::FORMATION_MEMORY_S).contains(&(t - mark.observed_at)) =>
                {
                    mark.reported_by = Some(mark.reported_by.unwrap_or(sender));
                    remember_formation(b, mark);
                }
                // A scout's report (docs/30): kept with the time it was SEEN; the arrival time is
                // when he learnt it. One per witness, the latest observed.
                Report::Sighting(mut s) if sender != my_id && r.quality != rb_core::c2::Reception::Garbled => {
                    s.received_at = r.at;
                    b.note_sighting(s);
                }
                Report::Position { at } => { if sender != my_id { upsert_friend(b, &mut nt.fidx, sender, at, r.at, None, None); } }
                Report::InPosition => { if sender != my_id { upsert_friend(b, &mut nt.fidx, sender, r.msg.origin, r.at, Some(FriendStatus::Ok), None); } }
                Report::Pinned => { if sender != my_id { upsert_friend(b, &mut nt.fidx, sender, r.msg.origin, r.at, Some(FriendStatus::Pinned), None); } }
                // Compare when the two reports were made. Either one can arrive late.
                Report::Wounded if sender != my_id => {
                    let sent = r.msg.emitted_at;
                    match b.wound_reports.iter_mut().find(|w| w.0 == sender) {
                        Some(w) if w.1 >= sent => continue,
                        Some(w) => w.1 = sent,
                        None => b.wound_reports.push((sender, sent)),
                    }
                    // A late report must not undo seeing the speaker down.
                    if !b.friend(sender).is_some_and(|f| f.status == FriendStatus::Down) {
                        upsert_friend(b, &mut nt.fidx, sender, r.msg.origin, r.at, Some(FriendStatus::Wounded), None);
                    }
                }
                Report::Command { unit } if r.quality != rb_core::c2::Reception::Garbled && sender != my_id => {
                    let claim = (unit, sender, r.msg.emitted_at);
                    match b.commands.iter_mut().find(|c| c.0 == unit) {
                        Some(c) if c.2 >= claim.2 => {}
                        Some(c) => *c = claim,
                        None => b.commands.push(claim),
                    }
                }
                // A report he could not make out is not taken as a position (he knows he did not
                // understand it; the garbled version is wrong by up to ~80 m).
                // A warning of enemy armour (docs/15): a vehicle he did not see himself is put
                // where the report says, as last seen then; one he sees keeps his own sight.
                Report::Armour { .. } if r.quality == rb_core::c2::Reception::Garbled => {}
                Report::Armour { key: Some(key), at, observed_at } => {
                    let partial = if r.quality == rb_core::c2::Reception::Partial { 30.0 * std::f64::consts::SQRT_2 } else { 0.0 };
                    // All receivers share the speaker's error in describing the place.
                    // The channel separately distorts a partially received message.
                    let mut rng = rb_core::Rng::stream(seed, &[rb_core::rng::tag::PERCEPTION, 0xA44, sender.0 as u64, r.msg.sequence]);
                    let sd = k::REPORT_ERR_M.v() / std::f64::consts::SQRT_2;
                    let at = at + V2::new(rng.gauss(0.0, sd), rng.gauss(0.0, sd));
                    let err_m = k::REPORT_ERR_M.v().hypot(partial) + k::AGE_ERR_RATE.v() * (t - observed_at).max(0.0);
                    b.note_vehicle_report(rb_core::belief::VehicleReport {
                        key, sender, side: rb_core::Side(1 - my_side.0.min(1)),
                        class: rb_core::platform::PlatformClass::Tank, pos: at, err_m, observed_at,
                    });
                }
                Report::Contact { .. } if r.quality == rb_core::c2::Reception::Garbled => {}
                Report::Contact { at, observed_at, .. } | Report::Armour { key: None, at, observed_at } => {
                    let (err_m, side) = match *rep { Report::Contact { err_m, side, .. } => (err_m, side), _ => (0.0, Some(rb_core::Side(1 - my_side.0.min(1)))) };
                    // The sender's own error, the description's (REPORT_ERR_M), a partly heard
                    // report's (30 m per axis), and the report's age.
                    let partial = if r.quality == rb_core::c2::Reception::Partial { 30.0 * std::f64::consts::SQRT_2 } else { 0.0 };
                    let err = err_m.hypot(k::REPORT_ERR_M.v()).hypot(partial) + k::AGE_ERR_RATE.v() * (t - observed_at).max(0.0);
                    let idx = b.contacts.iter().enumerate()
                        .filter(|(_, c)| c.pos.dist(at) < 2.0 * c.err_m.hypot(err))
                        .min_by(|a, b2| a.1.pos.dist(at).total_cmp(&b2.1.pos.dist(at)))
                        .map(|(j, _)| j);
                    match idx {
                        Some(j) => {
                            let c = &mut b.contacts[j];
                            if !c.visible && observed_at >= c.last_seen - 30.0 {
                                let (np, ne) = fuse(c.pos, c.err_m, at, err);
                                c.pos = np; c.err_m = ne; c.last_seen = c.last_seen.max(observed_at);
                                c.source = ContactSource::Reported(sender);
                            }
                            if c.side.is_none() { c.side = side; }
                        }
                        None => {
                            let key = new_key(made);
                            nt.synth.push(b.contacts.len() as u32);
                            b.contacts.push(Contact { key, pos: at, err_m: err, last_seen: observed_at, visible: false, side, class: None, last_fired: -1e9, down: false, heard_only: false, source: ContactSource::Reported(sender), mounted: false });
                        }
                    }
                }
                _ => {}
            },
            // A comrade's "Grenade!": the burst that follows is expected (BLAST_EXPECTED_K).
            Content::Command(rb_core::c2::Command::Grenade { .. }) => { b.situation.friend_throw_at = Some(r.at.max(b.situation.friend_throw_at.unwrap_or(-1e9))); }
            Content::Order(_) if r.quality == rb_core::c2::Reception::Garbled => {}
            Content::Order(o) => {
                let mine = match r.msg.to { Addressee::Person(pp) => pp == my_id, Addressee::Unit(u) => u == my_unit, Addressee::All => true };
                if mine && !b.orders.iter().any(|x| x.id == o.id || (x.to == o.to && x.issued_at > o.issued_at)) {
                    // A new order replaces earlier ones to the same unit, except that an order
                    // pre-loaded for a later signal leaves the active (Now) order in force
                    // until its trigger fires (doctrine picks the current one).
                    let preload = !matches!(o.trigger, rb_core::c2::Trigger::Now);
                    b.orders.retain(|x| x.to != o.to || (preload && matches!(x.trigger, rb_core::c2::Trigger::Now)));
                    b.orders.push(o.clone());
                }
            }
            _ => {}
        }
    }

    // Leave the contact index all-MAX for the next man.
    for c in b.contacts.iter() { if let Some(x) = nt.cidx.get_mut(c.key.0 as usize) { *x = u32::MAX; } }

    // A grenade not seen or heard again within a fuse's time has gone off unnoticed or was a dud.
    b.incoming.retain(|m| t - m.seen_at <= k::INCOMING_KEEP_S.v());

    // Age and forget.
    let cap = k::AGE_ERR_CAP_M.v();
    for c in b.contacts.iter_mut() {
        if !c.visible && c.last_seen < t { c.err_m = (c.err_m + k::AGE_ERR_RATE.v() * dt).min(cap.max(c.err_m)); }
    }
    b.contacts.retain(|c| c.visible || t - c.last_seen <= k::FORGET_S.v());
    // Use the same conservative spread as a remembered person. A fresh
    // sound has its own, usually much larger, localisation error.
    for v in &mut b.vehicles {
        if !v.visible && v.last_seen.max(v.last_heard) < t {
            v.err_m = (v.err_m + k::AGE_ERR_RATE.v() * dt).min(k::AGE_ERR_CAP_M.v().max(v.err_m));
        }
    }

    cues.isolated = !b.friends.iter().any(|f| f.status != FriendStatus::Down && t - f.at <= k::ISOLATION_AGE_S.v() && f.pos.dist(me) <= k::ISOLATION_R_M.v());
    cues
}

/// Suppressive weight of one round passing (or striking) `miss_m` from the man. A supersonic
/// crack counts in full; a subsonic pass or a nearby impact counts `NM_SUBSONIC` of that.
pub(crate) fn near_miss_weight(miss_m: f64, supersonic: bool) -> f64 {
    let w = (k::NM_REF_M.v() / miss_m.max(0.1)).powf(k::NM_EXP.v()).min(k::NM_CAP.v());
    if supersonic { w } else { w * k::NM_SUBSONIC.v() }
}

/// Stress per second from enemy horsemen he has seen coming (docs/22 §5; `CAV_FEAR_RATE`): his
/// beliefs only (contacts marked mounted), his own place in a square or out of the ranks.
fn cavalry_fear(p: &Person, ctx: &Ctx, t: Time) -> f64 {
    if p.belief.contacts.iter().all(|c| !c.mounted) || ctx.mounted { return 0.0 }
    let r = k::CAV_FEAR_M.v();
    let n: f64 = p.belief.contacts.iter()
        .filter(|c| c.mounted && c.side.is_some_and(|s| s != p.side) && !c.down && t - c.last_seen <= k::CAV_SEEN_S.v() && c.pos.dist_le(p.pos, r))
        .map(|c| (1.0 - c.pos.dist(p.pos) / r).powi(2)).sum();
    // (CAV_SQUARE_ORDER, docs/41 §13: in square by what he sees of his face: closed round him,
    // nothing; opened, as a man in line)
    let exposure = if p.nerve.in_square && k::CAV_SQUARE_ORDER.v() >= 0.5 {
        if close_nerve::face_closed(&p.belief, p.id, p.pos, t, k::CAV_ORDER_R_M.v(), k::CAV_ORDER_N.v()) { 0.0 } else { 1.0 }
    } else if p.nerve.in_square { k::CAV_SQUARE_K.v() } else if !ctx.close_order { k::CAV_LOOSE_K.v() } else { 1.0 };
    k::CAV_FEAR_RATE.v() * (n / k::CAV_FEAR_N.v()).min(1.0) * exposure
}

fn update_nerve(p: &mut Person, ps: &[Percept], cues: &Cues, ctx: &Ctx, terrain: &rb_core::terrain::Terrain, t: Time, dt: f64) -> Option<Event> {
    let tr = (p.skills.training_months / 12.0).clamp(0.0, 1.0);
    let is_leader = p.billet.is_leader();
    let lead = if is_leader { p.skills.leadership.clamp(0.0, 1.0) } else { 0.0 };

    // Suppression: decay then add this step's inputs. A man throwing a grenade expects its burst.
    if matches!(p.busy, rb_core::person::Busy::Throwing { .. }) { p.belief.situation.friend_throw_at = Some(t); }
    let expected = p.belief.situation.friend_throw_at.is_some_and(|x| t - x < k::BLAST_EXPECTED_S.v());
    let mut add = 0.0;
    let mut aim_add = 0.0;
    for x in ps {
        match *x {
            Percept::NearMiss { miss_m, supersonic, .. } => {
                let w = near_miss_weight(miss_m, supersonic);
                add += w;
                if miss_m < k::AIMED_MISS_M.v() { aim_add += w; }
            }
            Percept::Blast { dist_m, .. } => {
                let w = (k::BLAST_REF_M.v() / dist_m.max(1.0)).powf(1.5).min(3.0);
                add += if expected && dist_m >= k::BLAST_EXPECTED_MIN_M.v() { w * k::BLAST_EXPECTED_K.v() } else { w };
            }
            Percept::Hit { .. } => add += k::HIT_SUPP.v(),
            _ => {}
        }
    }
    // Launched in the assault (k::ASSAULT_PIN_ON_K): going for the objective of his Assault
    // order, at the double or a rush, within ASSAULT_COMMIT_M of it (his own order and body, P3).
    let assaulting = p.moving() && matches!(p.pace, rb_core::person::Pace::Quick | rb_core::person::Pace::Rush) && p.belief.orders.iter().any(|o| match o.task {
        rb_core::c2::Task::Assault { obj } => p.pos.dist(obj) <= k::ASSAULT_COMMIT_M.v() && p.move_to.is_some_and(|m| m.dist(obj) < p.pos.dist(obj)),
        _ => false,
    });
    let commit = if assaulting { 0.5 * (ctx.proficiency + ctx.cohesion).clamp(0.0, 2.0) } else { 0.0 };
    let susceptibility = 1.15 - 0.3 * tr;
    // The fear of an enemy close: one rule for both sides (CONTACT_FEAR, docs/29 §9.1), or the
    // defender's (N8).
    let contact_fear = k::CONTACT_FEAR.v() >= 0.5;
    let (enemy_close_k, coming_k) = if contact_fear { contact_threat(p, ps, t) } else { (enemy_close(p, t), 1.0) };
    // Rallying by a leader present and heard (section 3.5): men get their heads up sooner.
    let rally = ctx.leader_near.unwrap_or(0.0);
    let tau = k::SUPP_TAU_S.v() / (1.0 + k::RALLY_SUPP_DECAY_K.v() * rally);
    let cav_fear = cavalry_fear(p, ctx, t);
    let n = &mut p.nerve;
    let decay = (-dt / tau).exp();
    n.suppression = n.suppression * decay + add * susceptibility;
    n.aimed = (n.aimed * decay + aim_add * susceptibility).min(n.suppression);
    if add > 0.0 || cues.hostile_fire_near || cues.hit { n.last_fire_t = t; }
    if add > 0.0 || cues.hit { n.last_struck_t = t; }

    // Stress.
    let resil = ((1.3 - 0.3 * ctx.cohesion - 0.2 * ctx.proficiency - 0.2 * tr).clamp(0.4, 1.4)) * (1.0 - 0.3 * lead);
    let under_fire_recent = t - n.last_fire_t < 60.0;
    // Fear tracks felt vulnerability: rounds cracking over a man in a hole frighten him less
    // than the same fire in the open (section 3.5; PROTECTED_STRESS_K).
    // The close assault (STRESS_ASSAULTED_RATE): evidence of being assaulted, with an enemy seen
    // within CLOSE_ASSAULT_M; the parapet then no longer lessens his fear.
    // (In square, horse at the faces is weighed by `cavalry_fear` with CAV_SQUARE_K, not as men
    // on foot closing with him: the bayonets of the face stop it, docs/22 §4.)
    let in_square = n.in_square;
    let close = p.belief.contacts.iter().any(|c| {
        c.side.is_some_and(|s| s != p.side) && !c.down && !c.heard_only && t - c.last_seen <= 10.0 && c.pos.dist_le(p.pos, k::CLOSE_ASSAULT_M.v()) && !(in_square && c.mounted)
    });
    let assaulted = if close { p.belief.situation.enemy_assaulting.above(k::EV_PRIOR.v(), k::EV_SAT.v()) } else { 0.0 };
    let cover = if ctx.protected && assaulted <= 0.0 { k::PROTECTED_STRESS_K.v() } else { 1.0 };
    let assaulted_k = if contact_fear { coming_k.min(1.0) } else { 1.0 };
    let mut rise = k::STRESS_SUPP_RATE.v() * n.suppression * cover + k::STRESS_ASSAULTED_RATE.v() * assaulted * assaulted_k;
    // An enemy at grenade range (docs/23 §2): seen, or placed by his fire, within
    // CLOSE_ASSAULT_M; the nearer the worse, and no parapet lessens it (STRESS_ENEMY_CLOSE_RATE).
    rise += k::STRESS_ENEMY_CLOSE_RATE.v() * enemy_close_k;
    if p.body.is_wounded() { rise += k::STRESS_WOUND_RATE.v(); }
    if cues.isolated { rise += if under_fire_recent { k::STRESS_ISOLATED_FIRE_RATE.v() } else { k::STRESS_ISOLATED_RATE.v() }; }
    // Appraisal of the situation (docs/04 §3.2 severity; replaces the former friend-down impulse),
    // felt less behind a parapet, as suppression is.
    let sit = &p.belief.situation;
    rise += k::STRESS_SEVERITY_RATE.v() * sit.severity_appraisal * cover;
    if ctx.close_order { rise += k::CO_FLIGHT_RATE.v() * cues.friends_fleeing; }
    rise += cav_fear;
    let mut impulse = 0.0;
    if cues.hit { impulse += k::STRESS_HIT.v(); }
    if ctx.close_order { impulse += k::CO_DOWN_SHOCK.v() * cues.friends_fell_near as f64; }
    let mut fall = k::STRESS_MOMENTUM_RATE.v() * sit.momentum.max(0.0);
    if t - n.last_fire_t > k::QUIET_S.v() { fall += k::STRESS_QUIET_RATE.v() * (0.5 + 0.5 * ctx.cohesion); }
    // out of the fire (nothing has come at him for QUIET_S) though he still hears it (docs/10)
    if t - n.last_struck_t > k::QUIET_S.v() { fall += k::STRESS_RELIEF_RATE.v() * (0.5 + 0.5 * ctx.cohesion); }
    fall += k::STRESS_LEADER_RATE.v() * rally;
    n.stress = (n.stress + resil * (rise * dt + impulse) - fall * dt).clamp(0.0, 1.0);

    if !p.body.can_act() { return None }
    // Pinned: the coarse threshold on suppression, or (near contact, PIN_FINE) the man's own
    // appraisal of moving against staying, which scales it (docs/10 §6, `appraisal`).
    let fine = fine_pin(p, ps, ctx, terrain, t);
    let n = &mut p.nerve;
    let (s_eff, inputs) = match fine {
        Some(i) => { let g = crate::appraisal::factor(&i); n.pin_g = g; (n.suppression * g, Some(i)) }
        None => { n.pin_g = 1.0; (n.suppression, None) }
    };
    let from = n.state;
    let comfort = if ctx.close_order { k::CO_PIN_K.v() } else { 1.0 };
    let pin_on = comfort * k::PIN_ON.v() * (1.0 + 0.3 * lead) * (1.0 + k::RALLY_PIN_ON_K.v() * rally) * (1.0 + k::ASSAULT_PIN_ON_K.v() * commit);
    let pin_off = comfort * k::PIN_OFF.v() * (1.0 + k::RALLY_PIN_OFF_K.v() * rally);
    let shaken_on = k::SHAKEN_ON.v() + 0.1 * lead;
    let shaken_off = (k::SHAKEN_OFF.v() + k::RALLY_SHAKEN_OFF.v() * rally).min(shaken_on - 0.01);
    // Graded responses to stress (docs/10 §3). Falling back is for open order only: a man in the
    // ranks holds with his body or breaks with it.
    let fall_on = k::FALLBACK_ON.v() + 0.05 * lead;
    let fall_off = (k::FALLBACK_OFF.v() + k::RALLY_SHAKEN_OFF.v() * rally).min(fall_on - 0.01);
    let prior = k::EV_PRIOR.v();
    let sat = k::EV_SAT.v();
    let leader_down = matches!(sit.leader, rb_core::belief::LeaderState::Down { .. });
    let drive = k::ROUT_K_FLIGHT.v() * cues.friends_routing
        + if leader_down { k::ROUT_K_LEADER.v() } else { 0.0 }
        + k::ROUT_K_FLANK.v() * sit.flank_or_rear_threat.above(prior, sat)
        + k::ROUT_K_GREEN.v() * (1.0 - ctx.cohesion).clamp(0.0, 1.0)
        + if ctx.close_order { k::ROUT_K_CLOSE.v() * if k::CO_BREAK_CLOSING.v() >= 0.5 {
            let c = close_nerve::closing(&p.belief, p.side, p.pos, t, k::CLOSE_ASSAULT_M.v(), k::CLOSE_HEARD_ERR_M.v(), cav_fear > 0.0, cues.friends_fleeing, sit.enemy_assaulting.above(prior, sat));
            // (CO_CLOSE_CHARGE, docs/41 §15.2: an enemy body able to charge him counts in full;
            // asked only of a man past ROUT_ON, the one whose drive decides)
            if c < 1.0 && k::CO_CLOSE_CHARGE.v() >= 0.5 && n.stress > k::ROUT_ON.v() + 0.05 * lead {
                let mut giving: Vec<u32> = ps.iter().filter_map(|x| match x {
                    Percept::Saw { key, side: Some(s), cues, .. } if *s != p.side && (cues.display == rb_core::ports::Display::Fleeing
                        || cues.motion.is_some_and(|m| m.dir == rb_core::ports::RelDir::Rearward && matches!(m.gait, rb_core::ports::Gait::Walk | rb_core::ports::Gait::Rush))) => Some(key.0),
                    _ => None,
                }).collect();
                giving.sort_unstable();
                if close_nerve::charge_threat(&p.belief, p.side, p.pos, t, k::CO_CHARGE_REACH_M.v(), k::CO_FORMED_R_M.v(), k::CO_FORMED_N.v(), &giving) { 1.0 } else { c }
            } else { c }
        } else { 1.0 } } else { 0.0 };
    let rout = n.stress > k::ROUT_ON.v() + 0.05 * lead && drive >= k::ROUT_DRIVE_MIN.v();
    // A man in contact cannot turn (CO_CONTACT_HOLD, docs/41 §12): in the ranks, an enemy at his
    // face and the next rank at his back, he does not break; he stays, shaken.
    let rout = rout && !(ctx.close_order && from != NerveState::Broken && k::CO_CONTACT_HOLD.v() >= 0.5
        && close_nerve::held_in_contact(&p.belief, p.id, p.side, p.pos, t, k::CO_HOLD_M.v(), k::CO_HOLD_BEHIND_M.v())
        // (CO_HOLD_FIGHTING, docs/41 §14: held only while he fights: a blow or a shot of his, or one
        // at him, within CO_FIGHT_S)
        && (k::CO_HOLD_FIGHTING.v() < 0.5 || t - n.last_struck_t <= k::CO_FIGHT_S.v() || t - p.last_shot_t <= k::CO_FIGHT_S.v()));
    let rout_off = k::ROUT_OFF.v() + k::RALLY_SHAKEN_OFF.v() * rally;
    let to = if from == NerveState::Broken && n.stress >= rout_off {
        NerveState::Broken
    } else if from != NerveState::Broken && rout {
        NerveState::Broken
    } else if !ctx.close_order && from != NerveState::Broken && (n.stress > fall_on || (from == NerveState::FallingBack && n.stress > fall_off)) {
        NerveState::FallingBack
    } else if n.stress > shaken_on || (from.stressed() && n.stress > shaken_off) {
        NerveState::Shaken
    } else if if rb_core::person::supp_law() { t < n.down_until } else { crate::appraisal::pinned(s_eff, matches!(from, NerveState::Pinned | NerveState::Shaken), pin_on, pin_off) } {
        // (with the suppression law, docs/50: down while the hold of his last event lasts)
        NerveState::Pinned
    } else {
        NerveState::Steady
    };
    let pinned = to == NerveState::Pinned;
    n.choice = match inputs {
        Some(i) => crate::appraisal::choose(pinned, t - n.last_struck_t < k::SUPP_TAU_S.v(), &i),
        None => if pinned { rb_core::person::PinChoice::StayDown } else { rb_core::person::PinChoice::Go },
    };
    if to != from {
        n.state = to;
        Some(Event::NerveChange { t, who: p.id, from, to })
    } else { None }
}

/// The appraisal's inputs when the fine Pinned model applies to him (PIN_FINE on, rounds near
/// him and an enemy believed within PIN_FINE_R_M: near contact, docs/01 P9), else None.
fn fine_pin(p: &Person, ps: &[Percept], ctx: &Ctx, terrain: &rb_core::terrain::Terrain, t: Time) -> Option<crate::appraisal::Inputs> {
    if k::PIN_FINE.v() < 0.5 || ctx.close_order || p.nerve.suppression <= 1e-3 { return None }
    let r = k::PIN_FINE_R_M.v();
    let near = p.belief.contacts.iter().any(|c| c.side.is_some_and(|s| s != p.side) && !c.down && t - c.last_seen <= 60.0 && c.pos.dist_le(p.pos, r));
    if !near { return None }
    let in_cover = ctx.protected;
    let cover_m = if in_cover { None } else {
        let dir = V2::from_angle(p.belief.threat_bearing.unwrap_or(p.facing));
        terrain.cover_near(p.pos, p.pos + dir * 100.0, k::PIN_RUSH_M.v()).map(|c| c.dist(p.pos)).filter(|d| *d <= k::PIN_RUSH_M.v())
    };
    let urgency = if p.belief.orders.iter().any(|o| matches!(o.task, rb_core::c2::Task::Assault { .. } | rb_core::c2::Task::Move { .. })) { 1.0 } else { 0.0 };
    let (mut seen, mut moving) = (0u32, 0u32);
    for x in ps {
        if let Percept::SawFriend { pos, down: false, cues: c, .. } = x {
            if !pos.dist_le(p.pos, k::ROUT_SEE_R_M.v()) { continue }
            seen += 1;
            if c.motion.is_some_and(|m| matches!(m.gait, rb_core::ports::Gait::Walk | rb_core::ports::Gait::Rush) && m.dir == rb_core::ports::RelDir::Toward) { moving += 1; }
        }
    }
    let comrades_moving = if seen > 0 { moving as f64 / seen as f64 } else { 0.0 };
    Some(crate::appraisal::Inputs { suppression: p.nerve.suppression, aimed: p.nerve.aimed, in_cover, cover_m, urgency, comrades_moving, fatigue: p.physio.fatigue, stress: p.nerve.stress })
}

/// The balance of the enemies close to him against the friends beside him (CONTACT_FEAR,
/// docs/29 §9.1): T = E / (1 + F), at most CONTACT_T_MAX. E: the enemies he believes within
/// CLOSE_ASSAULT_M (seen in the last 10 s, or placed by their fire), not down, not on a horse,
/// not seen fleeing this step; F: the friends up (not down or wounded) he has seen there in the
/// last 10 s, not seen fleeing this step; each weighted (1 - d / CLOSE_ASSAULT_M)². Felt
/// whatever his order. His beliefs and this step's percepts only. Second: the same balance over
/// the enemies he sees coming on at him this step (walking or rushing toward him): what weighs
/// the evidence of being assaulted (an enemy held at the front, or standing, is no assault).
fn contact_threat(p: &Person, ps: &[Percept], t: Time) -> (f64, f64) {
    let r = k::CLOSE_ASSAULT_M.v();
    let w = |d: f64| (1.0 - d / r).max(0.0).powi(2);
    let near = |c: &Contact| c.side.is_some_and(|s| s != p.side) && !c.down && !c.mounted && c.pos.dist_le(p.pos, r)
        && ((!c.heard_only && t - c.last_seen <= 10.0) || (t - c.last_fired <= 10.0 && c.err_m <= k::CLOSE_HEARD_ERR_M.v()));
    if !p.belief.contacts.iter().any(near) { return (0.0, 0.0) }
    let fleeing = rb_core::ports::Display::Fleeing;
    // (CONTACT_SCREEN, docs/41 §12.1: an enemy behind another enemy, as he sees them, cannot
    // come at him; only the ones not screened count)
    let screened: Vec<u32> = if k::CONTACT_SCREEN.v() >= 0.5 {
        let pts: Vec<(u32, V2)> = p.belief.contacts.iter().filter(|c| near(c)).map(|c| (c.key.0, c.pos)).collect();
        close_nerve::screened(p.pos, &pts, 0.5 * k::BODY_W_M.v())
    } else { vec![] };
    let open = |key: u32| screened.is_empty() || screened.binary_search(&key).is_err();
    let mut fled_e: Vec<u32> = vec![];
    let mut fled_f: Vec<u32> = vec![];
    let mut coming = 0.0;
    for x in ps {
        match x {
            Percept::Saw { key, pos, side, down: false, cues, .. } if side.is_some_and(|s| s != p.side) && !cues.mounted && pos.dist_le(p.pos, r) && open(key.0)
                && cues.motion.is_some_and(|m| m.dir == rb_core::ports::RelDir::Toward && matches!(m.gait, rb_core::ports::Gait::Walk | rb_core::ports::Gait::Rush)) => {
                coming += w(pos.dist(p.pos));
            }
            Percept::Saw { key, cues, .. } if cues.display == fleeing => fled_e.push(key.0),
            Percept::SawFriend { who, cues, .. } if cues.display == fleeing => fled_f.push(who.0),
            _ => {}
        }
    }
    fled_e.sort_unstable();
    fled_f.sort_unstable();
    let e: f64 = p.belief.contacts.iter().filter(|c| near(c) && fled_e.binary_search(&c.key.0).is_err() && open(c.key.0)).map(|c| w(c.pos.dist(p.pos))).sum();
    if e <= 0.0 { return (0.0, 0.0) }
    let f: f64 = p.belief.friends.iter()
        .filter(|f| f.who != p.id && matches!(f.status, FriendStatus::Ok | FriendStatus::Pinned) && t - f.at <= 10.0 && f.pos.dist_le(p.pos, r) && fled_f.binary_search(&f.who.0).is_err())
        .map(|f| w(f.pos.dist(p.pos))).sum();
    let cap = k::CONTACT_T_MAX.v();
    ((e / (1.0 + f)).min(cap), (coming / (1.0 + f)).min(cap))
}

/// How close the nearest enemy he knows of at grenade range is, 0..1: (1 - d / CLOSE_ASSAULT_M)²
/// over the enemies seen in the last 10 s or heard firing in the last 10 s and placed within
/// CLOSE_HEARD_ERR_M (`STRESS_ENEMY_CLOSE_RATE`, docs/23 §2), for a man holding a position.
/// His beliefs and orders only.
fn enemy_close(p: &Person, t: Time) -> f64 {
    // (felt by a man holding a position: the attacker at the lip has the initiative and his
    // own assault's momentum, STRESS_ASSAULTED_RATE's counterpart)
    if !p.belief.orders.last().is_some_and(|o| matches!(o.task, rb_core::c2::Task::Defend { .. })) { return 0.0 }
    let r = k::CLOSE_ASSAULT_M.v();
    let in_square = p.nerve.in_square;
    p.belief.contacts.iter()
        .filter(|c| c.side.is_some_and(|s| s != p.side) && !c.down && c.pos.dist_le(p.pos, r) && !(in_square && c.mounted))
        .filter(|c| (!c.heard_only && t - c.last_seen <= 10.0) || (t - c.last_fired <= 10.0 && c.err_m <= k::CLOSE_HEARD_ERR_M.v()))
        .map(|c| (1.0 - c.pos.dist(p.pos) / r).powi(2))
        .fold(0.0, f64::max)
}
