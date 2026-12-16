//! Ground truth. Only the kernel and subsystem models touch this (P3).
use crate::data::Catalogue;
use crate::events::EventLog;
use crate::org::Unit;
use crate::person::Person;
use crate::terrain::Terrain;
use crate::{PersonId, Side, Time, UnitId, V2, V3};

/// A transient sound, for the noise field and hearing.
#[derive(Clone, Debug)]
pub struct Sound {
    pub pos: V2,
    /// Level at 1 m, dB SPL.
    pub db_1m: f64,
    pub t: Time,
    pub source: Option<PersonId>,
    pub kind: SoundKind,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundKind { Shot, Explosion, Voice, Whistle, Crack }

#[derive(Clone, Debug)]
pub struct NoiseField {
    /// Ambient level, dB SPL (quiet countryside ~35-45).
    pub ambient_db: f64,
    /// Recent transient sounds (kept for `memory_s`).
    pub recent: Vec<Sound>,
    pub memory_s: f64,
}
impl NoiseField {
    /// Masking noise at p as (ambient, impulsive) equivalent levels over the last second, dB.
    /// An impulse of peak level L lasting ~τ s contributes an equivalent continuous level over 1 s of
    /// L + 10·log10(τ). The muzzle blast's A-weighted energy is concentrated in a few ms, and
    /// echoes in open country add a few more: τ ≈ 3 ms gives ≈ −25 dB (grade D estimate). An explosion
    /// is longer (τ ≈ 30 ms, −15 dB). Air absorption ~0.5 dB/100 m.
    pub fn level_parts(&self, p: V2, t: Time) -> (f64, f64) {
        let mut e = 0.0;
        for s in &self.recent {
            let age = t - s.t;
            if !(0.0..=1.0).contains(&age) { continue }
            let dur = match s.kind { SoundKind::Shot | SoundKind::Crack => -25.0, SoundKind::Explosion => -15.0, SoundKind::Voice | SoundKind::Whistle => continue };
            let r = s.pos.dist(p).max(1.0);
            let l = s.db_1m - 20.0 * r.log10() - 0.005 * r + dur;
            e += 10f64.powf(l / 10.0);
        }
        (self.ambient_db, if e > 0.0 { 10.0 * e.log10() } else { -100.0 })
    }
    /// Total equivalent masking level at p, dB (power sum of ambient and impulsive parts).
    pub fn level_at(&self, p: V2, t: Time) -> f64 {
        let (a, i) = self.level_parts(p, t);
        10.0 * (10f64.powf(a / 10.0) + 10f64.powf(i / 10.0)).log10()
    }
    pub fn prune(&mut self, t: Time) { let m = self.memory_s; self.recent.retain(|s| t - s.t <= m); }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmokeKind {
    /// Hexachloroethane (HC) screening smoke: slow build-up, long burn.
    Hc,
    /// White phosphorus: instant dense cloud, short-lived, burns.
    Wp,
    /// German Nebelhandgranate 39 type.
    Nb39,
    /// Black-powder smoke of firearm discharges: a puff at the muzzle of every shot, merged
    /// with the puffs of the shots beside it (rb-core `ObscurantModel::discharge`).
    BlackPowder,
    /// Dust raised by a vehicle driving on dry ground (rb-sim kernel `weather`, docs/23).
    Dust,
}

/// A smoke cloud: a vertical cylinder of obscurant with a Gaussian density profile.
/// Line-of-sight transmittance through it is exp(-optical depth) (Beer–Lambert).
#[derive(Clone, Debug)]
pub struct SmokeCloud {
    pub kind: SmokeKind,
    pub source: Option<PersonId>,
    /// Centre on the ground, m.
    pub pos: V2,
    /// 1-sd horizontal radius of the density profile, m.
    pub sigma_m: f64,
    /// Height of the cloud top, m.
    pub height_m: f64,
    /// Optical depth along a horizontal line through the centre (dimensionless; ≥ 3 is opaque).
    pub centre_depth: f64,
    pub born: Time,
    /// Time the canister stops emitting.
    pub emit_until: Time,
}

impl SmokeCloud {
    /// True if the cloud's 3-sigma square misses the bounding box of a→b, so `depth_along` is 0.
    #[inline]
    pub fn misses_box(&self, a: V3, b: V3) -> bool {
        let m = 3.0 * self.sigma_m;
        self.pos.x + m < a.x.min(b.x) || self.pos.x - m > a.x.max(b.x) || self.pos.y + m < a.y.min(b.y) || self.pos.y - m > a.y.max(b.y)
    }

    /// Optical depth along the segment a→b (3D) through this cloud.
    pub fn depth_along(&self, a: V3, b: V3, ground: f64) -> f64 {
        let (a2, b2) = (a.xy(), b.xy());
        // Closest point of the segment to the cloud's centre: the same (d, t) as
        // `geom::point_segment(self.pos, a2, b2)`, computed once. A conservative early out on the
        // squared distance (no hypot) comes first; the exact test follows.
        let ab = b2 - a2;
        let l2 = ab.len2();
        let t = if l2 < 1e-12 { 0.0 } else { ((self.pos - a2).dot(ab) / l2).clamp(0.0, 1.0) };
        let m = 3.0 * self.sigma_m;
        let off = a2 + ab * t - self.pos;
        if off.len2() > m * m * (1.0 + 1e-9) { return 0.0 }
        if off.len() > 3.0 * self.sigma_m { return 0.0 }
        let z = a.z + (b.z - a.z) * t - ground;
        if z > self.height_m || z < -1.0 { return 0.0 }
        // The Gaussian integrated along the segment: its distance from the line (not from the
        // segment's end) and the share of its chord between the end points, which is less than
        // half when the cloud lies beyond an end (before, a cloud beyond the end counted as half
        // a cloud beside it: a tank driving at the viewer was dimmed by its own dust behind it,
        // docs/65 §65.18.4). Inside the segment it is the same.
        let seg = ab.len().max(1e-6);
        let tr = if l2 < 1e-12 { 0.0 } else { (self.pos - a2).dot(ab) / l2 };
        let d2 = if tr == t { let d = off.len(); d * d } else { (a2 + ab * tr - self.pos).len2() };
        let along_a = tr * seg; let along_b = (1.0 - tr) * seg;
        // erf saturates at the cap: its value there is a constant (same bits), no exp needed.
        let half = |x: f64| { let k = (x / (self.sigma_m * std::f64::consts::SQRT_2)).clamp(-4.0, 4.0); if k == 4.0 { 0.5 * erf4() } else if k == -4.0 { -0.5 * erf4() } else { 0.5 * erf(k) } };
        let frac = (half(along_a) + half(along_b)).max(0.0);
        self.centre_depth * crate::exp_fast(-d2 / (2.0 * self.sigma_m * self.sigma_m)) * frac
    }
}

/// `erf(4.0)`, computed once.
fn erf4() -> f64 {
    static V: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *V.get_or_init(|| erf(4.0))
}

/// Abramowitz–Stegun 7.1.26 approximation of erf (absolute error 1.5e-7; its exponential is
/// `exp_fast`, so it is a `FAST_NUMERICS` item).
pub fn erf(x: f64) -> f64 {
    let s = x.signum(); let x = x.abs();
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let y = 1.0 - (((((1.061405429 * t - 1.453152027) * t) + 1.421413741) * t - 0.284496736) * t + 0.254829592) * t * crate::exp_fast(-x * x);
    s * y
}

#[derive(Clone, Debug)]
pub struct SideInfo { pub name: String }

/// A thrown munition (a hand grenade; later a bomb or a fire pot) from release to its burst:
/// in the air from `released_at` to `lands_at`, then on the ground at `land` until `bursts_at`.
/// Truth: the kernel resolves the burst from it and the senses decide who sees it in the air,
/// sees it lying or hears it land (P3: nobody knows of it but through them).
#[derive(Clone, Debug)]
pub struct Thrown {
    pub thrower: PersonId,
    pub ty: crate::data::ThrowableTypeId,
    /// Where it leaves the hand and where it lands (the landing is settled at the throw).
    pub from: V2,
    pub land: V2,
    pub released_at: Time,
    pub lands_at: Time,
    pub bursts_at: Time,
    /// Number of the throw in the run (seeds perception draws about it, P7).
    pub serial: u64,
}

/// Area fire to a timetable (docs/06 §3.2, `Mode::Area`): rounds of `munition` landing along
/// the line `a`–`b` (a point if they coincide) from `start` to `end` at `rounds_per_min`, each
/// at a uniform point of the line displaced by normal errors along it and across it (range).
/// A standing or box barrage fired by guns off the map to a fire plan made before the action:
/// the guns' crews are not modelled (their acts are the timetable), and `by`, the officer whose
/// fire plan it is, answers for the rounds (his side's hits; P2: a fire plan arranged before
/// the action by a man on the field). Resolved by the kernel each tick.
#[derive(Clone, Debug)]
pub struct AreaFire {
    pub by: PersonId,
    pub munition: crate::data::Munition,
    pub a: V2,
    pub b: V2,
    pub start: Time,
    pub end: Time,
    pub rounds_per_min: f64,
    /// 1-sd errors of the point of fall along the line and across it, m.
    pub sd_along_m: f64,
    pub sd_across_m: f64,
}

/// Light on the field (senses, docs/06 §2.1): the ambient level as a fraction of daylight's
/// reach of the eye (1 by day; see rb-senses `light_at`) and the flares burning. Default:
/// daylight, no flares, where sight is exactly as before light existed.
#[derive(Clone, Debug)]
pub struct Light {
    pub ambient: f64,
    pub flares: Vec<Flare>,
    /// Dawn or dusk (docs/23): the ambient level changes from `from` to `to` between `from_s`
    /// and `to_s`, log-linearly (the eye's reach follows the logarithm of the light; civil
    /// twilight lasts ~30-40 min at mid-latitudes). The kernel sets `ambient` from it every
    /// tick (`LightChange::at`). None: the ambient level stays as set.
    pub change: Option<LightChange>,
    /// The sun of the scenario (place, date and time; docs/11 `sun`): its direction at any time
    /// (`crate::sun::Sun::at`), for glare in the senses. None: no sun is modelled, and nothing
    /// differs from a world without it.
    pub sun: Option<crate::sun::Sun>,
}
impl Default for Light { fn default() -> Self { Light { ambient: 1.0, flares: vec![], change: None, sun: None } } }

/// A change of the ambient light over time (dawn, dusk): see `Light::change`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightChange {
    pub from: f64,
    pub to: f64,
    pub from_s: Time,
    pub to_s: Time,
}
impl LightChange {
    /// Ambient level at `t`: `from` before `from_s`, `to` after `to_s`, log-linear between.
    pub fn at(&self, t: Time) -> f64 {
        if t <= self.from_s { return self.from }
        if t >= self.to_s || self.to_s <= self.from_s { return self.to }
        let u = (t - self.from_s) / (self.to_s - self.from_s);
        let (a, b) = (self.from.max(1e-4).ln(), self.to.max(1e-4).ln());
        (a + (b - a) * u).exp()
    }
}

/// State of the ground underfoot (`Weather::ground`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ground {
    /// As before weather existed: nothing changes.
    #[default]
    Normal,
    /// Dry and dusty: vehicles raise dust (rb-sim kernel `weather`).
    Dusty,
    /// Wet after rain: foot movement slower.
    Wet,
    /// Mud: foot movement much slower.
    Mud,
}

/// Weather on the field (docs/23): rain and the ground. Default: no rain, normal ground, where
/// nothing differs from a world without weather.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Weather {
    /// Rain rate, mm/h (0 none; ~1 light, ~4 moderate, 8 and more heavy).
    pub rain_mm_h: f64,
    pub ground: Ground,
    /// Visibility (Koschmieder, m: the range at which a black object against the horizon sky is
    /// just seen); 0: clear air (the calibrated case). Fog, mist, haze, dust, snow (scenario
    /// `[weather] visibility_m`; read by rb-senses `optics::Atmosphere`, docs/37).
    pub visibility_m: f64,
    /// What makes it: rb-senses `optics::Obscurant` code (0 haze, 1 fog, 2 dense fog, 3 rain,
    /// 4 snow, 5 dust, 6 smoke).
    pub obscurant: u8,
    /// Sky-to-ground ratio (V&J 2004 Table 8.1); 0: the senses' default.
    pub sgr: f64,
}

/// A flare (an illuminating star) burning above `at` from `from` to `until`: a man within
/// `radius_m` of the point below it is lit as by `level` (fraction of daylight).
#[derive(Clone, Copy, Debug)]
pub struct Flare {
    pub at: V2,
    pub from: Time,
    pub until: Time,
    pub radius_m: f64,
    pub level: f64,
    pub by: PersonId,
}

impl Light {
    /// Light level at `p` at time `t`: the ambient level, or a burning flare's if brighter.
    #[inline]
    pub fn at(&self, p: V2, t: Time) -> f64 {
        let mut l = self.ambient;
        for f in &self.flares { if t >= f.from && t < f.until && f.level > l && p.dist_le(f.at, f.radius_m) { l = f.level; } }
        l
    }
    /// Is any flare burning at `t`?
    pub fn flare_burning(&self, t: Time) -> bool { self.flares.iter().any(|f| t >= f.from && t < f.until) }
}

/// Scope of the shared position briefing at the start of a scenario.
/// This controls initial memories only. It grants no continuing access to positions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InitialPositions {
    #[default]
    Organization,
    Unit,
    None,
}

#[derive(Clone, Debug)]
pub struct World {
    pub t: Time,
    pub tick: u64,
    /// Tick length, s.
    pub dt: f64,
    pub seed: u64,
    pub terrain: Terrain,
    pub catalogue: Catalogue,
    pub sides: Vec<SideInfo>,
    pub persons: Vec<Person>,
    pub units: Vec<Unit>,
    pub noise: NoiseField,
    pub log: EventLog,
    pub next_msg: u64,
    pub initial_positions: InitialPositions,
    /// Wind at 2 m height, m/s, direction it blows toward.
    pub wind: V2,
    pub smoke: Vec<SmokeCloud>,
    /// Thrown munitions in the air or on the ground, not yet burst.
    pub thrown: Vec<Thrown>,
    /// Exercise with blank ammunition (training field, rb-sim `drills`): weapons fire (report,
    /// muzzle signature, rounds and grenades used) but nothing leaves the muzzle, so there are no
    /// hits, near misses or fragments. A rule of the resolution step, not of any controller.
    pub blank_fire: bool,
    /// Area fire to a timetable (barrages); empty in most scenarios.
    pub fires: Vec<AreaFire>,
    /// Light on the field (default: daylight).
    pub light: Light,
    /// Rain and ground (default: none, normal ground; docs/23).
    pub weather: Weather,
    /// Vehicles on the field (rb-core `platform`, docs/14); empty in most scenarios, and then
    /// nothing below differs from a world without them.
    pub platforms: Vec<crate::platform::Platform>,
    /// Per person (index = PersonId): the platform and slot he sits in. Empty when there are no
    /// platforms (a side table, so the person record and its digest are unchanged).
    pub aboard: Vec<Option<crate::platform::Aboard>>,
    /// Vehicles fitted with an infantry telephone on the hull (docs/15; the EE-8 box on the
    /// back of some Shermans from mid-1944). Empty in most scenarios.
    pub phones: Vec<crate::platform::PlatformId>,
    /// Per person (index = PersonId): his horse, if he has one (rb-core `mount`, docs/22).
    /// Empty when no one is mounted (a side table, as `aboard`).
    pub riders: Vec<Option<crate::mount::Rider>>,
    /// Field engineering (docs/20): wire kinds, mines and minefields, engineer kit, lanes.
    /// Empty in most scenarios, and then nothing in the kernel looks at it.
    pub eng: crate::engineering::Engineering,
    /// Units and vehicles not on the field until a cue, and orders given on one (rb-core
    /// `arrival`, docs/11 §2.7). Empty in most scenarios, and then nothing looks at it.
    pub arrivals: crate::arrival::Arrivals,
    /// Guided missiles in flight and flown (rb-core `guided`, docs/66). Empty in every scenario
    /// without them, and then nothing looks at it.
    pub missiles: crate::guided::Missiles,
}
impl World {
    pub fn person(&self, id: PersonId) -> &Person { &self.persons[id.0 as usize] }
    pub fn person_mut(&mut self, id: PersonId) -> &mut Person { &mut self.persons[id.0 as usize] }
    pub fn unit(&self, id: UnitId) -> &Unit { &self.units[id.0 as usize] }
    pub fn unit_mut(&mut self, id: UnitId) -> &mut Unit { &mut self.units[id.0 as usize] }
    pub fn ground_at(&self, p: V2) -> f64 { self.terrain.ground(p) }
    /// Height of a person's feet, m above datum: the ground, or the floor (fire step when
    /// standing) of the excavation he is in. A casualty lies on the floor.
    pub fn body_base(&self, p: &crate::person::Person) -> f64 {
        if let Some(a) = self.aboard_of(p.id) { return self.aboard_base(p, a) }
        let posture = if p.is_casualty() { crate::person::Posture::Prone } else { p.posture };
        let base = self.terrain.base_z(p.pos, posture);
        // In the saddle: lifted by his horse (docs/22).
        if let Some(r) = self.mounted(p.id) { if !p.is_casualty() { return base + crate::mount::rider_raise_m(&r.horse.ty) } }
        base
    }
    /// His horse record, if he has one (mounted or not).
    #[inline]
    pub fn rider(&self, id: PersonId) -> Option<&crate::mount::Rider> { self.riders.get(id.0 as usize).and_then(|r| r.as_ref()) }
    /// His horse record if he is in the saddle of a horse that is up.
    #[inline]
    pub fn mounted(&self, id: PersonId) -> Option<&crate::mount::Rider> { self.rider(id).filter(|r| r.mounted && !r.horse.down) }
    /// Vertical extent of a person's body, (base, top), m above datum: [base, base + posture
    /// height]. The same span is used by fire (effects) and sight (senses).
    pub fn body_span(&self, p: &crate::person::Person) -> (f64, f64) {
        let b = self.body_base(p);
        (b, b + p.posture.top_m())
    }
    /// The part of a person's body above the crest of the parapet of the excavation he is in,
    /// (low, high), m above datum; when he is not in one, his span above the fold of ground in
    /// front of him (micro-relief, seen and fired at along a grazing line). Empty (low >= high)
    /// when he is crouched below cover.
    pub fn exposed_span(&self, p: &crate::person::Person) -> (f64, f64) {
        let (b, t) = self.body_span(p);
        if let Some(a) = self.aboard_of(p.id) {
            // In a vehicle: nothing shows buttoned up (or down in it); head and shoulders with
            // his hatch open (docs/14 §2).
            return if self.head_out(p, a) { ((t - crate::platform::HEAD_OUT_M).max(b), t) } else { (t, t) }
        }
        match self.terrain.excavation_at(p.pos) {
            Some(e) => ((self.terrain.ground(p.pos) + e.parapet_height_m).max(b), t),
            // Outside a dug position the ground's micro-relief hides and shields the lowest part
            // of the body (`Terrain::relief_mask_m`): most of a man lying in a field.
            None => ((b + self.terrain.relief_mask_m(p.pos)).min(t), t),
        }
    }
    /// Fraction of a person's height that shows above the cover of his own excavation, 0..1
    /// (1 outside one).
    pub fn exposed_fraction(&self, p: &crate::person::Person) -> f64 {
        let (b, t) = self.body_span(p);
        let (lo, hi) = self.exposed_span(p);
        ((hi - lo) / (t - b).max(1e-6)).clamp(0.0, 1.0)
    }
    /// Acting leader: first member in succession order who can act and has not routed.
    /// (A routed leader running from the threat no longer leads: command passes down the
    /// succession, as the comment always said; the check was missing.)
    pub fn unit_leader(&self, u: UnitId) -> Option<PersonId> {
        self.unit(u).members.iter().copied().find(|&m| { let p = self.person(m); p.can_act() && !p.is_casualty() && !p.nerve.state.routed() })
    }
    /// The platform and slot a person sits in, if any.
    #[inline]
    pub fn aboard_of(&self, id: PersonId) -> Option<crate::platform::Aboard> { self.aboard.get(id.0 as usize).copied().flatten() }
    pub fn platform(&self, id: crate::platform::PlatformId) -> &crate::platform::Platform { &self.platforms[id.0 as usize] }
    pub fn platform_mut(&mut self, id: crate::platform::PlatformId) -> &mut crate::platform::Platform { &mut self.platforms[id.0 as usize] }
    pub fn platform_type(&self, id: crate::platform::PlatformId) -> &crate::platform::PlatformType { self.catalogue.platform(self.platforms[id.0 as usize].ty) }
    /// Is a man aboard with his head out of his hatch (able, hatch open)?
    pub fn head_out(&self, p: &crate::person::Person, a: crate::platform::Aboard) -> bool {
        let pl = self.platform(a.platform);
        let ty = self.catalogue.platform(pl.ty);
        ty.slots[a.slot as usize].hatch && pl.hatch_open[a.slot as usize] && p.can_act() && !p.is_casualty()
    }
    /// His eye, m above datum, in his seat (buttoned: at his port; head out: above his hatch).
    pub fn aboard_eye_z(&self, p: &crate::person::Person, a: crate::platform::Aboard) -> f64 {
        let pl = self.platform(a.platform);
        let ty = self.catalogue.platform(pl.ty);
        let s = &ty.slots[a.slot as usize];
        let g = self.terrain.ground(pl.pos);
        if self.head_out(p, a) { g + s.eye_open_z } else { g + pl.to_world(ty, s.part, s.eye).z }
    }
    /// Base of a man aboard: his eye less his posture's eye height (so eye and silhouette sit
    /// where his seat puts them); a casualty lies on the hull floor.
    fn aboard_base(&self, p: &crate::person::Person, a: crate::platform::Aboard) -> f64 {
        if p.is_casualty() { let pl = self.platform(a.platform); return self.terrain.ground(pl.pos) + self.catalogue.platform(pl.ty).hull.clearance_m }
        self.aboard_eye_z(p, a) - p.posture.eye_height_m()
    }
    pub fn rng(&self, tags: &[u64]) -> crate::Rng { crate::Rng::stream(self.seed, tags) }
    pub fn side_of(&self, id: PersonId) -> Side { self.person(id).side }
    /// Transmittance of smoke along a sight line a→b, 0..1 (multiply with terrain transmittance).
    pub fn smoke_transmittance(&self, a: V3, b: V3) -> f64 {
        if self.smoke.is_empty() { return 1.0 }
        // Clouds whose 3-sigma box misses the segment's box add exactly 0: skip them before
        // looking up the ground under them.
        let depth: f64 = self.smoke.iter().map(|c| if c.misses_box(a, b) { 0.0 } else { c.depth_along(a, b, self.terrain.ground(c.pos)) }).sum();
        (-depth).exp()
    }
}
