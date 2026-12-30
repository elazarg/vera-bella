//! Readiness before the alarm (docs/37 §10): a man at his post, at rest, asleep, or turning out.
//!
//! One mechanism, any era: what wakes a man and what alarms him is what he perceives (a shot or a
//! burst heard, rounds at him, a comrade's shout, an enemy he knows as an enemy), and after the
//! alarm he needs a time to be fighting that depends on where the alarm found him (awake at rest,
//! or asleep). A man not at his post does not act (rb-sim kernel: his doctrine is not stepped);
//! a man asleep perceives only what wakes him (`integrate`: his belief is not updated). Only
//! while READINESS is on; the scenario's `readiness` keys set the state at the start.
use crate::params as k;
use rb_core::c2::{Channel, Received};
use rb_core::person::{Person, Readiness};
use rb_core::ports::Percept;
use rb_core::{Rng, Time};

/// What woke or alarmed him this step, if anything: `Some(true)` an alarm (he turns out),
/// `Some(false)` woken only (asleep -> at rest: a noise that is not yet taken for the enemy).
fn cue(p: &Person, ps: &[Percept], ib: &[Received], asleep: bool) -> Option<bool> {
    // Fire at him or near him, a burst, a shot heard: any of these is an alarm, asleep or awake.
    // A report is far over any waking threshold at the ranges a shot is heard at all (docs/42
    // §30: arousal 50-80 dB(A) against a rifle's 150+ dB at 1 m).
    let fire = ps.iter().any(|x| matches!(x, Percept::Hit { .. } | Percept::NearMiss { .. } | Percept::Blast { .. } | Percept::Burst { .. } | Percept::HeardShot { .. } | Percept::BackgroundFire | Percept::UnplacedFire { .. } | Percept::Incoming { .. }));
    if fire { return Some(true) }
    // His own side's voice, whistle or runner: a comrade giving the alarm. Asleep, only what is
    // loud enough to wake him (a shout, a whistle, a man shaking him); awake, anything said.
    let own = ib.iter().any(|r| r.msg.sender_side == p.side && r.msg.sender != p.id && match r.msg.channel {
        Channel::Voice { shout } => shout || !asleep,
        Channel::Whistle | Channel::Runner { .. } => true,
        _ => !asleep,
    });
    if own { return Some(true) }
    if asleep {
        // A man moving beside him: footfalls over the waking threshold (`WAKE_DB` at the ear).
        let wake_m = 10f64.powf((k::MOVE_WALK_DB_1M.v() - k::WAKE_DB.v()) / 20.0);
        if ps.iter().any(|x| matches!(x, Percept::HeardMove { range_est_m, .. } if *range_est_m <= wake_m)) { return Some(false) }
        return None
    }
    None
}

/// Awake and not at his post: alarmed by an enemy he knows as an enemy (a contact of the other
/// side seen or heard this step; a figure or a noise of unknown side is not an alarm: docs/37 §10).
fn knows_enemy(p: &Person, t: Time) -> bool {
    p.belief.contacts.iter().any(|c| c.side.is_some_and(|s| s != p.side) && !c.down && c.last_seen >= t)
}

/// His time to be fighting after an alarm, s: uniform in the range for where it found him.
fn turn_out(p: &Person, seed: u64, t: Time, from: Readiness) -> Time {
    let (lo, hi) = if from.asleep() { (k::TURN_OUT_ASLEEP_LO_S.v(), k::TURN_OUT_ASLEEP_HI_S.v()) } else { (k::TURN_OUT_REST_LO_S.v(), k::TURN_OUT_REST_HI_S.v()) };
    let mut r = Rng::stream(seed, &[rb_core::rng::tag::NERVE, 0x5EAD1, p.id.0 as u64]);
    t + r.range(lo, hi)
}

/// Before his belief update: wake or alarm a man asleep. Returns whether he is (still) asleep.
pub(crate) fn before(p: &mut Person, ps: &[Percept], ib: &[Received], t: Time, seed: u64) -> bool {
    match p.nerve.readiness {
        Readiness::Asleep => match cue(p, ps, ib, true) {
            Some(true) => { p.nerve.readiness = Readiness::TurningOut { ready_at: turn_out(p, seed, t, Readiness::Asleep) }; false }
            Some(false) => { p.nerve.readiness = Readiness::Rest; false }
            None => true,
        },
        Readiness::TurningOut { ready_at } if t >= ready_at => { p.nerve.readiness = Readiness::Posts; false }
        _ => false,
    }
}

/// A cue he cannot place this step: a figure seen whose side he does not know, or a movement
/// heard (docs/37 §11.2: the crash taken for wreckage, the steps taken for a comrade's).
fn unplaced(ps: &[Percept]) -> bool {
    ps.iter().any(|x| matches!(x, Percept::HeardMove { .. } | Percept::Saw { side: None, down: false, .. }))
}

/// After his belief update: alarm a man awake at rest. With READINESS_ROUSE, a cue he cannot
/// place rouses him (listening, not acting), and it is the alarm only if it persists or comes
/// again at least ROUSE_REPEAT_S after the first, within ROUSE_WINDOW_S; else he settles back.
pub(crate) fn after(p: &mut Person, ps: &[Percept], ib: &[Received], t: Time, seed: u64) {
    if !matches!(p.nerve.readiness, Readiness::Rest | Readiness::Roused { .. }) { return }
    if cue(p, ps, ib, false).is_some() || knows_enemy(p, t) {
        p.nerve.readiness = Readiness::TurningOut { ready_at: turn_out(p, seed, t, Readiness::Rest) };
        return
    }
    if k::READINESS_ROUSE.v() == 0.0 { return }
    if let Readiness::Roused { since } = p.nerve.readiness {
        if t - since > k::ROUSE_WINDOW_S.v() { p.nerve.readiness = Readiness::Rest; }
    }
    if !unplaced(ps) { return }
    match p.nerve.readiness {
        Readiness::Rest => p.nerve.readiness = Readiness::Roused { since: t },
        Readiness::Roused { since } if t - since >= k::ROUSE_REPEAT_S.v() => {
            p.nerve.readiness = Readiness::TurningOut { ready_at: turn_out(p, seed, t, Readiness::Rest) };
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures;
    use rb_core::belief::{Contact, ContactKey, ContactSource};
    use rb_core::c2::{Addressee, Command, Content, Message, Reception};
    use rb_core::person::Posture;
    use rb_core::{PersonId, Side, V2};

    fn man(r: Readiness) -> Person {
        let mut p = fixtures::person(0, 0, 0, V2::new(0.0, 0.0), Posture::Prone);
        p.nerve.readiness = r;
        p
    }
    fn said(shout: bool, side: u8) -> Received {
        let msg = Message { sequence: 0, id: rb_core::MsgId(1), sender: PersonId(1), sender_side: Side(side), channel: Channel::Voice { shout }, to: Addressee::All, content: Content::Command(Command::GetDown), emitted_at: 0.0, origin: V2::new(5.0, 0.0), duration_s: 1.0 };
        Received { understood: msg.content.clone(), msg, at: 0.0, quality: Reception::Clear }
    }
    fn shot() -> Percept { Percept::HeardShot { bearing: 0.0, bearing_err: 0.1, range_est_m: 300.0, class: None, key: None, foe: None } }
    fn steps(r: f64) -> Percept { Percept::HeardMove { bearing: 0.0, bearing_err: 0.3, range_est_m: r } }

    #[test]
    fn the_scenario_names() {
        assert_eq!(Readiness::named("posts"), Some(Readiness::Posts));
        assert_eq!(Readiness::named("rest"), Some(Readiness::Rest));
        assert_eq!(Readiness::named("asleep"), Some(Readiness::Asleep));
        assert_eq!(Readiness::named("awake"), None);
        assert!(Readiness::Posts.acting(0.0) && !Readiness::Rest.acting(1e9) && !Readiness::Asleep.acting(1e9));
    }

    #[test]
    fn general_and_unplaced_fire_keep_the_same_readiness_alarm_as_a_located_shot() {
        let wake = |sound| {
            let mut p = man(Readiness::Asleep);
            assert!(!before(&mut p, &[sound], &[], 10.0, 7));
            p.nerve.readiness
        };
        let expected = wake(shot());
        assert_eq!(wake(Percept::BackgroundFire), expected);
        assert_eq!(wake(Percept::UnplacedFire { at:9.5, during:rb_core::belief::AttentionKind::Task }), expected);
    }

    #[test]
    fn a_shot_turns_a_sleeper_out_after_his_time() {
        let mut p = man(Readiness::Asleep);
        assert!(before(&mut p, &[], &[], 10.0, 7), "nothing heard: still asleep");
        assert!(!before(&mut p, &[shot()], &[], 10.0, 7));
        let Readiness::TurningOut { ready_at } = p.nerve.readiness else { panic!("{:?}", p.nerve.readiness) };
        assert!(ready_at >= 10.0 + k::TURN_OUT_ASLEEP_LO_S.v() && ready_at <= 10.0 + k::TURN_OUT_ASLEEP_HI_S.v());
        assert!(!p.nerve.readiness.acting(ready_at - 0.1) && p.nerve.readiness.acting(ready_at));
        before(&mut p, &[], &[], ready_at + 0.5, 7);
        assert_eq!(p.nerve.readiness, Readiness::Posts);
    }

    #[test]
    fn a_shout_wakes_a_sleeper_and_a_word_does_not() {
        let mut p = man(Readiness::Asleep);
        assert!(before(&mut p, &[], &[said(false, 0)], 0.0, 1), "a word spoken: still asleep");
        assert!(before(&mut p, &[], &[said(true, 1)], 0.0, 1), "the enemy's shout is not his comrade's alarm");
        assert!(!before(&mut p, &[], &[said(true, 0)], 0.0, 1));
        assert!(matches!(p.nerve.readiness, Readiness::TurningOut { .. }));
        let mut q = man(Readiness::Rest);
        after(&mut q, &[], &[said(false, 0)], 0.0, 1);
        assert!(matches!(q.nerve.readiness, Readiness::TurningOut { ready_at } if ready_at <= k::TURN_OUT_REST_HI_S.v()), "awake: a word is enough");
    }

    #[test]
    fn footfalls_wake_only_beside_him_and_not_as_an_alarm() {
        let wake_m = 10f64.powf((k::MOVE_WALK_DB_1M.v() - k::WAKE_DB.v()) / 20.0);
        let mut p = man(Readiness::Asleep);
        assert!(before(&mut p, &[steps(wake_m * 3.0)], &[], 0.0, 1));
        assert!(!before(&mut p, &[steps(wake_m * 0.5)], &[], 0.0, 1));
        assert_eq!(p.nerve.readiness, Readiness::Rest, "woken, not yet alarmed");
    }

    #[test]
    fn a_man_at_rest_is_alarmed_by_a_known_enemy_not_by_a_stranger() {
        let mut p = man(Readiness::Rest);
        let c = |side| Contact { key: ContactKey(9), pos: V2::new(60.0, 0.0), err_m: 5.0, last_seen: 5.0, visible: true, side, class: None, last_fired: -1e9, down: false, heard_only: false, source: ContactSource::Seen, mounted: false };
        p.belief.contacts.push(c(None));
        after(&mut p, &[], &[], 5.0, 1);
        assert_eq!(p.nerve.readiness, Readiness::Rest, "a figure not known for the enemy");
        p.belief.contacts[0] = c(Some(Side(1)));
        after(&mut p, &[], &[], 5.0, 1);
        assert!(matches!(p.nerve.readiness, Readiness::TurningOut { .. }));
    }

    #[test]
    fn an_unplaced_cue_rouses_and_only_its_repetition_alarms() {
        let old = k::READINESS_ROUSE.v();
        k::READINESS_ROUSE.set(1.0);
        let mut p = man(Readiness::Rest);
        after(&mut p, &[steps(40.0)], &[], 10.0, 1);
        assert_eq!(p.nerve.readiness, Readiness::Roused { since: 10.0 }, "a noise he cannot place: roused");
        after(&mut p, &[steps(40.0)], &[], 10.0 + k::ROUSE_REPEAT_S.v() * 0.5, 1);
        assert_eq!(p.nerve.readiness, Readiness::Roused { since: 10.0 }, "the same noise at once: still roused");
        after(&mut p, &[steps(40.0)], &[], 10.0 + k::ROUSE_REPEAT_S.v(), 1);
        assert!(matches!(p.nerve.readiness, Readiness::TurningOut { .. }), "repeated: the alarm");
        let mut q = man(Readiness::Rest);
        after(&mut q, &[steps(40.0)], &[], 0.0, 1);
        after(&mut q, &[], &[], k::ROUSE_WINDOW_S.v() + 1.0, 1);
        assert_eq!(q.nerve.readiness, Readiness::Rest, "nothing more: he settles back");
        k::READINESS_ROUSE.set(old);
        let mut r = man(Readiness::Rest);
        after(&mut r, &[steps(40.0)], &[], 0.0, 1);
        assert_eq!(r.nerve.readiness, Readiness::Rest, "switch off: O3's rule");
    }
}
