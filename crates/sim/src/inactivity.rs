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

pub(crate) fn settled(sim: &mut Sim, sc: &Scenario) -> bool {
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
        Event::Detonation { .. } | Event::Smoke { .. } | Event::OrderAccepted { .. } |
        Event::Succession { .. } | Event::Surrendered { .. } | Event::CasualtyCarry { .. } |
        Event::WallDamaged { .. }));
    changed |= !w.thrown.is_empty() || !w.smoke.is_empty() || w.fires.iter().any(|f| f.end >= w.t)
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
    q.since.is_some_and(|t| w.t - t >= QUIET_S)
}
