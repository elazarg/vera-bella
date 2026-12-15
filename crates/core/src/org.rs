//! Organisation: units, billets, succession.
use crate::c2::{Order, SignalPlan};
use crate::{PersonId, Side, UnitId, V2};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Billet {
    PlatoonLeader, PlatoonSergeant, Guide, Messenger, Medic,
    SquadLeader, AsstSquadLeader, Scout, Rifleman, Grenadier,
    AutoRifleman, AsstAutoRifleman, AmmoBearer,
    MgGunner, MgAssistant, MgAmmo,
    /// A vehicle's crew, by seat (docs/14): its commander (leads the crew), gunner, loader,
    /// driver and bow gunner. Last, so the earlier billets keep their indices.
    Commander, Gunner, Loader, Driver, BowGunner,
    /// A combat engineer (pioneer, sapper; docs/20): breaches wire and mines with his kit. Last,
    /// so the earlier billets keep their indices.
    Engineer,
}
impl Billet {
    /// A vehicle crew billet (`Commander` .. `BowGunner`).
    pub fn is_crew(self) -> bool { (self as usize) >= Billet::Commander as usize && self != Billet::Engineer }
    /// Every billet, in declaration order (the index of a billet is `self as usize`).
    pub const ALL: [Billet; 22] = {
        use Billet::*;
        [PlatoonLeader, PlatoonSergeant, Guide, Messenger, Medic, SquadLeader, AsstSquadLeader, Scout, Rifleman, Grenadier, AutoRifleman, AsstAutoRifleman, AmmoBearer, MgGunner, MgAssistant, MgAmmo, Commander, Gunner, Loader, Driver, BowGunner, Engineer]
    };
    /// The role id used in era packs (the variant name).
    pub fn name(self) -> &'static str {
        use Billet::*;
        match self { PlatoonLeader => "PlatoonLeader", PlatoonSergeant => "PlatoonSergeant", Guide => "Guide", Messenger => "Messenger", Medic => "Medic", SquadLeader => "SquadLeader", AsstSquadLeader => "AsstSquadLeader", Scout => "Scout", Rifleman => "Rifleman", Grenadier => "Grenadier", AutoRifleman => "AutoRifleman", AsstAutoRifleman => "AsstAutoRifleman", AmmoBearer => "AmmoBearer", MgGunner => "MgGunner", MgAssistant => "MgAssistant", MgAmmo => "MgAmmo", Commander => "Commander", Gunner => "Gunner", Loader => "Loader", Driver => "Driver", BowGunner => "BowGunner", Engineer => "Engineer" }
    }
    /// The billet of a role id (exact variant name).
    pub fn from_name(s: &str) -> Option<Billet> { Billet::ALL.into_iter().find(|b| b.name() == s) }
    /// What the billet is, as the kernel and doctrine ask it (docs/06 step 3): the role table
    /// of the era pack in use (`org/roles.toml`, docs/06 step 5), installed with
    /// [`install_role_traits`] before any person is built.
    pub fn traits(self) -> BilletTraits {
        ROLE_TRAITS.get().expect("no role traits installed: load an era pack first (rb-data `install_roles`)")[self as usize]
    }
    /// Leads a unit, or is its second in command.
    pub fn is_leader(self) -> bool { self.traits().leader_echelon.is_some() }
    /// Fires a crew-served or automatic weapon (crew number 0).
    pub fn crew_served(self) -> bool { self.traits().crew_number == Some(0) }
    /// Seniority of the billet for settling conflicting claims in one decision step (higher
    /// wins; kernel arbitration). Leaders by echelon, then the rest.
    pub fn rank(self) -> u8 { self.traits().rank }
}

/// Role traits of the era pack in use, by billet index. Set once per process, before any
/// scenario is built (packs load before the run, docs/06 §3.1), so every run of a process sees
/// the same table.
static ROLE_TRAITS: std::sync::OnceLock<[BilletTraits; 22]> = std::sync::OnceLock::new();

/// Install the role traits (by billet index). A second call with the same table does nothing;
/// one with a different table is an error (one role table per process).
pub fn install_role_traits(t: [BilletTraits; 22]) -> Result<(), String> {
    let cur = ROLE_TRAITS.get_or_init(|| t);
    if *cur == t { Ok(()) } else { Err("a different role table is already installed in this process".into()) }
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
    /// A combat engineer: breaches obstacles with his kit (docs/20).
    pub engineer: bool,
    /// Seniority for settling conflicting claims (higher wins).
    pub rank: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Echelon { Team, Squad, Platoon, Company, Battalion }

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
    /// A formed body in close order (docs/07 §8): its men stand and fall together (rb-senses
    /// close-order nerve inputs). False for open-order units.
    pub close_order: bool,
    /// Its army among those of its side: 0 the side's own army (pack.toml `sides`), k > 0 the
    /// k-th allied army fighting beside it with a doctrine of its own (rb-sim `pack::Era::allies`;
    /// the Nassauers under Wellington, docs/07 §11.10). Chooses its men's doctrine.
    pub army: u8,
}
