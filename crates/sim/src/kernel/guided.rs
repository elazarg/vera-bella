//! Wire-guided missiles flown tick by tick (docs/66-guided-missiles.md): launched by a mount whose
//! round has `guidance` (rb-core `Guidance`), flown at the round's `muzzle_v` along the operator's
//! line of sight to the target, its offset from that line the operator's: the gather off the
//! rails, his steering toward where he sees the target (late by `response_s`, leading by his
//! running estimate of its crossing speed, which lags by `lead_s`), and his tracking noise. If he
//! cannot see the target he flies at his reckoning of it from what he last saw (his error
//! wanders); he launches only at a target he sees (`operator_sees`); if he is pinned, falls back,
//! breaks, is hit or leaves his post, control is lost and the missile flies on until it strikes
//! the ground. The last tens of metres are a ray of the rounds' own code (rb-effects
//! `fire_mount` with no dispersion) from the missile through its offset aim point, so the strike
//! on a vehicle (boxes, plates, penetration, behind-armour effects) is the guns'. Nothing here
//! runs in a world without missiles (`World::missiles` empty).
use super::*;
use rb_core::guided::*;
use rb_core::platform::*;
use rb_core::ports::MountShot;
use rb_core::geom::V3;

/// Integration step of a missile's flight, s (a tick may be 0.5 s; the missile does ~115 m/s).
pub const SUBSTEP_S: f64 = 0.05;
/// The flight's last metres before the target's range are resolved as a ray of the round (the
/// offset changes little over them: ~0.25 s of flight), m.
pub const TERMINAL_M: f64 = 30.0;
/// A point on the ground is seen while this share of light gets through to it (vegetation and
/// smoke) and no ground or wall stands between: the vehicle senses' threshold for a vehicle held
/// in view (`platform_senses::KEEP_TR`, grade D). A vehicle is seen by those senses' own test.
pub const SEE_MIN: f64 = super::platform_senses::KEEP_TR;
/// The replay's sample of a flight, s.
pub const SAMPLE_S: f64 = 0.5;
/// A missile out of control falls under gravity from its last velocity (grade D: no lift held).
const G: f64 = 9.81;

fn able(p: &rb_core::person::Person) -> bool { p.can_act() && !p.is_casualty() }

/// Whether the operator `op` sees the missile's target now, from his own eye (FM 100-2-3: "the
/// operator must observe both missile and target and guide the one towards the other", docs/42
/// §2.2): a vehicle by the vehicle senses' test of one held in view (`platform_senses::
/// sees_vehicle`: the terrain to its top or hull middle, his sight through the air and smoke);
/// a point on the ground by the terrain and smoke along the line to it. The one test of launch,
/// of the team's choice of target (`atgun::gun_view`) and of the flight (docs/66 §1.1).
pub(crate) fn operator_sees(w: &World, op: PersonId, target: MissileTarget) -> bool {
    let p = w.person(op);
    let eye = p.eye(w.body_base(p));
    match target {
        MissileTarget::Platform(tp) => super::platform_senses::sees_vehicle(w, p, eye, w.platform(tp)),
        MissileTarget::Point(x) => {
            let at = x.with_z(w.ground_at(x) + 0.5);
            let s = w.terrain.sight(eye, at);
            !s.blocked && s.transmittance * w.smoke_transmittance(eye, at) >= SEE_MIN
        }
    }
}

impl Sim {
    /// The operator's eye (world, z above datum).
    fn eye_of(&self, op: PersonId) -> V3 {
        let p = self.w.person(op);
        p.pos.with_z(self.w.body_base(p) + p.posture.eye_height_m())
    }

    /// The point the operator steers at and the target's ground velocity: the centre of what he
    /// sees of a vehicle (all of it, or the part over the ground or berm in front: `exposed`),
    /// else the point on the ground.
    fn missile_aim(&self, eye: V3, target: MissileTarget) -> (V3, V2) {
        match target {
            MissileTarget::Point(p) => (p.with_z(self.w.ground_at(p) + 0.5), V2::ZERO),
            MissileTarget::Platform(tp) => {
                let tpl = self.w.platform(tp);
                let ty = self.w.catalogue.platform(tpl.ty);
                let e = super::platform::exposed(&self.w, eye, tpl.pos, Some(ty));
                let h = if e.0 { e.3 } else { ty.hull.clearance_m + 0.5 * (ty.height_m() - ty.hull.clearance_m) } - tpl.sink_m;
                (tpl.pos.with_z(self.w.ground_at(tpl.pos) + h), V2::from_angle(tpl.heading) * tpl.speed)
            }
        }
    }

    /// The operator's tracking noise factor (as the gun layer's, `fire_mount`): his hands, the
    /// suppression on him, his training through the launcher's gunnery skill function.
    fn operator_k(&self, op: PersonId, ty: &PlatformType) -> f64 {
        let p = self.w.person(op);
        (1.0 + 0.5 * p.nerve.suppression.min(4.0)) * ty.gunnery.skill_k(p.skills.training_months) / p.body.capacities.weapon_handling().max(0.2)
    }

    /// Why the operator has lost control of the missile now, if he has.
    fn control_lost(&self, ms: &Missile) -> Option<&'static str> {
        let p = self.w.person(ms.operator);
        if !able(p) || p.out_of_action { return Some("control lost: operator down") }
        match p.nerve.state {
            NerveState::Pinned => return Some("control lost: operator pinned"),
            NerveState::FallingBack => return Some("control lost: operator fell back"),
            NerveState::Broken => return Some("control lost: operator broke"),
            _ => {}
        }
        let pl = self.w.platform(ms.platform);
        if pl.gun.is_some() {
            // A served launcher: he guides from his post (the control box is there).
            let ty = self.w.catalogue.platform(pl.ty);
            if p.pos.dist(super::atgun::post_pos(&self.w, pl, ty, ms.operator)) > super::atgun::POST_REACH_M { return Some("control lost: operator left his post") }
        } else if self.w.aboard_of(ms.operator).map(|a| a.platform) != Some(ms.platform) || pl.destroyed { return Some("control lost: operator out of the vehicle") }
        None
    }

    /// Launch a guided missile from mount `m` of `pid` (its round `rid`) by operator `op` at the
    /// target `target_pl` (else the point `aim2`): the shot booked as a gun's (rounds, the next
    /// one on the rails, the report and the signature), the mount not ready until it ends.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn launch_missile(&mut self, op: PersonId, pid: PlatformId, m: usize, rid: RoundTypeId, target_pl: Option<PlatformId>, aim2: V2, muzzle: V3, ty: &PlatformType) {
        let t = self.w.t;
        let rt = self.w.catalogue.round(rid).clone();
        let Some(gd) = rt.guidance else { return };
        let target = target_pl.map_or(MissileTarget::Point(aim2), MissileTarget::Platform);
        let eye = self.eye_of(op);
        let (aim, tvel) = self.missile_aim(eye, target);
        let serial = self.w.missiles.launched;
        self.w.missiles.launched += 1;
        let mut r = self.rng(&[tag::PLATFORM, 0x4D15, serial as u64, 0x1A0C]);
        let d = aim.xy() - eye.xy();
        let range = d.len().max(1.0);
        let u0 = d * (1.0 / range);
        let n0 = u0.perp();
        // Off the operator's line at the rails (he sits up to 15 m from them), plus the gather's
        // scatter: across either way, in height from above (the missile climbs off the rails and
        // is brought down onto the line).
        let rel = muzzle.xy() - eye.xy();
        let along = rel.dot(u0);
        let los_z = eye.z + (aim.z - eye.z) * along / range;
        let gs = gd.sd_gather_m.v();
        let gather = (rel.dot(n0) + r.gauss(0.0, gs), (muzzle.z - los_z) + r.gauss(0.0, gs).abs());
        let sd = gd.sd_settled_m.v() * self.operator_k(op, ty);
        let noise = (r.gauss(0.0, sd), r.gauss(0.0, sd));
        let lead_err = r.gauss(0.0, ty.gunnery.lead_err.v());
        let vlat = tvel.dot(n0);
        let v = rt.muzzle_v.v();
        self.w.missiles.flying.push(Missile {
            serial, platform: pid, mount: m as u8, operator: op, round: rid, target, launched: t, from: muzzle, pos: muzzle, vel: (u0 * v).with_z(0.0),
            along, eye, n0, gather, steer: 0.0, seen_lat: -vlat * gd.response_s.v(), seen_vlat: vlat, lead_err, noise, tgt_lat: 0.0, aim, lost: None, track: vec![(t, muzzle)],
        });
        // Booked as a gun's shot: the next missile on the rails; the mount is not ready again
        // until this one has ended (`end_missile`): one missile in flight per operator.
        let mt = &ty.mounts[m];
        {
            let pm = self.w.platform_mut(pid);
            pm.last_fired = t;
            let msm = &mut pm.mounts[m];
            msm.shots_at_target += 1;
            if let Armament::Gun { .. } = &mt.armament {
                let cur = msm.loaded.take();
                let next = cur.filter(|c| msm.stowed.iter().any(|e| e.0 == *c && e.1 > 0)).or_else(|| msm.stowed.iter().find(|e| e.1 > 0).map(|e| e.0));
                if let Some(nx) = next { if let Some(e) = msm.stowed.iter_mut().find(|e| e.0 == nx) { e.1 -= 1; } msm.loaded = Some(nx); }
            }
            msm.ready_at = f64::INFINITY;
        }
        // The launch is heard as a shot of its report, seen by the launcher's signature (its
        // `gun.blast_mult` for `blast_s`, rb-sim `platform_senses`).
        let db = rt.report_db.v();
        self.w.noise.recent.push(Sound { pos: muzzle.xy(), db_1m: db, t, source: Some(op), kind: SoundKind::Shot });
        self.stimuli.push(Stimulus::Shot { shooter: op, from: muzzle.xy(), class: WeaponClass::Cannon, db_1m: db });
        self.w.log.push(Event::PlatformShot { t, platform: pid, mount: m as u8, by: op, round: rt.name, from: muzzle.xy(), aim: aim.xy() });
        self.w.log.push(Event::Missile { t, serial, platform: pid, by: op, what: "launched", at: muzzle });
        self.w.person_mut(op).nerve.last_fire_t = t;
        self.w.person_mut(op).last_shot_t = t;
    }

    /// One tick of every missile in flight (in launch order).
    pub(super) fn missiles_step(&mut self, dt: f64) {
        let mut i = 0;
        while i < self.w.missiles.flying.len() {
            if self.missile_tick(i, dt) { self.w.missiles.flying.remove(i); } else { i += 1; }
        }
    }

    /// Fly missile `i` through this tick; true when it has ended (and been booked).
    fn missile_tick(&mut self, i: usize, dt: f64) -> bool {
        // (the kernel's clock is at the start of the tick; the flight covers it to t + dt)
        let t0 = self.w.t;
        let mut ms = self.w.missiles.flying[i].clone();
        let rt = self.w.catalogue.round(ms.round).clone();
        let gd = rt.guidance.unwrap();
        let lty = self.w.catalogue.platform(self.w.platform(ms.platform).ty).clone();
        let v = rt.muzzle_v.v();
        let mut r = self.rng(&[tag::PLATFORM, 0x4D15, ms.serial as u64, self.w.tick]);
        // Control: lost for good once lost (the wire run out, the operator gone from it).
        if ms.lost.is_none() {
            if let Some(what) = self.control_lost(&ms).or((ms.along > gd.max_m.v()).then_some("control lost: wire run out")) {
                ms.lost = Some((self.w.t, what));
                self.w.log.push(Event::Missile { t: self.w.t, serial: ms.serial, platform: ms.platform, by: ms.operator, what, at: ms.pos });
            }
        }
        let n = ((dt / SUBSTEP_S).ceil() as usize).max(1);
        let h = dt / n as f64;
        let start = ms.pos;
        if ms.lost.is_some() {
            // Out of control: on along its last velocity, falling, until it strikes the ground.
            for k in 0..n {
                let prev = ms.pos;
                ms.vel.z -= G * h;
                ms.pos = ms.pos + ms.vel * h;
                let tk = t0 + (k + 1) as f64 * h;
                if ms.pos.z <= self.w.ground_at(ms.pos.xy()) {
                    let end = self.ground_point(prev, ms.pos);
                    self.end_missile(ms, tk, end, "ground", &mut r);
                    return true;
                }
                self.sample(&mut ms, tk);
            }
            if let Some(end) = self.wall_strike(start, ms.pos) { let tk = self.w.t + dt; self.end_missile(ms, tk, end, "wall", &mut r); return true }
            self.w.missiles.flying[i] = ms;
            return false;
        }
        // Under control: the operator's line to the target now, whether he sees it, his state.
        let eye = self.eye_of(ms.operator);
        let (aim_now, tvel) = self.missile_aim(eye, ms.target);
        let sees = operator_sees(&self.w, ms.operator, ms.target);
        // He sees the missile by its flare while the terrain and smoke let it through (the
        // point test of `SEE_MIN`, from where it was at the start of the tick).
        let flare = { let s = self.w.terrain.sight(eye, ms.pos); !s.blocked && s.transmittance * self.w.smoke_transmittance(eye, ms.pos) >= SEE_MIN };
        // Seen, he steers at the target where it is. Unseen, he has only what he last saw: he
        // carries the line on across at the crossing speed he last judged (`seen_vlat`), and
        // the target's place he flies against is that reckoning, never where it truly is (before,
        // the line froze while the offset still followed the hidden target: the miss was its
        // crossing speed times the time unseen, whatever it did; docs/66 §1.1).
        let reckon = ms.seen_vlat * dt;
        let aim_end = if sees { aim_now } else { ms.aim + (ms.n0 * reckon).with_z(0.0) };
        let aim_start = ms.aim;
        let k_op = self.operator_k(ms.operator, &lty);
        let sd = gd.sd_settled_m.v() * k_op;
        let (resp, lead_s, settle) = (gd.response_s.v(), gd.lead_s.v(), gd.settle_s.v());
        let a_noise = (-h / resp).exp();
        let lat_end = if sees { (aim_now.xy() - ms.eye.xy()).dot(ms.n0) } else { ms.tgt_lat + reckon };
        let lat_start = ms.tgt_lat;
        let vlat = if sees { tvel.dot(ms.n0) } else { ms.seen_vlat };
        for k in 0..n {
            let f = (k + 1) as f64 / n as f64;
            let tk = t0 + (k + 1) as f64 * h;
            let tgt = aim_start + (aim_end - aim_start) * f;
            ms.tgt_lat = lat_start + (lat_end - lat_start) * f;
            if sees {
                // What he perceives of the target (late by his response), his lead by his running
                // estimate of its crossing speed (with his error of judging it), and the missile
                // brought toward that line with the gather's time constant.
                ms.seen_lat += (ms.tgt_lat - ms.seen_lat) * (1.0 - (-h / resp).exp());
                ms.seen_vlat += (vlat - ms.seen_vlat) * (1.0 - (-h / lead_s).exp());
                let cmd = ms.seen_lat + ms.seen_vlat * resp * (1.0 + ms.lead_err);
                ms.steer += (ms.seen_vlat + (cmd - ms.steer) / settle) * h;
                let gk = (-h / settle).exp();
                ms.gather = (ms.gather.0 * gk, ms.gather.1 * gk);
                let q = sd * (1.0 - a_noise * a_noise).sqrt();
                ms.noise = (ms.noise.0 * a_noise + r.gauss(0.0, q), ms.noise.1 * a_noise + r.gauss(0.0, q));
            } else if flare {
                // The target unseen, the missile seen: he flies it at his reckoning of the
                // target, by the same law with the crossing speed he last judged; with nothing to
                // hold it against, his tracking error wanders.
                ms.seen_lat += (ms.tgt_lat - ms.seen_lat) * (1.0 - (-h / resp).exp());
                let cmd = ms.seen_lat + ms.seen_vlat * resp * (1.0 + ms.lead_err);
                ms.steer += (ms.seen_vlat + (cmd - ms.steer) / settle) * h;
                let gk = (-h / settle).exp();
                ms.gather = (ms.gather.0 * gk, ms.gather.1 * gk);
                let q = sd * (1.0 - a_noise * a_noise).sqrt();
                ms.noise = (ms.noise.0 + r.gauss(0.0, q), ms.noise.1 + r.gauss(0.0, q));
            } else {
                // Neither seen: no correction. His hand holds its last rate, the line he reckons
                // moves with it, so the missile keeps its offset from that line while his error
                // wanders.
                ms.steer += ms.seen_vlat * h;
                let q = sd * (1.0 - a_noise * a_noise).sqrt();
                ms.noise = (ms.noise.0 + r.gauss(0.0, q), ms.noise.1 + r.gauss(0.0, q));
            }
            ms.along += v * h;
            let prev = ms.pos;
            let d = tgt.xy() - ms.eye.xy();
            let range = d.len().max(1.0);
            let u = d * (1.0 / range);
            let across = ms.steer - ms.tgt_lat + ms.gather.0 + ms.noise.0;
            let height = ms.gather.1 + ms.noise.1;
            let los_z = ms.eye.z + (tgt.z - ms.eye.z) * ms.along / range;
            let xy = ms.eye.xy() + u * ms.along + u.perp() * across;
            let g = self.w.ground_at(xy);
            // The path he flies clears the ground the line runs over (he keeps the missile above
            // it in mid-course); the gather's and his steering's offset can put it into rising
            // ground. His noise in height is drawn but kept above the ground here: it counts in
            // the strike (the ray at the end), not as a graze in mid-course (docs/66 §1).
            if los_z + ms.gather.1 <= g && ms.along > 5.0 {
                let end = self.ground_point(prev, xy.with_z(los_z + ms.gather.1));
                self.end_missile(ms, tk, end, "ground", &mut r);
                return true;
            }
            ms.pos = xy.with_z((los_z + height).max(g + 0.3));
            ms.vel = (ms.pos - prev) * (1.0 / h);
            // The last metres: the ray of the round through the offset aim point at the target's
            // range. Unseen, the missile flies on past where he reckons the target to be: it
            // reaches the target where the target truly is (or passes it, and flies on to the
            // ground; before, the flight ended at the stale range, 95 m short of a tank 11 m off
            // the line at El Firdan, docs/65 §65.18.4).
            let reach = match ms.target { MissileTarget::Platform(tp) if !sees => (self.w.platform(tp).pos - ms.eye.xy()).dot(u).max(ms.along + 1.0), _ => range };
            if reach - ms.along <= TERMINAL_M {
                let at = (ms.eye.xy() + u * reach + u.perp() * across).with_z(ms.eye.z + (tgt.z - ms.eye.z) * reach / range + height);
                ms.aim = tgt;
                return self.terminal(ms, tk, at, &mut r);
            }
            self.sample(&mut ms, tk);
        }
        ms.aim = aim_end;
        if let Some(end) = self.wall_strike(start, ms.pos) { let tk = self.w.t + dt; self.end_missile(ms, tk, end, "wall", &mut r); return true }
        self.w.missiles.flying[i] = ms;
        false
    }

    /// Record a sample of the flight for the replay every `SAMPLE_S`.
    fn sample(&self, ms: &mut Missile, t: Time) {
        if ms.track.last().is_none_or(|x| t - x.0 >= SAMPLE_S - 1e-9) { ms.track.push((t, ms.pos)); }
    }

    /// Where a segment a→b (b below the ground) meets the ground (bisection; grade: geometry).
    fn ground_point(&self, a: V3, b: V3) -> V3 {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..12 {
            let mid = 0.5 * (lo + hi);
            let p = a + (b - a) * mid;
            if p.z <= self.w.ground_at(p.xy()) { hi = mid } else { lo = mid }
        }
        let p = a + (b - a) * hi;
        p.xy().with_z(self.w.ground_at(p.xy()))
    }

    /// The first wall the segment a→b passes through below its top, if any: where.
    fn wall_strike(&self, a: V3, b: V3) -> Option<V3> {
        if self.w.terrain.walls.is_empty() { return None }
        let mut best: Option<(f64, V3)> = None;
        self.w.terrain.for_walls_crossing(a.xy(), b.xy(), |_, w| {
            if let Some((ua, _)) = rb_core::geom::seg_intersect(a.xy(), b.xy(), w.a, w.b) {
                let p = a + (b - a) * ua;
                if p.z < self.w.ground_at(p.xy()) + w.height_m && best.is_none_or(|x| ua < x.0) { best = Some((ua, p)); }
            }
        });
        best.map(|x| x.1)
    }

    /// The flight's end at the target: the round's ray from the missile through `at` (no
    /// dispersion: the offset is the missile's), resolved as a gun's round (rb-effects
    /// `fire_mount`, rb-sim `resolve_rounds`): vehicles struck, men hit or passed close.
    fn terminal(&mut self, ms: Missile, t: Time, at: V3, rng: &mut Rng) -> bool {
        let zero = rb_core::data::Param::new(0.0, "mrad", rb_core::data::Grade::A, "a guided missile's offset is its own (docs/66)");
        let (weapon, wid) = super::platform::round_weapon(&self.w.catalogue, ms.round, zero);
        let req = MountShot { shooter: ms.operator, platform: ms.platform, weapon, weapon_id: wid, muzzle: ms.pos, aim: at, range_est_m: at.xy().dist(ms.pos.xy()).max(1.0), sd_mrad: 0.0, rounds: 1, burst_step_mrad: 0.0, impact_fuze: false };
        let t0 = self.tic();
        let mut outcomes = if self.w.blank_fire { vec![] } else { self.models.ballistics.fire_mount(&self.w, &req, rng) };
        self.toc(Stage::Ballistics, t0);
        // The range of what it struck is from the rails, not from the ray's start.
        let flown = ms.from.xy().dist(ms.pos.xy());
        for o in &mut outcomes {
            if let Some(s) = o.platform.as_mut() { s.range_m += flown; }
            if let Some(h) = o.hit.as_mut() { h.range_m += flown; }
        }
        let hit = outcomes.iter().any(|o| o.platform.is_some());
        let end = outcomes.iter().find_map(|o| o.end).unwrap_or(at);
        let from = ms.pos.xy();
        let op = ms.operator;
        // (it strikes after the last metres at cruise speed)
        let t_end = t + ms.pos.dist(end) / self.w.catalogue.round(ms.round).muzzle_v.v().max(1.0);
        self.end_missile(ms, t_end, end, if hit { "hit" } else { "miss" }, rng);
        if self.defer_rounds { let r2 = rng.clone(); self.deferred_rounds.push((op, from, WeaponClass::Cannon, outcomes, r2)); } else { self.resolve_rounds(op, from, WeaponClass::Cannon, outcomes, rng); }
        true
    }

    /// A missile ends (`how`): its warhead bursts where it ended (its fragments if the round has
    /// any; the report and the blast), the flight is booked for the replay, and the mount gets its
    /// next missile ready after the round's loading time (Sagger: "within five seconds of the
    /// previous missile's impact", TRADOC Bulletin 2, docs/42 §2.1).
    fn end_missile(&mut self, mut ms: Missile, t: Time, end: V3, how: &'static str, rng: &mut Rng) {
        ms.track.push((t, end));
        let rt = self.w.catalogue.round(ms.round).clone();
        self.w.log.push(Event::Missile { t, serial: ms.serial, platform: ms.platform, by: ms.operator, what: how, at: end });
        if how != "hit" && how != "miss" {
            if let Some(frag) = rt.frag {
                let outs = self.he_burst(ms.operator, end, &rt, &frag, None, rng);
                self.resolve_rounds(ms.operator, end.xy(), WeaponClass::Cannon, outs, rng);
            } else {
                self.w.noise.recent.push(Sound { pos: end.xy(), db_1m: 185.0, t, source: Some(ms.operator), kind: SoundKind::Explosion });
                self.stimuli.push(Stimulus::Blast { at: end.xy(), db_1m: 185.0 });
                self.w.log.push(Event::Detonation { t, at: end.xy() });
            }
        }
        let ty = self.w.catalogue.platform(self.w.platform(ms.platform).ty).clone();
        if let Some(Armament::Gun { load_s, .. }) = ty.mounts.get(ms.mount as usize).map(|m| &m.armament) {
            self.w.platform_mut(ms.platform).mounts[ms.mount as usize].ready_at = t + load_s.v();
        }
        self.w.missiles.done.push(MissileFlight { serial: ms.serial, platform: ms.platform, mount: ms.mount, operator: ms.operator, round: rt.name, target: ms.target,
            launched: ms.launched, from: ms.from, track: ms.track, ended: t, end, how, lost: ms.lost });
    }
}
