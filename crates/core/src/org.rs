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
    /// What the billet is, as the kernel and doctrine ask it (docs/06 step 3). The one place
    /// that names the 1944 billets; it becomes the role table of an era pack (docs/06 step 5).
    pub fn traits(self) -> BilletTraits {
        use Billet::*;
        let none = BilletTraits { leader_echelon: None, assistant_leader: false, hq: false, crew_number: None, assistant_to: None, fire_weight: 0, messenger: false, medic: false, scout: false, file_closer: false, rank: 1 };
        match self {
            PlatoonLeader => BilletTraits { leader_echelon: Some(Echelon::Platoon), hq: true, rank: 9, ..none },
            PlatoonSergeant => BilletTraits { leader_echelon: Some(Echelon::Platoon), assistant_leader: true, hq: true, rank: 8, ..none },
            Guide => BilletTraits { hq: true, file_closer: true, rank: 6, ..none },
            Messenger => BilletTraits { hq: true, messenger: true, ..none },
            Medic => BilletTraits { hq: true, medic: true, rank: 3, ..none },
            SquadLeader => BilletTraits { leader_echelon: Some(Echelon::Squad), hq: true, rank: 7, ..none },
            AsstSquadLeader => BilletTraits { leader_echelon: Some(Echelon::Squad), assistant_leader: true, rank: 5, ..none },
            Scout => BilletTraits { scout: true, ..none },
            Rifleman | Grenadier => none,
            AutoRifleman => BilletTraits { crew_number: Some(0), fire_weight: 1, ..none },
            AsstAutoRifleman => BilletTraits { crew_number: Some(1), assistant_to: Some(AutoRifleman), ..none },
            AmmoBearer => BilletTraits { crew_number: Some(2), assistant_to: Some(AutoRifleman), ..none },
            MgGunner => BilletTraits { crew_number: Some(0), fire_weight: 2, ..none },
            MgAssistant => BilletTraits { crew_number: Some(1), assistant_to: Some(MgGunner), ..none },
            MgAmmo => BilletTraits { crew_number: Some(2), assistant_to: Some(MgGunner), ..none },
        }
    }
    /// Leads a unit, or is its second in command.
    pub fn is_leader(self) -> bool { self.traits().leader_echelon.is_some() }
    /// Fires a crew-served or automatic weapon (crew number 0).
    pub fn crew_served(self) -> bool { self.traits().crew_number == Some(0) }
    /// Seniority of the billet for settling conflicting claims in one decision step (higher
    /// wins; kernel arbitration). Leaders by echelon, then the rest.
    pub fn rank(self) -> u8 { self.traits().rank }
}

/// Capability tags of a billet: what it does, not what an army calls it (docs/06 step 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BilletTraits {
    /// Leads a unit at this echelon, or is its second in command (`assistant_leader`).
    pub leader_echelon: Option<Echelon>,
    pub assistant_leader: bool,
    /// Belongs to a headquarters, outside the fire teams (leaders, runners, medics, guides).
    pub hq: bool,
    /// Crew of a crew-served or automatic weapon: 0 the gunner, 1 his assistant, 2 the
    /// ammunition bearer.
    pub crew_number: Option<u8>,
    /// For crew numbers 1 and up: the gunner's billet they serve.
    pub assistant_to: Option<Billet>,
    /// Weight of the billet's weapon in a squad's fire power as its leaders reckon it (0 none).
    pub fire_weight: u8,
    /// Carries messages for his leader.
    pub messenger: bool,
    /// Treats the wounded faster than a comrade giving buddy aid.
    pub medic: bool,
    /// Works ahead of his squad.
    pub scout: bool,
    /// Keeps the rear of the formation (the platoon guide).
    pub file_closer: bool,
    /// Seniority for settling conflicting claims (higher wins).
    pub rank: u8,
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
