//! Experimental orienting response to recurring distant fire (docs/37).
//! All inputs are available at the listener. In particular there is no
//! cross-pass shooter identity. Never remove energy from the noise field.
use super::k;
use rb_core::{
    belief::{AttentionKind, Focus, SituationEstimate},
    data::WeaponClass,
    geom::angle_diff,
};

// Model assumptions. A single loud volley cannot teach familiarity.
// Long gaps, a substantial rise in level or a different pattern draw
// attention. Even a steady pattern gets an occasional fresh assessment.
const STREAMS: usize = 8;
const SECTOR: f64 = std::f64::consts::PI / 8.0;
const RANGE_RATIO: f64 = 1.8;
const LEARN_S: f64 = 1.5;
const RESET_S: f64 = 3.0;
const RECHECK_S: f64 = 3.0;
const RISE_DB: f64 = 6.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Cue {
    pub bearing: f64,
    pub range: f64,
    pub snr: f64,
    pub class: Option<WeaponClass>,
    pub foe: Option<bool>,
}

impl Cue {
    /// Cues worth localising even under load or after repeated exposure.
    /// Use the listener's estimate, never the actual position or side.
    fn protected(self, tracked: bool, watch: Option<(f64, f64)>) -> bool {
        tracked
            || self.foe == Some(true)
            || self.range <= k::HEARD_FIRE_NEAR_M.v()
            || watch.is_some_and(|(a, w)| angle_diff(self.bearing, a).abs() <= w)
            || matches!(self.class, Some(WeaponClass::Lmg | WeaponClass::Gpmg))
    }

    /// The same low-SNR region as the existing bearing-error law.
    /// Preserve all recognised reports as well as the attended quadrant.
    pub fn unplaced(self, focus: Focus, tracked: bool, watch: Option<(f64, f64)>) -> bool {
        if self.snr >= LOW_SNR_DB
            || self.foe.is_some()
            || self.class.is_some()
            || self.protected(tracked, watch)
        {
            return false;
        }
        match focus.kind {
            AttentionKind::Visual => focus.sector.is_some_and(|s| {
                angle_diff(self.bearing, SituationEstimate::sector_bearing(s)).abs()
                    > std::f64::consts::FRAC_PI_4
            }),
            AttentionKind::Sound(_) => false,
            AttentionKind::Message(_) | AttentionKind::Task => true,
        }
    }
}

pub(super) const LOW_SNR_DB: f64 = 10.0;

#[derive(Clone, Copy, Debug)]
struct Stream {
    anchor: Cue,
    start: f64,
    last: f64,
    checked: f64,
    passes: u8,
}

impl Stream {
    fn new(anchor: Cue, t: f64) -> Self {
        Self {
            anchor,
            start: t,
            last: t,
            checked: t,
            passes: 1,
        }
    }

    fn matches(&self, t: f64, cue: Cue) -> bool {
        let a = self.anchor;
        t - self.last < RESET_S
            && a.class == cue.class
            && a.foe == cue.foe
            && a.range <= RANGE_RATIO * cue.range
            && cue.range <= RANGE_RATIO * a.range
            && angle_diff(cue.bearing, a.bearing).abs() <= SECTOR
    }
}

#[derive(Clone, Debug, Default)]
pub(super) struct Listener {
    streams: Vec<Stream>,
    pub heard: u64,
    pub background: u64,
    pub unplaced: u64,
}

impl Listener {
    /// This is a choice about fresh localisation and attention, after
    /// detection and recognition. An attended direction or an associated
    /// contact gets a full update regardless of its acoustic history.
    pub fn familiar(&mut self, t: f64, cue: Cue, tracked: bool, watch: Option<(f64, f64)>) -> bool {
        // A recognised friendly support weapon has a coordination role.
        if cue.protected(tracked, watch) {
            return false;
        }
        if let Some(s) = self.streams.iter_mut().find(|s| s.matches(t, cue)) {
            if cue.snr >= s.anchor.snr + RISE_DB {
                *s = Stream::new(cue, t);
                return false;
            }
            if t > s.last {
                s.passes = s.passes.saturating_add(1);
            }
            // The current pass counts once, even if a whole volley
            // matches this pattern. Three earlier passes are required.
            let familiar = s.passes > 3 && t - s.start >= LEARN_S;
            s.last = t;
            if !familiar || t - s.checked >= RECHECK_S {
                s.checked = t;
                return false;
            }
            self.background += 1;
            return true;
        }
        let fresh = Stream::new(cue, t);
        if self.streams.len() < STREAMS {
            self.streams.push(fresh);
        } else if let Some(slot) = self
            .streams
            .iter_mut()
            .min_by(|a, b| a.last.total_cmp(&b.last))
        {
            *slot = fresh;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::belief::{AttendedMessage, AttendedSound};
    fn distant() -> Cue {
        Cue {
            bearing: 3.10,
            range: 540.,
            snr: 12.,
            class: None,
            foe: None,
        }
    }
    fn trained() -> Listener {
        let mut l = Listener::default();
        for t in [0., 0.5, 1.0] {
            assert!(!l.familiar(t, distant(), false, None));
        }
        l
    }

    #[test]
    fn divided_attention_protects_recognised_near_attended_and_distinct_fire() {
        let cue = Cue {
            snr: 5.0,
            ..distant()
        };
        let busy = Focus {
            since: 1.,
            until: 2.,
            kind: AttentionKind::Message(AttendedMessage::Contact),
            sector: None,
        };
        assert!(cue.unplaced(busy, false, None));
        assert!(cue.unplaced(
            Focus {
                kind: AttentionKind::Task,
                ..busy
            },
            false,
            None
        ));
        assert!(!cue.unplaced(busy, true, None));
        assert!(!cue.unplaced(busy, false, Some((-3.10, 0.21))));
        for preserved in [
            Cue {
                snr: LOW_SNR_DB,
                ..cue
            },
            Cue {
                foe: Some(false),
                ..cue
            },
            Cue {
                foe: Some(true),
                ..cue
            },
            Cue {
                class: Some(WeaponClass::Gpmg),
                ..cue
            },
            Cue { range: 30., ..cue },
        ] {
            assert!(!preserved.unplaced(busy, false, None));
        }
        let toward = Focus {
            kind: AttentionKind::Visual,
            sector: Some(8),
            ..busy
        };
        assert!(!cue.unplaced(toward, false, None));
        let away = Focus {
            sector: Some(0),
            ..toward
        };
        assert!(cue.unplaced(away, false, None));
        assert!(!cue.unplaced(
            Focus {
                kind: AttentionKind::Sound(AttendedSound::Gunfire),
                ..away
            },
            false,
            None
        ));
    }

    #[test]
    fn divided_attention_leaves_the_noise_and_the_miss_intact_but_creates_no_mark() {
        use crate::HumanSenses;
        use rb_core::{
            belief::Attention,
            person::Posture,
            ports::{Percept, Schedule, SensesModel, Stimulus},
            PersonId,
        };
        let mut w = crate::fixtures::pair(7, 530., Posture::Prone);
        w.persons[0].watch = None;
        let from = w.persons[1].pos;
        let r = w.persons[0].pos.dist(from);
        let db_1m = w.noise.ambient_db
            + 5.0
            + 20.0 * r.log10()
            + k::ATM_DB_PER_M.v() * r
            + HumanSenses::threshold_rise_db(&w.persons[0]);
        let events = [
            Stimulus::Shot {
                shooter: PersonId(1),
                from,
                class: WeaponClass::Rifle,
                db_1m,
            },
            Stimulus::NearMiss {
                shooter: PersonId(1),
                victim: PersonId(0),
                miss_m: 3.,
                supersonic: true,
                from,
            },
        ];
        let mut base = HumanSenses::default();
        let mut occupied = HumanSenses::default();
        let sched = Schedule::all(2, 0.5);
        let focus = Focus {
            since: 0.,
            until: 100.,
            kind: AttentionKind::Message(AttendedMessage::Contact),
            sector: None,
        };
        base.ensure(2);
        occupied.ensure(2);
        let mut lost = 0;
        for k in 0..100 {
            w.t = k as f64 * 0.5;
            w.tick = k * 5;
            let mut a = vec![vec![]; 2];
            let mut b = a.clone();
            w.persons[0].belief.attention = None;
            base.hearing(&w, &events, &sched, &mut a);
            w.persons[0].belief.attention = Some(Box::new(Attention {
                focus: Some(focus),
                ..Default::default()
            }));
            occupied.hearing(&w, &events, &sched, &mut b);
            assert_eq!(base.snr[0], occupied.snr[0]);
            assert!((base.snr[0] - 5.).abs() < 1e-6);
            let miss = |ps: &[Percept]| {
                ps.iter()
                    .find(|p| matches!(p, Percept::NearMiss { .. }))
                    .cloned()
            };
            assert!(miss(&a[0]).is_some());
            assert_eq!(miss(&a[0]), miss(&b[0]));
            let unplaced = Percept::UnplacedFire {
                at: w.t,
                during: AttentionKind::Message(AttendedMessage::Contact),
            };
            if b[0].contains(&unplaced) {
                assert!(!b[0].iter().any(|p| matches!(p, Percept::HeardShot { .. })));
                assert!(a[0].iter().any(|p| matches!(
                    p,
                    Percept::HeardShot {
                        key: None,
                        foe: None,
                        ..
                    }
                )));
                lost += 1;
            } else {
                assert_eq!(a, b);
            }
        }
        assert!(lost > 0 && lost < 100);
        assert_eq!(occupied.unplaced_count(), lost);
        assert_eq!(occupied.hearing_counts(), (100, 0));
        let at = w.t - 1.;
        let ps = vec![
            vec![Percept::UnplacedFire {
                at,
                during: AttentionKind::Message(AttendedMessage::Contact),
            }],
            vec![],
        ];
        occupied.integrate(&mut w, &ps, &[], 0.5);
        let b = &w.persons[0].belief;
        assert_eq!(
            b.attention.as_ref().unwrap().unplaced,
            Some((at, AttentionKind::Message(AttendedMessage::Contact)))
        );
        assert!(b.background_fire_at.is_none() && b.contacts.is_empty());
        assert!(b.threat_bearing.is_none() && b.under_fire_at.is_none());
    }

    #[test]
    fn repeating_fire_keeps_masking_and_independent_near_miss_bearings() {
        use rb_core::{
            person::Posture,
            ports::{Percept, Schedule, SensesModel, Stimulus},
            PersonId,
        };
        let mut w = crate::fixtures::pair(7, 530., Posture::Prone);
        w.persons[0].watch = None;
        let from = w.persons[1].pos;
        let events = [
            Stimulus::Shot {
                shooter: PersonId(1),
                from,
                class: WeaponClass::Rifle,
                db_1m: 158.,
            },
            Stimulus::NearMiss {
                shooter: PersonId(1),
                victim: PersonId(0),
                miss_m: 3.,
                supersonic: true,
                from,
            },
        ];
        let mut base = crate::HumanSenses::default();
        let mut learnt = crate::HumanSenses::default().auditory_habituation(true);
        let mut n = 0;
        let sched = Schedule::all(2, 0.5);
        for k in 0..160 {
            w.tick = k * 5;
            w.t = k as f64 * 0.5;
            let mut a = vec![vec![]; 2];
            let mut b = a.clone();
            base.ensure(2);
            learnt.ensure(2);
            base.hearing(&w, &events, &sched, &mut a);
            learnt.hearing(&w, &events, &sched, &mut b);
            assert_eq!(base.snr[0], learnt.snr[0]);
            let miss = |ps: &[Percept]| {
                ps.iter().find_map(|p| match *p {
                    Percept::NearMiss { from_bearing, .. } => from_bearing,
                    _ => None,
                })
            };
            assert!(miss(&a[0]).is_some());
            assert_eq!(miss(&a[0]), miss(&b[0]));
            if b[0].iter().any(|p| matches!(p, Percept::BackgroundFire)) {
                assert!(a[0].iter().any(|p|matches!(p,Percept::HeardShot{foe:None|Some(false),key:None,range_est_m,..} if *range_est_m>k::HEARD_FIRE_NEAR_M.v())));
                n += 1;
            }
        }
        assert!(n > 0);
        assert_eq!(base.hearing_counts(), (160, 0));
        assert_eq!(learnt.hearing_counts(), (160, n));
    }

    #[test]
    fn repetition_takes_time_and_attention_recovers() {
        let mut l = Listener::default();
        for _ in 0..500 {
            assert!(!l.familiar(0., distant(), false, None));
        }
        assert!(!l.familiar(1.6, distant(), false, None));
        let mut l = trained();
        assert!(l.familiar(
            1.5,
            Cue {
                bearing: -3.12,
                ..distant()
            },
            false,
            None
        ));
        assert!(l.familiar(3.0, distant(), false, None));
        assert!(!l.familiar(4.0, distant(), false, None)); // periodic check
        assert!(!l.familiar(7.0, distant(), false, None)); // quiet interval
        assert_eq!(l.background, 2);
    }

    #[test]
    fn another_shot_on_the_third_pass_cannot_complete_training() {
        let mut l = Listener::default();
        for t in [0.0, 1.0, 2.0, 2.0, 2.0] {
            assert!(!l.familiar(t, distant(), false, None));
        }
        assert!(l.familiar(2.5, distant(), false, None));
    }

    #[test]
    fn change_relevance_and_new_evidence_restore_attention() {
        for cue in [
            Cue {
                bearing: 1.0,
                ..distant()
            },
            Cue {
                snr: 19.,
                ..distant()
            },
            Cue {
                range: 140.,
                ..distant()
            },
            Cue {
                range: 290.,
                ..distant()
            },
            Cue {
                foe: Some(true),
                ..distant()
            },
            Cue {
                class: Some(WeaponClass::Rifle),
                ..distant()
            },
        ] {
            let mut l = trained();
            assert!(!l.familiar(1.5, cue, false, None));
        }
        let mut l = trained();
        assert!(!l.familiar(1.5, distant(), true, None));
        assert!(!l.familiar(1.5, distant(), false, Some((-3., 0.3))));
        assert!(l.familiar(1.5, distant(), false, None));
        // Another listener at the same instant has no such history.
        assert!(!Listener::default().familiar(1.5, distant(), false, None));
    }
}
