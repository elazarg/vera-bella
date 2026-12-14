//! Ammunition in the firing line (docs/53 §2; docs/42 §25): rounds taken from casualties and
//! levelled between comrades, carriers bringing rounds forward from a reserve, the call for
//! ammunition, and fire held back as the rounds run low. Read from `[doctrine.<id>.supply]`;
//! with no table nothing here runs and a man fires until his own rounds are gone, as before.
//!
//! A man's rounds are already a count per man and weapon (rb-core `WeaponState { loaded, spare }`),
//! spent per shot by the kernel; this layer only moves them between men (`Act::TakeRounds`, rb-sim
//! kernel `supply`) and decides how he spends them.
use crate::individual::Sit;
use crate::util::Plan;
use rb_core::c2::{Addressee, Channel, Content, Report};
use rb_core::control::{Act, AimPoint, Observation};
use rb_core::data::WeaponClass;
use rb_core::org::{Billet, Echelon};
use rb_core::person::{Busy, NerveState, Pace};
use rb_core::{PersonId, Time, V2};
use rb_data::{read, Error, Result, Table};

/// The supply rules of an army (`[doctrine.<id>.supply]`). Every number may be left out (the
/// defaults below, with their grades and sources); `carrier_roles` empty = no carriers.
#[derive(Clone, Debug)]
pub struct SupplyDoctrine {
    /// Time to take rounds from a man within reach (open his pouches or box, take the clips,
    /// stow them), s. docs/42 §25 `redistribute_time_s` 30 (10-60), grade D: none measured.
    pub take_s: f64,
    /// A man goes this far for a casualty's rounds, m (grade D: within his own bit of the line,
    /// a few men's intervals; IDR 1911 ¶550 "whenever practicable").
    pub gather_m: f64,
    /// He looks for rounds when he has this share of his first load or less (grade D).
    pub refill_below: f64,
    /// He levels with a comrade within reach, in a lull, when he has this share of his first load
    /// or less (grade D; the reorganisation's "redistribute ammunition", FM 7-10 1949 ¶48, A for the
    /// rule).
    pub level_below: f64,
    /// Share of his first load at which fire is economised: only at enemies seen,
    /// `economy_interval_k` times the interval (IDR 1911 ¶551: 30 rounds of the belt's 100 held
    /// "to be expended only when ordered by an officer", A for the US 1911 rule; the share D
    /// elsewhere). A share, not a count: the sources speak of a rifleman's pouches, and a count
    /// read for every weapon put a launcher or a pistol under economy from its first round
    /// (docs/31 §11.4). 0: never.
    pub economy_below: f64,
    pub economy_interval_k: f64,
    /// Share of his first load at which the last are held for the final crisis: fire only at an
    /// enemy within `hold_range_m` (docs/42 §25.4 rule 6; Trepp, OR 27/1 p. 517: "not more than
    /// about 5 rounds per man" of the 60 carried, A for one case; the range, grade D: the
    /// assault's distance). 0: never.
    pub hold_below: f64,
    pub hold_range_m: f64,
    /// He calls for ammunition (`Report::Ammo`, by voice to his unit) at this share of his first
    /// load or less, and again at none (grade D: the economy point). 0: no call.
    pub call_below: f64,
    /// Roles that carry ammunition forward, when the man is of a headquarters above the squads
    /// (FSPB 1914 §33: "troops in action should never have to
    /// go back to fetch ammunition. It is the business of the troops in rear to send it forward",
    /// A). Their own spare rounds are the stock they bring; they start at the reserve.
    pub carrier_roles: Vec<Billet>,
    /// A carrier goes back to the reserve for more (1) or stays in the line once he has delivered
    /// (0: IDR 1911 ¶552, "Men sent forward with ammunition remain with the firing line", A;
    /// FM 7-10 1949 ¶357: hand carry from the company ammunition supply point, A).
    pub carrier_returns: f64,
    /// He goes back when his stock is down to this many rounds (grade D: a bandoleer, 48).
    pub carrier_refill_below: f64,
    /// Rounds he hands each man who called, per visit (grade C: one cloth bandoleer of six
    /// 8-round clips, 48, the US issue of 1942-45, ROTT in docs/42 §25; the man is filled as far
    /// as this goes, the carrier moves on to the next call).
    pub carrier_issue_rounds: f64,
    /// Rounds he carries forward at most (docs/42 §25.4 `carrier_capacity`, man ~1,000, grade D:
    /// "man-load not sourced").
    pub carrier_load_rounds: f64,
    /// He answers calls heard from within this distance, m (grade D: a company's front).
    pub carrier_reach_m: f64,
}

impl Default for SupplyDoctrine {
    fn default() -> Self {
        SupplyDoctrine { take_s: 30.0, gather_m: 15.0, refill_below: 0.5, level_below: 0.25, economy_below: 0.3, economy_interval_k: 2.0,
            hold_below: 0.08, hold_range_m: 50.0, call_below: 0.3, carrier_roles: vec![], carrier_returns: 1.0, carrier_refill_below: 48.0, carrier_issue_rounds: 48.0, carrier_load_rounds: 1000.0, carrier_reach_m: 300.0 }
    }
}

const NUMS: [&str; 14] = ["take_s", "gather_m", "refill_below", "level_below", "economy_below", "economy_interval_k", "hold_below", "hold_range_m", "call_below", "carrier_returns", "carrier_refill_below", "carrier_issue_rounds", "carrier_load_rounds", "carrier_reach_m"];

impl SupplyDoctrine {
    pub fn from_table(t: &'static Table, ctx: &str) -> Result<SupplyDoctrine> {
        let mut known: Vec<&str> = NUMS.to_vec();
        known.push("carrier_roles");
        read::only(t, &known, ctx)?;
        let none = |_: &str| None;
        let mut d = SupplyDoctrine::default();
        let mut num = |k: &str, v: &mut f64| -> Result<()> { if t.get(k).is_some() { *v = read::param(t, k, None, &none, ctx)?.value; } Ok(()) };
        num("take_s", &mut d.take_s)?; num("gather_m", &mut d.gather_m)?; num("refill_below", &mut d.refill_below)?; num("level_below", &mut d.level_below)?;
        num("economy_below", &mut d.economy_below)?; num("economy_interval_k", &mut d.economy_interval_k)?; num("hold_below", &mut d.hold_below)?;
        num("hold_range_m", &mut d.hold_range_m)?; num("call_below", &mut d.call_below)?; num("carrier_returns", &mut d.carrier_returns)?;
        num("carrier_refill_below", &mut d.carrier_refill_below)?; num("carrier_reach_m", &mut d.carrier_reach_m)?;
        num("carrier_issue_rounds", &mut d.carrier_issue_rounds)?; num("carrier_load_rounds", &mut d.carrier_load_rounds)?;
        if t.get("carrier_roles").is_some() {
            for (i, v) in read::array(t, "carrier_roles", ctx)?.iter().enumerate() {
                let s = v.as_str().ok_or_else(|| Error(format!("{ctx}.carrier_roles[{i}]: expected a role name")))?;
                d.carrier_roles.push(Billet::from_name(s).ok_or_else(|| Error(format!("{ctx}.carrier_roles[{i}]: no role {s:?}")))?);
            }
        }
        Ok(d)
    }
}

/// One man's ammunition state and memory (a layer of `Soldier`).
#[derive(Clone, Debug, Default)]
pub struct Supply {
    /// His rounds (loaded + spare) at his first step: the load he went in with.
    pub start: Option<u32>,
    /// Men he tried to take rounds from, and when (not again for `RETRY_S`; a casualty never).
    tried: Vec<(PersonId, Time)>,
    /// The level he last called at (0 none, 1 low, 2 out).
    called: u8,
    /// A carrier: where the reserve is (his first position), the calls he has heard (who, where,
    /// when), the one he is taking rounds to and since when he has stood by him.
    reserve: Option<V2>,
    /// The man holding the reserve: the comrade nearest him at his first step, within
    /// `RESERVE_M` (the stock is a man's spare rounds: a guide, a supply sergeant, a cart's driver).
    reserve_man: Option<Option<PersonId>>,
    calls: Vec<(PersonId, V2, Time)>,
    serving: Option<(PersonId, Option<Time>)>,
    /// Last shot allowed under economy (time).
    last_fire: Time,
    pub why: &'static str,
}

/// Reach for passing rounds, m (rb-sim kernel `supply::TAKE_REACH_M`).
const REACH_M: f64 = 2.5;
/// A refused or emptied donor is tried again only after this, s (grade T).
const RETRY_S: f64 = 120.0;
/// The man holding the reserve stands within this of a carrier at the start, m (grade T).
const RESERVE_M: f64 = 6.0;
/// A carrier's movements rank above a man's tasking and his "down and engage" on the march
/// (45), below the reflexes under fire (60).
const CARRY_PRIO: u8 = 50;
/// A carrier stands by the man he came to at most this long, s (grade T).
const STAND_BY_S: f64 = 40.0;

fn rounds(obs: &Observation) -> u32 { obs.me.loaded + obs.me.spare }

/// The rule is a rifleman's (docs/42 §25: the sources speak of the rounds a man carries in his
/// pouches): small arms carried by the man (rifle, carbine, sub-machine gun, light and medium
/// machine gun, pistol), not a launcher, a grenade or a gun, whose loads of a few rounds are not
/// a rifleman's pouch (docs/31 §11.4: a launcher man called for ammunition at his first step).
pub fn small_arm(c: WeaponClass) -> bool { !matches!(c, WeaponClass::Grenade | WeaponClass::AntiTank | WeaponClass::Cannon) }

impl Supply {
    fn tried_recently(&self, who: PersonId, t: Time) -> bool { self.tried.iter().any(|x| x.0 == who && t - x.1 < RETRY_S) }
    fn mark(&mut self, who: PersonId, t: Time) {
        match self.tried.iter_mut().find(|x| x.0 == who) { Some(x) => x.1 = t, None => self.tried.push((who, t)) }
    }

    /// The layer's step, after the drills and before the reflexes: carriers' work, the call, and
    /// taking rounds. Returns an `Act::TakeRounds` to append after the step's other acts (it makes
    /// him busy), with `plan.hold_fire` set so that no shot competes with it. `reorganising`: his
    /// leader has given the word to redistribute ammunition (rb-doctrine `individual`
    /// `REDISTRIBUTE_WORD`): he levels with a comrade at any count while it stands.
    pub(crate) fn step(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, d: &SupplyDoctrine, reorganising: bool) -> Option<Act> {
        let me = obs.me;
        let t = obs.t;
        self.why = "";
        let carrier = d.carrier_roles.contains(&obs.billet.role) && !matches!(obs.billet.echelon, Echelon::Squad | Echelon::Team);
        let class = me.weapon?;
        if !small_arm(class) && !carrier { return None }
        let have = rounds(obs);
        let start = *self.start.get_or_insert(have);
        // refusals of last step: that donor had nothing for me
        for (a, _) in &me.refused {
            if let Act::TakeRounds { from, .. } = a { self.mark(*from, t); }
        }
        if !me.capacities.can_walk() || matches!(me.nerve, NerveState::Broken | NerveState::FallingBack) || me.wounded && me.capacities.weapon_handling() < 0.3 { return None }
        // a carrier: of a carrier role and of a headquarters above the squads (the men "sent
        // forward with ammunition" come from the rear, IDR 1911 ¶552; a squad's own ammunition
        // bearer serves his gun as before)
        if carrier {
            if let Some(a) = self.carry_forward(obs, sit, plan, d) { return Some(a) }
        }
        // the call for ammunition: once when low, again when out
        if d.call_below > 0.0 && !carrier {
            let level = if have == 0 { 2 } else if (have as f64) <= d.call_below * start as f64 { 1 } else { 0 };
            if level > self.called && crate::util::can_say(obs) {
                let call = Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Report(Report::Ammo { fraction: have as f64 / start.max(1) as f64 }) };
                if plan.say(call) { self.called = level; plan.note(30, "calls for ammunition"); }
            }
            if level < self.called { self.called = level; }
        }
        let level_below = if reorganising { 1.0 } else { d.level_below };
        if start == 0 || (have as f64) > d.refill_below.max(level_below) * start as f64 || have >= start { return None }
        let want = start.saturating_sub(have).max(1);
        // a man within reach first: a casualty, a carrier or a comrade (the kernel gives what he can)
        let reach = REACH_M;
        let near = |p: V2| p.dist(me.pos) <= reach - 0.3;
        let down: Vec<(PersonId, V2)> = sit.friends_down.iter().copied().filter(|(w, _)| *w != me.id && !self.tried_recently(*w, t)).collect();
        let lull = !sit.fire_recent;
        let able: Vec<(PersonId, V2)> = sit.saw_friends.iter().copied().filter(|(w, p)| *w != me.id && near(*p) && !self.tried_recently(*w, t) && !down.iter().any(|x| x.0 == *w)).collect();
        if !sit.heavy {
            if let Some(&(w, _)) = down.iter().filter(|x| near(x.1)).min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)).then(a.0.cmp(&b.0))) {
                return Some(self.take(w, want, t, plan, d, "takes a casualty's rounds"));
            }
            // a comrade within reach, to level, in a lull (carriers hand theirs over: `carry_forward`)
            let level = (have as f64) <= level_below * start as f64 && (lull || reorganising) && have < start;
            if let Some(&(w, _)) = able.iter().filter(|_| level).min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)).then(a.0.cmp(&b.0))) {
                return Some(self.take(w, want, t, plan, d, "takes rounds from a comrade"));
            }
        }
        // go to a casualty's rounds within `gather_m`, when the fire allows (a crawl if it is about)
        if !sit.under_fire && (have as f64) <= d.refill_below * start as f64 {
            if let Some(&(_, p)) = down.iter().filter(|x| x.1.dist(me.pos) <= d.gather_m).min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)).then(a.0.cmp(&b.0))) {
                let pace = if sit.fire_recent { Pace::Crawl } else { Pace::Walk };
                plan.go(p, pace, 50, "goes for a casualty's rounds");
                self.why = "goes for a casualty's rounds";
            }
        }
        None
    }

    fn take(&mut self, from: PersonId, n: u32, t: Time, plan: &mut Plan, d: &SupplyDoctrine, why: &'static str) -> Act {
        self.mark(from, t);
        plan.hold_fire = true;
        plan.stay(55, why);
        self.why = why;
        Act::TakeRounds { from, n, s: d.take_s }
    }

    /// A carrier: from the reserve (his first position) to the men who call, and back for more.
    fn carry_forward(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, d: &SupplyDoctrine) -> Option<Act> {
        let me = obs.me;
        let t = obs.t;
        let first = *self.reserve.get_or_insert(me.pos);
        let holder = *self.reserve_man.get_or_insert_with(|| sit.saw_friends.iter().filter(|(w, p)| *w != me.id && p.dist(me.pos) <= RESERVE_M)
            .min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)).then(a.0.cmp(&b.0))).map(|x| x.0));
        // the reserve is where its holder is (he may move), else where the carrier started
        let reserve = holder.and_then(|h| sit.friend_pos(obs, h)).unwrap_or(first);
        for r in obs.inbox {
            if let Content::Report(Report::Ammo { .. }) = r.understood {
                let s = r.msg.sender;
                if r.msg.sender_side != me.side || s == me.id { continue }
                let Some(at) = sit.friend_pos(obs, s) else { continue };
                if at.dist(me.pos) > d.carrier_reach_m { continue }
                match self.calls.iter_mut().find(|c| c.0 == s) { Some(c) => { c.1 = at; c.2 = t; } None => self.calls.push((s, at, t)) }
            }
        }
        let stock = me.spare;
        // a man carrying rounds forward, or going back for more, does not stop to fight; one who
        // stays in the line once he has delivered (IDR 1911 ¶552) fights as any man
        if !((stock as f64) < d.carrier_refill_below && d.carrier_returns < 0.5) { plan.hold_fire = true; }
        // back to the reserve for more
        if (stock as f64) < d.carrier_refill_below {
            if d.carrier_returns < 0.5 { return None }
            if reserve.dist(me.pos) > REACH_M - 0.5 {
                plan.go(reserve, if sit.fire_recent { Pace::Crawl } else { Pace::Quick }, CARRY_PRIO, "carrier: back to the reserve");
                self.why = "carrier: back to the reserve";
                return None;
            }
            let near: Option<PersonId> = match holder {
                Some(h) => sit.friend_pos(obs, h).filter(|p| p.dist(me.pos) <= REACH_M - 0.3 && !self.tried_recently(h, t)).map(|_| h),
                None => sit.saw_friends.iter().filter(|(w, p)| *w != me.id && p.dist(me.pos) <= REACH_M - 0.3 && !self.tried_recently(*w, t)).min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)).then(a.0.cmp(&b.0))).map(|x| x.0),
            };
            plan.stay(CARRY_PRIO, "carrier: at the reserve");
            let n = (d.carrier_load_rounds as u32).saturating_sub(stock).max(1);
            if let Some(w) = near { return Some(self.take(w, n, t, plan, d, "carrier: fills up at the reserve")) }
            return None;
        }
        // the man he is serving: go to him, stand by him while he takes, then the next call
        if let Some((w, since)) = self.serving {
            let pos = sit.friend_pos(obs, w);
            let done = since.is_some_and(|s| t - s > STAND_BY_S) || pos.is_none();
            if done { self.serving = None; self.calls.retain(|c| c.0 != w); } else {
                let p = pos.expect("pos");
                if p.dist(me.pos) <= REACH_M - 0.5 {
                    plan.stay(CARRY_PRIO, "carrier: hands over rounds");
                    self.why = "carrier: hands over rounds";
                    if since.is_none() && me.busy == Busy::Free {
                        // hand over one issue; then the next call
                        self.serving = Some((w, Some(t)));
                        self.calls.retain(|c| c.0 != w);
                        plan.hold_fire = true;
                        return Some(Act::GiveRounds { to: w, n: d.carrier_issue_rounds.max(1.0) as u32, s: d.take_s });
                    }
                } else {
                    plan.go(p, if sit.fire_recent { Pace::Crawl } else { Pace::Quick }, CARRY_PRIO, "carrier: brings rounds forward");
                    self.why = "carrier: brings rounds forward";
                }
                return None;
            }
        }
        self.calls.retain(|c| t - c.2 < 600.0);
        if let Some(&(w, _, _)) = self.calls.iter().min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0))) {
            self.serving = Some((w, None));
        }
        None
    }

    /// After the weapon layer: fire economy as the rounds run low (see `SupplyDoctrine`).
    pub(crate) fn fire_control(&mut self, obs: &Observation, plan: &mut Plan, interval_s: f64, d: &SupplyDoctrine) {
        if !obs.me.weapon.is_some_and(small_arm) { return }
        let have = rounds(obs) as f64;
        let t = obs.t;
        let Some(start) = self.start.map(|s| s as f64).filter(|s| *s > 0.0) else { return };
        let econ = d.economy_below > 0.0 && have <= d.economy_below * start;
        let hold = d.hold_below > 0.0 && have <= d.hold_below * start;
        if !econ && !hold { return }
        let me = obs.me;
        let range = |a: &AimPoint| match a {
            // a sure target: one he sees now (FM 7-10 1949 ¶48, IDR 1911 ¶551: fire held for
            // what can be hit), not a mark, a sound or an area
            AimPoint::Contact(k) => obs.belief.contact(*k).filter(|c| c.visible && !c.down).map(|c| c.pos.dist(me.pos)),
            AimPoint::Area(_) => None,
        };
        let before = plan.weapon.len();
        plan.weapon.retain(|a| match a {
            Act::Fire { at, .. } => match range(at) {
                None => false,
                Some(r) => !hold || r <= d.hold_range_m,
            },
            _ => true,
        });
        let fired = plan.weapon.iter().any(|a| matches!(a, Act::Fire { .. }));
        if fired && !hold && t - self.last_fire < d.economy_interval_k * interval_s {
            plan.weapon.retain(|a| !matches!(a, Act::Fire { .. }));
        }
        if plan.weapon.iter().any(|a| matches!(a, Act::Fire { .. })) { self.last_fire = t; }
        if plan.weapon.len() < before { plan.note(20, if hold { "holds his last rounds" } else { "fire economy: aimed shots only" }); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(s: &str) -> &'static Table { Box::leak(Box::new(rb_data::toml::parse(s).expect("toml"))) }

    #[test]
    fn reads_the_keys_and_keeps_the_defaults() {
        let t = table(r#"
            hold_below = { value = 0.08, unit = "fraction", grade = "A", source = "test" }
            carrier_roles = ["AmmoBearer"]
        "#);
        let d = SupplyDoctrine::from_table(t, "t").unwrap();
        assert_eq!(d.carrier_roles, vec![Billet::AmmoBearer]);
        assert_eq!(d.hold_below, 0.08);
        assert_eq!(d.take_s, SupplyDoctrine::default().take_s);
    }

    #[test]
    fn refuses_unknown_keys_and_roles() {
        assert!(SupplyDoctrine::from_table(table("nonsense = 1"), "t").is_err());
        assert!(SupplyDoctrine::from_table(table(r#"carrier_roles = ["Nobody"]"#), "t").is_err());
    }
}
