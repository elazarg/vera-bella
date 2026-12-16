//! Administrative stop for an unresolved ground encounter. One sample per
//! end check. No dependence on scenario name, replay sampling or verbose logs.
use crate::{scenario::{Kind, Scenario}, Sim};
use rb_core::{c2::Trigger, events::Event, person::{Busy, Posture}, V2};
use rb_data::scenario::Cond;

/// A simulation budget convention, not a historical duration estimate.
const QUIET_S: f64 = 300.;

#[derive(Default)]
pub(crate) struct Watch {
    pub interventions: bool,
    cursor: usize,
    since: Option<f64>,
    people: Vec<(V2, Posture, u8, bool, bool, bool)>,
}

pub(crate) fn settled(sim: &mut Sim, sc: &Scenario, limit: f64) -> bool {
    let w = &sim.w;
    let q = &mut sim.quiet;
    if q.interventions || !matches!(sc.kind, Kind::Attack | Kind::Meeting)
        || sc.casualty_transfer.is_some() || sim.stats.first_shot_t.is_none()
        || sc.run_on_s > 0. || !w.platforms.is_empty() || !w.riders.is_empty()
    { return false }
    // Leave scripted scoring, timed holds and explicit run-on observations intact.
    if sc.ends.as_ref().is_some_and(|rules| rules.iter().any(|r|
        r.run_on_s > 0. || r.when.iter().any(|c| match c {
            Cond::TimeUp => r.result != "time_limit",
            Cond::After(_) | Cond::AtRest { .. } | Cond::WithdrawalDue => true,
            _ => false,
        })
    )) { return false }
    let mut changed = q.people.len() != w.persons.len() || q.cursor > w.log.events.len();
    let fresh = &w.log.events[q.cursor.min(w.log.events.len())..];
    q.cursor = w.log.events.len();
    // Repeated voice reports alone do not keep an encounter alive.
    changed |= fresh.iter().any(|e| matches!(e,
        Event::Shot { .. } | Event::Hit { .. } | Event::Wounded { .. } |
        Event::Incapacitated { .. } | Event::Died { .. } | Event::Grenade { .. } |
        Event::Detonation { .. } | Event::Smoke { .. } | Event::OrderAdopted { .. } |
        Event::Succession { .. } | Event::Surrendered { .. } | Event::CasualtyCarry { .. } |
        Event::WallDamaged { .. } | Event::Missile { .. }));
    // Timed arrivals and cued orders are not in the units' order lists until issued.
    changed |= w.arrivals.pending() || !w.thrown.is_empty() || !w.missiles.is_empty() || !w.smoke.is_empty() || w.fires.iter().any(|f| f.end >= w.t)
        || w.light.change.is_some_and(|c| c.to_s >= w.t)
        || w.light.flares.iter().any(|f| f.until >= w.t)
        || w.units.iter().any(|u| u.orders.iter().any(|o| matches!(o.trigger, Trigger::AtTime(t) if t >= w.t)));
    q.people.truncate(w.persons.len());
    for (i, p) in w.persons.iter().enumerate() {
        // Include all displacement, even a very slow crawl or a carried passenger.
        let now = (p.pos, p.posture, p.nerve.state.code(), p.can_act(), p.body.dead, p.is_casualty());
        if let Some(prev) = q.people.get_mut(i) {
            changed |= *prev != now;
            *prev = now;
        } else { q.people.push(now); }
        changed |= matches!(p.busy, Busy::Treating { .. }) || p.carrying.is_some();
    }
    if changed { q.since = Some(w.t); }
    if !q.since.is_some_and(|t| w.t - t >= QUIET_S) { return false }
    if pending_health_change(sim, limit) {
        // Continue the real simulation. Avoid forecasting again every second.
        sim.quiet.since = Some(w.t);
        return false
    }
    true
}

/// A motionless person may still deteriorate. Only at a proposed cutoff,
/// advance the existing physiology model in isolation on a private snapshot.
/// Match the kernel's tick alignment and keyed random streams. Never commit
/// projected state or events, even when the forecast vetoes a stop.
fn pending_health_change(sim: &Sim, limit: f64) -> bool {
    let w = &sim.w;
    if !w.persons.iter().any(|p| !p.body.dead && p.body.is_wounded()) { return false }
    let period = sim.periods.physiology;
    let dt = w.dt * period as f64;
    if !limit.is_finite() || !dt.is_finite() || dt <= 0. { return true }
    let mut future = w.clone();
    future.log.events.clear();
    future.tick = w.tick.next_multiple_of(period);
    // w.t is the time of the next kernel step.
    future.t = w.t + (future.tick - w.tick) as f64 * w.dt;
    while future.t < limit {
        sim.models.body.physiology(&mut future, dt);
        if !future.log.events.is_empty() || future.persons.iter().zip(&w.persons).any(|(p, initial)|
            p.body.consciousness != initial.body.consciousness || p.body.dead != initial.body.dead
                || p.is_casualty() != initial.is_casualty()) { return true }
        future.tick += period;
        future.t = w.t + (future.tick - w.tick) as f64 * w.dt;
    }
    false
}

impl Sim {
    /// Release already displayed events for a streaming, dismounted viewer.
    /// Use immediately after an end check. The active run still owns all its
    /// controllers and counters, but can no longer produce a historical log.
    pub fn discard_displayed_events(&mut self) {
        assert!(self.w.platforms.is_empty() && self.w.riders.is_empty());
        assert!(crate::experiment::Experiment::end_check_due(self));
        // The final tick can append events after the arrivals pass has run.
        if !self.w.arrivals.is_empty() { self.latch_arrival_events(); }
        self.w.log.events.clear();
        self.w.arrivals.log_seen = 0;
        self.quiet.cursor = 0;
    }
}
