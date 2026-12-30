//! The anti-tank gun's detachment and the infantry who protect it (docs/21-anti-tank-guns.md).
//!
//! [`GunDrill`]: each man goes to his post and serves the gun (kneeling; the kernel counts who is
//! at his post, and the rate of fire follows). The man who leads the detachment (its No. 1, else
//! the next by succession) brings the gun into action at its order's place (moving it by hand if
//! it is limbered), holds fire until a tank shows its flank within the gun's effective range or
//! comes within the set opening range (`GunSpec::open_fire_m`), swings the trail for a target
//! beyond the carriage's traverse, and fires armour-piercing; high explosive at infantry in the
//! open when he may fire at will. Once the gun has fired and the enemy answers (rounds on it, a
//! tank's gun turned on it), he takes it as spotted: with nothing to shoot at in its arc he limbers
//! up and displaces to a place behind cover away from the threat, if the men can move it. A man
//! whose nerve fails is pinned at his post (down flat: not serving) or leaves the gun (the
//! infantry layers then take him back): crews "bail out" by their nerve, not by a rule.
//!
//! [`GunDrill::guard`]: infantry defending near a friendly gun of theirs turn their fire on enemy
//! infantry closing on it (the gun's close protection, FM 7-10 / FM 18-5 1944; German Pak
//! sections were given infantry cover in the same way; grade C for the practice, D for the ranges).
use crate::individual::Sit;
use crate::platform_orders::PlatformOrders;
use crate::util::Plan;
use rb_core::belief::ContactKey;
use rb_core::c2::Task;
use rb_core::control::{Act, AimPoint, GunView, Observation, VehicleView};
use rb_core::data::WeaponClass;
use rb_core::geom::angle_diff;
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::platform::{GunMode, PlatformClass, RoundKind};
use rb_core::{Time, V2};

/// A gun that has fired within this, s, and then draws fire or a tank's gun is taken as spotted
/// (grade D).
pub const SPOTTED_AFTER_FIRE_S: f64 = 60.0;
/// A tank's gun within this of the bearing to us is "on us", rad (grade D).
pub const GUN_ON_US_RAD: f64 = 0.25;
/// Displacing: to a place this far back from the threat, m, behind cover within this of it
/// (grade D: an alternate position a field or a hedge back).
pub const DISPLACE_COVER_M: f64 = 30.0;
/// Pushing that makes no headway for this long is given up: the gun is brought into action
/// where it stands (grade D).
pub const STUCK_S: f64 = 30.0;
/// Located and shelled, the detachment stays down in the pit until no fire has come near and
/// no tank's gun has been seen laid on it for this long, s (grade D: a lull of half a minute, a tank's HE coming every 5-15 s while it
/// still sees the gun).
pub const COVER_LULL_S: f64 = 30.0;
/// High explosive at enemy infantry: a group of this many within 15 m, within this range, m.
pub const HE_GROUP: usize = 3;
#[derive(Default)]
pub struct GunDrill {
    pub why: &'static str,
    /// Leading the detachment at the last step (for the replay), and its target.
    pub commanding: bool,
    pub target: Option<AimPoint>,
    pub(super) order_id: Option<u64>,
    orders: PlatformOrders,
    /// Believed spotted since.
    spotted_at: Option<Time>,
    /// Displacing to this place.
    displacing: Option<V2>,
    /// Pushing without headway since (and from where).
    stuck: Option<(Time, V2)>,
    /// Last time it had armour it might engage, and since when he has seen it in action here
    /// (every man of the detachment keeps it: a No. 1 taking over knows it too). A gun changes
    /// position once for each engagement it fought from a place.
    last_target: Time,
    in_action_since: Option<Time>,
    last_guard_fire: Time,
    /// Fire last came near him, or a tank's gun was last seen laid on the gun.
    threatened_at: Option<Time>,
}

crate::doctrine_table! {
/// A towed gun detachment's drill and its guard (`[doctrine.<id>.gun_drill]`, docs/21; docs/12
/// §7a): alternate positions, when to move, what to fire at, the infantry guarding it.
GunDrillDoctrine {
    /// Displacing: to a place this far back from the threat, m, behind cover within this of it
    /// (grade D: an alternate position a field or a hedge back).
    displace_m: 60.0,
    /// Changing position once the attack is beaten off (grade C for the practice: "As soon as an
    /// attack has been repelled, these guns change position", with two or three alternate positions
    /// prepared for each gun: US Intelligence Bulletin, February 1944, "Notes on German Antitank
    /// Tactics"; US towed tank-destroyer practice the same: primary and alternate positions with
    /// routes between them, FM 18-12, 1944). A gun that has fired and has seen no armour it may
    /// engage for `lull_s` takes the attack as over and goes to an alternate position (grade D).
    lull_s: 30.0,
    /// ... if it fired within this, s (its blast was the last thing that showed it; grade D).
    move_after_fire_s: 600.0,
    /// A gun ordered to cover a place under hold fire (`support_by_fire` with its `target`: a bridge,
    /// an obstacle, a road's exit) opens on armour only once it is within this of the place or
    /// nearer the gun than that, m (grade D for the figure). The practice (grade C): anti-tank guns
    /// were sited to cover the obstacles and the likely tank approaches and held their fire until
    /// the tanks were held at the obstacle at short range, for surprise and a sure first hit (FM
    /// 7-35, 1944, Antitank Company; FM 18-5, 1944; German teaching the same, Intelligence Bulletin,
    /// Feb. 1944). At La Fière the 57 mm at the road bend had a direct line down the causeway but
    /// covered the bridge: on 7 June its crew held fire until the lead tank "geared onto the
    /// bridge" (Historynet, "La Fière bridge", after the 82nd's accounts; docs/21 §6).
    cover_area_m: 40.0,
    /// High explosive at a group of enemy infantry (`HE_GROUP` within 15 m) within this, m.
    he_inf_m: 800.0,
    /// A face the gun's rounds do not beat is not fired at beyond this, m (as tanks, docs/14).
    hopeless_m: 300.0,
    /// Infantry within this of a friendly gun guard it, m; enemy within this of the gun are its
    /// threat, m (grade D).
    guard_m: 120.0,
    guard_threat_m: 100.0,
}
}

/// The face of a vehicle at `pos` heading `heading` shown to a point at `from`: true if its front.
fn shows_front(pos: V2, heading: f64, from: V2) -> bool { angle_diff(heading, (from - pos).angle()).abs() < 0.8 }

impl GunDrill {
    /// A man of a towed gun's detachment. None: he is not serving (nerve gone, gun wrecked): the
    /// infantry layers take him.
    pub fn step(&mut self, obs: &Observation, v: &VehicleView, g: &GunView, doc: &crate::DoctrineParams) -> Option<Vec<Act>> {
        let gd = &doc.gun_drill;
        let me = obs.me;
        let t = obs.t;
        self.commanding = false;
        self.target = None;
        self.order_id = None;
        self.orders.listen(obs);
        if g.mode != GunMode::InAction { self.in_action_since = None; } else if self.in_action_since.is_none() { self.in_action_since = Some(t); }
        // Coming into action (at a new place): no longer located.
        if matches!(g.mode, GunMode::Emplacing { .. }) { self.spotted_at = None; }
        if matches!(me.nerve, NerveState::FallingBack | NerveState::Broken) || v.knocked_out || !v.gun_ok { self.why = "gun: left it"; return None }
        if me.nerve == NerveState::Pinned {
            self.why = "gun: pinned at the gun";
            return Some(if me.posture != Posture::Prone { vec![Act::Posture(Posture::Prone)] } else { vec![] });
        }
        // To his post (the kernel carries the men while they push the gun).
        if !g.at_post {
            self.why = "gun: to my post";
            if g.pushing && me.pos.dist(g.post) < 6.0 { return Some(vec![]) }
            if me.moving_to.is_some_and(|m| m.dist(g.post) < 0.8) { return Some(vec![]) }
            let pace = if obs.belief.under_fire_at.is_some_and(|u| t - u < 10.0) { Pace::Rush } else { Pace::Quick };
            return Some(vec![Act::Move { to: g.post, pace }]);
        }
        let mut acts = vec![];
        let leads = obs.billet.is_leader;
        let (order, waiting) = self.orders.select(obs);
        if leads { self.order_id = order.as_ref().map(|o| o.id); }
        let place = order.as_ref().and_then(|o| match o.task { Task::Defend { pos, .. } | Task::Move { to: pos, .. } | Task::SupportByFire { pos, .. } => Some(pos), _ => None });
        let fire_at_will = order.as_ref().is_none_or(|o| o.fire_at_will);
        let under_fire = obs.belief.under_fire_at.is_some_and(|u| t - u < 10.0);
        // Enemy armour we know of: (range, key, pos, heading, front shown, we beat that face).
        let armour: Vec<(f64, ContactKey, V2, f64, bool, bool)> = obs.belief.vehicles.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && (c.visible || t - c.last_seen < 5.0) && !c.heard_only)
            .map(|c| {
                let r = c.pos.dist(v.pos);
                let front = shows_front(c.pos, c.heading, v.pos);
                let fa = v.foes.iter().find(|f| f.key == c.key);
                let beat = fa.is_none_or(|f| if front { f.we_beat_front } else { f.we_beat_side });
                (r, c.key, c.pos, c.heading, front, beat)
            }).filter(|x| x.0 < g.effective_m && x.0 >= g.min_m).collect();
        // Spotted: we fired and the enemy answers (fire on us, a tank's gun turned on us). Every
        // man of the detachment judges it from what he perceives.
        let fired_lately = t - g.last_fired < SPOTTED_AFTER_FIRE_S;
        let gun_on_us = obs.belief.vehicles.iter().any(|c| c.side.is_some_and(|s| s != me.side) && c.visible && !c.knocked_out && c.class.is_some_and(|k| k.armoured())
            && c.visually_identified && angle_diff(c.turret_bearing.unwrap_or(c.heading), (v.pos - c.pos).angle()).abs() < GUN_ON_US_RAD && c.pos.dist(v.pos) < 1500.0);
        if fired_lately && (under_fire || gun_on_us) && self.spotted_at.is_none() { self.spotted_at = Some(t); }
        if self.spotted_at.is_some_and(|s| t - s > 300.0) { self.spotted_at = None; }
        // Fire discipline: under a hold-fire order, a flank within the effective range or any
        // armour inside the opening range; once revealed, every tank in range.
        let revealed = fired_lately || self.spotted_at.is_some();
        // Under hold fire, or located (answered by fire, a tank's gun on it), a gun does not
        // take on tanks showing their front beyond its opening range: having fired does not
        // free it for a long frontal duel it would lose to their HE (German teaching kept the
        // Pak's main strength for 150-300 yd and a flank, and engaged armour at no more than
        // 800 yd: Intelligence Bulletin, Feb. 1944; grade C). Located, it changes position
        // instead (below).
        let far_front_barred = self.spotted_at.is_some() || !fire_at_will;
        // A gun sited to cover a place (its order: support by fire on it) holds its fire until
        // armour reaches that place (`COVER_AREA_M`), flank or front.
        let area = order.as_ref().and_then(|o| match o.task { Task::SupportByFire { target, .. } => Some(target), _ => None }).filter(|_| !fire_at_will);
        let open_m = area.map_or(g.open_fire_m, |a| g.open_fire_m.min(a.dist(v.pos) + gd.cover_area_m));
        let flank_m = if area.is_some() { open_m } else { g.effective_m };
        let may = |x: &(f64, ContactKey, V2, f64, bool, bool)| !(far_front_barred && x.4 && x.0 >= g.open_fire_m)
            && (fire_at_will || revealed || x.0 < open_m || (!x.4 && x.0 < flank_m));
        // A missile is flown only at what its operator himself sees (FM 100-2-3: "the operator
        // must observe both missile and target", docs/66 §1.1): the team takes the tank he sees.
        let target = armour.iter().filter(|x| may(x) && (x.5 || x.0 < gd.hopeless_m) && g.operator_sees.as_ref().is_none_or(|s| s.contains(&x.1)))
            .min_by(|a, b| (a.0 * if a.4 { 1.5 } else { 1.0 }).total_cmp(&(b.0 * if b.4 { 1.5 } else { 1.0 })));
        // Located, with fire coming in and nothing it may answer: the detachment gets down in
        // the pit beside the gun and waits for a lull (`COVER_LULL_S` without fire near), then
        // moves it (below). Getting a gun out of its pit takes one to two minutes on the spades
        // and trail, which under aimed HE wrecks gun and crew (drill-atgun-displace: every gun
        // limbering under the tanks' fire was knocked out, docs/21 §7.1). Crew practice: take
        // cover in the slits by the gun while shelled, change position in a lull or after dark
        // (FM 18-5, 1944, and FM 23-75, 1943, on alternate positions and crew protection; the
        // German Pak the same: positions changed "as soon as an attack has been repelled",
        // Intelligence Bulletin, Feb. 1944; grade C for the practice, D for the figure).
        if gun_on_us { self.threatened_at = Some(t); }
        // A missile in flight (docs/66): its operator does nothing but guide it until it strikes
        // (Sagger: "the gunner keeps tracking the target until the missile impacts"; docs/42 §2.1),
        // and the detachment neither shifts nor moves the launcher meanwhile.
        if g.guiding {
            if v.role == rb_core::platform::SlotRole::Gunner { self.why = "gun: guiding the missile"; return Some(vec![]) }
            if leads { self.commanding = true; self.why = "gun: missile in flight"; self.target = None; return Some(vec![]) }
        }
        let shelled = obs.belief.under_fire_at.into_iter().chain(self.threatened_at).any(|u| t - u < COVER_LULL_S);
        if self.spotted_at.is_some() && shelled && target.is_none() && matches!(g.mode, GunMode::InAction | GunMode::Limbering { .. }) {
            self.commanding = leads;
            self.why = "gun: located and shelled: down in the pit";
            return Some(if me.posture != Posture::Prone { vec![Act::Posture(Posture::Prone)] } else { vec![] });
        }
        // The No. 1 observes standing in a pit (over the parapet), kneeling in the open; the rest kneel.
        let want = if leads && g.dug_in { Posture::Standing } else { Posture::Kneeling };
        if me.posture != want && me.busy == rb_core::person::Busy::Free { acts.push(Act::Posture(want)); }
        if angle_diff(me.facing, v.heading).abs() > 0.5 { acts.push(Act::Face(v.heading)); }
        if !leads { self.why = if g.servers as u32 >= 1 { "gun: serving" } else { "gun: at my post" }; return Some(acts) }
        self.commanding = true;
        match g.mode {
            GunMode::Limbered => {
                // Stay ready to move. Emplacing here would prevent a delayed move when due.
                if waiting && self.displacing.is_none() {
                    self.why = "gun: waiting for order";
                    if v.moving_to.is_some() { acts.push(Act::Drive { to: None, speed: 0.0 }); }
                    return Some(acts)
                }
                // Displacing or going to the order's place: push it there, then into action.
                let dest = self.displacing.or(place.filter(|p| p.dist(v.pos) > 5.0));
                match dest {
                    Some(d) if d.dist(v.pos) > 2.0 => {
                        let progress = self.stuck.map_or(true, |(_, at)| at.dist(v.pos) > 1.0);
                        if progress { self.stuck = Some((t, v.pos)); }
                        if self.stuck.is_some_and(|(s, _)| t - s > STUCK_S) {
                            self.why = "gun: too heavy to move here: into action where it stands";
                            self.displacing = None; self.stuck = None;
                            acts.push(Act::Drive { to: None, speed: 0.0 });
                            acts.push(Act::Emplace(true));
                            return Some(acts)
                        }
                        self.why = if self.displacing.is_some() { "gun: displacing" } else { "gun: manhandling to its place" };
                        if v.moving_to.is_none_or(|m| m.dist(d) > 1.0) { acts.push(Act::Drive { to: Some(d), speed: 0.0 }); }
                    }
                    _ => {
                        self.why = "gun: into action";
                        self.displacing = None; self.stuck = None; self.spotted_at = None;
                        acts.push(Act::Emplace(true));
                    }
                }
                return Some(acts)
            }
            GunMode::Emplacing { .. } => { self.why = "gun: coming into action"; return Some(acts) }
            GunMode::Limbering { .. } => { self.why = "gun: limbering up"; return Some(acts) }
            GunMode::InAction => {}
        }
        if target.is_some() { self.last_target = t; }
        let m = v.mounts.first();
        if let (Some(&(r, key, pos, _, front, _)), Some(m)) = (target, m) {
            let bearing = (pos - v.pos).angle();
            self.target = Some(AimPoint::Contact(key));
            if angle_diff(bearing, v.heading).abs() > g.arc_half * 0.9 {
                self.why = "gun: swing the trail";
                acts.push(Act::Traverse(bearing));
                return Some(acts)
            }
            let ap = |k: RoundKind| m.stowed.iter().find(|s| s.1 == k && s.2 > 0).map(|s| s.0);
            let round = if r < 500.0 { ap(RoundKind::Apcr).or(ap(RoundKind::Ap)) } else { ap(RoundKind::Ap).or(ap(RoundKind::Apcr)) };
            if m.ready { if let Some(rd) = round.or(m.loaded) { acts.push(Act::FireMount { mount: 0, at: AimPoint::Contact(key), round: Some(rd), rounds: 1 }); } }
            self.why = if front { "gun: engage tank" } else { "gun: flank shot" };
            return Some(acts)
        }
        // Spotted with nothing in reach to fight, or the attack it fired on beaten off: displace
        // (to an alternate position) if the men can move it.
        let beaten_off = self.in_action_since.is_some_and(|s| g.last_fired > s) && t - g.last_fired < gd.move_after_fire_s && t - g.last_fired >= gd.lull_s && t - self.last_target >= gd.lull_s;
        if (self.spotted_at.is_some() || beaten_off) && g.servers >= g.min_men && self.displacing.is_none() && armour.iter().all(|x| !may(x)) {
            let threat = obs.belief.threat_bearing.map(V2::from_angle)
                .or_else(|| obs.belief.vehicles.iter().filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out).min_by(|a, b| a.pos.dist(v.pos).total_cmp(&b.pos.dist(v.pos))).map(|c| (c.pos - v.pos).norm()))
                .unwrap_or(V2::from_angle(v.heading));
            let alt = obs.map.clamp(v.pos - threat * gd.displace_m);
            let alt = obs.map.cover_near(alt, v.pos + threat * 300.0, DISPLACE_COVER_M).unwrap_or(alt);
            self.displacing = Some(alt);
            self.why = if self.spotted_at.is_some() { "gun: spotted: limber up and displace" } else { "gun: attack beaten off: to an alternate position" };
            acts.push(Act::Emplace(false));
            return Some(acts)
        }
        // High explosive at infantry in the open (at will only, and not while hiding).
        if fire_at_will && !armour.iter().any(|x| x.0 < g.effective_m) {
            if let Some(m) = m {
                let he = m.stowed.iter().find(|s| s.1 == RoundKind::He && s.2 > 0).map(|s| s.0);
                let enemy: Vec<(V2, ContactKey, bool)> = obs.belief.contacts.iter().filter(|c| c.side.is_some_and(|s| s != me.side) && !c.down && (c.visible || t - c.last_seen < 10.0)).map(|c| (c.pos, c.key, c.visible)).collect();
                if let (Some(rd), Some(&(pos, key, vis))) = (he, enemy.iter().filter(|e| e.0.dist(v.pos) < gd.he_inf_m && enemy.iter().filter(|o| o.0.dist(e.0) < 15.0).count() >= HE_GROUP).min_by(|a, b| a.0.dist(v.pos).total_cmp(&b.0.dist(v.pos)))) {
                    let bearing = (pos - v.pos).angle();
                    let at = if vis { AimPoint::Contact(key) } else { AimPoint::Area(pos) };
                    self.target = Some(at);
                    if angle_diff(bearing, v.heading).abs() > g.arc_half * 0.9 { self.why = "gun: swing the trail"; acts.push(Act::Traverse(bearing)); return Some(acts) }
                    if m.ready { acts.push(Act::FireMount { mount: 0, at, round: Some(rd), rounds: 1 }); }
                    self.why = "gun: HE on infantry";
                    return Some(acts)
                }
            }
        }
        self.why = if armour.is_empty() { "gun: watch" } else { "gun: hold fire" };
        Some(acts)
    }

    /// A man on foot defending near a friendly gun turns his fire on enemy infantry closing on it.
    pub(crate) fn guard(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, interval_s: f64, doc: &crate::DoctrineParams) {
        let gd = &doc.gun_drill;
        let me = obs.me;
        let t = obs.t;
        if obs.vehicle.is_some() || plan.hold_fire || me.loaded == 0 || me.stoppage || me.busy != rb_core::person::Busy::Free { return }
        if !matches!(me.weapon, Some(WeaponClass::Rifle | WeaponClass::Carbine | WeaponClass::Smg | WeaponClass::Lmg | WeaponClass::Gpmg)) { return }
        if !matches!(me.nerve, NerveState::Steady | NerveState::Shaken) { return }
        if !sit.order.as_ref().is_some_and(|o| matches!(o.task, Task::Defend { .. } | Task::Halt | Task::SupportByFire { .. })) { return }
        let Some(gun) = obs.belief.vehicles.iter().filter(|c| c.side == Some(me.side) && c.class == Some(PlatformClass::Gun) && !c.knocked_out && t - c.last_seen < 120.0 && c.pos.dist(me.pos) < gd.guard_m)
            .min_by(|a, b| a.pos.dist(me.pos).total_cmp(&b.pos.dist(me.pos))) else { return };
        let Some(e) = obs.belief.contacts.iter().filter(|c| c.side.is_some_and(|s| s != me.side) && !c.down && c.visible && c.pos.dist(gun.pos) < gd.guard_threat_m)
            .min_by(|a, b| a.pos.dist(gun.pos).total_cmp(&b.pos.dist(gun.pos))) else { return };
        // Only when the man closing on the gun is nearer to it than his own target is to him.
        if sit.target.as_ref().is_some_and(|tg| tg.pos.dist(me.pos) < 30.0) { return }
        let at = AimPoint::Contact(e.key);
        plan.weapon.clear();
        if me.aiming == Some(at) {
            if t - self.last_guard_fire >= interval_s && me.aim_since.is_some_and(|s| t - s > 1.0) {
                let rounds = if matches!(me.weapon, Some(WeaponClass::Lmg | WeaponClass::Gpmg | WeaponClass::Smg)) { 5 } else { 1 };
                plan.weapon.push(Act::Fire { at, rounds });
                self.last_guard_fire = t;
            }
        } else { plan.weapon.push(Act::Aim(at)); }
        plan.note(35, "protect the gun: fire on the men closing on it");
    }
}
