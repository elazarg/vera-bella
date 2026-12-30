//! A direction worth watching before there is evidence of a contact.
//! A briefing can be wrong. No target, side, location, visibility, count,
//! order of battle or actual enemy state is available through this type.
use super::{Belief, SituationEstimate};
use crate::c2::{Order, Task, Trigger};
use crate::{Time, UnitId, V2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpectedEnemy {
    Resistance,
    Infantry,
    Armour,
}

/// Confidence is a relative weight for attention, not a calibrated
/// probability. The magnitudes and time scale are modelling assumptions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemyExpectation {
    pub bearing: f64,
    pub kind: ExpectedEnemy,
    pub confidence: f64,
    pub since: Time,
    /// None for an explicit briefing. Otherwise the holder inferred this
    /// from this particular order and drops it after reassignment.
    pub order: Option<u64>,
}

impl EnemyExpectation {
    pub fn briefing(bearing: f64, kind: ExpectedEnemy, confidence: f64) -> Self {
        let bearing = SituationEstimate::sector_bearing(SituationEstimate::sector(bearing));
        Self {
            bearing,
            kind,
            confidence: confidence.clamp(0.0, 1.0),
            since: 0.0,
            order: None,
        }
    }

    /// Ordinary travel gives no reason to assume that resistance lies
    /// at the destination. Assault and defence suggest an axis of danger.
    fn infer(order: &Order, here: V2, since: Time) -> Option<Self> {
        let toward = |point: V2| (point.dist(here) > 2.0).then(|| (point - here).angle());
        let bearing = match order.task {
            Task::Defend { facing, .. } => facing,
            Task::Assault { obj } => toward(obj)?,
            Task::SupportByFire { target, .. } | Task::Suppress { target } => toward(target)?,
            _ => return None,
        };
        Some(Self {
            since,
            order: Some(order.id),
            ..Self::briefing(bearing, ExpectedEnemy::Resistance, 0.26)
        })
    }

    /// The original advice fades if nobody renews it.
    pub fn weight(self, t: Time) -> f64 {
        let age = t - self.since;
        if age < 0.0 {
            return 0.0;
        }
        self.confidence * (1.0 - age / 1200.0).clamp(0.0, 1.0)
    }
}

impl Belief {
    /// At setup the observer knows only orders in their own possession.
    /// Future signals, timetables and scenario cues convey no hint here.
    pub fn initial_expectation(&mut self, here: V2, unit: UnitId, parent: Option<UnitId>, t: Time) {
        if self.expectation.is_some() {
            return;
        }
        let own = self
            .orders
            .iter()
            .filter(|o| {
                (o.to == unit || Some(o.to) == parent)
                    && o.issued_at <= t
                    && o.trigger == Trigger::Now
                    && !matches!(o.task, Task::Signal { .. } | Task::Word { .. })
            })
            .max_by(|a, b| {
                (a.to == unit)
                    .cmp(&(b.to == unit))
                    .then_with(|| a.issued_at.total_cmp(&b.issued_at))
                    .then(a.id.cmp(&b.id))
            });
        self.expectation = own.and_then(|o| EnemyExpectation::infer(o, here, t));
    }

    /// Use the order the holder has actually started following. An
    /// interruption (e.g. reloading) must not freshen a standing guess.
    pub fn expectation_on_order(&mut self, id: u64, here: V2, t: Time) {
        if self
            .expectation
            .is_some_and(|e| e.order == Some(id) || (e.order.is_none() && e.weight(t) >= 0.15))
        {
            return;
        }
        if let Some(order) = self.orders.iter().find(|o| o.id == id) {
            self.expectation = EnemyExpectation::infer(order, here, t);
        }
    }

    /// Show the background estimate separately from current warnings.
    pub fn expected_enemy(&self, t: Time) -> Option<EnemyExpectation> {
        self.expectation.filter(|e| e.weight(t) >= 0.15)
    }

    /// Allocate some unaided search effort toward this broad sector
    /// at the expense of the opposite direction. Dot with a unit search
    /// direction and add one. The mean over a full turn is exactly one.
    pub fn search_bias(&self, t: Time, side: crate::Side) -> V2 {
        self.search_hint(t, side)
            .map_or(V2::ZERO, |e| V2::from_angle(e.bearing) * (0.4 * e.weight(t)))
    }

    /// Incoming fire and observed threats override assumptions for search.
    pub fn search_hint(&self, t: Time, side: crate::Side) -> Option<EnemyExpectation> {
        let e = self.expected_enemy(t)?;
        if self.under_fire_at.is_some_and(|at| t - at <= 30.0)
            || self
                .situation
                .main_threat()
                .is_some_and(|(_, s)| s.intensity >= 0.2 && t - s.at <= 30.0)
            || self
                .contacts
                .iter()
                .any(|c| c.visible && !c.down && c.side.is_some_and(|s| s != side))
            || self
                .vehicles
                .iter()
                .any(|c| c.visible && !c.knocked_out && c.side.is_some_and(|s| s != side))
        {
            return None;
        }
        Some(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PersonId, Side};

    fn order(id: u64, task: Task) -> Order {
        Order {
            id,
            issuer: PersonId(8),
            to: UnitId(2),
            task,
            trigger: Trigger::Now,
            fire_at_will: false,
            issued_at: 0.0,
        }
    }

    #[test]
    fn attention_has_an_opportunity_cost_and_never_creates_a_contact() {
        let mut b = Belief::default();
        b.expectation = Some(EnemyExpectation::briefing(0.03, ExpectedEnemy::Armour, 0.62));
        let bias = b.search_bias(0.0, Side(0));
        let east = V2::new(1.0, 0.0);
        assert!(bias.dot(east) > 0.0);
        assert_eq!(bias.dot(V2::new(0.0, 1.0)), 0.0);
        assert_eq!((1.0 + bias.dot(east)) + (1.0 - bias.dot(east)), 2.0);
        assert!(b.search_bias(300.0, Side(0)).len() < bias.len());
        assert!(b.contacts.is_empty() && b.vehicles.is_empty() && b.sightings.is_empty());
        assert!(b.situation.main_threat().is_none());
        b.under_fire_at = Some(6.0);
        assert_eq!(b.search_bias(29.0, Side(0)), V2::ZERO);
        assert!(b.expected_enemy(29.0).is_some());
        assert!(b.search_hint(37.0, Side(0)).is_some());
        assert!(b.expected_enemy(1200.0).is_none());
    }

    #[test]
    fn only_a_held_order_in_force_can_suggest_a_direction() {
        let task = Task::Assault {
            obj: V2::new(100.0, 0.0),
        };
        let mut b = Belief::default();
        b.orders = vec![
            Order {
                to: UnitId(3),
                ..order(1, task.clone())
            },
            Order {
                issued_at: 15.0,
                ..order(2, task.clone())
            },
            Order {
                trigger: Trigger::OnCode(1),
                ..order(3, task.clone())
            },
            Order {
                trigger: Trigger::AtTime(7.0),
                ..order(4, task)
            },
        ];
        b.initial_expectation(V2::ZERO, UnitId(2), None, 0.0);
        assert!(b.expectation.is_none());
        b.expectation_on_order(4, V2::ZERO, 7.0);
        assert!(b.expected_enemy(6.0).is_none());
        let e = b.expected_enemy(8.0).unwrap();
        assert_eq!((e.order, e.since, e.bearing), (Some(4), 7.0, 0.0));
        b.expectation_on_order(4, V2::new(0.0, 10.0), 9.0);
        assert_eq!(b.expectation, Some(e));
        b.orders.push(order(5, Task::Halt));
        b.expectation_on_order(5, V2::ZERO, 20.0);
        assert!(b.expectation.is_none());
    }

    #[test]
    fn a_specific_briefing_outweighs_a_generic_inference() {
        let mut b = Belief::default();
        let briefing = EnemyExpectation::briefing(0.0, ExpectedEnemy::Infantry, 0.38);
        b.expectation = Some(briefing);
        b.orders.push(order(
            1,
            Task::Defend {
                pos: V2::ZERO,
                facing: std::f64::consts::PI,
            },
        ));
        b.initial_expectation(V2::ZERO, UnitId(2), None, 0.0);
        b.expectation_on_order(1, V2::ZERO, 1.0);
        assert_eq!(b.expectation, Some(briefing));
        b.orders.push(order(
            2,
            Task::Suppress {
                target: V2::new(-100.0, 0.0),
            },
        ));
        b.expectation_on_order(2, V2::ZERO, 900.0);
        assert!(b.search_bias(900.0, Side(0)).x < 0.0);
    }
}
