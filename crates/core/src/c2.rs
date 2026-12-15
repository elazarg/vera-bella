//! Command and control objects: orders, reports, messages, signal plans.
use crate::org::Formation;
use crate::person::Pace;
use crate::{MsgId, PersonId, Side, Time, UnitId, V2};

#[derive(Clone, Debug, PartialEq)]
pub enum Task {
    /// Move to a point in a formation.
    Move { to: V2, formation: Formation, pace: Pace },
    Halt,
    /// Occupy a position and hold it, facing a direction (radians).
    Defend { pos: V2, facing: f64 },
    /// Occupy a position and suppress the target area.
    SupportByFire { pos: V2, target: V2 },
    /// Close with and take the objective by fire and movement.
    Assault { obj: V2 },
    /// Fire on an area without moving.
    Suppress { target: V2 },
    /// Fall back to a point.
    Withdraw { to: V2 },
    /// Gather at a point.
    Rally { at: V2 },
    /// Give a pre-arranged signal for `cmd` once (a flare if the signal plan has one for it,
    /// else the whistle) when the order's trigger is met: "on reaching the road, fire a green
    /// flare" (docs/16 §2.3). Never the order in force: it is held beside it and re-armed by
    /// every new order the holder adopts.
    Signal { cmd: Command },
    /// Give a word of command of the close-order drill (`line`, `square`, `halt`, ...; the
    /// names of rb-doctrine `CloseOrder`) by voice to the units under the holder, once, when the
    /// order's trigger is met: a superior's order to the formed bodies under him (docs/22 §6,
    /// the Prince of Orange ordering the 69th into line). Like `Signal`, never the order in
    /// force.
    Word { word: &'static str },
}

impl Task {
    /// Short description for logs, e.g. "Move to (230, 300)".
    pub fn describe(&self) -> String {
        let p = |v: &V2| format!("({:.0}, {:.0})", v.x, v.y);
        match self {
            Task::Move { to, .. } => format!("Move to {}", p(to)),
            Task::Halt => "Halt".into(),
            Task::Defend { pos, .. } => format!("Defend at {}", p(pos)),
            Task::SupportByFire { pos, target } => format!("Support by fire from {} on {}", p(pos), p(target)),
            Task::Assault { obj } => format!("Assault {}", p(obj)),
            Task::Suppress { target } => format!("Suppress {}", p(target)),
            Task::Withdraw { to } => format!("Withdraw to {}", p(to)),
            Task::Rally { at } => format!("Rally at {}", p(at)),
            Task::Signal { cmd } => format!("Signal {cmd:?}"),
            Task::Word { word } => format!("Word {word:?}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Trigger {
    Now,
    OnCode(u8),
    AtTime(Time),
    /// On reaching a phase line (docs/16 §2.3): in force once the holder believes a man of
    /// `unit` (himself, his leader, a comrade of it, or its leader if it is under him) is on or
    /// past the line `a`→`b`. The far side is the left of `a`→`b` (scenario files are oriented
    /// for the author: the side away from the unit's start).
    OnLine { unit: UnitId, a: V2, b: V2 },
}

/// Within this of a phase line counts as on it, m (a line on the map is a road, a hedge, a
/// stream: a man is on it when he is at it; grade D).
pub const PHASE_LINE_M: f64 = 5.0;

impl Trigger {
    /// Is `p` on or past the phase line `a`→`b` (its far side the left of `a`→`b`)?
    pub fn past_line(a: V2, b: V2, p: V2) -> bool {
        let d = b - a;
        let len = d.len().max(1e-9);
        // signed distance, positive on the far (left) side
        let s = d.cross(p - a) / len;
        // (the line is taken as unbounded: a phase line runs across the unit's whole zone)
        s >= -PHASE_LINE_M
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub id: u64,
    pub issuer: PersonId,
    pub to: UnitId,
    pub task: Task,
    pub trigger: Trigger,
    /// Fire control: may the unit open fire on its own initiative?
    pub fire_at_will: bool,
    pub issued_at: Time,
}

/// Short drill commands that fit in a shout, a whistle code or a hand signal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    GetDown,
    FollowMe,
    OpenFire,
    CeaseFire,
    /// Advance (get up and go forward).
    Advance,
    FallBack,
    Rally,
    /// Shift or lift supporting fire.
    ShiftFire,
    /// Direct attention/fire at a bearing (radians) — "enemy, half right!".
    Enemy { bearing: f64 },
    /// Attention to me / come here.
    OnMe,
    /// "Grenade!" / "Fire in the hole!": shouted by a man as he throws a hand grenade, with the
    /// point it is thrown at (listeners see the throw and know where it goes). Comrades keep clear
    /// of the burst until it has gone off (FM 21-100, 1941; FM 23-30, 1944, hand grenades;
    /// grade C).
    Grenade { at: V2 },
    /// "Grenade!" shouted by a man who has seen or heard an enemy grenade come down at `at`:
    /// the warning of FM 21-100 (1941) and FM 23-30 (1944) that sends those near it flat or out
    /// of the bay (grade C for the practice; the wording is the same shout as a thrower's).
    Incoming { at: V2 },
    /// Arm-and-hand signal or shout to take up a formation on the move (FM 21-100, 1941, and
    /// FM 22-5: column, wedge, as skirmishers; H.Dv. 130/2a: Reihe, Schützenkette).
    Formation(Formation),
    /// "Halt!" (arm raised): stop where you are, take a knee, watch your sector.
    Halt,
    /// "Forward!" (arm swung forward): resume the movement in the formation in force.
    Forward,
    /// The rate element of a fire order ("slow fire", "rapid fire"; docs/42 §31, docs/31 §11):
    /// the men who hear it keep to it until a new rate is ordered, or until the enemy is at close
    /// quarters, where every man fires at will.
    FireRate(FireRate),
    /// The range element of a fire order: "sights N" (IDR 1911 ¶249 "announces the sight
    /// setting"; Schv 1909 §§147-148; docs/42 §29): the men set their sights to N m and keep
    /// them until a new setting is ordered (docs/31 §13, `I9_SIGHT`). 0: the battle sight.
    Sight(u32),
}

/// The named rates of fire of the manuals (docs/42 §31): the deliberate or slow rate that a
/// fight is carried on at, and the rapid rate for moments (to cover a rush, to meet an assault).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireRate {
    Slow,
    Rapid,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Report {
    /// Enemy at `at` as the sender believes, with his own 1-sd error radius (RMS) for it, m:
    /// "enemy MG in the hedge 200 yards half right" and "fire from somewhere over there" are
    /// different reports.
    Contact { at: V2, err_m: f64, count: u32, side: Option<Side>, observed_at: Time },
    Formation(crate::belief::FormationMark),
    /// A statement about a particular place. The speaker may be quoting someone.
    Place(crate::belief::places::PlaceClaim),
    Position { at: V2 },
    InPosition,
    Complete,
    Casualties { wounded: u32, killed: u32 },
    /// Fraction of basic load remaining.
    Ammo { fraction: f64 },
    Pinned,
    Ack(MsgId),
    Unable(MsgId),
    SayAgain(MsgId),
    /// "Medic!" / "I'm hit".
    Wounded,
    /// Enemy armour or an anti-tank weapon at `at` (a tank, a gun, a Panzerschreck): the warning
    /// infantry and tanks gave each other (docs/15). `key` is the vehicle's contact key when it
    /// is one (rb-core `platform::key_platform`), so the receiver merges it with what he knows.
    Armour { key: Option<crate::belief::ContactKey>, at: V2, observed_at: Time },
    /// "I have command of `unit`": a successor's report to his superior when he takes over
    /// (FM 7-10, 1944: the next in command takes over and reports it; grade C). The only way a
    /// superior out of sight learns of a succession below him (docs/01 P3; review 938cc52 §1).
    Command { unit: crate::UnitId },
    /// "Mines!": ground the sender believes mined, within `r_m` of `at` (docs/20 §4).
    Mines { at: V2, r_m: f64 },
    /// "Lane open" / "gap here": a lane through mines or wire from `a` to `b` (docs/20 §4).
    Lane { a: V2, b: V2, half_w: f64 },
    /// An enemy body seen by a witness, with his count, its arm, where and which way, and when
    /// (docs/30): a scout's report.
    Sighting(crate::belief::Sighting),
}

/// Words of a scout's spoken report (docs/30): "enemy infantry, about three hundred, on the pike at
/// the creek, marching east, at half past seven", ~25 words (~10 s to brief a courier at 2.5 words a
/// second). Grade D: an estimate of the five points a report was to give (what, how many, where,
/// which way, when: Mahan 1863, Outpost, memory).
pub const SIGHTING_WORDS: u32 = 25;

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Order(Order),
    Report(Report),
    Command(Command),
    /// A pre-arranged code whose meaning is in the receiver's signal plan.
    Code(u8),
}
impl Content {
    /// Id of the order carried, if any.
    pub fn order_id(&self) -> Option<u64> { if let Content::Order(o) = self { Some(o.id) } else { None } }
    /// The message this content answers (acknowledgement, request to repeat, unable), if any.
    pub fn answers(&self) -> Option<MsgId> {
        match self { Content::Report(Report::Ack(m) | Report::SayAgain(m) | Report::Unable(m)) => Some(*m), _ => None }
    }
    /// The kind of reply this content is (acknowledgement, unable, request to repeat), if any.
    pub fn reply(&self) -> Option<Reply> {
        match self { Content::Report(Report::Ack(_)) => Some(Reply::Ack), Content::Report(Report::Unable(_)) => Some(Reply::Unable), Content::Report(Report::SayAgain(_)) => Some(Reply::SayAgain), _ => None }
    }
    /// Approximate number of words needed to say this aloud (sets voice duration and loss).
    /// A voice order in combat is a short fragmentary order, ~10–20 words ("Second squad, move
    /// to the hedge corner, two hundred yards, now"); a full five-paragraph order belongs to a
    /// briefing before contact (FM 7-10, 1942, combat orders; grade D: the word count is an
    /// estimate). 15 words: ~6 s spoken, ~7.5 s shouted. A warning of an enemy grenade is the one
    /// word "Grenade!".
    pub fn words(&self) -> u32 {
        // "Jo saw the doorway blocked at noon" or "The doorway is blocked".
        // Exercise assumption, including the cost of naming a source and time.
        if let Content::Report(Report::Place(claim)) = self {
            return if claim.source.is_some() { 7 } else { 4 };
        }
        match self { Content::Order(_) => 15,Content::Report(Report::Contact { .. } | Report::Armour { .. } | Report::Formation(_)) => 12, Content::Report(Report::Mines { .. }) => 1, Content::Report(Report::Sighting(_)) => SIGHTING_WORDS, Content::Report(_) => 5, Content::Command(Command::Incoming { .. }) => 1, Content::Command(_) => 2, Content::Code(_) => 1 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// Spoken (shout = raised voice).
    Voice { shout: bool },
    Whistle,
    HandSignal,
    /// Carried by a messenger.
    Runner { messenger: PersonId },
    /// A radio set on a net (docs/15): the tank net (SCR-508/528/538, Fu 5) or an infantry set
    /// (SCR-536, SCR-300, Torn.Fu). Only men with a set on the net receive it.
    Radio { net: Net },
    /// At a vehicle: the infantry telephone on its hull (`phone`), or a man on the hull banging
    /// on the turret and shouting through the hatch.
    Vehicle { platform: crate::platform::PlatformId, phone: bool },
    /// Target indication by tracer or a smoke round fired at the target: seen, not heard.
    Indicate,
    /// A signal flare (Leuchtpatrone, star cluster) fired by a leader: a code seen by everyone
    /// who looks that way, friend and enemy, out to a kilometre or more; its meaning is in the
    /// signal plan (`SignalPlan::flare`). Carries `Content::Code` only.
    Flare,
}

/// Radio nets (docs/15): the sets of tanks and of infantry were on different bands in 1944.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Net { Tank, Infantry }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Addressee { Person(PersonId), Unit(UnitId), All }

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    /// Global handle for events and replies.
    pub id: MsgId,
    /// Zero-based count of previous transmissions started by this sender.
    pub sequence: u64,
    pub sender: PersonId,
    pub sender_side: Side,
    pub channel: Channel,
    pub to: Addressee,
    pub content: Content,
    pub emitted_at: Time,
    pub origin: V2,
    /// Time to transmit, s.
    pub duration_s: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reception { Clear, Partial, Garbled }

/// A reply to a message (`Report::Ack`, `Unable`, `SayAgain`) without the id it answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply { Ack, Unable, SayAgain }
impl Reply {
    /// Lower-case name used in replay files and `rb trace` (`ack`, `unable`, `sayagain`).
    pub fn name(self) -> &'static str { match self { Reply::Ack => "ack", Reply::Unable => "unable", Reply::SayAgain => "sayagain" } }
}

/// Internal delivery for perception and observer logging. Controllers receive only a
/// [Receipt], even when the original would explain a misunderstanding.
#[derive(Clone, Debug, PartialEq)]
pub struct Received {
    pub msg: Message,
    pub at: Time,
    pub quality: Reception,
    /// Content as understood (may differ from msg.content if garbled or partial).
    pub understood: Content,
}

/// Addressing and timing the current model treats as recognizable. Keep this list
/// explicit so adding a field to Message never gives controllers new information.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MessageHeader {
    pub id: MsgId,
    pub sender: PersonId,
    pub sender_side: Side,
    pub channel: Channel,
    pub to: Addressee,
    pub emitted_at: Time,
}

/// One listener's account. A position must come from a percept, a report or memory.
#[derive(Clone, Debug, PartialEq)]
pub struct Receipt {
    pub msg: MessageHeader,
    pub at: Time,
    pub quality: Reception,
    pub understood: Content,
}

impl Received {
    pub fn receipt(&self) -> Receipt {
        let Message { id, sender, sender_side, channel, to, emitted_at, .. } = self.msg;
        Receipt {
            msg: MessageHeader { id, sender, sender_side, channel, to, emitted_at },
            at: self.at, quality: self.quality, understood: self.understood.clone(),
        }
    }
}

/// Pre-arranged meanings of codes on low-bandwidth channels (whistle, hand signals, flares).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignalPlan {
    pub whistle: Vec<(u8, Command)>,
    /// Flare codes (colours) and their meanings, for the whole force (docs/16 §2.3). Their codes
    /// are distinct from the whistle's (checked when the pack is read).
    pub flare: Vec<(u8, Command)>,
}
impl SignalPlan {
    pub fn whistle_meaning(&self, code: u8) -> Option<Command> { self.whistle.iter().find(|(c, _)| *c == code).map(|x| x.1) }
    pub fn whistle_code(&self, cmd: Command) -> Option<u8> { self.whistle.iter().find(|(_, c)| *c == cmd).map(|x| x.0) }
    pub fn flare_meaning(&self, code: u8) -> Option<Command> { self.flare.iter().find(|(c, _)| *c == code).map(|x| x.1) }
    pub fn flare_code(&self, cmd: Command) -> Option<u8> { self.flare.iter().find(|(_, c)| *c == cmd).map(|x| x.0) }
}
