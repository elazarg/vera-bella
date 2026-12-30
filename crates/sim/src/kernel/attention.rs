//! One deliberate focus from the observer's evidence, selected after
//! every observer has looked and decided, before clearing the inbox.
//! No other person, vehicle, sender or stimulus is looked up here.
use super::Sim;
use rb_core::belief::{
    AttendedMessage as Message, AttendedSound as Sound, Attention, AttentionKind as Kind, Focus,
    SituationEstimate, VehicleContact, THREAT_SECTORS,
};
use rb_core::c2::{Addressee, Content, Receipt, Reception, Report, Task};
use rb_core::ports::Percept;
use rb_core::{PersonId, Side, Time, UnitId, V2};

// Grade D hypotheses. The recovery gap applies to incidental sights and
// sounds. Urgent percepts and messages are delivered regardless.
const FRESH_AFTER_S: f64 = 4.0;
const RECOVER_S: f64 = 0.5;
const ORIENT_S: f64 = 0.75;
const PROCESS_S: f64 = 1.25;

#[derive(Clone)]
pub(super) struct History {
    visual: [Time; THREAT_SECTORS],
    sound: [Time; THREAT_SECTORS],
    movement: [Time; THREAT_SECTORS],
    decided: bool,
    last_task: Option<u64>,
}

impl Default for History {
    fn default() -> Self {
        History {
            visual: [-1e9; THREAT_SECTORS],
            sound: [-1e9; THREAT_SECTORS],
            movement: [-1e9; THREAT_SECTORS],
            decided: false,
            last_task: None,
        }
    }
}

struct Evidence<'a> {
    t: Time,
    id: PersonId,
    side: Side,
    unit: UnitId,
    here: V2,
    percepts: &'a [Percept],
    vehicles: &'a [VehicleContact],
    inbox: &'a [Receipt],
    task: Option<u64>,
}

impl Evidence<'_> {
    fn processing(&self, r: &Receipt) -> Option<Message> {
        if r.msg.sender == self.id
            || r.msg.sender_side != self.side
            || r.quality != Reception::Clear
        {
            return None;
        }
        let addressed = match r.msg.to {
            Addressee::Person(p) => self.id == p,
            Addressee::Unit(u) => self.unit == u,
            Addressee::All => false,
        };
        if !addressed {
            return None;
        }
        match &r.understood {
            Content::Order(o) if !matches!(o.task, Task::Signal { .. } | Task::Word { .. }) => {
                Some(Message::Order)
            }
            Content::Report(Report::Contact { .. }) => Some(Message::Contact),
            Content::Report(Report::Armour { .. }) => Some(Message::Armour),
            Content::Report(Report::Formation(_) | Report::Sighting(_)) => Some(Message::Formation),
            Content::Report(Report::Place(_)) => Some(Message::Place),
            _ => None,
        }
    }
}

struct Offer {
    priority: u8,
    range2: f64,
    sector: usize,
    kind: Kind,
}

/// Read the old history until all simultaneous offers are in. A volley
/// is one novelty per sector, independent of traversal order.
#[derive(Default)]
struct Offers {
    sectors: u16,
    best: Option<Offer>,
}

impl Offers {
    fn notice(
        &mut self,
        previous: &[Time; THREAT_SECTORS],
        t: Time,
        (priority, kind): (u8, Kind),
        bearing: f64,
        error: f64,
        range2: f64,
    ) {
        let s = SituationEstimate::sector(bearing);
        // A noisy bearing can fall on either side of a sector edge.
        // Remember the uncertainty on the circle, including across east.
        let mut mask = 1_u16 << s;
        if error > 0.0 {
            mask |= mask.rotate_left(1) | mask.rotate_right(1);
            if error > std::f64::consts::TAU / THREAT_SECTORS as f64 {
                mask |= mask.rotate_left(1) | mask.rotate_right(1);
            }
        }
        self.sectors |= mask;
        if t - previous[s] < FRESH_AFTER_S {
            return;
        }
        if self.best.as_ref().is_none_or(|o| {
            priority > o.priority || (priority == o.priority && (range2, s) < (o.range2, o.sector))
        }) {
            self.best = Some(Offer {
                priority,
                range2,
                sector: s,
                kind,
            });
        }
    }

    fn remember(&self, previous: &mut [Time; THREAT_SECTORS], t: Time) {
        let mut mask = self.sectors;
        while mask != 0 {
            previous[mask.trailing_zeros() as usize] = t;
            mask &= mask - 1;
        }
    }
}

impl History {
    /// A visual cue and a sound in the same sector are different
    /// observations. Neither carries a persistent source key.
    fn update(&mut self, a: &mut Attention, e: Evidence<'_>) -> Option<Kind> {
        let t = e.t;
        let mut visual = Offers::default();
        let mut sound = Offers::default();
        // A new sound of movement can stand out amid familiar gunfire.
        let mut movement = Offers::default();
        let mut urgent = false;
        let mut see = |pos: V2, priority| {
            let d = pos - e.here;
            visual.notice(
                &self.visual,
                t,
                (priority, Kind::Visual),
                d.angle(),
                0.0,
                d.len2(),
            );
        };
        for p in e.percepts {
            match *p {
                Percept::Hit { .. }
                | Percept::Incoming { .. }
                | Percept::NearMiss { .. }
                | Percept::Blast { .. } => urgent = true,
                Percept::Saw {
                    pos,
                    side,
                    firing,
                    down: false,
                    ..
                } if side != Some(e.side) => see(pos, if firing { 5 } else { 3 }),
                Percept::SawFormation(m) if m.side != Some(e.side) => see(m.pos, 3),
                Percept::SawPlatform {
                    pos,
                    side,
                    knocked_out: false,
                    ..
                } if side != Some(e.side) => see(pos, 4),
                Percept::HeardMove {
                    bearing,
                    bearing_err,
                    range_est_m,
                } if bearing_err <= rb_senses::params::HEARD_PLACE_MAX_RAD.v() => movement.notice(
                    &self.movement,
                    t,
                    (4, Kind::Sound(Sound::Movement)),
                    bearing,
                    bearing_err,
                    range_est_m * range_est_m,
                ),
                Percept::HeardShot {
                    bearing,
                    bearing_err,
                    range_est_m,
                    key: None,
                    foe,
                    ..
                } if foe != Some(false)
                    && bearing_err <= rb_senses::params::HEARD_PLACE_MAX_RAD.v() =>
                {
                    let priority = if foe == Some(true)
                        || range_est_m <= rb_senses::params::HEARD_FIRE_NEAR_M.v()
                    {
                        3
                    } else {
                        1
                    };
                    sound.notice(
                        &self.sound,
                        t,
                        (priority, Kind::Sound(Sound::Gunfire)),
                        bearing,
                        bearing_err,
                        range_est_m * range_est_m,
                    )
                }
                _ => {}
            }
        }
        // Platform perception updates the observer's marks directly.
        for v in e.vehicles {
            if v.knocked_out || v.side == Some(e.side) {
                continue;
            }
            if v.visible && v.last_seen == t {
                see(v.pos, 4);
            } else if v.heard_only && v.last_heard == t {
                let d = v.pos - e.here;
                // Engine localisation is no finer than a sector.
                movement.notice(
                    &self.movement,
                    t,
                    (2, Kind::Sound(Sound::Engine)),
                    d.angle(),
                    std::f64::consts::TAU / THREAT_SECTORS as f64,
                    d.len2(),
                );
            }
        }
        visual.remember(&mut self.visual, t);
        sound.remember(&mut self.sound, t);
        movement.remember(&mut self.movement, t);

        // Starting a scenario with instructions costs nothing. Returning
        // to the same order after an interruption costs nothing.
        let changed = self.decided && e.task.is_some() && self.last_task != e.task;
        self.decided = true;
        if e.task.is_some() {
            self.last_task = e.task;
        }
        if urgent {
            if let Some(f) = &mut a.focus {
                f.until = f.until.min(t);
            }
            return None;
        }
        let mut messages = e.inbox.iter().filter_map(|r| e.processing(r));
        let (kind, sector, duration) = if let Some(first) = messages.next() {
            let content = if messages.next().is_some() {
                Message::Several
            } else {
                first
            };
            (Kind::Message(content), None, PROCESS_S)
        } else if changed {
            (Kind::Task, None, PROCESS_S)
        } else {
            if a.focus.is_some_and(|f| t < f.until + RECOVER_S) {
                return None;
            }
            // New firing shapes outrank unexplained movement, then
            // ordinary shapes, recognised firing and ambiguous reports.
            // Among the three winners a visual cue wins ties. Movement
            // and fire have disjoint priorities.
            let best = [sound.best, movement.best, visual.best]
                .into_iter()
                .flatten()
                .max_by_key(|offer| offer.priority)?;
            (best.kind, Some(best.sector), ORIENT_S)
        };
        a.focus = Some(Focus {
            since: t,
            until: t + duration,
            kind,
            sector,
        });
        Some(kind)
    }
}

impl Sim {
    pub(crate) fn enable_shared_attention(&mut self) {
        self.attention = Some(vec![History::default(); self.w.persons.len()]);
        for p in &mut self.w.persons {
            p.belief.attention = Some(Box::default());
        }
    }

    pub(super) fn attend(&mut self, i: usize, task: Option<u64>) {
        let p = &mut self.w.persons[i];
        let t = self.w.t;
        if !p.nerve.readiness.acting(t) || self.sched.eyes(i) > 1.0 {
            return;
        }
        let Some(a) = p.belief.attention.as_deref_mut() else {
            return;
        };
        let h = &mut self.attention.as_mut().unwrap()[i];
        let kind = h.update(
            a,
            Evidence {
                t,
                id: p.id,
                side: p.side,
                unit: p.unit,
                here: p.pos,
                task,
                percepts: &self.percepts[i],
                vehicles: &p.belief.vehicles,
                inbox: &self.inbox_ctrl[i],
            },
        );
        if let (Some(k), Some(prof)) = (kind, self.prof.as_mut()) {
            let ix = match k {
                Kind::Visual => 0,
                Kind::Sound(_) => 1,
                Kind::Message(_) => 2,
                Kind::Task => 3,
            };
            prof.focus[ix] += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::belief::ContactKey;
    use rb_core::c2::{Channel, MessageHeader};
    use rb_core::MsgId;
    use std::f64::consts::{PI, TAU};

    fn evidence(t: Time, percepts: &[Percept]) -> Evidence<'_> {
        Evidence {
            t,
            id: PersonId(3),
            side: Side(0),
            unit: UnitId(7),
            here: V2::ZERO,
            percepts,
            vehicles: &[],
            inbox: &[],
            task: None,
        }
    }
    fn report() -> Receipt {
        Receipt {
            msg: MessageHeader {
                id: MsgId(1),
                sender: PersonId(2),
                sender_side: Side(0),
                channel: Channel::Voice { shout: false },
                to: Addressee::Unit(UnitId(7)),
                emitted_at: -5.0,
            },
            at: 0.0,
            quality: Reception::Clear,
            understood: Content::Report(Report::Contact {
                at: V2::new(50., 60.),
                count: 2,
                err_m: 40.,
                side: None,
                observed_at: -5.,
            }),
        }
    }
    fn shot(bearing: f64) -> Percept {
        Percept::HeardShot {
            bearing,
            bearing_err: 0.33,
            range_est_m: 450.,
            class: None,
            key: None,
            foe: None,
        }
    }

    #[test]
    fn same_direction_recovers_only_after_a_gap_and_handles_wrapping() {
        let mut h = History::default();
        let mut a = Attention::default();
        assert_eq!(
            h.update(&mut a, evidence(0., &[shot(TAU - 0.24)])),
            Some(Kind::Sound(Sound::Gunfire))
        );
        assert_eq!(a.focus.unwrap().sector, Some(15));
        // Same pattern jittering either side of the angular seam.
        for t in [1.5, 3.5, 5.0] {
            assert_eq!(h.update(&mut a, evidence(t, &[shot(0.04)])), None);
        }
        assert!(!a.busy(5.0));
        assert_eq!(
            h.update(&mut a, evidence(5.5, &[shot(PI)])),
            Some(Kind::Sound(Sound::Gunfire))
        );
        assert_eq!(a.focus.unwrap().sector, Some(8));
        assert_eq!(
            h.update(&mut a, evidence(9., &[shot(0.)])),
            Some(Kind::Sound(Sound::Gunfire))
        );
    }

    #[test]
    fn movement_can_draw_attention_amid_fire_but_steady_noise_cannot_hold_it() {
        let mut h = History::default();
        let mut a = Attention::default();
        assert_eq!(
            h.update(&mut a, evidence(0., &[shot(0.)])),
            Some(Kind::Sound(Sound::Gunfire))
        );
        let movement = Percept::HeardMove {
            bearing: 0.1,
            bearing_err: 0.28,
            range_est_m: 30.,
        };
        assert_eq!(
            h.update(&mut a, evidence(1.5, &[movement.clone(), shot(0.)])),
            Some(Kind::Sound(Sound::Movement))
        );
        for i in 4..50 {
            assert_eq!(
                h.update(
                    &mut a,
                    evidence(i as f64 * 0.5, &[shot(0.), movement.clone()])
                ),
                None
            );
        }
        assert!(!a.busy(25.0));
    }

    #[test]
    fn simultaneous_cues_have_one_order_independent_winner_and_an_alarm_interrupts() {
        let mut cues = vec![
            shot(0.0),
            shot(PI / 3.),
            shot(PI),
            Percept::SawPlatform {
                key: ContactKey(100),
                pos: V2::new(0., -300.),
                err_m: 8.,
                side: None,
                class: None,
                heading: 0.,
                turret_bearing: None,
                moving: false,
                firing: false,
                knocked_out: false,
            },
        ];
        let run = |cues: &[Percept]| {
            let mut h = History::default();
            let mut a = Attention::default();
            assert_eq!(h.update(&mut a, evidence(7., cues)), Some(Kind::Visual));
            let f = a.focus.unwrap();
            assert_eq!(f.sector, Some(12));
            assert_eq!(
                h.update(
                    &mut a,
                    evidence(
                        7.5,
                        &[Percept::Incoming {
                            at: V2::ZERO,
                            landed: false,
                            heard: true
                        }]
                    )
                ),
                None
            );
            assert!(!a.busy(7.5));
            assert_eq!(a.focus.unwrap().until, 7.5);
            f
        };
        let first = run(&cues);
        cues.reverse();
        assert_eq!(first, run(&cues));
    }

    #[test]
    fn only_a_clear_addressed_substantive_receipt_uses_the_message_slot() {
        let e = evidence(0., &[]);
        assert_eq!(e.processing(&report()), Some(Message::Contact));
        let mut r = report();
        r.msg.to = Addressee::Person(e.id);
        assert_eq!(e.processing(&r), Some(Message::Contact));
        for to in [
            Addressee::All,
            Addressee::Unit(UnitId(8)),
            Addressee::Person(PersonId(4)),
        ] {
            r.msg.to = to;
            assert_eq!(e.processing(&r), None);
        }
        for quality in [Reception::Partial, Reception::Garbled] {
            assert!(e
                .processing(&Receipt {
                    quality,
                    ..report()
                })
                .is_none());
        }
        for understood in [
            Content::Code(2),
            Content::Report(Report::Ack(MsgId(12))),
            Content::Command(rb_core::c2::Command::GetDown),
        ] {
            assert!(e
                .processing(&Receipt {
                    understood,
                    ..report()
                })
                .is_none());
        }
        let mut r = report();
        r.msg.sender_side = Side(1);
        assert_eq!(e.processing(&r), None);
        r.msg.sender_side = e.side;
        r.msg.sender = e.id;
        assert_eq!(e.processing(&r), None);
    }

    #[test]
    fn changing_task_and_processing_its_message_never_charge_twice() {
        let mut h = History::default();
        let mut a = Attention::default();
        let mut decide = |t, task, inbox: &[Receipt]| {
            h.update(
                &mut a,
                Evidence {
                    task,
                    inbox,
                    ..evidence(t, &[])
                },
            )
        };
        assert_eq!(decide(0., Some(2), &[]), None);
        assert_eq!(decide(1., None, &[]), None);
        assert_eq!(decide(2., Some(2), &[]), None);
        assert_eq!(
            decide(3., Some(3), &[report(), report()]),
            Some(Kind::Message(Message::Several))
        );
        assert_eq!(decide(4.5, Some(3), &[]), None);
        assert_eq!(decide(5., Some(4), &[]), Some(Kind::Task));
        assert_eq!(a.focus.unwrap().sector, None);
        assert!(!a.busy(6.25));
    }
}
