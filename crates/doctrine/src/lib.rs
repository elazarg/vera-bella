//! rb-doctrine: AI controllers for 1944 infantry (framework sections 6, 9; platoon doc 3.7).
//!
//! Controllers only ever see an [`Observation`] and answer with [`Act`]s (P3). One controller
//! type, [`Soldier`], is composed of behaviour layers, each its own struct:
//!
//! - [`Individual`]: immediate actions (FM 21-100 / FM 7-10): react to fire, use of the weapon,
//!   ammunition discipline, buddy aid, keeping formation and interval, responding to drill
//!   commands (shouts and whistle codes) from the leaders.
//! - [`SquadLeaderDrill`]: squad / team leader drills as a small state machine (move, react
//!   to contact, fire and movement, final assault, support by fire, defend, withdraw, rally),
//!   reports upward.
//! - [`PlatoonLeaderPlan`]: hasty plan from a company order (base of fire + manoeuvre, or a
//!   defence line), issue of orders by voice or runner, whistle triggers, re-tasking on reports.
//! - [`MessengerDuty`]: runners carrying messages.
//!
//! The layer that runs on top of the individual one is chosen each step from the billet
//! (`is_leader`, echelon), not from the original role, so succession works without swapping
//! controllers. Every decision is explainable through [`Controller::reason`] and [`Explain`].
use rb_core::control::{Controller, Observation};
use rb_core::control::Act;
use rb_core::data::WeaponClass;
use rb_core::org::{Billet, Echelon};
use rb_core::{Rng, Time};

mod clearing;
mod ground;
mod individual;
mod messenger;
mod platoon;
mod squad;
mod util;
#[cfg(test)]
mod tests;

pub use individual::Individual;
pub use messenger::MessengerDuty;
pub use platoon::PlatoonLeaderPlan;
pub use squad::SquadLeaderDrill;

/// Which army's drills a controller follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Doctrine {
    /// US rifle squad (FM 7-10, 1944): BAR as the base, semi-automatic riflemen, scouts lead,
    /// teams Able (scouts), Baker (BAR, base of fire), Charlie (manoeuvre and assault).
    Us1944,
    /// German Gruppe (H.Dv. 130/2a): fights around the MG; MG-Trupp and Schützentrupp; the MG
    /// opens at long range and leads the fire, riflemen protect and feed it.
    German1944,
}

/// Fire-and-movement element a billet belongs to under a doctrine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Team {
    /// US Able: the scouts. After contact they fire from where they are (part of the base).
    Scouts,
    /// US Baker (BAR team) / German MG-Trupp: base of fire.
    Base,
    /// US Charlie / German Schützentrupp: manoeuvre and assault.
    Manoeuvre,
    /// Leaders and platoon HQ.
    Hq,
}

impl Doctrine {
    pub fn team_of(self, role: Billet) -> Team {
        use Billet::*;
        match (self, role) {
            (_, PlatoonLeader | PlatoonSergeant | Guide | Messenger | Medic | SquadLeader) => Team::Hq,
            (Doctrine::Us1944, Scout) => Team::Scouts,
            (_, AutoRifleman | AsstAutoRifleman | AmmoBearer | MgGunner | MgAssistant | MgAmmo) => Team::Base,
            _ => Team::Manoeuvre,
        }
    }

    /// Range, m, at which a man opens fire on his own initiative (fire at will, not fired upon).
    /// German riflemen hold their fire and let the MG lead; the MG 42 opens at long range.
    pub fn open_range_m(self, class: WeaponClass, defending: bool) -> f64 {
        match (self, class) {
            (_, WeaponClass::Gpmg) => if defending { 600.0 } else { 500.0 },
            (_, WeaponClass::Lmg) => 400.0,
            (Doctrine::Us1944, WeaponClass::Rifle) => 300.0,
            (Doctrine::German1944, WeaponClass::Rifle) => 200.0,
            (_, WeaponClass::Carbine) => 200.0,
            (_, WeaponClass::Smg) => 100.0,
            (_, WeaponClass::Pistol) => 30.0,
            (_, WeaponClass::Grenade) => 0.0,
        }
    }

    /// Longest range, m, at which the weapon is used at all (return fire, suppression).
    pub fn max_range_m(self, class: WeaponClass) -> f64 {
        match class {
            WeaponClass::Gpmg => 1000.0,
            WeaponClass::Lmg => 600.0,
            WeaponClass::Rifle => 500.0,
            WeaponClass::Carbine => 250.0,
            WeaponClass::Smg => 150.0,
            WeaponClass::Pistol => 40.0,
            WeaponClass::Grenade => 0.0,
        }
    }

    /// Interval between trigger pulls / bursts, s. Aimed fire at a contact, or area fire.
    /// Grade D: sustained aimed rates from the 1944 manuals (M1 semi-automatic faster than the
    /// Kar 98k bolt); MG bursts every 2-3 s in sustained fire.
    pub fn fire_interval_s(self, class: WeaponClass, area: bool) -> f64 {
        let (aimed, area_s) = match (self, class) {
            (Doctrine::Us1944, WeaponClass::Rifle) => (2.0, 4.0),
            (Doctrine::German1944, WeaponClass::Rifle) => (3.0, 5.0),
            (_, WeaponClass::Carbine) => (2.0, 4.0),
            (_, WeaponClass::Smg) => (1.5, 3.0),
            (_, WeaponClass::Lmg) => (2.5, 3.5),
            (_, WeaponClass::Gpmg) => (2.0, 2.5),
            (_, WeaponClass::Pistol) => (2.0, 4.0),
            (_, WeaponClass::Grenade) => (8.0, 8.0),
        };
        if area { area_s } else { aimed }
    }

    /// Rounds per trigger pull: BAR 3-7, MG 5-10, SMG 3-5, single shots otherwise.
    pub fn burst(self, class: WeaponClass, rng: &mut Rng) -> u32 {
        let (lo, hi) = match class {
            WeaponClass::Lmg => (3, 7),
            WeaponClass::Gpmg => (5, 10),
            WeaponClass::Smg => (3, 5),
            _ => (1, 1),
        };
        lo + rng.below((hi - lo + 1) as usize) as u32
    }

    /// Distance, m, of the platoon's base of fire from the objective.
    pub fn support_standoff_m(self) -> f64 { match self { Doctrine::Us1944 => 250.0, Doctrine::German1944 => 400.0 } }
    /// Frontage of one squad in a platoon defence, m.
    pub fn squad_frontage_m(self) -> f64 { match self { Doctrine::Us1944 => 70.0, Doctrine::German1944 => 60.0 } }
    /// The base of fire displaces forward when the leader is this far ahead of it, m.
    pub fn base_displace_m(self) -> f64 { match self { Doctrine::Us1944 => 100.0, Doctrine::German1944 => 80.0 } }
    /// Scouts move ahead of the squad in the approach.
    pub fn scouts_lead(self) -> bool { matches!(self, Doctrine::Us1944) }
}

/// Why a controller did what it did, beyond [`Controller::reason`] (the dominant reason of
/// the last step).
pub trait Explain {
    /// Recent distinct reasons with the time they were first given (oldest first).
    fn recent_reasons(&self) -> Vec<(Time, &'static str)> { Vec::new() }
}

/// A controller that can explain itself. `Box<dyn ExplainingController>` upcasts to
/// `Box<dyn Controller>`.
pub trait ExplainingController: Controller + Explain {}
impl<T: Controller + Explain> ExplainingController for T {}

/// The AI controller for a person of billet `role` under doctrine `era`.
pub fn controller_for(role: Billet, era: Doctrine) -> Box<dyn Controller> { Box::new(Soldier::new(role, era)) }

/// Same as [`controller_for`], keeping access to [`Explain`].
pub fn explaining_controller_for(role: Billet, era: Doctrine) -> Box<dyn ExplainingController> { Box::new(Soldier::new(role, era)) }

/// One person's AI: the individual layer plus whichever leader / messenger layer the billet
/// currently calls for.
pub struct Soldier {
    role: Billet,
    era: Doctrine,
    pub individual: Individual,
    pub squad: SquadLeaderDrill,
    pub platoon: PlatoonLeaderPlan,
    pub messenger: MessengerDuty,
    log: util::ReasonLog,
}

impl Soldier {
    pub fn new(role: Billet, era: Doctrine) -> Soldier {
        Soldier {
            role,
            era,
            individual: Individual::new(role, era),
            squad: SquadLeaderDrill::new(era),
            platoon: PlatoonLeaderPlan::new(era),
            messenger: MessengerDuty::new(),
            log: util::ReasonLog::default(),
        }
    }
    pub fn role(&self) -> Billet { self.role }
    pub fn era(&self) -> Doctrine { self.era }
}

impl Controller for Soldier {
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        // acts the kernel refused since the last step: every layer reads what concerns it
        if !obs.me.refused.is_empty() {
            self.individual.on_refused(obs);
            self.squad.on_refused(obs);
            self.platoon.on_refused(obs);
        }
        let sit = self.individual.assess(obs);
        // the enemy on him, his nerve gone and no way out: he gives himself up (Individual::give_up)
        if self.individual.give_up(obs, &sit) {
            self.log.note(obs.t, "close assault: giving up");
            return vec![Act::Surrender];
        }
        let mut plan = util::Plan::default();
        self.individual.acknowledge(obs, &sit, &mut plan);
        let b = obs.billet;
        if b.is_leader && matches!(b.echelon, Echelon::Platoon | Echelon::Company) {
            self.platoon.step(obs, &sit, &mut self.individual, &mut plan);
        } else if b.is_leader {
            self.squad.step(obs, &sit, &mut self.individual, &mut plan);
        } else if b.role == Billet::Messenger || obs.me.carrying_message {
            self.messenger.step(obs, &sit, &mut self.individual, &mut plan);
        } else {
            self.individual.tasking(obs, &sit, &mut plan);
        }
        self.individual.personal(obs, &sit, &mut plan);
        self.individual.reflex(obs, &sit, &mut plan);
        self.individual.weapon(obs, &sit, &mut plan);
        self.individual.grenade_caution(obs, &mut plan);
        let why = plan.why.map_or("idle", |w| w.0);
        self.log.note(obs.t, why);
        self.individual.finish(obs, &sit, plan)
    }
    fn kind(&self) -> &'static str {
        use Billet::*;
        match self.role {
            PlatoonLeader => "platoon_leader",
            PlatoonSergeant => "platoon_sergeant",
            Guide => "guide",
            Messenger => "messenger",
            Medic => "medic",
            SquadLeader => "squad_leader",
            AsstSquadLeader => "asst_squad_leader",
            Scout => "scout",
            Rifleman => "rifleman",
            Grenadier => "grenadier",
            AutoRifleman => "auto_rifleman",
            AsstAutoRifleman => "asst_auto_rifleman",
            AmmoBearer => "ammo_bearer",
            MgGunner => "mg_gunner",
            MgAssistant => "mg_assistant",
            MgAmmo => "mg_ammo",
        }
    }
    fn reason(&self) -> &str { self.log.last }
}

impl Explain for Soldier {
    fn recent_reasons(&self) -> Vec<(Time, &'static str)> { self.log.ring.iter().copied().collect() }
}
