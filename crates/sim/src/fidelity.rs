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
}
impl Default for FidelityPolicy { fn default() -> Self { FidelityPolicy { enabled: true, refine_m: 800.0, coarsen_m: 1000.0, seat_m: 300.0, quiet_s: 120.0 } } }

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
    for ui in 0..sim.w.units.len() {
        let u = UnitId(ui as u32);
        let unit = sim.w.unit(u);
        if unit.members.is_empty() { continue }
        let side = unit.side;
        let pos: Vec<V2> = unit.members.iter().map(|&m| sim.w.person(m).pos).collect();
        let mut nearest = f64::INFINITY;
        for p in sim.w.persons.iter().filter(|p| p.side != side && p.can_act()) {
            for q in &pos { nearest = nearest.min(p.pos.dist(*q)); }
        }
        let seat_near = sim.seats.iter().any(|&s| pos.iter().any(|q| sim.w.person(s).pos.dist(*q) < sim.policy.seat_m) || sim.w.person(s).unit == u);
        let recently_fired_on = unit.members.iter().any(|&m| sim.w.person(m).belief.under_fire_at.map_or(false, |f| t - f < sim.policy.quiet_s));
        let want = match unit.fidelity {
            Fidelity::Entity if nearest > sim.policy.coarsen_m && !seat_near && !recently_fired_on => Fidelity::Element,
            Fidelity::Element if nearest <= sim.policy.refine_m || seat_near => Fidelity::Entity,
            f => f,
        };
        if want != unit.fidelity {
            let before = invariants(sim, u);
            match want { Fidelity::Element => aggregate(sim, u), Fidelity::Entity => disaggregate(sim, u) }
            let after = invariants(sim, u);
            assert_eq!(before, after, "fidelity switch must conserve invariants (unit {})", sim.w.unit(u).name);
            sim.w.log.push(Event::FidelityChange { t, unit: u, to: want });
            sim.stats.fidelity_switches += 1;
        }
    }
}

fn aggregate(sim: &mut Sim, u: UnitId) {
    let leader = sim.w.unit_leader(u).or(sim.w.unit(u).members.first().copied()).unwrap();
    let lp = sim.w.person(leader).pos;
    // The element keeps going where its leader was going; afterwards his decisions steer it (see `steer`).
    let dest = sim.w.person(leader).move_to;
    let heading = dest.map_or(sim.w.person(leader).facing, |d| (d - lp).angle());
    let speed = element_speed(sim, u, sim.w.person(leader).pace);
    let unit = sim.w.unit_mut(u);
    unit.element = Some(ElementState { pos: lp, heading, dest, speed });
    unit.fidelity = Fidelity::Element;
}

fn disaggregate(sim: &mut Sim, u: UnitId) {
    // Members were carried rigidly by the element, so their records (position, posture, facing)
    // are already a valid fine state: refinement only resumes individual dynamics.
    for m in sim.w.unit(u).members.clone() { let p = sim.w.person_mut(m); p.move_to = None; p.vel = V2::ZERO; }
    let unit = sim.w.unit_mut(u);
    unit.fidelity = Fidelity::Entity; unit.element = None;
}

/// Speed of an element moving at `pace`: the closed form of Entity movement on the flat for the
/// slowest able member (load and wound factors as in the kernel; slope applied per step).
fn element_speed(sim: &Sim, u: UnitId, pace: Pace) -> f64 {
    let pace = if pace == Pace::Rush { Pace::Quick } else { pace }; // rushes are not sustained over a march
    sim.w.unit(u).members.iter().map(|&m| sim.w.person(m)).filter(|p| p.can_act())
        .map(|p| base_speed(pace) * (1.0 - 0.008 * (p.kit.carried_kg - 20.0).max(0.0)).clamp(0.5, 1.0) * p.body.capacities.mobility * (1.0 - 0.4 * p.physio.fatigue))
        .fold(f64::INFINITY, f64::min).min(base_speed(pace))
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
                let grade = sim.w.terrain.slope(el.pos, to).max(0.0);
                let slope_f = ((-3.5 * (grade + 0.05)).exp() / (-0.175f64).exp()).min(1.0);
                let v = (el.speed * slope_f).min(dist / dt);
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
            p.physio.energy_kj += pandolf_w(p.physio.mass_kg, p.kit.carried_kg, v, grade, 1.2) * dt / 1000.0;
        }
        sim.w.unit_mut(u).element = Some(el);
    }
}
