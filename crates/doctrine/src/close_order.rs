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

mod skirmish;
pub use skirmish::Drill as SkirmishDrill;
mod square;
pub use square::Drill as SquareDrill;
mod superior;
pub mod culminate;
mod sally;
pub use sally::Drill as SallyDrill;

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
pub struct Words { pub make_ready: u8, pub present: u8, pub fire: u8, pub charge: u8, pub halt: u8, pub forward: u8, pub fire_at_will: u8, pub cover: u8, pub form: u8 }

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
    /// Taking cover (docs/07 §11 gap 2): the officer sends his men to cover in loose order when
    /// cover (a wall, hedge or bank) lies within `cover_m` of the head of his company and he has
    /// seen `cover_losses` of the men round him fall; 0: never. In loose order each man goes to
    /// the cover nearest the place his file would have at `loose_k` times its interval, fires at
    /// will from it, and falls in again on the word `form`, which the officer gives when no
    /// round has come near him for `reform_quiet_s`.
    pub cover_m: f64,
    pub cover_losses: f64,
    pub loose_k: f64,
    pub reform_quiet_s: f64,
    /// Passing an obstacle by files (docs/29 §5; off when 0, today's behaviour: a man whose
    /// place lies across an obstacle he cannot cross walks round it to his place, through the
    /// files beside it). On: a man of the ranks on the march who sees such an obstacle within
    /// `pass_m` ahead of his place in the frame falls in behind the nearest file whose way is
    /// clear (to the side his file stands from the centre), and moves up into his own place
    /// again once the way ahead of it is clear: the drill of close-order infantry passing an
    /// obstacle, the files obstructed doubling behind those beside them.
    pub pass_m: f64,
    /// The frame keeps the pace the men can hold on the ground (C1, docs/29 §9.5; off when false,
    /// today's frame at the drill pace on any grade): the frame advances at its pace times the
    /// kernel's slope law for men on foot (Tobler-style, rb-sim kernel `movement`) at the centre
    /// of its front rank, along its facing. Every man of the body computes the same frame.
    pub frame_slope: bool,
    pub words: Words,
    /// The skirmish drill (`skirmish` sub-table; docs/07 §11.8): None, no screens or supports.
    pub skirmish: Option<SkirmishDrill>,
    /// The square against horse (`square` sub-table; docs/22): None, no square.
    pub square: Option<SquareDrill>,
    /// The culmination of an attack (`culminate` sub-table; docs/41): None, off (an attacking
    /// body goes on until it breaks or its order is done).
    pub culminate: Option<culminate::Rules>,
    /// The drive (docs/41 §15.1; off when 0, today's frame that halts at its objective): an
    /// assault whose frame has reached its objective goes on at its step, up to `pursue_m`
    /// beyond it, while an enemy on foot stands within `drive_m` ahead of its front, so its rear
    /// ranks close up on a front the enemy holds (the press of CROWD_PRESS passes forward).
    pub drive_m: f64,
    /// The sally (`sally` sub-table; docs/41 §15.3): None, no sally.
    pub sally: Option<SallyDrill>,
}

impl CloseOrder {
    /// The close-order table of a doctrine.
    pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<CloseOrder> {
        use rb_data::{read, Error};
        read::only(t, &["file_m", "rank_m", "line_ranks", "column_ranks", "firing_ranks", "closer_m", "company_gap_m", "column_gap_m", "ordinary_m_s", "quick_m_s", "charge_m_s",
            "word_s", "fire_control", "first_volley_m", "volley_wait_s", "fire_at_will_m", "close_fire_m", "charge_m", "waver_frac", "pursue_m", "surrender_m", "charge_pace_m", "cover_m", "cover_losses", "loose_k", "reform_quiet_s", "pass_m", "frame_slope", "words", "skirmish", "square", "culminate", "drive_m", "sally"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let n = |k: &str| -> rb_data::Result<usize> {
            let v = f(k)?;
            if v < 1.0 || v.fract() != 0.0 { return Err(Error(format!("{ctx}.{k}: expected a whole number of ranks"))) }
            Ok(v as usize)
        };
        let wt = read::table(t, "words", ctx)?;
        let wctx = format!("{ctx}.words");
        read::only(wt, &["make_ready", "present", "fire", "charge", "halt", "forward", "fire_at_will", "cover", "form"], &wctx)?;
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
            cover_m: f("cover_m")?, cover_losses: f("cover_losses")?, loose_k: f("loose_k")?, reform_quiet_s: f("reform_quiet_s")?,
            pass_m: if t.get("pass_m").is_some() { f("pass_m")? } else { 0.0 },
            frame_slope: read::opt_bool(t, "frame_slope", ctx)?,
            words: Words { make_ready: w("make_ready")?, present: w("present")?, fire: w("fire")?, charge: w("charge")?, halt: w("halt")?, forward: w("forward")?, fire_at_will: w("fire_at_will")?, cover: w("cover")?, form: w("form")? },
            skirmish: if t.get("skirmish").is_some() { Some(SkirmishDrill::from_table(read::table(t, "skirmish", ctx)?, &format!("{ctx}.skirmish"))?) } else { None },
            square: if t.get("square").is_some() { Some(SquareDrill::from_table(read::table(t, "square", ctx)?, &format!("{ctx}.square"))?) } else { None },
            culminate: if t.get("culminate").is_some() { Some(culminate::Rules::from_table(read::table(t, "culminate", ctx)?, &format!("{ctx}.culminate"))?) } else { None },
            drive_m: if t.get("drive_m").is_some() { f("drive_m")? } else { 0.0 },
            sally: if t.get("sally").is_some() { Some(SallyDrill::from_table(read::table(t, "sally", ctx)?, &format!("{ctx}.sally"))?) } else { None },
        };
        if co.file_m <= 0.0 || co.rank_m <= 0.0 { return Err(Error(format!("{ctx}: file_m and rank_m must be positive"))) }
        // Every word of command a distinct code: a child doctrine inherits its parent's tables
        // key by key, so a skirmish word could otherwise be heard as an inherited square word
        // (the French `commit` was the British square's `line` until docs/07 §11.9).
        let w = &co.words;
        let mut codes = vec![("make_ready", w.make_ready), ("present", w.present), ("fire", w.fire), ("charge", w.charge), ("halt", w.halt), ("forward", w.forward), ("fire_at_will", w.fire_at_will), ("cover", w.cover), ("form", w.form)];
        if let Some(d) = &co.skirmish { codes.extend([("skirmish.close", d.close), ("skirmish.commit", d.commit), ("skirmish.rally", d.rally)]); }
        if let Some(d) = &co.square { codes.extend([("square.square", d.square), ("square.rally", d.rally), ("square.line", d.line)]); }
        if let Some(d) = &co.culminate { codes.extend([("culminate.recoil", d.recoil), ("culminate.retire", d.retire)]); }
        if let Some(d) = &co.sally { codes.extend([("sally.word", d.word), ("sally.recall", d.recall)]); }
        for (i, a) in codes.iter().enumerate() {
            if let Some(b) = codes[..i].iter().find(|b| b.1 == a.1) { return Err(Error(format!("{ctx}: the words {} and {} have the same code {}", b.0, a.0, a.1))) }
        }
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

/// A man in loose order fires at an enemy he saw this recently, where he saw him, s.
const LOOSE_MARK_S: f64 = 90.0;
/// ... and at fire heard in front of him this recently, s (the smoke of a volley hangs ~10 s).
const HEARD_MARK_S: f64 = 10.0;

/// Does a friend he believes up stand between `a` and `b` (within 4 m of the line, nearer than
/// `b`)? Then fire heard from `b` may be his.
fn friend_between(obs: &Observation, a: V2, b: V2) -> bool {
    let d = b - a;
    let l = d.len();
    if l < 1.0 { return true }
    let u = d * (1.0 / l);
    obs.belief.friends.iter().any(|f| {
        if matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) { return false }
        let r = f.pos - a;
        let along = r.dot(u);
        along > 2.0 && along < l + 5.0 && r.cross(u).abs() < 4.0
    })
}

/// What a man of a formed body is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    /// In his place, at the halt or on the march with his company.
    Ranks,
    /// Charging with the bayonet: the frame advances at the charge pace.
    Charge { from_s: f64 },
    /// Out of the ranks in loose order behind cover (the word `cover`), at this spot once
    /// chosen; the frame stands where the body was.
    Loose { spot: Option<V2> },
    /// Out of the ranks in a sally (`sally`): after the enemy, or back to his place.
    Sally { from_t: f64, back: bool },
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
    formation_report_at: Time,
    last_t: Time,
    reason: &'static str,
    rng_ctr: u64,
    /// Loose order: when the body left its ranks, and the last time rounds came near him.
    loose_since: Time,
    last_fire: Time,
    /// Men round him he had seen fall when he last fell in: he takes cover again only on new losses.
    downs_at_form: u32,
    /// Skirmish order: a man of a screen, or an officer of its supports (`skirmish`).
    sk: skirmish::State,
    /// The square against horse (`square`), and a man on a horse (rb-doctrine `cavalry`).
    sq: square::State,
    cav: Option<Box<crate::cavalry::Rider>>,
    /// A man on foot of an army with a cavalry drill and no close-order table (docs/06 §3.15:
    /// an army of mounted bodies needs none): the open-order soldier.
    foot: Option<Box<crate::Soldier>>,
    /// An officer over formed bodies (`superior`): the words of his orders already given.
    given: Vec<u64>,
    /// The culmination of an attack (`culminate`): recoil, retreat, the commander's count.
    cu: culminate::State,
    /// The sally (`sally`): the leader's words.
    sa: sally::State,
}

#[derive(Clone, Copy, Debug)]
struct Frame { anchor0: V2, facing: f64, s: f64, speed: f64, goal: Option<f64> }

impl Formed {
    pub fn new(role: Billet, doc: Arc<DoctrineParams>) -> Formed {
        Formed { doc, role, frame: None, mode: Mode::Ranks, pending: vec![], presented: None, at_will: false, volley: Volley::Idle, last_volley: -1e9, volleys: 0, charged: false,
            seen_range: vec![], relay: vec![], superior_word_at: -1e9, formation_report_at: -1e9, last_t: 0.0, reason: "", rng_ctr: 0, loose_since: -1e9, last_fire: -1e9, downs_at_form: 0, sk: Default::default(), sq: Default::default(), cav: None, foot: None, given: vec![], cu: Default::default(), sa: Default::default() }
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
        self.note_goal0(fr.goal);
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
            // A superior's word `line` to a commanding officer is an order to stand in line
            // (`square::State::ordered_line`, docs/22 §6).
            if !obs.billet.subordinates.is_empty() && self.square_drill().is_some_and(|d| d.line == c) { self.sq.ordered_line = true; }
            if self.square_word(c, obs, fr) {}
            else if c == co.words.fire { self.last_volley = obs.t; self.volleys += 1; self.volley = Volley::Idle; }
            else if c == co.words.make_ready || c == co.words.present { self.volley = Volley::Said { word: c, at: obs.t }; }
            else if c == co.words.charge && fr.speed == 0.0 { self.charged = true; self.mode = Mode::Charge { from_s: fr.s }; if let Some(f) = self.frame.as_mut() { f.speed = co.charge_m_s; f.goal = None; } }
            else if c == co.words.charge { if let Some(f) = self.frame.as_mut() { f.speed = co.charge_m_s; } }
            else if c == co.words.halt { self.mode = Mode::Ranks; if let Some(f) = self.frame.as_mut() { f.speed = 0.0; f.goal = Some(f.s); } }
            else if c == co.words.cover && co.cover_m > 0.0 { self.go_loose(obs, acts); }
            else if c == co.words.form { self.fall_in(acts); }
            else if self.drill().is_some_and(|d| d.commit == c) && obs.billet.formation == Formation::Column { self.on_commit(obs.t, acts); }
            else if self.drill().is_some_and(|d| d.rally == c) && obs.billet.formation == Formation::Column { self.on_rally(acts); }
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
        if self.square_command(obs, fr, anchor, commanded, acts) { return }
        // The culmination of an attack (`culminate`, docs/41): halt, recoil, come again, retire.
        if self.culminate(obs, fr, near, acts) { return }
        // The sally (`sally`, docs/41 §15.3): part of the body out at an enemy who harms it and
        // stands off.
        if self.sally_command(obs, fr, anchor, acts) { return }
        // The commanding officer commits his supports when the screen is held up or has won its
        // fight, and rallies them when the position in front is carried (`skirmish`).
        if self.commit(obs, fr, acts) { return }
        if self.rally(obs, acts) { return }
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
            Mode::Loose { .. } => {
                if self.form_under_threat(obs, near, acts) { return }
                // Fall in again once no round has come near him for reform_quiet_s.
                if obs.t - self.loose_since >= co.reform_quiet_s && obs.t - self.last_fire >= co.reform_quiet_s && !commanded {
                    self.downs_at_form = obs.belief.friends.iter().filter(|f| f.pos.dist_le(anchor, COVER_LOSS_R_M) && matches!(f.status, FriendStatus::Down | FriendStatus::Wounded)).count() as u32;
                    acts.push(self.say(co.words.form, obs));
                    self.fall_in(acts);
                    self.reason = "form: falls in";
                }
                return;
            }
            Mode::Ranks | Mode::Sally { .. } => {}
        }
        // A committed column whose enemy stands behind a wall it cannot climb: to cover and fire
        // (`skirmish`; Siborne's French at the hedge before the garden wall).
        if self.cannot_carry(obs, fr, anchor, &front, acts) { return }
        // Take cover (docs/07 §11 gap 2): men falling round him to a fire he cannot close with,
        // and cover within reach of the head of his company: out of the ranks to it. His own
        // judgement, before a superior's words (the captain's eye).
        if co.cover_m > 0.0 && !self.charged && near > co.close_fire_m && obs.t - self.last_fire < 10.0 {
            let r = COVER_LOSS_R_M;
            let (mut seen, mut down) = (0u32, 0u32);
            for f in &obs.belief.friends {
                if !f.pos.dist_le(anchor, r) { continue }
                seen += 1;
                if matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) { down += 1; }
            }
            if seen > 0 && down as f64 >= co.cover_losses * seen as f64 && down > self.downs_at_form {
                let threat = front.iter().min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0).unwrap_or(anchor + V2::from_angle(fr.facing) * 100.0);
                if obs.map.cover_near(anchor, threat, co.cover_m).is_some_and(|c| c.dist(anchor) <= co.cover_m) {
                    acts.push(self.say(co.words.cover, obs));
                    self.go_loose(obs, acts);
                    self.reason = "take cover";
                    return;
                }
            }
        }
        // A support behind its screen halts and waits (`skirmish`).
        if self.support(obs, fr, acts) { return }
        // The advance: the charge step within charge_pace_m.
        if commanded { return }
        if co.charge_pace_m > 0.0 && fr.speed > 0.0 && fr.speed < co.charge_m_s && near < co.charge_pace_m {
            acts.push(self.say(co.words.charge, obs));
            if let Some(f) = self.frame.as_mut() { f.speed = co.charge_m_s; }
            self.reason = "charge step";
            return;
        }
        // The charge from the halt, when the enemy is close and wavers.
        let barred = front.iter().min_by(|a, b| a.1.total_cmp(&b.1)).is_some_and(|x| barred(obs.map, anchor, x.0));
        if co.charge_m > 0.0 && !self.charged && near < co.charge_m && wavers && matches!(self.volley, Volley::Idle) && self.volleys > 0 && !barred {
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

    /// Report a recent sighting when the leader has finished giving any orders due this step.
    fn report_formation(&mut self, obs: &Observation, acts: &mut Vec<Act>) {
        let me = obs.me;
        if obs.belief.formations.is_empty() || obs.t - self.formation_report_at < rb_core::belief::FORMATION_MEMORY_S
            || !matches!(me.busy, Busy::Free) || me.speaking_until.is_some_and(|until| until > obs.t)
            || !matches!(self.mode, Mode::Ranks) || me.nerve != NerveState::Steady
            || acts.iter().any(|a| matches!(a, Act::Say { .. } | Act::Interrupt))
        {
            return;
        }
        let Some(to) = obs.billet.superior else { return };
        let seen = obs.belief.formations.iter().filter(|mark| {
            mark.reported_by.is_none() && mark.side != Some(me.side) && mark.observed_at > self.formation_report_at
                && obs.t - mark.observed_at <= 2.0
        }).min_by(|a, b| a.pos.dist(me.pos).total_cmp(&b.pos.dist(me.pos)));
        if let Some(mark) = seen {
            self.formation_report_at = obs.t;
            acts.push(Act::Say {
                channel: Channel::Voice { shout: true },
                to: Addressee::Person(to),
                content: Content::Report(rb_core::c2::Report::Formation(*mark)),
            });
        }
    }

    /// The drive's test (`drive_m`): an enemy on foot, up, seen in the last 2 s, ahead of the
    /// frame's front (from 2 m behind its line to `drive_m` beyond it) and within the company's
    /// half-front and a metre of its centre line.
    fn front_held(obs: &Observation, fr: &Frame, drive_m: f64, co: &CloseOrder) -> bool {
        let fwd = V2::from_angle(fr.facing);
        let anchor = fr.anchor0 + fwd * fr.s;
        let n = obs.billet.member_roles.iter().filter(|x| x.1 == Billet::Rifleman).count();
        let files = n.div_ceil(co.ranks(obs.billet.formation)).max(1);
        let half = 0.5 * files as f64 * co.file_m + 1.0;
        let side = obs.me.side;
        obs.belief.contacts.iter().any(|c| {
            if !c.side.is_some_and(|s| s != side) || c.down || c.mounted || obs.t - c.last_seen > 2.0 { return false }
            let r = c.pos - anchor;
            let along = r.dot(fwd);
            along >= -2.0 && along <= drive_m && r.cross(fwd).abs() <= half
        })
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

/// A stationary routed opponent can look as though he is cowering.
/// The ordinary drill excludes only an opponent visibly in flight.
fn surrender_cue(display: rb_core::ports::Display, ignore_cowering: bool) -> bool {
    use rb_core::ports::Display;
    match display {
        Display::Fleeing => false,
        Display::Cowering => !ignore_cowering,
        Display::None => true,
    }
}

#[test]
fn only_the_visible_cowering_cue_changes_in_the_experiment() {
    use rb_core::ports::Display;
    for exclude in [false, true] {
        assert!(!surrender_cue(Display::Fleeing, exclude));
        assert!(surrender_cue(Display::None, exclude));
        assert_eq!(surrender_cue(Display::Cowering, exclude), !exclude);
    }
}

impl Controller for Formed {
    fn kind(&self) -> &'static str { "close order" }
    fn reason(&self) -> &str { if let Some(f) = &self.foot { return f.reason() } self.reason }
    fn formation_state(&self) -> Option<&'static str> { if let Some(c) = &self.cav { return Some(c.state()) } if let Some(f) = &self.foot { return f.formation_state() } self.square_state(self.last_t).or_else(|| self.culminate_state()) }

    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        let me = obs.me;
        let mut acts = vec![];
        self.reason = "";
        // A man on a horse: the cavalry drill (docs/22).
        if let Some(d) = self.doc.cavalry.as_ref().filter(|_| me.mount.is_some()) {
            let roles: Vec<Billet> = obs.billet.member_roles.iter().map(|x| x.1).collect();
            let off = obs.billet.member_roles.iter().position(|x| x.0 == me.id).map_or(V2::ZERO, |i| d.places(&roles)[i]);
            let cav = self.cav.get_or_insert_with(|| Box::new(crate::cavalry::Rider::new(obs, off)));
            let acts = cav.step(&self.doc, self.role, off, obs);
            self.reason = cav.reason;
            return acts;
        }
        // On foot in an army that has a cavalry drill and no close-order drill: the open order.
        if self.doc.close_order.is_none() {
            let (role, doc) = (self.role, self.doc.clone());
            return self.foot.get_or_insert_with(|| Box::new(crate::Soldier::new(role, doc))).step(obs);
        }
        let (off, _ranks, rank) = self.place(obs);
        if self.frame.is_none() { self.init_frame(obs, off); }
        self.hear(obs);
        let co = self.co().clone();
        let dt = (obs.t - self.last_t).max(0.0);
        self.last_t = obs.t;

        // Routed: away from the enemy as fast as he can go; he gives himself up to an enemy on him.
        if me.nerve == NerveState::Broken {
            let side = me.side;
            let ignore_cowering = crate::util::on(&crate::util::IGNORE_COWERING_AT_SURRENDER);
            let close = obs.percepts.iter().any(|x| matches!(x, rb_core::ports::Percept::Saw { pos, side: Some(s), down: false, cues, .. }
                if *s != side && pos.dist(me.pos) < co.surrender_m && surrender_cue(cues.display, ignore_cowering)));
            if close { self.reason = "surrenders"; return vec![Act::Surrender] }
            let away = match self.frame { Some(f) => f.facing + std::f64::consts::PI, None => me.facing + std::f64::consts::PI };
            let away = obs.belief.threat_bearing.map_or(away, |b| b + std::f64::consts::PI);
            self.reason = "routed: runs";
            return vec![Act::Move { to: me.pos + V2::from_angle(away) * 60.0, pace: Pace::Rush }];
        }
        // Wounded: falls out of the ranks.
        if me.wounded || !me.capacities.can_walk() {
            self.reason = "wounded: falls out";
            if me.posture != Posture::Prone { return vec![Act::Stop, Act::Posture(Posture::Prone)] }
            return vec![];
        }
        // An officer over battalions (no men of the ranks under him directly): his orders.
        if Self::is_superior(obs) { return self.superior_step(obs) }
        if self.skirmisher(obs) { return self.skirmish_step(obs, acts) }

        // Words heard whose latency has run.
        let due: Vec<u8> = { let t = obs.t; let (d, keep): (Vec<_>, Vec<_>) = self.pending.iter().partition(|x| x.1 <= t); self.pending = keep; d.into_iter().map(|x| x.0).collect() };
        let Some(mut fr) = self.frame else { return acts };
        for w in due {
            if self.square_word(w, obs, &fr) { if self.sq.on.is_some() { fr.speed = 0.0; fr.goal = Some(fr.s); } continue }
            if self.culminate_word(w, &mut fr, obs.t, &mut acts) { continue }
            if self.sally_word(w, obs, &fr) { continue }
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
            } else if w == co.words.forward && !self.cu.retired {
                self.culminate_forward();
                fr.speed = co.ordinary_m_s;
                fr.goal = self.goal0(&fr);
            } else if w == co.words.fire_at_will {
                self.at_will = true;
            } else if w == co.words.cover && co.cover_m > 0.0 {
                if !matches!(self.mode, Mode::Loose { .. }) { self.go_loose(obs, &mut acts); fr.speed = 0.0; fr.goal = Some(fr.s); }
            } else if w == co.words.form {
                self.fall_in(&mut acts);
            } else if self.drill().is_some_and(|d| d.commit == w) && obs.billet.formation == Formation::Column {
                // Committed: in the ranks again and forward with the column.
                self.fall_in(&mut acts);
                self.sk.committed = true;
                self.note_commit(obs.t);
                fr.speed = co.ordinary_m_s;
                fr.goal = self.goal0(&fr);
            } else if let Some(b) = self.drill().filter(|d| d.close == w && obs.billet.formation == Formation::Column).map(|d| d.bound_m) {
                // A defending chain's support falls back a bound with it (`skirmish::support`).
                self.mode = Mode::Ranks;
                fr.speed = -co.quick_m_s;
                fr.goal = Some(fr.s - b);
            } else if self.drill().is_some_and(|d| d.rally == w) && obs.billet.formation == Formation::Column {
                // Rallied on the position carried: halt and fall in, a support again.
                self.on_rally(&mut acts);
                self.mode = Mode::Ranks;
                fr.speed = 0.0;
                fr.goal = Some(fr.s);
            } else if w == co.words.present || w == co.words.fire || w == co.words.make_ready {
                self.pending_fire(w, obs, &fr, rank, &mut acts);
            }
        }
        // The frame advances at his step to its goal (on a grade, at the pace men hold there:
        // `frame_slope`).
        if fr.speed > 0.0 {
            let k = if co.frame_slope { let fwd = V2::from_angle(fr.facing); slope_factor(obs.map.slope(fr.anchor0 + fwd * fr.s, fwd)) } else { 1.0 };
            fr.s += fr.speed * k * dt;
            if let Some(g) = fr.goal { if fr.s >= g { fr.s = g; fr.speed = 0.0; } }
        } else if fr.speed < 0.0 {
            // (falling back: `skirmish::support`)
            fr.s += fr.speed * dt;
            if let Some(g) = fr.goal { if fr.s <= g { fr.s = g; fr.speed = 0.0; } }
        }
        // The drive (`drive_m`, docs/41 §15.1): an assault at its objective with the enemy standing
        // at its front goes on at its step, up to `pursue_m` beyond the objective.
        if co.drive_m > 0.0 && fr.speed == 0.0 && matches!(self.mode, Mode::Ranks) && !self.charged && self.culminate_state().is_none()
            && self.sq.on.is_none() && matches!(Self::task(obs), Some(Task::Assault { .. })) {
            if let Some(g) = self.goal0(&fr) {
                if fr.s >= g - 1e-6 && fr.s < g + co.pursue_m && Self::front_held(obs, &fr, co.drive_m, &co) {
                    fr.s = (fr.s + co.ordinary_m_s * dt).min(g + co.pursue_m);
                    fr.goal = Some(fr.s);
                }
            }
        }
        self.frame = Some(fr);

        let leads = obs.billet.is_leader && matches!(self.role, Billet::PlatoonLeader | Billet::PlatoonSergeant | Billet::SquadLeader);
        if obs.percepts.iter().any(|x| matches!(x, rb_core::ports::Percept::NearMiss { .. } | rb_core::ports::Percept::Hit { .. })) { self.last_fire = obs.t; }
        if leads {
            self.command(obs, &fr, &mut acts);
            fr = self.frame.unwrap_or(fr);
            self.report_formation(obs, &mut acts);
        }
        if let Mode::Loose { .. } = self.mode {
            self.loose(obs, &fr, off, &mut acts);
            return acts;
        }
        if self.sq.on.is_some() {
            if leads { self.square_judge(obs, &fr); }
            return self.square_step(obs, &fr, off, acts);
        }
        if self.sq.placed { acts.push(Act::Square(false)); self.sq.placed = false; }

        // His place: in the frame, looking ahead along the advance.
        let fwd = V2::from_angle(fr.facing);
        let lead_s = if fr.speed > 0.0 { fr.speed * 1.5 } else { 0.0 };
        let mut s = fr.s + lead_s;
        if let Some(g) = fr.goal { s = s.min(g); }
        let mut slot = fr.anchor0 + fwd * s + off.rotate(fr.facing);
        if co.pass_m > 0.0 && fr.speed > 0.0 {
            if let Some(p) = self.pass_by_files(obs, &fr, off, slot - fwd * lead_s) { slot = p + fwd * lead_s; }
        }
        let gap = slot.dist(me.pos);

        // Out in a sally (`sally`): after the enemy, or back to his place.
        if let Mode::Sally { .. } = self.mode {
            self.sally_step(obs, slot, &mut acts);
            if let Mode::Sally { .. } = self.mode { return acts }
        }

        // In the charge: thrust at an enemy within reach, close with one just beyond.
        if let Mode::Charge { .. } = self.mode {
            if let Some((c, d)) = Self::front(obs, me.pos, me.facing).filter(|x| x.0.visible).min_by(|a, b| a.1.total_cmp(&b.1)) {
                if d < me.reach_m && reaches_past(obs, c.pos) && matches!(me.busy, Busy::Free) { self.reason = "thrusts"; acts.push(Act::Strike { at: c.key }); return acts }
                if d < 8.0 { self.reason = "closes with the bayonet"; acts.push(Act::March { to: c.pos, speed: co.charge_m_s }); return acts }
            }
        }
        // An enemy within reach: thrust at him (a column's charge reaching the line, a man
        // attacked in the ranks defends himself).
        if self.role == Billet::Rifleman {
            if let Some((c, d)) = Self::front(obs, me.pos, fr.facing).filter(|x| x.0.visible).min_by(|a, b| a.1.total_cmp(&b.1)) {
                if d < me.reach_m && reaches_past(obs, c.pos) && matches!(me.busy, Busy::Free) { self.reason = "thrusts"; acts.push(Act::Strike { at: c.key }); return acts }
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
    /// Passing an obstacle by files (`CloseOrder::pass_m`): his place while the way ahead of his
    /// own place `own` (in the frame now) is barred within `pass_m`, None when it is clear. He
    /// falls in behind the nearest file whose way is clear, on the side his own file stands
    /// from the centre (the centre files part to either side), one body's depth further back
    /// for each file he moves across (the files obstructed double behind those beside them).
    fn pass_by_files(&self, obs: &Observation, fr: &Frame, off: V2, own: V2) -> Option<V2> {
        let co = self.co();
        let fwd = V2::from_angle(fr.facing);
        let ahead = fwd * co.pass_m;
        if !obs.map.rules.walls_block { return None }
        let half = 0.5 * co.file_m;
        // He moves up into his place only when the way to it from where he stands is clear too.
        if clear(obs.map, own - fwd * co.rank_m, own + ahead, half) && clear(obs.map, obs.me.pos, own, half) { return None }
        let left = fwd.perp();
        let ranks = co.ranks(obs.billet.formation) as f64;
        let side = if off.y >= 0.0 { 1.0 } else { -1.0 };
        for j in 1..=8 {
            for dir in [side, -side] {
                let lat = dir * j as f64 * co.file_m;
                let p = own + left * lat;
                if !clear(obs.map, p - fwd * co.rank_m, p + ahead, half) { continue }
                return Some(p - fwd * (ranks * co.rank_m * j as f64));
            }
        }
        None
    }
}

/// Can his thrust reach `to` past the friends he believes stand in its line (`SelfView::thrust_past`:
/// over the shoulder of the man in front, not through two men)? A friend is in the line within
/// 0.3 m of it (the kernel's `THRUST_LINE_M`).
pub(crate) fn reaches_past(obs: &Observation, to: V2) -> bool {
    let me = obs.me;
    if me.thrust_past == u32::MAX { return true }
    let d = to - me.pos;
    let l = d.len();
    if l < 1e-9 { return true }
    let u = d * (1.0 / l);
    let n = obs.belief.friends.iter().filter(|f| f.who != me.id && !matches!(f.status, FriendStatus::Down) && obs.t - f.at <= 5.0)
        .filter(|f| { let r = f.pos - me.pos; let a = r.dot(u); a > 0.1 && a < l - 0.1 && r.cross(u).abs() < 0.3 }).count() as u32;
    n <= me.thrust_past
}

/// The kernel's slope law for men on foot (rb-sim kernel `movement`: Tobler-style, normalised to
/// 1 on the flat; grade D): the share of his flat pace a man holds on `slope` (rise over run).
pub(crate) fn slope_factor(slope: f64) -> f64 { ((-3.5 * (slope + 0.05).abs()).exp() / (-0.175f64).exp()).min(1.0) }

/// Is the way from `a` to `b` clear for a man `half` m wide each side (no wall he cannot climb
/// across it, nor across the lines `half` either side of it)?
fn clear(map: &rb_core::terrain::Terrain, a: V2, b: V2, half: f64) -> bool {
    let d = b - a;
    if d.len() < 1e-9 { return true }
    let l = d.norm().perp() * half;
    !barred(map, a, b) && !barred(map, a + l, b + l) && !barred(map, a - l, b - l)
}

/// Is the way from `a` to `b` barred by a wall a man cannot climb (`Wall::climb_s`)? An officer
/// does not order a charge across it (docs/07 §11.8: the garden companies charged out round the
/// end of their wall).
fn barred(map: &rb_core::terrain::Terrain, a: V2, b: V2) -> bool {
    let mut out = false;
    map.for_walls_crossing(a, b, |_, w| {
        if out || w.climb_s().is_some() { return }
        let (d1, d2) = ((b - a).cross(w.a - a), (b - a).cross(w.b - a));
        let (d3, d4) = ((w.b - w.a).cross(a - w.a), (w.b - w.a).cross(b - w.a));
        out = d1 * d2 < 0.0 && d3 * d4 < 0.0;
    });
    out
}

/// Radius round the head of his company within which an officer counts the men he has seen fall
/// (the decision to take cover), m.
const COVER_LOSS_R_M: f64 = 40.0;

impl Formed {
    /// Out of the ranks for cover (the word `cover`): the frame halts where it is.
    fn go_loose(&mut self, obs: &Observation, acts: &mut Vec<Act>) {
        self.mode = Mode::Loose { spot: None };
        self.loose_since = obs.t;
        self.presented = None;
        if let Some(f) = self.frame.as_mut() { f.speed = 0.0; f.goal = Some(f.s); }
        acts.push(Act::Ranks(false));
    }

    /// Fall in again (the word `form`): back to his place in the halted frame.
    fn fall_in(&mut self, acts: &mut Vec<Act>) {
        if !matches!(self.mode, Mode::Loose { .. }) { return }
        self.mode = Mode::Ranks;
        self.presented = None;
        acts.push(Act::Ranks(true));
    }

    /// A man in loose order: to the cover nearest the place of his file spread out `loose_k`
    /// times (rear ranks a little behind), down behind it, and firing at will from it at the
    /// enemy he saw last (through a hedge too: the popping fire of Siborne's French at the
    /// garden wall); pinned or shaken, he stays down.
    fn loose(&mut self, obs: &Observation, fr: &Frame, off: V2, acts: &mut Vec<Act>) {
        let co = self.co().clone();
        let me = obs.me;
        let fwd = V2::from_angle(fr.facing);
        let range = co.fire_at_will_m.max(co.close_fire_m).max(self.doc.open_range_m(rb_core::data::WeaponClass::Rifle, false));
        let foe = Self::front(obs, me.pos, fr.facing).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(c, d)| (c.pos, d));
        let spot = match self.mode {
            Mode::Loose { spot: Some(s) } => s,
            _ => {
                let threat = foe.map_or(me.pos + fwd * 100.0, |x| x.0);
                let lateral = off.rotate(fr.facing) - fwd * off.x;
                let base = me.pos + lateral * (co.loose_k - 1.0);
                let back = (-off.x).max(0.0) * 0.7;
                let s = obs.map.cover_near(base, threat, co.cover_m)
                    .filter(|c| c.dist(me.pos) <= 1.5 * co.cover_m)
                    .map(|c| obs.map.clamp(c - fwd * back))
                    .unwrap_or(me.pos);
                self.mode = Mode::Loose { spot: Some(s) };
                s
            }
        };
        // Shaken, he will not go forward to it (the kernel refuses): down where he is.
        let spot = if matches!(me.nerve, NerveState::Shaken | NerveState::FallingBack) && (spot - me.pos).dot(fwd) > 2.0 {
            self.mode = Mode::Loose { spot: Some(me.pos) };
            me.pos
        } else { spot };
        let gap = spot.dist(me.pos);
        let fire_near = obs.t - self.last_fire < 10.0;
        if gap > 1.0 {
            acts.push(Act::Move { to: spot, pace: if fire_near { Pace::Rush } else { Pace::Quick } });
            self.reason = "loose order: to cover";
            return;
        }
        if me.moving_to.is_some() { acts.push(Act::Stop); }
        if rb_core::geom::angle_diff(me.facing, fr.facing).abs() > 0.3 && me.aiming.is_none() { acts.push(Act::Face(fr.facing)); }
        let steady = me.nerve == NerveState::Steady;
        // Behind cover, on one knee (to see and fire over it); with no wall, hedge or bank at
        // hand, or not steady, or under heavy fire, flat on the ground (docs/07 §11.8).
        let threat = foe.map_or(me.pos + fwd * 100.0, |x| x.0);
        let covered = obs.map.cover_near(me.pos, threat, 3.0).is_some();
        let down = !steady || me.suppression > 0.5 || !covered;
        let mut want = if down { Posture::Prone } else { Posture::Kneeling };
        self.reason = if steady { "loose order: in cover" } else { "loose order: down in cover" };
        if self.role == Billet::Rifleman && matches!(me.busy, Busy::Free) && steady {
            if me.stoppage { acts.push(Act::ClearStoppage); }
            else if me.loaded == 0 && me.spare > 0 { self.presented = None; acts.push(Act::Reload); want = Posture::Kneeling; self.reason = "loose order: loads"; }
            else if me.loaded > 0 {
                // His mark: the nearest enemy in front, seen in the last LOOSE_MARK_S (fired at
                // where he was seen when out of sight).
                // Fire heard in front whose side he cannot tell (the smoke and flashes of a line
                // in a wood) is the enemy's when no friend he knows of stands between (docs/07
                // §11.9: the screen fired at the smoke of the Nassauers' volleys).
                let enemy = |c: &Contact| c.side.is_some_and(|s| s != me.side)
                    || (c.side.is_none() && obs.t - c.last_fired < HEARD_MARK_S && !friend_between(obs, me.pos, c.pos));
                let mark = obs.belief.contacts.iter()
                    .filter(|c| enemy(c) && !c.down && obs.t - c.last_seen < LOOSE_MARK_S && c.pos.dist_le(me.pos, range))
                    .filter(|c| rb_core::geom::angle_diff((c.pos - me.pos).angle(), fr.facing).abs() < 1.22)
                    .min_by(|a, b| (!a.visible, a.pos.dist(me.pos)).partial_cmp(&(!b.visible, b.pos.dist(me.pos))).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|c| if c.visible { AimPoint::Contact(c.key) } else { AimPoint::Area(c.pos) });
                if let Some(m) = mark {
                    want = Posture::Kneeling;
                    if self.presented.is_none() || me.aiming.is_none() {
                        acts.push(Act::Aim(m)); self.presented = Some(m); self.reason = "loose order: presents";
                    } else if me.aim_since.is_some_and(|a| obs.t - a >= 1.5) && me.posture == Posture::Kneeling {
                        let m = self.presented.take().unwrap_or(m);
                        acts.push(Act::Fire { at: m, rounds: 1 });
                        self.reason = "loose order: fires";
                    }
                }
            }
        }
        // (Only when free: a posture change while he loads or changes posture would undo it, and
        // a man with no cover who knelt to fire went flat again before he could: docs/07 §11.9,
        // the screen that hardly fired.)
        if me.posture != want && matches!(me.busy, Busy::Free) { acts.push(Act::Posture(want)); }
    }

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
