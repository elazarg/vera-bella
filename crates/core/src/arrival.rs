//! Arrivals and cues (docs/11 §2.7, K6): a unit or a vehicle that is not on the ground until a
//! time or an event, and an order given when an event happens.
//!
//! A **cue** is a condition on the state of the field that the umpire checks every tick, in the
//! vocabulary of the end rules (docs/11 §4): a time, able men of a side within a distance of a
//! point, none there, vehicles knocked out. Once it holds it stays met (`met_at`). It is the
//! scenario's, not a man's: it says what the record says happened when (the cavalry came up
//! after the second sally; the reserve was sent when the enemy reached the hill), and what the
//! units did then is their own doctrine's.
//!
//! An **arrival** holds a force's men (or a vehicle and its crew) off the field until its cue is
//! met: they wait `HOLD_OFFSET_M` beyond the map in x and y, past every sense and every weapon,
//! neither perceive nor decide (the kernel's schedule makes them inactive), and at the cue they
//! are put back, in one tick, exactly where the file built them, holding their orders. Before it
//! they are no one's target and see nothing; their side's count of men includes them (a unit on
//! its way is part of its side's strength). Empty in every file without `arrive_s` or `arrive_on`,
//! and then nothing in the kernel looks at it.
use crate::c2::Order;
use crate::platform::PlatformId;
use crate::world::World;
use crate::{PersonId, Side, Time, V2};

/// Where the men of an arrival wait: this far beyond their entry place along +x and +y, m. Past
/// any map and any sense (rb-senses `MAX_VISUAL_RANGE`, sound's `HEAR_MAX_M`, a vehicle's sights);
/// rb-sim's track records it at its far corner (16.4 km), off every map.
pub const HOLD_OFFSET_M: f64 = 50_000.0;

/// One condition of a cue (all of a cue's must hold).
#[derive(Clone, Debug, PartialEq)]
pub enum Cue {
    /// At or after this time, s.
    After(Time),
    /// At least `at_least` able men of `side` (on the field) within `within_m` of `at`.
    Near { side: Side, at: V2, within_m: f64, at_least: usize },
    /// No able man of `side` within `within_m` of `at`.
    Clear { side: Side, at: V2, within_m: f64 },
    /// Fewer than `share` of the side's men able (not hit, not broken; those still to arrive count).
    AbleBelow { side: Side, share: f64 },
    /// At least `at_least` of the side's vehicles knocked out.
    KnockedOut { side: Side, at_least: usize },
    /// A shot of `side` (a man's or a vehicle's) aimed within `within_m` of `at` (K7: read from the
    /// event log, latched once seen: "when the battery is fired on").
    FiredOn { side: Side, at: V2, within_m: f64 },
    /// A wall within `within_m` of `at` breached or brought down (the event log's `WallDamaged`
    /// at state 2, breached, or more: a gap blown in it; K7).
    Breached { at: V2, within_m: f64 },
}

/// A named cue and when it was first met.
#[derive(Clone, Debug)]
pub struct CueState {
    pub label: String,
    pub when: Vec<Cue>,
    pub met_at: Option<Time>,
    /// For each condition read from the event log (`Cue::from_log`): seen yet (latched).
    pub seen: Vec<bool>,
}

/// Men and vehicles held off the field until cue `cue` is met; each with the place it enters at.
#[derive(Clone, Debug)]
pub struct Arrival {
    pub label: String,
    pub cue: usize,
    pub persons: Vec<(PersonId, V2)>,
    pub platforms: Vec<(PlatformId, V2)>,
    pub arrived_at: Option<Time>,
}

/// An order given when cue `cue` is met (issued then, held by `holders`).
#[derive(Clone, Debug)]
pub struct CuedOrder {
    pub cue: usize,
    pub order: Order,
    pub holders: Vec<PersonId>,
    pub given_at: Option<Time>,
}

#[derive(Clone, Debug, Default)]
pub struct Arrivals {
    pub cues: Vec<CueState>,
    pub list: Vec<Arrival>,
    pub orders: Vec<CuedOrder>,
    /// Events of the log read for the cues' log conditions so far.
    pub log_seen: usize,
    /// Per person (index = PersonId): off the field, awaiting arrival or already departed.
    pub held: Vec<bool>,
}

impl Arrivals {
    /// Nothing to check (every file without arrivals or cues).
    pub fn is_empty(&self) -> bool { self.cues.is_empty() }
    /// Is man `i` still off the field?
    #[inline]
    pub fn held(&self, i: usize) -> bool { self.held.get(i).copied().unwrap_or(false) }
    /// Anything still to come (an arrival or a cued order not yet given)?
    pub fn pending(&self) -> bool {
        self.list.iter().any(|a| a.arrived_at.is_none()) || self.orders.iter().any(|o| o.given_at.is_none())
    }
    /// A person can leave without a pending return. Keep the same roster ID
    /// and the same off-field convention used by scheduled arrivals.
    pub fn depart(w: &mut World, id: PersonId) {
        if w.arrivals.held(id.0 as usize) { return }
        w.arrivals.held.resize(w.persons.len(), false);
        w.arrivals.held[id.0 as usize] = true;
        let p = w.person_mut(id);
        p.pos = p.pos + V2::new(HOLD_OFFSET_M, HOLD_OFFSET_M);
        p.vel = V2::ZERO;
        p.move_to = None;
    }

    /// Hold `persons` and `platforms` off the field until cue `cue`: each is moved
    /// `HOLD_OFFSET_M` away from where it stands, which is where it will enter.
    pub fn hold(w: &mut World, label: &str, cue: usize, persons: &[PersonId], platforms: &[PlatformId]) {
        let off = V2::new(HOLD_OFFSET_M, HOLD_OFFSET_M);
        let n = w.persons.len();
        if w.arrivals.held.len() < n { w.arrivals.held.resize(n, false); }
        let mut ps = Vec::with_capacity(persons.len());
        for &id in persons {
            let p = w.person_mut(id);
            ps.push((id, p.pos));
            p.pos = p.pos + off;
            w.arrivals.held[id.0 as usize] = true;
        }
        let mut pls = Vec::with_capacity(platforms.len());
        for &id in platforms {
            let pl = w.platform_mut(id);
            pls.push((id, pl.pos));
            pl.pos = pl.pos + off;
        }
        w.arrivals.list.push(Arrival { label: label.to_string(), cue, persons: ps, platforms: pls, arrived_at: None });
    }
}

impl Cue {
    /// Does this condition hold in `w` now? Men still off the field are not near anything.
    pub fn holds(&self, w: &World) -> bool {
        let able = |i: usize| { let p = &w.persons[i]; p.can_act() && !p.is_casualty() && !w.arrivals.held(i) };
        let near = |s: Side, at: V2, r: f64| (0..w.persons.len()).filter(|&i| w.persons[i].side == s && able(i) && w.persons[i].pos.dist(at) < r).count();
        match *self {
            Cue::After(t) => w.t >= t,
            Cue::Near { side, at, within_m, at_least } => near(side, at, within_m) >= at_least,
            Cue::Clear { side, at, within_m } => near(side, at, within_m) == 0,
            Cue::AbleBelow { side, share } => {
                let (mut n, mut a) = (0usize, 0usize);
                for p in w.persons.iter().filter(|p| p.side == side) {
                    n += 1;
                    if p.can_act() && !p.is_casualty() && !p.nerve.state.routed() { a += 1; }
                }
                (a as f64) < share * n as f64
            }
            Cue::KnockedOut { side, at_least } => w.platforms.iter().filter(|pl| pl.side == side && pl.knocked_out).count() >= at_least,
            // (read from the event log as it grows: rb-sim kernel `arrivals`, `CueState::seen`)
            Cue::FiredOn { .. } | Cue::Breached { .. } => false,
        }
    }
    /// Is this a condition read from the event log (latched when an event shows it)?
    pub fn from_log(&self) -> bool { matches!(self, Cue::FiredOn { .. } | Cue::Breached { .. }) }
    /// Does event `e` show this condition met?
    pub fn seen_in(&self, e: &crate::events::Event, w: &World) -> bool {
        use crate::events::Event;
        match (self, e) {
            (Cue::FiredOn { side, at, within_m }, Event::Shot { shooter, aim, .. }) => w.persons[shooter.0 as usize].side == *side && aim.dist(*at) <= *within_m,
            (Cue::FiredOn { side, at, within_m }, Event::PlatformShot { platform, aim, .. }) => w.platforms[platform.0 as usize].side == *side && aim.dist(*at) <= *within_m,
            (Cue::Breached { at, within_m }, Event::WallDamaged { at: p, state, .. }) => *state >= 2 && p.dist(*at) <= *within_m,
            _ => false,
        }
    }
}
