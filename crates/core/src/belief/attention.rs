//! A short commitment of deliberate attention (experimental, docs/37).
//! It takes effect after the observer's decision. The previous commitment
//! is retained through the next look, including a long quiet interval.
use super::{Belief, SituationEstimate};
use crate::{Side, Time, V2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttentionKind {
    Visual,
    Sound(AttendedSound),
    Message(AttendedMessage),
    Task,
}

/// Only the broad category the observer recognised. No source or destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttendedSound {
    Gunfire,
    Movement,
    Engine,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttendedMessage {
    Order,
    Contact,
    Armour,
    Formation,
    Place,
    Several,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Focus {
    pub since: Time,
    pub until: Time,
    pub kind: AttentionKind,
    /// A coarse direction as perceived, only for a visual or acoustic cue.
    pub sector: Option<usize>,
}

impl Focus {
    /// Share of the preceding search interval spent on this commitment.
    /// An instantaneous query is useful for the diagnostic hazard function.
    pub fn share(self, t: Time, dt: f64) -> f64 {
        if dt <= 0.0 {
            return if self.since <= t && t < self.until {
                1.0
            } else {
                0.0
            };
        }
        ((t.min(self.until) - (t - dt).max(self.since)) / dt).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Attention {
    pub focus: Option<Focus>,
    /// Last time the observer heard distant firing but could not place
    /// it while otherwise occupied. No azimuth, source, side or count.
    pub unplaced: Option<(Time, AttentionKind)>,
}

impl Attention {
    pub fn active(&self, t: Time) -> Option<Focus> {
        self.focus.filter(|f| f.since <= t && t < f.until)
    }

    pub fn busy(&self, t: Time) -> bool {
        self.active(t).is_some()
    }
}

impl Belief {
    /// Compute once per observer. Add the dot product of the second
    /// term with the search direction to the first. An explicit watch
    /// and near-field detection are handled separately by the caller.
    pub fn free_search(&self, t: Time, dt: f64, side: Side) -> (f64, V2) {
        let prior = self.search_bias(t, side);
        let Some(f) = self.attention.as_deref().and_then(|a| a.focus) else {
            return (1.0, prior);
        };
        let share = f.share(t, dt);
        if share == 0.0 {
            return (1.0, prior);
        }
        match f.kind {
            AttentionKind::Visual | AttentionKind::Sound(_) => {
                // Cross-fade a broad expectation to the observed cue.
                // Equal gains and losses about the circle. No extra eyes.
                let Some(sector) = f.sector else {
                    return (1.0, prior);
                };
                let cue = V2::from_angle(SituationEstimate::sector_bearing(sector));
                (1.0, prior * (1.0 - share) + cue * (0.35 * share))
            }
            AttentionKind::Message(_) | AttentionKind::Task => {
                // Comprehension and changing task leave some capacity for
                // scanning. Both constants are hypotheses, grade D.
                let available = 1.0 - 0.40 * share;
                (available, prior * available)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::belief::{EnemyExpectation, ExpectedEnemy};

    fn occupied(kind: AttentionKind, sector: Option<usize>) -> Belief {
        let mut b = Belief::default();
        b.attention = Some(Box::new(Attention {
            focus: Some(Focus {
                since: 10.0,
                until: 11.0,
                kind,
                sector,
            }),
            ..Default::default()
        }));
        b
    }

    #[test]
    fn only_time_actually_occupied_counts_even_with_unequal_personal_rates() {
        let b = occupied(AttentionKind::Message(AttendedMessage::Order), None);
        let s = |t, dt| b.free_search(t, dt, Side(0)).0;
        assert_eq!(s(10.0, 0.5), 1.0);
        assert_eq!(s(10.0, 0.0), 0.60);
        assert_eq!(s(10.5, 0.5), 0.60);
        assert_eq!(s(11.0, 0.0), 1.0);
        assert_eq!(s(12.0, 2.0), 0.80);
        assert_eq!(s(13.0, 2.0), 1.0);
        assert_eq!(s(12.0, 2.0), (s(10.5, 0.5) + s(11.0, 0.5) + 2.0) / 4.0);
    }

    #[test]
    fn orienting_redistributes_existing_search_with_no_compounded_briefing_bonus() {
        for kind in [
            AttentionKind::Sound(AttendedSound::Gunfire),
            AttentionKind::Visual,
        ] {
            let mut b = occupied(kind, Some(8));
            b.expectation = Some(EnemyExpectation::briefing(
                0.,
                ExpectedEnemy::Resistance,
                1.0,
            ));
            assert!(b.free_search(10.0, 0.5, Side(0)).1.x > 0.0);
            let (base, direction) = b.free_search(10.5, 0.5, Side(0));
            assert_eq!(base, 1.0);
            assert!((direction.x + 0.35).abs() < 1e-9);
            let total: f64 = (0..16)
                .map(|i| base + direction.dot(V2::from_angle(SituationEstimate::sector_bearing(i))))
                .sum();
            assert!((total - 16.0).abs() < 1e-9);
            assert_eq!(
                b.free_search(12., 1., Side(0)).1,
                b.search_bias(12., Side(0))
            );
            assert!(b.contacts.is_empty() && b.vehicles.is_empty());
        }
    }
}
