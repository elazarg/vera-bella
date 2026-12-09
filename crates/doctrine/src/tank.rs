//! Vehicles and the men who fight them (docs/14 §7): a first, coarse tank crew drill and the
//! infantry anti-tank man's stalk.
//!
//! [`Crew`]: the man who commands the vehicle (its commander, else the first able man by seat:
//! gunner, loader, driver, bow gunner) drives it to its order's place and fights it: an enemy
//! armoured vehicle first (armour-piercing from the halt), else enemy infantry (machine guns;
//! high explosive at a group or a man in cover); the hatch shut under fire or with enemy
//! infantry close; the vehicle left when it burns, is knocked out or his nerve breaks. The
//! other crewmen do what he orders (the kernel lays the mounts by their seats).
//!
//! [`TankHunt`]: a man with an anti-tank weapon works toward the flank of an enemy tank he
//! knows of to within his weapon's range and fires from kneeling once aimed.
use crate::util::current_order;
use rb_core::c2::Task;
use rb_core::control::{Act, AimPoint, Observation, VehicleView};
use rb_core::data::WeaponClass;
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::platform::{PlatformClass, RoundKind, SlotRole};
use rb_core::{Time, V2};

/// Infantry engaged by the machine guns out to this range, m, and by high explosive out to
/// this (grade T, docs/13 §4).
pub const MG_RANGE_M: f64 = 600.0;
pub const HE_RANGE_M: f64 = 1200.0;
/// Enemy armour engaged out to this range, m (grade T: US and German doctrine opened at
/// 600-1000 m against tanks; docs/13 §2.4).
pub const AP_RANGE_M: f64 = 1400.0;
/// Armour whose shown face our gun does not beat is not engaged beyond this range, m (a crew
/// does not give itself away for nothing; within it a lucky hit on a sight, a track or a gun is
/// worth trying; grade T).
pub const AP_HOPELESS_M: f64 = 500.0;
/// A vehicle holding fire (an order without fire at will: an ambush) opens up when enemy
/// armour comes within this range, m, or when fired on (grade T).
pub const AMBUSH_M: f64 = 400.0;
/// The hatch is shut while fire came in within this many seconds or enemy infantry are within
/// `HATCH_SHUT_M` (grade T).
pub const HATCH_SHUT_S: f64 = 30.0;
pub const HATCH_SHUT_M: f64 = 150.0;
/// Infantry anti-tank weapons: fired within this range, m, stalked from up to this (grade T;
/// drafts/platforms.toml bazooka effective 120 m, Panzerfaust 60 m nominal 60).
pub const AT_FIRE_M: f64 = 90.0;
pub const AT_STALK_M: f64 = 400.0;
/// Aiming time before an anti-tank shot, s (grade T).
pub const AT_AIM_S: f64 = 2.0;
/// Reversing out of the sight of a tank whose gun beats our front and whose front our gun
/// does not beat: this far back at most, m, then hold this long before going on, s (grade T;
/// US crews' practice against Panthers: back into defilade and look for a flank).
pub const BACK_OFF_M: f64 = 40.0;
pub const BACK_HOLD_S: f64 = 60.0;

fn rank(r: SlotRole) -> u8 { match r { SlotRole::Commander => 0, SlotRole::Gunner => 1, SlotRole::Loader => 2, SlotRole::Driver => 3, SlotRole::BowGunner => 4, SlotRole::Passenger => 5 } }

/// Does he command his vehicle (the first able man by seat)?
pub fn commands(v: &VehicleView) -> bool {
    let best = v.crew.iter().enumerate().filter(|(_, c)| c.1).min_by_key(|(s, c)| (rank(c.0), *s)).map(|(s, _)| s);
    best == Some(v.slot as usize)
}

/// The place an order sends a vehicle to, and the area it is to fire on.
fn task_place(t: &Task) -> (Option<V2>, Option<V2>) {
    match *t {
        Task::Move { to, .. } => (Some(to), None),
        Task::Assault { obj } => (Some(obj), None),
        Task::Withdraw { to } => (Some(to), None),
        Task::Rally { at } => (Some(at), None),
        Task::Defend { pos, .. } => (Some(pos), None),
        Task::SupportByFire { pos, target } => (Some(pos), Some(target)),
        Task::Suppress { target } => (None, Some(target)),
        Task::Halt => (None, None),
    }
}

/// The crew drill of a man aboard a vehicle.
#[derive(Default)]
pub struct Crew {
    pub why: &'static str,
    /// He got out of a knocked-out vehicle: he keeps away from it and the enemy.
    pub bailed: Option<V2>,
    /// 0: just out; 1: behind the hull; 2: crawling back clear.
    bail_stage: u8,
    /// Backing out of a frontal threat's sight: the place backed to, and holding until.
    backing: Option<(V2, Time)>,
}

impl Crew {
    pub fn step(&mut self, obs: &Observation, v: &VehicleView) -> Vec<Act> {
        let t = obs.t;
        let me = obs.me;
        // Get out of a vehicle that burns or is finished, that a round has gone through (crews
        // bailed out of a tank once it was penetrated, as a rule: about one crewman lost per tank
        // knocked out, docs/13 §4.2), or when his nerve goes.
        if v.burning || v.knocked_out || v.perforated_at.is_some() || (me.nerve == NerveState::Broken && obs.belief.under_fire_at.is_some_and(|u| t - u < 30.0)) {
            self.why = "bail out";
            if self.bailed.is_some() { return vec![] } // getting out already
            self.bailed = Some(v.pos);
            return vec![Act::Dismount];
        }
        if !commands(v) { self.why = "crew"; return vec![] }
        let mut acts = vec![];
        let under_fire = obs.belief.under_fire_at.is_some_and(|u| t - u < HATCH_SHUT_S);
        let enemy_inf: Vec<(V2, f64, rb_core::belief::ContactKey, bool)> = obs.belief.contacts.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.down && (c.visible || t - c.last_seen < 10.0 || t - c.last_fired < 10.0))
            .map(|c| (c.pos, c.pos.dist(v.pos), c.key, c.visible)).collect();
        let close_inf = enemy_inf.iter().any(|c| c.1 < HATCH_SHUT_M);
        if v.has_hatch {
            let shut = under_fire || close_inf;
            if v.hatch_open && shut { acts.push(Act::Hatch(false)); } else if !v.hatch_open && !shut && v.role == SlotRole::Commander && obs.belief.under_fire_at.is_none_or(|u| t - u > 90.0) { acts.push(Act::Hatch(true)); }
        }
        let order = current_order(obs.billet, &[&obs.belief.orders], t, &[]);
        let (place, area) = order.as_ref().map_or((None, None), |o| task_place(&o.task));
        let withdrawing = order.as_ref().is_some_and(|o| matches!(o.task, Task::Withdraw { .. }));
        // Fire only on order (or in self-defence) when the order holds fire.
        let sprung = obs.belief.vehicles.iter().any(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && c.visible && c.pos.dist(v.pos) < AMBUSH_M);
        let hold_fire = order.as_ref().is_some_and(|o| !o.fire_at_will) && !under_fire && !sprung;
        // Targets: enemy armour first (the most dangerous: closest, with its gun on us).
        let foe = obs.belief.vehicles.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && (c.visible || t - c.last_seen < 15.0) && !c.heard_only)
            .filter(|c| c.class.is_some_and(|k| k != PlatformClass::Truck))
            .map(|c| {
                let r = c.pos.dist(v.pos);
                let to_us = (v.pos - c.pos).angle();
                let aim = c.turret_bearing.unwrap_or(c.heading);
                let on_us = rb_core::geom::angle_diff(aim, to_us).abs() < 0.3;
                // Which face it shows us, and whether our gun beats it there (a type we know).
                let front = rb_core::geom::angle_diff(c.heading, to_us).abs() < 0.8;
                let fa = v.foes.iter().find(|f| f.key == c.key);
                let we_beat = fa.is_none_or(|f| if front { f.we_beat_front } else { f.we_beat_side });
                let threat = on_us && front && fa.is_some_and(|f| f.it_beats_our_front && !f.we_beat_front);
                (r * if on_us { 0.5 } else { 1.0 } * if we_beat { 1.0 } else { 2.0 }, r, c.key, c.pos, threat && c.visible, we_beat)
            })
            .filter(|x| x.1 < AP_RANGE_M && !hold_fire)
            .collect::<Vec<_>>();
        // The threat to back away from (the most pressing one), and the armour to engage (one
        // whose shown face we beat, or any within `AP_HOPELESS_M`).
        let threat = foe.iter().filter(|x| x.4).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.3);
        let foe = foe.into_iter().filter(|x| x.5 || x.1 < AP_HOPELESS_M).min_by(|a, b| a.0.total_cmp(&b.0));
        // A frontal threat (its gun on us, its front proof against ours, ours not against its):
        // back out of its sight, then hold before going on (the order's place).
        if let Some((pos, until)) = self.backing {
            if t > until { self.backing = None; }
            else if v.reversing && (threat.is_none() || v.pos.dist(pos) < 3.0) { self.why = "backed out: hold"; self.backing = Some((v.pos, until)); return vec![Act::Drive { to: None, speed: 0.0 }] }
        }
        if let (Some(tp), true, None) = (threat, v.can_move && !withdrawing, self.backing) {
            {
                let back = v.pos - (tp - v.pos).norm() * BACK_OFF_M;
                let back = obs.map.clamp(back);
                self.backing = Some((back, t + BACK_HOLD_S));
                self.why = "back out of a frontal threat";
                let mut acts = vec![Act::Drive { to: Some(back), speed: -1.0 }];
                if v.has_hatch && v.hatch_open { acts.push(Act::Hatch(false)); }
                return acts
            }
        }
        let holding = self.backing.is_some();
        let gun = v.mounts.iter().position(|m| m.gun && m.operator_able);
        let ready_gun = gun.filter(|&g| v.gun_ok && v.mounts[g].ready);
        let round_of = |g: usize, want: &[RoundKind]| -> Option<rb_core::platform::RoundTypeId> {
            let m = &v.mounts[g];
            m.stowed.iter().filter(|s| want.contains(&s.1) && s.2 > 0).map(|s| s.0).next()
                .or_else(|| m.loaded.filter(|r| m.stowed.iter().any(|s| s.0 == *r && want.contains(&s.1))))
        };
        let mut halt = false;
        let mut fired = false;
        if let Some((_, r, key, pos, _, _)) = foe {
            // Armour: turn the turret on it, halt, fire armour-piercing.
            acts.push(Act::Traverse((pos - v.pos).angle()));
            if !withdrawing { halt = true; }
            if let Some(g) = ready_gun {
                if let Some(rd) = round_of(g, &[RoundKind::Ap, RoundKind::Apcr, RoundKind::Heat]) {
                    acts.push(Act::FireMount { mount: g as u8, at: AimPoint::Contact(key), round: Some(rd), rounds: 1 });
                    fired = true;
                }
            }
            self.why = if r < 400.0 { "engage tank close" } else { "engage tank" };
        }
        if !fired {
            // Infantry: the nearest seen; MGs, or HE at a group or a man under cover.
            let tgt = enemy_inf.iter().filter(|c| c.1 < HE_RANGE_M && !hold_fire).min_by(|a, b| a.1.total_cmp(&b.1)).copied();
            if let Some((pos, r, key, vis)) = tgt {
                if foe.is_none() { acts.push(Act::Traverse((pos - v.pos).angle())); }
                let group = enemy_inf.iter().filter(|c| c.0.dist(pos) < 15.0).count();
                let at = if vis { AimPoint::Contact(key) } else { AimPoint::Area(pos) };
                let mut done = false;
                if (group >= 3 || !vis || r > MG_RANGE_M) && r > 60.0 {
                    if let (Some(g), true) = (ready_gun, foe.is_none()) {
                        if let Some(rd) = round_of(g, &[RoundKind::He]) {
                            acts.push(Act::FireMount { mount: g as u8, at, round: Some(rd), rounds: 1 });
                            done = true;
                            self.why = "HE on infantry";
                        }
                    }
                }
                if !done && r < MG_RANGE_M {
                    for (k, m) in v.mounts.iter().enumerate() {
                        if m.gun || !m.ready || !m.usable || m.belt == 0 { continue }
                        if m.turret && foe.is_some() { continue }
                        if let Some((h, half)) = m.arc { if rb_core::geom::angle_diff((pos - v.pos).angle(), h).abs() > half { continue } }
                        let burst = if r < 200.0 { 15 } else { 25 };
                        acts.push(Act::FireMount { mount: k as u8, at, round: None, rounds: burst });
                        self.why = "MG on infantry";
                    }
                }
            } else if let (Some(a), Some(g)) = (area, ready_gun) {
                // An area to fire on (support by fire, suppress): HE and the coax.
                acts.push(Act::Traverse((a - v.pos).angle()));
                if let Some(rd) = round_of(g, &[RoundKind::He]) { acts.push(Act::FireMount { mount: g as u8, at: AimPoint::Area(a), round: Some(rd), rounds: 1 }); }
                self.why = "fire on area";
            }
        }
        // Movement: to the order's place, halting to fight armour.
        let drive_to = if halt || holding || !v.can_move { None } else { place.filter(|p| p.dist(v.pos) > 6.0) };
        match drive_to {
            Some(p) if v.moving_to.is_none_or(|m| m.dist(p) > 2.0) => { acts.push(Act::Drive { to: Some(p), speed: 0.0 }); if self.why.is_empty() || self.why == "crew" { self.why = "drive"; } }
            None if v.moving_to.is_some() && !v.reversing => acts.push(Act::Drive { to: None, speed: 0.0 }),
            _ => {}
        }
        if acts.is_empty() { self.why = "watch"; }
        acts
    }

    /// A crewman on foot after bailing out: away from the wreck and the enemy, then down.
    pub fn bailed_out(&mut self, obs: &Observation) -> Option<Vec<Act>> {
        let wreck = self.bailed?;
        if obs.vehicle.is_some() { return None }
        let me = obs.me;
        // Down behind the hull, away from the threat, first (crossing open ground upright under
        // the fire that knocked the vehicle out is what killed bailed-out crews); then, once the
        // fire has slackened, crawl back out of it (grade T).
        let threat = obs.belief.threat_bearing.map(V2::from_angle).unwrap_or_else(|| (wreck - me.pos).norm());
        match self.bail_stage {
            0 => {
                self.bail_stage = 1;
                self.why = "bailed out: behind the hull";
                return Some(vec![Act::Move { to: obs.map.clamp(wreck - threat * 4.0), pace: Pace::Rush }]);
            }
            1 if me.moving_to.is_none() && obs.belief.under_fire_at.is_none_or(|u| obs.t - u > 45.0) => {
                self.bail_stage = 2;
                self.why = "bailed out: crawl clear";
                return Some(vec![Act::Move { to: obs.map.clamp(wreck - threat * 100.0), pace: Pace::Crawl }]);
            }
            _ => {}
        }
        if me.moving_to.is_none() && me.posture != Posture::Prone { return Some(vec![Act::Posture(Posture::Prone)]) }
        Some(vec![])
    }
}

/// The anti-tank man's stalk and shot.
#[derive(Default)]
pub struct TankHunt { pub why: &'static str, aimed_at: Option<(rb_core::belief::ContactKey, Time)> }

impl TankHunt {
    pub fn step(&mut self, obs: &Observation) -> Option<Vec<Act>> {
        let me = obs.me;
        if me.weapon != Some(WeaponClass::AntiTank) || me.loaded + me.spare == 0 { return None }
        if matches!(me.nerve, NerveState::Pinned | NerveState::FallingBack | NerveState::Broken) { return None }
        let t = obs.t;
        let (r, key, pos, vis, heading) = obs.belief.vehicles.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && t - c.last_seen < 30.0)
            .map(|c| (c.pos.dist(me.pos), c.key, c.pos, c.visible, c.heading))
            .filter(|x| x.0 < AT_STALK_M)
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        if r <= AT_FIRE_M && vis {
            let mut acts = vec![];
            if me.posture == Posture::Prone { acts.push(Act::Posture(Posture::Kneeling)); }
            let at = AimPoint::Contact(key);
            match self.aimed_at {
                Some((k, since)) if k == key && me.aiming == Some(at) && t - since >= AT_AIM_S && me.loaded > 0 => {
                    acts.push(Act::Fire { at, rounds: 1 });
                    self.aimed_at = None;
                    self.why = "fire at tank";
                }
                Some((k, _)) if k == key && me.aiming == Some(at) => { self.why = "aim at tank"; }
                _ => { acts.push(Act::Aim(at)); self.aimed_at = Some((key, t)); self.why = "aim at tank"; }
            }
            if me.loaded == 0 { acts = vec![Act::Reload]; self.why = "reload AT"; }
            return Some(acts)
        }
        // Stalk: to a point at firing range off its flank, on his own side of it, crawling when close.
        let side = V2::from_angle(heading).perp();
        let s = if (me.pos - pos).dot(side) >= 0.0 { 1.0 } else { -1.0 };
        let to = pos + side * (s * 0.8 * AT_FIRE_M);
        let pace = if r < 200.0 { Pace::Crawl } else { Pace::Quick };
        self.why = "stalk tank";
        if me.moving_to.is_some_and(|m| m.dist(to) < 10.0) { return Some(vec![]) }
        Some(vec![Act::Move { to: obs.map.clamp(to), pace }])
    }
}
