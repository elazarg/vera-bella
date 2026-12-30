//! What men see and hear of vehicles (docs/14 §6): a first, coarse model kept apart from the
//! person-to-person senses (rb-senses), run after them for the men due to perceive. A vehicle
//! is a large target: seen along a clear sight line to its turret top or hull with a detection
//! rate that falls with range and rises when it moves or fires; heard by its engine and tracks
//! (dB at 1 m from its type) over the ambient. A crewman buttoned up sees only through his
//! vision ports (their arcs and magnification); with his head out, all round. What is seen
//! goes into the man's `Belief::vehicles`, never into his infantry contacts. An enemy tank
//! seen close weighs on a man on foot (stress; docs/10, grade T).
use super::*;
use rb_core::belief::{ContactSource, VehicleContact};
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

/// A continuous engine drone has a persistent localisation error. Blend
/// independent bearing and range biases over eight seconds (assumed) rather
/// than teleporting each sound on every perception tick. The weights give
/// unit variance throughout, even halfway between samples.
fn sound_bias(seed: u64, observer: usize, target: usize, t: f64) -> (f64, f64) {
    let at = t / 8.0;
    let sample = |k| {
        let mut rng = Rng::stream(seed, &[tag::PLATFORM, 0xEA2, observer as u64, target as u64, k]);
        (rng.gauss(0.0, 0.17), rng.gauss(0.0, 0.4))
    };
    let a = sample(at as u64);
    let b = sample(at as u64 + 1);
    let (v, u) = (at.fract() * std::f64::consts::FRAC_PI_2).sin_cos();
    (a.0 * u + b.0 * v, a.1 * u + b.1 * v)
}

/// Recognition is a separate question from detecting a shape or a flash.
/// The response and median of four cycles follow the project optics sheet
/// (docs/42 §1). Associating side with broad class is a modelling assumption.
/// Keep one threshold per observer and contact. A fixed view does not buy
/// hundreds of fresh attempts at resolving the very same silhouette.
fn recognition_probability(cycles: f64) -> f64 {
    let ratio = cycles / 4.0;
    if ratio <= 0.0 { return 0.0; }
    1.0 / (1.0 + ratio.powf(-2.7 - 0.7 * ratio))
}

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
    fn recognition_depends_on_resolved_detail() {
        assert_eq!(recognition_probability(0.0), 0.0);
        assert_eq!(recognition_probability(4.0), 0.5);
        let mut last = 0.0;
        for n in 1..=1000 {
            let p = recognition_probability(n as f64 / 10.0);
            assert!(p >= last && p <= 1.0);
            last = p;
        }
    }

    #[test]
    fn sound_estimates_change_continuously_across_intervals() {
        let a = sound_bias(1, 3, 4, 7.999999);
        let b = sound_bias(1, 3, 4, 8.0);
        assert!((a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6);
        assert_ne!(b, sound_bias(1, 5, 4, 8.0));
    }

    #[test]
    fn engine_sound_cannot_reveal_or_track_a_hidden_turret() {
        let key = platform_key(PlatformId(2));
        let estimate = V2::new(240.0, 90.0);
        let sound = VehicleContact::by_sound(key, 10.0, estimate, 96.0, None);
        assert_eq!(sound.source, ContactSource::Heard);
        assert!(sound.heard_only && !sound.visible);
        assert_eq!((sound.side, sound.class, sound.turret_bearing), (None, None, None));
        let sight = VehicleContact {
            pos: V2::new(350.0, 15.0), err_m: 2.0, heading: 0.7, turret_bearing: Some(1.2),
            last_seen: 15.0, moving: true, visible: true, heard_only: false,
            source: ContactSource::Seen, ..sound
        };
        let recent = VehicleContact::by_sound(key, 16.0, estimate, 96.0, Some(&sight));
        assert_eq!((recent.source, recent.pos, recent.err_m), (ContactSource::Seen, sight.pos, 2.0));
        let stale = VehicleContact::by_sound(key, 45.0, estimate, 96.0, Some(&recent));
        assert_eq!((stale.source, stale.pos, stale.err_m), (ContactSource::Heard, estimate, 96.0));
        assert_eq!((stale.heading, stale.turret_bearing), (0.7, Some(1.2)));
        assert!(!stale.visible);
        assert_eq!(stale.last_seen, 15.0);
    }

    #[test]
    fn visual_attention_uses_the_commanders_elapsed_search_interval() {
        use rb_core::belief::{Attention, AttentionKind, Focus};
        use rb_core::ports::Schedule;
        let sc = crate::scenario::find("drill-tank-range").unwrap();
        let mut w = (sc.build)(&Default::default(), &(sc.terrain)());
        let tank = &w.platforms[0];
        let observer = tank.crew_in(w.catalogue.platform(tank.ty), SlotRole::Commander).unwrap();
        let at = tank.pos + V2::new(0.0, 300.0); // clear ground before the hedge
        let target = w.platforms.iter_mut().find(|p| p.target).unwrap();
        target.pos = at;
        let key = platform_key(target.id);
        let target_index = target.id.0 as usize;
        let controllers = crate::default_controllers(&w);
        let mut sim = Sim::new(w, crate::default_models(), controllers);
        sim.w.t = 2.5;
        sim.w.tick = 25;
        let mut sched = Schedule::all(sim.w.persons.len(), 2.0);
        sched.state.fill(Schedule::INACTIVE);
        sched.state[observer.0 as usize] = Schedule::DUE;

        // The message ended before the last half-second. Its cost is still part of
        // this observer's two-second look. Keep the same per-target draws and sight.
        let pair = observer.0 as usize * sim.w.platforms.len() + target_index;
        let mut acquired = |seed, busy: bool, track: Option<&VehicleContact>| {
            sim.w.seed = seed;
            let p = sim.w.person_mut(observer);
            p.watch = None;
            p.belief = Default::default();
            if let Some(v) = track {
                p.belief.vehicles.push(v.clone());
                // Force the narrow interval between automatic retention
                // and complete loss, without changing the observer or draw.
                let sight = sim.vehicle_sight.slots[pair].as_mut().unwrap();
                sight.transmittance = 0.5 * (KEEP_TR + ACQUIRE_TR);
            }
            p.belief.attention = busy.then(|| Box::new(Attention {
                focus: Some(Focus { since: 1.0, until: 2.0, kind: AttentionKind::Message(rb_core::belief::AttendedMessage::Order), sector: None }),
                ..Default::default()
            }));
            sim.platform_senses(&sched);
            sim.w.person(observer).belief.vehicle(key).filter(|v| v.visible).cloned()
        };
        let mut delayed = 0;
        let mut track = None;
        for seed in 0..128 {
            let seen = acquired(seed, false, None);
            let occupied = acquired(seed, true, None);
            assert!(occupied.is_none() || seen.is_some());
            if seen.is_some() && occupied.is_none() { delayed += 1; }
            if track.is_none() { track = seen; }
        }
        assert!(delayed > 0);
        let track = track.unwrap();
        let mut retained = 0;
        for seed in 0..512 {
            let seen = acquired(seed, false, Some(&track)).is_some();
            assert_eq!(seen, acquired(seed, true, Some(&track)).is_some());
            retained += seen as usize;
        }
        assert!(retained > 0 && retained < 512);
    }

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
    shown: Option<(PlatformTypeId, f64, f64)>,
}

/// Reuse terrain queries while the endpoints and the terrain's sight geometry stay fixed.
/// A slot collision only evicts a result. The storage stays bounded on large scenarios.
#[derive(Default)]
pub(super) struct VehicleSightCache {
    terrain_version: u64,
    slots: Vec<Option<VehicleSight>>,
    smoke: rb_core::smokeindex::SmokeIndex,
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

    fn known(&self, pair: usize, eye: V3, top: V3, mid_z: f64) -> Option<f64> {
        let s = self.slots[pair % self.slots.len()]?;
        (s.eye == eye && s.top == top && s.mid_z == mid_z).then_some(s.transmittance)
    }

    fn transmittance(&mut self, terrain: &rb_core::terrain::Terrain, pair: usize, eye: V3, top: V3, mid_z: f64) -> f64 {
        let idx = pair % self.slots.len();
        let slot = &mut self.slots[idx];
        if let Some(s) = slot {
            if s.eye == eye && s.top == top && s.mid_z == mid_z { return s.transmittance; }
        }
        let transmittance = trace_top_mid(terrain, eye, top, mid_z);
        *slot = Some(VehicleSight { eye, top, mid_z, transmittance, shown: None });
        transmittance
    }

    // Called only after tracing this pair. Recognition still uses this
    // observer's current sight, atmosphere, light and range.
    fn area(&mut self, pair: usize, terrain: &rb_core::terrain::Terrain, id: PlatformTypeId, ty: &PlatformType, base: f64) -> f64 {
        let slot = pair % self.slots.len();
        let s = self.slots[slot].as_mut().unwrap();
        if let Some((kind, g, area)) = s.shown {
            if kind == id && g == base { return area; }
        }
        let area = shown_root(terrain, ty, s.eye, s.top.xy(), base);
        s.shown = Some((id, base, area));
        area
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
        self.w.index_smoke(&mut self.vehicle_sight.smoke);
        // These are properties of the target this pass. The observer's
        // individual view, hearing and classification stay inside the loop.
        let targets: Vec<_> = self.w.platforms.iter().map(|pl| {
            let ty = self.w.catalogue.platform(pl.ty);
            let g = self.w.ground_at(pl.pos);
            let top = pl.pos.with_z(g + ty.height_m() - 0.1 - pl.sink_m);
            let mid = g + ty.hull.clearance_m + 0.5 * ty.hull.height_m - pl.sink_m;
            let running = !pl.destroyed && able_aboard(&self.w, pl) > 0;
            (top, mid, g - pl.sink_m, running, seen_dead(&self.w, pl))
        }).collect();
        let light = self.w.light.ambient.clamp(0.02, 1.0);
        let eye_resolution = rb_senses::optics::eye().f_star(rb_senses::optics::c0_visible());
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
            // Focus free search within the available ports, without
            // widening any arc or helping classify an unresolved shape.
            let (search, bias) = rb_senses::visual_search(p, t, sched.since[i], sched.eyes(i));
            let on_the_move = match my { Some(pid) => self.w.platform(pid).speed.abs() > 0.5, None => p.vel.len() > 0.5 };
            let mut seen: Vec<VehicleContact> = vec![];
            let mut fear = 0.0;
            for j in 0..platforms {
                let pl = &self.w.platforms[j];
                if Some(pl.id) == my { continue }
                let ty = self.w.catalogue.platform(pl.ty);
                let (top, mid, base, running, abandoned) = targets[j];
                let r = eye.xy().dist(pl.pos).max(1.0);
                let key = platform_key(pl.id);
                let prev = p.belief.vehicle(key);
                let bearing = (pl.pos - eye.xy()).angle();
                // Sight: through a port's arc when buttoned, then the sight line.
                let mag = match &ports { None => Some(1.0), Some(v) => port_mag(v, bearing) };
                let mut visible = false;
                // An umpire's designated range target is known when acquired.
                // It still has to be in view. A live tank named over the radio
                // does not confer the ability to see its turret or exact type.
                let mut resolved = pl.target;
                if let Some(mag) = mag {
                    let pair = i * platforms + j;
                    let known = self.vehicle_sight.known(pair, eye, top, mid);
                    if known.is_none_or(|tr| tr > ACQUIRE_TR) {
                        // Through the air and smoke by each sight that holds the bearing (rb-senses
                        // `optics::vehicle_scale`, docs/37 §8.4): exactly `mag * sqrt(light)` for
                        // optical sights in clear air without smoke; a thermal sight sees a running
                        // engine; under its threshold a sight finds nothing.
                        let smoke_t = self.w.smoke_transmittance_on(eye, top, &self.vehicle_sight.smoke, f64::INFINITY);
                        // Its critical dimension (Johnson: root of the frontal area) for the night
                        // edge; a vehicle that has just fired shows its flash, a point source seen
                        // far beyond it (as the person law's flash).
                        let crit = if t - pl.last_fired < 10.0 { f64::INFINITY } else { (ty.hull.width_m * ty.height_m()).sqrt() };
                        let dt0 = if !pl.knocked_out && running { rb_senses::optics::DT0_VEHICLE_RUNNING_K } else { rb_senses::optics::DT0_VEHICLE_COLD_K };
                        let one = |m: f64, name: &str| { let o = rb_senses::optics::optical("port", m, ""); let s = if name.is_empty() { &o } else { rb_senses::optics::sensor(name).unwrap_or(&o) }; rb_senses::optics::vehicle_scale(s, &atm, light, r, dt0, smoke_t, crit) };
                        let scale = match &sights {
                            None => one(mag, ""),
                            Some(v) => v.iter().filter(|x| rb_core::geom::angle_diff(bearing, x.0).abs() <= x.1).filter_map(|x| one(x.2, x.3)).fold(None, |a: Option<f64>, m| Some(a.map_or(m, |a| a.max(m)))),
                        };
                        let tracking = prev.is_some_and(|v| v.visible);
                        let acquire = |tr: f64, area: f64| {
                            // At marginal contrast a track must pass another
                            // draw. Keep its previous law even on that path.
                            let (search, bias) = if tracking && p.belief.attention.is_some() && p.watch.is_none() {
                                (1.0, p.belief.search_bias(t, side))
                            } else { (search, bias) };
                            let r0 = DETECT_R0_M * scale.unwrap_or(0.0) * area;
                            let focus = search + bias.dot(pl.pos - eye.xy()) / r;
                            let mut rate = DETECT_RATE * tr * focus / (1.0 + (r / r0).powi(2));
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
                            1.0 - (-rate * dt_p).exp()
                        };
                        let draw = || Rng::stream(self.w.seed, &[tag::PLATFORM, 0x5EE, i as u64, j as u64, self.w.tick]).f64();
                        // A new acquisition can only lose contrast or area
                        // behind terrain. Reuse this pair's exact random
                        // draw with the full, unobscured silhouette first.
                        // Never apply that shortcut to a tracked vehicle.
                        let tr = match known {
                            Some(tr) => tr,
                            None if !tracking && draw() >= acquire(1.0, 1.0) => 0.0,
                            None => self.vehicle_sight.transmittance(&self.w.terrain, pair, eye, top, mid),
                        };
                        if tr > ACQUIRE_TR {
                            if tracking && tr > KEEP_TR && (scale.is_some() || rb_senses::params::VEHICLE_LOST_IN_OBSCURANT.v() == 0.0) {
                                visible = true;
                            } else {
                                let area = if AREA_SHOWN && pl.gun.is_none() {
                                    self.vehicle_sight.area(pair, &self.w.terrain, pl.ty, ty, base)
                                } else { 1.0 };
                                visible = draw() < acquire(tr, area);
                            }
                        }
                        if visible && !resolved {
                            // Even when a flash is conspicuous, use the actual
                            // silhouette for recognition, including hull cover.
                            let size = (ty.hull.width_m * ty.height_m()).sqrt();
                            let cycles = 1000.0 * eye_resolution * scale.unwrap_or(0.0) * size / r;
                            let threshold = Rng::stream(self.w.seed, &[tag::PLATFORM, 0x5E1, i as u64, j as u64]).f64();
                            // Skip the extra sight traces when even the whole
                            // face is too small. Guns use their own silhouette.
                            if threshold < recognition_probability(cycles) {
                                resolved = pl.gun.is_some() || threshold < recognition_probability(
                                    cycles * self.vehicle_sight.area(pair, &self.w.terrain, pl.ty, ty, base)
                                );
                            }
                        }
                    }
                }
                // Hearing (not inside a vehicle: its own engine drowns the rest).
                let heard = my.is_none() && running && {
                    let db = if pl.speed.abs() > 0.3 { ty.mobility.moving_db.v() } else { ty.mobility.idle_db.v() };
                    db - 20.0 * r.log10() - ABSORB_DB_M * r > self.w.noise.ambient_db + HEAR_MARGIN_DB
                };
                if !visible && !heard { continue }
                // Seen: where it is (a vehicle in view is its own aiming mark; the range to it is
                // estimated by whoever lays a weapon on it, rb-sim `platform`).
                let (pos, err_m) = if visible { (pl.pos, 0.5 + 0.005 * r) } else {
                    // Heard: the bearing to within ~10°, the range to within ~40 %.
                    let (db, dr) = sound_bias(self.w.seed, i, j, t);
                    let b = bearing + db;
                    let rr = r * (1.0 + dr).clamp(0.4, 2.0);
                    (eye.xy() + V2::from_angle(b) * rr, 0.4 * r)
                };
                let mut contact = if visible {
                    // If the warning preceded our first sight, apply the same
                    // spatial check as when it arrived with a shape in view.
                    let prev = prev.filter(|v| v.visually_identified || !matches!(v.source, ContactSource::Reported(_))
                        || v.matches_position(pos, err_m));
                    VehicleContact {
                        key, source: ContactSource::Seen, pos, err_m, visible: true, heard_only: false,
                        visually_identified: resolved || prev.is_some_and(|v| v.visually_identified),
                        side: if resolved { Some(pl.side) } else { prev.and_then(|v| v.side) },
                        class: if resolved { Some(ty.class) } else { prev.and_then(|v| v.class) },
                        heading: if resolved { pl.heading } else { prev.map_or(bearing, |v| v.heading) },
                        turret_bearing: if resolved { ty.turret.as_ref().map(|_| pl.turret_bearing()) }
                            else { prev.and_then(|v| v.turret_bearing) },
                        moving: pl.speed.abs() > 0.3, last_seen: t,
                        last_heard: if heard { t } else { prev.map_or(-1e9, |v| v.last_heard) },
                        last_fired: prev.map_or(-1e9, |v| v.last_fired),
                        knocked_out: if resolved { abandoned } else { prev.is_some_and(|v| v.knocked_out) },
                        type_name: if resolved && r < RECOGNISE_M { Some(ty.name) } else { prev.and_then(|v| v.type_name) },
                    }
                } else {
                    VehicleContact::by_sound(key, t, pos, err_m, prev)
                };
                if visible && t - pl.last_fired < dt_p + 0.1 { contact.last_fired = pl.last_fired; }
                if visible && resolved && pl.side != side && my.is_none() && !pl.knocked_out && ty.class.armoured() && r < FEAR_R_M {
                    fear += FEAR_PER_S * dt_p * (1.0 - r / FEAR_R_M);
                }
                seen.push(contact);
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
        // Evaluate internal warnings after every due observer has looked.
        self.crew_calls(sched);
    }
}
