//! What men see and hear of vehicles (docs/14 §6): a first, coarse model kept apart from the
//! person-to-person senses (rb-senses), run after them for the men due to perceive. A vehicle
//! is a large target: seen along a clear sight line to its turret top or hull with a detection
//! rate that falls with range and rises when it moves or fires; heard by its engine and tracks
//! (dB at 1 m from its type) over the ambient. A crewman buttoned up sees only through his
//! vision ports (their arcs and magnification); with his head out, all round. What is seen
//! goes into the man's `Belief::vehicles`, never into his infantry contacts. An enemy tank
//! seen close weighs on a man on foot (stress; docs/10, grade T).
use super::*;
use rb_core::belief::VehicleContact;
use rb_core::platform::*;
use rb_core::V3;
use super::platform::able_aboard;

/// Range at which a still vehicle in the open is found at the base rate (per second), m, and
/// the base rate (grade T, to fit: a tank in the open is found within seconds out to ~1 km).
pub const DETECT_R0_M: f64 = 700.0;
pub const DETECT_RATE: f64 = 1.0;
/// Moving or firing multiply the rate (grade T).
pub const MOVING_MULT_SEEN: f64 = 3.0;
pub const FIRING_MULT_SEEN: f64 = 6.0;
/// A vehicle is heard while its sound is this far over the ambient, dB (grade D).
pub const HEAR_MARGIN_DB: f64 = 6.0;
/// Air absorption, dB/m (grade D, low frequencies of engines and tracks).
pub const ABSORB_DB_M: f64 = 0.004;
/// Stress per second on a man on foot who sees an enemy tank within `FEAR_R_M` (grade T;
/// "tank fright", docs/13 §5), scaled by closeness.
pub const FEAR_PER_S: f64 = 0.004;
pub const FEAR_R_M: f64 = 300.0;
/// A vehicle seen within this range is recognised by type (a Panther from a Pz IV), m (grade T:
/// crews and infantry were trained on silhouettes; beyond ~1.5 km only "a tank").
pub const RECOGNISE_M: f64 = 1500.0;
/// A still, concealed towed gun (docs/21 §2) is found by deliberate search: an observer on the
/// move (a man walking or running, a crewman in a moving vehicle) searches for one at this
/// share of the rate of a still observer (grade D: the halt to observe of tank and infantry
/// teaching, "halt, observe, then move", FM 17-12 and FM 17-30, 1942-43; detection of small
/// low-contrast targets from moving vehicles is a fraction of that from the halt in later
/// field trials). Its muzzle blast is seen moving or not. Before this, the German platoon's
/// ~35 men walking up and the tank crews driving on found a dug-in, camouflaged 57 mm at
/// 850-1,300 m in 2 of 4 runs before it fired (drill-atgun-assault, seeds 1-4).
pub const MOVING_SEARCH: f64 = 0.2;

/// Tank fright by training and situation (docs/15): green troops (3 months' training) ×1.6,
/// trained (8 months) ×1, veterans (12 months) ×0.6, interpolated; ×0.5 in a hole or trench
/// (men drilled to let a tank pass over their slit trench feared it less: the US and German
/// "overrun" training of 1943-44, "Überrollen lassen"; grade C for the practice, D for the
/// figures); ×0.7 with an anti-tank weapon of his own, in hand or slung (grade D).
fn tank_fear_k(w: &rb_core::World, i: usize) -> f64 {
    let p = &w.persons[i];
    let m = p.skills.training_months;
    let train = if m <= 3.0 { 1.6 } else if m <= 8.0 { 1.6 - 0.6 * (m - 3.0) / 5.0 } else if m <= 12.0 { 1.0 - 0.4 * (m - 8.0) / 4.0 } else { 0.6 };
    let hole = if w.terrain.excavation_at(p.pos).is_some() { 0.5 } else { 1.0 };
    let at = |ws: &Option<rb_core::person::WeaponState>| ws.as_ref().is_some_and(|ws| w.catalogue.weapon(ws.ty).class == rb_core::data::WeaponClass::AntiTank && ws.loaded + ws.spare > 0);
    let means = if at(&p.kit.weapon) || at(&p.kit.second) { 0.7 } else { 1.0 };
    train * hole * means
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::terrain::{Material, Terrain, Wall};

    #[test]
    fn sight_cache_refreshes_after_a_wall_change_or_observer_movement() {
        let mut terrain = Terrain::flat(100.0, 100.0, 4.0);
        let mut cache = VehicleSightCache::default();
        let eye = V3 { x: 10.0, y: 50.0, z: 1.0 };
        let top = V3 { x: 90.0, y: 50.0, z: 1.5 };
        cache.prepare(terrain.sight_version, 1);
        assert_eq!(cache.transmittance(&terrain, 0, eye, top, 0.5), 1.0);

        terrain.add_wall(Wall {
            a: V2::new(50.0, 40.0),
            b: V2::new(50.0, 60.0),
            height_m: 2.0,
            thickness_m: 0.5,
            material: Material::Stone,
        });
        cache.prepare(terrain.sight_version, 1);
        assert_eq!(cache.transmittance(&terrain, 0, eye, top, 0.5), 0.0);

        let raised_eye = V3 { z: 4.0, ..eye };
        assert_eq!(cache.transmittance(&terrain, 0, raised_eye, top, 0.5), 1.0);
    }
}

/// What an observer takes for a kill before the vehicle is knocked out in truth (docs/21 §9): it
/// burns, or most of its crew are seen to have bailed out (grade C: the bail-out and the
/// "brew-up" were how gunners and tank crews read a kill; a perforation alone was not seen for
/// certain, and German gunners fired on until a tank burned or was abandoned). Before, a gun
/// went on putting rounds into a tank whose crew had bailed while one wounded man stayed
/// inside (drill-atgun-column seed 1: two more Pak 40 rounds into Sherman 2). Not for towed
/// guns (their men are never aboard) or crewless range targets.
fn seen_dead(w: &rb_core::World, pl: &Platform) -> bool {
    if pl.gun.is_some() || pl.target || pl.knocked_out { return pl.knocked_out }
    let ty = w.catalogue.platform(pl.ty);
    // (the crew's seats only: passengers dismounting is not a bail-out; a man who bails out
    // leaves his seat empty)
    let seats = ty.slots.iter().filter(|s| s.role != SlotRole::Passenger).count();
    let aboard = pl.crew.iter().enumerate().filter(|(k, c)| c.is_some_and(|c| w.aboard_of(c).is_some()) && ty.slots.get(*k).is_none_or(|s| s.role != SlotRole::Passenger)).count();
    pl.burning.is_some() || (seats > 0 && 2 * aboard < seats)
}

#[derive(Clone, Copy)]
struct VehicleSight {
    eye: V3,
    top: V3,
    mid_z: f64,
    transmittance: f64,
}

/// Reuse terrain queries while the endpoints and the terrain's sight geometry stay fixed.
/// A slot collision only evicts a result. The storage stays bounded on large scenarios.
#[derive(Default)]
pub(super) struct VehicleSightCache {
    terrain_version: u64,
    slots: Vec<Option<VehicleSight>>,
}

impl VehicleSightCache {
    fn prepare(&mut self, terrain_version: u64, pairs: usize) {
        let size = pairs.min(65_536);
        if self.terrain_version != terrain_version || self.slots.len() != size {
            self.slots.resize(size, None);
            self.slots.fill(None);
            self.terrain_version = terrain_version;
        }
    }

    fn transmittance(&mut self, terrain: &rb_core::terrain::Terrain, pair: usize, eye: V3, top: V3, mid_z: f64) -> f64 {
        let idx = pair % self.slots.len();
        let slot = &mut self.slots[idx];
        if let Some(s) = slot {
            if s.eye == eye && s.top == top && s.mid_z == mid_z { return s.transmittance; }
        }
        let transmittance = trace_top_mid(terrain, eye, top, mid_z);
        *slot = Some(VehicleSight { eye, top, mid_z, transmittance });
        transmittance
    }
}

/// The share of light the terrain (ground, walls, vegetation) lets through from `eye` to a
/// vehicle: to its top, else (the better) to its hull middle at `mid_z`.
fn trace_top_mid(terrain: &rb_core::terrain::Terrain, eye: V3, top: V3, mid_z: f64) -> f64 {
    let trace = |target| {
        let sight = terrain.sight(eye, target);
        if sight.blocked { 0.0 } else { sight.transmittance }
    };
    let top_tr = trace(top);
    if top_tr == 1.0 { 1.0 } else { top_tr.max(trace(top.xy().with_z(mid_z))) }
}

/// The two points a sight line to vehicle `pl` is drawn to: its top (0.1 m under it) and the
/// height of its hull middle (a gun dug in sits `sink_m` down in its pit, docs/21).
fn sight_points(w: &World, pl: &Platform) -> (V3, f64) {
    let ty = w.catalogue.platform(pl.ty);
    let g = w.ground_at(pl.pos);
    (pl.pos.with_z(g + ty.height_m() - 0.1 - pl.sink_m), g + ty.hull.clearance_m + 0.5 * ty.hull.height_m - pl.sink_m)
}

/// A vehicle already in view stays in view while the terrain lets more than this through to it
/// (and a sight still finds it through the air and smoke); a new one is looked for above
/// `ACQUIRE_TR` (grade D, as before).
pub const KEEP_TR: f64 = 0.1;
pub const ACQUIRE_TR: f64 = 0.05;

/// Whether the man `p` sees vehicle `pl` now: the vehicle senses' test of a vehicle held in view
/// (the terrain over `KEEP_TR` to its top or hull middle, his port or sight on its bearing, and
/// the sight finding it through the air, the smoke and the dark), from his eye `eye`. The one test
/// of a guided missile's operator, at launch, in choosing his target and in flight (docs/66 §1.1:
/// "the operator must observe both missile and target", FM 100-2-3).
pub(crate) fn sees_vehicle(w: &World, p: &rb_core::person::Person, eye: V3, pl: &Platform) -> bool {
    let (top, mid) = sight_points(w, pl);
    if trace_top_mid(&w.terrain, eye, top, mid) <= KEEP_TR { return false }
    let bearing = (pl.pos - eye.xy()).angle();
    let ports = view_ports(w, p);
    let Some(mag) = (match &ports { None => Some(1.0), Some(v) => port_mag(v, bearing) }) else { return false };
    if rb_senses::params::VEHICLE_LOST_IN_OBSCURANT.v() == 0.0 { return true }
    let ty = w.catalogue.platform(pl.ty);
    let r = eye.xy().dist(pl.pos).max(1.0);
    let light = w.light.ambient.clamp(0.02, 1.0);
    let atm = rb_senses::optics::Atmosphere::of_world(w);
    let smoke_t = if w.smoke.is_empty() { 1.0 } else { w.smoke_transmittance(eye, top) };
    let crit = if w.t - pl.last_fired < 10.0 { f64::INFINITY } else { (ty.hull.width_m * ty.height_m()).sqrt() };
    let dt0 = if !pl.knocked_out && !pl.destroyed && able_aboard(w, pl) > 0 { rb_senses::optics::DT0_VEHICLE_RUNNING_K } else { rb_senses::optics::DT0_VEHICLE_COLD_K };
    let one = |m: f64, name: &str| { let o = rb_senses::optics::optical("port", m, ""); let s = if name.is_empty() { &o } else { rb_senses::optics::sensor(name).unwrap_or(&o) }; rb_senses::optics::vehicle_scale(s, &atm, light, r, dt0, smoke_t, crit) };
    match view_sights(w, p) {
        None => one(mag, "").is_some(),
        Some(v) => v.iter().filter(|x| rb_core::geom::angle_diff(bearing, x.0).abs() <= x.1).any(|x| one(x.2, x.3).is_some()),
    }
}

/// Detection by the area shown (`shown_root`, docs/24 §9 (d)): off until measured on more seeds
/// (Valley of Tears better, Singling's surrenders 5.50 -> 4.25 at 8 seeds, band 5-40; docs/28).
pub const AREA_SHOWN: bool = false;

/// The root of the share of its full face a vehicle at `at` (ground `g`) shows to `eye`: 1 when
/// its hull middle is in view; hull down, its turret alone (the hull's top hidden too) or its
/// turret and the top half of its hull, over the whole (`platform::exposed`'s cases).
fn shown_root(terrain: &rb_core::terrain::Terrain, ty: &PlatformType, eye: V3, at: V2, g: f64) -> f64 {
    let (cl, hh, hw) = (ty.hull.clearance_m, ty.hull.height_m, ty.hull.width_m.min(ty.hull.length_m));
    if !terrain.sight(eye, at.with_z(g + cl + 0.5 * hh)).blocked { return 1.0 }
    let (tuh, tuw) = ty.turret.as_ref().map_or((0.0, hw), |u| (u.height_m, u.width_m));
    let (h, w) = if tuh > 0.1 && terrain.sight(eye, at.with_z(g + cl + hh - 0.1)).blocked { (tuh, tuw) }
        else { (0.5 * hh + tuh, if tuh > 0.1 { tuw.max(0.5 * (tuw + hw)) } else { hw }) };
    ((h * w) / ((hh + tuh).max(0.1) * hw.max(0.1))).clamp(0.05, 1.0).sqrt()
}

impl Sim {
    pub(super) fn platform_senses(&mut self, sched: &rb_core::ports::Schedule) {
        let t = self.w.t;
        let dt_p = self.periods.perceive as f64 * self.w.dt;
        let n = self.w.persons.len();
        let platforms = self.w.platforms.len();
        self.vehicle_sight.prepare(self.w.terrain.sight_version, n.saturating_mul(platforms));
        let light = self.w.light.ambient.clamp(0.02, 1.0);
        // The air this step, by channel (rb-senses `optics`, docs/37 §8): clear = the calibrated case.
        let atm = rb_senses::optics::Atmosphere::of_world(&self.w);
        // The sun's direction (a scenario with a `sun`, docs/11): glare and frontal light.
        let sun = self.w.light.sun.as_ref().map(|s| s.at(t).dir);
        for i in 0..n {
            if !sched.due(i) { continue }
            let p = &self.w.persons[i];
            if p.body.dead || !p.can_act() { continue }
            let my = self.w.aboard_of(p.id).map(|a| a.platform);
            let eye = p.eye(self.w.body_base(p));
            let side = p.side;
            // Ports of a crewman buttoned up: (world bearing, half width, magnification).
            let ports = view_ports(&self.w, p);
            let sights = view_sights(&self.w, p);
            let on_the_move = match my { Some(pid) => self.w.platform(pid).speed.abs() > 0.5, None => p.vel.len() > 0.5 };
            let mut seen: Vec<VehicleContact> = vec![];
            let mut fear = 0.0;
            for j in 0..platforms {
                let pl = &self.w.platforms[j];
                if Some(pl.id) == my { continue }
                let ty = self.w.catalogue.platform(pl.ty);
                let r = eye.xy().dist(pl.pos).max(1.0);
                let key = platform_key(pl.id);
                let prev = p.belief.vehicle(key);
                let bearing = (pl.pos - eye.xy()).angle();
                // Sight: through a port's arc when buttoned, then the sight line.
                let mag = match &ports { None => Some(1.0), Some(v) => port_mag(v, bearing) };
                let mut visible = false;
                if let Some(mag) = mag {
                    let g = self.w.ground_at(pl.pos);
                    // (a gun dug in sits `sink_m` down in its pit, docs/21)
                    let top = g + ty.height_m() - 0.1 - pl.sink_m;
                    let mid = g + ty.hull.clearance_m + 0.5 * ty.hull.height_m - pl.sink_m;
                    let tr = self.vehicle_sight.transmittance(&self.w.terrain, i * platforms + j, eye, pl.pos.with_z(top), mid);
                    if tr > ACQUIRE_TR {
                        // Through the air and smoke by each sight that holds the bearing (rb-senses
                        // `optics::vehicle_scale`, docs/37 §8.4): exactly `mag * sqrt(light)` for
                        // optical sights in clear air without smoke; a thermal sight sees a running
                        // engine; under its threshold a sight finds nothing.
                        let smoke_t = if self.w.smoke.is_empty() { 1.0 } else { self.w.smoke_transmittance(eye, pl.pos.with_z(top)) };
                        // Its critical dimension (Johnson: root of the frontal area) for the night
                        // edge; a vehicle that has just fired shows its flash, a point source seen
                        // far beyond it (as the person law's flash).
                        let crit = if t - pl.last_fired < 10.0 { f64::INFINITY } else { (ty.hull.width_m * ty.height_m()).sqrt() };
                        let dt0 = if !pl.knocked_out && !pl.destroyed && able_aboard(&self.w, pl) > 0 { rb_senses::optics::DT0_VEHICLE_RUNNING_K } else { rb_senses::optics::DT0_VEHICLE_COLD_K };
                        let one = |m: f64, name: &str| { let o = rb_senses::optics::optical("port", m, ""); let s = if name.is_empty() { &o } else { rb_senses::optics::sensor(name).unwrap_or(&o) }; rb_senses::optics::vehicle_scale(s, &atm, light, r, dt0, smoke_t, crit) };
                        let scale = match &sights {
                            None => one(mag, ""),
                            Some(v) => v.iter().filter(|x| rb_core::geom::angle_diff(bearing, x.0).abs() <= x.1).filter_map(|x| one(x.2, x.3)).fold(None, |a: Option<f64>, m| Some(a.map_or(m, |a| a.max(m)))),
                        };
                        // A vehicle in view stays in view while the terrain lets it (and, with
                        // VEHICLE_LOST_IN_OBSCURANT on, while a sight still finds it through the air,
                        // smoke and the night edge, as a man is lost behind smoke).
                        if prev.is_some_and(|v| v.visible) && tr > KEEP_TR && (scale.is_some() || rb_senses::params::VEHICLE_LOST_IN_OBSCURANT.v() == 0.0) { visible = true; } else {
                            // What shows of it (docs/24 §9): a vehicle whose hull middle is hidden
                            // (hull down behind a crest, a berm or a wall) is found as a smaller
                            // target: the range scales with the critical dimension, the root of
                            // the area shown (Johnson's criteria, 1958; the ACQUIRE model, US Army
                            // NVESD; B for the law). Towed guns have their own concealment.
                            let r0 = DETECT_R0_M * scale.unwrap_or(0.0) * if AREA_SHOWN && pl.gun.is_none() { shown_root(&self.w.terrain, ty, eye, pl.pos, g - pl.sink_m) } else { 1.0 };
                            let mut rate = DETECT_RATE * tr / (1.0 + (r / r0).powi(2));
                            if pl.speed.abs() > 0.5 { rate *= MOVING_MULT_SEEN; }
                            if t - pl.last_fired < 10.0 { rate *= FIRING_MULT_SEEN; }
                            // Looking into a low sun (rb-senses `sun_factor`; sights and
                            // periscopes buttoned up somewhat less than the naked eye).
                            if let Some(s) = sun {
                                let g = if ports.is_some() { rb_senses::params::SUN_GLARE_BUTTONED.v() } else { rb_senses::params::SUN_GLARE_EYE.v() };
                                rate *= rb_senses::sun_factor(s, (pl.pos - eye.xy()) * (1.0 / r), g);
                            }
                            // A towed gun (docs/21): its low silhouette, its pit and camouflage;
                            // the muzzle blast and the dust it raises give it away.
                            if let (Some(gs), Some(spec)) = (&pl.gun, ty.gun) {
                                rate *= spec.conceal_open.v() * if gs.dug_in { spec.conceal_dug.v() } else { 1.0 } * if gs.camouflaged { spec.conceal_camo.v() } else { 1.0 };
                                if t - pl.last_fired < spec.blast_s.v() { rate *= spec.blast_mult.v() / FIRING_MULT_SEEN; } else if on_the_move { rate *= MOVING_SEARCH; }
                            }
                            let mut rng = Rng::stream(self.w.seed, &[tag::PLATFORM, 0x5EE, i as u64, j as u64, self.w.tick]);
                            visible = rng.chance(1.0 - (-rate * dt_p).exp());
                        }
                    }
                }
                // Hearing (not inside a vehicle: its own engine drowns the rest).
                let heard = my.is_none() && !pl.destroyed && able_aboard(&self.w, pl) > 0 && {
                    let db = if pl.speed.abs() > 0.3 { ty.mobility.moving_db.v() } else { ty.mobility.idle_db.v() };
                    db - 20.0 * r.log10() - ABSORB_DB_M * r > self.w.noise.ambient_db + HEAR_MARGIN_DB
                };
                if !visible && !heard { continue }
                let mut rng = Rng::stream(self.w.seed, &[tag::PLATFORM, 0xEA2, i as u64, j as u64, self.w.tick]);
                // Seen: where it is (a vehicle in view is its own aiming mark; the range to it is
                // estimated by whoever lays a weapon on it, rb-sim `platform`).
                let (pos, err_m) = if visible { (pl.pos, 0.5 + 0.005 * r) } else {
                    // Heard: the bearing to within ~10°, the range to within ~40 %.
                    let b = bearing + rng.gauss(0.0, 0.17);
                    let rr = r * (1.0 + rng.gauss(0.0, 0.4)).clamp(0.4, 2.0);
                    (eye.xy() + V2::from_angle(b) * rr, 0.4 * r)
                };
                let last = prev.cloned();
                let enemy = pl.side != side;
                seen.push(VehicleContact { key, pos: if !visible { last.as_ref().filter(|v| t - v.last_seen < 20.0).map_or(pos, |v| v.pos) } else { pos }, err_m,
                    side: if visible || last.as_ref().is_some_and(|v| v.side.is_some()) { Some(pl.side) } else { None },
                    class: if visible { Some(ty.class) } else { last.as_ref().and_then(|v| v.class) },
                    heading: pl.heading, turret_bearing: ty.turret.as_ref().map(|_| pl.turret_bearing()), moving: pl.speed.abs() > 0.3, visible,
                    heard_only: !visible && last.as_ref().is_none_or(|v| v.heard_only),
                    last_seen: if visible { t } else { last.as_ref().map_or(-1e9, |v| v.last_seen) },
                    last_heard: if heard { t } else { last.as_ref().map_or(-1e9, |v| v.last_heard) },
                    last_fired: if visible && t - pl.last_fired < dt_p + 0.1 || heard && t - pl.last_fired < dt_p + 0.1 { pl.last_fired } else { last.as_ref().map_or(-1e9, |v| v.last_fired) },
                    knocked_out: if visible { pl.knocked_out || seen_dead(&self.w, pl) } else { last.as_ref().is_some_and(|v| v.knocked_out) },
                    type_name: if visible && r < RECOGNISE_M { Some(ty.name) } else { last.as_ref().and_then(|v| v.type_name) } });
                if visible && enemy && my.is_none() && !pl.knocked_out && ty.class.armoured() && r < FEAR_R_M { fear += FEAR_PER_S * dt_p * (1.0 - r / FEAR_R_M); }
            }
            let pm = &mut self.w.persons[i];
            for v in &mut pm.belief.vehicles { v.visible = false; }
            for v in seen {
                match pm.belief.vehicles.iter_mut().find(|x| x.key == v.key) { Some(x) => *x = v, None => pm.belief.vehicles.push(v) }
            }
            // Forget what is long out of sight and hearing.
            pm.belief.vehicles.retain(|v| t - v.last_seen.max(v.last_heard) < 600.0);
            if fear > 0.0 { let k = tank_fear_k(&self.w, i); let pm = &mut self.w.persons[i]; pm.nerve.stress = (pm.nerve.stress + fear * k).min(1.0); }
        }
    }
}
