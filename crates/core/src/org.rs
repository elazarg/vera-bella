//! Organisation: units, billets, succession.
use crate::c2::{Order, SignalPlan};
use crate::{PersonId, Side, UnitId, V2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Billet {
    PlatoonLeader, PlatoonSergeant, Guide, Messenger, Medic,
    SquadLeader, AsstSquadLeader, Scout, Rifleman, Grenadier,
    AutoRifleman, AsstAutoRifleman, AmmoBearer,
    MgGunner, MgAssistant, MgAmmo,
}
impl Billet {
    pub fn is_leader(self) -> bool { matches!(self, Billet::PlatoonLeader | Billet::PlatoonSergeant | Billet::SquadLeader | Billet::AsstSquadLeader) }
    pub fn crew_served(self) -> bool { matches!(self, Billet::AutoRifleman | Billet::MgGunner) }
    /// Seniority of the billet for settling conflicting claims in one decision step (higher
    /// wins; kernel arbitration). Leaders by echelon, then the rest.
    pub fn rank(self) -> u8 {
        match self {
            Billet::PlatoonLeader => 9, Billet::PlatoonSergeant => 8, Billet::SquadLeader => 7,
            Billet::Guide => 6, Billet::AsstSquadLeader => 5, Billet::Medic => 3,
            _ => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Echelon { Team, Squad, Platoon, Company }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formation { Column, File, Wedge, Line, Skirmish }

/// Which model currently simulates a unit (P9). Entity: each person individually.
/// Element: the unit moves as one body; per-person records are booked in closed form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fidelity { Entity, Element }

#[derive(Clone, Debug)]
pub struct ElementState {
    /// Position of the element's reference point (leader), m.
    pub pos: V2,
    pub heading: f64,
    pub dest: Option<V2>,
    /// Speed of the element, m/s.
    pub speed: f64,
}

#[derive(Clone, Debug)]
pub struct Unit {
    pub id: UnitId,
    pub name: String,
    pub side: Side,
    pub echelon: Echelon,
    pub parent: Option<UnitId>,
    pub children: Vec<UnitId>,
    /// Members in order of succession: the first able member is the leader.
    pub members: Vec<PersonId>,
    pub formation: Formation,
    /// Spacing between men, m.
    pub interval_m: f64,
    /// Orders in force for this unit, as its leader holds them.
    pub orders: Vec<Order>,
    pub signals: SignalPlan,
    /// Collective proficiency in drills 0..1 (trained together).
    pub proficiency: f64,
    /// Cohesion 0..1 (time together, shared hardship).
    pub cohesion: f64,
    pub fidelity: Fidelity,
    pub element: Option<ElementState>,
}
