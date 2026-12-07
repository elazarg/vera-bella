//! The event log (P7): everything that happens, for replay, statistics and validation.
use crate::body::Region;
use crate::c2::{Channel, Reception};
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
    MsgSent { t: Time, id: MsgId, sender: PersonId, channel: Channel, summary: String },
    MsgReceived { t: Time, id: MsgId, receiver: PersonId, quality: Reception },
    MsgLost { t: Time, id: MsgId, receiver: Option<PersonId>, why: &'static str },
    OrderAccepted { t: Time, who: PersonId, order: u64 },
    ActRefused { t: Time, who: PersonId, why: &'static str },
    NerveChange { t: Time, who: PersonId, from: NerveState, to: NerveState },
    Detected { t: Time, observer: PersonId, target: PersonId, range_m: f64 },
    FidelityChange { t: Time, unit: UnitId, to: Fidelity },
    Succession { t: Time, unit: UnitId, new_leader: PersonId },
    Note { t: Time, who: Option<PersonId>, text: String },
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
