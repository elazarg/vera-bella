//! Shared helpers: the per-step plan that layers fill in, geometry, formation slots,
//! channel choice, order selection.
use std::collections::VecDeque;

use rb_core::c2::{Channel, Order, Task, Trigger};
use rb_core::control::{Act, BilletView, Observation};
use rb_core::org::Formation;
use rb_core::geom::point_segment;
use rb_core::person::{Busy, Pace, Posture};
use rb_core::terrain::Terrain;
use rb_core::{PersonId, Rng, Time, UnitId, V2};

/// Switches for the rules of docs/31 §9 (agent I5, measured one by one by I6: docs/31 §10):
/// 1 on, 0 off. Overridable parameters (`tunables`), so that a pack's `[params]` can turn one
/// off for a measurement once rb-sim registers them; until then a measurement builds a variant.
macro_rules! switch {
    ($name:ident, $v:expr, $src:expr) => {
        pub static $name: rb_core::data::Tunable = rb_core::data::Tunable::new(stringify!($name), $v, "1", rb_core::data::Grade::T, $src);
    };
}
switch!(I5_PLAN_PASSES, 0.0, "docs/31 §9.1: a successor takes up the orders he heard given (noted, take_over); off: docs/31 §10.7 (Darwin Hill)");
switch!(I5_GO_ON_SILENCED, 1.0, "docs/31 §9.2: the checked section goes on at the one position it has silenced");
switch!(I5_FIRE_ANSWER, 1.0, "docs/31 §9.2: every platoon unable -> more fire for fire_answer_s before breaking off");
switch!(I5_WITHDRAW, 1.0, "docs/31 §9.2: the company withdraws on N1's triggers");
switch!(I5_FLANK_SAFETY, 1.0, "docs/31 §9.3: an MG holds fire for friends within 3 deg out to 275 m beyond the target");
switch!(I5_POST_GIVES_UP, 1.0, "docs/31 §9.4: a post gives itself up as a body on its leader's word");
switch!(I5_ORDER_IN_FORCE, 1.0, "docs/31 §9.6: a timetabled or signalled order ranks from when it came into force");
switch!(I6_LAUNCHER_WORKS, 0.0, "docs/31 §10.5: a light AT launcher fired at the field work holding his section (off until measured)");
switch!(I7_FIRE_RATE, 0.0, "docs/31 §11: the leader's fire order sets the rate (slow, rapid) his men keep to, outside close quarters (off until measured)");
// The challenge (agent O4, docs/37 §11.1): off until measured.
switch!(IDENT_CHALLENGE, 0.0, "docs/37 §11.1: a man at a post, before the fight, fires at a figure he cannot name only within 27 m and after a challenge (FM 26-5 1940 par. 27j; FM 21-100 1941 par. 223b)");
switch!(I9_SIGHT, 0.0, "docs/31 §13.2: a rifle's sight is a state, set by the leader's fire order beyond individual fire and by the man inside it, kept until set again (off until measured)");
switch!(I9_OPEN_RANGE, 0.0, "docs/31 §13.3: where a doctrine's opening ranges are a night's hold, fire opens by day at the individual-fire range, and beyond it by the leader's collective fire order (off until measured)");
// Carrying an attack through (agent I8, docs/31 §12): each off until measured.
switch!(I8_RENEW, 0.0, "docs/31 §12.2: a company holding after its repulses renews the attack when the fire on its front has died or fresh means have come");
switch!(I8_RUSH, 0.0, "docs/31 §12.3: an attack opened within rushing distance of its objective goes in at once, no fire fight first");
switch!(I8_DEPLOY, 0.0, "docs/31 §12.4: a squad at the end of its movement deploys about the point, every man to his place in line");
switch!(I8_BOUND_ROUTE, 0.0, "docs/31 §12.6: a rush whose straight line is barred by ground no man can cross (water, a wall) goes by the way the ground allows");
switch!(I8_PLAN_HEARD, 0.0, "docs/31 §12.5: I5's plan passing, repaired: only orders heard from the fallen leader himself, and never the defence's");
// The body's way to a place beyond a wall nobody crosses (agent I10, docs/31 §14; read by rb-sim kernel walls::near_side).
switch!(I10_WALL_PLACE, 0.0, "docs/31 §14.1: a place beyond a wall no man can climb (deep water, a building, a high stone wall) is reached by the way round, never taken as \"at the wall\"");

// Paired movement study (docs/research/judgment/positions). This rule changes
// held-out battles, so keep it separate from the default until reviewed.
switch!(AVOID_SEALED_COVER, 0.0, "Reject a local cover destination separated from the person by a closed chain of unclimbable walls");

// Quatre Bras comparison (docs/research/judgment/quatre-bras). Only the
// visible display is available, even when the opponent has stopped moving.
switch!(IGNORE_COWERING_AT_SURRENDER, 0.0, "In close order, a cowering opponent alone cannot elicit a personal surrender");

/// The overridable switches of rb-doctrine (to be re-exported for rb-sim's `apply_params`).
pub fn tunables() -> Vec<&'static rb_core::data::Tunable> {
    let mut v = vec![&I5_PLAN_PASSES, &I5_GO_ON_SILENCED, &I5_FIRE_ANSWER, &I5_WITHDRAW, &I5_FLANK_SAFETY, &I5_POST_GIVES_UP, &I5_ORDER_IN_FORCE, &I6_LAUNCHER_WORKS, &I7_FIRE_RATE, &I9_SIGHT, &I9_OPEN_RANGE, &I8_RENEW, &I8_RUSH, &I8_DEPLOY, &I8_PLAN_HEARD, &I8_BOUND_ROUTE, &IDENT_CHALLENGE, &I10_WALL_PLACE, &AVOID_SEALED_COVER, &IGNORE_COWERING_AT_SURRENDER];
    v.extend(crate::cavalry::tunables());
    v.extend(crate::opening::tunables());
    v
}

/// Is a switch on? For a measurement without a build, `RB_DOCTRINE_OFF=NAME,NAME` (read once
/// per process) turns the named switches off, `RB_DOCTRINE_ON` on. The result caches
/// include both lists in the key.
#[inline]
pub(crate) fn on(s: &rb_core::data::Tunable) -> bool {
    static ENV: std::sync::Once = std::sync::Once::new();
    ENV.call_once(|| {
        for (var, to) in [("RB_DOCTRINE_OFF", 0.0), ("RB_DOCTRINE_ON", 1.0)] {
            if let Ok(v) = std::env::var(var) {
                for t in tunables() {
                    if v.split(',').any(|n| n.trim() == t.name) {
                        t.set(to);
                    }
                }
            }
        }
    });
    s.v() > 0.5
}

/// Bearing from `a` to `b`, radians (0 = east, counter-clockwise).
pub(crate) fn bearing(a: V2, b: V2) -> f64 { (b - a).angle() }

/// Offset of slot `k` (leader = 0) in a formation, in a local frame where +x is the direction
/// of movement and +y is to the left. `d` is the interval between men, m.
pub(crate) fn formation_offset(f: Formation, k: usize, d: f64) -> V2 {
    if k == 0 {
        return V2::ZERO;
    }
    let rank = k.div_ceil(2) as f64;
    let side = if k % 2 == 1 { -1.0 } else { 1.0 }; // odd slots right, even slots left
    match f {
        Formation::File => V2::new(-(k as f64) * d, 0.0),
        Formation::Column => V2::new(-rank * d, side * d * 0.5),
        Formation::Wedge => V2::new(-rank * d * 0.7, side * rank * d * 0.7),
        Formation::Line => V2::new(0.0, side * rank * d),
        Formation::Skirmish => V2::new(-((k % 2) as f64) * d * 0.3, side * rank * d),
    }
}

/// Local (forward, left) offset to world position.
pub(crate) fn to_world(origin: V2, heading: f64, local: V2) -> V2 { origin + local.rotate(heading) }

/// 1-based slot of `me` among the unit's members, the acting leader excluded.
pub(crate) fn slot_index(b: &BilletView, me: PersonId) -> usize {
    let mut k = 0;
    for &m in &b.unit_members {
        if Some(m) == b.unit_leader {
            continue;
        }
        k += 1;
        if m == me {
            return k;
        }
    }
    1
}

/// A point the task is about (destination, position, objective).
pub(crate) fn task_point(t: &Task) -> Option<V2> {
    match *t {
        Task::Move { to, .. } => Some(to),
        Task::Assault { obj } => Some(obj),
        Task::SupportByFire { pos, .. } => Some(pos),
        Task::Defend { pos, .. } => Some(pos),
        Task::Withdraw { to } => Some(to),
        Task::Rally { at } => Some(at),
        Task::Halt | Task::Suppress { .. } | Task::Signal { .. } | Task::Word { .. } => None,
    }
}

/// The order in force for me: the latest addressed to my unit, else to my parent unit.
/// An order whose trigger has not yet fired (a pre-loaded "on the signal, shift fire") does not
/// displace an active one: it is current only if no active order is held (the unit then waits
/// for its signal). A signal to give (`Task::Signal`) is never the order in force.
pub(crate) fn current_order(obs: &Observation, sources: &[&[Order]], codes: &[(u8, Time)]) -> Option<Order> {
    let b = obs.billet;
    let mut best: Option<(bool, u8, Time, u64, &Order)> = None;
    for list in sources {
        for o in list.iter() {
            let prio = if o.to == b.unit { 2 } else if Some(o.to) == b.parent_unit { 1 } else { continue };
            if matches!(o.task, Task::Signal { .. } | Task::Word { .. }) {
                continue;
            }
            let active = trigger_met(o, obs, codes);
            // An order held for a time or a signal counts from when it came into force, not from
            // when it was given: the raid's withdrawal at its time, or on the whistle, replaces
            // an order given after it was pre-loaded (a squad's new route, its own going on at a
            // position; docs/31 §9.6). Before, a later order kept a timetabled withdrawal from
            // ever taking effect.
            let at = if active && on(&I5_ORDER_IN_FORCE) { o.issued_at.max(fired_at(o, codes)) } else { o.issued_at };
            let better = match best {
                None => true,
                Some((a, p, ti, i, _)) => (active && !a) || (active == a && (prio > p || (prio == p && (at > ti || (at == ti && o.id > i))))),
            };
            if better {
                best = Some((active, prio, at, o.id, o));
            }
        }
    }
    best.map(|b| b.4.clone())
}

/// When an active order's trigger fired, as far as he knows: its time, or the first hearing of
/// its signal; an order in force at once (or on a phase line) from when it was given.
fn fired_at(o: &Order, codes: &[(u8, Time)]) -> Time {
    match o.trigger {
        Trigger::AtTime(at) => at,
        Trigger::OnCode(c) => codes.iter().filter(|&&(k, _)| k == c).map(|&(_, t)| t).fold(f64::INFINITY, f64::min).min(1e12),
        Trigger::Now | Trigger::OnLine { .. } => o.issued_at,
    }
}

/// Has the order's trigger fired, given the whistle codes heard and what I believe of where my
/// comrades are (a phase line)?
pub(crate) fn trigger_met(o: &Order, obs: &Observation, codes: &[(u8, Time)]) -> bool {
    match o.trigger {
        Trigger::Now => true,
        Trigger::AtTime(at) => obs.t >= at,
        Trigger::OnCode(c) => codes.iter().any(|&(k, _)| k == c),
        Trigger::OnLine { unit, a, b } => on_line(obs, unit, a, b),
    }
}

/// Do I believe a man of `unit` is on or past the phase line `a`→`b` (docs/16 §2.3)? Of my own
/// unit (or the unit over it): myself, my unit leader or a comrade of my unit as last seen in
/// the last minute, or the leader of a unit under mine; of a unit under me: its leader; a
/// leader as last seen in the last 3 min.
pub(crate) fn on_line(obs: &Observation, unit: UnitId, a: V2, b: V2) -> bool {
    let b_ = obs.billet;
    let t = obs.t;
    let past = |p: V2| Trigger::past_line(a, b, p);
    let seen = |who: PersonId, fresh: f64| obs.belief.friend(who).is_some_and(|f| t - f.at <= fresh && past(f.pos));
    if unit == b_.unit || Some(unit) == b_.parent_unit {
        return past(obs.me.pos)
            || b_.unit_leader.is_some_and(|l| seen(l, 60.0))
            || b_.unit_members.iter().any(|&m| m != obs.me.id && seen(m, 60.0))
            || b_.subordinates.iter().any(|&(_, l)| l.is_some_and(|l| seen(l, 180.0)));
    }
    b_.subordinates.iter().any(|&(u, l)| u == unit && l.is_some_and(|l| seen(l, 180.0)))
}

/// Can the person start speaking now? Not in the middle of an utterance (the kernel allows one
/// at a time), nor while his hands and attention are taken.
pub(crate) fn can_say(obs: &Observation) -> bool {
    obs.me.speaking_until.is_none() && !matches!(obs.me.busy, Busy::Speaking { .. } | Busy::Treating { .. } | Busy::Throwing { .. })
}

/// Voice channel that reaches `dist` metres given the reach estimates, if any.
pub(crate) fn voice_for(dist: f64, reach: (f64, f64)) -> Option<Channel> {
    if dist <= reach.0 {
        Some(Channel::Voice { shout: false })
    } else if dist <= reach.1 {
        Some(Channel::Voice { shout: true })
    } else {
        None
    }
}

/// Deterministic random stream for one person at one time (P7).
pub(crate) fn rng_for(obs: &Observation, salt: u64) -> Rng {
    Rng::stream(obs.seed, &[rb_core::rng::tag::DOCTRINE, obs.me.id.0 as u64, obs.t.to_bits(), salt])
}

/// Speech level at 1 m, dB: normal voice and a shout.
pub(crate) const VOICE_DB: f64 = 60.0;
pub(crate) const SHOUT_DB: f64 = 88.0;
/// Signal-to-noise margin a full order needs to be understood reliably, dB; a short drill
/// command (two words, expected) gets through with less.
pub(crate) const ORDER_MARGIN_DB: f64 = 10.0;
pub(crate) const COMMAND_MARGIN_DB: f64 = 6.0;

/// Distance, m, at which speech of `level_1m` dB still clears `noise_db` by `margin` dB:
/// level − 20·log10(r) − 0.005·r − noise ≥ margin (spherical spreading plus air absorption).
pub(crate) fn voice_reach(level_1m: f64, noise_db: f64, margin: f64) -> f64 {
    let excess = |r: f64| level_1m - 20.0 * r.log10() - 0.005 * r - noise_db - margin;
    if excess(1.0) < 0.0 {
        return 1.0;
    }
    let (mut lo, mut hi) = (1.0f64, 3000.0f64);
    if excess(hi) >= 0.0 {
        return hi;
    }
    if rb_core::FAST_NUMERICS {
        // Safeguarded Newton on the decreasing, convex excess: a few log10 calls instead of 50
        // bisection steps; agrees with the bisection to ~1e-9 m (rb_core::FAST_NUMERICS).
        let d = |r: f64| -20.0 / (r * std::f64::consts::LN_10) - 0.005;
        let mut r = 10f64.powf((level_1m - noise_db - margin) / 20.0).clamp(lo, hi);
        for _ in 0..30 {
            let e = excess(r);
            if e >= 0.0 { lo = r } else { hi = r }
            let mut next = r - e / d(r);
            if !(next > lo && next < hi) { next = 0.5 * (lo + hi); }
            if (next - r).abs() <= 1e-10 * r { return if excess(next) >= 0.0 { next } else { lo.max(next - 1e-9 * r) } }
            r = next;
        }
        return lo;
    }
    for _ in 0..50 {
        let mid = 0.5 * (lo + hi);
        if excess(mid) >= 0.0 { lo = mid } else { hi = mid }
    }
    lo
}

/// A two-entry memo of a pure function, keyed on the bits of its arguments (performance only,
/// docs/05-performance.md §10): a man who holds still asks the same terrain questions at every
/// decision. A hit returns the value computed earlier from the same arguments, so results are
/// identical bit for bit.
#[derive(Clone, Debug)]
pub(crate) struct Memo<const K: usize, V: Copy> {
    e: [Option<([u64; K], V)>; 2],
    next: u8,
}
impl<const K: usize, V: Copy> Default for Memo<K, V> {
    fn default() -> Self { Memo { e: [None, None], next: 0 } }
}
impl<const K: usize, V: Copy> Memo<K, V> {
    #[inline]
    pub(crate) fn get(&mut self, key: [u64; K], f: impl FnOnce() -> V) -> V {
        for (k, v) in self.e.iter().flatten() {
            if *k == key { return *v }
        }
        let v = f();
        self.e[self.next as usize] = Some((key, v));
        self.next ^= 1;
        v
    }
}

/// A move from the person's own position. A formation slot or fallback
/// search centre need not be on the same side of a wall as the person.
pub(crate) fn cover_from_here(map: &Terrain, from: V2, threat: V2, radius: f64) -> Option<V2> {
    if on(&AVOID_SEALED_COVER) { map.cover_from_here(from, threat, radius) }
    else { map.cover_near(from, threat, radius) }
}

/// Memoised terrain queries and voice reach of one man's controller (`Memo`). Valid for one
/// terrain: the map's identity and shape are checked on every use, and a different map clears it.
#[derive(Clone, Debug, Default)]
pub(crate) struct TerrainMemo {
    map: (usize, usize, usize, usize, usize),
    prepared: Memo<3, Option<Posture>>,
    spot: Memo<4, (V2, Posture, bool)>,
    cover: Memo<5, Option<V2>>,
    cover_walls: Option<(u64, u64)>,
    reach: Memo<1, ((f64, f64), f64)>,
}
impl TerrainMemo {
    fn check(&mut self, map: &Terrain) {
        let id = (map as *const Terrain as usize, map.walls.len(), map.excavations.len(), map.nx, map.ny);
        if id != self.map { *self = TerrainMemo { map: id, ..TerrainMemo::default() }; }
    }
    /// `prepared_position(map, p, facing)`.
    pub(crate) fn prepared_position(&mut self, map: &Terrain, p: V2, facing: f64) -> Option<Posture> {
        self.check(map);
        self.prepared.get([p.x.to_bits(), p.y.to_bits(), facing.to_bits()], || prepared_position(map, p, facing))
    }
    /// `fighting_spot(map, slot, facing, radius)`.
    pub(crate) fn fighting_spot(&mut self, map: &Terrain, slot: V2, facing: f64, radius: f64) -> (V2, Posture, bool) {
        self.check(map);
        self.spot.get([slot.x.to_bits(), slot.y.to_bits(), facing.to_bits(), radius.to_bits()], || fighting_spot(map, slot, facing, radius))
    }
    pub(crate) fn cover_near(&mut self, map: &Terrain, at: V2, threat: V2, radius: f64) -> Option<V2> {
        self.cover(map, at, threat, radius, false)
    }
    pub(crate) fn cover_from_here(&mut self, map: &Terrain, from: V2, threat: V2, radius: f64) -> Option<V2> {
        self.cover(map, from, threat, radius, on(&AVOID_SEALED_COVER))
    }
    fn cover(&mut self, map: &Terrain, at: V2, threat: V2, radius: f64, local: bool) -> Option<V2> {
        self.check(map);
        // A breach can reopen a room without changing the number of walls.
        // Keep checked destinations distinct from unrestricted searches.
        let walls = (local && map.rules.walls_block).then(|| {
            let gen = map.walls_gen();
            (gen, if gen == 0 { map.version } else { 0 })
        });
        if self.cover_walls != walls {
            self.cover_walls = walls;
            self.cover = Memo::default();
        }
        self.cover.get([at.x.to_bits(), at.y.to_bits(), threat.x.to_bits(), threat.y.to_bits(), radius.to_bits()], || {
            if walls.is_some() { map.cover_from_here(at, threat, radius) }
            else { map.cover_near(at, threat, radius) }
        })
    }
    /// Voice reach in noise `noise_db`: ((voice, shout) for an order, shout for a drill command).
    pub(crate) fn reach(&mut self, noise_db: f64) -> ((f64, f64), f64) {
        let n = noise_db;
        self.reach.get([n.to_bits()], || ((voice_reach(VOICE_DB, n, ORDER_MARGIN_DB), voice_reach(SHOUT_DB, n, ORDER_MARGIN_DB)), voice_reach(SHOUT_DB, n, COMMAND_MARGIN_DB)))
    }
}

/// Height of the wall a cover spot found by `Terrain::cover_near` lies behind, if the wall
/// faces the threat direction `fwd` (a wall running toward the enemy gives no frontal cover).
pub(crate) fn wall_behind(map: &Terrain, spot: V2, fwd: V2) -> Option<f64> {
    let mut best: Option<(f64, f64)> = None;
    map.for_walls_near(spot, map.max_wall_half_thickness() + 1.0, |_, w| {
        let (d, _) = point_segment(spot, w.a, w.b);
        let n = (w.b - w.a).norm().perp();
        if n.dot(fwd).abs() < 0.5 || d > w.thickness_m * 0.5 + 1.0 {
            return;
        }
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, w.height_m));
        }
    });
    best.map(|b| b.1)
}

/// A fighting position near `slot` facing `facing`: behind a wall within `radius` m if there is
/// one between the slot and the enemy (kneeling behind a wall of 0.6–1.2 m to see and fire over
/// it, prone behind anything else), else prone where he is.
pub(crate) fn fighting_spot(map: &Terrain, slot: V2, facing: f64, radius: f64) -> (V2, Posture, bool) {
    let fwd = V2::from_angle(facing);
    if let Some(c) = map.cover_near(slot, slot + fwd * 300.0, radius) {
        if c.dist(slot) <= radius + 1.0 {
            if let Some(h) = wall_behind(map, c, fwd) {
                // (with WALL_POSTURE: the posture the wall's top or a loophole of it allows, docs/36 §14)
                if let Some((p, at)) = crate::opening::wall_posture_on().then(|| crate::opening::wall_in_front(map, c, fwd, map.max_wall_half_thickness() + 1.0, 0.5)).flatten().and_then(|(_, w)| crate::opening::fire_posture(map, c, &w, radius)) { return (map.clamp(at.unwrap_or(c)), p, true) }
                let p = if (0.6..=1.2).contains(&h) { Posture::Kneeling } else { Posture::Prone };
                return (map.clamp(c), p, true);
            }
        }
    }
    (map.clamp(slot), Posture::Prone, false)
}

/// Is `p` a prepared fighting position facing `facing`: inside an excavation (foxhole, trench,
/// weapon pit), or behind a parapet (a wall facing the enemy) within 1.5 m in front of it?
/// Returns the posture to fight from: standing in an excavation (on its floor or fire step, head
/// and shoulders above the parapet: FM 21-100, 1941; FM 5-15, 1944), kneeling behind a 0.6–1.2 m
/// wall, prone behind anything lower.
/// FM 7-10 (1942) and FM 21-100: in a prepared defence each man has his own foxhole, sited in
/// advance with his sector of fire; he stays in it and does not move to a new place on a fresh
/// order unless told to (grade C, doctrine text).
pub(crate) fn prepared_position(map: &Terrain, p: V2, facing: f64) -> Option<Posture> {
    if map.excavation_at(p).is_some() {
        return Some(Posture::Standing);
    }
    let fwd = V2::from_angle(facing);
    let mut best: Option<(f64, f64)> = None;
    map.for_walls_near(p, 1.5, |_, w| {
        let (d, u) = point_segment(p, w.a, w.b);
        let n = (w.b - w.a).norm().perp();
        let on = w.a.lerp(w.b, u);
        if n.dot(fwd).abs() < 0.7 || d > 1.5 || (on - p).dot(fwd) <= 0.0 {
            return;
        }
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, w.height_m));
        }
    });
    // (with WALL_POSTURE: the posture the wall's top or a loophole of it within reach allows, docs/36 §14)
    if crate::opening::wall_posture_on() && best.is_some() {
        if let Some((p, _)) = crate::opening::wall_in_front(map, p, fwd, 1.5, 0.7).and_then(|(_, w)| crate::opening::fire_posture(map, p, &w, crate::opening::HOLE_REACH_M)) { return Some(p) }
    }
    best.map(|(_, h)| if (0.6..=1.2).contains(&h) { Posture::Kneeling } else { Posture::Prone })
}

/// Where a smoke grenade should land to screen the line of sight from `threat` to `screen`
/// (the men to be hidden), thrown by a man at `me`: about 20 m out toward the threat, shifted
/// upwind across the line of sight so that the cloud drifts over it. Within `max_throw` m.
pub(crate) fn smoke_point(me: V2, screen: V2, threat: V2, wind: V2, max_throw: f64) -> V2 {
    let dir = (threat - screen).norm();
    let base = screen + dir * 20.0;
    // component of "upwind" across the line of sight
    let up = -wind;
    let across = up - dir * up.dot(dir);
    let shift = (wind.len() * 4.0).min(12.0);
    let p = base + across.norm() * shift;
    let d = p.dist(me);
    if d > max_throw { me + (p - me).norm() * max_throw } else { p }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Motion {
    Go(V2, Pace),
    Stay,
}

/// How a winning motion affects the next routine return to a fixed post.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum MotionKind {
    #[default]
    Ordinary,
    /// Interrupt the return briefly without assigning a new place.
    Diversion,
    /// A diversion that can also become a local substitute once occupied.
    Adjustment,
}

/// What the layers want this step; resolved into acts by `Individual::finish`.
/// Competing wishes are settled by priority (higher wins, ties go to the later call).
/// Priorities used: 10-40 tasking and drills, 45-55 aid, 60 reflex under fire,
/// 70-80 fire and movement / assault / runner, 90 pinned, 95 runner crawling, 100 broken.
#[derive(Debug, Default)]
pub(crate) struct Plan {
    pub motion: Option<(Motion, u8)>,
    pub motion_kind: MotionKind,
    pub posture: Option<(Posture, u8)>,
    pub face: Option<f64>,
    /// A reflex towards the estimated threat, distinct from an assigned direction.
    pub face_threat: bool,
    pub watch: Option<Option<(f64, f64)>>,
    pub weapon: Vec<Act>,
    pub grenade: Option<V2>,
    pub smoke: Option<V2>,
    pub hold_fire: bool,
    pub say: Option<Act>,
    /// Break off the utterance in progress before `say` (something urgent cuts in).
    pub interrupt: bool,
    pub treat: Option<PersonId>,
    /// Lie flat even in a dug position (a grenade in the bay: the floor, not a crouch).
    pub flat: bool,
    pub why: Option<(&'static str, u8)>,
}

impl Plan {
    pub fn turn_to_threat(&mut self, b: f64) { self.face = Some(b); self.face_threat = true; }

    fn set_motion(&mut self, prio: u8, m: Motion, kind: MotionKind, why: &'static str) {
        if self.motion.is_none_or(|(_, p)| prio >= p) {
            self.motion = Some((m, prio));
            self.motion_kind = kind;
        }
        self.note(prio, why);
    }
    pub fn go(&mut self, to: V2, pace: Pace, prio: u8, why: &'static str) { self.set_motion(prio, Motion::Go(to, pace), MotionKind::Ordinary, why) }
    pub fn divert(&mut self, m: Motion, prio: u8, why: &'static str) { self.set_motion(prio, m, MotionKind::Diversion, why) }
    pub fn adjust(&mut self, to: V2, pace: Pace, prio: u8, why: &'static str) {
        self.set_motion(prio, Motion::Go(to, pace), MotionKind::Adjustment, why)
    }
    pub fn stay(&mut self, prio: u8, why: &'static str) { self.set_motion(prio, Motion::Stay, MotionKind::Ordinary, why) }
    pub fn set_posture(&mut self, prio: u8, p: Posture) {
        if self.posture.is_none_or(|(_, q)| prio >= q) {
            self.posture = Some((p, prio));
        }
    }
    pub fn note(&mut self, prio: u8, why: &'static str) {
        if self.why.is_none_or(|(_, p)| prio >= p) {
            self.why = Some((why, prio));
        }
    }
    /// Cut into my own utterance in progress with `a` (an urgent drill command). Takes the
    /// speaking slot even if a layer already claimed it.
    pub fn cut_in(&mut self, a: Act) {
        self.interrupt = true;
        self.say = Some(a);
    }
    /// Claim the single speaking slot of this step.
    pub fn say(&mut self, a: Act) -> bool {
        if self.say.is_none() {
            self.say = Some(a);
            true
        } else {
            false
        }
    }
}

/// Small ring of recent reasons.
#[derive(Clone, Debug)]
pub(crate) struct ReasonLog {
    pub last: &'static str,
    pub ring: VecDeque<(Time, &'static str)>,
}
impl Default for ReasonLog {
    fn default() -> Self { ReasonLog { last: "not yet stepped", ring: VecDeque::new() } }
}
impl ReasonLog {
    pub fn note(&mut self, t: Time, why: &'static str) {
        self.last = why;
        if self.ring.back().map(|x| x.1) != Some(why) {
            self.ring.push_back((t, why));
            if self.ring.len() > 16 {
                self.ring.pop_front();
            }
        }
    }
}

/// Height of a grenade burst aimed at `at`: on the floor of an open cut (it drops in), else on
/// the ground (or on the log cover of a covered hole), m above datum (as rb-effects).
pub(crate) fn burst_z(map: &Terrain, at: V2) -> f64 { map.burst_base(at) + 0.3 }

/// Is `p` inside an excavation on the map?
pub(crate) fn in_cut(map: &Terrain, p: V2) -> bool { map.excavation_at(p).is_some() }

#[cfg(test)]
mod cover_tests {
    use super::*;
    use rb_core::terrain::{Material, Wall};

    #[test]
    fn cover_reconsiders_a_breach_with_the_same_wall_count() {
        let mut t = Terrain::flat(200., 200., 4.);
        t.rules.walls_block = true;
        let corners = [(80.,70.),(120.,70.),(120.,90.),(80.,90.)].map(|(x,y)| V2::new(x,y));
        for i in 0..4 {
            t.walls.push(Wall { a: corners[i], b: corners[(i+1)%4], height_m: 5.,
                              thickness_m: 0.6, material: Material::Stone });
        }
        let from = V2::new(100., 98.);
        let threat = V2::new(100., 120.);
        let room = t.cover_near(from, threat, 12.).unwrap();
        let mut memo = TerrainMemo::default();
        t.index_walls();
        assert_eq!(memo.cover(&t, from, threat, 12., true), None);
        assert_eq!(memo.cover_near(&t, from, threat, 12.), Some(room));
        assert_eq!(memo.cover(&t, from, threat, 12., true), None);
        t.alter_wall(0, |w| w.height_m = 1.);
        assert_eq!(memo.cover(&t, from, threat, 12., true), Some(room));
        t.walls[0].height_m = 6.;
        t.index_walls();
        assert_eq!(memo.cover(&t, from, threat, 12., true), None);
        t.rules.walls_block = false;
        assert_eq!(memo.cover(&t, from, threat, 12., true), Some(room));
    }
}
