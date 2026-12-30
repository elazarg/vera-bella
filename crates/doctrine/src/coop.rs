//! Infantry and tanks (docs/15-combined-arms.md): what a man on foot does about an enemy tank,
//! and how infantry leaders work with their own tanks.
//!
//! [`Coop::react`]: a man without the means to fight a tank gets out of its path, into cover
//! from its guns, lies low in his hole and lets it pass (holding his fire while its gun is on
//! him), or withdraws when he is in the open close to it with nothing to fight it with; near a
//! friendly tank under fire he takes cover behind it. [`Coop::cover_fire`]: riflemen and gunners
//! fire on an enemy tank close by when they have no other target, to drive its commander down
//! and blind it for the anti-tank men (rb-doctrine `tank::TankHunt` stalks and fires; close
//! assault there too). [`Coop::leader`]: a leader of infantry advancing with tanks halts his
//! platoon in open country until the tanks are level with it, calls them on, shows them targets
//! (tracer, telephone, hull, radio) and warns them of enemy armour.
use crate::individual::Sit;
use crate::tank::close_country;
use crate::util::{can_say, in_cut, prepared_position, Motion, Plan};
use rb_core::belief::{ContactKey, VehicleContact};
use rb_core::c2::{Addressee, Channel, Command, Content, Net, Report};
use rb_core::control::{Act, AimPoint, Observation};
use rb_core::data::WeaponClass;
use rb_core::geom::angle_diff;
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::platform::key_platform;
use rb_core::{Time, V2};

/// An enemy tank within this, m, is reacted to (grade T).
pub const TANK_NEAR_M: f64 = 250.0;
/// A tank's path: a man ahead of it within this along and this across its heading, m (hull
/// half width ~1.5 m plus room; grade T).
pub const PATH_AHEAD_M: f64 = 70.0;
pub const PATH_SIDE_M: f64 = 6.0;
/// Its gun bears on him within this, rad (grade T).
pub const GUN_ON_RAD: f64 = 0.35;
/// Cover searched within this, m.
pub const COVER_M: f64 = 25.0;

crate::doctrine_table! {
/// Infantry with tanks and against them (`[doctrine.<id>.coop]`, docs/15; docs/12 §7a).
CoopDoctrine {
    /// He withdraws when in the open within this of a tank, with no anti-tank weapon of his own and
    /// no tank of ours within `own_tank_m`, m (grade T).
    withdraw_m: 150.0,
    own_tank_m: 300.0,
    /// Small-arms fire on an enemy tank (at its vision slits and hatches, to blind it: FM 21-100,
    /// 1941; FM 7-10, 1944; Merkblatt "Panzernahbekämpfung", 1944; grade C) from within this, m.
    blind_fire_m: 200.0,
    /// Infantry advancing with tanks in open country halt when they are this far ahead of the
    /// leading tank, m, until it comes level (grade D; FM 17-36, 1944).
    inf_ahead_open_m: 40.0,
    /// A leader shows a target to a tank within this, m, at most every this many s; warns it of a
    /// given enemy vehicle once per this many s (grade T).
    show_m: 500.0,
    show_every_s: 30.0,
    warn_every_s: 90.0,
    /// He goes to a tank to talk to it (telephone or hull) when it is within this, m (grade T).
    go_to_tank_m: 40.0,
}
}


fn enemy_tank(obs: &Observation, c: &VehicleContact) -> bool {
    c.side.is_some_and(|s| s != obs.me.side) && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && (c.visible || obs.t - c.last_seen < 15.0 || obs.t - c.last_heard < 5.0)
}
fn own_tank(obs: &Observation, c: &VehicleContact) -> bool {
    c.side == Some(obs.me.side) && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && obs.t - c.last_seen.max(c.last_heard) < 60.0
}

/// A man's means against tanks: an AT weapon in hand or slung, with rounds.
pub(crate) fn has_at(obs: &Observation) -> bool {
    let me = obs.me;
    (me.weapon == Some(WeaponClass::AntiTank) && me.loaded + me.spare > 0) || (me.second == Some(WeaponClass::AntiTank) && me.second_rounds > 0)
}

#[derive(Default)]
pub struct Coop {
    /// Platoon halted for the tanks to come level (the Halt given).
    waiting: bool,
    last_show: Time,
    warned: Vec<(ContactKey, Time)>,
    last_blind_fire: Time,
    /// A message he is taking to a tank by hand (telephone or hull): the tank's key, the content.
    errand: Option<(ContactKey, Content, Time)>,
    /// Tanks found to have no telephone (he climbs on the hull instead).
    no_phone: Vec<ContactKey>,
}

impl Coop {
    /// Reactions of a man on foot to enemy tanks, and the use of our own as cover.
    pub(crate) fn react(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, doc: &crate::DoctrineParams) {
        let cd = &doc.coop;
        let me = obs.me;
        let t = obs.t;
        if matches!(me.nerve, NerveState::Broken | NerveState::FallingBack) { return }
        let near = obs.belief.vehicles.iter().filter(|c| enemy_tank(obs, c)).map(|c| (c.pos.dist(me.pos), c)).min_by(|a, b| a.0.total_cmp(&b.0));
        let own_near = obs.belief.vehicles.iter().filter(|c| own_tank(obs, c)).map(|c| (c.pos.dist(me.pos), c)).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((r, c)) = near.filter(|x| x.0 < TANK_NEAR_M) {
            let hole = in_cut(obs.map, me.pos);
            let fwd = V2::from_angle(c.heading);
            let rel = me.pos - c.pos;
            let ahead = rel.dot(fwd);
            let lat = rel.cross(fwd);
            // In its path: out of the way (a man in a hole stays in it: it passes over him).
            if c.moving && ahead > 0.0 && ahead < PATH_AHEAD_M && lat.abs() < PATH_SIDE_M {
                if hole {
                    plan.stay(85, "tank: down in the hole, let it pass over");
                    plan.set_posture(85, Posture::Prone);
                    plan.hold_fire = true;
                } else {
                    let s = if lat >= 0.0 { 1.0 } else { -1.0 };
                    // (`cross` is positive to the right of its heading)
                    let to = obs.map.clamp(me.pos - fwd.perp() * (s * (PATH_SIDE_M + 6.0 - lat.abs()).max(4.0)));
                    plan.go(to, Pace::Rush, 85, "tank: out of its path");
                }
                return;
            }
            let gun = c.turret_bearing.unwrap_or(c.heading);
            let gun_on_me = angle_diff(gun, (me.pos - c.pos).angle()).abs() < GUN_ON_RAD;
            let firing = t - c.last_fired < 20.0;
            let in_cover = hole || prepared_position(obs.map, me.pos, (c.pos - me.pos).angle()).is_some();
            let means = has_at(obs);
            let help = own_near.is_some_and(|x| x.0 < cd.own_tank_m);
            if !in_cover && (gun_on_me || firing || r < 120.0) {
                let steady = me.nerve == NerveState::Steady;
                if let Some(cv) = crate::util::cover_from_here(obs.map, me.pos, c.pos, COVER_M).filter(|cv| cv.dist(c.pos) > 10.0) {
                    plan.adjust(cv, if steady { Pace::Rush } else { Pace::Crawl }, 66, "tank: into cover from its guns");
                } else if r < cd.withdraw_m && !means && !help {
                    let away = obs.map.clamp(me.pos + (me.pos - c.pos).norm() * 60.0);
                    let to = obs.map.cover_near(away, c.pos, 30.0).unwrap_or(away);
                    plan.divert(Motion::Go(to, if steady { Pace::Rush } else { Pace::Crawl }), 66, "tank: withdraw, nothing to fight it with");
                } else {
                    plan.divert(Motion::Stay, 66, "tank: down, lying low");
                    plan.set_posture(66, Posture::Prone);
                }
                return;
            }
            // Close assault with hand grenades on a tank standing still or without its infantry
            // (at its hatches and the head-out commander; the kernel refuses a throw that
            // would catch him in the open).
            let escorted = obs.belief.contacts.iter().any(|k| k.side.is_some_and(|s| s != me.side) && !k.down && obs.t - k.last_seen < 30.0 && k.pos.dist(c.pos) < doc.anti_tank.close_escort_m);
            if r < doc.anti_tank.grenade_tank_m && me.grenades > 0 && me.nerve == NerveState::Steady && (!c.moving || !escorted) && c.visible {
                plan.grenade = Some(c.pos);
                plan.note(70, "close assault: grenade on the tank");
                return;
            }
            if in_cover && !means && r < 200.0 {
                plan.divert(Motion::Stay, 62, "tank: lie low in cover, let it pass");
                plan.set_posture(62, Posture::Prone);
                let inf_close = obs.belief.contacts.iter().any(|k| k.side.is_some_and(|s| s != me.side) && !k.down && k.visible && k.pos.dist(me.pos) < 150.0);
                if gun_on_me && r < 150.0 && !inf_close { plan.hold_fire = true; }
                return;
            }
        }
        // Behind a tank of ours for cover from fire, when close to it and in the open.
        // Following a moving neighbour can keep renewing the destination
        // indefinitely, even while the person's own assignment is to stay.
        if sit.advancing_to.is_none() { return }
        if let (Some((r, c)), Some(th)) = (own_near, sit.threat) {
            if r < 30.0 && sit.fire_recent && !in_cut(obs.map, me.pos) && prepared_position(obs.map, me.pos, (th - me.pos).angle()).is_none() {
                let lee = c.pos + (c.pos - th).norm() * 5.0;
                if lee.dist(me.pos) > 2.0 { plan.go(obs.map.clamp(lee), Pace::Rush, 61, "behind our tank for cover"); }
                else { plan.stay(61, "behind our tank for cover"); }
            }
        }
    }

    /// Small-arms fire on an enemy tank close by, to blind it, when he has no other target.
    pub(crate) fn cover_fire(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, interval_s: f64, doc: &crate::DoctrineParams) {
        let cd = &doc.coop;
        let me = obs.me;
        let t = obs.t;
        if !plan.weapon.is_empty() || plan.hold_fire || me.loaded == 0 || me.stoppage { return }
        if !matches!(me.weapon, Some(WeaponClass::Rifle | WeaponClass::Carbine | WeaponClass::Smg | WeaponClass::Lmg | WeaponClass::Gpmg)) { return }
        if !matches!(me.nerve, NerveState::Steady | NerveState::Shaken) || me.busy != rb_core::person::Busy::Free { return }
        if sit.order.as_ref().is_some_and(|o| !o.fire_at_will) && !sit.fire_recent { return }
        if sit.target.is_some() { return }
        let Some(c) = obs.belief.vehicles.iter().filter(|c| enemy_tank(obs, c) && c.visible && c.pos.dist(me.pos) < cd.blind_fire_m).min_by(|a, b| a.pos.dist(me.pos).total_cmp(&b.pos.dist(me.pos))) else { return };
        let at = AimPoint::Contact(c.key);
        if me.aiming == Some(at) {
            if t - self.last_blind_fire >= interval_s && me.aim_since.is_some_and(|s| t - s > 1.0) {
                let rounds = if matches!(me.weapon, Some(WeaponClass::Lmg | WeaponClass::Gpmg | WeaponClass::Smg)) { 5 } else { 1 };
                plan.weapon.push(Act::Fire { at, rounds });
                self.last_blind_fire = t;
                plan.note(30, "fire on the tank's vision slits");
            }
        } else {
            plan.weapon.push(Act::Aim(at));
            plan.note(30, "fire on the tank's vision slits");
        }
    }

    /// A leader of infantry with tanks of ours about (docs/15).
    pub(crate) fn leader(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, doc: &crate::DoctrineParams) {
        let cd = &doc.coop;
        let me = obs.me;
        let t = obs.t;
        let tanks: Vec<&VehicleContact> = obs.belief.vehicles.iter().filter(|c| own_tank(obs, c) && c.pos.dist(me.pos) < 800.0).collect();
        if tanks.is_empty() {
            if self.waiting { self.waiting = false; self.signal(obs, plan, Command::Forward); }
            return;
        }
        let nearest = tanks.iter().min_by(|a, b| a.pos.dist(me.pos).total_cmp(&b.pos.dist(me.pos))).copied().unwrap();
        // A tank without a telephone (his call refused): the hull next time.
        for (a, _) in &me.refused {
            if let Act::Say { channel: Channel::Vehicle { platform, phone: true }, content, .. } = a {
                let key = obs.belief.vehicles.iter().find(|c| key_platform(c.key) == Some(*platform)).map(|c| c.key);
                if let Some(k) = key { if !self.no_phone.contains(&k) { self.no_phone.push(k); self.errand = Some((k, content.clone(), t)); } }
            }
        }
        // An errand to a tank: go to it and speak over its telephone or from its hull.
        if let Some((key, content, since)) = self.errand.clone() {
            match obs.belief.vehicle(key).filter(|c| own_tank(obs, c)) {
                Some(c) if t - since < 60.0 => {
                    if c.pos.dist(me.pos) < 4.5 {
                        if let Some(ch) = self.at_tank(key) {
                            if can_say(obs) && plan.say(Act::Say { channel: ch, to: Addressee::All, content: content.clone() }) {
                                self.errand = None;
                                plan.note(58, "talking to the tank");
                            }
                        }
                    } else {
                        let rear = c.pos - V2::from_angle(c.heading) * 3.8;
                        plan.go(obs.map.clamp(rear), Pace::Rush, 58, "to the tank to talk to it");
                        return;
                    }
                }
                _ => self.errand = None,
            }
        }
        // Halt in open country until the tanks are level (they lead there); go on once they are.
        if let Some(obj) = sit.advancing_to {
            let d = (obj - me.pos).norm();
            let tank_front = tanks.iter().map(|c| (c.pos - me.pos).dot(d)).fold(f64::NEG_INFINITY, f64::max);
            let open = !close_country(obs.map, me.pos, d);
            let ahead = -tank_front; // how far I am ahead of the leading tank
            if open && ahead > cd.inf_ahead_open_m && obj.dist(me.pos) > 60.0 && !sit.under_fire {
                if !self.waiting && self.signal(obs, plan, Command::Halt) { self.waiting = true; }
                if self.waiting {
                    plan.stay(42, "wait for the tanks to come level");
                    // and call them on
                    if t - self.last_show > cd.show_every_s { self.tell(obs, plan, nearest, Content::Command(Command::Advance), cd); self.last_show = t; }
                }
            } else if self.waiting && (ahead < 0.0 || !open || ahead > cd.inf_ahead_open_m + doc.tank.tank_lead_open_m) {
                if self.signal(obs, plan, Command::Forward) { self.waiting = false; }
            }
        } else if self.waiting && self.signal(obs, plan, Command::Forward) {
            self.waiting = false;
        }
        // Warn our tanks of enemy armour he sees.
        self.warned.retain(|w| t - w.1 < cd.warn_every_s);
        if let Some(e) = obs.belief.vehicles.iter().find(|c| enemy_tank(obs, c) && c.visible && c.visually_identified && !self.warned.iter().any(|w| w.0 == c.key)) {
            self.warned.push((e.key, t));
            self.tell(obs, plan, nearest, Content::Report(Report::Armour { key: Some(e.key), at: e.pos, observed_at: t }), cd);
            return;
        }
        // Show them the enemy that holds his men up: one he sees, to put his tracer on. Not the
        // believed threat, which may be only a bearing (a point 200 m out along where the fire
        // came from): shown with tracer it sent a tank's HE onto open ground, next to one of our
        // own tanks (Kommerscheidt seed 1, 2:12: Panther 1 turned its turret and fired back
        // 540 m at a point 10 m from Pz IV 1).
        if let Some(th) = sit.target.as_ref().filter(|tg| tg.visible && sit.fire_recent).map(|tg| tg.pos) {
            if t - self.last_show > cd.show_every_s && nearest.pos.dist(me.pos) < cd.show_m && th.dist(nearest.pos) < 1200.0 {
                self.last_show = t;
                self.tell(obs, plan, nearest, Content::Report(Report::Contact { at: th, err_m: 15.0, count: 1, side: None, observed_at: t }), cd);
            }
        }
    }

    /// The channel at a tank: its telephone, or its hull once he found it has none.
    fn at_tank(&self, key: ContactKey) -> Option<Channel> {
        key_platform(key).map(|p| Channel::Vehicle { platform: p, phone: !self.no_phone.contains(&key) })
    }

    /// A drill signal to his own unit: shouted, or by arm and hand (`Plan::say`).
    fn signal(&mut self, obs: &Observation, plan: &mut Plan, c: Command) -> bool {
        if !can_say(obs) { return false }
        plan.say(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Command(c) })
    }

    /// Tell a tank something by the best means he has: tracer for a target he can mark, his
    /// infantry set on the radio (it rarely got through), or going to it (telephone or hull).
    fn tell(&mut self, obs: &Observation, plan: &mut Plan, tank: &VehicleContact, content: Content, cd: &CoopDoctrine) {
        let me = obs.me;
        let r = tank.pos.dist(me.pos);
        let target = matches!(content, Content::Report(Report::Contact { .. } | Report::Armour { .. }));
        if r < 4.5 {
            if let Some(ch) = self.at_tank(tank.key) {
                if can_say(obs) { plan.say(Act::Say { channel: ch, to: Addressee::All, content }); }
            }
            return;
        }
        if target && me.loaded > 0 && matches!(me.weapon, Some(WeaponClass::Rifle | WeaponClass::Carbine | WeaponClass::Smg | WeaponClass::Lmg | WeaponClass::Gpmg)) {
            // A burst at the target with the Say: the tracer shows it.
            let at = match content { Content::Report(Report::Contact { at, .. } | Report::Armour { at, .. }) => at, _ => unreachable!() };
            if plan.say(Act::Say { channel: Channel::Indicate, to: Addressee::All, content }) {
                if !plan.hold_fire { plan.weapon.push(Act::Fire { at: AimPoint::Area(at), rounds: 3 }); }
                plan.note(41, "showing the tank a target with tracer");
            }
            return;
        }
        if me.radio == Some(Net::Infantry) && can_say(obs) {
            plan.say(Act::Say { channel: Channel::Radio { net: Net::Infantry }, to: Addressee::All, content: content.clone() });
        }
        if r < cd.go_to_tank_m && self.errand.is_none() {
            self.errand = Some((tank.key, content, obs.t));
        }
    }
}
