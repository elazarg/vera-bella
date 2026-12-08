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
}

#[derive(Clone, Debug, PartialEq)]
pub enum Trigger { Now, OnCode(u8), AtTime(Time) }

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
}

#[derive(Clone, Debug, PartialEq)]
pub enum Report {
    Contact { at: V2, count: u32, side: Option<Side>, observed_at: Time },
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
}

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    Order(Order),
    Report(Report),
    Command(Command),
    /// A pre-arranged code whose meaning is in the receiver's signal plan.
    Code(u8),
}
impl Content {
    /// Approximate number of words needed to say this aloud (sets voice duration and loss).
    pub fn words(&self) -> u32 {
        match self { Content::Order(_) => 40, Content::Report(Report::Contact { .. }) => 12, Content::Report(_) => 5, Content::Command(_) => 2, Content::Code(_) => 1 }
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Addressee { Person(PersonId), Unit(UnitId), All }

#[derive(Clone, Debug, PartialEq)]
pub struct Message {
    pub id: MsgId,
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

#[derive(Clone, Debug, PartialEq)]
pub struct Received {
    pub msg: Message,
    pub at: Time,
    pub quality: Reception,
    /// Content as understood (may differ from msg.content if garbled or partial).
    pub understood: Content,
}

/// Pre-arranged meanings of codes on low-bandwidth channels (whistle, hand signals, flares).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignalPlan {
    pub whistle: Vec<(u8, Command)>,
}
impl SignalPlan {
    pub fn whistle_meaning(&self, code: u8) -> Option<Command> { self.whistle.iter().find(|(c, _)| *c == code).map(|x| x.1) }
    pub fn whistle_code(&self, cmd: Command) -> Option<u8> { self.whistle.iter().find(|(_, c)| *c == cmd).map(|x| x.0) }
}
