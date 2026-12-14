//! Fidelity policy and the Element model of a squad (P9, framework section 13a).
//!
//! A unit is simulated at Entity fidelity (each soldier by the full models) whenever an
//! opponent could interact with it within the look-ahead, or a human seat or observer is near.
//! Otherwise it is an Element: one body moving along its leader's route; per-person records
//! (position in the unit's layout, energy, fatigue) are booked in closed form. Switching
//! conserves the declared invariants, checked by `invariants` on every switch.
//!
//! **When a unit coarsens** (`apply`, every policy period): its layout is steady (at rest or on
//! the march: `settle_s`), no able opponent is within `coarsen_m` of any member, it has not been
//! fired on for `quiet_s`, its leader believes no hostile within `coarsen_m`, and no seat or
//! observer focus is on it.
//!
//! **What an Element does** (`element_step`): it moves along the leader's route with the Entity
//! speed law and carries its members in the layout they held when it coarsened. Where the route
//! turns, each man turns where the leader did (`column_place`, a column movement), so road
//! moves with bends stay coarse. Each follower keeps station on the leader by a reduced model of the
//! doctrine's (`keep_station`: he falls back and hurries in bursts when slower than the leader),
//! and his energy and fatigue are booked by Pandolf at his own speed. The layout is the record
//! of where the men actually were, not a doctrinal template (rule 3, framework §13a): it is the
//! template as the fine model realised it, gun numbers, scouts and stragglers included.
//!
//! **When it refines** (the reason is counted in `LodState::refined`):
//! - "range": an able opponent within `refine_m`, the detection bound plus look-ahead;
//! - "contact" / "fire": its leader believes a hostile within `refine_m`, or it was fired on;
//! - "order": an order, command or signal reaches it, or its leader gives one to it (a
//!   formation change or a new task starts a transient the rigid layout does not represent);
//! - "move from rest": its leader moves off after a halt of `rest_s` or more;
//! - "turn": the route turns by more than `turn_refine_rad` (more than a right angle);
//! - "terrain": a member would enter or leave vegetation that changes his speed, or a work;
//! - "wall": on a map where walls block (`TerrainRules::walls_block`), a member would cross a
//!   wall or step onto its footprint heading into it (climbing, or going round one he cannot
//!   climb, is the fine model's: the element would carry him through);
//! - "seat" / "focus": a human seat or an observer's focus (`Sim::set_focus`) is on it.
use crate::kernel::{base_speed, Sim};
use crate::physique;
use rb_core::events::Event;
use rb_core::geom::angle_diff;
use rb_core::org::{ElementState, Fidelity};
use rb_core::person::{Pace, Posture};
use rb_core::terrain::Terrain;
use rb_core::{UnitId, V2};
use std::collections::BTreeMap;

/// Period of the fidelity policy with the default kernel periods (50 ticks of 0.1 s), s.
pub const POLICY_PERIOD_S: f64 = 5.0;

#[derive(Clone, Debug)]
pub struct FidelityPolicy {
    pub enabled: bool,
    /// Refine when any able opponent is within this distance of a member, m: the detection
    /// bound plus look-ahead movement (`FidelityPolicy::derived`).
    pub refine_m: f64,
    /// Coarsen only beyond this distance (hysteresis), m.
    pub coarsen_m: f64,
    /// Refine around human seats within this distance, m.
    pub seat_m: f64,
    /// Do not coarsen within this many seconds of the unit taking fire.
    pub quiet_s: f64,
    /// Coarsen only a unit whose layout is steady: no member's position relative to the leader
    /// has changed by more than `settle_m` over the last `settle_s` (a column strung out on the
    /// march, or a unit at rest). The Element carries its members rigidly, so it represents
    /// steady states only; the transient of men falling into their places is left to the fine
    /// model (rule 3, framework §13a).
    pub settle_s: f64,
    pub settle_m: f64,
    /// A halt of the element shorter than this is not rest: moving on after it does not refine
    /// (a leader who reaches a waypoint and goes on keeps his men in their places). After a
    /// longer halt the men fall in again behind the moving leader, a transient.
    pub rest_s: f64,
    /// Turns of the route below this do not move the layout (heading noise of the leader's
    /// re-steering), rad.
    pub turn_deadband_rad: f64,
    /// A turn of the route beyond this refines the unit, rad. Smaller turns are followed by the
    /// column model (`column_place`: each man turns where the leader turned, FM 22-5 column
    /// movements); a turn of more than a right angle (a countermarch) is a transient the
    /// layout does not represent.
    pub turn_refine_rad: f64,
    /// Relative change in a member's vegetation speed factor that counts as a terrain
    /// transition (fine men slow one by one as they enter a wood or a field of grain).
    pub veg_step: f64,
}

impl FidelityPolicy {
    /// The distances from the detection bound: no opponent can see a member of an Element,
    /// and none can come within `detect_m` before the next policy step. The look-ahead is both
    /// sides closing at a rush (`base_speed(Rush)`) for two policy periods (the check runs once
    /// per period and refinement must come before the interaction, framework §13a).
    pub fn derived(detect_m: f64, period_s: f64) -> FidelityPolicy {
        let refine_m = detect_m + 2.0 * 2.0 * base_speed(Pace::Rush) * period_s;
        FidelityPolicy { enabled: true, refine_m, coarsen_m: refine_m + 200.0, seat_m: 300.0, quiet_s: 120.0, settle_s: 30.0, settle_m: 3.0,
            rest_s: 10.0, turn_deadband_rad: 0.15, turn_refine_rad: 1.75, veg_step: 0.05 }
    }
}
/// Derived from the senses' maximum visual range (1200 m): refine at 1284 m, coarsen at 1484 m.
impl Default for FidelityPolicy {
    fn default() -> Self { FidelityPolicy::derived(rb_senses::params::MAX_VISUAL_RANGE.v(), POLICY_PERIOD_S) }
}

/// An area a human player or observer is looking at (P9: fidelity follows attention). Units
/// with a member inside are refined and kept fine. A hook for the viewer and seats.
#[derive(Clone, Copy, Debug)]
pub struct Focus { pub at: V2, pub radius_m: f64 }

/// Policy state per unit.
#[derive(Clone, Debug, Default)]
pub struct LodState {
    /// Members' positions relative to the leader at the last policy step.
    pub rel: Vec<Vec<V2>>,
    /// Since when the layout has been steady.
    pub steady_since: Vec<f64>,
    /// When the element came to a halt (NaN while it moves).
    pub rest_since: Vec<f64>,
    /// Heading of the element's layout frame, rad.
    pub frame: Vec<f64>,
    /// Pace the element's leader moves at.
    pub pace: Vec<Pace>,
    /// Per person: how far he is behind his place in the element's layout, along the route, m
    /// (`keep_station`).
    pub lag: Vec<f64>,
    /// Per person: his place in the layout as (distance behind the leader along the route,
    /// offset to the left of it), m, recorded when the unit coarsened (`column_place`).
    pub place: Vec<(f64, f64)>,
    /// Per unit: the leader's track while an Element, as its turning points (position, distance
    /// the element had gone when it turned there), oldest first; the track runs on from the last
    /// one to the leader. The first point lies behind the rearmost man (`column_place`).
    pub track: Vec<Vec<(V2, f64)>>,
    /// Per unit: distance gone by the element since it coarsened, m.
    pub gone: Vec<f64>,
    /// Per unit: radius to which the track's corners are rounded, m: just more than the widest
    /// offset in the layout, so that the inside men's paths do not fold back.
    pub corner_r: Vec<f64>,
    pub focus: Vec<Focus>,
    /// Refinements by trigger, and coarsenings.
    pub refined: BTreeMap<&'static str, u64>,
    pub coarsened: u64,
    /// Man-seconds carried by elements (members of Element units, detached runners excluded).
    pub element_man_s: f64,
}

impl Sim {
    /// Where the player or observer is looking now (replaces the previous areas). Units with a
    /// member inside any area are refined at the next element step and stay fine.
    pub fn set_focus(&mut self, areas: Vec<Focus>) { self.lod.focus = areas; }
}

/// Quantities that every fidelity switch must conserve for a unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Invariants { pub headcount: usize, pub able: usize, pub rounds: u64, pub grenades: u64, pub energy_kj_bits: u64, pub fatigue_bits: u64, pub endurance_bits: u64, pub carried_kg_bits: u64 }

pub fn invariants(sim: &Sim, u: UnitId) -> Invariants {
    let w = &sim.w;
    let m = &w.unit(u).members;
    let ps = m.iter().map(|&i| w.person(i));
    Invariants {
        headcount: m.len(),
        able: ps.clone().filter(|p| p.can_act() && !p.is_casualty()).count(),
        rounds: ps.clone().map(|p| p.kit.weapon.as_ref().map_or(0, |ws| (ws.loaded + ws.spare) as u64)).sum(),
        grenades: ps.clone().map(|p| p.kit.grenades as u64).sum(),
        energy_kj_bits: ps.clone().map(|p| p.physio.energy_kj).sum::<f64>().to_bits(),
        fatigue_bits: ps.clone().map(|p| p.physio.fatigue).sum::<f64>().to_bits(),
        endurance_bits: ps.clone().map(|p| p.physio.endurance).sum::<f64>().to_bits(),
        carried_kg_bits: ps.map(|p| p.kit.carried_kg).sum::<f64>().to_bits(),
    }
}

fn ensure(sim: &mut Sim) {
    let (nu, n, t) = (sim.w.units.len(), sim.w.persons.len(), sim.w.t);
    let l = &mut sim.lod;
    l.rel.resize(nu, vec![]);
    l.steady_since.resize(nu, t);
    l.rest_since.resize(nu, f64::NAN);
    l.frame.resize(nu, 0.0);
    l.pace.resize(nu, Pace::Walk);
    l.lag.resize(n, 0.0);
    l.place.resize(n, (0.0, 0.0));
    l.track.resize(nu, vec![]);
    l.gone.resize(nu, 0.0);
    l.corner_r.resize(nu, 0.0);
}

/// Run the policy over leaf units (those with members and no children, plus HQs).
pub fn apply(sim: &mut Sim) {
    if !sim.policy.enabled { return }
    let t = sim.w.t;
    let nu = sim.w.units.len();
    ensure(sim);
    // Able men of every side, once per policy step.
    let able: Vec<(rb_core::Side, V2)> = sim.w.persons.iter().filter(|p| p.can_act()).map(|p| (p.side, p.pos)).collect();
    // Few men: the plain scan is cheaper than building the grid.
    let grid = (able.len() >= NEAREST_GRID_MIN).then(|| AbleGrid::new(&able, NEAREST_CELL_M));
    for ui in 0..nu {
        let u = UnitId(ui as u32);
        let unit = sim.w.unit(u);
        if unit.members.is_empty() { continue }
        // A unit still to arrive (docs/11 §2.7): left as it is, off the field (K6).
        if !sim.w.arrivals.is_empty() && unit.members.iter().any(|&m| sim.w.arrivals.held(m.0 as usize)) { continue }
        // A vehicle's crew: its own fidelity policy (kernel `platform`, docs/14).
        if !sim.w.aboard.is_empty() && unit.members.iter().any(|&m| sim.w.aboard_of(m).is_some()) { continue }
        // Steadiness of the layout (relative to the acting leader).
        let lp = sim.w.unit_leader(u).map_or(unit.members.first().map_or(V2::ZERO, |&m| sim.w.person(m).pos), |l| sim.w.person(l).pos);
        let rel: Vec<V2> = unit.members.iter().map(|&m| sim.w.person(m).pos - lp).collect();
        {
            let old = &sim.lod.rel[ui];
            let moved = old.len() != rel.len() || old.iter().zip(&rel).any(|(a, b)| !a.dist_le(*b, sim.policy.settle_m));
            if moved { sim.lod.steady_since[ui] = t; }
        }
        let steady = t - sim.lod.steady_since[ui] >= sim.policy.settle_s - 1e-9;
        // Nearest able opponent to any member, bounded below by his distance to the leader less
        // the unit's radius (conservative, and linear in the number of opponents).
        let radius = rel.iter().map(|r| r.len()).fold(0.0, f64::max);
        let side = unit.side;
        let nearest = match &grid {
            Some(g) => g.nearest_other(&able, side, lp),
            None => able.iter().filter(|(s, _)| *s != side).map(|(_, q)| q.dist(lp)).fold(f64::INFINITY, f64::min),
        } - radius;
        sim.lod.rel[ui] = rel;
        let want = match unit.fidelity {
            Fidelity::Entity => {
                let quiet = !unit.members.iter().any(|&m| sim.w.person(m).belief.under_fire_at.is_some_and(|f| t - f < sim.policy.quiet_s) || t - sim.struck_at(m) < sim.policy.quiet_s);
                if nearest > sim.policy.coarsen_m && steady && quiet && attention(sim, u).is_none() && believed_hostile(sim, u, sim.policy.coarsen_m).is_none() { Fidelity::Element } else { Fidelity::Entity }
            }
            Fidelity::Element => {
                if nearest <= sim.policy.refine_m { refine(sim, u, "range"); }
                else if let Some(why) = at_task(sim, u) { refine(sim, u, why); }
                continue
            }
        };
        if want != unit.fidelity { switch(sim, u, want); sim.lod.coarsened += 1; }
    }
}

/// Cell of the grid of able men for the nearest-opponent search, m, and the number of able men
/// from which the grid is used.
const NEAREST_CELL_M: f64 = 500.0;
const NEAREST_GRID_MIN: usize = 256;

/// Able men bucketed in square cells (a sorted list of (cell, index into `able`)), for the
/// distance to the nearest opponent: a ring search returning exactly the minimum of the full
/// scan (a minimum does not depend on the order of the values).
struct AbleGrid { cell: f64, items: Vec<(i64, i64, u32)>, lo: (i64, i64), hi: (i64, i64), sides: Vec<rb_core::Side> }

impl AbleGrid {
    fn cell_of(&self, p: V2) -> (i64, i64) { ((p.x / self.cell).floor() as i64, (p.y / self.cell).floor() as i64) }
    fn new(able: &[(rb_core::Side, V2)], cell: f64) -> AbleGrid {
        let mut g = AbleGrid { cell, items: Vec::with_capacity(able.len()), lo: (i64::MAX, i64::MAX), hi: (i64::MIN, i64::MIN), sides: Vec::new() };
        for (j, (s, q)) in able.iter().enumerate() {
            if !g.sides.contains(s) { g.sides.push(*s); }
            let (cx, cy) = g.cell_of(*q);
            g.lo = (g.lo.0.min(cx), g.lo.1.min(cy));
            g.hi = (g.hi.0.max(cx), g.hi.1.max(cy));
            g.items.push((cx, cy, j as u32));
        }
        g.items.sort_unstable();
        g
    }
    /// min over able men of another side than `side` of their distance to `p` (INFINITY: none).
    fn nearest_other(&self, able: &[(rb_core::Side, V2)], side: rb_core::Side, p: V2) -> f64 {
        if !self.sides.iter().any(|s| *s != side) { return f64::INFINITY }
        // Positions that are not finite: the full scan (no cell to start from).
        if !(p.x.is_finite() && p.y.is_finite()) || able.iter().any(|(_, q)| !(q.x.is_finite() && q.y.is_finite())) {
            return able.iter().filter(|(s, _)| *s != side).map(|(_, q)| q.dist(p)).fold(f64::INFINITY, f64::min);
        }
        let (cx, cy) = self.cell_of(p);
        let mut best = f64::INFINITY;
        let cell = |x: i64, y: i64, best: &mut f64| {
            let lo = self.items.partition_point(|e| (e.0, e.1) < (x, y));
            for e in &self.items[lo..] {
                if (e.0, e.1) != (x, y) { break }
                let (s, q) = able[e.2 as usize];
                if s != side { *best = best.min(q.dist(p)); }
            }
        };
        let mut r: i64 = 0;
        loop {
            if r == 0 { cell(cx, cy, &mut best); } else {
                for x in cx - r..=cx + r { cell(x, cy - r, &mut best); cell(x, cy + r, &mut best); }
                for y in cy - r + 1..=cy + r - 1 { cell(cx - r, y, &mut best); cell(cx + r, y, &mut best); }
            }
            // Every man outside rings 0..=r is more than r cells (less a margin for rounding)
            // away; and once the rings cover every occupied cell, nobody is left.
            if best < (r as f64 - 0.01) * self.cell { break }
            if cx - r <= self.lo.0 && cy - r <= self.lo.1 && cx + r >= self.hi.0 && cy + r >= self.hi.1 { break }
            r += 1;
        }
        best
    }
}

/// A seat or the observer's focus on unit `u`.
fn attention(sim: &Sim, u: UnitId) -> Option<&'static str> {
    if sim.unit_has_carry(u) { return Some("casualty carry") }
    if let Some(why) = at_task(sim, u) { return Some(why) }
    let unit = sim.w.unit(u);
    // Station keeping can require quick time. A living member who
    // cannot keep that gait needs individual steps, even on a quiet march.
    if unit.members.iter().any(|&m| {
        let p = sim.w.person(m);
        p.body.capacities.gait < rb_core::body::Gait::Quick && p.can_act()
            && (sim.w.riders.is_empty() || sim.w.mounted(m).is_none())
    }) { return Some("mobility") }
    let near = |at: V2, r: f64| unit.members.iter().any(|&m| sim.w.person(m).pos.dist_le(at, r));
    if sim.seats.iter().any(|&s| sim.w.person(s).unit == u || near(sim.w.person(s).pos, sim.policy.seat_m)) { return Some("seat") }
    if sim.lod.focus.iter().any(|f| near(f.at, f.radius_m)) { return Some("focus") }
    None
}

/// A member at a piece of work that takes time and is done man by man (docs/20 §15): engineer
/// work (a lane cleared, wire cut, a charge placed or re-primed), a lane of the unit left
/// unfinished that the next man of its party is to take up, or a wound being treated. The
/// Element carries its men in a rigid layout along the leader's route and stops each man's own
/// movement, so it would end the work (Merville, docs/56 §5.3: three lane parties coarsened at
/// 13,190 s and every lane stopped for good). A casualty carry is the same line, above.
fn at_task(sim: &Sim, u: UnitId) -> Option<&'static str> {
    let unit = sim.w.unit(u);
    let e = &sim.w.eng;
    if !e.work.is_empty() && unit.members.iter().any(|&m| e.work.get(m.0 as usize).is_some_and(|w| w.is_some()) && sim.w.person(m).can_act()) { return Some("task") }
    if e.left.iter().any(|l| !l.taken && l.unit == u && sim.w.t - l.t < crate::kernel::engineering::LEFT_OPEN_S) { return Some("task") }
    if unit.members.iter().any(|&m| matches!(sim.w.person(m).busy, rb_core::person::Busy::Treating { .. })) { return Some("task") }
    None
}

/// Does the unit's leader believe in a hostile (or unidentified) man within `r`, or that he is
/// under fire?
fn believed_hostile(sim: &Sim, u: UnitId, r: f64) -> Option<&'static str> {
    let l = sim.w.unit_leader(u)?;
    let p = sim.w.person(l);
    let b = &p.belief;
    if b.under_fire_at.is_some_and(|f| sim.w.t - f < sim.policy.quiet_s) { return Some("fire") }
    if b.contacts.iter().any(|c| c.side != Some(p.side) && !c.down && c.pos.dist_le(p.pos, r)) { return Some("contact") }
    None
}

/// Refine unit `u` (if coarse), counting the trigger.
pub fn refine(sim: &mut Sim, u: UnitId, why: &'static str) {
    if sim.w.unit(u).fidelity == Fidelity::Entity { return }
    switch(sim, u, Fidelity::Entity);
    *sim.lod.refined.entry(why).or_default() += 1;
}

/// Switch unit `u` to `want`, checking the conserved invariants.
pub fn switch(sim: &mut Sim, u: UnitId, want: Fidelity) {
    let t = sim.w.t;
    ensure(sim);
    let before = invariants(sim, u);
    match want { Fidelity::Element => aggregate(sim, u), Fidelity::Entity => disaggregate(sim, u) }
    let after = invariants(sim, u);
    assert_eq!(before, after, "fidelity switch must conserve invariants (unit {})", sim.w.unit(u).name);
    sim.w.log.push(Event::FidelityChange { t, unit: u, to: want });
    sim.stats.fidelity_switches += 1;
}

fn aggregate(sim: &mut Sim, u: UnitId) {
    let t = sim.w.t;
    let leader = sim.w.unit_leader(u).or(sim.w.unit(u).members.first().copied()).unwrap();
    let lp = sim.w.person(leader).pos;
    // The element keeps going where its leader was going; afterwards his decisions steer it (see `steer`).
    let dest = sim.w.person(leader).move_to;
    let heading = dest.map_or(sim.w.person(leader).facing, |d| (d - lp).angle());
    let speed = element_speed(sim, u, sim.w.person(leader).pace);
    // Each follower's lag is seeded from where he stands relative to his place in the fine
    // model (`keep_station` measures the lag from that place): a man walking to his place (his
    // move order is the doctrine's slot) is behind it by the distance along the route, at most
    // `tol` (taken farther behind, he would hurry at the quick time onto a place the fine man
    // only drifts toward); a man standing is within the doctrine's tolerance of it and waits
    // until he is beyond it, so he is taken as `tol` behind. Started at zero, followers kept
    // their recorded places and the slower ones then fell back a further `tol`: the Element
    // column ran 3.3 m behind the fine one (march, 6 seeds), 1.1 m ahead with the seed
    // (docs/05 §12.4).
    let (tol, far) = station_tolerance(sim, u);
    let along = V2::from_angle(heading);
    let (mut rear, mut wide) = (0.0f64, 0.0f64);
    for m in sim.w.unit(u).members.clone() {
        let p = sim.w.person(m);
        let lag0 = if m == leader || dest.is_none() { 0.0 } else { p.move_to.map_or(tol, |q| (q - p.pos).dot(along).max(0.0)).min(tol) };
        let rel = p.pos - lp;
        // His place: where he stands, `lag0` farther on along the route.
        let place = (-rel.dot(along) - lag0, rel.dot(along.perp()));
        sim.lod.lag[m.0 as usize] = lag0;
        sim.lod.place[m.0 as usize] = place;
        rear = rear.max(place.0 + lag0);
        wide = wide.max(place.1.abs());
    }
    let ui = u.0 as usize;
    // The track starts straight behind the leader, past the rearmost man.
    let back = rear.max(0.0) + far + TRACK_SPARE_M;
    sim.lod.track[ui] = vec![(lp - along * back, -back)];
    sim.lod.gone[ui] = 0.0;
    sim.lod.corner_r[ui] = wide + 1.0;
    // The element carries its men now: their own movement orders lapse (a unit coarsened on the
    // march must not leave them "moving" after the element has stopped).
    for m in sim.w.unit(u).members.clone() {
        let p = sim.w.person_mut(m);
        if p.carrying.is_none() { p.move_to = None; }
    }
    sim.lod.frame[ui] = heading;
    sim.lod.pace[ui] = sim.w.person(leader).pace;
    // Coarsened at rest: it has rested (its layout was steady for `settle_s`).
    sim.lod.rest_since[ui] = if dest.is_none() { t - sim.policy.rest_s } else { f64::NAN };
    let unit = sim.w.unit_mut(u);
    unit.element = Some(ElementState { pos: lp, heading, dest, speed });
    unit.fidelity = Fidelity::Element;
}

fn disaggregate(sim: &mut Sim, u: UnitId) {
    // Members were carried in their layout by the element, so their records (position, posture,
    // facing) are already a valid fine state: refinement only resumes individual dynamics.
    let t = sim.w.t;
    let members = sim.w.unit(u).members.clone();
    let leader = sim.w.unit_leader(u);
    let el = sim.w.unit(u).element.clone();
    // On the march, every man keeps going the way the element went until his first decision
    // (the leader to the element's destination, the others parallel to it).
    let go = el.as_ref().and_then(|e| e.dest.map(|d| (e.pos, d)));
    for &m in &members {
        let p = sim.w.person_mut(m);
        if p.carrying.is_some() { continue } // detached: was simulated individually throughout
        p.vel = V2::ZERO;
        // No new self-propelled march for someone who cannot walk.
        p.move_to = go.filter(|_| p.can_act() && p.body.capacities.can_walk()).map(|(at, d)| p.pos + (d - at));
    }
    // Members did not perceive while the unit was an Element: the leader perceived for it
    // (element-level perception). Their beliefs are seeded from his: the enemy picture, fire
    // noticed, and where their comrades of the unit are now (they marched together). Their own
    // orders and messages received meanwhile are kept (integrated at their first step).
    if let Some(l) = leader {
        let lb = sim.w.person(l).belief.clone();
        let marks: Vec<(rb_core::PersonId, V2)> = members.iter().map(|&m| (m, sim.w.person(m).pos)).collect();
        for &m in &members {
            if m == l || sim.w.person(m).carrying.is_some() { continue }
            let b = &mut sim.w.person_mut(m).belief;
            b.contacts = lb.contacts.clone();
            b.under_fire_at = match (b.under_fire_at, lb.under_fire_at) { (Some(a), Some(c)) => Some(a.max(c)), (a, c) => a.or(c) };
            if lb.threat_bearing.is_some() { b.threat_bearing = lb.threat_bearing; }
            // The other Elements he saw as groups (`Percept::SawElement`), seen by all of them.
            b.elements = lb.elements.clone();
            for &(w, pos) in &marks {
                if w == m { continue }
                if let Some(f) = b.friends.iter_mut().find(|f| f.who == w) { f.pos = pos; f.at = t; }
            }
        }
    }
    let ui = u.0 as usize;
    // The layout is steady again only after `settle_s` of fine dynamics (no flapping).
    sim.lod.steady_since[ui] = t;
    sim.lod.rest_since[ui] = f64::NAN;
    let unit = sim.w.unit_mut(u);
    unit.fidelity = Fidelity::Entity; unit.element = None;
}

/// Speed of an element moving at `pace` on level open ground: the kernel's Entity speed law for
/// its leader (load, fatigue and wound factors; slope and vegetation are applied per step). In
/// the fine model the men keep station on the leader, hurrying when they fall behind, so the
/// unit moves at his pace, not at that of its slowest member.
fn element_speed(sim: &Sim, u: UnitId, pace: Pace) -> f64 {
    let Some(l) = sim.w.unit_leader(u).or(sim.w.unit(u).members.first().copied()) else { return 0.0 };
    own_speed(&sim.w, sim.w.person(l), march_pace(pace))
}

/// Rushes are not sustained over a march.
fn march_pace(pace: Pace) -> Pace { if pace == Pace::Rush { Pace::Quick } else { pace } }

/// A man's speed at `pace` on level open ground by the kernel's Entity speed law (load, fatigue
/// and endurance by `physique::speed_factor`, mobility).
/// A man on a horse goes at his horse's gait for the pace, within what it can do now (rb-sim
/// kernel `cavalry::pace_speed`, `Horse::max_speed`: the fine model's law; docs/22 §4).
fn own_speed(w: &rb_core::World, p: &rb_core::person::Person, pace: Pace) -> f64 {
    if let Some(r) = if w.riders.is_empty() { None } else { w.mounted(p.id) } { return crate::kernel::cavalry::pace_speed(&r.horse, pace).min(r.horse.max_speed()) }
    base_speed(pace) * physique::speed_factor(p, pace) * p.body.capacities.mobility
}

/// The doctrine's station-keeping distances for unit `u` (crates/doctrine `tasking`): within
/// `tol` of his place a man stays, beyond `far` he goes at the quick time, m.
fn station_tolerance(sim: &Sim, u: UnitId) -> (f64, f64) {
    let d = sim.w.unit(u).interval_m.max(2.0);
    (0.6 * d.min(5.0), 3.0 * d)
}

/// Station keeping of a follower along the route: the reduced model of the doctrine's
/// (crates/doctrine `tasking`: a man farther than `tol` from his place goes to it). `lag` is
/// how far he is behind his place in the layout along the route, m (seeded in `aggregate`).
/// Within `tol` he goes at his own speed at the unit's pace (never past his place), and stays
/// where he is while the element is halted; beyond it he hurries at the quick time. A man
/// slower than his leader (more load, more tired) thus falls back to `tol` and keeps up in
/// bursts. Fitted against the fine model on the company march (`rb lodcheck --scenario march`)
/// in round 4: the duty cycle without lag (no drift) put the column 5–10 m ahead, hurrying only
/// beyond 3 intervals (the doctrine's quick-time rule taken literally) put it 12 m behind.
/// Measured again in round 5 (docs/05 §12.4, 6 seeds, 1300 s): followers 1.1 m ahead of the
/// fine ones with the seeded lag; follower fatigue +0.03 and energy within 0.1 %.
#[allow(clippy::too_many_arguments)]
fn keep_station(w: &rb_core::World, p: &rb_core::person::Person, lag: &mut f64, pace: Pace, v: f64, terr: f64, tol: f64, dt: f64) {
    if v == 0.0 && *lag <= tol { return }
    let s = own_speed(w, p, if *lag > tol { Pace::Quick } else { pace }) * terr;
    let s = s.min(v + *lag / dt); // he stops at his place, not beyond it
    *lag = (*lag + (v - s) * dt).max(0.0);
}

/// Would this move start the element after a halt of `rest_s` or more? Then the unit is
/// refined first: the men falling in behind the leader is a transient the rigid element does
/// not represent (`FidelityPolicy::settle_s`).
pub fn starts_from_rest(sim: &Sim, u: UnitId, to: Option<V2>) -> bool {
    to.is_some() && sim.w.unit(u).element.as_ref().is_some_and(|el| el.dest.is_none())
        && sim.lod.rest_since.get(u.0 as usize).is_some_and(|&r| !(sim.w.t - r < sim.policy.rest_s))
}

/// The leader of an Element unit decided to move (or stop).
pub fn steer(sim: &mut Sim, u: UnitId, to: Option<V2>, pace: Pace) {
    let v = element_speed(sim, u, pace);
    let t = sim.w.t;
    let Some(el) = sim.w.unit_mut(u).element.as_mut() else { return };
    let was_moving = el.dest.is_some();
    el.dest = to; el.speed = v;
    sim.lod.pace[u.0 as usize] = pace;
    let r = &mut sim.lod.rest_since[u.0 as usize];
    if to.is_some() { *r = f64::NAN } else if was_moving { *r = t }
}

/// Vegetation speed factor of the kernel's movement law at `p` (1 in the open).
fn veg_factor(tr: &Terrain, p: V2) -> f64 { tr.foot_going(p) }

/// Does going from `a` to `b` cross a terrain transition the element does not represent?
fn transition(sim: &Sim, a: V2, b: V2) -> bool {
    let tr = &sim.w.terrain;
    let ex = !tr.excavations.is_empty() && tr.excavation_at(a).is_some() != tr.excavation_at(b).is_some();
    // Within one terrain cell the vegetation is the same (`Terrain::veg_at`).
    if tr.same_cell(a, b) { return ex }
    let (fa, fb) = (veg_factor(tr, a), veg_factor(tr, b));
    (fa - fb).abs() > sim.policy.veg_step * fa.max(fb) || ex
}

/// Does going from `a` to `b` meet a wall, on a map where walls block movement? (crossing its
/// line, or stepping onto its footprint heading into it: `Terrain::climb_cap`)
fn meets_wall(tr: &Terrain, a: V2, b: V2) -> bool {
    let d = b - a;
    if d.len2() == 0.0 { return false }
    rb_core::nav::crosses_wall(tr, a, b) || tr.climb_cap(b, Some(d.norm())).is_some()
}

/// Advance every Element-fidelity unit by dt: the element moves toward its destination and
/// carries its members in their layout; per-person energy is booked by Pandolf. Units that hit
/// a refinement trigger are refined instead and move on as men.
pub fn element_step(sim: &mut Sim, dt: f64) {
    if sim.w.units.iter().all(|u| u.fidelity == Fidelity::Entity) { return }
    ensure(sim);
    let t = sim.w.t;
    for ui in 0..sim.w.units.len() {
        let u = UnitId(ui as u32);
        if sim.w.unit(u).fidelity != Fidelity::Element { continue }
        let Some(mut el) = sim.w.unit(u).element.clone() else { continue };
        // Triggers read every element step: attention, believed contact, fire.
        let struck = sim.w.unit(u).members.iter().any(|&m| t - sim.struck_at(m) < sim.policy.quiet_s);
        if let Some(why) = attention(sim, u).or_else(|| believed_hostile(sim, u, sim.policy.refine_m)).or(struck.then_some("fire")) {
            refine(sim, u, why);
            continue
        }
        let from = el.pos;
        let mut step = V2::ZERO;
        let mut turned = false;
        // The route belongs to its original head. If that place is vacant,
        // resume individual movement instead of snapping a successor into it.
        let Some(lead) = sim.w.unit_leader(u).filter(|&m| sim.w.person(m).pos.dist_le(from, 1e-6)) else {
            refine(sim, u, "leader");
            continue
        };
        // Load, fatigue and mobility can change between steering decisions.
        let pace = march_pace(sim.lod.pace[ui]);
        el.speed = own_speed(&sim.w, sim.w.person(lead), pace);
        // Apply the current foot factor once, including during catch-up.
        // Riders use the horse speed law at both levels of detail.
        let foot = crate::kernel::weather::foot_f(&sim.w.weather);
        let ground = |m| {
            if foot != 1.0 && !sim.w.riders.is_empty() && sim.w.mounted(m).is_some() { 1.0 } else { foot }
        };
        if let Some(d) = el.dest {
            let to = d - el.pos; let dist = to.len();
            if dist > 0.5 {
                // The Entity speed law (kernel `movement`) on the element's track: Tobler slope
                // factor (up and down hill) and vegetation, so a coarse march takes as long as a
                // fine one.
                let slope = sim.w.terrain.slope(el.pos, to);
                let terr = physique::slope_factor(slope) * veg_factor(&sim.w.terrain, el.pos);
                let v = (el.speed * terr * ground(lead)).min(dist / dt);
                el.heading = to.angle();
                el.pos = sim.w.terrain.clamp(from + V2::from_angle(el.heading) * (v * dt));
                step = el.pos - from;
                // A turn of the route: the leader turns here and the men behind him will turn
                // where he did (`column_place`); a sharper turn than a right angle is a transient.
                let d = angle_diff(el.heading, sim.lod.frame[ui]);
                if d.abs() > sim.policy.turn_refine_rad { refine(sim, u, "turn"); continue }
                turned = d.abs() > sim.policy.turn_deadband_rad;
            } else {
                el.dest = None;
                sim.lod.rest_since[ui] = t;
            }
        }
        let v = step.len() / dt;
        let members = sim.w.unit(u).members.clone();
        let carried = |p: &rb_core::person::Person| p.can_act() && p.carrying.is_none(); // detached members move on their own
        let mut track = std::mem::take(&mut sim.lod.track[ui]);
        let gone = sim.lod.gone[ui] + v * dt;
        if turned { track.push((from, sim.lod.gone[ui])); }
        let (tol, far) = station_tolerance(sim, u);
        let corner_r = sim.lod.corner_r[ui];
        // Proposed lag, speed, position and heading. Only commit after checking the route.
        let mut moves: Vec<(rb_core::PersonId, f64, f64, V2, f64)> = Vec::with_capacity(members.len());
        let mut rear = 0.0f64;
        let legs = track_legs(&track, el.pos, el.heading);
        let hdir = V2::from_angle(el.heading);
        for &m in &members {
            let mi = m.0 as usize;
            let p = sim.w.person(m);
            if !carried(p) { continue }
            let mut lag = sim.lod.lag[mi];
            if lead == m {
                moves.push((m, lag, v, el.pos, el.heading));
                continue
            }
            // The head can be over a crest or around a bend while the tail is still
            // climbing. The legs already include the head's step, so add it back.
            let start = sim.lod.place[mi].0 + lag + v * dt;
            let dir = place_on_legs(&legs, hdir, el.heading, start, corner_r).2;
            let terrain = &sim.w.terrain;
            let terr = physique::slope_factor(terrain.slope(p.pos, dir))
                * veg_factor(terrain, p.pos) * ground(m);
            keep_station(&sim.w, p, &mut lag, pace, v, terr, tol, dt);
            let behind = sim.lod.place[mi].0 + lag;
            rear = rear.max(behind);
            let (at, phi, dir) = place_on_legs(&legs, hdir, el.heading, behind, corner_r);
            let to = at + dir.perp() * sim.lod.place[mi].1;
            // A man ahead of the leader (a scout) whose place swings with a turn goes there at
            // most at the quick time.
            let to = sim.w.terrain.clamp(chase(p.pos, to, own_speed(&sim.w, p, Pace::Quick) * terr * dt));
            // Use the actual displacement for velocity and work. Ignore roundoff at rest.
            let distance = p.pos.dist(to);
            let speed = if distance < 1e-9 { 0.0 } else { distance / dt };
            moves.push((m, lag, speed, to, phi));
        }
        if moves.iter().any(|&(m, _, s, to, _)| s > 0.0 && transition(sim, sim.w.person(m).pos, to)) {
            sim.lod.track[ui] = track;
            refine(sim, u, "terrain");
            continue
        }
        // Walls that block (WP 3.2): the men cross or go round them as men (any move, halted
        // or not: a man catching up on his place moves too).
        let tr = &sim.w.terrain;
        if tr.rules.walls_block && !tr.walls.is_empty() && moves.iter().any(|&(m, _, _, to, _)| meets_wall(tr, sim.w.person(m).pos, to)) {
            sim.lod.track[ui] = track;
            refine(sim, u, "wall");
            continue
        }
        // Turning points behind the rearmost man (and the corner after him) are no longer needed.
        while track.len() >= 2 && gone - track[1].1 > rear + far + corner_r + TRACK_SPARE_M { track.remove(0); }
        sim.lod.track[ui] = track;
        sim.lod.gone[ui] = gone;
        if turned { sim.lod.frame[ui] = el.heading; }
        let n = moves.len();
        let riding: Vec<rb_core::PersonId> = if sim.w.riders.is_empty() { vec![] } else { moves.iter().map(|x| x.0).filter(|&m| sim.w.mounted(m).is_some()).collect() };
        for (m, lag, s, to, phi) in moves {
            sim.lod.lag[m.0 as usize] = lag;
            let from = sim.w.person(m).pos;
            let d = to - from;
            let grade = if s > 0.0 { sim.w.terrain.slope(from, d) * 100.0 } else { 0.0 };
            let p = sim.w.person_mut(m);
            p.pos = to;
            p.vel = d.norm() * s;
            if s > 0.1 { p.facing = phi; if p.posture != Posture::Standing { p.posture = Posture::Standing; } }
            // Energy, fatigue and endurance by the kernel's law (`book_energy`, `physique::book`),
            // at his own speed; exact for a steady rate over the step, so the coarse step books
            // what the fine ones would.
            // A man on a horse sits (the kernel books him at rest and his horse by `cavalry::book_horse`
            // from his velocity, every tick on either tier: docs/22 §4).
            let watts = if riding.contains(&m) { physique::metabolic_w(p, 0.0, 0.0, false) } else { physique::metabolic_w(p, s, grade, false) };
            physique::book(&mut p.physio, watts, dt);
            p.rush_s = (p.rush_s - dt * 0.5).max(0.0); // breath recovers on the march (kernel `movement`)
        }
        sim.lod.element_man_s += n as f64 * dt;
        sim.w.unit_mut(u).element = Some(el);
    }
}

/// Track kept behind the rearmost man (beyond the quick-time distance), m.
const TRACK_SPARE_M: f64 = 10.0;

/// `from` moved toward `to` by at most `max` (m).
fn chase(from: V2, to: V2, max: f64) -> V2 {
    let d = to - from;
    let l2 = d.len2();
    if l2 <= max * max { to } else { from + d * (max / l2.sqrt()) }
}

/// The column model of a turn (FM 22-5: in a column movement each man turns where the head of
/// the column turned): the point `behind` m back along the leader's track from the leader at
/// `lead` (heading `heading`), and the track's heading there. The track is the polyline of the
/// turning points `track` (oldest first, with the distance gone at each) on to `lead`; its
/// corners are rounded to radius `r` (a man offset to the side walks a concentric arc, so a wedge
/// keeps its shape through the bend instead of jumping at the corner; the corner is cut short
/// by at most r(1/cos(θ/2) − 1)). A place ahead of the leader (`behind` < 0) lies on his heading.
pub fn column_place(track: &[(V2, f64)], lead: V2, heading: f64, behind: f64, r: f64) -> (V2, f64) {
    let legs = track_legs(track, lead, heading);
    let (p, phi, _) = place_on_legs(&legs, V2::from_angle(heading), heading, behind, r);
    (p, phi)
}

/// The track as legs from the leader back: leg j runs from q(j+1) to q(j), where q(0) is the
/// leader and q(j) = track[len - j]: (q(j), unit direction, length, heading). Computed once per
/// element step and shared by its men (`place_on_legs`). The leg past the oldest point (open
/// behind) has the direction of the oldest leg, or the leader's heading.
fn track_legs(track: &[(V2, f64)], lead: V2, heading: f64) -> Vec<(V2, V2, f64, f64)> {
    let m = track.len();
    let q = |j: usize| if j == 0 { lead } else { track[m - j].0 };
    let mut legs: Vec<(V2, V2, f64, f64)> = Vec::with_capacity(m + 1);
    for j in 0..m {
        let d = q(j) - q(j + 1);
        let len = d.len();
        let (dir, ang) = if len > 1e-9 { let u = d * (1.0 / len); (u, u.angle()) }
            else { legs.last().map_or((V2::from_angle(heading), heading), |l| (l.1, l.3)) };
        legs.push((q(j), dir, len, ang));
    }
    if m == 0 { legs.push((lead, V2::from_angle(heading), f64::INFINITY, heading)); }
    legs
}

/// `column_place` on the legs of `track_legs`, with the leader's heading as an angle and a unit
/// vector: (point, heading, unit direction) `behind` m back.
fn place_on_legs(legs: &[(V2, V2, f64, f64)], hdir: V2, heading: f64, behind: f64, r: f64) -> (V2, f64, V2) {
    let lead = legs[0].0;
    if behind <= 0.0 || legs[0].2.is_infinite() { return (lead - hdir * behind, heading, hdir) }
    let m = legs.len();
    // The rounded corner at turning point q(j) (1 <= j < m: legs j and j - 1 meet there), `dj` m
    // behind the leader.
    let corner = |j: usize, dj: f64| -> Option<(V2, f64, V2)> {
        if j == 0 || j >= m { return None }
        let (qj, a, la, aa) = legs[j];
        let (_, _, lb, ab) = legs[j - 1];
        let theta = angle_diff(ab, aa);
        if theta.abs() < 1e-6 { return None }
        let half = (0.5 * theta.abs()).tan();
        let mut tt = (r * half).min(0.5 * la);
        if j >= 2 { tt = tt.min(0.5 * lb); }
        let u = dj - behind; // signed distance past the corner, toward the leader
        if tt <= 0.0 || u.abs() > tt { return None }
        let rr = tt / half;
        let phi = aa + (u + tt) / (2.0 * tt) * theta;
        let sg = theta.signum();
        let c = qj - a * tt + a.perp() * (sg * rr);
        let dir = V2::from_angle(phi);
        Some((c - dir.perp() * (sg * rr), phi, dir))
    };
    let mut dj = 0.0; // distance from the leader back to q(j)
    for (j, &(qj, dir, len, ang)) in legs.iter().enumerate() {
        if let Some(x) = corner(j, dj) { return x }
        if behind <= dj + len || j + 1 == m {
            if let Some(x) = corner(j + 1, dj + len) { return x }
            // On the leg from q(j+1) to q(j) (past the oldest point: straight on back).
            return (qj - dir * (behind - dj), ang, dir)
        }
        dj += len;
    }
    unreachable!("the last leg is open behind")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a straight track a place is the leader's position less the distance along his heading;
    /// through a right-angle turn every place (offset to either side or not) moves continuously
    /// with the distance behind the leader, ends on the new leg, and keeps its offset.
    #[test]
    fn column_place_follows_the_track() {
        let lead = V2::new(0.0, 50.0);
        let (p, phi) = column_place(&[(V2::new(0.0, -100.0), -150.0)], lead, std::f64::consts::FRAC_PI_2, 12.0, 6.0);
        assert!(p.dist(V2::new(0.0, 38.0)) < 1e-9 && (phi - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        // North 100 m to (0, 0), then east: the leader is 30 m past the corner.
        let track = [(V2::new(0.0, -100.0), 0.0), (V2::new(0.0, 0.0), 100.0)];
        let lead = V2::new(30.0, 0.0);
        for off in [-5.0, 0.0, 5.0] {
            let at = |b: f64| { let (p, phi) = column_place(&track, lead, 0.0, b, 6.0); p + V2::from_angle(phi).perp() * off };
            let mut prev = at(0.0);
            let mut b = 0.0;
            while b < 80.0 {
                b += 0.05;
                let cur = at(b);
                assert!(cur.dist(prev) < 0.2, "jump at {b} m behind, offset {off}: {prev:?} -> {cur:?}");
                prev = cur;
            }
            assert!(at(10.0).dist(V2::new(20.0, off)) < 1e-9, "on the new leg");
            assert!(at(60.0).dist(V2::new(-off, -30.0)) < 1e-9, "on the old leg");
        }
    }
}
