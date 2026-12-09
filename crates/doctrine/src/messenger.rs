//! Messengers (runners): carry a message to the addressee; otherwise stay by the leader. The
//! kernel delivers when the runner is within ~3 m of him.
//!
//! The runner goes where he believes the addressee is. If he is not there (he has moved since
//! he was last seen), the runner searches for him (docs/16 §3.3): he goes among the men of ours
//! he sees nearby (where a leader is, his men are; going among them, he sees him or the way he
//! went), then on the way the addressee was last seen going, else onward in the direction he
//! was sent; after SEARCH_S without finding him he goes back to his own leader and reports that
//! he could not deliver (`Report::Unable`), and searches again after a while. Under fire he
//! goes by rushes from cover to cover, and crawls when pinned (FM 7-10, 1944, and H.Dv. 130/2a:
//! the runner is to get the message through, by bounds and using cover; he looks for the
//! addressee at his last known place and asks those about; grade C for the practice, D for the
//! times and distances).
use rb_core::c2::{Addressee, Channel, Content, Report};
use rb_core::control::{Act, Observation};
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::{MsgId, PersonId, Time, V2};

use crate::individual::{Individual, Sit};
use crate::util::*;

/// The addressee is seen (his mark this fresh), s: go straight to him.
const SEEN_S: f64 = 5.0;
/// At the believed place within this, he is not there: search, m.
const THERE_M: f64 = 6.0;
/// Men of ours within this of the runner are looked among, m; a group is visited when he is
/// within VISIT_M of it.
const LOOK_AMONG_M: f64 = 250.0;
const VISIT_M: f64 = 12.0;
/// A leg of the search along the addressee's way or onward, m.
const SEARCH_LEG_M: f64 = 50.0;
/// Searching this long without finding him, he goes back and reports, s; and searches again
/// this long after reporting, s.
const SEARCH_S: f64 = 240.0;
const AGAIN_S: f64 = 60.0;
/// Under fire: a rush of this length toward the next cover, m, and down between rushes, s.
const BOUND_M: f64 = 20.0;
const DOWN_S: f64 = 3.0;

#[derive(Clone, Debug)]
struct Search {
    to: PersonId,
    /// Where he set out from.
    from: V2,
    /// Searching since (not found at the believed place), and the groups looked among.
    searching: Option<Time>,
    visited: Vec<V2>,
    /// The current search leg's end.
    leg: Option<V2>,
    /// Going back to report (since), reported (when).
    back: bool,
    reported: Option<Time>,
}

pub struct MessengerDuty {
    /// Lying down between rushes until this time, s.
    rest_until: Time,
    /// The bound in progress under fire.
    bound: Option<V2>,
    search: Option<Search>,
}

impl Default for MessengerDuty {
    fn default() -> Self { Self::new() }
}

impl MessengerDuty {
    pub fn new() -> MessengerDuty { MessengerDuty { rest_until: -1e9, bound: None, search: None } }

    pub(crate) fn step(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        if !me.carrying_message {
            self.search = None;
            ind.tasking(obs, sit, plan);
            return;
        }
        let Some(to) = me.carry_to else {
            plan.stay(80, "runner: addressee unknown, waiting");
            plan.set_posture(80, Posture::Prone);
            return;
        };
        if self.search.as_ref().is_none_or(|s| s.to != to) {
            self.search = Some(Search { to, from: me.pos, searching: None, visited: Vec::new(), leg: None, back: false, reported: None });
        }
        let mark = obs.belief.friend(to).map(|f| (f.pos, f.at));
        let seen = sit.saw_friends.iter().find(|f| f.0 == to).map(|f| f.1).or(mark.filter(|m| t - m.1 <= SEEN_S).map(|m| m.0));
        let Some(s) = self.search.as_mut() else { return };
        // seen: straight to him (and the search is over)
        if let Some(p) = seen {
            s.searching = None;
            s.back = false;
            s.leg = None;
            self.go(obs, sit, plan, p, "runner: carrying the message to the addressee");
            return;
        }
        let believed = mark.map(|m| m.0).or(sit.leader);
        let Some(believed) = believed else {
            plan.stay(80, "runner: addressee's whereabouts unknown, waiting");
            plan.set_posture(80, Posture::Prone);
            return;
        };
        if s.searching.is_none() && me.pos.dist(believed) > THERE_M {
            self.go(obs, sit, plan, believed, "runner: carrying the message to where the addressee was");
            return;
        }
        let since = *s.searching.get_or_insert(t);
        // not found in time: back to his own leader to report it, then out again later
        if s.reported.is_some_and(|r| t - r >= AGAIN_S) {
            s.reported = None;
            s.back = false;
            s.searching = Some(t);
            s.visited.clear();
            s.leg = None;
        }
        if !s.back && s.reported.is_none() && t - since >= SEARCH_S {
            s.back = true;
        }
        if s.back {
            let Some(lp) = sit.leader else {
                s.back = false;
                s.reported = Some(t);
                return;
            };
            if me.pos.dist(lp) > 8.0 {
                self.go(obs, sit, plan, lp, "runner: addressee not found, going back to report");
                return;
            }
            if let (Some(l), true) = (obs.billet.unit_leader, can_say(obs)) {
                if plan.say(Act::Say { channel: Channel::Voice { shout: false }, to: Addressee::Person(l), content: Content::Report(Report::Unable(MsgId(0))) }) {
                    s.back = false;
                    s.reported = Some(t);
                    plan.note(80, "runner: reporting the message could not be delivered");
                }
            }
            plan.stay(80, "runner: back with the message undelivered");
            plan.set_posture(80, if sit.fire_recent { Posture::Prone } else { Posture::Kneeling });
            return;
        }
        if s.reported.is_some() {
            plan.stay(80, "runner: back with the message undelivered");
            plan.set_posture(80, if sit.fire_recent { Posture::Prone } else { Posture::Kneeling });
            return;
        }
        // the current leg, if not yet at its end
        if let Some(l) = s.leg.filter(|l| me.pos.dist(*l) > VISIT_M) {
            self.go(obs, sit, plan, l, "runner: searching for the addressee");
            return;
        }
        if let Some(l) = s.leg.take() {
            s.visited.push(l);
        }
        // among the men of ours nearby not yet looked among (not of my own unit)
        let mine = &obs.billet.unit_members;
        let group = obs
            .belief
            .friends
            .iter()
            .filter(|f| f.who != me.id && !mine.contains(&f.who) && t - f.at <= 60.0 && f.pos.dist(me.pos) <= LOOK_AMONG_M)
            .filter(|f| !s.visited.iter().any(|v| v.dist(f.pos) <= 2.0 * VISIT_M))
            .min_by(|a, b| a.pos.dist(believed).total_cmp(&b.pos.dist(believed)).then(a.who.0.cmp(&b.who.0)))
            .map(|f| f.pos);
        let leg = group.unwrap_or_else(|| {
            // on the way he was last seen going, else onward from where the runner set out
            let way = ind.gone_heading(to).unwrap_or_else(|| (believed - s.from).norm());
            let n = s.visited.len() as f64;
            obs.map.clamp(believed + way * (SEARCH_LEG_M * (n + 1.0)))
        });
        s.leg = Some(leg);
        self.go(obs, sit, plan, leg, "runner: searching for the addressee");
    }

    /// Go to `dest`: at the quick time, by rushes from cover to cover under fire, crawling when
    /// pinned. He holds his fire.
    fn go(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, dest: V2, why: &'static str) {
        let me = obs.me;
        let t = obs.t;
        plan.hold_fire = true;
        if me.pos.dist(dest) <= 1.5 {
            plan.stay(80, "runner: at the addressee, delivering");
            return;
        }
        match me.nerve {
            NerveState::Pinned | NerveState::Shaken | NerveState::FallingBack => {
                self.bound = None;
                plan.go(dest, Pace::Crawl, 95, "runner: crawling on with the message");
            }
            _ if sit.under_fire || sit.fire_recent && sit.last_fire_age < 10.0 => {
                if t < self.rest_until {
                    plan.stay(80, "runner: down between rushes");
                    plan.set_posture(80, Posture::Prone);
                    return;
                }
                // the next bound: toward the destination, ending in cover if there is any
                let bound = *self.bound.get_or_insert_with(|| {
                    let d = me.pos.dist(dest);
                    let step = (dest - me.pos).norm() * BOUND_M.min(d);
                    let end = me.pos + step;
                    match sit.threat {
                        Some(th) if d > BOUND_M => obs.map.cover_near(end, th, 0.5 * BOUND_M).unwrap_or(end),
                        _ => end,
                    }
                });
                if me.pos.dist(bound) <= 1.5 || me.rush_s >= 5.0 {
                    self.bound = None;
                    self.rest_until = t + DOWN_S;
                    plan.stay(80, "runner: down between rushes");
                    plan.set_posture(80, Posture::Prone);
                } else {
                    plan.go(bound, Pace::Rush, 80, "runner: rushing from cover to cover");
                }
            }
            _ => {
                self.bound = None;
                plan.go(dest, Pace::Quick, 80, why);
            }
        }
    }
}

/// A messenger's report that he could not deliver: what he carried is to go again (by another
/// runner, by voice or on foot).
pub(crate) fn undelivered(r: &Report) -> bool { matches!(r, Report::Unable(MsgId(0))) }
