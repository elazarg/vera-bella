//! Fidelity policy and the Element model of a squad (P9, framework section 13a).
//!
//! A unit is simulated at Entity fidelity (each soldier by the full models) whenever an
//! opponent could interact with it within the look-ahead, or a human seat is near.
//! Otherwise it is an Element: one body moving along its route; per-person records
//! (position by formation slot, energy, fatigue) are booked in closed form. Switching
//! conserves the declared invariants, checked by `invariants`.
use crate::kernel::{base_speed, pandolf_w, Sim};
use rb_core::events::Event;
use rb_core::org::{ElementState, Fidelity};
use rb_core::person::{Pace, Posture};
use rb_core::{UnitId, V2};

#[derive(Clone, Debug)]
pub struct FidelityPolicy {
    pub enabled: bool,
    /// Refine when any able opponent is within this distance, m (conservative bound on
    /// detection range plus look-ahead movement).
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
}
impl Default for FidelityPolicy { fn default() -> Self { FidelityPolicy { enabled: true, refine_m: 800.0, coarsen_m: 1000.0, seat_m: 300.0, quiet_s: 120.0, settle_s: 30.0, settle_m: 3.0 } } }

/// Policy state per unit: members' positions relative to the leader at the last policy step,
/// and since when the layout has been steady.
#[derive(Clone, Debug, Default)]
pub struct LodState { pub rel: Vec<Vec<V2>>, pub steady_since: Vec<f64> }

/// Quantities that every fidelity switch must conserve for a unit.
#[derive(Clone, Debug, PartialEq)]
pub struct Invariants { pub headcount: usize, pub able: usize, pub rounds: u64, pub grenades: u64, pub energy_kj_bits: u64 }

pub fn invariants(sim: &Sim, u: UnitId) -> Invariants {
    let w = &sim.w;
    let m = &w.unit(u).members;
    let ps = m.iter().map(|&i| w.person(i));
    Invariants {
        headcount: m.len(),
        able: ps.clone().filter(|p| p.can_act() && !p.is_casualty()).count(),
        rounds: ps.clone().map(|p| p.kit.weapon.as_ref().map_or(0, |ws| (ws.loaded + ws.spare) as u64)).sum(),
        grenades: ps.clone().map(|p| p.kit.grenades as u64).sum(),
        energy_kj_bits: ps.map(|p| p.physio.energy_kj).sum::<f64>().to_bits(),
    }
}

/// Run the policy over leaf units (those with members and no children, plus HQs).
pub fn apply(sim: &mut Sim) {
    if !sim.policy.enabled { return }
    let t = sim.w.t;
    let nu = sim.w.units.len();
    sim.lod.rel.resize(nu, vec![]);
    sim.lod.steady_since.resize(nu, t);
    for ui in 0..nu {
        let u = UnitId(ui as u32);
        let unit = sim.w.unit(u);
        if unit.members.is_empty() { continue }
        // Steadiness of the layout (relative to the acting leader).
        {
            let lp = sim.w.unit_leader(u).map_or(V2::ZERO, |l| sim.w.person(l).pos);
            let rel: Vec<V2> = unit.members.iter().map(|&m| sim.w.person(m).pos - lp).collect();
            let old = &sim.lod.rel[ui];
            let moved = old.len() != rel.len() || old.iter().zip(&rel).any(|(a, b)| !a.dist_le(*b, sim.policy.settle_m));
            if moved { sim.lod.steady_since[ui] = t; }
            sim.lod.rel[ui] = rel;
        }
        let steady = t - sim.lod.steady_since[ui] >= sim.policy.settle_s - 1e-9;
        let side = unit.side;
        let pos: Vec<V2> = unit.members.iter().map(|&m| sim.w.person(m).pos).collect();
        let mut nearest = f64::INFINITY;
        for p in sim.w.persons.iter().filter(|p| p.side != side && p.can_act()) {
            for q in &pos { nearest = nearest.min(p.pos.dist(*q)); }
        }
        let seat_near = sim.seats.iter().any(|&s| pos.iter().any(|q| sim.w.person(s).pos.dist(*q) < sim.policy.seat_m) || sim.w.person(s).unit == u);
        let recently_fired_on = unit.members.iter().any(|&m| sim.w.person(m).belief.under_fire_at.map_or(false, |f| t - f < sim.policy.quiet_s));
        let want = match unit.fidelity {
            Fidelity::Entity if nearest > sim.policy.coarsen_m && !seat_near && !recently_fired_on && steady => Fidelity::Element,
            Fidelity::Element if nearest <= sim.policy.refine_m || seat_near => Fidelity::Entity,
            f => f,
        };
        if want != unit.fidelity { switch(sim, u, want); }
    }
}

/// Switch unit `u` to `want`, checking the conserved invariants.
pub fn switch(sim: &mut Sim, u: UnitId, want: Fidelity) {
    let t = sim.w.t;
    let before = invariants(sim, u);
    match want { Fidelity::Element => aggregate(sim, u), Fidelity::Entity => disaggregate(sim, u) }
    let after = invariants(sim, u);
    assert_eq!(before, after, "fidelity switch must conserve invariants (unit {})", sim.w.unit(u).name);
    sim.w.log.push(Event::FidelityChange { t, unit: u, to: want });
    sim.stats.fidelity_switches += 1;
}

fn aggregate(sim: &mut Sim, u: UnitId) {
    let leader = sim.w.unit_leader(u).or(sim.w.unit(u).members.first().copied()).unwrap();
    let lp = sim.w.person(leader).pos;
    // The element keeps going where its leader was going; afterwards his decisions steer it (see `steer`).
    let dest = sim.w.person(leader).move_to;
    let heading = dest.map_or(sim.w.person(leader).facing, |d| (d - lp).angle());
    let speed = element_speed(sim, u, sim.w.person(leader).pace);
    // The element carries its men now: their own movement orders lapse (a unit coarsened on the
    // march must not leave them "moving" after the element has stopped).
    for m in sim.w.unit(u).members.clone() {
        let p = sim.w.person_mut(m);
        if p.carrying.is_none() { p.move_to = None; }
    }
    let unit = sim.w.unit_mut(u);
    unit.element = Some(ElementState { pos: lp, heading, dest, speed });
    unit.fidelity = Fidelity::Element;
}

fn disaggregate(sim: &mut Sim, u: UnitId) {
    // Members were carried rigidly by the element, so their records (position, posture, facing)
    // are already a valid fine state: refinement only resumes individual dynamics.
    let t = sim.w.t;
    let members = sim.w.unit(u).members.clone();
    let leader = sim.w.unit_leader(u);
    for &m in &members {
        let p = sim.w.person_mut(m);
        if p.carrying.is_some() { continue } // detached: was simulated individually throughout
        p.move_to = None; p.vel = V2::ZERO;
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
            for &(w, pos) in &marks {
                if w == m { continue }
                if let Some(f) = b.friends.iter_mut().find(|f| f.who == w) { f.pos = pos; f.at = t; }
            }
        }
    }
    let unit = sim.w.unit_mut(u);
    unit.fidelity = Fidelity::Entity; unit.element = None;
}

/// Speed of an element moving at `pace` on level open ground: the kernel's Entity speed law for
/// its leader (load, fatigue and wound factors; slope and vegetation are applied per step). In
/// the fine model the men keep station on the leader, hurrying when they fall behind, so the
/// unit moves at his pace, not at that of its slowest member.
fn element_speed(sim: &Sim, u: UnitId, pace: Pace) -> f64 {
    let pace = if pace == Pace::Rush { Pace::Quick } else { pace }; // rushes are not sustained over a march
    let Some(l) = sim.w.unit_leader(u).or(sim.w.unit(u).members.first().copied()) else { return 0.0 };
    let p = sim.w.person(l);
    let load_f = if pace == Pace::Crawl { 1.0 } else { (1.0 - 0.008 * (p.kit.carried_kg - 20.0).max(0.0)).clamp(0.5, 1.0) };
    base_speed(pace) * load_f * p.body.capacities.mobility * (1.0 - 0.4 * p.physio.fatigue)
}

/// Would this move start the element from rest? Then the unit is refined first: the men
/// falling in behind the leader is a transient the rigid element does not represent
/// (`FidelityPolicy::settle_s`).
pub fn starts_from_rest(sim: &Sim, u: UnitId, to: Option<V2>) -> bool {
    to.is_some() && sim.w.unit(u).element.as_ref().is_some_and(|el| el.dest.is_none())
}

/// The leader of an Element unit decided to move (or stop).
pub fn steer(sim: &mut Sim, u: UnitId, to: Option<V2>, pace: Pace) {
    let v = element_speed(sim, u, pace);
    if let Some(el) = sim.w.unit_mut(u).element.as_mut() { el.dest = to; el.speed = v; }
}

/// Advance every Element-fidelity unit by dt: the element moves toward its destination and
/// carries its members rigidly (layout conserved); per-person energy is booked by Pandolf.
pub fn element_step(sim: &mut Sim, dt: f64) {
    for ui in 0..sim.w.units.len() {
        let u = UnitId(ui as u32);
        if sim.w.unit(u).fidelity != Fidelity::Element { continue }
        let Some(mut el) = sim.w.unit(u).element.clone() else { continue };
        let mut step = V2::ZERO;
        if let Some(d) = el.dest {
            let to = d - el.pos; let dist = to.len();
            if dist > 0.5 {
                // The Entity speed law (kernel `movement`) on the element's track: Tobler slope
                // factor (up and down hill) and vegetation, so a coarse march takes as long as a
                // fine one.
                let slope = sim.w.terrain.slope(el.pos, to);
                let slope_f = ((-3.5 * (slope + 0.05).abs()).exp() / (-0.175f64).exp()).min(1.0);
                let (vh, vk) = sim.w.terrain.veg_at(el.pos);
                let veg = if vh > 0.3 { 1.0 / (1.0 + 4.0 * vk) } else { 1.0 };
                let v = (el.speed * slope_f * veg).min(dist / dt);
                el.heading = to.angle(); step = V2::from_angle(el.heading) * (v * dt); el.pos = el.pos + step;
            } else { el.dest = None; }
        }
        let v = step.len() / dt;
        let grade = sim.w.terrain.slope(el.pos, V2::from_angle(el.heading)).max(0.0) * 100.0;
        for m in sim.w.unit(u).members.clone() {
            let p = sim.w.person_mut(m);
            if !p.can_act() || p.carrying.is_some() { continue } // detached members move on their own
            p.pos = p.pos + step;
            p.vel = step * (1.0 / dt);
            if v > 0.1 { p.facing = el.heading; if p.posture != Posture::Standing { p.posture = Posture::Standing; } }
            // Energy and fatigue as the kernel books them for a man on the move (`book_energy`):
            // work above the sustainable 450 W fills the short-term capacity of 120 kJ.
            let watts = pandolf_w(p.physio.mass_kg, p.kit.carried_kg, v, grade, 1.2);
            p.physio.energy_kj += watts * dt / 1000.0;
            p.physio.fatigue = (p.physio.fatigue + (watts - 450.0).max(0.0) * dt / 120_000.0).min(1.0);
            p.rush_s = (p.rush_s - dt * 0.5).max(0.0); // breath recovers on the march (kernel `movement`)
        }
        sim.w.unit_mut(u).element = Some(el);
    }
}
