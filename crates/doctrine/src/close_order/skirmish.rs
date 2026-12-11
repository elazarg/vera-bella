//! Skirmish order (docs/07 §11.8, "gap 1"): a light company sent ahead of its battalion in
//! extended order, and the formed companies behind it acting as its supports.
//!
//! - **The screen** (a company whose unit formation is `Formation::Skirmish`, dressed by the
//!   scenario builder `screen_m` ahead of the column in files `interval_m` apart, two men to a
//!   file: the pair). Its frame advances like a formed company's, but each man walks to his own
//!   place in the chain (out of the ranks from the first step: open-order nerve). On contact (an
//!   enemy seen in front within `fire_m`, or rounds near) the captain gives `halt`: each man goes
//!   to the cover nearest his place (a wall, hedge or bank within the doctrine's `cover_m`), goes
//!   down behind it and fires at will from it (the loose-order fire of `Formed::loose`). After
//!   `reform_quiet_s` without contact he gives `forward` (the next bound). When an enemy comes on
//!   within `retire_m`, closing, he gives `close`: the chain falls back `bound_m` at the run, and
//!   again while the enemy keeps coming (falling back by bounds on the supports).
//! - **The supports** (the battalion's other companies and its staff, unit formation
//!   `Formation::Column`, which the builder gives a battalion that has a screen): an officer who
//!   hears fire in front of his company (or has rounds near him) halts it, where it is, behind
//!   the screen; he goes on again after `reform_quiet_s` with no fire heard in front and no round
//!   near. While he holds his company as a support he does not take the charge step.
//! - **Committing the supports** (the battalion's commanding officer, whose staff waits with
//!   the supports): when the fight in front has gone on for `commit_s` without a lull (no quiet
//!   of `reform_quiet_s` in it, the quiet on which the supports would go on: the screen is held
//!   up), while he holds the supports, he gives `commit` (the
//!   drum beating the charge): the supports fall in if they lay down, and go forward as columns
//!   behind the screen and through it, and no longer halt for the fire in front; they take the
//!   charge step at the drill's `charge_pace_m` as any advancing column (Siborne ch. X p. 376:
//!   the skirmishers *and supports* drove the Nassauers from the wood; Foy's and Bachelu's
//!   columns behind their skirmishers later in the day).
//! - **Loose order under a close threat** (a formed company out of its ranks for cover): its
//!   officer gives `form` when an enemy in front comes on within `retire_m`: the men fall in to
//!   receive him in their ranks.
//!
//! Nothing here runs for a battalion without a screen or a doctrine without a `skirmish` table
//! (Maida: no light company in its formed bodies).
use super::{CloseOrder, Formed, Frame, Mode, Volley};
use rb_core::belief::FriendStatus;
use rb_core::c2::Task;
use rb_core::control::{Act, Observation};
use rb_core::org::{Billet, Formation};
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::ports::Percept;
use rb_core::{Time, V2};

/// The skirmish drill of a close-order doctrine (`[doctrine.<id>.close_order.skirmish]`).
#[derive(Clone, Debug, PartialEq)]
pub struct Drill {
    /// The screen's front ahead of its battalion's when dressed, m.
    pub screen_m: f64,
    /// Interval between files (pairs) in the chain, m.
    pub interval_m: f64,
    /// The captain halts the chain when an enemy is seen this close, m.
    pub fire_m: f64,
    /// The chain falls back when an enemy comes on within this range, m (a formed company in
    /// loose order forms again).
    pub retire_m: f64,
    /// One bound back, m.
    pub bound_m: f64,
    /// Word of command to fall back.
    pub close: u8,
    /// The commanding officer commits the supports when the fight in front has lasted this
    /// long without a lull, s; and the word for it.
    pub commit_s: f64,
    pub commit: u8,
    /// The attack sequence (docs/07 §11.9). A committed company's officer judges the position in
    /// front carried when no enemy has been seen or heard in front within `fire_m` for
    /// `clear_s`, and no round has come near; the commanding officer then gives `rally`: the
    /// supports halt and fall in, the screen goes out again `screen_m` ahead of the head of the
    /// columns, and the advance goes on to the next line as before.
    pub clear_s: f64,
    pub rally: u8,
    /// On `commit` a skirmisher standing in the way of the columns (within `flank_m` of the
    /// lateral span of the friends he believes behind him) goes aside, to the nearer flank of it.
    pub flank_m: f64,
}

impl Drill {
    pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<Drill> {
        use rb_data::{read, Error};
        read::only(t, &["screen_m", "interval_m", "fire_m", "retire_m", "bound_m", "close", "commit_s", "commit", "clear_s", "rally", "flank_m"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let d = Drill {
            screen_m: f("screen_m")?, interval_m: f("interval_m")?, fire_m: f("fire_m")?, retire_m: f("retire_m")?, bound_m: f("bound_m")?,
            close: u8::try_from(read::int(t, "close", ctx)?).map_err(|_| Error(format!("{ctx}.close: too large")))?,
            commit_s: f("commit_s")?,
            commit: u8::try_from(read::int(t, "commit", ctx)?).map_err(|_| Error(format!("{ctx}.commit: too large")))?,
            clear_s: f("clear_s")?,
            rally: u8::try_from(read::int(t, "rally", ctx)?).map_err(|_| Error(format!("{ctx}.rally: too large")))?,
            flank_m: f("flank_m")?,
        };
        if d.interval_m <= 0.0 { return Err(Error(format!("{ctx}.interval_m must be positive"))) }
        Ok(d)
    }
}

/// The fewest enemy the commanding officer must have seen fall before he judges the screen's
/// fight won (a handful: one man down is no evidence of a line shaken).
const WON_MIN_DOWN: usize = 5;

/// The rear man of a file stands this far behind his front-rank man and half an interval
/// aside (the pair: one loads while the other fires), m.
const PAIR_BACK_M: f64 = 1.5;

impl CloseOrder {
    /// Places of a light company extended as a chain (same frame as `places`): the riflemen by
    /// files of two from the right, `interval_m` apart; the captain 12 m behind the centre, the
    /// other officers and sergeants spread 8 m behind the chain, the drummers by the captain.
    pub fn skirmish_places(&self, roles: &[Billet]) -> Vec<V2> {
        let d = self.skirmish.as_ref().expect("skirmish drill");
        let n = roles.iter().filter(|r| **r == Billet::Rifleman).count();
        let files = n.div_ceil(2).max(1);
        let half = (files as f64 - 1.0) / 2.0;
        let closers = roles.iter().skip(1).filter(|r| super::is_closer(**r)).count();
        let (mut k, mut c, mut m) = (0usize, 0usize, 0usize);
        roles.iter().enumerate().map(|(i, r)| {
            if i == 0 { return V2::new(-12.0, 0.0) }
            match r {
                Billet::Rifleman => {
                    let (file, rank) = (k / 2, k % 2);
                    k += 1;
                    V2::new(-(rank as f64) * PAIR_BACK_M, -((file as f64 - half) * d.interval_m + rank as f64 * 0.5 * d.interval_m))
                }
                r if super::is_closer(*r) => {
                    let y = if closers <= 1 { 0.0 } else { -half * d.interval_m + 2.0 * half * d.interval_m * c as f64 / (closers - 1) as f64 };
                    c += 1;
                    V2::new(-8.0, y)
                }
                _ => { m += 1; V2::new(-13.0, m as f64 * 1.5) }
            }
        }).collect()
    }
}

/// A man's skirmish and support state.
#[derive(Clone, Copy, Debug)]
pub struct State {
    /// The frame was set up from his place in the chain.
    init: bool,
    /// The goal of his company's advance as briefed (restored by `forward`).
    goal0: Option<Option<f64>>,
    /// Out of the ranks (sent once).
    extended: bool,
    /// Cover spot chosen at this halt.
    spot: Option<V2>,
    /// Officer: last contact of the chain (enemy within fire_m, or rounds near).
    contact_at: Time,
    /// Officer of a support: last fire heard in front of his company, and whether he holds it.
    front_fire_at: Time,
    pub supporting: bool,
    /// Officer of a support: start of the present spell of fire heard in front (no lull of 10 s),
    /// and whether the supports have been committed (they no longer halt for fire in front).
    engaged_since: Time,
    was_engaged: bool,
    pub committed: bool,
    /// The attack sequence (docs/07 §11.9): when the supports were committed, and the last time
    /// an enemy was believed in front within `fire_m` (seen, or heard firing).
    commit_at: Time,
    foe_at: Time,
    /// The commanding officer's last `rally` (one per commitment).
    rally_at: Time,
    /// A skirmisher: his lateral step aside out of the columns' way (on `commit`), m to the left
    /// of his place; and whether the chain is going out again ahead of the columns (`rally`).
    aside: f64,
    lead: bool,
    /// Time of his last skirmish step (NaN before the first).
    last_t: Time,
}

impl Default for State {
    fn default() -> State { State { init: false, goal0: None, extended: false, spot: None, contact_at: -1e9, front_fire_at: -1e9, supporting: false, engaged_since: -1e9, was_engaged: false, committed: false, commit_at: -1e9, foe_at: -1e9, rally_at: -1e9, aside: 0.0, lead: false, last_t: f64::NAN } }
}

impl Formed {
    pub(super) fn drill(&self) -> Option<&Drill> { self.doc.close_order.as_ref().and_then(|c| c.skirmish.as_ref()) }

    /// The goal of the briefed advance (restored by `forward`).
    pub(super) fn goal0(&mut self, fr: &Frame) -> Option<f64> { *self.sk.goal0.get_or_insert(fr.goal) }
    pub(super) fn note_goal0(&mut self, g: Option<f64>) { self.sk.goal0 = Some(g); }

    /// Is this man of a screen (a light company extended in skirmish order)?
    pub(super) fn skirmisher(&self, obs: &Observation) -> bool { obs.billet.formation == Formation::Skirmish && self.drill().is_some() }

    /// Closing speed of the enemy in front over the last few seconds, m/s, if measured.
    fn closing_measured(&self) -> Option<f64> {
        match (self.seen_range.first(), self.seen_range.last()) {
            (Some(a), Some(b)) if b.0 - a.0 > 2.0 => Some((a.1 - b.1) / (b.0 - a.0)),
            _ => None,
        }
    }

    /// A man of the screen, every step (the routed and the wounded are handled before).
    pub(super) fn skirmish_step(&mut self, obs: &Observation, mut acts: Vec<Act>) -> Vec<Act> {
        let co = self.co().clone();
        let d = co.skirmish.clone().expect("skirmish drill");
        let me = obs.me;
        let roles: Vec<Billet> = obs.billet.member_roles.iter().map(|x| x.1).collect();
        let places = co.skirmish_places(&roles);
        let off = obs.billet.member_roles.iter().position(|x| x.0 == me.id).map_or(V2::ZERO, |i| places[i]);
        if !self.sk.init { self.init_frame(obs, off); self.sk.init = true; }
        if !self.sk.extended { acts.push(Act::Ranks(false)); self.sk.extended = true; }
        let Some(mut fr) = self.frame else { return acts };
        let goal0 = self.goal0(&fr);
        // (Formed::step has already set last_t: the screen keeps its own clock.)
        let dt = if self.sk.last_t.is_nan() { 0.0 } else { (obs.t - self.sk.last_t).max(0.0) };
        self.sk.last_t = obs.t;
        if obs.percepts.iter().any(|x| matches!(x, Percept::NearMiss { .. } | Percept::Hit { .. })) { self.last_fire = obs.t; }
        // Words heard whose latency has run.
        let t = obs.t;
        let (due, keep): (Vec<_>, Vec<_>) = self.pending.iter().partition(|x| x.1 <= t);
        self.pending = keep;
        for (w, _) in due {
            if w == d.commit { self.step_aside(obs, &fr, off, &d); continue }
            if w == d.rally {
                // The position carried: back to his place in the chain, which goes out again
                // ahead of the columns (at the quick step, until its captain halts it).
                self.sk.aside = 0.0;
                self.sk.spot = None;
                self.sk.lead = true;
                fr.speed = 0.0;
                fr.goal = Some(fr.s);
                continue;
            }
            if w == co.words.halt { self.sk.lead = false; }
            Self::skirmish_word(w, &co, &d, &mut fr, goal0);
            if w == co.words.forward && self.sk.lead { fr.speed = co.quick_m_s; }
        }
        // The captain's decisions.
        if obs.billet.is_leader && !me.speaking_until.is_some_and(|u| u > obs.t) {
            let anchor = fr.anchor0 + V2::from_angle(fr.facing) * fr.s;
            let near = Self::front(obs, anchor, fr.facing).map(|x| x.1).fold(f64::INFINITY, f64::min);
            self.seen_range.retain(|x| obs.t - x.0 < 6.0);
            if near.is_finite() { self.seen_range.push((obs.t, near)); }
            let contact = near <= d.fire_m || obs.t - self.last_fire < 10.0;
            if contact { self.sk.contact_at = obs.t; }
            // Going out again ahead of the columns after a rally: forward until the chain is
            // `screen_m` ahead of the head of the columns as he believes it, then halt.
            let head = if self.sk.lead { Self::column_head(obs, &fr) } else { None };
            if self.sk.lead && head.is_none() { self.sk.lead = false; }
            let word = if let Some(h) = head.filter(|_| !contact) {
                if fr.speed > 0.0 && fr.s >= h + d.screen_m {
                    self.reason = "skirmishers: halt (out ahead of the columns)";
                    Some(co.words.halt)
                } else if fr.speed == 0.0 && fr.s < h + d.screen_m - 5.0 {
                    self.reason = "skirmishers: forward (out ahead of the columns)";
                    Some(co.words.forward)
                } else { None }
            } else if near < d.retire_m && self.closing_measured().is_some_and(|c| c > 0.3) && fr.speed >= 0.0 {
                self.reason = "skirmishers: close (fall back)";
                Some(d.close)
            } else if contact && fr.speed > 0.0 {
                self.reason = "skirmishers: halt (contact)";
                Some(co.words.halt)
            } else if !contact && fr.speed == 0.0 && goal0.is_some_and(|g| fr.s < g - 1.0) && obs.t - self.sk.contact_at >= co.reform_quiet_s && obs.t - self.last_fire >= co.reform_quiet_s {
                self.reason = "skirmishers: forward (next bound)";
                Some(co.words.forward)
            } else { None };
            if let Some(w) = word {
                acts.push(self.say(w, obs));
                if w == co.words.halt { self.sk.lead = false; }
                Self::skirmish_word(w, &co, &d, &mut fr, goal0);
                if w == co.words.forward && self.sk.lead { fr.speed = co.quick_m_s; }
            }
        }
        // The frame moves at its step, forward or back.
        if fr.speed > 0.0 {
            fr.s += fr.speed * dt;
            if let Some(g) = fr.goal { if fr.s >= g { fr.s = g; fr.speed = 0.0; } }
        } else if fr.speed < 0.0 {
            fr.s += fr.speed * dt;
            if let Some(g) = fr.goal { if fr.s <= g { fr.s = g; fr.speed = 0.0; } }
        }
        self.frame = Some(fr);
        let fwd = V2::from_angle(fr.facing);
        let slot = fr.anchor0 + fwd * fr.s + off.rotate(fr.facing) + fwd.perp() * self.sk.aside;
        if fr.speed != 0.0 {
            // On the move: to his place in the chain, upright.
            self.sk.spot = None;
            self.mode = Mode::Ranks;
            self.presented = None;
            let ahead = slot + fwd * (fr.speed * 1.5);
            if fr.speed < 0.0 {
                acts.push(Act::Move { to: obs.map.clamp(ahead), pace: if obs.t - self.last_fire < 10.0 { Pace::Rush } else { Pace::Quick } });
                if self.reason.is_empty() { self.reason = "skirmisher: falls back"; }
            } else {
                let gap = ahead.dist(me.pos);
                if gap > 0.5 { acts.push(Act::March { to: ahead, speed: if gap > 3.0 { co.quick_m_s.max(fr.speed * 1.25) } else { fr.speed } }); }
                if rb_core::geom::angle_diff(me.facing, fr.facing).abs() > 0.3 { acts.push(Act::Face(fr.facing)); }
                if me.posture != Posture::Standing && me.nerve == NerveState::Steady { acts.push(Act::Posture(Posture::Standing)); }
                if self.reason.is_empty() { self.reason = "skirmisher: advances in the chain"; }
            }
            return acts;
        }
        // Halted: to the cover nearest his place in the chain, and fire at will from it.
        let spot = match self.sk.spot {
            Some(s) => s,
            None => {
                let threat = Self::front(obs, slot, fr.facing).min_by(|a, b| a.1.total_cmp(&b.1)).map_or(slot + fwd * 100.0, |x| x.0.pos);
                let s = obs.map.cover_near(slot, threat, co.cover_m).filter(|c| c.dist(slot) <= co.cover_m).unwrap_or(slot);
                self.sk.spot = Some(s);
                s
            }
        };
        self.mode = Mode::Loose { spot: Some(spot) };
        let r0 = self.reason;
        self.loose(obs, &fr, off, &mut acts);
        if !r0.is_empty() { self.reason = r0; }
        acts
    }

    /// A word of the screen's captain acting on the frame.
    fn skirmish_word(w: u8, co: &CloseOrder, d: &Drill, fr: &mut Frame, goal0: Option<f64>) {
        if w == co.words.halt { fr.speed = 0.0; fr.goal = Some(fr.s); }
        else if w == co.words.forward { fr.speed = co.ordinary_m_s; fr.goal = goal0; }
        else if w == d.close { fr.speed = -co.quick_m_s; fr.goal = Some(fr.s - d.bound_m); }
    }

    /// An officer of a support (a formed company of a battalion with a screen): halt behind the
    /// screen when its fight is heard in front, on again when it has gone quiet. True while he
    /// holds his company (no charge step) or when he has spoken.
    pub(super) fn support(&mut self, obs: &Observation, fr: &Frame, acts: &mut Vec<Act>) -> bool {
        let Some(_) = self.drill() else { return false };
        if obs.billet.formation != Formation::Column || self.charged || self.sk.committed || !matches!(self.mode, Mode::Ranks) { return false }
        let co = self.co().clone();
        self.hear_front(obs, fr);
        let goal0 = self.goal0(fr);
        let engaged = obs.t - self.sk.front_fire_at < 10.0 || obs.t - self.last_fire < 10.0;
        // The support of a defending chain (docs/07 §11.10): when the enemy comes on within
        // `retire_m`, closing (his chain has fallen back on him, and the columns follow it), it
        // falls back a bound with it, and again while he keeps coming: the chain and its supports
        // give ground together instead of awaiting the bayonet.
        if let (Some(d), Some(Task::Defend { .. })) = (self.drill().cloned(), Self::task(obs)) {
            let anchor = fr.anchor0 + rb_core::V2::from_angle(fr.facing) * fr.s;
            let near = Self::front(obs, anchor, fr.facing).map(|x| x.1).fold(f64::INFINITY, f64::min);
            if fr.speed == 0.0 && near < d.retire_m && self.closing_measured().is_some_and(|c| c > 0.3) {
                acts.push(self.say(d.close, obs));
                if let Some(f) = self.frame.as_mut() { f.speed = -co.quick_m_s; f.goal = Some(f.s - d.bound_m); }
                self.reason = "support: falls back with the chain";
                return true;
            }
            return fr.speed < 0.0;
        }
        if !self.sk.supporting {
            if engaged && fr.speed > 0.0 && fr.speed < co.charge_m_s && matches!(Self::task(obs), Some(Task::Assault { .. } | Task::Move { .. })) {
                acts.push(self.say(co.words.halt, obs));
                if let Some(f) = self.frame.as_mut() { f.speed = 0.0; f.goal = Some(f.s); }
                self.sk.supporting = true;
                self.reason = "support: halts behind the screen";
                return true;
            }
            return false;
        }
        // Rounds coming in where he waits (the overs of the fight in front, or fire at him): the
        // support goes down where it stands (loose order without cover: each man lies down).
        if fr.speed == 0.0 && co.cover_m > 0.0 && obs.t - self.last_fire < 10.0 {
            acts.push(self.say(co.words.cover, obs));
            self.go_loose(obs, acts);
            self.reason = "support: down under fire";
            return true;
        }
        let quiet = obs.t - self.sk.front_fire_at >= co.reform_quiet_s && obs.t - self.last_fire >= co.reform_quiet_s;
        if quiet && fr.speed == 0.0 && goal0.is_some_and(|g| fr.s < g - 1.0) && matches!(self.volley, Volley::Idle) {
            acts.push(self.say(co.words.forward, obs));
            if let Some(f) = self.frame.as_mut() { f.speed = co.ordinary_m_s; f.goal = goal0; }
            self.sk.supporting = false;
            self.reason = "support: forward (the screen has gone on)";
        }
        true
    }

    /// Fire heard in front of his company (a shot within 60 degrees of its facing, over 20 m off),
    /// and the spell of it (`engaged_since`): a spell ends only with a lull of `reform_quiet_s`,
    /// the quiet on which he would send his company on (volleys come 20-30 s apart).
    fn hear_front(&mut self, obs: &Observation, fr: &Frame) {
        for p in obs.percepts {
            if let Percept::HeardShot { bearing, range_est_m, .. } = p {
                if *range_est_m > 20.0 && rb_core::geom::angle_diff(*bearing, fr.facing).abs() < 1.05 { self.sk.front_fire_at = obs.t; }
            }
        }
        let engaged = obs.t - self.sk.front_fire_at < self.co().reform_quiet_s;
        if engaged && !self.sk.was_engaged { self.sk.engaged_since = obs.t; }
        self.sk.was_engaged = engaged;
    }

    /// The commanding officer of a battalion with a screen, holding its supports: when the
    /// screen's fight has gone on for `commit_s` without a lull he commits them (`commit`). True
    /// when he gave the word.
    pub(super) fn commit(&mut self, obs: &Observation, fr: &Frame, acts: &mut Vec<Act>) -> bool {
        let Some(d) = self.drill().cloned() else { return false };
        if obs.billet.formation != Formation::Column || self.charged || self.sk.committed || !Self::commands_battalion(obs) { return false }
        self.hear_front(obs, fr);
        if !self.sk.supporting || !self.sk.was_engaged { return false }
        let won = self.screen_won(obs, &d);
        if obs.t - self.sk.engaged_since < d.commit_s && !won { return false }
        acts.push(Self::say_battalion(d.commit, obs));
        self.on_commit(obs.t, acts);
        self.reason = if won { "commits the supports (the screen has won its fight)" } else { "commits the supports (the screen is held up)" };
        true
    }

    /// Does he take the battalion's decisions (commit, rally)? Its commanding officer (the
    /// leader of a unit with companies under it), or the captain who has succeeded him
    /// (`BilletView::heir_of_parent`: he believes the commanding officer and every officer of
    /// the staff down, and is the senior captain he believes up; docs/07 §11.10).
    pub(super) fn commands_battalion(obs: &Observation) -> bool { !obs.billet.subordinates.is_empty() || obs.billet.heir_of_parent }

    /// A word to the whole battalion: the commanding officer says it to his unit (the companies
    /// hear their parent's words); a captain who has succeeded him, to the parent unit.
    fn say_battalion(code: u8, obs: &Observation) -> Act {
        let to = if obs.billet.subordinates.is_empty() && obs.billet.heir_of_parent { obs.billet.parent_unit.unwrap_or(obs.billet.unit) } else { obs.billet.unit };
        Act::Say { channel: rb_core::c2::Channel::Voice { shout: true }, to: rb_core::c2::Addressee::Unit(to), content: rb_core::c2::Content::Code(code) }
    }

    /// The word `commit` acted on (an officer of a support, or his commanding officer): in his
    /// ranks again and forward to the briefed goal, no longer a support.
    pub(super) fn on_commit(&mut self, t: Time, acts: &mut Vec<Act>) {
        self.sk.committed = true;
        self.sk.commit_at = t;
        self.sk.supporting = false;
        self.fall_in(acts);
        let co = self.co().clone();
        let g = self.sk.goal0.flatten();
        if let Some(f) = self.frame.as_mut() { f.speed = co.ordinary_m_s; f.goal = g; }
    }

    /// The head of the columns as a skirmisher believes it: the farthest forward, along his
    /// frame, of the men of his battalion outside his own company seen in the last minute and
    /// not down (m along the frame from its start); None if he knows of none.
    fn column_head(obs: &Observation, fr: &Frame) -> Option<f64> {
        let fwd = V2::from_angle(fr.facing);
        let mine = &obs.billet.unit_members;
        obs.belief.friends.iter()
            .filter(|f| obs.t - f.at < 60.0 && !matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) && !mine.contains(&f.who))
            .map(|f| (f.pos - fr.anchor0).dot(fwd))
            .fold(None, |a: Option<f64>, x| Some(a.map_or(x, |a| a.max(x))))
    }

    /// On `commit`: a skirmisher in the way of the columns coming up behind him goes aside to
    /// the nearer flank of them. The columns are the men of his battalion outside his company he
    /// believes behind him (within 150 m, seen in the last minute), grouped where they stand
    /// apart by more than `2 flank_m` across the front; he is in the way of a group when his
    /// place lies within `flank_m` of its span, and goes to `flank_m` beyond its nearer edge
    /// (the men nearer its middle farther out: the chain doubles on the flanks of the column).
    fn step_aside(&mut self, obs: &Observation, fr: &Frame, off: V2, d: &Drill) {
        let fwd = V2::from_angle(fr.facing);
        let left = fwd.perp();
        let anchor = fr.anchor0 + fwd * fr.s;
        let me_l = off.y;
        let mine = &obs.billet.unit_members;
        let mut lat: Vec<f64> = obs.belief.friends.iter()
            .filter(|f| obs.t - f.at < 60.0 && !matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) && !mine.contains(&f.who))
            .filter(|f| { let a = (f.pos - anchor).dot(fwd); (-150.0..=5.0).contains(&a) })
            .map(|f| (f.pos - anchor).dot(left))
            .collect();
        lat.sort_by(f64::total_cmp);
        self.sk.aside = 0.0;
        self.sk.spot = None;
        let mut i = 0;
        while i < lat.len() {
            let mut j = i;
            while j + 1 < lat.len() && lat[j + 1] - lat[j] <= 2.0 * d.flank_m { j += 1; }
            let (lo, hi) = (lat[i] - d.flank_m, lat[j] + d.flank_m);
            if me_l > lo && me_l < hi {
                let mid = 0.5 * (lat[i] + lat[j]);
                let to = if me_l < mid { lo - 0.5 * (me_l - lo) } else { hi + 0.5 * (hi - me_l) };
                self.sk.aside = to - me_l;
                return;
            }
            i = j + 1;
        }
    }

    /// The commanding officer after the supports went in: when no enemy has been seen or heard
    /// in front of him within `fire_m + screen_m` (he stands behind his columns) for `clear_s`,
    /// nor heard fire in front (his screen's fight goes on), nor a round come near him, the position is
    /// carried: he gives `rally` (halt, fall in; the screen goes out ahead again). True when he
    /// gave the word.
    pub(super) fn rally(&mut self, obs: &Observation, acts: &mut Vec<Act>) -> bool {
        let Some(d) = self.drill().cloned() else { return false };
        if obs.billet.formation != Formation::Column || !Self::commands_battalion(obs) { return false }
        let me = obs.me;
        let facing = self.frame.map_or(me.facing, |f| f.facing);
        for c in &obs.belief.contacts {
            if c.down || c.side == Some(me.side) || !c.pos.dist_le(me.pos, d.fire_m + d.screen_m) { continue }
            if rb_core::geom::angle_diff((c.pos - me.pos).angle(), facing).abs() > 1.22 { continue }
            self.sk.foe_at = self.sk.foe_at.max(c.last_seen.max(c.last_fired));
        }
        if let Some(fr) = self.frame { self.hear_front(obs, &fr); }
        if !self.sk.committed || self.sk.commit_at <= self.sk.rally_at || obs.t - self.sk.front_fire_at < d.clear_s || obs.t - self.sk.commit_at < d.clear_s || obs.t - self.sk.foe_at < d.clear_s || obs.t - self.last_fire < d.clear_s { return false }
        acts.push(Self::say_battalion(d.rally, obs));
        self.sk.rally_at = obs.t;
        self.on_rally(acts);
        self.reason = "rally: the position is carried";
        true
    }

    /// The word `rally` acted on (an officer, or the commanding officer): halt and fall in,
    /// holding the company as a support again (it goes on when the screen's fight goes quiet).
    pub(super) fn on_rally(&mut self, acts: &mut Vec<Act>) {
        self.sk.committed = false;
        self.sk.supporting = true;
        self.sk.was_engaged = false;
        self.sk.engaged_since = -1e9;
        self.fall_in(acts);
        if matches!(self.mode, Mode::Charge { .. }) { self.mode = Mode::Ranks; }
        if let Some(f) = self.frame.as_mut() { f.speed = 0.0; f.goal = Some(f.s); }
    }

    /// When the supports were committed (`commit_at`), as each man heard it.
    pub(super) fn note_commit(&mut self, t: Time) { self.sk.commit_at = t; }

    /// An officer of a committed company whose nearest enemy in front (within the drill's
    /// `fire_m`) stands behind a wall no man can climb (`barred`), with cover within `cover_m` of
    /// the head of his company: the position cannot be carried by the bayonet; he gives `cover`
    /// (out of the ranks to the cover, firing from it). True when he gave the word.
    pub(super) fn cannot_carry(&mut self, obs: &Observation, fr: &Frame, anchor: V2, front: &[(V2, f64, bool)], acts: &mut Vec<Act>) -> bool {
        let Some(d) = self.drill() else { return false };
        let co = self.co();
        // (From where he stands, not the frame's anchor: a column stopped by a wall has a frame
        // that has run on to its goal beyond it, and men standing in their ranks at its foot.)
        let _ = (fr, anchor);
        let at = obs.me.pos;
        if !self.sk.committed || co.cover_m <= 0.0 { return false }
        let Some(foe) = front.iter().filter(|x| x.1 <= d.fire_m).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0) else { return false };
        if !super::barred(obs.map, at, foe) { return false }
        if !obs.map.cover_near(at, foe, co.cover_m).is_some_and(|c| c.dist(at) <= co.cover_m) { return false }
        let w = co.words.cover;
        acts.push(self.say(w, obs));
        self.go_loose(obs, acts);
        self.reason = "the wall cannot be carried: to cover, fire";
        true
    }

    /// The commanding officer's judgement that the screen has won its fight: of the enemy he
    /// believes in front within `fire_m + screen_m`, he has seen at least `WON_MIN_DOWN` fall, and
    /// at least the drill's `waver_frac` share. (The nearest enemy's apparent closing speed is
    /// not used: from the rear the nearest contact changes from step to step, and an early
    /// trial read that as the enemy going back and committed at 18 s.)
    fn screen_won(&self, obs: &Observation, d: &Drill) -> bool {
        let me = obs.me;
        let facing = self.frame.map_or(me.facing, |f| f.facing);
        let (mut up, mut down) = (0usize, 0usize);
        for c in &obs.belief.contacts {
            if !c.side.is_some_and(|s| s != me.side) || !c.pos.dist_le(me.pos, d.fire_m + d.screen_m) { continue }
            if rb_core::geom::angle_diff((c.pos - me.pos).angle(), facing).abs() > 1.22 { continue }
            if c.down { down += 1 } else if obs.t - c.last_seen < 15.0 { up += 1 }
        }
        down >= WON_MIN_DOWN && down as f64 >= self.co().waver_frac * (up + down) as f64
    }

    /// A formed company in loose order with an enemy coming on within the skirmish drill's
    /// `retire_m`: its officer gives `form` (to receive him in the ranks).
    pub(super) fn form_under_threat(&mut self, obs: &Observation, near: f64, acts: &mut Vec<Act>) -> bool {
        let Some(d) = self.drill() else { return false };
        if !(near < d.retire_m && self.closing_measured().is_some_and(|c| c > 0.3)) { return false }
        let co = self.co().clone();
        acts.push(self.say(co.words.form, obs));
        self.fall_in(acts);
        self.reason = "form: the enemy comes on";
        true
    }
}
