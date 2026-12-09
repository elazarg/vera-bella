//! Close-order controllers (docs/07 §4 and §8.2): men in formed companies who keep their place in
//! the ranks, load, make ready, present and fire on their officer's words of command, march at
//! the regulated pace, charge with the bayonet and break as a body. Selected for every man of an
//! army whose doctrine has a `close_order` table (`controller_for`); the 1944 controllers are not
//! used there.
//!
//! The drill is the doctrine's data (`CloseOrder`): ranks, file and rank distances, paces, words
//! and fire control. What each man does is his own decision from his Observation (P3): his place
//! in the ranks follows from his company's order, his own place in its roll and what he sees of
//! the men in front of him; the words of command reach him by voice (`Content::Code`, with the
//! codes in `CloseOrder::words`), garbled or lost as any voice is.
//!
//! The company's frame: an anchor (the centre of its front rank) and a facing. Under a
//! `Task::Defend { pos, facing }` the anchor stands at `pos`; under `Task::Assault { obj }` or
//! `Task::Move { to }` it advances from where the company was dressed at the start toward the
//! point, at the pace of the step each man has been ordered, and every man integrates that
//! advance himself (men out of step drift by their own latency, a few tenths of a metre).
use crate::DoctrineParams;
use rb_core::belief::{Contact, FriendStatus};
use rb_core::c2::{Addressee, Channel, Content, Task};
use rb_core::control::{Act, AimPoint, Controller, Observation};
use rb_core::org::{Billet, Formation};
use rb_core::person::{Busy, NerveState, Pace, Posture};
use rb_core::rng::{tag, Rng};
use rb_core::{Time, V2};
use std::sync::Arc;

/// How a company's fire is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireControl {
    /// By volleys on the officer's words (Make ready, Present, Fire).
    Volley,
    /// Each man of the firing ranks fires when loaded and he has a mark (file firing, the fire of
    /// a column's head).
    AtWill,
}

/// The codes of the words of command carried by voice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words { pub make_ready: u8, pub present: u8, pub fire: u8, pub charge: u8, pub halt: u8, pub forward: u8, pub fire_at_will: u8 }

/// A close-order drill (`[doctrine.<id>.close_order]`; every field a pack Param, values here).
#[derive(Clone, Debug, PartialEq)]
pub struct CloseOrder {
    /// Front of one file, and distance from rank to rank, m.
    pub file_m: f64,
    pub rank_m: f64,
    /// Ranks of a company in line, and in column.
    pub line_ranks: usize,
    pub column_ranks: usize,
    /// Ranks that fire (counted from the front).
    pub firing_ranks: usize,
    /// Distance of the supernumerary rank (file closers) behind the rear rank, m.
    pub closer_m: f64,
    /// Interval between companies in line, and from one company to the next in column, m (for
    /// the scenario's dressing of a battalion).
    pub company_gap_m: f64,
    pub column_gap_m: f64,
    /// Ordinary, quick and charge pace, m/s.
    pub ordinary_m_s: f64,
    pub quick_m_s: f64,
    pub charge_m_s: f64,
    /// Interval from one word of command to the next, s.
    pub word_s: f64,
    pub fire_control: FireControl,
    /// The officer gives the first volley when the enemy is this close, m; the next when his men
    /// have loaded (`volley_wait_s` after the last).
    pub first_volley_m: f64,
    pub volley_wait_s: f64,
    /// Fire at will (the firing ranks) within this range, m; 0: never.
    pub fire_at_will_m: f64,
    /// A loaded man of the firing ranks fires on his own at an enemy seen this close, m,
    /// whatever the fire control (the fight at the bayonet's point).
    pub close_fire_m: f64,
    /// The officer orders the charge when the enemy is within this range and wavers, m; 0: the
    /// body does not charge from the halt (a column's advance is its charge).
    pub charge_m: f64,
    /// Share of the enemy seen in front that is down, or not closing, at which he wavers.
    pub waver_frac: f64,
    /// Distance a charge follows the enemy before the halt, m.
    pub pursue_m: f64,
    /// A routed man gives himself up when an enemy is this close, m.
    pub surrender_m: f64,
    /// An advancing body takes the charge step when the enemy is this close, m; 0: never.
    pub charge_pace_m: f64,
    pub words: Words,
}

impl CloseOrder {
    /// The close-order table of a doctrine.
    pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<CloseOrder> {
        use rb_data::{read, Error};
        read::only(t, &["file_m", "rank_m", "line_ranks", "column_ranks", "firing_ranks", "closer_m", "company_gap_m", "column_gap_m", "ordinary_m_s", "quick_m_s", "charge_m_s",
            "word_s", "fire_control", "first_volley_m", "volley_wait_s", "fire_at_will_m", "close_fire_m", "charge_m", "waver_frac", "pursue_m", "surrender_m", "charge_pace_m", "words"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let n = |k: &str| -> rb_data::Result<usize> {
            let v = f(k)?;
            if v < 1.0 || v.fract() != 0.0 { return Err(Error(format!("{ctx}.{k}: expected a whole number of ranks"))) }
            Ok(v as usize)
        };
        let wt = read::table(t, "words", ctx)?;
        let wctx = format!("{ctx}.words");
        read::only(wt, &["make_ready", "present", "fire", "charge", "halt", "forward", "fire_at_will"], &wctx)?;
        let w = |k: &str| -> rb_data::Result<u8> { u8::try_from(read::int(wt, k, &wctx)?).map_err(|_| Error(format!("{wctx}.{k}: too large"))) };
        let co = CloseOrder {
            file_m: f("file_m")?, rank_m: f("rank_m")?,
            line_ranks: n("line_ranks")?, column_ranks: n("column_ranks")?, firing_ranks: n("firing_ranks")?,
            closer_m: f("closer_m")?, company_gap_m: f("company_gap_m")?, column_gap_m: f("column_gap_m")?,
            ordinary_m_s: f("ordinary_m_s")?, quick_m_s: f("quick_m_s")?, charge_m_s: f("charge_m_s")?,
            word_s: f("word_s")?,
            fire_control: match read::string(t, "fire_control", ctx)? {
                "volley" => FireControl::Volley,
                "at_will" => FireControl::AtWill,
                s => return Err(Error(format!("{ctx}.fire_control: {s:?} is not volley or at_will"))),
            },
            first_volley_m: f("first_volley_m")?, volley_wait_s: f("volley_wait_s")?, fire_at_will_m: f("fire_at_will_m")?, close_fire_m: f("close_fire_m")?,
            charge_m: f("charge_m")?, waver_frac: f("waver_frac")?, pursue_m: f("pursue_m")?, surrender_m: f("surrender_m")?, charge_pace_m: f("charge_pace_m")?,
            words: Words { make_ready: w("make_ready")?, present: w("present")?, fire: w("fire")?, charge: w("charge")?, halt: w("halt")?, forward: w("forward")?, fire_at_will: w("fire_at_will")? },
        };
        if co.file_m <= 0.0 || co.rank_m <= 0.0 { return Err(Error(format!("{ctx}: file_m and rank_m must be positive"))) }
        Ok(co)
    }

    /// Ranks of a company in `formation`.
    pub fn ranks(&self, formation: Formation) -> usize { if formation == Formation::Line { self.line_ranks } else { self.column_ranks } }

    /// Place of each member of a company in its frame (x forward from the centre of the front
    /// rank, y to the left), m, by the roles of its roll in succession order: the commanding
    /// officer at the right of the front rank, the rank and file by files of `ranks` men from
    /// the right, the other officers and the sergeants spread along the supernumerary rank, the
    /// drummers behind its centre. The scenario dresses the company on these places; each man
    /// keeps his own.
    pub fn places(&self, roles: &[Billet], ranks: usize) -> Vec<V2> {
        let files = roles.iter().filter(|r| **r == Billet::Rifleman).count().div_ceil(ranks).max(1);
        let half = (files as f64 - 1.0) / 2.0;
        let closers = roles.iter().skip(1).filter(|r| is_closer(**r)).count();
        let back = -((ranks as f64 - 1.0) * self.rank_m + self.closer_m);
        let (mut k, mut c, mut d) = (0usize, 0usize, 0usize);
        roles.iter().enumerate().map(|(i, r)| {
            if i == 0 { return V2::new(0.0, -(half + 1.0) * self.file_m) }
            match r {
                Billet::Rifleman => {
                    let (file, rank) = (k / ranks, k % ranks);
                    k += 1;
                    V2::new(-(rank as f64) * self.rank_m, (file as f64 - half) * self.file_m * -1.0)
                }
                r if is_closer(*r) => {
                    let y = if closers <= 1 { 0.0 } else { -half * self.file_m + 2.0 * half * self.file_m * c as f64 / (closers - 1) as f64 };
                    c += 1;
                    V2::new(back, y)
                }
                _ => { d += 1; V2::new(back - 1.0, (d as f64 - 1.0) * self.file_m) }
            }
        }).collect()
    }
}

/// A sergeant or a subaltern: in the supernumerary rank.
fn is_closer(r: Billet) -> bool { matches!(r, Billet::SquadLeader | Billet::PlatoonSergeant | Billet::PlatoonLeader | Billet::Guide) }

/// What a man of a formed body is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    /// In his place, at the halt or on the march with his company.
    Ranks,
    /// Charging with the bayonet: the frame advances at the charge pace.
    Charge { from_s: f64 },
}

/// The officer's fire control: words of a volley in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Volley { Idle, Said { word: u8, at: Time } }

/// A man of a formed body (every role: the commanding officer's duties fall to whoever is his
/// unit's acting leader).
pub struct Formed {
    doc: Arc<DoctrineParams>,
    role: Billet,
    /// The frame: anchor at the start, facing, advance so far, m, and its pace, m/s.
    frame: Option<Frame>,
    mode: Mode,
    /// Words heard and when to act on them (his latency after the word).
    pending: Vec<(u8, Time)>,
    /// Presented, at this mark.
    presented: Option<AimPoint>,
    /// Fire at will from this time (the word heard), or the doctrine's at-will fire.
    at_will: bool,
    // Officer's state.
    volley: Volley,
    last_volley: Time,
    volleys: u32,
    charged: bool,
    /// Enemy front seen at earlier steps: (time, range of the nearest), to judge if he closes.
    seen_range: Vec<(Time, f64)>,
    /// A company officer under a battalion commander: words of command heard from him, to pass
    /// on to the company, and when the last came.
    relay: Vec<u8>,
    superior_word_at: Time,
    last_t: Time,
    reason: &'static str,
    rng_ctr: u64,
}

#[derive(Clone, Copy, Debug)]
struct Frame { anchor0: V2, facing: f64, s: f64, speed: f64, goal: Option<f64> }

impl Formed {
    pub fn new(role: Billet, doc: Arc<DoctrineParams>) -> Formed {
        Formed { doc, role, frame: None, mode: Mode::Ranks, pending: vec![], presented: None, at_will: false, volley: Volley::Idle, last_volley: -1e9, volleys: 0, charged: false,
            seen_range: vec![], relay: vec![], superior_word_at: -1e9, last_t: 0.0, reason: "", rng_ctr: 0 }
    }

    fn co(&self) -> &CloseOrder { self.doc.close_order.as_ref().expect("close-order doctrine") }

    fn draw(&mut self, obs: &Observation) -> f64 {
        self.rng_ctr += 1;
        Rng::stream(obs.seed, &[tag::DOCTRINE, 0xC0, obs.me.id.0 as u64, self.rng_ctr]).f64()
    }

    /// His place in the company frame and the ranks of the company.
    fn place(&self, obs: &Observation) -> (V2, usize, Option<usize>) {
        let co = self.co();
        let ranks = co.ranks(obs.billet.formation);
        let roles: Vec<Billet> = obs.billet.member_roles.iter().map(|x| x.1).collect();
        let places = co.places(&roles, ranks);
        let Some(i) = obs.billet.member_roles.iter().position(|x| x.0 == obs.me.id) else { return (V2::ZERO, ranks, None) };
        let mut p = places[i];
        // His rank: a man steps up into the place of the man in front of him in his file who is
        // down (as he sees it).
        let mut rank = None;
        if self.role == Billet::Rifleman {
            let k = obs.billet.member_roles[..i].iter().filter(|x| x.1 == Billet::Rifleman).count();
            let riflemen: Vec<_> = obs.billet.member_roles.iter().filter(|x| x.1 == Billet::Rifleman).map(|x| x.0).collect();
            let r0 = k % ranks;
            let mut r = r0;
            for ahead in 1..=r0 {
                let who = riflemen[k - ahead];
                let down = obs.belief.friends.iter().any(|f| f.who == who && matches!(f.status, FriendStatus::Down | FriendStatus::Wounded));
                if down { r -= 1; } else { break }
            }
            p.x += (r0 - r) as f64 * co.rank_m;
            rank = Some(r);
        }
        (p, ranks, rank)
    }

    /// The order his company acts on, if he holds one.
    fn task<'a>(obs: &'a Observation) -> Option<&'a Task> { obs.belief.orders.iter().rev().find(|o| o.to == obs.billet.unit).map(|o| &o.task) }

    /// Set up the frame from where he was dressed at the start.
    fn init_frame(&mut self, obs: &Observation, off: V2) {
        let p = obs.me.pos;
        let fr = match Self::task(obs) {
            Some(Task::Defend { pos, facing }) => Frame { anchor0: *pos, facing: *facing, s: 0.0, speed: 0.0, goal: Some(0.0) },
            Some(Task::Assault { obj: to } | Task::Move { to, .. }) => {
                // anchor = p - R(f) off, f = bearing from the anchor to the goal: a fixed point.
                let mut f = (*to - p).angle();
                let mut a = p;
                for _ in 0..4 { a = p - off.rotate(f); f = (*to - a).angle(); }
                Frame { anchor0: a, facing: f, s: 0.0, speed: self.co().ordinary_m_s, goal: Some(to.dist(a)) }
            }
            _ => Frame { anchor0: p - off.rotate(obs.me.facing), facing: obs.me.facing, s: 0.0, speed: 0.0, goal: Some(0.0) },
        };
        self.frame = Some(fr);
    }

    /// Enemy contacts in front of the company (within 70 degrees of its facing), believed up.
    fn front<'a>(obs: &'a Observation, from: V2, facing: f64) -> impl Iterator<Item = (&'a Contact, f64)> + 'a {
        let side = obs.me.side;
        obs.belief.contacts.iter().filter(move |c| c.side.is_some_and(|s| s != side) && !c.down && obs.t - c.last_seen < 15.0)
            .filter_map(move |c| {
                let d = c.pos - from;
                let ang = rb_core::geom::angle_diff(d.angle(), facing).abs();
                (ang < 1.22).then_some((c, d.len()))
            })
    }

    /// Words of command heard since his last step (from his own side).
    fn hear(&mut self, obs: &Observation) {
        let me = obs.me;
        for r in obs.inbox {
            let Content::Code(c) = r.understood else { continue };
            if r.msg.sender_side != me.side || r.msg.sender == me.id { continue }
            let mine = match r.msg.to { Addressee::Unit(u) => u == obs.billet.unit || Some(u) == obs.billet.parent_unit, Addressee::All => true, Addressee::Person(p) => p == me.id };
            if !mine { continue }
            let u = self.draw(obs);
            let lat = self.doc.signal_latency(obs.billet.proficiency, u);
            self.pending.push((c, r.at + lat));
            if obs.billet.is_leader && Some(r.msg.sender) == obs.billet.superior {
                self.relay.push(c);
                self.superior_word_at = r.at;
            }
        }
    }

    fn say(&self, code: u8, obs: &Observation) -> Act { Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Code(code) } }

    /// The commanding officer's decisions: fire control, the charge, the halt.
    fn command(&mut self, obs: &Observation, fr: &Frame, acts: &mut Vec<Act>) {
        let co = self.co().clone();
        let me = obs.me;
        // Words from the commanding officer: the company acts on them and the captain repeats
        // them (Dundas: the officers of companies repeat the commanding officer's words).
        for c in std::mem::take(&mut self.relay) {
            if c == co.words.fire { self.last_volley = obs.t; self.volleys += 1; self.volley = Volley::Idle; }
            else if c == co.words.make_ready || c == co.words.present { self.volley = Volley::Said { word: c, at: obs.t }; }
            else if c == co.words.charge && fr.speed == 0.0 { self.charged = true; self.mode = Mode::Charge { from_s: fr.s }; if let Some(f) = self.frame.as_mut() { f.speed = co.charge_m_s; f.goal = None; } }
            else if c == co.words.charge { if let Some(f) = self.frame.as_mut() { f.speed = co.charge_m_s; } }
            else if c == co.words.halt { self.mode = Mode::Ranks; if let Some(f) = self.frame.as_mut() { f.speed = 0.0; f.goal = Some(f.s); } }
            if !me.speaking_until.is_some_and(|u| u > obs.t) && !acts.iter().any(|a| matches!(a, Act::Say { .. })) { acts.push(self.say(c, obs)); self.reason = "repeats the word"; }
        }
        if acts.iter().any(|a| matches!(a, Act::Say { .. })) || me.speaking_until.is_some_and(|u| u > obs.t) { return }
        let fr = &self.frame.unwrap_or(*fr);
        let anchor = fr.anchor0 + V2::from_angle(fr.facing) * fr.s;
        let front: Vec<(V2, f64, bool)> = Self::front(obs, anchor, fr.facing).map(|(c, d)| (c.pos, d, c.visible)).collect();
        let near = front.iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
        self.seen_range.retain(|x| obs.t - x.0 < 6.0);
        if near.is_finite() { self.seen_range.push((obs.t, near)); }
        let closing = match (self.seen_range.first(), self.seen_range.last()) {
            (Some(a), Some(b)) if b.0 - a.0 > 2.0 => (a.1 - b.1) / (b.0 - a.0),
            _ => 1.0,
        };
        let downs = obs.belief.contacts.iter().filter(|c| c.side.is_some_and(|s| s != me.side) && c.down && c.pos.dist(anchor) < 200.0).count();
        // He is seen to waver when he goes back, or when a share of his men in front are down.
        let wavers = closing < 0.0 || (downs as f64) >= co.waver_frac * (downs + front.len()).max(1) as f64;
        // Under a commanding officer who gives the words, a captain acts on his own only if
        // none have come for a while and the enemy is close.
        let commanded = obs.billet.superior.is_some() && obs.billet.subordinates.is_empty()
            && (obs.t - self.superior_word_at < 2.0 * co.volley_wait_s || near > 0.6 * co.first_volley_m);
        match self.mode {
            Mode::Charge { from_s } => {
                // Halt when the pursuit has gone its distance or nothing stands in front.
                if fr.s - from_s >= co.pursue_m {
                    acts.push(self.say(co.words.halt, obs));
                    self.mode = Mode::Ranks;
                    if let Some(f) = self.frame.as_mut() { f.speed = 0.0; f.goal = Some(f.s); }
                    self.reason = "halt after the charge";
                }
                return;
            }
            Mode::Ranks => {}
        }
        // The advance: the charge step within charge_pace_m.
        if commanded { return }
        if co.charge_pace_m > 0.0 && fr.speed > 0.0 && fr.speed < co.charge_m_s && near < co.charge_pace_m {
            acts.push(self.say(co.words.charge, obs));
            if let Some(f) = self.frame.as_mut() { f.speed = co.charge_m_s; }
            self.reason = "charge step";
            return;
        }
        // The charge from the halt, when the enemy is close and wavers.
        if co.charge_m > 0.0 && !self.charged && near < co.charge_m && wavers && matches!(self.volley, Volley::Idle) && self.volleys > 0 {
            acts.push(self.say(co.words.charge, obs));
            self.charged = true;
            self.mode = Mode::Charge { from_s: fr.s };
            if let Some(f) = self.frame.as_mut() { f.speed = co.charge_m_s; f.goal = None; }
            self.reason = "charge";
            return;
        }
        if co.fire_control != FireControl::Volley { return }
        match self.volley {
            Volley::Idle => {
                if near <= co.first_volley_m && obs.t - self.last_volley >= co.volley_wait_s && !self.charged {
                    acts.push(self.say(co.words.make_ready, obs));
                    self.volley = Volley::Said { word: co.words.make_ready, at: obs.t };
                    self.reason = "make ready";
                }
            }
            Volley::Said { word, at } if obs.t - at >= co.word_s => {
                if word == co.words.make_ready {
                    acts.push(self.say(co.words.present, obs));
                    self.volley = Volley::Said { word: co.words.present, at: obs.t };
                    self.reason = "present";
                } else {
                    acts.push(self.say(co.words.fire, obs));
                    self.volley = Volley::Idle;
                    self.last_volley = obs.t;
                    self.volleys += 1;
                    self.reason = "fire";
                }
            }
            Volley::Said { .. } => {}
        }
    }

    /// A mark for his musket: the enemy in front of his own file, nearest his line of fire.
    fn mark(obs: &Observation, fr: &Frame, range: f64) -> Option<AimPoint> {
        let me = obs.me;
        let fwd = V2::from_angle(fr.facing);
        let best = Self::front(obs, me.pos, fr.facing).filter(|(_, d)| *d <= range)
            .map(|(c, _)| { let d = c.pos - me.pos; (c, d.cross(fwd).abs() + 0.3 * d.dot(fwd)) })
            .min_by(|a, b| (b.0.visible, a.1).partial_cmp(&(a.0.visible, b.1)).unwrap_or(std::cmp::Ordering::Equal));
        best.map(|(c, _)| AimPoint::Contact(c.key))
    }
}

impl Controller for Formed {
    fn kind(&self) -> &'static str { "close order" }
    fn reason(&self) -> &str { self.reason }

    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let me = obs.me;
        let mut acts = vec![];
        self.reason = "";
        let (off, _ranks, rank) = self.place(obs);
        if self.frame.is_none() { self.init_frame(obs, off); }
        self.hear(obs);
        let co = self.co().clone();
        let dt = (obs.t - self.last_t).max(0.0);
        self.last_t = obs.t;

        // Routed: away from the enemy as fast as he can go; he gives himself up to an enemy on him.
        if me.nerve == NerveState::Broken {
            let side = me.side;
            // (to an enemy he sees on him and standing his ground, not to one running too)
            let close = obs.percepts.iter().any(|x| matches!(x, rb_core::ports::Percept::Saw { pos, side: Some(s), down: false, cues, .. }
                if *s != side && pos.dist(me.pos) < co.surrender_m && cues.display != rb_core::ports::Display::Fleeing));
            if close { self.reason = "surrenders"; return vec![Act::Surrender] }
            let away = match self.frame { Some(f) => f.facing + std::f64::consts::PI, None => me.facing + std::f64::consts::PI };
            let away = obs.belief.threat_bearing.map_or(away, |b| b + std::f64::consts::PI);
            self.reason = "routed: runs";
            return vec![Act::Move { to: me.pos + V2::from_angle(away) * 60.0, pace: Pace::Rush }];
        }
        // Wounded: falls out of the ranks.
        if me.wounded || me.capacities.mobility < 0.3 {
            self.reason = "wounded: falls out";
            if me.posture != Posture::Prone { return vec![Act::Stop, Act::Posture(Posture::Prone)] }
            return vec![];
        }

        // Words heard whose latency has run.
        let due: Vec<u8> = { let t = obs.t; let (d, keep): (Vec<_>, Vec<_>) = self.pending.iter().partition(|x| x.1 <= t); self.pending = keep; d.into_iter().map(|x| x.0).collect() };
        let Some(mut fr) = self.frame else { return acts };
        for w in due {
            if w == co.words.charge {
                if fr.goal.is_some_and(|g| g <= fr.s + 1e-6) || fr.speed == 0.0 {
                    // From the halt: the bayonet charge.
                    self.mode = Mode::Charge { from_s: fr.s };
                    fr.goal = None;
                }
                fr.speed = co.charge_m_s;
            } else if w == co.words.halt {
                self.mode = Mode::Ranks;
                fr.speed = 0.0;
                fr.goal = Some(fr.s);
            } else if w == co.words.forward {
                fr.speed = co.ordinary_m_s;
            } else if w == co.words.fire_at_will {
                self.at_will = true;
            } else if w == co.words.present || w == co.words.fire || w == co.words.make_ready {
                self.pending_fire(w, obs, &fr, rank, &mut acts);
            }
        }
        // The frame advances at his step to its goal.
        if fr.speed > 0.0 {
            fr.s += fr.speed * dt;
            if let Some(g) = fr.goal { if fr.s >= g { fr.s = g; fr.speed = 0.0; } }
        }
        self.frame = Some(fr);

        let leads = obs.billet.is_leader && matches!(self.role, Billet::PlatoonLeader | Billet::PlatoonSergeant | Billet::SquadLeader);
        if leads { self.command(obs, &fr, &mut acts); fr = self.frame.unwrap_or(fr); }

        // His place: in the frame, looking ahead along the advance.
        let fwd = V2::from_angle(fr.facing);
        let lead_s = if fr.speed > 0.0 { fr.speed * 1.5 } else { 0.0 };
        let mut s = fr.s + lead_s;
        if let Some(g) = fr.goal { s = s.min(g); }
        let slot = fr.anchor0 + fwd * s + off.rotate(fr.facing);
        let gap = slot.dist(me.pos);

        // In the charge: thrust at an enemy within reach, close with one just beyond.
        if let Mode::Charge { .. } = self.mode {
            if let Some((c, d)) = Self::front(obs, me.pos, me.facing).filter(|x| x.0.visible).min_by(|a, b| a.1.total_cmp(&b.1)) {
                if d < 2.0 && matches!(me.busy, Busy::Free) { self.reason = "thrusts"; acts.push(Act::Strike { at: c.key }); return acts }
                if d < 8.0 { self.reason = "closes with the bayonet"; acts.push(Act::March { to: c.pos, speed: co.charge_m_s }); return acts }
            }
        }
        // An enemy within reach: thrust at him (a column's charge reaching the line, a man
        // attacked in the ranks defends himself).
        if self.role == Billet::Rifleman {
            if let Some((c, d)) = Self::front(obs, me.pos, fr.facing).filter(|x| x.0.visible).min_by(|a, b| a.1.total_cmp(&b.1)) {
                if d < 2.0 && matches!(me.busy, Busy::Free) { self.reason = "thrusts"; acts.push(Act::Strike { at: c.key }); return acts }
            }
        }

        // Keep his place: march to it at the step of the body, stepping out to make up ground.
        let pace = if fr.speed > 0.0 { fr.speed } else { co.quick_m_s };
        if gap > 0.25 {
            let speed = if gap > 1.5 { (pace * 1.25).max(co.quick_m_s) } else { pace };
            acts.push(Act::March { to: slot, speed });
        } else if me.moving_to.is_some() && fr.speed == 0.0 {
            acts.push(Act::Stop);
        }
        if rb_core::geom::angle_diff(me.facing, fr.facing).abs() > 0.2 && me.aiming.is_none() { acts.push(Act::Face(fr.facing)); }
        if me.posture != Posture::Standing { acts.push(Act::Posture(Posture::Standing)); }

        // His musket.
        if self.role == Billet::Rifleman && matches!(me.busy, Busy::Free) {
            let fires = rank.is_some_and(|r| r < co.firing_ranks);
            if me.stoppage { acts.push(Act::ClearStoppage); }
            else if me.loaded == 0 && me.spare > 0 { self.presented = None; acts.push(Act::Reload); }
            else if fires && me.loaded > 0 {
                // A body on the march does not fire; a man fires at will when it has halted, or
                // when he falters under fire (pinned or shaken: the column that stops and opens a
                // ragged fire).
                let halted = fr.speed == 0.0 || me.nerve != NerveState::Steady;
                let close_in = Self::mark(obs, &fr, co.close_fire_m).is_some_and(|m| matches!(m, AimPoint::Contact(k) if obs.belief.contact(k).is_some_and(|c| c.visible)));
                let at_will = close_in || ((co.fire_control == FireControl::AtWill || self.at_will) && co.fire_at_will_m > 0.0 && halted);
                let range = if close_in { co.close_fire_m.max(co.fire_at_will_m) } else { co.fire_at_will_m };
                if at_will && self.presented.is_none() {
                    if let Some(m) = Self::mark(obs, &fr, range) { acts.push(Act::Aim(m)); self.presented = Some(m); self.reason = "presents (at will)"; }
                } else if at_will {
                    if me.aim_since.is_some_and(|a| obs.t - a >= 1.0) {
                        let m = self.presented.take().unwrap_or(AimPoint::Area(me.pos + fwd * 50.0));
                        acts.push(Act::Fire { at: m, rounds: 1 });
                        self.reason = "fires (at will)";
                    } else if me.aiming.is_none() { self.presented = None; }
                }
            }
        }
        if self.reason.is_empty() { self.reason = "keeps his place"; }
        acts
    }
}

impl Formed {
    /// A word of the volley, its latency run: present (aim at his mark) and fire.
    fn pending_fire(&mut self, w: u8, obs: &Observation, fr: &Frame, rank: Option<usize>, acts: &mut Vec<Act>) {
        let co = self.co().clone();
        let me = obs.me;
        if self.role != Billet::Rifleman || !rank.is_some_and(|r| r < co.firing_ranks) { return }
        if w == co.words.present {
            if me.loaded == 0 || me.stoppage || !matches!(me.busy, Busy::Free) { return }
            // Present at the man in front; with none seen, at the believed enemy or straight ahead.
            let m = Self::mark(obs, fr, 400.0).unwrap_or(AimPoint::Area(me.pos + V2::from_angle(fr.facing) * co.first_volley_m.max(60.0)));
            acts.push(Act::Aim(m));
            self.presented = Some(m);
            self.reason = "presents";
        } else if w == co.words.fire {
            if let Some(m) = self.presented.take() {
                if me.loaded > 0 && !me.stoppage {
                    acts.push(Act::Fire { at: m, rounds: 1 });
                    self.reason = "fires (volley)";
                }
            }
        }
    }
}
