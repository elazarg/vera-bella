//! rb-doctrine: AI controllers for infantry (framework sections 6, 9; platoon doc 3.7), with
//! the numbers of each army's drill in a [`DoctrineParams`] (docs/06 §3.5).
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
use std::sync::Arc;

pub mod atgun;
pub mod cavalry;
mod clearing;
mod close_order;
pub mod regiment;
pub mod company;
mod coop;
pub mod demolition;
pub mod engineer;
pub mod fire_order;
mod ground;
mod individual;
mod messenger;
mod opening;
mod pack;
mod platform_orders;
mod platoon;
mod squad;
pub mod supply;
mod tank;
mod util;
#[cfg(test)]
mod tests;

pub use close_order::{CloseOrder, FireControl};
pub use individual::Individual;
pub use messenger::MessengerDuty;
pub use platoon::PlatoonLeaderPlan;
pub use squad::SquadLeaderDrill;
/// The overridable switches of rb-doctrine, for rb-sim's `apply_params` (a pack's `[params]`).
pub use util::tunables;
/// Read by rb-sim's kernel (walls::near_side) through `cavalry::switch_on`.
pub use util::I10_WALL_PLACE;

/// A doctrine's parameters (docs/06 §3.5): the drills are Rust, the numbers each army gives
/// them are data, read from an era pack's `[doctrine.<id>]` table by [`DoctrineParams::from_pack`]
/// (for 1944: `data/eras/1944/doctrine/us.toml` and `german.toml`). Weapon tables are indexed
/// by `WeaponClass` in declaration order (Rifle, Carbine, Smg, Lmg, Gpmg, Pistol, Grenade).
#[derive(Clone, Debug)]
pub struct DoctrineParams {
    pub name: &'static str,
    /// Range, m, at which a man opens fire on his own initiative (fire at will, not fired
    /// upon): (attacking or moving, defending).
    pub open_range_m: [(f64, f64); 7],
    /// Longest range, m, at which the weapon is used at all (return fire, suppression).
    pub max_range_m: [f64; 7],
    /// Interval between trigger pulls or bursts, s: (aimed fire at a contact, area fire).
    pub fire_interval_s: [(f64, f64); 7],
    /// Rounds per trigger pull, (least, most), drawn uniformly.
    pub burst: [(u32, u32); 7],
    /// Distance of the platoon's base of fire from the objective, m.
    pub support_standoff_m: f64,
    /// Frontage of one squad in a platoon defence, m.
    pub squad_frontage_m: f64,
    /// The base of fire displaces forward when the leader is this far ahead of it, m.
    pub base_displace_m: f64,
    /// Scouts move ahead of the squad in the approach.
    pub scouts_lead: bool,
    /// Scouts form a team of their own (US Able), else they belong to the manoeuvre team.
    pub scout_team: bool,
    /// A squad reacts to a visible enemy within this range, m.
    pub react_range_m: f64,
    /// The platoon leader's place while the platoon moves.
    pub leader_place: LeaderPlace,
    /// Where a gunner (by billet) takes his place on a squad's defence line; billets not
    /// listed are placed in line order.
    pub gunner_slot: Vec<(Billet, GunnerSlot)>,
    /// Hand grenades: farthest throw lying down and standing or kneeling, m (doctrine choices,
    /// shorter than the kernel's limits), and farthest entry grenade before an assault, m.
    pub prone_throw_m: f64,
    pub standing_throw_m: f64,
    pub entry_throw_m: f64,
    /// Time from a movement signal to acting on it, (least, most) s, for a green, trained and
    /// veteran unit (proficiency 0.3, 0.6, 0.8; docs/04 §6.4).
    pub signal_latency_s: [(f64, f64); 3],
    /// Interval a man keeps as a fraction of the ordered one, green, trained, veteran.
    pub interval_kept: [f64; 3],
    /// Enemy grenade seen, heard landing or shouted (FM 21-100, 1941; FM 23-30, 1944): time
    /// from taking it in to acting (down, or away), (least, most) s, green, trained, veteran;
    /// the factor on it per unit of stress; the farthest a man goes to get out of the burst
    /// (around a traverse, behind a bank) rather than drop where he is, m; the distance from it
    /// within which he acts, m. Throwing it back is not modelled (no source for how often it
    /// was done; see the pack).
    pub incoming_react_s: [(f64, f64); 3],
    pub incoming_stress_k: f64,
    pub incoming_escape_m: f64,
    pub incoming_danger_m: f64,
    /// Close-order drill (docs/07 §4, §8): when present, the army's men fight in formed bodies
    /// under the close-order controllers (`close_order`), not the 1944 ones.
    pub close_order: Option<CloseOrder>,
    /// The regimental commander's rules over the close-order drill (`[doctrine.<id>.regiment]`,
    /// docs/25 §3, rb-doctrine `regiment`): cartridges called and reported, the colonel's charge
    /// and renewed assaults. None: the drill alone.
    pub regiment: Option<regiment::Rules>,
    /// The commander's judgement above platoon (`[doctrine.<id>.company]`, docs/16); None:
    /// the defaults of `CompanyDoctrine`.
    pub company: Option<company::CompanyDoctrine>,
    /// The cavalry drill (`[doctrine.<id>.cavalry]`, docs/22): how this army's horsemen ride
    /// and charge (rb-doctrine `cavalry`); None, no horsemen.
    pub cavalry: Option<cavalry::Drill>,
    /// The tank crew's drill (`[doctrine.<id>.tank]`) and infantry against tanks
    /// (`[doctrine.<id>.anti_tank]`), rb-doctrine `tank`; absent: the 1944 figures.
    pub tank: tank::TankDoctrine,
    pub anti_tank: tank::AntiTankDoctrine,
    /// A towed gun detachment's drill (`[doctrine.<id>.gun_drill]`, rb-doctrine `atgun`);
    /// absent: the 1944 figures.
    pub gun_drill: atgun::GunDrillDoctrine,
    /// Infantry with tanks and against them (`[doctrine.<id>.coop]`, rb-doctrine `coop`);
    /// absent: the 1944 figures.
    pub coop: coop::CoopDoctrine,
    /// Ammunition in the firing line (`[doctrine.<id>.supply]`, rb-doctrine `supply`, docs/53):
    /// rounds taken from casualties and comrades, carriers, the call, fire economy. None: a man
    /// fires until his own rounds are gone, as before.
    pub supply: Option<supply::SupplyDoctrine>,
    /// The named rates of a fire order (`[doctrine.<id>.fire_order]`, rb-doctrine `fire_order`,
    /// docs/31 §11); absent: the general defaults. Read only with `I7_FIRE_RATE` on.
    pub fire_order: fire_order::FireOrderDoctrine,
}

/// Where the platoon leader places himself while the platoon moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LeaderPlace {
    /// This far behind the centre of his squad leaders, m.
    Behind(f64),
    /// This far ahead of the leading squad leader, m.
    AheadOfFront(f64),
}

/// A gunner's place on a squad's defence line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GunnerSlot {
    /// Next to the leader's place at the centre (the first free place otherwise).
    CentrePlus1,
    /// The last place on the line.
    Last,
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

impl DoctrineParams {
    pub fn team_of(&self, role: Billet) -> Team {
        let t = role.traits();
        if t.hq {
            Team::Hq
        } else if t.scout && self.scout_team {
            Team::Scouts
        } else if t.crew_number.is_some() {
            Team::Base
        } else {
            Team::Manoeuvre
        }
    }

    /// Range, m, at which a man opens fire on his own initiative (fire at will, not fired upon).
    pub fn open_range_m(&self, class: WeaponClass, defending: bool) -> f64 {
        // Anti-tank weapons and guns are not used on men by this table (rb-doctrine `tank`).
        let Some(&(attack, defence)) = self.open_range_m.get(class as usize) else { return 0.0 };
        if defending { defence } else { attack }
    }

    /// Longest range, m, at which the weapon is used at all (return fire, suppression).
    pub fn max_range_m(&self, class: WeaponClass) -> f64 { self.max_range_m.get(class as usize).copied().unwrap_or(0.0) }

    /// Interval between trigger pulls / bursts, s. Aimed fire at a contact, or area fire.
    pub fn fire_interval_s(&self, class: WeaponClass, area: bool) -> f64 {
        let (aimed, area_s) = self.fire_interval_s.get(class as usize).copied().unwrap_or((5.0, 5.0));
        if area { area_s } else { aimed }
    }

    /// Rounds per trigger pull.
    pub fn burst(&self, class: WeaponClass, rng: &mut Rng) -> u32 {
        let (lo, hi) = self.burst.get(class as usize).copied().unwrap_or((1, 1));
        lo + rng.below((hi - lo + 1) as usize) as u32
    }

    /// Time from seeing or hearing a movement signal to acting on it, s, by the unit's
    /// collective proficiency and a uniform draw `u`, interpolated between the training levels.
    pub fn signal_latency(&self, proficiency: f64, u: f64) -> f64 {
        let [g, t, v] = self.signal_latency_s;
        let (lo, hi) = (interp3(proficiency, g.0, t.0, v.0), interp3(proficiency, g.1, t.1, v.1));
        lo + (hi - lo) * u.clamp(0.0, 1.0)
    }

    /// Time from taking in an incoming grenade to acting on it, s, by the unit's proficiency,
    /// his stress (0..1) and a uniform draw `u`.
    pub fn incoming_react(&self, proficiency: f64, stress: f64, u: f64) -> f64 {
        let [g, t, v] = self.incoming_react_s;
        let (lo, hi) = (interp3(proficiency, g.0, t.0, v.0), interp3(proficiency, g.1, t.1, v.1));
        (lo + (hi - lo) * u.clamp(0.0, 1.0)) * (1.0 + self.incoming_stress_k * stress.clamp(0.0, 1.0))
    }

    /// Interval a man keeps, as a fraction of the ordered one, by the unit's proficiency.
    pub fn interval_kept(&self, proficiency: f64) -> f64 {
        let [g, t, v] = self.interval_kept;
        interp3(proficiency, g, t, v)
    }
}

/// Piecewise-linear in proficiency through (0.3, g), (0.6, t), (0.8, v), held flat outside.
fn interp3(p: f64, g: f64, t: f64, v: f64) -> f64 {
    if p <= 0.3 { g } else if p <= 0.6 { g + (t - g) * (p - 0.3) / 0.3 } else if p <= 0.8 { t + (v - t) * (p - 0.6) / 0.2 } else { v }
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

/// The AI controller for a person of billet `role` under doctrine `doc`.
pub fn controller_for(role: Billet, doc: Arc<DoctrineParams>) -> Box<dyn Controller> {
    if doc.close_order.is_some() && doc.regiment.is_some() { return Box::new(regiment::Regimental::new(role, doc)) }
    // a cavalry drill without a close-order one (an army of mounted bodies only, docs/06 §3.15):
    // its riders ride the drill, a man on foot fights in open order (`Formed` hands him over)
    if doc.close_order.is_some() || doc.cavalry.is_some() { return Box::new(close_order::Formed::new(role, doc)) }
    Box::new(Soldier::new(role, doc))
}

/// Same as [`controller_for`], keeping access to [`Explain`].
pub fn explaining_controller_for(role: Billet, doc: Arc<DoctrineParams>) -> Box<dyn ExplainingController> { Box::new(Soldier::new(role, doc)) }

/// Which drill supplied the last decision. A man who leaves a gun can act as infantry even
/// though his observation still includes the gun.
enum LastDrill { Individual, Crew, Gun }

/// One person's AI: the individual layer plus whichever leader / messenger layer the billet
/// currently calls for.
pub struct Soldier {
    role: Billet,
    doc: Arc<DoctrineParams>,
    pub individual: Individual,
    pub squad: SquadLeaderDrill,
    pub platoon: PlatoonLeaderPlan,
    pub messenger: MessengerDuty,
    /// Vehicle crew drill and the anti-tank man's stalk (docs/14; idle without vehicles).
    pub crew: tank::Crew,
    pub hunt: tank::TankHunt,
    /// A man with a demolition charge and an enemy gun cleared of its crew (idle otherwise).
    pub demo: demolition::Demolition,
    /// A towed gun's detachment, and infantry guarding a gun (docs/21; idle otherwise).
    pub gun: atgun::GunDrill,
    /// Wire, mines and engineers (docs/20; idle on ground without them).
    pub eng: engineer::Engineer,
    /// Infantry with and against tanks (docs/15; idle without vehicles).
    pub coop: coop::Coop,
    /// Commander above platoon holding a plan for his sub-units (docs/16; idle without one).
    pub command: company::Commander,
    /// Ammunition (docs/53; idle without `[doctrine.<id>.supply]`).
    pub supply: supply::Supply,
    log: util::ReasonLog,
    last_drill: LastDrill,
}

impl Soldier {
    pub fn new(role: Billet, doc: Arc<DoctrineParams>) -> Soldier {
        Soldier {
            role,
            individual: Individual::new(role, doc.clone()),
            squad: SquadLeaderDrill::new(doc.clone()),
            platoon: PlatoonLeaderPlan::new(doc.clone()),
            command: company::Commander::new(doc.clone()),
            doc,
            messenger: MessengerDuty::new(),
            crew: Default::default(),
            hunt: Default::default(),
            demo: Default::default(),
            gun: Default::default(),
            eng: Default::default(),
            coop: Default::default(),
            supply: Default::default(),
            log: util::ReasonLog::default(),
            last_drill: LastDrill::Individual,
        }
    }
    pub fn role(&self) -> Billet { self.role }
    pub fn doctrine(&self) -> &DoctrineParams { &self.doc }
}

impl Controller for Soldier {
    fn step(&mut self, obs: &Observation) -> Vec<Act> {
        // acts the kernel refused since the last step: every layer reads what concerns it
        if !obs.me.refused.is_empty() {
            self.individual.on_refused(obs);
            self.squad.on_refused(obs);
            self.platoon.on_refused(obs);
            self.command.on_refused(obs);
        }
        // Aboard a vehicle: the crew drill alone (docs/14).
        // A towed gun's detachment on foot: the gun drill while they serve it (docs/21); a man
        // who leaves it falls through to the infantry layers.
        if let Some((v, g)) = obs.vehicle.and_then(|v| v.gun.as_ref().map(|g| (v, g))) {
            if let Some(acts) = self.gun.step(obs, v, g, &self.doc) {
                self.last_drill = LastDrill::Gun;
                self.log.note(obs.t, self.gun.why);
                return acts;
            }
        } else if let Some(v) = obs.vehicle {
            let acts = self.crew.step(obs, v, &self.doc);
            self.last_drill = LastDrill::Crew;
            self.log.note(obs.t, self.crew.why);
            return acts;
        }
        self.last_drill = LastDrill::Individual;
        if self.crew.bailed.is_some() && obs.vehicle.is_none() {
            // A crewman on foot is a man on foot: with the enemy on him, his nerve gone or
            // nothing to fight with, and no way out, he gives himself up before the drill sends
            // him crawling (Individual::give_up; docs/65 §65.18.3).
            let sit = self.individual.assess(obs);
            if self.individual.give_up(obs, &sit) {
                self.log.note(obs.t, "bailed out: giving up");
                return vec![Act::Surrender];
            }
            if let Some(acts) = self.crew.bailed_out(obs) { self.log.note(obs.t, self.crew.why); return acts; }
        }
        // wire, mines and engineer work (docs/20)
        let eng_on = engineer::Engineer::wanted(obs);
        if eng_on {
            if let Some(acts) = self.eng.step(obs) { self.log.note(obs.t, self.eng.why); return acts; }
        }
        let tanks_about = !obs.belief.vehicles.is_empty();
        if tanks_about {
            if let Some(acts) = self.demo.step(obs) { self.log.note(obs.t, self.demo.why); return acts; }
            let order = util::current_order(obs, &[&obs.belief.orders], &[]);
            if let Some(acts) = self.hunt.step(obs, order.as_ref(), &self.doc) { self.log.note(obs.t, self.hunt.why); return acts; }
        }
        let sit = self.individual.assess(obs);
        // the leader of a post gives it up as a body: the word to his men, then his own hands up
        // (Individual::post_gives_up, docs/31 §9.4)
        if self.individual.gave_post_word {
            self.log.note(obs.t, "post: giving himself up with his post");
            return vec![Act::Surrender];
        }
        if let Some(o) = self.individual.post_gives_up(obs, &sit) {
            self.individual.gave_post_word = true;
            self.log.note(obs.t, "post: the leader gives the post up");
            if util::can_say(obs) {
                let to = rb_core::c2::Addressee::Unit(o.to);
                return vec![Act::Say { channel: rb_core::c2::Channel::Voice { shout: true }, to, content: rb_core::c2::Content::Order(o) }];
            }
            return vec![Act::Surrender];
        }
        // the enemy on him, his nerve gone and no way out: he gives himself up (Individual::give_up)
        if self.individual.give_up(obs, &sit) {
            self.log.note(obs.t, "close assault: giving up");
            return vec![Act::Surrender];
        }
        // a light launcher at the work holding him (Individual::launcher_on_work, docs/31 §10.5)
        if let Some((acts, why)) = util::on(&util::I6_LAUNCHER_WORKS).then(|| self.individual.launcher_on_work(obs, &sit, self.doc.anti_tank.at_aim_s)).flatten() {
            self.log.note(obs.t, why);
            return acts;
        }
        let mut plan = util::Plan::default();
        self.individual.acknowledge(obs, &sit, &mut plan);
        let b = obs.billet;
        if company::holds_plan(obs, &self.individual) {
            self.command.step(obs, &sit, &mut self.individual, &mut plan);
        } else if b.is_leader && matches!(b.echelon, Echelon::Platoon | Echelon::Company) {
            self.platoon.step(obs, &sit, &mut self.individual, &mut plan);
        } else if b.is_leader {
            self.squad.step(obs, &sit, &mut self.individual, &mut plan);
        } else if b.role.traits().messenger || obs.me.carrying_message {
            self.messenger.step(obs, &sit, &mut self.individual, &mut plan);
        } else {
            self.individual.tasking(obs, &sit, &mut plan);
        }
        if tanks_about && ((b.is_leader && matches!(b.echelon, Echelon::Platoon | Echelon::Company)) || (b.is_leader && b.superior.is_none())) {
            self.coop.leader(obs, &sit, &mut plan, &self.doc);
        }
        self.individual.casualty(obs, &sit, &mut plan);
        self.individual.personal(obs, &sit, &mut plan);
        let reorganising = self.individual.reorganising(obs);
        let take = self.doc.supply.as_ref().and_then(|d| self.supply.step(obs, &sit, &mut plan, d, reorganising));
        self.individual.reflex(obs, &sit, &mut plan);
        if tanks_about { self.coop.react(obs, &sit, &mut plan, &self.doc); }
        self.individual.weapon(obs, &sit, &mut plan);
        if tanks_about {
            let interval = obs.me.weapon.map_or(5.0, |c| self.doc.fire_interval_s(c, false));
            self.coop.cover_fire(obs, &sit, &mut plan, interval, &self.doc);
            self.gun.guard(obs, &sit, &mut plan, interval, &self.doc);
        }
        if let (Some(d), Some(c)) = (self.doc.supply.as_ref(), obs.me.weapon) {
            self.supply.fire_control(obs, &mut plan, self.doc.fire_interval_s(c, false), d);
        }
        self.individual.grenade_caution(obs, &mut plan);
        self.individual.incoming(obs, &mut plan);
        let why = plan.why.map_or("idle", |w| w.0);
        self.log.note(obs.t, why);
        let mut acts = self.individual.finish(obs, &sit, plan);
        acts.extend(take);
        if eng_on { self.eng.filter(obs, &mut acts); }
        acts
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
            Commander => "commander",
            Gunner => "gunner",
            Loader => "loader",
            Driver => "driver",
            BowGunner => "bow_gunner",
            Engineer => "engineer",
        }
    }
    fn reason(&self) -> &str { self.log.last }
    fn active_order(&self) -> Option<u64> {
        match self.last_drill {
            LastDrill::Individual => self.individual.active_order(),
            LastDrill::Crew => self.crew.order_id,
            LastDrill::Gun => self.gun.order_id,
        }
    }
    /// A squad leader's section checked by fire ("checked": down, returning fire, the advance
    /// stopped, reported up; docs/31 §8.1), for the replay's unit state. None otherwise (going
    /// on again is the advance: no state word).
    fn formation_state(&self) -> Option<&'static str> { self.squad.state() }
    fn vehicle_task(&self) -> Option<(&'static str, Option<rb_core::control::AimPoint>)> {
        if self.gun.commanding { return Some((self.gun.why, self.gun.target)) }
        if self.crew.commanding && self.crew.bailed.is_none() { Some((self.crew.why, self.crew.target)) } else { None }
    }
}

impl Explain for Soldier {
    fn recent_reasons(&self) -> Vec<(Time, &'static str)> { self.log.ring.iter().copied().collect() }
}
