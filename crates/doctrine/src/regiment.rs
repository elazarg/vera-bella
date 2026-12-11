//! The regimental commander's rules (docs/25 §3), over the close-order drill: a man of a formed
//! body calls out when his cartridges run low, his officer reports the state of his men's
//! cartridges up the chain, and the regiment's commander decides from what he has been told and
//! what he sees:
//!
//! - a defending colonel charges with the bayonet when he believes his regiment has
//!   `charge_ammo` of its cartridges or fewer left and the enemy within `charge_m` wavers (goes
//!   back, or a `waver_frac` share of the men he has seen in front are down): Chamberlain at
//!   Little Round Top. He gives the word to form ("fix bayonets"), then the charge;
//! - an attacking colonel renews the assault when his line has stood `renew_s` since his last
//!   push, the enemy still holds in front and he has seen fewer than `give_up` of his men fall:
//!   the word to form, then forward (Oates's repeated assaults).
//!
//! Everything here is the men's and officers' belief (P3): a man knows his own cartridges, an
//! officer what his men and his subordinates have called out to him (lost or garbled in the noise
//! as any voice), a colonel what he sees of the enemy. The drill itself (`close_order::Formed`)
//! is unchanged: this controller wraps it and adds its words and reports when the man is free to
//! speak. Selected for every man of an army whose doctrine has a `regiment` table beside its
//! `close_order` table (`controller_for`); nothing here runs in the other packs.
use crate::close_order::Formed;
use crate::DoctrineParams;
use rb_core::c2::{Addressee, Channel, Content, Report, Task};
use rb_core::control::{Act, Controller, Observation};
use rb_core::org::Billet;
use rb_core::person::NerveState;
use rb_core::belief::FriendStatus;
use rb_core::{PersonId, Time, UnitId, V2};
use std::sync::Arc;

/// The rules (`[doctrine.<id>.regiment]`; every field a pack Param, values here).
#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    /// A man calls for cartridges when he has this many or fewer, and again when he has none.
    pub call_rounds: f64,
    /// An officer repeats his report on his men's cartridges this often while they are short, s.
    pub report_s: f64,
    /// The defending colonel's charge: believed share of cartridges left, range of the enemy, m,
    /// and the share of the enemy seen down at which he wavers.
    pub charge_ammo: f64,
    pub charge_m: f64,
    pub waver_frac: f64,
    /// From the word to form to the next word (charge, forward), s.
    pub form_s: f64,
    /// The attacking colonel renews the assault after his line has stood this long since the last
    /// push, s, unless he has seen `give_up` of his men fall.
    pub renew_s: f64,
    pub give_up: f64,
}

impl Rules {
    pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<Rules> {
        use rb_data::read;
        read::only(t, &["call_rounds", "report_s", "charge_ammo", "charge_m", "waver_frac", "form_s", "renew_s", "give_up"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        Ok(Rules { call_rounds: f("call_rounds")?, report_s: f("report_s")?, charge_ammo: f("charge_ammo")?, charge_m: f("charge_m")?, waver_frac: f("waver_frac")?,
            form_s: f("form_s")?, renew_s: f("renew_s")?, give_up: f("give_up")? })
    }
}

/// The colonel sees the enemy this far, m (contacts beyond are not his regiment's fight).
const SEE_M: f64 = 250.0;
/// ... seen within this long, s.
const SEEN_S: f64 = 15.0;
/// His judgement that the enemy goes back: over this window, s, the nearest closes at less
/// than `-BACK_M_S`.
const BACK_WINDOW_S: f64 = 8.0;
const BACK_M_S: f64 = 0.2;
/// An attacking colonel's line stands when the centre of the friends he sees within `SEE_M`
/// moved less than `STAND_M` over `STAND_S`.
const STAND_S: f64 = 30.0;
const STAND_M: f64 = 5.0;
/// ... and the enemy holds when one was seen within `SEE_M` this recently, s.
const HOLDS_S: f64 = 60.0;

/// A man of a formed body under the regimental rules.
pub struct Regimental {
    inner: Formed,
    doc: Arc<DoctrineParams>,
    role: Billet,
    /// His cartridges at his first step, and the level he has called (0 none, 1 low, 2 out).
    start_rounds: Option<u32>,
    called: u8,
    /// An officer's belief: the share left as each of his men called it, and as each
    /// subordinate unit's officer reported it.
    men: Vec<(PersonId, f64)>,
    subs: Vec<(UnitId, f64)>,
    /// His last report up: when, and the share reported.
    reported: (Time, f64),
    /// The colonel's words to give: (from, unit, code), in order.
    words: Vec<(Time, UnitId, u8)>,
    charged: bool,
    gave_up: bool,
    last_push: Time,
    /// Range of the nearest enemy over the last seconds; centre of his men over the last half
    /// minute; when he last saw an enemy within `SEE_M`.
    seen: Vec<(Time, f64)>,
    centre: Vec<(Time, V2)>,
    enemy_at: Time,
    reason: &'static str,
}

impl Regimental {
    pub fn new(role: Billet, doc: Arc<DoctrineParams>) -> Regimental {
        Regimental { inner: Formed::new(role, doc.clone()), doc, role, start_rounds: None, called: 0, men: vec![], subs: vec![], reported: (-1e9, 1.0),
            words: vec![], charged: false, gave_up: false, last_push: 0.0, seen: vec![], centre: vec![], enemy_at: -1e9, reason: "" }
    }

    fn rules(&self) -> &Rules { self.doc.regiment.as_ref().expect("regiment rules") }

    fn shout(to: Addressee, content: Content) -> Act { Act::Say { channel: Channel::Voice { shout: true }, to, content } }

    /// Reports of cartridges heard from his men and from the officers under him.
    fn listen(&mut self, obs: &Observation) {
        for r in obs.inbox {
            let Content::Report(Report::Ammo { fraction }) = r.understood else { continue };
            let s = r.msg.sender;
            if r.msg.sender_side != obs.me.side || s == obs.me.id { continue }
            if obs.billet.member_roles.iter().any(|x| x.0 == s) {
                match self.men.iter_mut().find(|x| x.0 == s) { Some(x) => x.1 = fraction, None => self.men.push((s, fraction)) }
            } else if let Some((u, _)) = obs.billet.subordinates.iter().find(|x| x.1 == Some(s)) {
                let u = *u;
                match self.subs.iter_mut().find(|x| x.0 == u) { Some(x) => x.1 = fraction, None => self.subs.push((u, fraction)) }
            }
        }
    }

    /// The share of cartridges he believes his command has left: a captain from his men's calls
    /// (men he believes down left out; a man not heard from has his cartridges), an officer
    /// over units from their officers' reports (a unit not heard from has its cartridges).
    fn believed(&self, obs: &Observation) -> f64 {
        let riflemen: Vec<PersonId> = obs.billet.member_roles.iter().filter(|x| x.1 == Billet::Rifleman).map(|x| x.0).collect();
        if !riflemen.is_empty() {
            let up: Vec<f64> = riflemen.iter()
                .filter(|w| !obs.belief.friends.iter().any(|f| f.who == **w && matches!(f.status, FriendStatus::Down | FriendStatus::Wounded)))
                .map(|w| self.men.iter().find(|x| x.0 == *w).map_or(1.0, |x| x.1)).collect();
            return if up.is_empty() { 0.0 } else { up.iter().sum::<f64>() / up.len() as f64 }
        }
        if obs.billet.subordinates.is_empty() { return 1.0 }
        obs.billet.subordinates.iter().map(|(u, _)| self.subs.iter().find(|x| x.0 == *u).map_or(1.0, |x| x.1)).sum::<f64>() / obs.billet.subordinates.len() as f64
    }

    /// A man of the ranks: calls out when his cartridges run low, and when they are gone.
    fn call(&mut self, obs: &Observation) -> Option<Act> {
        if self.role != Billet::Rifleman { return None }
        let have = obs.me.loaded + obs.me.spare;
        let start = *self.start_rounds.get_or_insert(have.max(1));
        let level = if have == 0 { 2 } else if (have as f64) <= self.rules().call_rounds { 1 } else { 0 };
        if level <= self.called { return None }
        self.called = level;
        self.reason = if level == 2 { "calls: no cartridges" } else { "calls for cartridges" };
        Some(Self::shout(Addressee::Unit(obs.billet.unit), Content::Report(Report::Ammo { fraction: have as f64 / start as f64 })))
    }

    /// An officer under a superior: reports his command's cartridges when they are short, again
    /// when the share falls by a tenth or every `report_s`.
    fn report(&mut self, obs: &Observation) -> Option<Act> {
        let sup = obs.billet.superior?;
        if sup == obs.me.id { return None }
        let est = self.believed(obs);
        if est > 0.9 { return None }
        let (at, last) = self.reported;
        if last - est < 0.1 && obs.t - at < self.rules().report_s { return None }
        self.reported = (obs.t, est);
        self.reason = "reports his men's cartridges";
        Some(Self::shout(Addressee::Person(sup), Content::Report(Report::Ammo { fraction: est })))
    }

    /// The regiment's commander (a leader with units under him and no superior): the charge,
    /// or the renewed assault.
    fn command(&mut self, obs: &Observation) {
        let Some(co) = self.doc.close_order.as_ref() else { return };
        let (form, charge, forward) = (co.words.form, co.words.charge, co.words.forward);
        let r = self.rules().clone();
        let me = obs.me;
        let t = obs.t;
        // The enemy in front of him: nearest, whether he goes back, and his men seen down.
        let side = me.side;
        let mut near = f64::INFINITY;
        let (mut up, mut down) = (0usize, 0usize);
        for c in &obs.belief.contacts {
            if !c.side.is_some_and(|s| s != side) || !c.pos.dist_le(me.pos, SEE_M) { continue }
            if c.down { down += 1; continue }
            if t - c.last_seen > SEEN_S { continue }
            up += 1;
            near = near.min(c.pos.dist(me.pos));
        }
        if near.is_finite() { self.enemy_at = t; self.seen.push((t, near)); }
        self.seen.retain(|x| t - x.0 <= BACK_WINDOW_S);
        let goes_back = match (self.seen.first(), self.seen.last()) {
            (Some(a), Some(b)) if b.0 - a.0 > 0.5 * BACK_WINDOW_S => (b.1 - a.1) / (b.0 - a.0) > BACK_M_S,
            _ => false,
        };
        let wavers = goes_back || (up + down > 0 && down as f64 >= r.waver_frac * (up + down) as f64);
        let task = obs.belief.orders.iter().rev().find(|o| o.to == obs.billet.unit).map(|o| &o.task);
        let units: Vec<UnitId> = obs.billet.subordinates.iter().map(|x| x.0).collect();
        match task {
            Some(Task::Defend { .. }) => {
                if self.charged || r.charge_ammo <= 0.0 { return }
                let ammo = self.believed(obs);
                if ammo <= r.charge_ammo && near <= r.charge_m && wavers {
                    self.charged = true;
                    for u in &units { self.words.push((t, *u, form)); }
                    for u in &units { self.words.push((t + r.form_s, *u, charge)); }
                    self.reason = "regiment: charges (cartridges gone, the enemy wavers)";
                }
            }
            Some(Task::Assault { .. }) => {
                // His men: those he sees within SEE_M, their centre and how many are down.
                let (mut n, mut fallen, mut c) = (0usize, 0usize, V2::ZERO);
                for f in &obs.belief.friends {
                    if !f.pos.dist_le(me.pos, SEE_M) { continue }
                    n += 1;
                    if matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) { fallen += 1; } else { c = c + f.pos; }
                }
                if n > fallen { self.centre.push((t, c * (1.0 / (n - fallen) as f64))); }
                self.centre.retain(|x| t - x.0 <= STAND_S);
                if self.gave_up { return }
                if n > 0 && fallen as f64 >= r.give_up * n as f64 { self.gave_up = true; self.reason = "regiment: gives up the assault"; return }
                let stands = match (self.centre.first(), self.centre.last()) {
                    (Some(a), Some(b)) => b.0 - a.0 >= 0.9 * STAND_S && a.1.dist(b.1) < STAND_M,
                    _ => false,
                };
                let holds = t - self.enemy_at <= HOLDS_S;
                if r.renew_s > 0.0 && t - self.last_push >= r.renew_s && stands && holds && self.words.is_empty() {
                    self.last_push = t;
                    for u in &units { self.words.push((t, *u, form)); }
                    for u in &units { self.words.push((t + r.form_s, *u, forward)); }
                    self.reason = "regiment: renews the assault";
                }
            }
            _ => {}
        }
    }
}

impl Controller for Regimental {
    fn kind(&self) -> &'static str { "close order (regiment)" }
    fn reason(&self) -> &str { if self.reason.is_empty() { self.inner.reason() } else { self.reason } }
    fn formation_state(&self) -> Option<&'static str> { if self.charged { Some("charge") } else { self.inner.formation_state() } }

    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let mut acts = self.inner.step(obs);
        self.reason = "";
        let me = obs.me;
        if me.nerve == NerveState::Broken || me.wounded || !me.capacities.can_walk() { return acts }
        self.listen(obs);
        let top = obs.billet.is_leader && obs.billet.superior.is_none() && !obs.billet.subordinates.is_empty();
        if top { self.command(obs); }
        let free = !me.speaking_until.is_some_and(|u| u > obs.t) && !acts.iter().any(|a| matches!(a, Act::Say { .. } | Act::Interrupt));
        if !free { return acts }
        // The colonel's next word due, to one unit at a time.
        if let Some(k) = self.words.iter().position(|w| w.0 <= obs.t) {
            if k == 0 {
                let (_, u, code) = self.words.remove(0);
                acts.push(Self::shout(Addressee::Unit(u), Content::Code(code)));
                if self.reason.is_empty() { self.reason = "regiment: gives the word"; }
                return acts;
            }
        }
        if let Some(a) = self.call(obs) { acts.push(a); return acts }
        if obs.billet.is_leader { if let Some(a) = self.report(obs) { acts.push(a); } }
        acts
    }
}
