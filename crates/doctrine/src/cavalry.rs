//! Horsemen in close order (docs/22 §4): a squadron dressed two deep, knee to knee, that
//! advances at the walk, takes the trot, the gallop and at the last the charge on its officer's
//! words, strikes with sabre or lance, pursues broken men, rallies behind and charges again when
//! its horses have their wind. Run by `close_order::Formed` for every man on a horse
//! (`SelfView::mount`); the drill is the doctrine's `[doctrine.<id>.cavalry]` table (`Drill`).
//!
//! Nothing here decides an outcome. Whether a charge goes home is the horses' (rb-sim kernel
//! `cavalry`): a horse refuses a solid front of standing, facing men and rides over men who are
//! not one; whether men stand is their nerve (rb-senses `cavalry_fear`); what a horse can still
//! do is its wind (physique). The officer acts on what he sees (P3): the enemy in front, his own
//! horse's wind, his men refusing round him.
use crate::util::on;
use crate::DoctrineParams;
use rb_core::belief::{Contact, FriendStatus};
use rb_core::c2::{Addressee, Channel, Content, Task};
use rb_core::control::{Act, AimPoint, Controller, Observation};
use rb_core::mount::{Gait, HorseAct};
use rb_core::org::Billet;
use rb_core::person::{Busy, NerveState, Pace, Posture};
use rb_core::ports::{Display, Percept};
use rb_core::rng::{tag, Rng};
use rb_core::{PersonId, Time, V2};
use std::sync::Arc;

/// Switches for the mounted rules of docs/22 §10 (agent H1): 1 on, 0 off, each off until measured.
pub static CAV_CONFORM: rb_core::data::Tunable = rb_core::data::Tunable::new("CAV_CONFORM", 0.0, "1", rb_core::data::Grade::T,
    "docs/22 §10.1: a horseman conforms his pace and line to the guide he sees (his squadron leader, else the nearest troop officer or sergeant), the word of command only for what sight cannot say (off until measured)");
pub static CAV_DISMOUNT: rb_core::data::Tunable = rb_core::data::Tunable::new("CAV_DISMOUNT", 0.0, "1", rb_core::data::Grade::T,
    "docs/22 §10.3: mounted riflemen dismount on their leader's word (`[doctrine.<id>.cavalry.dismount]`), one in four holds the horses and leads them back, the rest fight on foot under the army's foot doctrine (off until measured)");
pub static CAV_JUMP: rb_core::data::Tunable = rb_core::data::Tunable::new("CAV_JUMP", 0.0, "1", rb_core::data::Grade::T,
    "docs/22 §10.4: a horse jumps a cut or parapet within its jump at the canter or faster (a fall drawn), refuses a wider or higher one or any at a slower pace (rb-sim kernel `cavalry`; off until measured)");
/// The switches of this module (rb-doctrine `tunables`).
pub fn tunables() -> Vec<&'static rb_core::data::Tunable> { vec![&CAV_CONFORM, &CAV_DISMOUNT, &CAV_JUMP] }
/// Is one of this module's switches on (for rb-sim's kernel, which reads `CAV_JUMP`)?
pub fn switch_on(t: &rb_core::data::Tunable) -> bool { on(t) }

/// The cavalry drill of a doctrine (`[doctrine.<id>.cavalry]`; every field a pack Param).
#[derive(Clone, Debug, PartialEq)]
pub struct Drill {
    /// Front of one file (a horse and the space to its neighbour), and front rank to rear rank, m.
    pub file_m: f64,
    pub rank_m: f64,
    /// The officer leads this far ahead of the front rank, m.
    pub officer_ahead_m: f64,
    /// Distances to the enemy at which the officer takes the trot, the gallop and the charge, m.
    pub trot_m: f64,
    pub gallop_m: f64,
    pub charge_m: f64,
    /// The charge rides on this far past where the enemy stood, m.
    pub through_m: f64,
    /// Rally: this far back from where the charge ended, s to stand there at least, and the wind
    /// (W' used, 0..1) the officer waits for on his own horse before he charges again.
    pub rally_m: f64,
    pub rally_s: f64,
    pub recharge_fatigue: f64,
    /// Charges the officer leads before he stays rallied.
    pub max_charges: u32,
    /// A trooper rides after a fleeing man this close, m, and the officer sounds the rally after
    /// this long in the mêlée or pursuit, s.
    pub pursue_m: f64,
    pub melee_s: f64,
    /// A trooper fires his pistol or carbine at a man this close, m (refused, or in the mêlée).
    pub pistol_m: f64,
    /// The guide (docs/22 §4): under an assault order the squadron inclines onto the nearest
    /// enemy body its officer sees ahead within `guide_cone_rad` of its front (half-angle, rad)
    /// and within `trot_m`; men `guide_gap_m` or more apart across the front are two bodies.
    pub guide_cone_rad: f64,
    pub guide_gap_m: f64,
    /// The steepest incline (each horse's line off the squadron's front, rad) at the walk and
    /// trot, and at the gallop and the charge, where the files keep their dressing only on a
    /// shallow oblique.
    pub incline_rad: f64,
    pub charge_incline_rad: f64,
    pub words: Words,
    /// The outpost duty (`[doctrine.<id>.cavalry.vedette]`, docs/30): a post of horsemen holding
    /// a place, watching, counting and sending its reports back by a mounted orderly. None: no
    /// such duty in this doctrine (the posts of other packs stand as squadrons).
    pub vedette: Option<Vedette>,
    /// Dismounted action (`[doctrine.<id>.cavalry.dismount]`, docs/22 §10.3): mounted riflemen,
    /// dragoons, a commando, horse archers who get off to fight. None: this army's horsemen fight
    /// in the saddle. Read only with `CAV_DISMOUNT` on.
    pub dismount: Option<Dismount>,
}

/// Dismounted action of a mounted body (docs/22 §10.3, docs/22 §10.0): the leader gives the word
/// `word` when the enemy he believes nearest in front (or his objective) is within `at_m`; every
/// man gets off, but in each section of `hold_every` troopers (by roll order) the one at place
/// `holder` (0-based) stays in the saddle, takes the others' horses and leads them `led_back_m`
/// back from where they got off; the others fight on foot under the army's foot doctrine. On
/// `mount_word` the men go back to their horses and get on.
#[derive(Clone, Debug, PartialEq)]
pub struct Dismount {
    pub at_m: f64,
    pub hold_every: u32,
    pub holder: u32,
    pub led_back_m: f64,
    pub word: u8,
    pub mount_word: u8,
}

impl Dismount {
    fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<Dismount> {
        use rb_data::{read, Error};
        read::only(t, &["at_m", "hold_every", "holder", "led_back_m", "word", "mount_word"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let w = |k: &str| -> rb_data::Result<u8> { u8::try_from(read::int(t, k, ctx)?).map_err(|_| Error(format!("{ctx}.{k}: too large"))) };
        let d = Dismount { at_m: f("at_m")?, hold_every: f("hold_every")? as u32, holder: f("holder")? as u32, led_back_m: f("led_back_m")?, word: w("word")?, mount_word: w("mount_word")? };
        if d.hold_every == 0 || d.holder >= d.hold_every { return Err(Error(format!("{ctx}: hold_every at least 1 and holder below it"))) }
        if d.at_m < 0.0 || d.led_back_m < 0.0 { return Err(Error(format!("{ctx}: at_m and led_back_m not negative"))) }
        Ok(d)
    }
}

/// The outpost duty of a small mounted post (docs/30): what its corporal watches for, when he
/// sends a report and how his courier rides. True of a vedette of 1863, a hussar picket or a
/// reconnaissance troop alike; the numbers are the doctrine's.
#[derive(Clone, Debug, PartialEq)]
pub struct Vedette {
    /// Report at the first sighting (as soon as he can say which way it goes, or after
    /// `first_look_s`), rather than wait for the count.
    pub report_first: bool,
    pub first_look_s: f64,
    /// The count is complete when no new man has come into his sight for this long while he
    /// still sees the men he counted going on their way, s.
    pub complete_quiet_s: f64,
    /// He sends what he has at the latest this long after the first sighting, s.
    pub max_hold_s: f64,
    /// A further report when his count has grown by this fraction since the last he sent.
    pub change_frac: f64,
    /// The eye's error in a count of many men: the estimate is the men seen times exp(e), e drawn
    /// once per witness with this sd (a man who overcounts overcounts every time).
    pub count_sd: f64,
    /// The post falls back this far when an enemy is believed this close, m.
    pub withdraw_m: f64,
    pub retire_m: f64,
    /// The gait the courier is sent at.
    pub courier_gait: Gait,
}

impl Vedette {
    fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<Vedette> {
        use rb_data::{read, Error};
        read::only(t, &["report_first", "first_look_s", "complete_quiet_s", "max_hold_s", "change_frac", "count_sd", "withdraw_m", "retire_m", "courier_gait"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let courier_gait = match read::string(t, "courier_gait", ctx)? { "walk" => Gait::Walk, "trot" => Gait::Trot, "gallop" => Gait::Gallop, g => return Err(Error(format!("{ctx}.courier_gait: walk, trot or gallop, not {g:?}"))) };
        let v = Vedette { report_first: read::boolean(t, "report_first", ctx)?, first_look_s: f("first_look_s")?, complete_quiet_s: f("complete_quiet_s")?, max_hold_s: f("max_hold_s")?,
            change_frac: f("change_frac")?, count_sd: f("count_sd")?, withdraw_m: f("withdraw_m")?, retire_m: f("retire_m")?, courier_gait };
        if v.complete_quiet_s <= 0.0 || v.max_hold_s <= 0.0 || v.count_sd < 0.0 { return Err(Error(format!("{ctx}: complete_quiet_s and max_hold_s positive, count_sd not negative"))) }
        Ok(v)
    }
}

/// Words (trumpet calls) of the cavalry drill, carried as voice codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words { pub walk: u8, pub trot: u8, pub gallop: u8, pub charge: u8, pub halt: u8, pub rally: u8 }

impl Drill {
    pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<Drill> {
        use rb_data::{read, Error};
        read::only(t, &["file_m", "rank_m", "officer_ahead_m", "trot_m", "gallop_m", "charge_m", "through_m", "rally_m", "rally_s", "recharge_fatigue", "max_charges",
            "pursue_m", "melee_s", "pistol_m", "guide_cone_rad", "guide_gap_m", "incline_rad", "charge_incline_rad", "words", "vedette", "dismount"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let wt = read::table(t, "words", ctx)?;
        let wctx = format!("{ctx}.words");
        read::only(wt, &["walk", "trot", "gallop", "charge", "halt", "rally"], &wctx)?;
        let w = |k: &str| -> rb_data::Result<u8> { u8::try_from(read::int(wt, k, &wctx)?).map_err(|_| Error(format!("{wctx}.{k}: too large"))) };
        let d = Drill {
            file_m: f("file_m")?, rank_m: f("rank_m")?, officer_ahead_m: f("officer_ahead_m")?, trot_m: f("trot_m")?, gallop_m: f("gallop_m")?, charge_m: f("charge_m")?,
            through_m: f("through_m")?, rally_m: f("rally_m")?, rally_s: f("rally_s")?, recharge_fatigue: f("recharge_fatigue")?, max_charges: f("max_charges")? as u32,
            pursue_m: f("pursue_m")?, melee_s: f("melee_s")?, pistol_m: f("pistol_m")?,
            guide_cone_rad: f("guide_cone_rad")?, guide_gap_m: f("guide_gap_m")?, incline_rad: f("incline_rad")?, charge_incline_rad: f("charge_incline_rad")?,
            words: Words { walk: w("walk")?, trot: w("trot")?, gallop: w("gallop")?, charge: w("charge")?, halt: w("halt")?, rally: w("rally")? },
            vedette: if t.get("vedette").is_some() { Some(Vedette::from_table(read::table(t, "vedette", ctx)?, &format!("{ctx}.vedette"))?) } else { None },
            dismount: if t.get("dismount").is_some() { Some(Dismount::from_table(read::table(t, "dismount", ctx)?, &format!("{ctx}.dismount"))?) } else { None },
        };
        if let Some(dm) = &d.dismount {
            let ws = d.words;
            if [ws.walk, ws.trot, ws.gallop, ws.charge, ws.halt, ws.rally].iter().any(|c| *c == dm.word || *c == dm.mount_word) || dm.word == dm.mount_word { return Err(Error(format!("{ctx}.dismount: word and mount_word must differ from the drill's words and from each other"))) }
        }
        if !(d.charge_m < d.gallop_m && d.gallop_m < d.trot_m) { return Err(Error(format!("{ctx}: expected charge_m < gallop_m < trot_m"))) }
        if d.file_m <= 0.0 || d.rank_m <= 0.0 { return Err(Error(format!("{ctx}: file_m and rank_m must be positive"))) }
        if !(0.0..1.4).contains(&d.incline_rad) || !(0.0..1.4).contains(&d.charge_incline_rad) || !(0.0..1.57).contains(&d.guide_cone_rad) { return Err(Error(format!("{ctx}: guide_cone_rad, incline_rad and charge_incline_rad must be angles in [0, 1.4) rad"))) }
        Ok(d)
    }

    /// Place of each member of a squadron in its frame (x forward from the centre of the front
    /// rank, y to the left), m, by roll order: its commander ahead of the centre, the troopers
    /// by files of two from the right, the other officers and the sergeants (maréchaux des logis)
    /// at the flanks of the front rank and behind the rear rank, the trumpeter by the commander.
    pub fn places(&self, roles: &[Billet]) -> Vec<V2> {
        let n = roles.iter().filter(|r| **r == Billet::Rifleman).count();
        let files = n.div_ceil(2).max(1);
        let half = (files as f64 - 1.0) / 2.0;
        let (mut k, mut c, mut d) = (0usize, 0usize, 0usize);
        roles.iter().enumerate().map(|(i, r)| {
            if i == 0 { return V2::new(self.officer_ahead_m, 0.0) }
            match r {
                Billet::Rifleman => {
                    let (file, rank) = (k / 2, k % 2);
                    k += 1;
                    V2::new(-(rank as f64) * self.rank_m, (half - file as f64) * self.file_m)
                }
                Billet::Messenger => { d += 1; V2::new(self.officer_ahead_m - 1.0, 2.0 * d as f64) }
                _ => {
                    // Flank of the front rank (right, left), then behind the rear rank.
                    c += 1;
                    match c {
                        1 => V2::new(0.0, -(half + 1.0) * self.file_m),
                        2 => V2::new(0.0, (half + 1.0) * self.file_m),
                        j => V2::new(-2.0 * self.rank_m, ((j as f64 - 3.0) * 6.0 - half * self.file_m * 0.5).clamp(-half * self.file_m, half * self.file_m)),
                    }
                }
            }
        }).collect()
    }
}

/// What the squadron is doing, as this man understands it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// Formed, at the halt or advancing at the gait last ordered.
    Formed,
    /// The charge: from this frame distance; when it reached the enemy.
    Charge { from_s: f64, contact: Option<Time> },
    /// Rallying: the frame was put back; since this time.
    Rally { since: Time },
}

/// One horseman's state (in `close_order::Formed`).
#[derive(Clone, Debug)]
pub struct Rider {
    anchor0: V2,
    facing: f64,
    s: f64,
    speed: f64,
    goal: Option<f64>,
    pub phase: Phase,
    pending: Vec<(u8, Time)>,
    gait: Gait,
    /// Under an assault order (a move order never takes the gallop or charges).
    assault: bool,
    charges: u32,
    last_t: Time,
    pistol_aimed: Option<AimPoint>,
    rng_ctr: u64,
    pub reason: &'static str,
    /// The post's watch (a vedette post's leader, docs/30); None otherwise.
    watch: Option<Box<Watch>>,
    /// Conforming by sight (`CAV_CONFORM`): the frame's places (by roll order), the guide last
    /// seen (his place's index, when, where) and the pace read from him, m/s.
    places: Vec<V2>,
    conf: Option<(usize, Time, V2)>,
    conf_v: f64,
    /// Dismounted action (`CAV_DISMOUNT`): when the word to dismount came, the holder's last
    /// try to take the horses, where he leads them, a word to mount heard, and the man on foot.
    dis: Option<Time>,
    hold_try: Time,
    relayed: bool,
    back_to: Option<V2>,
    remount: bool,
    foot: Foot,
}

/// The open-order soldier a dismounted man becomes (the army's foot doctrine); not cloned with
/// the rider's drill state (a clone starts on foot afresh).
#[derive(Default)]
struct Foot(Option<Box<crate::Soldier>>);
impl Clone for Foot { fn clone(&self) -> Foot { Foot(None) } }
impl std::fmt::Debug for Foot { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "Foot({})", self.0.is_some()) } }

/// A man counted by a post's leader: first seen where and when, last seen where and when.
#[derive(Clone, Debug)]
struct Seen { key: rb_core::belief::ContactKey, first: (V2, Time), last: (V2, Time), mounted: bool }

/// What a post's leader has seen of an enemy body and what he has reported of it.
#[derive(Clone, Debug, Default)]
struct Watch {
    seen: Vec<Seen>,
    first: Option<Time>,
    /// When the last new man came into his count.
    last_new: Time,
    /// Reports sent: when, and the count in each.
    sent: Vec<(Time, u32)>,
    /// Orderlies sent off with a report (not to be sent again).
    used: Vec<rb_core::PersonId>,
    /// His eye's bias on a count (log factor), drawn once.
    bias: Option<f64>,
    /// The post fell back this many times.
    retired: u32,
}

/// The rally sounded to men who see no one in front a while after the charge, s.
const EMPTY_FRONT_S: f64 = 6.0;

impl Rider {
    pub fn new(obs: &Observation, off: V2) -> Rider {
        let p = obs.me.pos;
        let task = obs.belief.orders.iter().rev().find(|o| o.to == obs.billet.unit).map(|o| o.task.clone());
        let assault = matches!(task, Some(Task::Assault { .. }));
        let (anchor0, facing, goal) = match task {
            Some(Task::Assault { obj: to } | Task::Move { to, .. }) => {
                let mut f = (to - p).angle();
                let mut a = p;
                for _ in 0..4 { a = p - off.rotate(f); f = (to - a).angle(); }
                (a, f, Some(to.dist(a)))
            }
            Some(Task::Defend { pos, facing }) => (pos, facing, Some(0.0)),
            _ => (p - off.rotate(obs.me.facing), obs.me.facing, Some(0.0)),
        };
        Rider { anchor0, facing, s: 0.0, speed: 0.0, goal, phase: Phase::Formed, pending: vec![], gait: Gait::Halt, assault, charges: 0, last_t: obs.t, pistol_aimed: None, rng_ctr: 0, reason: "", watch: None,
            places: vec![], conf: None, conf_v: 0.0, dis: None, hold_try: -1e9, relayed: false, back_to: None, remount: false, foot: Foot(None) }
    }

    fn draw(&mut self, obs: &Observation) -> f64 {
        self.rng_ctr += 1;
        Rng::stream(obs.seed, &[tag::DOCTRINE, 0xCA, obs.me.id.0 as u64, self.rng_ctr]).f64()
    }

    fn say(code: u8, obs: &Observation) -> Act { Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Code(code) } }

    fn anchor(&self) -> V2 { self.anchor0 + V2::from_angle(self.facing) * self.s }

    /// Enemy men believed up in front of `from` (within 70 degrees of `facing`), with range.
    fn front<'a>(obs: &'a Observation, from: V2, facing: f64) -> impl Iterator<Item = (&'a Contact, f64)> + 'a {
        let side = obs.me.side;
        obs.belief.contacts.iter().filter(move |c| c.side.is_some_and(|s| s != side) && !c.down && obs.t - c.last_seen < 15.0)
            .filter_map(move |c| { let d = c.pos - from; (rb_core::geom::angle_diff(d.angle(), facing).abs() < 1.22).then_some((c, d.len())) })
    }

    /// Speed of a gait for this man's horse, m/s.
    fn gait_speed(obs: &Observation, g: Gait) -> f64 {
        let Some(m) = obs.me.mount else { return 0.0 };
        match g { Gait::Halt => 0.0, Gait::Walk => m.walk_m_s, Gait::Trot => m.trot_m_s, Gait::Canter | Gait::Gallop => m.gallop_m_s, }
    }

    /// Act on a word: the frame takes the gait, halts, or goes back to rally.
    fn on_word(&mut self, w: u8, d: &Drill, obs: &Observation) {
        let ws = d.words;
        if d.dismount.as_ref().is_some_and(|dm| dm.word == w) && on(&CAV_DISMOUNT) {
            // Halt: every man gets off where the line stands (`dismounting`).
            self.dis.get_or_insert(obs.t);
            self.speed = 0.0;
            self.goal = Some(self.s);
            self.gait = Gait::Halt;
            self.phase = Phase::Formed;
            return;
        }
        if w == ws.walk || w == ws.trot || w == ws.gallop {
            let g = if w == ws.walk { Gait::Walk } else if w == ws.trot { Gait::Trot } else { Gait::Gallop };
            self.gait = g;
            self.speed = Self::gait_speed(obs, g);
            if matches!(self.phase, Phase::Rally { .. }) { self.phase = Phase::Formed; }
        } else if w == ws.charge {
            self.gait = Gait::Gallop;
            self.speed = obs.me.mount.map_or(0.0, |m| m.charge_m_s);
            if !matches!(self.phase, Phase::Charge { .. }) { self.phase = Phase::Charge { from_s: self.s, contact: None }; }
            // The charge rides through: the goal is past the enemy.
            let a = self.anchor();
            let near = Self::front(obs, a, self.facing).map(|x| x.1).fold(f64::INFINITY, f64::min);
            self.goal = Some(if near.is_finite() { self.s + near + d.through_m } else { self.goal.unwrap_or(self.s) + d.through_m });
        } else if w == ws.halt {
            self.speed = 0.0;
            self.goal = Some(self.s);
            self.gait = Gait::Halt;
        } else if w == ws.rally {
            // Back `rally_m` from where the frame stands, facing the enemy again; the rally point
            // is each man's own reckoning of the frame (as the advance was).
            let back = (self.s - d.rally_m).max(-d.rally_m);
            self.anchor0 = self.anchor0 + V2::from_angle(self.facing) * back;
            self.s = 0.0;
            self.speed = 0.0;
            self.goal = Some(0.0);
            self.gait = Gait::Halt;
            self.phase = Phase::Rally { since: obs.t };
        }
    }

    /// The officer's decisions: the gait by the range of the enemy in front, the rally when the
    /// charge is spent, the next charge when the horses have their wind.
    fn command(&mut self, d: &Drill, obs: &Observation, acts: &mut Vec<Act>) {
        let me = obs.me;
        if me.speaking_until.is_some_and(|u| u > obs.t) { return }
        let Some(m) = me.mount else { return };
        let a = self.anchor();
        let near = Self::front(obs, a, self.facing).map(|x| x.1).fold(f64::INFINITY, f64::min);
        let ws = d.words;
        let word = |w: u8, why: &'static str, this: &mut Self, acts: &mut Vec<Act>| { acts.push(Self::say(w, obs)); this.on_word(w, d, obs); this.reason = why; };
        // Mounted riflemen (docs/22 §10.3): dismount within `at_m` of the enemy in front (or of
        // the objective when he sees none), before contact or in the charge.
        if let Some(dm) = d.dismount.as_ref().filter(|_| on(&CAV_DISMOUNT)) {
            let to_goal = self.goal.map_or(f64::INFINITY, |g| g - self.s);
            let reach = if matches!(self.phase, Phase::Charge { .. }) { near } else { near.min(to_goal) };
            if self.dis.is_none() && self.assault && m.mounted && reach <= dm.at_m && !matches!(self.phase, Phase::Rally { .. }) {
                return word(dm.word, "dismount!", self, acts);
            }
        }
        match self.phase {
            Phase::Formed => {
                // Only an advancing squadron (a goal ahead) takes up the pace.
                let advancing = self.goal.is_none_or(|g| g > self.s + 0.5) || near.is_finite() && self.speed > 0.0;
                if !advancing { return }
                // Under an assault order the enemy is where he was briefed to be (the goal) when
                // he cannot be seen (standing corn); a move order goes at the walk, the trot if far.
                let to_goal = self.goal.map_or(f64::INFINITY, |g| g - self.s);
                let want = if !self.assault { Some(if to_goal > d.trot_m { Gait::Trot } else { Gait::Walk }) } else {
                    let near = near.min(to_goal);
                    if near <= d.charge_m { None } else if near <= d.gallop_m { Some(Gait::Gallop) } else if near <= d.trot_m { Some(Gait::Trot) } else { Some(Gait::Walk) }
                };
                match want {
                    None if m.mounted => { self.charges += 1; word(ws.charge, "charge!", self, acts) }
                    Some(g) if g != self.gait => {
                        let w = match g { Gait::Walk => ws.walk, Gait::Trot => ws.trot, _ => ws.gallop };
                        word(w, match g { Gait::Walk => "walk", Gait::Trot => "trot", _ => "gallop" }, self, acts)
                    }
                    _ => {}
                }
            }
            Phase::Charge { from_s, contact } => {
                // Contact: an enemy within a few lengths of the front; spent: rode through or
                // past, nobody in front for a while, his own horse refused or blown, or the
                // mêlée has lasted its time.
                if contact.is_none() && near < 6.0 { self.phase = Phase::Charge { from_s, contact: Some(obs.t) }; }
                let since = match self.phase { Phase::Charge { contact: Some(c), .. } => obs.t - c, _ => 0.0 };
                let through = self.goal.is_some_and(|g| self.s >= g - 0.5);
                let empty = !near.is_finite() && self.s - from_s > 20.0;
                let refused = m.refusing;
                if through || empty && since > EMPTY_FRONT_S || refused && since > 2.0 || since > d.melee_s || !m.mounted {
                    word(ws.rally, "rally", self, acts);
                }
            }
            Phase::Rally { since } => {
                let rested = m.fatigue <= d.recharge_fatigue && obs.t - since >= d.rally_s;
                if rested && near.is_finite() && near < 2.0 * d.trot_m && self.charges < d.max_charges && m.mounted {
                    // Face the enemy afresh and go again.
                    if let Some((c, _)) = Self::front(obs, a, self.facing).min_by(|x, y| x.1.total_cmp(&y.1)) {
                        let f = (c.pos - a).angle();
                        self.anchor0 = a;
                        self.facing = f;
                        self.s = 0.0;
                        self.goal = Some(a.dist(c.pos) + d.through_m);
                    }
                    let g = if near <= d.gallop_m { ws.gallop } else if near <= d.trot_m { ws.trot } else { ws.walk };
                    word(g, "advances again", self, acts);
                    self.phase = Phase::Formed;
                }
            }
        }
    }

    /// One step of a man on a horse (or of a horseman whose horse is down).
    pub fn step(&mut self, doc: &Arc<DoctrineParams>, role: Billet, off: V2, obs: &Observation) -> Vec<Act> {
        let me = obs.me;
        let Some(d) = doc.cavalry.as_ref() else { return vec![] };
        let Some(m) = me.mount else { return vec![] };
        // Got off to fight on foot: the army's foot doctrine, until the word to mount.
        if let Some(dm) = d.dismount.as_ref().filter(|_| on(&CAV_DISMOUNT)) {
            if m.dismounted { return self.on_foot(dm, doc, role, obs) }
            if m.mounted && self.remount { self.remount = false; self.dis = None; self.back_to = None; self.relayed = false; self.foot = Foot(None); }
        }
        let mut acts = vec![];
        self.reason = "";
        let dt = (obs.t - self.last_t).max(0.0);
        self.last_t = obs.t;
        // Words heard (own side, own squadron or its parent), after his latency.
        for r in obs.inbox {
            let Content::Code(c) = r.understood else { continue };
            if r.msg.sender_side != me.side || r.msg.sender == me.id { continue }
            let mine = match r.msg.to { Addressee::Unit(u) => u == obs.billet.unit || Some(u) == obs.billet.parent_unit, Addressee::All => true, Addressee::Person(p) => p == me.id };
            if !mine { continue }
            let u = self.draw(obs);
            self.pending.push((c, r.at + doc.signal_latency(obs.billet.proficiency, u)));
        }
        let due: Vec<u8> = { let t = obs.t; let (dd, keep): (Vec<_>, Vec<_>) = self.pending.iter().partition(|x| x.1 <= t); self.pending = keep; dd.into_iter().map(|x| x.0).collect() };
        for w in due { self.on_word(w, d, obs); }
        // The pace and the line read from the guide he sees (docs/22 §10.1).
        if on(&CAV_CONFORM) && m.mounted && self.dis.is_none() { self.conform(d, role, obs, dt); }
        // The frame advances at the ordered gait to its goal.
        if self.speed > 0.0 {
            self.s += self.speed * dt;
            if let Some(g) = self.goal { if self.s >= g { self.s = g; self.speed = 0.0; if matches!(self.phase, Phase::Formed) { self.gait = Gait::Halt; } } }
        }

        // Broken: away at his horse's best.
        if me.nerve == NerveState::Broken {
            self.reason = "routed: gallops off";
            let away = obs.belief.threat_bearing.map_or(self.facing + std::f64::consts::PI, |b| b + std::f64::consts::PI);
            return vec![Act::March { to: me.pos + V2::from_angle(away) * 80.0, speed: m.charge_m_s }];
        }
        // Unhorsed: on foot, back to his own side (or pinned under his horse).
        if !m.mounted {
            if m.trapped { self.reason = "pinned under his horse"; return vec![] }
            if me.wounded || !me.capacities.can_walk() { self.reason = "unhorsed, hurt"; return if me.posture != Posture::Prone { vec![Act::Posture(Posture::Prone)] } else { vec![] } }
            self.reason = "unhorsed: makes for his own side";
            let mut v = vec![];
            if me.posture != Posture::Standing { v.push(Act::Posture(Posture::Standing)); }
            v.push(Act::Move { to: me.pos - V2::from_angle(self.facing) * 60.0, pace: Pace::Quick });
            return v;
        }
        if me.wounded && !me.capacities.can_walk() { self.reason = "wounded: rides to the rear"; return vec![Act::March { to: me.pos - V2::from_angle(self.facing) * 40.0, speed: m.trot_m_s }] }

        // A courier: to the man he carries the message to (docs/30).
        if me.carrying_message { return self.courier(d, obs) }
        // A post on outpost duty: watch, count, report, fall back before the enemy (docs/30).
        if let Some(v) = d.vedette.as_ref().filter(|_| !self.assault && obs.billet.subordinates.is_empty()) {
            self.outpost(v, obs, &mut acts);
        }
        // The word to dismount given: off the horses, the holders take them back (docs/22 §10.3).
        if let Some(dm) = d.dismount.as_ref().filter(|_| on(&CAV_DISMOUNT) && self.dis.is_some()) { return self.dismounting(dm, role, obs) }
        let leads = obs.billet.is_leader && matches!(role, Billet::PlatoonLeader | Billet::PlatoonSergeant);
        self.incline(d, obs, dt);
        if leads { self.command(d, obs, &mut acts); }

        let fwd = V2::from_angle(self.facing);
        // His blade: an enemy within reach.
        let close = Self::front(obs, me.pos, me.facing).chain(Self::behind(obs, me.pos)).filter(|x| x.0.visible).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((c, dist)) = close {
            if dist <= m.reach_m && matches!(me.busy, Busy::Free) { self.reason = "cuts"; acts.push(Act::Strike { at: c.key }); }
        }
        let fleeing = |obs: &Observation, from: V2, r: f64| obs.percepts.iter().filter_map(|x| match x {
            Percept::Saw { key, pos, side: Some(s), down: false, cues, .. } if *s != obs.me.side && cues.display == Display::Fleeing && pos.dist(from) < r => Some((*key, *pos, pos.dist(from))),
            _ => None,
        }).min_by(|a, b| a.2.total_cmp(&b.2));

        match self.phase {
            Phase::Charge { .. } => {
                // Pursue a fleeing man; ride at the man in front; round a refusal, the pistol.
                if let Some((_, pos, _)) = fleeing(obs, me.pos, d.pursue_m) {
                    if self.reason.is_empty() { self.reason = "pursues"; }
                    acts.push(Act::March { to: pos + (pos - me.pos).norm() * 2.0, speed: m.charge_m_s });
                    return acts;
                }
                if m.refusing {
                    // His horse will not go on: along the face, firing his pistol at it.
                    let side = if (me.id.0 % 2) == 0 { 1.0 } else { -1.0 };
                    let lat = V2::new(-fwd.y, fwd.x) * side;
                    acts.push(Act::March { to: me.pos + lat * 10.0 - fwd * 3.0, speed: m.trot_m_s });
                    self.pistol(d, obs, &mut acts);
                    if self.reason.is_empty() { self.reason = "refused: wheels along the face"; }
                    return acts;
                }
                if let Some((c, dist)) = Self::front(obs, me.pos, me.facing).filter(|x| x.0.visible).min_by(|a, b| a.1.total_cmp(&b.1)) {
                    if dist < 15.0 {
                        if self.reason.is_empty() { self.reason = "rides at him"; }
                        acts.push(Act::March { to: c.pos + (c.pos - me.pos).norm() * 3.0, speed: m.charge_m_s });
                        return acts;
                    }
                }
            }
            Phase::Rally { .. } | Phase::Formed => {
                if m.refusing || close.is_some_and(|x| x.1 < d.pistol_m) { self.pistol(d, obs, &mut acts); }
            }
        }
        // Keep his place: the slot ahead along the advance, at the frame's pace.
        let lead_s = if self.speed > 0.0 { self.speed * 1.0 } else { 0.0 };
        let mut s = self.s + lead_s;
        if let Some(g) = self.goal { s = s.min(g); }
        let slot = self.anchor0 + fwd * s + off.rotate(self.facing);
        let gap = slot.dist(me.pos);
        let pace = if self.speed > 0.0 { self.speed } else { m.walk_m_s };
        if gap > 0.5 {
            let speed = if gap > 3.0 { (pace * 1.2).max(m.trot_m_s).min(m.charge_m_s) } else { pace };
            acts.push(Act::March { to: slot, speed });
        } else if me.moving_to.is_some() && self.speed == 0.0 {
            acts.push(Act::Stop);
        }
        if gap <= 0.5 && rb_core::geom::angle_diff(me.facing, self.facing).abs() > 0.2 { acts.push(Act::Face(self.facing)); }
        if self.reason.is_empty() { self.reason = if self.speed > 0.0 { "rides in his place" } else { "stands in his place" }; }
        acts
    }

    /// Conforming (docs/22 §10.1, `CAV_CONFORM`): mounted troops keep their pace and line by the
    /// leader in front of them, not by the word alone (the regulations of docs/22 §10.0: the squadron
    /// leader leads, the men conform to him and to the directing troop; the trumpet and the word
    /// for what sight cannot say). A man who sees his guide (the squadron's leader; a trooper not
    /// seeing him, the nearest of his troop officers and sergeants he sees) sets his reckoning of
    /// the frame by where the guide is in it, and its pace by how fast the guide goes; a guide
    /// going faster than half-way from the gallop to the charge is the charge, and the man takes it
    /// as if he had heard it. In the formed advance only: once the charge is taken every man rides
    /// at the charge (CDR16 pars. 347-349, the charging gait; conforming there read the leader's pace a
    /// sighting late and held the line back: drill-cavalry-line at e0b09f4, the horse 13 s late at
    /// the 42nd); the leader conforms to no one.
    fn conform(&mut self, d: &Drill, role: Billet, obs: &Observation, dt: f64) {
        let Some(m) = obs.me.mount else { return };
        if dt <= 0.0 { return }
        if !matches!(self.phase, Phase::Formed) { self.conf = None; return }
        let roles = &obs.billet.member_roles;
        let me = obs.me.id;
        if roles.first().is_none_or(|x| x.0 == me) { return }
        if self.places.len() != roles.len() { let r: Vec<Billet> = roles.iter().map(|x| x.1).collect(); self.places = d.places(&r); }
        // (where he was seen and when: a mark is as old as the last sight of him)
        let seen = |who: PersonId| obs.belief.friends.iter().find(|f| f.who == who && obs.t - f.at <= 1.0 && f.status != FriendStatus::Down).map(|f| (f.pos, f.at));
        let trooper = matches!(role, Billet::Rifleman | Billet::Messenger);
        let guide = seen(roles[0].0).map(|p| (0usize, p)).or_else(|| if !trooper { None } else {
            roles.iter().enumerate().skip(1).filter(|(_, x)| x.0 != me && !matches!(x.1, Billet::Rifleman | Billet::Messenger))
                .filter_map(|(k, x)| seen(x.0).map(|p| (k, p))).min_by(|a, b| a.1 .0.dist(obs.me.pos).total_cmp(&b.1 .0.dist(obs.me.pos)))
        });
        let Some((k, (gp, at))) = guide else { self.conf = None; return };
        let fwd = V2::from_angle(self.facing);
        let sg = (gp - self.anchor0).dot(fwd) - self.places[k].x;
        match self.conf {
            Some((k0, t0, p0)) if k0 == k => {
                // A fresh sight of him at least 0.3 s after the last read: his pace between them.
                let dtt = at - t0;
                if dtt >= 0.3 {
                    let r = ((gp - p0).dot(fwd) / dtt).clamp(0.0, m.charge_m_s);
                    self.conf_v = 0.5 * self.conf_v + 0.5 * r;
                    self.conf = Some((k, at, gp));
                }
            }
            _ => { self.conf = Some((k, at, gp)); return }
        }
        let v = if self.conf_v < 0.3 { 0.0 } else { self.conf_v };
        // where he is now: where he was seen, carried on at his pace
        self.s = sg + v * (obs.t - at).max(0.0);
        if v > 0.0 { if let Some(g) = self.goal { if self.s > g - 1.0 { self.goal = Some(self.s + 2.0 * v + 1.0); } } }
        if self.assault && matches!(self.phase, Phase::Formed) && v > 0.5 * (m.gallop_m_s + m.charge_m_s) {
            self.on_word(d.words.charge, d, obs);
        }
        self.speed = v;
        self.gait = if v <= 0.0 { Gait::Halt } else if v < 0.5 * (m.walk_m_s + m.trot_m_s) { Gait::Walk } else if v < 0.5 * (m.trot_m_s + m.gallop_m_s) { Gait::Trot } else { Gait::Gallop };
        if self.reason.is_empty() { self.reason = "conforms to his guide"; }
    }

    /// After the word to dismount (docs/22 §10.3): a man pulls up and gets off; the holder of each
    /// section (by roll order) stays in the saddle, takes the horses of the others as they get off
    /// (for up to 30 s), then leads them `led_back_m` back from where he stood and holds them there.
    fn dismounting(&mut self, dm: &Dismount, role: Billet, obs: &Observation) -> Vec<Act> {
        let me = obs.me;
        let Some(m) = me.mount else { return vec![] };
        // The troop officers and sergeants pass the word on to their men (CDR16 par. 995: on a
        // call the chiefs of subdivisions give the command orally or by signal).
        if !self.relayed && !obs.billet.is_leader && !matches!(role, Billet::Rifleman | Billet::Messenger) && m.mounted && me.speaking_until.is_none_or(|u| u <= obs.t) {
            self.relayed = true;
            return vec![Self::say(dm.word, obs)];
        }
        let roles = &obs.billet.member_roles;
        let troopers: Vec<PersonId> = roles.iter().filter(|x| x.1 == Billet::Rifleman).map(|x| x.0).collect();
        let k = if role == Billet::Rifleman { troopers.iter().position(|p| *p == me.id) } else { None };
        let holder = k.filter(|k| *k as u32 % dm.hold_every == dm.holder);
        let Some(k) = holder else {
            if !m.mounted { return vec![] }
            if m.speed > 1.0 || me.moving_to.is_some() { self.reason = "dismount: pulls up"; return vec![Act::Stop] }
            if !matches!(me.busy, Busy::Free) { return vec![] }
            self.reason = "dismounts";
            return vec![Act::Dismount];
        };
        let at = self.dis.unwrap_or(obs.t);
        let g = k / dm.hold_every as usize;
        let mates: Vec<PersonId> = troopers.iter().enumerate().filter(|(j, p)| j / dm.hold_every as usize == g && **p != me.id).map(|x| *x.1).collect();
        if obs.t - at < 30.0 && (m.leading as usize) < mates.len() {
            self.reason = "horse-holder: takes the horses";
            if obs.t - self.hold_try >= 1.0 { self.hold_try = obs.t; let mut v = vec![Act::Stop]; v.extend(mates.iter().map(|p| Act::Horse(HorseAct::Hold(*p)))); return v }
            return if me.moving_to.is_some() { vec![Act::Stop] } else { vec![] };
        }
        let back = *self.back_to.get_or_insert(me.pos - V2::from_angle(self.facing) * dm.led_back_m);
        if me.pos.dist(back) > 3.0 { self.reason = "horse-holder: leads the horses back"; return vec![Act::March { to: back, speed: m.trot_m_s }] }
        self.reason = "horse-holder: holds the led horses";
        if me.moving_to.is_some() { vec![Act::Stop] } else if angle_off(me.facing, self.facing) > 0.3 { vec![Act::Face(self.facing)] } else { vec![] }
    }

    /// A man got off to fight on foot (docs/22 §10.3): the army's foot doctrine fights him; on the
    /// word to mount he goes back to his horse and gets on.
    fn on_foot(&mut self, dm: &Dismount, doc: &Arc<DoctrineParams>, role: Billet, obs: &Observation) -> Vec<Act> {
        let me = obs.me;
        let Some(m) = me.mount else { return vec![] };
        for r in obs.inbox {
            if matches!(r.understood, Content::Code(c) if c == dm.mount_word) && r.msg.sender_side == me.side && r.msg.sender != me.id { self.remount = true; }
        }
        if self.remount && me.nerve != NerveState::Broken {
            if me.pos.dist(m.horse_at) <= 1.8 {
                self.reason = "mounts";
                return if matches!(me.busy, Busy::Free) { vec![Act::Horse(HorseAct::Mount)] } else { vec![] };
            }
            self.reason = "back to his horse";
            return vec![Act::Move { to: m.horse_at, pace: Pace::Rush }];
        }
        let soldier = self.foot.0.get_or_insert_with(|| Box::new(crate::Soldier::new(role, doc.clone())));
        let acts = soldier.step(obs);
        self.reason = "fights on foot";
        acts
    }

    /// The guide (docs/22 §4): under an assault order, while advancing or in the charge and
    /// before the front is among the enemy, the frame inclines (moves obliquely, its front kept
    /// parallel) so that it strikes the nearest enemy body seen ahead, no faster than the gait's
    /// incline allows. The officer guides on what he sees; a trooper guides on his officer (whom
    /// he sees ahead of the squadron's centre), or, not seeing him, on what he sees himself.
    /// Nothing seen: the lane is kept.
    fn incline(&mut self, d: &Drill, obs: &Observation, dt: f64) {
        if !self.assault || self.speed <= 0.0 || dt <= 0.0 || d.incline_rad <= 0.0 { return }
        match self.phase { Phase::Formed => {}, Phase::Charge { contact: None, .. } => {}, _ => return }
        let a = self.anchor();
        // Among them already: each man rides at the man in front of him (`step`).
        if Self::front(obs, a, self.facing).any(|x| x.1 < 15.0) { return }
        let left = V2::from_angle(self.facing).perp();
        let me = obs.me.id;
        let officer = obs.billet.unit_leader.filter(|l| *l != me && obs.billet.member_roles.first().is_some_and(|x| x.0 == *l));
        let seen = officer.and_then(|l| obs.belief.friends.iter().find(|f| f.who == l && obs.t - f.at <= 1.0 && f.status != rb_core::belief::FriendStatus::Down));
        let (shift, dead) = match seen {
            Some(f) => ((f.pos - a).dot(left), 1.0),
            None => match Self::guide(d, obs, a, self.facing) { Some(c) => (c, 0.5), None => return },
        };
        if shift.abs() < dead { return }
        let inc = if matches!(self.phase, Phase::Charge { .. }) || self.gait >= Gait::Gallop { d.charge_incline_rad } else { d.incline_rad };
        let most = self.speed * inc.tan() * dt;
        self.anchor0 = self.anchor0 + left * shift.clamp(-most, most);
        if self.reason.is_empty() { self.reason = if shift > 0.0 { "inclines left" } else { "inclines right" }; }
    }

    /// How far across its front (m, to the left positive) the squadron's centre at `a` should
    /// move to strike the nearest enemy body believed ahead (within `guide_cone_rad` of `facing`
    /// and `trot_m`): the body is the men within `guide_gap_m` of one another, grown from the
    /// nearest; a body narrower than the front is struck at its middle, a wider one with the
    /// least move that puts the whole front on it; never closer than two files to friends abreast.
    /// None when no one is seen there.
    fn guide(d: &Drill, obs: &Observation, a: V2, facing: f64) -> Option<f64> {
        let side = obs.me.side;
        let fwd = V2::from_angle(facing);
        let left = fwd.perp();
        let pts: Vec<V2> = obs.belief.contacts.iter()
            .filter(|c| c.side.is_some_and(|s| s != side) && !c.down && obs.t - c.last_seen < 15.0)
            .filter(|c| { let v = c.pos - a; v.len() <= d.trot_m && rb_core::geom::angle_diff(v.angle(), facing).abs() < d.guide_cone_rad })
            .map(|c| c.pos).collect();
        let near = pts.iter().map(|p| (*p - a).dot(fwd)).fold(f64::INFINITY, f64::min);
        if !near.is_finite() { return None }
        let first = pts.iter().position(|p| (*p - a).dot(fwd) == near)?;
        let mut body = vec![false; pts.len()];
        body[first] = true;
        let mut todo = vec![first];
        while let Some(i) = todo.pop() {
            for (j, q) in pts.iter().enumerate() {
                if !body[j] && q.dist_le(pts[i], d.guide_gap_m) { body[j] = true; todo.push(j); }
            }
        }
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for (p, _) in pts.iter().zip(&body).filter(|x| *x.1) { let y = (*p - a).dot(left); lo = lo.min(y); hi = hi.max(y); }
        let n = obs.billet.member_roles.iter().filter(|x| x.1 == Billet::Rifleman).count();
        let h = (n.div_ceil(2).max(1) as f64 - 1.0) / 2.0 * d.file_m;
        let want = if hi - lo <= 2.0 * h { (lo + hi) / 2.0 } else { 0.0f64.clamp(lo + h, hi - h) };
        // Not into the squadron (or any friends) abreast: the front keeps an interval of two
        // files from friends of other units seen beside it in the last few seconds.
        let (mut room_l, mut room_r) = (f64::INFINITY, f64::INFINITY);
        let gap = 2.0 * d.file_m;
        for f in obs.belief.friends.iter().filter(|f| obs.t - f.at < 5.0 && f.status != rb_core::belief::FriendStatus::Down && !obs.billet.unit_members.contains(&f.who)) {
            let v = f.pos - a;
            if v.dot(fwd).abs() > 15.0 { continue }
            let y = v.dot(left);
            if y > h { room_l = room_l.min(y - h - gap); } else if y < -h { room_r = room_r.min(-y - h - gap); }
        }
        Some(want.clamp(-room_r.max(0.0), room_l.max(0.0)))
    }

    /// Enemy men believed up close round him on any side (the mêlée), with range.
    fn behind<'a>(obs: &'a Observation, from: V2) -> impl Iterator<Item = (&'a Contact, f64)> + 'a {
        let side = obs.me.side;
        obs.belief.contacts.iter().filter(move |c| c.side.is_some_and(|s| s != side) && !c.down && obs.t - c.last_seen < 3.0 && c.pos.dist_le(from, 3.0)).map(move |c| (c, c.pos.dist(from)))
    }

    /// His pistol or carbine at the nearest enemy within `pistol_m`: present, then fire.
    fn pistol(&mut self, d: &Drill, obs: &Observation, acts: &mut Vec<Act>) {
        let me = obs.me;
        if !matches!(me.busy, Busy::Free) || me.loaded == 0 || acts.iter().any(|a| matches!(a, Act::Strike { .. })) { return }
        let Some((c, _)) = Self::front(obs, me.pos, me.facing).chain(Self::behind(obs, me.pos)).filter(|x| x.0.visible && x.1 <= d.pistol_m).min_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        if self.pistol_aimed.is_none() || me.aiming.is_none() { acts.push(Act::Aim(AimPoint::Contact(c.key))); self.pistol_aimed = Some(AimPoint::Contact(c.key)); self.reason = "presents his pistol"; }
        else if me.aim_since.is_some_and(|a| obs.t - a >= 0.7) { acts.push(Act::Fire { at: self.pistol_aimed.take().unwrap(), rounds: 1 }); self.reason = "fires his pistol"; }
    }

    /// A courier rides to the man he carries a message to, at the doctrine's courier gait (the
    /// horse gives what its wind allows: rb-sim kernel `cavalry`), straight to where he believes
    /// him to be. The kernel hands the message over within 3 m.
    fn courier(&mut self, d: &Drill, obs: &Observation) -> Vec<Act> {
        let me = obs.me;
        let Some(m) = me.mount else { return vec![] };
        let gait = d.vedette.as_ref().map_or(Gait::Gallop, |v| v.courier_gait);
        let dest = me.carry_to.and_then(|p| obs.belief.friend(p)).map(|f| f.pos);
        let Some(dest) = dest else { self.reason = "courier: does not know where to find him"; return vec![] };
        if me.pos.dist(dest) <= 1.5 { self.reason = "courier: hands over the report"; return if me.moving_to.is_some() { vec![Act::Stop] } else { vec![] } }
        self.reason = match gait { Gait::Gallop => "courier: gallops back with the report", Gait::Trot => "courier: trots back with the report", _ => "courier: rides back with the report" };
        vec![Act::March { to: dest, speed: Self::gait_speed(obs, gait).max(m.walk_m_s) }]
    }

    /// Outpost duty (docs/30). Every man of the post falls back `retire_m` (his frame moved
    /// toward his own side) when he believes an enemy within `withdraw_m`. Its leader counts the
    /// enemy he has seen (each man he has had in sight once), works out which way they go, and
    /// sends his report by one of his orderlies to his superior: at the first sighting if the
    /// doctrine says so, when no new man has come in sight for `complete_quiet_s` (the end has
    /// gone by), when his count has grown by `change_frac` since his last report, and at the
    /// latest `max_hold_s` after the first sighting.
    fn outpost(&mut self, v: &Vedette, obs: &Observation, acts: &mut Vec<Act>) {
        let me = obs.me;
        let t = obs.t;
        let side = me.side;
        let enemy = |c: &&Contact| c.side.is_none_or(|s| s != side) && !c.heard_only;
        // Fall back before him: when he is within `withdraw_m` of the post's place, the place goes
        // `retire_m` back toward his own side (so the next bound waits until he comes on again).
        let anchor = self.anchor();
        let near = obs.belief.contacts.iter().filter(enemy).filter(|c| t - c.last_seen < 15.0 && !c.down).map(|c| c.pos.dist(anchor)).fold(f64::INFINITY, f64::min);
        let w = self.watch.get_or_insert_with(Default::default);
        // A report the kernel refused (the orderly not within call, busy): not sent after all.
        if me.refused.iter().any(|(a, _)| matches!(a, Act::Say { channel: Channel::Runner { .. }, .. })) { w.sent.pop(); w.used.pop(); }
        if near < v.withdraw_m && v.retire_m > 0.0 {
            let back = obs.billet.superior.and_then(|p| obs.belief.friend(p)).map(|f| (f.pos - anchor).norm()).unwrap_or(V2::from_angle(self.facing + std::f64::consts::PI));
            self.anchor0 = self.anchor0 + back * v.retire_m;
            w.retired += 1;
            self.reason = "vedette: falls back before the enemy";
        }
        if !obs.billet.is_leader { return }
        // His count: every enemy man he has had in sight.
        for c in obs.belief.contacts.iter().filter(enemy).filter(|c| matches!(c.source, rb_core::belief::ContactSource::Seen) && c.last_seen >= t - 1.0) {
            match w.seen.iter_mut().find(|s| s.key == c.key) {
                Some(s) => { s.last = (c.pos, c.last_seen); s.mounted |= c.mounted; }
                None => { w.seen.push(Seen { key: c.key, first: (c.pos, c.last_seen), last: (c.pos, c.last_seen), mounted: c.mounted }); w.last_new = t; w.first.get_or_insert(t); }
            }
        }
        let Some(first) = w.first else { return };
        let n = w.seen.len() as u32;
        // Which way: the mean move of the men he has followed for a while.
        let (mut mv, mut k) = (V2::ZERO, 0);
        for s in &w.seen { if s.last.1 - s.first.1 >= 10.0 && s.first.0.dist(s.last.0) >= 5.0 { mv = mv + (s.last.0 - s.first.0); k += 1; } }
        let heading = (k > 0 && mv.len() > 1e-6).then(|| mv.angle());
        let last_sent = w.sent.last().map(|x| x.1);
        // The end has gone by: no new man for `complete_quiet_s` while he still has the men he
        // counted in sight and has seen which way they go. Lost to sight, he cannot tell a gap
        // or a fold of the ground from the end of the column.
        let watching = w.seen.iter().any(|s| t - s.last.1 <= 10.0);
        let quiet = t - w.last_new >= v.complete_quiet_s && watching && heading.is_some();
        let why = if last_sent.is_none() && v.report_first && (heading.is_some() || t - first >= v.first_look_s) { Some("vedette: reports the first sighting") }
            else if last_sent.is_none() && quiet { Some("vedette: reports the full count") }
            else if last_sent.is_none() && t - first >= v.max_hold_s { Some("vedette: reports what he has (held long enough)") }
            else if last_sent.is_some_and(|c| quiet && n as f64 >= (1.0 + v.change_frac) * c as f64) { Some("vedette: reports the fuller count") }
            else { None };
        let Some(why) = why else { return };
        if me.speaking_until.is_some_and(|u| u > t) || !matches!(me.busy, Busy::Free) || acts.iter().any(|a| matches!(a, Act::Say { .. })) { return }
        let Some(to) = obs.billet.superior else { return };
        // An orderly of the post at hand (seen near him, not already sent).
        let courier = obs.billet.member_roles.iter().filter(|x| x.1 == Billet::Messenger && !w.used.contains(&x.0))
            .find(|x| obs.belief.friend(x.0).is_some_and(|f| t - f.at <= 5.0 && f.pos.dist(me.pos) <= 35.0 && !matches!(f.status, rb_core::belief::FriendStatus::Down | rb_core::belief::FriendStatus::Wounded)))
            .map(|x| x.0);
        let Some(courier) = courier else { return };
        let bias = *w.bias.get_or_insert_with(|| Rng::stream(obs.seed, &[tag::DOCTRINE, 0xCB, me.id.0 as u64]).gauss(0.0, v.count_sd));
        let count = ((n as f64) * bias.exp()).round().max(1.0) as u32;
        let mounted = ((w.seen.iter().filter(|s| s.mounted).count() as f64) * bias.exp()).round() as u32;
        let recent: Vec<&Seen> = w.seen.iter().filter(|s| s.last.1 >= t - 60.0).collect();
        let pts: Vec<V2> = if recent.is_empty() { w.seen.iter().map(|s| s.last.0).collect() } else { recent.iter().map(|s| s.last.0).collect() };
        let at = pts.iter().fold(V2::ZERO, |a, p| a + *p) * (1.0 / pts.len() as f64);
        let err_m = (pts.iter().map(|p| p.dist(at).powi(2)).sum::<f64>() / pts.len() as f64).sqrt().max(10.0);
        let head = match heading { Some(h) => { let f = V2::from_angle(h); pts.iter().copied().max_by(|a, b| a.dot(f).total_cmp(&b.dot(f))).unwrap_or(at) } None => at };
        let observed_at = w.seen.iter().map(|s| s.last.1).fold(f64::NEG_INFINITY, f64::max);
        let s = rb_core::belief::Sighting { witness: me.id, sender: me.id, at, err_m, head, count, mounted, heading, first_seen: first, observed_at, complete: quiet, received_at: t };
        acts.push(Act::Say { channel: Channel::Runner { messenger: courier }, to: Addressee::Person(to), content: Content::Report(rb_core::c2::Report::Sighting(s)) });
        w.used.push(courier);
        w.sent.push((t, n));
        self.reason = why;
    }

    /// Unit formation state for the replay.
    pub fn state(&self) -> &'static str {
        if self.dis.is_some() { return "dismounted" }
        match self.phase { Phase::Charge { .. } => "charge", Phase::Rally { .. } => "rally", Phase::Formed => match self.gait { Gait::Halt => "halted", Gait::Walk => "walk", Gait::Trot => "trot", _ => "gallop" } }
    }
}

fn angle_off(a: f64, b: f64) -> f64 { rb_core::geom::angle_diff(a, b).abs() }
