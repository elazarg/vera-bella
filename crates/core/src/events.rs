//! The event log (P7): everything that happens, for replay, statistics and validation.
use crate::body::Region;
use crate::c2::{Addressee, Channel, Reception, Reply};
use crate::org::Fidelity;
use crate::person::NerveState;
use crate::{MsgId, PersonId, Time, UnitId, V2};

#[derive(Clone, Debug)]
pub enum Event {
    Shot { t: Time, shooter: PersonId, rounds: u32, from: V2, aim: V2 },
    Hit { t: Time, shooter: PersonId, victim: PersonId, region: Region, energy_j: f64, range_m: f64 },
    NearMiss { t: Time, shooter: PersonId, victim: PersonId, miss_m: f64 },
    Wounded { t: Time, who: PersonId, region: Region, ais: u8 },
    Incapacitated { t: Time, who: PersonId },
    Died { t: Time, who: PersonId },
    Grenade { t: Time, thrower: PersonId, at: V2 },
    Detonation { t: Time, at: V2 },
    Smoke { t: Time, thrower: PersonId, at: V2 },
    /// A transmission began. `to` its addressee; `order` the id of the order it carries, `re`
    /// the message a report answers (Ack, SayAgain, Unable); `dur_s` its length.
    MsgSent { t: Time, id: MsgId, sender: PersonId, channel: Channel, summary: String, to: Addressee, order: Option<u64>, re: Option<MsgId>, dur_s: f64 },
    /// A message reached `receiver` and was understood as `quality` (clear = full, partial,
    /// garbled). `addressed`: he was one of its intended receivers (else he overheard it).
    /// `reply`: for a reply, its kind as the receiver understood it (a garbled
    /// acknowledgement is heard as a request to repeat); None for anything else. Recorded only
    /// (no model reads it); `rb fingerprint` leaves it out of the digest.
    MsgReceived { t: Time, id: MsgId, receiver: PersonId, quality: Reception, addressed: bool, reply: Option<Reply> },
    MsgLost { t: Time, id: MsgId, receiver: Option<PersonId>, why: &'static str },
    /// The speaker broke off an utterance after saying `said` (0..1) of it; listeners get what
    /// was said so far (comms decides how much of it they understand).
    MsgInterrupted { t: Time, id: MsgId, sender: PersonId, said: f64 },
    /// Legacy: an order seen in received content at delivery. No longer logged (it fired for
    /// bystanders who rightly ignore overheard orders); see `OrderAdopted`.
    OrderAccepted { t: Time, who: PersonId, order: u64 },
    /// An order entered `who`'s belief (belief integration adopted it), from message `msg`.
    OrderAdopted { t: Time, who: PersonId, order: u64, msg: MsgId, task: String },
    /// A scenario order entered this holder's belief when its cue fired, without a message.
    OrderGivenOnCue { t: Time, who: PersonId, order: u64, task: String },
    /// The kernel refused an act (`act` names its kind) for the reason `why`.
    ActRefused { t: Time, who: PersonId, act: &'static str, why: &'static str },
    /// The controller's dominant reason changed (sampled at decisions; verbose logs only).
    Reason { t: Time, who: PersonId, why: String },
    /// The order the controller acts on changed (`Controller::active_order`; None: no order in
    /// force). Sampled at decisions; verbose logs only.
    ActiveOrder { t: Time, who: PersonId, order: Option<u64> },
    NerveChange { t: Time, who: PersonId, from: NerveState, to: NerveState },
    Detected { t: Time, observer: PersonId, target: PersonId, range_m: f64 },
    FidelityChange { t: Time, unit: UnitId, to: Fidelity },
    Succession { t: Time, unit: UnitId, new_leader: PersonId },
    /// Prisoner. A casualty taken by the enemy has a captor note immediately
    /// after this event. Act::Surrender has only the event itself.
    Surrendered { t: Time, who: PersonId },
    Note { t: Time, who: Option<PersonId>, text: String },
    /// One carrier lifts (`carrying = true`) or releases a casualty.
    CasualtyCarry { t: Time, carrier: PersonId, patient: PersonId, carrying: bool },
    /// Training field: the exercise umpire declared `who` a casualty (killed, or wounded with
    /// the wound logged next to it). Not a combat casualty: no shooter (rb-sim `drills`).
    UmpireCasualty { t: Time, who: PersonId, killed: bool },
    /// A mount of a vehicle fired (docs/14): which, what round, from where at what.
    PlatformShot { t: Time, platform: crate::platform::PlatformId, mount: u8, by: PersonId, round: &'static str, from: V2, aim: V2 },
    /// A round struck a vehicle: where (part and face), line-of-sight armour met against the
    /// round's penetration there, whether it perforated. The full record is in the platform's
    /// `hits`.
    PlatformHit { t: Time, platform: crate::platform::PlatformId, by: PersonId, round: &'static str, part: crate::platform::Part, face: crate::platform::Face, los_mm: f64, pen_mm: f64, perforated: bool, range_m: f64 },
    /// A vehicle's state changed: "mobility kill", "firepower kill", "burning", "destroyed",
    /// "knocked out", "breached <material>", "refined", "coarsened".
    PlatformState { t: Time, platform: crate::platform::PlatformId, what: String },
    Boarded { t: Time, who: PersonId, platform: crate::platform::PlatformId, slot: u8 },
    Dismounted { t: Time, who: PersonId, platform: crate::platform::PlatformId },
    /// A wall was damaged (structures, docs/14 §12): where, the state reached (1 holed,
    /// 2 breached, 3 collapsed) and the width opened, m.
    WallDamaged { t: Time, at: V2, state: u8, open_m: f64 },
    /// A vehicle drove over a man who could not get out of its way.
    RunOver { t: Time, platform: crate::platform::PlatformId, who: PersonId },
    /// A guided missile (docs/66): launched, its control lost ("control lost: <why>"), and how
    /// it ended ("hit", "miss", "ground", "wall"); `serial` its number in the run, `by` its
    /// operator, `at` where it was.
    Missile { t: Time, serial: u32, platform: crate::platform::PlatformId, by: PersonId, what: &'static str, at: crate::geom::V3 },
}

#[derive(Clone, Debug, Default)]
pub struct EventLog {
    pub events: Vec<Event>,
    /// Set false in batch runs that only need counters.
    pub verbose: bool,
}
impl EventLog {
    pub fn push(&mut self, e: Event) { self.events.push(e) }
}
