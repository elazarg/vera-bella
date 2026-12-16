//! Towed guns served by a detachment on foot (docs/21-anti-tank-guns.md): who serves the gun,
//! the rate it fires at with the men left, bringing it into action and limbering it up,
//! swinging its trail beyond the carriage's traverse, and moving it by hand against the rolling
//! resistance of the ground with what its men can push (docs/19 physique). The detachment are
//! ordinary men on foot (not `World::aboard`): they take cover, are hit, break and run as any
//! infantry, and the gun is served only by those at their posts. Nothing here runs without a
//! platform whose type has a `gun` spec (rb-core `GunSpec`).
use super::*;
use rb_core::control::{GunView, MountView, VehicleView};
use rb_core::platform::*;

/// A man serves the gun within this of his post, m (grade D: the posts are a metre or two apart
/// round the breech and trail).
pub const POST_REACH_M: f64 = 2.5;
/// Time to lift the spades out before the trail can be swung, s; twice in a pit (grade D).
pub const SPADES_OUT_S: f64 = 5.0;
/// Sustained horizontal push of one man, N (grade B: Snook & Ciriello 1991, Ergonomics 34:1197,
/// maximum acceptable sustained push forces of men, ~250-350 N at walking pace; the initial,
/// initial force ~1.5 times that, `BREAKAWAY`). Starting a gun from rest takes `STATIC` times its
/// rolling resistance (tyres settled into the ground; grade D).
pub const PUSH_N: f64 = 300.0;
pub const BREAKAWAY: f64 = 1.5;
pub const STATIC: f64 = 1.2;
/// Share of a man's critical power he puts into pushing as mechanical work (grade D: most of his
/// sustainable metabolic rate, the rest walking) at muscle efficiency 0.25. Was 0.5 (with
/// grass at 0.10 and the breakaway on the resistance a Pak 40 with six fresh men did not move
/// on a level field: drill-atgun-column).
pub const PUSH_CP_SHARE: f64 = 0.8;
/// Fastest a gun is run by hand, m/s (grade D: a brisk walk on a road).
pub const PUSH_MAX_MPS: f64 = 1.0;
/// Turning the gun while pushing, rad/s (grade D).
pub const PUSH_TURN_RAD_S: f64 = 0.4;
/// Rolling resistance of a gun's pneumatic or solid-rubber wheels (grade D, from tyre rolling
/// coefficients: ~0.02-0.03 on a hard road, ~0.05 on a dry track, ~0.08-0.12 on grass, more in
/// soft or ploughed ground; Wong, Theory of Ground Vehicles, 2001, ch. 1 and 2).
pub const CRR_ROAD: f64 = 0.03;
pub const CRR_TRACK: f64 = 0.05;
pub const CRR_FIELD: f64 = 0.08;

/// Loading slows with fewer men (grade D: the detachment's drill splits laying, loading and the
/// handing up of rounds; with the layer and a loader alone the loader fetches each round, with
/// the layer alone he loads, lays and fires): factor on the gun's `load_s` by the men serving.
pub fn load_factor(servers: usize) -> f64 { match servers { 0 | 1 => 3.0, 2 => 1.6, 3 => 1.2, _ => 1.0 } }

fn served_type(w: &World, pl: &Platform) -> Option<GunSpec> { pl.gun.as_ref().and_then(|_| w.catalogue.platform(pl.ty).gun) }

/// The gun a man belongs to (his unit is its detachment), if any.
pub fn gun_of(w: &World, who: PersonId) -> Option<PlatformId> {
    let u = w.person(who).unit;
    w.platforms.iter().find(|pl| pl.gun.is_some() && pl.unit == Some(u)).map(|pl| pl.id)
}

/// His post: the slot of his place in the detachment's roll (the scenario builds the men in slot
/// order; a roll longer than the posts doubles up on the last).
fn post_slot(w: &World, pl: &Platform, ty: &PlatformType, who: PersonId) -> usize {
    let u = pl.unit.map(|u| w.unit(u));
    let i = u.and_then(|u| u.members.iter().position(|&m| m == who)).unwrap_or(0);
    i.min(ty.slots.len().saturating_sub(1))
}

/// Where his post is, in the world.
pub fn post_pos(w: &World, pl: &Platform, ty: &PlatformType, who: PersonId) -> V2 {
    let s = post_slot(w, pl, ty, who);
    ty.slots.get(s).map_or(pl.pos, |sl| pl.to_world(ty, Part::Hull, sl.seat).xy())
}

/// Can he serve (able, not running, not lying flat, at his post)?
fn serving(w: &World, pl: &Platform, ty: &PlatformType, who: PersonId) -> bool {
    let p = w.person(who);
    p.can_act() && !p.is_casualty() && !p.out_of_action && !matches!(p.nerve.state, NerveState::FallingBack | NerveState::Broken)
        && p.posture != Posture::Prone && w.aboard_of(who).is_none() && p.pos.dist(post_pos(w, pl, ty, who)) <= POST_REACH_M
}

/// The men serving gun `pl` now.
pub fn servers(w: &World, pl: &Platform) -> Vec<PersonId> {
    let ty = w.catalogue.platform(pl.ty);
    let Some(u) = pl.unit else { return vec![] };
    w.unit(u).members.iter().copied().filter(|&m| serving(w, pl, ty, m)).collect()
}

/// A man's gun if he is serving it: (gun, the man who lays it, the loading factor). The layer is
/// the gunner if he is serving, else the man himself.
pub fn serve(w: &World, who: PersonId) -> Option<(PlatformId, PersonId, f64)> {
    let pid = gun_of(w, who)?;
    let pl = w.platform(pid);
    let s = servers(w, pl);
    if !s.contains(&who) { return None }
    let op = s.iter().copied().find(|&m| w.person(m).billet == rb_core::org::Billet::Gunner).unwrap_or(who);
    Some((pid, op, load_factor(s.len())))
}

/// What a man of a gun's detachment knows of it (as `VehicleView`, with `gun`).
pub fn gun_view(w: &World, id: PersonId) -> Option<VehicleView> {
    let pid = gun_of(w, id)?;
    let pl = w.platform(pid);
    let ty = w.catalogue.platform(pl.ty);
    let spec = ty.gun?;
    let gs = pl.gun.as_ref()?;
    let slot = post_slot(w, pl, ty, id);
    let srv = servers(w, pl);
    let crew: Vec<(SlotRole, bool)> = ty.slots.iter().map(|s| (s.role, false)).collect();
    let in_action = gs.mode == GunMode::InAction && pl.slew_to.is_none();
    // A missile launcher (docs/66): the shortest range of its missiles, and its operator guiding one.
    let min_m = ty.mounts.iter().filter_map(|m| match &m.armament { Armament::Gun { rounds, .. } => Some(rounds), _ => None }).flatten()
        .filter_map(|r| w.catalogue.round(r.0).guidance.map(|g| g.min_m.v())).fold(0.0, f64::max);
    let guiding = (0..ty.mounts.len()).any(|m| w.missiles.guiding(pid, m as u8));
    // What its operator sees of the enemy armour this man knows of (the target a missile can be
    // flown at, `guided::operator_sees`).
    let operator_sees = (min_m > 0.0).then(|| {
        let op = srv.iter().copied().find(|&m| w.person(m).billet == rb_core::org::Billet::Gunner);
        let side = w.person(id).side;
        w.person(id).belief.vehicles.iter()
            .filter(|c| c.side.is_some_and(|s| s != side) && !c.knocked_out && c.pos.dist(pl.pos) < spec.effective_m.v() + 200.0)
            .filter(|c| op.zip(rb_core::platform::key_platform(c.key)).is_some_and(|(o, tp)| super::guided::operator_sees(w, o, rb_core::guided::MissileTarget::Platform(tp))))
            .map(|c| c.key).collect()
    });
    let mounts = ty.mounts.iter().zip(&pl.mounts).enumerate().map(|(k, (m, s))| MountView {
        name: m.name, gun: matches!(m.armament, Armament::Gun { .. }), turret: false, operator: m.operator as u8, operator_able: !srv.is_empty(),
        loaded: s.loaded, stowed: s.stowed.iter().map(|&(r, n)| (r, w.catalogue.round(r).kind, n)).collect(), belt: s.belt,
        ready: w.t >= s.ready_at && in_action && !w.missiles.guiding(pid, k as u8), arc: Some((pl.heading, m.arc_half)), head_out: false, usable: in_action && !srv.is_empty(),
        elev: m.elev, muzzle_h: pl.to_world(ty, m.part, m.at).z,
    }).collect();
    let post = post_pos(w, pl, ty, id);
    let me = w.person(id);
    Some(VehicleView { platform: pid, type_name: ty.name, class: ty.class, slot: slot as u8, role: ty.slots.get(slot).map_or(SlotRole::Passenger, |s| s.role),
        pos: pl.pos, heading: pl.heading, turret_bearing: pl.heading, speed: pl.speed, moving_to: pl.move_to, hatch_open: true, has_hatch: false,
        can_move: !pl.destroyed, gun_ok: pl.gun_ok(ty), burning: pl.burning.is_some(), knocked_out: pl.knocked_out, crew, mounts, coarse: false,
        length_m: ty.hull.length_m, width_m: ty.hull.width_m, hit_at: pl.hits.last().map(|h| h.t), perforated_at: pl.hits.iter().rev().find(|h| h.perforated).map(|h| h.t),
        turretless: true, reversing: false, foes: super::platform::assess_foes(w, id, pl, ty),
        gun: Some(GunView { mode: gs.mode, dug_in: gs.dug_in, shifting: pl.slew_to.is_some(), pushing: gs.pushing, servers: srv.len() as u8,
            crew_full: spec.crew_full as u8, min_men: spec.min_men as u8, arc_half: ty.mounts.first().map_or(0.0, |m| m.arc_half), post, at_post: me.pos.dist(post) <= POST_REACH_M,
            open_fire_m: spec.open_fire_m.v(), effective_m: spec.effective_m.v(), last_fired: pl.last_fired, min_m, guiding, operator_sees }) })
}

/// Rolling resistance coefficient of the ground at `p`: by its way, softer ground and brush more.
fn crr_at(t: &rb_core::terrain::Terrain, p: V2) -> f64 {
    let g = t.going_at(p);
    let base = match g.way { rb_core::terrain::Way::Road => CRR_ROAD, rb_core::terrain::Way::Track => CRR_TRACK, rb_core::terrain::Way::None => CRR_FIELD };
    base / g.ground.clamp(0.3, 1.0).powi(2) + 0.1 * g.brush
}

impl Sim {
    /// Acts of a man of a gun's detachment on his gun (not aboard): bring it into action or
    /// limber it, swing the trail, move it by hand, fire it. True if handled here.
    pub(super) fn gun_act(&mut self, who: PersonId, act: &Act) -> bool {
        if !matches!(act, Act::Emplace(_) | Act::Traverse(_) | Act::Drive { .. } | Act::FireMount { .. }) { return false }
        let Some(pid) = gun_of(&self.w, who) else { return false };
        let t = self.w.t;
        let pl = self.w.platform(pid);
        let Some(spec) = served_type(&self.w, pl) else { return false };
        let srv = servers(&self.w, pl);
        if !srv.contains(&who) { self.refuse(who, "not at the gun"); return true }
        if pl.destroyed || pl.knocked_out { self.refuse(who, "gun wrecked"); return true }
        let n = srv.len() as f64;
        let full = spec.crew_full as f64;
        let mode = pl.gun.as_ref().unwrap().mode;
        let dug = pl.gun.as_ref().unwrap().dug_in;
        match *act {
            Act::Emplace(on) => {
                if (srv.len() as u32) < spec.min_men { self.refuse(who, "too few men"); return true }
                let slow = (full / n).max(1.0);
                let new = match (on, mode) {
                    (true, GunMode::Limbered) => GunMode::Emplacing { done: t + spec.emplace_s.v() * slow },
                    (false, GunMode::InAction) => GunMode::Limbering { done: t + spec.limber_s.v() * slow * if dug { 1.5 } else { 1.0 } },
                    _ => { self.refuse(who, "already so"); return true }
                };
                let pm = self.w.platform_mut(pid);
                // Brought into action at the end of a push (the No. 1 calls it within 2 m of the
                // place): the push ends here.
                let pushed = pm.gun.as_ref().unwrap().pushing;
                if pushed { pm.gun.as_mut().unwrap().pushing = false; pm.move_to = None; pm.speed = 0.0; }
                pm.gun.as_mut().unwrap().mode = new; pm.slew_to = None;
                if pushed { self.w.log.push(Event::PlatformState { t, platform: pid, what: "moved by hand".into() }); }
                self.w.log.push(Event::PlatformState { t, platform: pid, what: if on { "coming into action".into() } else { "limbering up".into() } });
            }
            Act::Traverse(b) => {
                if mode != GunMode::InAction { self.refuse(who, "not in action"); return true }
                let half = self.w.platform_type(pid).mounts.first().map_or(0.0, |m| m.arc_half);
                if rb_core::geom::angle_diff(b, pl.heading).abs() > half * 0.9 { self.w.platform_mut(pid).slew_to = Some(b); }
            }
            Act::Drive { to, .. } => {
                if mode != GunMode::Limbered { self.refuse(who, "not limbered"); return true }
                let to = to.map(|x| self.w.terrain.clamp(x));
                let pm = self.w.platform_mut(pid);
                pm.move_to = to; pm.gun.as_mut().unwrap().pushing = to.is_some();
                if to.is_none() { pm.speed = 0.0; }
            }
            Act::FireMount { mount, at, round, rounds } => self.fire_mount(who, mount as usize, at, round, rounds),
            _ => unreachable!(),
        }
        true
    }

    /// One tick of every served gun: the men serving, coming into action and limbering, the
    /// trail swung, the gun pushed by hand.
    pub(super) fn guns_step(&mut self, dt: f64) {
        let t = self.w.t;
        for i in 0..self.w.platforms.len() {
            let Some(spec) = served_type(&self.w, &self.w.platforms[i]) else { continue };
            let pid = self.w.platforms[i].id;
            let srv = servers(&self.w, &self.w.platforms[i]);
            let n = srv.len();
            let enough = n as u32 >= spec.min_men;
            let wrecked = self.w.platforms[i].destroyed || self.w.platforms[i].knocked_out;
            {
                let pl = &mut self.w.platforms[i];
                let g = pl.gun.as_mut().unwrap();
                g.servers = n as u8;
                // Work stops while there are too few men (the time runs on).
                match g.mode {
                    GunMode::Emplacing { done } if !enough => g.mode = GunMode::Emplacing { done: done + dt },
                    GunMode::Limbering { done } if !enough => g.mode = GunMode::Limbering { done: done + dt },
                    GunMode::Emplacing { done } if t >= done => { g.mode = GunMode::InAction; self.w.log.push(Event::PlatformState { t, platform: pid, what: "in action".into() }); }
                    GunMode::Limbering { done } if t >= done => {
                        g.mode = GunMode::Limbered; g.dug_in = false; pl.sink_m = 0.0;
                        self.w.log.push(Event::PlatformState { t, platform: pid, what: "limbered".into() });
                    }
                    _ => {}
                }
            }
            if wrecked { continue }
            // The trail swung beyond the carriage's traverse: spades out, then round at a rate
            // set by the men on the trail; the men serving go round with it.
            let (slew, heading, c) = { let pl = &self.w.platforms[i]; (pl.slew_to, pl.heading, pl.pos) };
            let g = self.w.platforms[i].gun.clone().unwrap();
            if let (Some(b), GunMode::InAction, true) = (slew, g.mode, enough) {
                let since = g.shifting_since.unwrap_or(t);
                if g.shifting_since.is_none() { self.w.platforms[i].gun.as_mut().unwrap().shifting_since = Some(t); }
                if t - since >= SPADES_OUT_S * if g.dug_in { 2.0 } else { 1.0 } {
                    let rate = spec.shift_rad_s.v() * (n as f64 / spec.crew_full as f64).min(1.0) * if g.dug_in { 0.5 } else { 1.0 };
                    let d = rb_core::geom::angle_diff(b, heading);
                    let step = d.clamp(-rate * dt, rate * dt);
                    for &m in &srv { let pm = self.w.person_mut(m); pm.pos = c + (pm.pos - c).rotate(step); pm.facing += step; }
                    let pm = &mut self.w.platforms[i];
                    pm.heading = rb_core::geom::angle_diff(pm.heading + step, 0.0);
                    // Done once the target bearing is well inside the carriage's traverse (the
                    // layer takes it from there with the handwheel).
                    let half = self.w.catalogue.platform(self.w.platforms[i].ty).mounts.first().map_or(0.0, |m| m.arc_half);
                    let pm = &mut self.w.platforms[i];
                    if (d - step).abs() < (0.5 * half).max(1e-3) {
                        pm.slew_to = None; pm.gun.as_mut().unwrap().shifting_since = None;
                        self.w.log.push(Event::PlatformState { t, platform: pid, what: "trail shifted".into() });
                    }
                }
            } else if slew.is_none() && g.shifting_since.is_some() { self.w.platforms[i].gun.as_mut().unwrap().shifting_since = None; }
            // Pushed by hand to `move_to` while limbered.
            let pl = &self.w.platforms[i];
            let (Some(dest), true, GunMode::Limbered) = (pl.move_to, g.pushing, g.mode) else { if pl.speed != 0.0 { self.w.platforms[i].speed = 0.0; } continue };
            let ty = self.w.catalogue.platform(pl.ty).clone();
            let mass = ty.mobility.mass_t.v() * 1000.0;
            let dir = (dest - pl.pos).norm();
            let ahead = self.w.terrain.clamp(pl.pos + dir * 2.0);
            let slope = ((self.w.ground_at(ahead) - self.w.ground_at(pl.pos)) / 2.0).max(0.0);
            let resist = mass * 9.81 * (crr_at(&self.w.terrain, pl.pos) + slope);
            let force: f64 = srv.iter().map(|&m| { let p = self.w.person(m); PUSH_N * (1.0 - 0.4 * p.physio.fatigue) * p.body.capacities.mobility.clamp(0.0, 1.0) }).sum();
            let power: f64 = srv.iter().map(|&m| PUSH_CP_SHARE * physique::MUSCLE_EFFICIENCY.v() * physique::cp_w(&self.w.person(m).physio)).sum();
            let (need, force) = if pl.speed.abs() < 0.05 { (resist * STATIC, force * BREAKAWAY) } else { (resist, force) };
            let v = if n == 0 || force < need { 0.0 } else { (power / resist.max(1.0)).min(PUSH_MAX_MPS) };
            if v == 0.0 {
                if pl.speed != 0.0 || g.servers != n as u8 || self.w.tick % 200 == 0 {
                    if n > 0 && self.w.tick % 200 == 0 { self.w.log.push(Event::PlatformState { t, platform: pid, what: format!("too heavy to move here ({n} men: {force:.0} N against {need:.0} N)") }); }
                }
                self.w.platforms[i].speed = 0.0;
                continue;
            }
            let dist = dest.dist(pl.pos);
            let want = dir.angle();
            let dh = rb_core::geom::angle_diff(want, pl.heading + std::f64::consts::PI);
            // The gun is run trail first (the men on the trail and wheels push the muzzle away):
            // its heading (the muzzle) points back along the way it goes.
            let step = dh.clamp(-PUSH_TURN_RAD_S * dt, PUSH_TURN_RAD_S * dt);
            let mv = (v * dt).min(dist);
            let old = pl.pos;
            let new = self.w.terrain.clamp(old + dir * mv);
            let heading = rb_core::geom::angle_diff(pl.heading + step, 0.0);
            {
                let pm = &mut self.w.platforms[i];
                pm.pos = new; pm.heading = heading; pm.speed = v;
                if dist - mv < 0.5 { pm.move_to = None; pm.speed = 0.0; pm.gun.as_mut().unwrap().pushing = false; self.w.log.push(Event::PlatformState { t, platform: pid, what: "moved by hand".into() }); }
            }
            // The men go with it (each at his post) and pay for it: walking under their loads
            // and the push (docs/19).
            let share = resist / n as f64;
            let pl = self.w.platforms[i].clone();
            for &m in &srv {
                let to = self.w.terrain.clamp(post_pos(&self.w, &pl, &ty, m));
                let kj = (share * v / physique::MUSCLE_EFFICIENCY.v() + physique::metabolic_w(self.w.person(m), v, 100.0 * slope, false)) * dt / 1000.0;
                let pm = self.w.person_mut(m);
                pm.pos = to; pm.move_to = None; pm.vel = dir * v;
                physique::book_work(&mut pm.physio, kj, dt);
            }
        }
    }
}
