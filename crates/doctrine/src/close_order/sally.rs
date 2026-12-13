//! The sally (docs/41 §15.3, agent N5): a part of a formed body sent out at an enemy that harms
//! it and cannot be closed with, chasing to the end of its pursuit, then called back to its place.
//! "The polemarch ordered the first ten year-classes to drive off their assailants" (Xenophon,
//! Hell. 4.5.14); "but when they pursued, they caught no one, since they were hoplites pursuing
//! peltasts at the distance of a javelin's cast" (4.5.15); again and again (4.5.16). Nothing here
//! runs without a `[close_order.sally]` table in the body's drill.
//!
//! The word: the leader of a company (its acting leader) gives `word` when men of his company
//! he believes up have gone down or been wounded since he last looked (missiles taken), an enemy
//! on foot stands within `reach_m` of the body's front centre, none within `SALLY_CLEAR_M` (the
//! enemy stands off: he does not close), the body is in its ranks (not charging, in square or
//! loose), and `again_s` has passed since the last sally came back. He gives `recall` when the
//! chase has had its time (the pursuit's distance at the charge pace, twice: out and the turn).
//! The party: the men of the ranks whose places lie nearest the enemy, the share `share` of the
//! company's rank and file (by the place's projection on the bearing from the frame's centre to
//! the nearest enemy he believes up: the ranks or files on the threatened side). A man of the
//! party runs at the charge pace at the nearest enemy he sees, strikes him if he reaches him, and
//! turns back when he is `pursue_m` from his place, sees no enemy within `reach_m` of himself, or
//! hears the recall; then he goes back to his place at the quick step and falls in. What happens to
//! him on the way is the model's (the javelins of the men he chased).
use super::{Formed, Frame, Mode};
use rb_core::belief::FriendStatus;
use rb_core::control::{Act, Observation};
use rb_core::org::Billet;
use rb_core::person::Busy;
use rb_core::{Time, V2};

/// The nearest enemy is not at the body: none within this distance of its front centre, m (the
/// enemy stands off; within it the fight is a close fight, not a sally's). Grade D.
const SALLY_CLEAR_M: f64 = 10.0;
/// A man of the party turns back at the latest after this long out, s (a chase in armour is short:
/// a minute at the run spends a man's anaerobic store). Grade D.
const SALLY_MAX_S: f64 = 60.0;

/// The sally table of a drill (`[close_order.sally]`).
#[derive(Clone, Debug, PartialEq)]
pub struct Drill {
    /// Codes of the words: out, and back to the ranks.
    pub word: u8,
    pub recall: u8,
    /// An enemy within this distance of the body that harms it is chased, m.
    pub reach_m: f64,
    /// The share of the company's rank and file sent out (those placed nearest the enemy).
    pub share: f64,
    /// The least time from a sally's return to the next, s.
    pub again_s: f64,
}

impl Drill {
    pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<Drill> {
        use rb_data::{read, Error};
        read::only(t, &["word", "recall", "reach_m", "share", "again_s"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let w = |k: &str| -> rb_data::Result<u8> { u8::try_from(read::int(t, k, ctx)?).map_err(|_| Error(format!("{ctx}.{k}: too large"))) };
        let d = Drill { word: w("word")?, recall: w("recall")?, reach_m: f("reach_m")?, share: f("share")?, again_s: f("again_s")? };
        if !(0.0..=1.0).contains(&d.share) { return Err(Error(format!("{ctx}.share: a share 0..1"))) }
        Ok(d)
    }
}

/// A man's sally state.
#[derive(Clone, Debug, Default)]
pub struct State {
    /// The leader: when he gave the word (out), and when the recall.
    word_at: Option<Time>,
    recall_at: Time,
    /// The leader: men of his company he believed down or wounded when he last looked.
    downs: u32,
}

impl Formed {
    pub(super) fn sally_drill(&self) -> Option<&Drill> { self.co().sally.as_ref() }

    /// The leader's words of the sally; true when he gave one this step.
    pub(super) fn sally_command(&mut self, obs: &Observation, fr: &Frame, anchor: V2, acts: &mut Vec<Act>) -> bool {
        let Some(d) = self.sally_drill().cloned() else { return false };
        let co = self.co().clone();
        let t = obs.t;
        if let Some(at) = self.sa.word_at {
            if t - at >= 2.0 * co.pursue_m / co.charge_m_s.max(0.1) {
                self.sa.word_at = None;
                self.sa.recall_at = t;
                acts.push(self.say(d.recall, obs));
                self.reason = "sally: recalls the party";
                return true;
            }
            return false;
        }
        if !matches!(self.mode, Mode::Ranks) || self.charged || self.sq.on.is_some() || fr.speed < 0.0 || t - self.sa.recall_at < d.again_s { return false }
        let members: Vec<rb_core::PersonId> = obs.billet.member_roles.iter().filter(|x| x.1 == Billet::Rifleman).map(|x| x.0).collect();
        let downs = obs.belief.friends.iter().filter(|f| members.contains(&f.who) && matches!(f.status, FriendStatus::Down | FriendStatus::Wounded)).count() as u32;
        let new = downs > self.sa.downs;
        self.sa.downs = downs;
        if !new { return false }
        let side = obs.me.side;
        let enemies = || obs.belief.contacts.iter().filter(move |c| c.side.is_some_and(|s| s != side) && !c.down && !c.mounted && !c.heard_only && t - c.last_seen < 10.0);
        let near = enemies().map(|c| c.pos.dist(anchor)).fold(f64::INFINITY, f64::min);
        if !(near <= d.reach_m) || near < SALLY_CLEAR_M { return false }
        self.sa.word_at = Some(t);
        acts.push(self.say(d.word, obs));
        self.reason = "sally: sends the party out";
        true
    }

    /// A word of the sally heard (its latency run): true when it was one.
    pub(super) fn sally_word(&mut self, w: u8, obs: &Observation, fr: &Frame) -> bool {
        let Some(d) = self.sally_drill().cloned() else { return false };
        if w == d.recall {
            if let Mode::Sally { from_t, .. } = self.mode { self.mode = Mode::Sally { from_t, back: true }; }
            return true;
        }
        if w != d.word { return false }
        if !matches!(self.mode, Mode::Ranks) || self.role != Billet::Rifleman { return true }
        // His place among the company's rank and file, by the bearing to the nearest enemy.
        let co = self.co().clone();
        let fwd = V2::from_angle(fr.facing);
        let anchor = fr.anchor0 + fwd * fr.s;
        let side = obs.me.side;
        let Some(e) = obs.belief.contacts.iter().filter(|c| c.side.is_some_and(|s| s != side) && !c.down && !c.mounted && obs.t - c.last_seen < 10.0)
            .min_by(|a, b| a.pos.dist(anchor).total_cmp(&b.pos.dist(anchor))) else { return true };
        let u = (e.pos - anchor).norm();
        let roles: Vec<Billet> = obs.billet.member_roles.iter().map(|x| x.1).collect();
        let places = co.places(&roles, co.ranks(obs.billet.formation));
        let mut proj: Vec<(f64, rb_core::PersonId)> = obs.billet.member_roles.iter().zip(&places)
            .filter(|(x, _)| x.1 == Billet::Rifleman).map(|(x, p)| (p.rotate(fr.facing).dot(u), x.0)).collect();
        proj.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1 .0.cmp(&b.1 .0)));
        let n = (d.share * proj.len() as f64).round() as usize;
        if proj.iter().take(n).any(|x| x.1 == obs.me.id) { self.mode = Mode::Sally { from_t: obs.t, back: false }; }
        true
    }

    /// A man of the party: out after the enemy, or back to his place `slot`.
    pub(super) fn sally_step(&mut self, obs: &Observation, slot: V2, acts: &mut Vec<Act>) {
        let Mode::Sally { from_t, mut back } = self.mode else { return };
        let Some(d) = self.sally_drill().cloned() else { return };
        let co = self.co().clone();
        let me = obs.me;
        let side = me.side;
        if !back {
            let target = obs.belief.contacts.iter().filter(|c| c.side.is_some_and(|s| s != side) && !c.down && !c.mounted && c.visible && c.pos.dist_le(me.pos, d.reach_m))
                .min_by(|a, b| a.pos.dist(me.pos).total_cmp(&b.pos.dist(me.pos)));
            match target {
                Some(c) if me.pos.dist(slot) < co.pursue_m && obs.t - from_t < SALLY_MAX_S => {
                    if c.pos.dist(me.pos) < me.reach_m && matches!(me.busy, Busy::Free) { self.reason = "sally: strikes"; acts.push(Act::Strike { at: c.key }); return }
                    self.reason = "sally: chases";
                    acts.push(Act::March { to: c.pos, speed: co.charge_m_s });
                    return;
                }
                _ => { back = true; self.mode = Mode::Sally { from_t, back }; }
            }
        }
        if back {
            if me.pos.dist(slot) < 1.0 { self.mode = Mode::Ranks; self.reason = "sally: falls in"; return }
            self.reason = "sally: back to his place";
            acts.push(Act::March { to: slot, speed: co.quick_m_s });
        }
    }
}
