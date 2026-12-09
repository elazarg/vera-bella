//! Vehicles in the kernel (docs/14-platforms.md): the acts of their crews routed by seat,
//! their movement after the men's, the fire of their mounts, what a round does when it strikes
//! one (rb-effects `armour`), fire and bailing out, and their fidelity (coarse: the commander
//! perceives and decides for the crew; fine: every crewman does). Nothing here runs in a world
//! without platforms (`World::platforms` empty): the kernel's hooks test for it first.
use super::*;
use rb_core::control::{MountView, VehicleView};
use rb_core::platform::*;
use rb_core::ports::{MountShot, PlatformStrike};

/// Pending boardings and dismounts: (who, done at, boarding (platform, slot) or None to get out).
#[derive(Clone, Debug, Default)]
pub struct PlatState {
    pub pending: Vec<(PersonId, Time, Option<(PlatformId, u8)>)>,
}

/// Laying error of a tank gunner on a new target, 1 sd as a fraction of the range: eye range
/// estimation without a rangefinder (drafts/platforms.toml fire_control.range_error_sd_frac 0.20,
/// grade D; to be fitted).
pub const RANGE_ERR_SD: f64 = 0.20;
/// Range error left after each observed round (bracketing; FM 17-12 bracket drill: the second
/// round after an observed miss roughly doubles the hit chance, docs/13 §2.4). Grade T.
pub const BRACKET_KEEP: f64 = 0.45;
/// Laying error once settled and while settling, mrad (1 sd per axis). Grade T.
pub const LAY_SETTLED_MRAD: f64 = 0.3;
pub const LAY_START_MRAD: f64 = 3.0;
/// Firing on the move multiplies the laying error (drafts fire_control.moving_dispersion_mult 4,
/// grade D).
pub const MOVING_MULT: f64 = 4.0;
/// Chance per second that a man still inside a burning vehicle is burned (grade T).
pub const BURN_RATE_S: f64 = 0.25;
/// A fire takes the vehicle (ammunition cooks off) after this long, s (grade D).
pub const BURN_OUT_S: f64 = 90.0;
/// Share of ammunition fires that explode at once (the draft's p_explode / p_fire, ~0.25-0.33;
/// grade D).
pub const AMMO_EXPLODE_P: f64 = 0.3;
/// A vehicle is fine while an able enemy on foot is within this distance, m, or within
/// `REFINE_HIT_S` of a hit on it (docs/14 §5).
pub const REFINE_FOOT_M: f64 = 300.0;
pub const REFINE_HIT_S: f64 = 60.0;
/// Speed of a tank crossing a wall low enough to climb, m/s, and the highest wall it climbs, m
/// (grade D: tanks climb 0.6-0.9 m steps).
pub const CLIMB_MPS: f64 = 1.0;
pub const CLIMB_MAX_M: f64 = 0.8;

fn able(p: &rb_core::person::Person) -> bool { p.can_act() && !p.is_casualty() }

/// The crewman who perceives and decides for a coarse vehicle: its commander, else the first
/// able man aboard.
pub fn crew_rep(w: &World, pl: &Platform) -> Option<PersonId> {
    let ty = w.catalogue.platform(pl.ty);
    if let Some(c) = pl.crew_in(ty, SlotRole::Commander) { if able(w.person(c)) && w.aboard_of(c).is_some() { return Some(c) } }
    pl.crew.iter().flatten().copied().find(|&c| able(w.person(c)) && w.aboard_of(c).is_some())
}

/// A crewman's view of his vehicle (rb-core `VehicleView`).
pub fn vehicle_view(w: &World, id: PersonId) -> Option<VehicleView> {
    let a = w.aboard_of(id)?;
    let pl = w.platform(a.platform);
    let ty = w.catalogue.platform(pl.ty);
    let slot = &ty.slots[a.slot as usize];
    let crew: Vec<(SlotRole, bool)> = ty.slots.iter().zip(&pl.crew).map(|(s, c)| (s.role, c.is_some_and(|c| able(w.person(c)) && w.aboard_of(c).is_some()))).collect();
    let mounts = ty.mounts.iter().zip(&pl.mounts).map(|(m, s)| MountView {
        name: m.name, gun: matches!(m.armament, Armament::Gun { .. }), turret: m.part == Part::Turret, operator: m.operator as u8,
        operator_able: crew[m.operator].1,
        loaded: s.loaded, stowed: s.stowed.iter().map(|&(r, n)| (r, w.catalogue.round(r).kind, n)).collect(), belt: s.belt,
        ready: w.t >= s.ready_at,
        arc: (m.part == Part::Hull).then_some((pl.heading, m.arc_half)),
    }).collect();
    Some(VehicleView { platform: pl.id, type_name: ty.name, class: ty.class, slot: a.slot, role: slot.role, pos: pl.pos, heading: pl.heading,
        turret_bearing: pl.turret_bearing(), speed: pl.speed, moving_to: pl.move_to, hatch_open: pl.hatch_open[a.slot as usize], has_hatch: slot.hatch,
        can_move: pl.can_move(ty), gun_ok: pl.gun_ok(ty), burning: pl.burning.is_some(), knocked_out: pl.knocked_out, crew, mounts, coarse: pl.coarse,
        length_m: ty.hull.length_m, width_m: ty.hull.width_m })
}

/// Is person `i` a crewman of a coarse vehicle who does not perceive (its commander does)?
pub fn inactive_crew(w: &World, i: usize) -> bool {
    let Some(a) = w.aboard.get(i).copied().flatten() else { return false };
    let pl = w.platform(a.platform);
    pl.coarse && crew_rep(w, pl) != Some(PersonId(i as u32))
}

/// Able men aboard a vehicle (the eyes its commander searches for when coarse).
pub fn able_aboard(w: &World, pl: &Platform) -> usize { pl.crew.iter().flatten().filter(|&&c| able(w.person(c)) && w.aboard_of(c).is_some()).count() }

/// The weapon type of a round (its flight), under a synthetic id for the zero tables.
pub fn round_weapon(cat: &rb_core::data::Catalogue, r: RoundTypeId, dispersion_mrad: Param) -> (WeaponType, rb_core::data::WeaponTypeId) {
    let rt = cat.round(r);
    let p = |v: f64, u: &'static str| Param::new(v, u, rb_core::data::Grade::D, "round of a vehicle's gun (docs/14)");
    (WeaponType { name: rt.name, class: WeaponClass::Cannon, bullet_kg: rt.mass_kg, muzzle_v: rt.muzzle_v, bc_g1: rt.bc_g1, dispersion_mrad, capacity: 1,
        cyclic_rpm: p(0.0, "rpm"), min_interval_s: p(0.0, "s"), reload_s: p(0.0, "s"), mass_kg: p(1000.0, "kg"), automatic: false, bipod: false, report_db: rt.report_db,
        battle_zero_m: p(500.0, "m"), tracer_ratio: 1.0, stoppage_per_round: p(0.0, "1/round"), cartridge_kg: rt.mass_kg, extra: Default::default() },
     rb_core::data::WeaponTypeId(0x8000 + r.0))
}

use rb_core::data::{Param, WeaponType};

impl Sim {
    /// Acts that only a man aboard (or boarding) can make; refuses what a man aboard cannot do.
    /// Returns true if the act was handled here.
    pub(super) fn platform_act(&mut self, who: PersonId, act: &Act) -> bool {
        let aboard = self.w.aboard_of(who);
        match *act {
            Act::Board { platform, slot } => { self.board(who, platform, slot); true }
            Act::Dismount => { self.dismount(who); true }
            Act::Hatch(open) => {
                let Some(a) = aboard else { self.refuse(who, "not aboard"); return true };
                let ty = self.w.platform_type(a.platform);
                if !ty.slots[a.slot as usize].hatch { self.refuse(who, "no hatch"); return true }
                self.w.platform_mut(a.platform).hatch_open[a.slot as usize] = open;
                true
            }
            Act::Drive { to, speed } => {
                let Some(a) = aboard else { self.refuse(who, "not aboard"); return true };
                let pl = self.w.platform(a.platform);
                let ty = self.w.catalogue.platform(pl.ty);
                let driver = pl.crew_in(ty, SlotRole::Driver).filter(|&d| able(self.w.person(d)) && self.w.aboard_of(d).is_some());
                if driver.is_none() { self.refuse(who, "no driver"); return true }
                if !pl.can_move(ty) { self.refuse(who, "immobilised"); return true }
                let to = to.map(|t| self.w.terrain.clamp(t));
                let pm = self.w.platform_mut(a.platform);
                pm.move_to = to; pm.speed_cmd = speed;
                true
            }
            Act::Traverse(b) => {
                let Some(a) = aboard else { self.refuse(who, "not aboard"); return true };
                let pm = self.w.platform_mut(a.platform);
                pm.turret_to = rb_core::geom::angle_diff(b, pm.heading);
                true
            }
            Act::FireMount { mount, at, round, rounds } => { self.fire_mount(who, mount as usize, at, round, rounds); true }
            // A man aboard cannot walk, change posture or treat; he fires his own weapon or
            // throws only with his head out of the hatch.
            Act::Move { .. } | Act::March { .. } | Act::Posture(_) | Act::Treat(_) | Act::Strike { .. } if aboard.is_some() => { self.refuse(who, "aboard a vehicle"); true }
            Act::Fire { .. } | Act::ThrowGrenade { .. } | Act::ThrowSmoke { .. } if aboard.is_some_and(|a| !self.w.head_out(self.w.person(who), a)) => { self.refuse(who, "buttoned up"); true }
            _ => false,
        }
    }

    fn board(&mut self, who: PersonId, pid: PlatformId, slot: u8) {
        let t = self.w.t;
        if self.w.aboard_of(who).is_some() { return self.refuse(who, "already aboard") }
        if !self.free(who) { return self.refuse(who, "busy") }
        let Some(pl) = self.w.platforms.get(pid.0 as usize) else { return self.refuse(who, "no such vehicle") };
        let ty = self.w.catalogue.platform(pl.ty);
        let p = self.w.person(who);
        if pl.destroyed || pl.burning.is_some() { return self.refuse(who, "vehicle wrecked") }
        if pl.side != p.side { return self.refuse(who, "not our vehicle") }
        let s = slot as usize;
        if s >= ty.slots.len() || pl.crew[s].is_some() { return self.refuse(who, "seat taken") }
        if p.pos.dist(pl.pos) > 0.5 * ty.hull.length_m.hypot(ty.hull.width_m) + 2.0 { return self.refuse(who, "not at the vehicle") }
        let until = t + ty.slots[s].exit_s.v();
        self.w.platform_mut(pid).crew[s] = Some(who);
        let pm = self.w.person_mut(who);
        pm.busy = Busy::ChangingPosture { until }; pm.move_to = None; pm.vel = V2::ZERO;
        self.plat.pending.push((who, until, Some((pid, slot))));
    }

    fn dismount(&mut self, who: PersonId) {
        let t = self.w.t;
        let Some(a) = self.w.aboard_of(who) else { return self.refuse(who, "not aboard") };
        if self.plat.pending.iter().any(|x| x.0 == who) { return self.refuse(who, "already getting out") }
        let ty = self.w.platform_type(a.platform);
        let p = self.w.person(who);
        let slow = 1.0 + (1.0 - p.body.capacities.mobility).max(0.0) * 2.0;
        let until = t + ty.slots[a.slot as usize].exit_s.v() * slow;
        self.w.person_mut(who).busy = Busy::ChangingPosture { until };
        self.plat.pending.push((who, until, None));
        self.refine_platform(a.platform, "dismount");
    }

    fn refine_platform(&mut self, pid: PlatformId, why: &str) {
        let t = self.w.t;
        let pm = self.w.platform_mut(pid);
        pm.refined_at = t;
        if pm.coarse {
            pm.coarse = false;
            self.w.log.push(Event::PlatformState { t, platform: pid, what: format!("refined ({why})") });
            // The crew look at once.
            let crew: Vec<PersonId> = self.w.platform(pid).crew.iter().flatten().copied().collect();
            for c in crew { if let Some(x) = self.wake.get_mut(c.0 as usize) { *x = true; } }
        }
    }

    /// Resolve the aim point of `who` from his belief (P3): (point, height above the ground there).
    fn mount_aim(&self, who: PersonId, at: AimPoint) -> Option<(V2, f64, Option<PlatformId>)> {
        let b = &self.w.person(who).belief;
        match at {
            AimPoint::Area(x) => Some((x, 0.5, None)),
            AimPoint::Contact(k) => match key_platform(k) {
                Some(pid) => b.vehicle(k).map(|v| (v.pos, 1.2, Some(pid))),
                None => b.contact(k).map(|c| (c.pos, 0.5, None)),
            },
        }
    }

    fn fire_mount(&mut self, who: PersonId, m: usize, at: AimPoint, round: Option<RoundTypeId>, rounds: u32) {
        let t = self.w.t;
        let Some(a) = self.w.aboard_of(who) else { return self.refuse(who, "not aboard") };
        let pid = a.platform;
        let pl = self.w.platform(pid);
        let ty = self.w.catalogue.platform(pl.ty).clone();
        if m >= ty.mounts.len() { return self.refuse(who, "no such mount") }
        let mt = &ty.mounts[m];
        let is_gun = matches!(mt.armament, Armament::Gun { .. });
        if pl.destroyed { return self.refuse(who, "vehicle wrecked") }
        if is_gun && !pl.gun_ok(&ty) { return self.refuse(who, "gun out of action") }
        let Some(op) = pl.crew[mt.operator].filter(|&o| able(self.w.person(o)) && self.w.aboard_of(o).is_some()) else { return self.refuse(who, "nobody at the gun") };
        if self.w.person(op).nerve.state == NerveState::Broken { return self.refuse(who, "gunner broken") }
        let Some((aim2, h, _target_pl)) = self.mount_aim(who, at) else { return self.refuse(who, "unknown contact") };
        let g0 = self.w.ground_at(pl.pos);
        let muzzle = { let x = pl.to_world(&ty, mt.part, mt.at); V3::new(x.x, x.y, x.z + g0) };
        let bearing = (aim2 - muzzle.xy()).angle();
        let range = aim2.dist(muzzle.xy());
        // The turret must be on the bearing (it is ordered round); a hull mount within its arc.
        if mt.part == Part::Turret {
            let off = rb_core::geom::angle_diff(bearing, pl.turret_bearing());
            if off.abs() > 0.03 {
                self.w.platform_mut(pid).turret_to = rb_core::geom::angle_diff(bearing, self.w.platform(pid).heading);
                return self.refuse(who, "traversing");
            }
        } else if rb_core::geom::angle_diff(bearing, pl.heading).abs() > mt.arc_half { return self.refuse(who, "outside the mount's arc") }
        let ms = &pl.mounts[m];
        if t < ms.ready_at { return self.refuse(who, "loading") }
        // Laying on a new target: an estimate of its range (eye estimation), then the lay settles.
        let lay_s = match &mt.armament { Armament::Gun { lay_s, .. } => lay_s.v(), Armament::Mg { .. } => 1.0 };
        if ms.laid_on != Some(at) {
            let mut r = self.rng(&[tag::PLATFORM, 0x1A7, self.w.tick, pid.0 as u64, m as u64]);
            let err = r.gauss(0.0, if is_gun { RANGE_ERR_SD } else { RANGE_ERR_SD * 0.5 });
            let msm = &mut self.w.platform_mut(pid).mounts[m];
            msm.laid_on = Some(at); msm.laid_since = t; msm.range_err = err; msm.shots_at_target = 0;
            if is_gun { return self.refuse(who, "laying") }
        }
        let pl = self.w.platform(pid);
        let ms = &pl.mounts[m];
        let opp = self.w.person(op);
        let handling = opp.body.capacities.weapon_handling().max(0.2);
        if is_gun && t - ms.laid_since < lay_s * 0.5 / handling { return self.refuse(who, "laying") }
        // Which round: the one asked for (loaded next if another is in the breech), else the one in it.
        let (weapon, wid, n, class, kind, rid) = match &mt.armament {
            Armament::Gun { load_s, .. } => {
                if let Some(want) = round {
                    if ms.loaded != Some(want) {
                        if !ms.stowed.iter().any(|&(r, k)| r == want && k > 0) { return self.refuse(who, "no rounds of that type") }
                        let pm = self.w.platform_mut(pid);
                        let msm = &mut pm.mounts[m];
                        if let Some(old) = msm.loaded.take() { if let Some(e) = msm.stowed.iter_mut().find(|e| e.0 == old) { e.1 += 1; } }
                        if let Some(e) = msm.stowed.iter_mut().find(|e| e.0 == want) { e.1 -= 1; }
                        msm.loaded = Some(want);
                        msm.ready_at = t + load_s.v();
                        return self.refuse(who, "loading");
                    }
                }
                let Some(r) = ms.loaded else { return self.refuse(who, "out of ammunition") };
                let (wt, wid) = round_weapon(&self.w.catalogue, r, mt.dispersion_mrad);
                (wt, wid, 1, WeaponClass::Cannon, Some(self.w.catalogue.round(r).kind), Some(r))
            }
            Armament::Mg { weapon, .. } => {
                if ms.belt == 0 { return self.refuse(who, "out of ammunition") }
                let wt = self.w.catalogue.weapon(*weapon).clone();
                let c = wt.class;
                (wt, *weapon, rounds.clamp(1, ms.belt).min(50), c, None, None)
            }
        };
        // His laying error: settling from LAY_START to LAY_SETTLED, worse on the move, with
        // hurt hands or under fire.
        let since = t - ms.laid_since;
        let moving = pl.speed.abs() > 0.5;
        let sd = (LAY_SETTLED_MRAD + (LAY_START_MRAD - LAY_SETTLED_MRAD) * (-since / lay_s.max(0.1)).exp()) * if moving { MOVING_MULT } else { 1.0 }
            / handling * (1.0 + 0.5 * opp.nerve.suppression.min(4.0));
        let range_est = range * (1.0 + ms.range_err).max(0.3);
        let aim = aim2.with_z(self.w.ground_at(aim2) + h);
        let loader_f = match mt.loader.and_then(|l| pl.crew[l]) { Some(l) if able(self.w.person(l)) && self.w.aboard_of(l).is_some() => 1.0 / self.w.person(l).body.capacities.weapon_handling().max(0.3), _ => 2.5 };
        let req = MountShot { shooter: op, platform: pid, weapon: weapon.clone(), weapon_id: wid, muzzle, aim, range_est_m: range_est, sd_mrad: sd, rounds: n, burst_step_mrad: 1.0 };
        let mut rng = self.rng(&[tag::PLATFORM, self.w.tick, pid.0 as u64, m as u64]);
        let t0 = self.tic();
        let mut outcomes = if self.w.blank_fire { vec![] } else { self.models.ballistics.fire_mount(&self.w, &req, &mut rng) };
        self.toc(Stage::Ballistics, t0);
        // Book the shot: rounds used, the next round loaded, the bracket closing.
        {
            let pm = self.w.platform_mut(pid);
            pm.last_fired = t;
            let msm = &mut pm.mounts[m];
            msm.range_err *= BRACKET_KEEP;
            msm.shots_at_target += 1;
            match &mt.armament {
                Armament::Gun { load_s, .. } => {
                    let cur = msm.loaded.take();
                    let next = cur.filter(|c| msm.stowed.iter().any(|e| e.0 == *c && e.1 > 0)).or_else(|| msm.stowed.iter().find(|e| e.1 > 0).map(|e| e.0));
                    if let Some(nx) = next { if let Some(e) = msm.stowed.iter_mut().find(|e| e.0 == nx) { e.1 -= 1; } msm.loaded = Some(nx); }
                    msm.ready_at = t + load_s.v() * loader_f;
                }
                Armament::Mg { .. } => {
                    msm.belt -= n;
                    let cyc = weapon.cyclic_rpm.v().max(1.0);
                    msm.ready_at = t + n as f64 * 60.0 / cyc + 0.3;
                }
            }
        }
        let db = weapon.report_db.v();
        self.w.noise.recent.push(Sound { pos: muzzle.xy(), db_1m: db, t, source: Some(op), kind: SoundKind::Shot });
        self.stimuli.push(Stimulus::Shot { shooter: op, from: muzzle.xy(), class, db_1m: db });
        self.w.log.push(Event::PlatformShot { t, platform: pid, mount: m as u8, by: op, round: weapon.name, from: muzzle.xy(), aim: aim2 });
        self.w.person_mut(op).nerve.last_fire_t = t;
        self.w.person_mut(op).last_shot_t = t;
        // A high-explosive round bursts where it ends (on the ground, a wall or a vehicle).
        if kind == Some(RoundKind::He) {
            let rt = self.w.catalogue.round(rid.unwrap()).clone();
            if let Some(frag) = rt.frag {
                let mut extra = vec![];
                for o in &outcomes {
                    let Some(end) = o.end else { continue };
                    extra.extend(self.he_burst(op, end, &rt, &frag, o.platform.as_ref().map(|s| s.platform), &mut rng));
                }
                outcomes.extend(extra);
            }
        }
        if self.defer_rounds { self.deferred_rounds.push((op, muzzle.xy(), class, outcomes, rng)); } else { self.resolve_rounds(op, muzzle.xy(), class, outcomes, &mut rng); }
    }

    /// A burst of an HE round (or a warhead) at `at`: its fragments (returned, to resolve with
    /// the shot), the sound and the blast, and its effect on external parts of vehicles close by.
    pub(super) fn he_burst(&mut self, by: PersonId, at: V3, rt: &RoundType, frag: &rb_core::data::FragSpec, _on: Option<PlatformId>, rng: &mut Rng) -> Vec<RoundOutcome> {
        let t = self.w.t;
        let outs = if self.w.blank_fire { vec![] } else { self.models.ballistics.shell(&self.w, by, at.xy(), frag, rng) };
        let db = 185.0;
        self.w.noise.recent.push(Sound { pos: at.xy(), db_1m: db, t, source: Some(by), kind: SoundKind::Explosion });
        self.stimuli.push(Stimulus::Blast { at: at.xy(), db_1m: db });
        self.w.log.push(Event::Detonation { t, at: at.xy() });
        for i in 0..self.w.platforms.len() {
            if self.w.platforms[i].pos.dist(at.xy()) > 6.0 { continue }
            let hit = rb_effects::armour::blast_outside(&self.w, i, at, rt.filler_kg, rng);
            let pid = self.w.platforms[i].id;
            for c in hit {
                let name = self.w.platform_type(pid).components[c].name;
                self.disable(pid, c, false, &format!("{name} by blast"));
            }
            // The crew feel it (shock, nerve).
            self.crew_shock(pid, by, 1.5, at.xy());
        }
        outs
    }

    fn crew_shock(&mut self, pid: PlatformId, by: PersonId, miss_m: f64, from: V2) {
        let crew: Vec<PersonId> = self.w.platform(pid).crew.iter().flatten().copied().filter(|&c| self.w.aboard_of(c).is_some()).collect();
        for c in crew { self.stimuli.push(Stimulus::NearMiss { shooter: by, victim: c, miss_m, supersonic: true, from }); }
    }

    /// Disable component `c` of a vehicle (and set it alight).
    fn disable(&mut self, pid: PlatformId, c: usize, fire: bool, why: &str) {
        let t = self.w.t;
        let ty = self.w.platform_type(pid).clone();
        let pl = self.w.platform_mut(pid);
        let was_move = pl.can_move(&ty);
        let was_gun = pl.gun_ok(&ty);
        pl.components[c] = CompState::Destroyed;
        let mut notes = vec![why.to_string()];
        if !pl.can_move(&ty) && was_move { notes.push("mobility kill".into()); pl.move_to = None; }
        if !pl.gun_ok(&ty) && was_gun { notes.push("firepower kill".into()); }
        if fire && pl.burning.is_none() {
            pl.burning = Some(t);
            notes.push(format!("{} fire", ty.components[c].name));
        }
        for n in notes { self.w.log.push(Event::PlatformState { t, platform: pid, what: n }); }
        if fire && ty.components[c].kind == ComponentKind::Ammo {
            let mut r = self.rng(&[tag::PLATFORM, 0xA770, pid.0 as u64, self.w.tick]);
            if r.chance(AMMO_EXPLODE_P) { self.catastrophe(pid, &mut r); }
        }
    }

    /// The ammunition goes up: the vehicle is gutted and the men still in it die or are
    /// terribly burned.
    fn catastrophe(&mut self, pid: PlatformId, rng: &mut Rng) {
        let t = self.w.t;
        if self.w.platform(pid).destroyed { return }
        let pm = self.w.platform_mut(pid);
        pm.destroyed = true; pm.burning.get_or_insert(t); pm.move_to = None; pm.speed = 0.0;
        self.w.log.push(Event::PlatformState { t, platform: pid, what: "destroyed (ammunition exploded)".into() });
        let crew: Vec<PersonId> = self.w.platform(pid).crew.iter().flatten().copied().filter(|&c| self.w.aboard_of(c).is_some()).collect();
        for c in crew {
            for _ in 0..3 {
                let hit = rb_core::ports::Hit { shooter: c, victim: c, region: [Region::Thorax, Region::Head, Region::Abdomen][rng.u64() as usize % 3], mechanism: Mechanism::Burn, energy_j: 3000.0, velocity: 0.0, range_m: 0.0 };
                self.w.log.push(Event::Hit { t, shooter: c, victim: c, region: hit.region, energy_j: hit.energy_j, range_m: 0.0 });
                self.models.body.apply_hit(&mut self.w, &hit, rng);
            }
        }
    }

    /// A round struck a vehicle: the armour, the effects behind it, the record of the hit.
    pub(super) fn platform_strike(&mut self, s: PlatformStrike, rng: &mut Rng) {
        let t = self.w.t;
        let pid = s.platform;
        let d = rb_effects::armour::defeat(&self.w, &s);
        let aft = rb_effects::armour::aftermath(&self.w, &s, &d, rng);
        let rname = s.round.map_or_else(|| self.w.person(s.shooter).kit.weapon.as_ref().map_or("bullet", |ws| self.w.catalogue.weapon(ws.ty).name), |r| self.w.catalogue.round(r).name);
        self.w.log.push(Event::PlatformHit { t, platform: pid, by: s.shooter, round: rname, part: s.part, face: s.face, los_mm: d.los_mm, pen_mm: d.pen_mm, perforated: d.perforated, range_m: s.range_m });
        let big = s.round.is_some_and(|r| self.w.catalogue.round(r).calibre_mm >= 20.0);
        if big || d.perforated { self.refine_platform(pid, "hit"); }
        let from = self.w.person(s.shooter).pos;
        self.crew_shock(pid, s.shooter, if d.perforated { 0.3 } else if big { 1.0 } else { 3.0 }, from);
        for h in &aft.wounds {
            self.w.log.push(Event::Hit { t, shooter: h.shooter, victim: h.victim, region: h.region, energy_j: h.energy_j, range_m: h.range_m });
            self.stimuli.push(Stimulus::Hit { shooter: h.shooter, victim: h.victim, region: h.region });
            self.loose_dirty = true;
            self.models.body.apply_hit(&mut self.w, h, rng);
        }
        let ty = self.w.platform_type(pid).clone();
        for &(c, fire) in &aft.components { self.disable(pid, c, fire, &format!("{} hit", ty.components[c].name)); }
        let rec = PlatformHit { t, by: s.shooter, round: rname, at: s.local, part: s.part, face: s.face, plate_mm: d.plate_mm, obliquity: d.obliquity, los_mm: d.los_mm, pen_mm: d.pen_mm,
            perforated: d.perforated, range_m: s.range_m, nearest: aft.nearest, effects: aft.notes.clone() };
        let pm = self.w.platform_mut(pid);
        if pm.hits.len() < 200 { pm.hits.push(rec); }
        // A range target is called knocked out at its first perforation (the umpire's rule).
        if pm.target && d.perforated && !pm.knocked_out {
            pm.knocked_out = true;
            self.w.log.push(Event::PlatformState { t, platform: pid, what: "knocked out (range target perforated)".into() });
        }
    }

    /// One tick of every vehicle: boardings and dismounts that are done, movement, turret, the
    /// crew carried, fires, knock-outs and the fidelity policy.
    pub(super) fn platforms_step(&mut self, dt: f64) {
        let t = self.w.t;
        if self.w.aboard.len() < self.w.persons.len() { self.w.aboard.resize(self.w.persons.len(), None); }
        // Boarding and getting out.
        let due: Vec<(PersonId, Time, Option<(PlatformId, u8)>)> = { let (d, k): (Vec<_>, Vec<_>) = std::mem::take(&mut self.plat.pending).into_iter().partition(|x| x.1 <= t); self.plat.pending = k; d };
        for (who, _, b) in due {
            match b {
                Some((pid, slot)) => {
                    if !self.w.person(who).can_act() { self.w.platform_mut(pid).crew[slot as usize] = None; continue }
                    self.w.aboard[who.0 as usize] = Some(Aboard { platform: pid, slot });
                    let pm = self.w.person_mut(who);
                    pm.posture = Posture::Kneeling; pm.busy = Busy::Free;
                    self.w.log.push(Event::Boarded { t, who, platform: pid, slot });
                    self.refine_platform(pid, "boarding");
                }
                None => {
                    let Some(a) = self.w.aboard_of(who) else { continue };
                    if !self.w.person(who).can_act() { continue }
                    let pl = self.w.platform(a.platform);
                    let ty = self.w.catalogue.platform(pl.ty);
                    let seat = ty.slots[a.slot as usize].seat;
                    let side = if seat.y >= 0.0 { 1.0 } else { -1.0 };
                    let out = pl.pos + V2::from_angle(pl.heading).perp() * (side * (0.5 * ty.hull.width_m + 1.2)) + V2::from_angle(pl.heading) * (-0.5);
                    let out = self.w.terrain.clamp(out);
                    let pid = a.platform;
                    self.w.platform_mut(pid).crew[a.slot as usize] = None;
                    self.w.aboard[who.0 as usize] = None;
                    let pm = self.w.person_mut(who);
                    pm.pos = out; pm.posture = Posture::Kneeling; pm.busy = Busy::Free; pm.move_to = None; pm.vel = V2::ZERO;
                    self.w.log.push(Event::Dismounted { t, who, platform: pid });
                    self.loose_dirty = true;
                }
            }
        }
        for i in 0..self.w.platforms.len() { self.platform_move(i, dt); }
        // Fires and knock-outs.
        for i in 0..self.w.platforms.len() {
            let pid = self.w.platforms[i].id;
            if let Some(since) = self.w.platforms[i].burning {
                let mut r = self.rng(&[tag::PLATFORM, 0xB0B, i as u64, self.w.tick]);
                let crew: Vec<PersonId> = self.w.platforms[i].crew.iter().flatten().copied().filter(|&c| self.w.aboard_of(c).is_some() && !self.w.person(c).body.dead).collect();
                for c in crew {
                    if r.chance(BURN_RATE_S * dt) {
                        let hit = rb_core::ports::Hit { shooter: c, victim: c, region: [Region::ArmL, Region::ArmR, Region::Head, Region::Thorax, Region::LegL][r.u64() as usize % 5], mechanism: Mechanism::Burn, energy_j: 600.0, velocity: 0.0, range_m: 0.0 };
                        self.w.log.push(Event::Hit { t, shooter: c, victim: c, region: hit.region, energy_j: hit.energy_j, range_m: 0.0 });
                        self.models.body.apply_hit(&mut self.w, &hit, &mut r);
                    }
                }
                if t - since > BURN_OUT_S && !self.w.platforms[i].destroyed { self.catastrophe(pid, &mut r); }
            }
            let pl = &self.w.platforms[i];
            let ty = self.w.catalogue.platform(pl.ty);
            let ko = pl.destroyed || pl.burning.is_some() || (!pl.target && ((!pl.can_move(ty) && !pl.gun_ok(ty)) || able_aboard(&self.w, pl) == 0));
            if ko && !pl.knocked_out {
                self.w.platforms[i].knocked_out = true;
                self.w.platforms[i].move_to = None;
                self.w.log.push(Event::PlatformState { t, platform: pid, what: "knocked out".into() });
            }
        }
        if self.w.tick % self.periods.fidelity == 0 { self.platform_policy(); }
    }

    /// Coarse or fine (docs/14 §5): fine while an able enemy on foot is near, after a hit,
    /// boarding or dismounting, or with a seat aboard; else coarse.
    fn platform_policy(&mut self) {
        let t = self.w.t;
        for i in 0..self.w.platforms.len() {
            let pl = &self.w.platforms[i];
            let near = self.w.persons.iter().any(|p| p.side != pl.side && able(p) && self.w.aboard_of(p.id).is_none() && p.pos.dist_le(pl.pos, REFINE_FOOT_M));
            let seat = pl.crew.iter().flatten().any(|c| self.seats.contains(c));
            let busy = self.plat.pending.iter().any(|x| pl.crew.contains(&Some(x.0)));
            let want_fine = near || seat || busy || t - pl.refined_at < REFINE_HIT_S || !self.policy.enabled;
            let pid = pl.id;
            if want_fine && pl.coarse { self.refine_platform(pid, if near { "infantry near" } else if seat { "seat" } else { "recent" }); }
            else if !want_fine && !pl.coarse {
                self.w.platforms[i].coarse = true;
                self.w.log.push(Event::PlatformState { t, platform: pid, what: "coarsened".into() });
            }
        }
    }

    /// Terrain speed of a vehicle at `p` heading `dir`: cross-country speed reduced by woods and
    /// slope (0 on a slope steeper than it climbs).
    fn terrain_speed(&self, ty: &PlatformType, p: V2, dir: V2) -> f64 {
        let (vh, vk) = self.w.terrain.veg_at(p);
        let veg = if vh > 2.0 { 1.0 / (1.0 + 3.0 * vk) } else if vh > 0.5 { 1.0 / (1.0 + vk) } else { 1.0 };
        let slope = self.w.terrain.slope(p, dir);
        let max = ty.mobility.max_slope.v().tan();
        let sl = if slope > max { 0.0 } else if slope > 0.0 { 1.0 - 0.6 * slope / max } else { 1.0 };
        ty.mobility.cross_mps.v() * veg * sl
    }

    fn platform_move(&mut self, i: usize, dt: f64) {
        let t = self.w.t;
        let ty = self.w.catalogue.platform(self.w.platforms[i].ty).clone();
        let pid = self.w.platforms[i].id;
        // Turret.
        {
            let pl = &mut self.w.platforms[i];
            if ty.turret.is_some() && pl.gun_ok(&ty) {
                let d = rb_core::geom::angle_diff(pl.turret_to, pl.turret_az);
                let step = ty.mobility.turret_rad_s.v() * dt;
                pl.turret_az = rb_core::geom::angle_diff(pl.turret_az + d.clamp(-step, step), 0.0);
            }
        }
        let pl = &self.w.platforms[i];
        let driver_ok = pl.crew_in(&ty, SlotRole::Driver).is_some_and(|d| able(self.w.person(d)) && self.w.aboard_of(d).is_some());
        let mut v_target = 0.0;
        let mut heading = pl.heading;
        let accel = ty.mobility.accel_mps2.v();
        if let (Some(dest), true, true) = (pl.move_to, driver_ok, pl.can_move(&ty) && !pl.knocked_out) {
            let d = dest - pl.pos;
            let dist = d.len();
            if dist < 1.5 { self.w.platforms[i].move_to = None; } else {
                let want = d.angle();
                let dh = rb_core::geom::angle_diff(want, heading);
                let step = ty.mobility.turn_rad_s.v() * dt;
                heading += dh.clamp(-step, step);
                let dir = V2::from_angle(heading);
                let cmd = if pl.speed_cmd > 0.0 { pl.speed_cmd } else { f64::INFINITY };
                v_target = self.terrain_speed(&ty, pl.pos, dir).min(cmd).min((2.0 * accel * dist).sqrt());
                // Turning hard: it slows to pivot (grade D).
                if dh.abs() > 0.8 { v_target *= 0.2; } else if dh.abs() > 0.3 { v_target *= 0.6; }
            }
        }
        let pl = &self.w.platforms[i];
        let mut speed = pl.speed + (v_target - pl.speed).clamp(-2.0 * accel * dt, accel * dt);
        if speed.abs() < 1e-3 { speed = 0.0; }
        let dir = V2::from_angle(heading);
        let mut next = pl.pos + dir * (speed * dt);
        // Walls: the hull's front crossing a wall. A low one is climbed slowly; one it can push
        // through (a hedge) holds it for the breach time, then a gap is cut; any other stops it.
        let half = 0.5 * ty.hull.length_m;
        if speed > 0.0 && !self.w.terrain.walls.is_empty() {
            let (a, b) = (pl.pos + dir * half, next + dir * (half + 0.3));
            let mut hit: Option<(usize, f64, rb_core::terrain::Material)> = None;
            self.w.terrain.for_walls_crossing(a, b, |wi, w| {
                if rb_core::geom::seg_intersect(a, b, w.a, w.b).is_some() && hit.is_none_or(|h| w.height_m > h.1) { hit = Some((wi, w.height_m, w.material)); }
            });
            if let Some((wi, h, mat)) = hit {
                if h <= CLIMB_MAX_M { speed = speed.min(CLIMB_MPS); next = pl.pos + dir * (speed * dt); }
                else if let Some(&(_, secs)) = ty.mobility.breach.iter().find(|b| b.0 == mat) {
                    match self.w.platforms[i].breaching {
                        Some((w0, done)) if w0 == wi && t >= done => {
                            let w = &self.w.terrain.walls[wi];
                            let at = { let (_, u) = rb_core::geom::seg_intersect(a, b, w.a, w.b).unwrap_or((0.0, 0.5)); w.a.lerp(w.b, u) };
                            self.w.terrain.cut_gaps(mat, &[at], ty.hull.width_m + 1.0);
                            self.w.platforms[i].breaching = None;
                            self.w.log.push(Event::PlatformState { t, platform: pid, what: format!("breached {mat:?}") });
                        }
                        Some((w0, _)) if w0 == wi => { speed = 0.0; next = self.w.platforms[i].pos; }
                        _ => { self.w.platforms[i].breaching = Some((wi, t + secs)); speed = 0.0; next = self.w.platforms[i].pos; }
                    }
                } else { speed = 0.0; next = self.w.platforms[i].pos; }
            }
        }
        // Other vehicles: no two hulls overlap (footprints as discs of half their width along
        // the hull's axis, i.e. capsules).
        if speed != 0.0 {
            let cap = |p: V2, h: f64, l: f64| { let ax = V2::from_angle(h) * (0.5 * l); (p - ax, p + ax) };
            let (a0, a1) = cap(next, heading, ty.hull.length_m - ty.hull.width_m);
            for (j, o) in self.w.platforms.iter().enumerate() {
                if j == i { continue }
                let oty = self.w.catalogue.platform(o.ty);
                let (b0, b1) = cap(o.pos, o.heading, oty.hull.length_m - oty.hull.width_m);
                if seg_seg_dist(a0, a1, b0, b1) < 0.5 * (ty.hull.width_m + oty.hull.width_m) && next.dist(o.pos) < self.w.platforms[i].pos.dist(o.pos) { speed = 0.0; next = self.w.platforms[i].pos; break }
            }
        }
        // Men in its path: an able man on foot steps out of the way; it halts for a friend who
        // cannot; anyone else is driven over (an event, and a crushing wound) unless he lies in
        // a hole it passes over.
        if speed != 0.0 {
            let side = self.w.platforms[i].side;
            let n = self.w.persons.len();
            for k in 0..n {
                let q = &self.w.persons[k];
                if self.w.aboard_of(q.id).is_some() || q.out_of_action && q.side == side { continue }
                let rel = (q.pos - next).rotate(-heading);
                if rel.x.abs() > half + 0.4 || rel.y.abs() > 0.5 * ty.hull.width_m + 0.3 { continue }
                if able(q) && !matches!(q.busy, Busy::ChangingPosture { .. }) {
                    let s = if rel.y >= 0.0 { 1.0 } else { -1.0 };
                    let to = next + (V2::new(rel.x, s * (0.5 * ty.hull.width_m + 0.8))).rotate(heading);
                    let to = self.w.terrain.clamp(to);
                    self.w.persons[k].pos = to;
                    continue;
                }
                if q.side == side { speed = 0.0; next = self.w.platforms[i].pos; break }
                if self.w.terrain.excavation_at(q.pos).is_some() { continue }
                let qid = q.id;
                if !q.body.dead && !self.plat_runover(qid) {
                    let mut r = self.rng(&[tag::PLATFORM, 0x2E7, k as u64, self.w.tick]);
                    self.w.log.push(Event::RunOver { t, platform: pid, who: qid });
                    let hit = rb_core::ports::Hit { shooter: qid, victim: qid, region: Region::Thorax, mechanism: Mechanism::Blunt, energy_j: 20000.0, velocity: 0.0, range_m: 0.0 };
                    self.models.body.apply_hit(&mut self.w, &hit, &mut r);
                    self.loose_dirty = true;
                }
            }
        }
        let pl = &mut self.w.platforms[i];
        pl.heading = rb_core::geom::angle_diff(heading, 0.0);
        pl.speed = speed;
        pl.pos = self.w.terrain.clamp(next);
        // The crew are carried: each at his seat, facing the way his part faces.
        let pl = self.w.platforms[i].clone();
        for (s, c) in pl.crew.iter().enumerate() {
            let Some(c) = *c else { continue };
            if self.w.aboard_of(c).is_none() { continue }
            let sl = &ty.slots[s];
            let p = pl.to_world(&ty, sl.part, sl.seat).xy();
            let facing = if sl.part == Part::Turret { pl.turret_bearing() } else { pl.heading } + sl.ports.first().map_or(0.0, |v| v.az);
            let pm = &mut self.w.persons[c.0 as usize];
            pm.pos = p; pm.vel = V2::from_angle(pl.heading) * pl.speed; pm.facing = facing; pm.move_to = None;
        }
    }

    /// Was he already run over (logged once)?
    fn plat_runover(&self, who: PersonId) -> bool { self.w.log.events.iter().rev().take(2000).any(|e| matches!(e, Event::RunOver { who: w, .. } if *w == who)) }
}

/// Distance between segments a0-a1 and b0-b1.
fn seg_seg_dist(a0: V2, a1: V2, b0: V2, b1: V2) -> f64 {
    if rb_core::geom::seg_intersect(a0, a1, b0, b1).is_some() { return 0.0 }
    let d = |p: V2, s0: V2, s1: V2| rb_core::geom::point_segment(p, s0, s1).0;
    d(a0, b0, b1).min(d(a1, b0, b1)).min(d(b0, a0, a1)).min(d(b1, a0, a1))
}

use rb_core::body::{Mechanism, Region};
use rb_core::geom::V3;
