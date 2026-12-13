//! Seeing through the air, by channel (docs/37 §8; the sheet docs/42 §1).
//!
//! One path for every observer and every obscurant. A target of inherent contrast C0 (visible
//! and near-infrared: a luminance contrast; thermal: a temperature difference, K) seen at range
//! R through an atmosphere of extinction sigma (per channel) reaches the sensor with
//!
//! - visible, near-IR: C(R) = C0 / [1 + SGR (e^(sigma R) - 1)] (Vollmerhausen and Jacobs 2004
//!   eq. 8.41; SGR = 1 is Koschmieder; SGR the sky-to-ground ratio);
//! - thermal: dT(R) = dT0 e^(-sigma R) (Howe 1993 §2.5.2);
//!
//! and the sensor resolves at most f*(C) = f0 ln(C / C_thr0) cycles per mrad (an exponential
//! minimum-resolvable-contrast or -temperature curve, capped at the sensor's own limit). The
//! cycles across the target's critical dimension H are N = f* H / R (Johnson 1958). The existing
//! search law (`size_response`: LAMBDA0, SIZE50_MRAD, SIZE_EXP) is Johnson's curve in apparent
//! size with the unaided eye in clear daylight; a change of f* is therefore a change of the
//! *effective range* at which that law is read: R_eff = R x f*_eye,clear / f*(C(R)) (the
//! `range_gain` below). A target whose apparent contrast is at or below the sensor's threshold
//! has f* = 0: it is not found however long the search (the hard edge that the old 1/(1+(r/r0)²)
//! tail lacked, docs/35 §4.3).
//!
//! The extinction is the excess over the clear air the search law was calibrated in (every
//! calibrated battle is a clear day), so with no obscurant the gain is exactly the sensor's
//! magnification and every existing run is unchanged.
//!
//! Sensors are rows of `SENSORS` (by name; a vehicle port names its sight, docs/37 §8.4).
use crate::params as k;

/// The band a sensor works in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    /// 0.4-0.7 um: the eye, binoculars, telescopic sights, periscopes.
    Visible,
    /// 0.8-1 um: image intensifiers and active-infrared sights.
    NearIr,
    /// 8-12 um: thermal imagers.
    Thermal,
}

/// A sensor: the eye or a device. `f0` and `thr0` describe its threshold curve at its input
/// (object space): C_thr(f) = thr0 e^(f / f0) (a contrast for Visible and NearIr, K for Thermal),
/// so f*(C) = f0 ln(C / thr0); `f_cap` its resolution limit (cycles/mrad at full contrast).
/// `light_gain`: what it does to the scene's light (1 the eye; an intensifier multiplies the
/// illuminance; 0 = it does not need light: thermal); `lamp_m`: an active-IR searchlight's reach
/// (0 none); `lamp_seen_m`: the range at which the lamp in use is seen by an enemy viewer.
#[derive(Clone, Copy, Debug)]
pub struct Sensor {
    pub name: &'static str,
    pub channel: Channel,
    pub mag: f64,
    pub f0: f64,
    pub thr0: f64,
    pub f_cap: f64,
    pub light_gain: f64,
    pub lamp_m: f64,
    pub lamp_seen_m: f64,
    pub grade: &'static str,
    pub source: &'static str,
}

/// The unaided eye's curve (photopic, field conditions): threshold at low frequency the model's
/// field threshold SMOKE_CONTRAST_INF (0.01: Blackwell 1946 x a field factor), limit 30 cycles
/// per degree (20/20 acuity, a 1-arcmin gap: 1.72 cycles/mrad) at full contrast, so
/// f0 = 1.72 / ln(1 / 0.01) = 0.373 cycles/mrad.
pub const EYE_F_CAP: f64 = 1.72;
pub fn eye_f0() -> f64 { EYE_F_CAP / (1.0 / k::SMOKE_CONTRAST_INF.v()).ln() }

/// A magnified optical sight (binoculars, telescope, periscope): the eye's curve times its
/// magnification (eye-limited optics), the eye's light.
pub const fn optical(name: &'static str, mag: f64, source: &'static str) -> Sensor {
    Sensor { name, channel: Channel::Visible, mag, f0: 0.0, thr0: 0.0, f_cap: 0.0, light_gain: 1.0, lamp_m: 0.0, lamp_seen_m: 0.0, grade: "B", source }
}

/// Inherent contrast of a man or a vehicle in the visible against its background (0.3-0.5; the
/// Soviet night sights are rated for "target contrast against background not less than 0.4",
/// docs/42 §1.2, C; the model's man: SMOKE_MAN_CONTRAST 0.4).
pub fn c0_visible() -> f64 { k::SMOKE_MAN_CONTRAST.v() }
/// Apparent temperature difference of targets, K (docs/42 §1.2): an M60's front at rest
/// 1.25 K (Howe 1993 §2.5, the NVL calibration target; B); a running engine and exhaust well
/// above it (the NTEC report, qualitative; Lute 1991 "Virtually all of them showed hot"):
/// 10 K (D); a man against sand or grass 5 K (D: skin and clothing 5-10 K over ground by night,
/// less by day).
pub const DT0_VEHICLE_COLD_K: f64 = 1.25;
pub const DT0_VEHICLE_RUNNING_K: f64 = 10.0;
pub const DT0_MAN_K: f64 = 5.0;

/// First-generation common-module FLIR, narrow field (the M1A1 TIS and the M3A2 ISU are of
/// that family; docs/42 §1.2, D for the family). Its curve dT_thr(f) = thr0 e^(f/f0) is fitted
/// through Howe's two calibration points (B): an M60 front (critical dimension 3.4 m, dT0
/// 1.25 K) recognised (N50 = 4) at 3.8 km in a good atmosphere (0.16 /km) and 3.1 km in a poor
/// one (0.51 /km): f* = 4.47 cycles/mrad at 0.68 K, 3.65 at 0.26 K, so f0 = 0.84 cycles/mrad,
/// thr0 = 0.0033 K; capped at 6 cycles/mrad (IFOV ~0.08 mrad behind x10, D).
pub const FLIR1_F0: f64 = 0.84;
pub const FLIR1_THR0_K: f64 = 0.0033;

/// The sensor table. Every row: channel, magnification, curve, light, lamp, grade and source.
pub static SENSORS: &[Sensor] = &[
    Sensor { name: "eye", channel: Channel::Visible, mag: 1.0, f0: 0.0, thr0: 0.0, f_cap: 0.0, light_gain: 1.0, lamp_m: 0.0, lamp_seen_m: 0.0, grade: "C",
        source: "the unaided eye: Koschmieder threshold family (WMO CIMO Guide ch. 9: 0.02, 'from 0.0077 to 0.06'), the model's field threshold 0.01, 20/20 acuity 30 c/deg" },
    optical("binocular-6x", 6.0, "6x30 / 7x50 field glasses (US M3 6x30; German 6x30 Dienstglas): magnification A"),
    optical("periscope-1x", 1.0, "unit-power vision block or periscope: A"),
    optical("sight-3x", 3.0, "M1A1 GPS wide field 3x (ARI TR 778, DTIC ADA192246, snippet: B-)"),
    optical("sight-5x", 5.0, "TKN-3 commander's day channel 5x (Army-Guide: C)"),
    optical("sight-7x", 7.0, "TSh2B-32P high power 7x (CIA T-54 handbook, snippet: C)"),
    optical("sight-8x", 8.0, "T-72 TPD-K1 8x (FAS T-72: C)"),
    optical("sight-10x", 10.0, "M1A1 GPS narrow field 10x (ARI TR 778: B-)"),
    optical("sight-12x", 12.0, "M3A2 ISU day 12x (army-technology: C)"),
    // Thermal imagers: the FLIR1 curve at its narrow field; the wide field divides f0 by 3.
    Sensor { name: "tis-flir1-10x", channel: Channel::Thermal, mag: 10.0, f0: FLIR1_F0, thr0: FLIR1_THR0_K, f_cap: 6.0, light_gain: 0.0, lamp_m: 0.0, lamp_seen_m: 0.0, grade: "B/D",
        source: "first-generation common-module FLIR, Howe 1993 §2.5 calibration (3.8 km good / 3.1 km poor recognition of an M60 front, B); M1A1 TIS 10x narrow (C); the curve's exponential form D" },
    Sensor { name: "isu-flir1-12x", channel: Channel::Thermal, mag: 12.0, f0: FLIR1_F0, thr0: FLIR1_THR0_K, f_cap: 6.0, light_gain: 0.0, lamp_m: 0.0, lamp_seen_m: 0.0, grade: "B/D",
        source: "M2/M3A2 ISU thermal 4x/12x (army-technology, C); the FLIR1 curve as the TIS (same family, D)" },
    // Active infrared: the lamp lights what is within its reach (out and back: tau^2); beyond
    // it the sight sees only other lamps. Gunner's TPN-1 family with the L-2G: >= 800 m
    // active (FM 100-2-3 1991, A for the 800 m of the IR sight; Army-Guide, C); 5.5x.
    Sensor { name: "ir-tpn1-l2", channel: Channel::NearIr, mag: 5.5, f0: 0.0, thr0: 0.0, f_cap: 0.0, light_gain: 0.0, lamp_m: 800.0, lamp_seen_m: 2000.0, grade: "A/C",
        source: "TPN-1-22-11 / TPN1-41-11 with the L-2G: 800 m (FM 100-2-3, 1991: 'visibility decreases to 800 meters when the night sight is used'); 5.5x; lamp seen by an IR viewer ~2 km (D: 2.5 x its reach)" },
    Sensor { name: "ir-tkn1-ou3", channel: Channel::NearIr, mag: 5.0, f0: 0.0, thr0: 0.0, f_cap: 0.0, light_gain: 0.0, lamp_m: 350.0, lamp_seen_m: 1000.0, grade: "C",
        source: "commander's TKN-1 with the OU-3K: 300-400 m (Army-Guide; T-62 manual TKN-3 400 m: C); the AN/VSS-1's pink glow seen 800-1,000 m (TM 11-5855-250-12&P, A) as the scale of a lamp seen" },
    Sensor { name: "ir-1pn22-ou3", channel: Channel::NearIr, mag: 6.7, f0: 0.0, thr0: 0.0, f_cap: 0.0, light_gain: 0.0, lamp_m: 400.0, lamp_seen_m: 1000.0, grade: "C",
        source: "BMP-1 1PN22M1 night channel 6.7x, OU-3GA2 ~400 m (Wikipedia BMP-1: C)" },
    // Image intensifiers (passive near-IR): the scene's light times their gain, the eye's
    // curve at their magnification. Gain: AN/PVS-4 sees a man at 400-600 m in starlight and
    // moonlight (TC 23-11; B-C); with the model's light law a gain of 1,000 on the illuminance
    // puts starlight (1e-3 lux) at 1 lux, a man at ~400 m with 4x (D).
    Sensor { name: "ii-gen2-4x", channel: Channel::NearIr, mag: 4.0, f0: 0.0, thr0: 0.0, f_cap: 0.0, light_gain: 1000.0, lamp_m: 0.0, lamp_seen_m: 0.0, grade: "B-C/D",
        source: "AN/PVS-4 starlight scope 3.6x: a man at 400-600 m in starlight and moonlight (TC 23-11; Army IS3004B); the gain D" },
    Sensor { name: "ii-tpn1m-passive", channel: Channel::NearIr, mag: 5.2, f0: 0.0, thr0: 0.0, f_cap: 0.0, light_gain: 300.0, lamp_m: 0.0, lamp_seen_m: 0.0, grade: "C/D",
        source: "TPN-1M-49-23 passive: a tank at >= 1,300 m at 5e-3 to 5 lux (Army-Guide, C, the modernised sight); gain D" },
];

/// A sensor by name (`eye` when unknown names are not an error for the caller).
pub fn sensor(name: &str) -> Option<&'static Sensor> { SENSORS.iter().find(|s| s.name == name) }
pub fn eye() -> &'static Sensor { &SENSORS[0] }

impl Sensor {
    /// The curve at its input: (f0, thr0, cap). Optical and intensified rows use the eye's curve
    /// times their magnification.
    pub fn curve(&self) -> (f64, f64, f64) {
        match self.channel {
            Channel::Thermal => (self.f0, self.thr0, self.f_cap),
            _ if self.f0 > 0.0 => (self.f0, self.thr0, self.f_cap),
            _ => (eye_f0() * self.mag, k::SMOKE_CONTRAST_INF.v(), EYE_F_CAP * self.mag),
        }
    }
    /// Cycles per mrad it resolves at apparent contrast `c` (K for thermal): f0 ln(c / thr0),
    /// at most its cap, 0 at or under threshold.
    pub fn f_star(&self, c: f64) -> f64 {
        let (f0, thr0, cap) = self.curve();
        if c <= thr0 { 0.0 } else { (f0 * (c / thr0).ln()).min(cap) }
    }
}

/// What an obscurant is made of: the ratio of its extinction in the near-IR and in 8-12 um to its
/// visible extinction (docs/42 §1.1, the engineer's table).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obscurant {
    /// Haze (5 km class): near-IR ~0.7 (D), thermal 0.65 (0.51 / 0.78: B).
    Haze,
    /// Mist, thin or radiation fog: near-IR 1 (D), thermal 0.3 (ARL-MR-35: 2.7 / 8.7, B).
    Fog,
    /// Advection (large-drop) fog: neutral (ARL-MR-35: 33 / 30, B).
    DenseFog,
    /// Rain: neutral (Winchester and Gimmestad 1982: "all identical", B).
    Rain,
    /// Snow: near-IR 1, thermal 1.4 (3.5 / 2.5 at 1 mm/h, Bisyarin as cited: B/C).
    Snow,
    /// Dust or sand raised by wind (blowing dust, sandstorm): near-IR 1; thermal 0.5 (laboratory
    /// heavy dust neutral, ARL-MR-35 B; dry-soil dust "less effect on IR sensors than on
    /// visual", FM 3-50, A qualitative; docs/42 §1.1 caution: 0.4-0.7, D).
    Dust,
    /// Smoke haze of fog oil or HC: thermal 0.05 (ratio 0.01-0.1, D); near-IR 1.
    Smoke,
}

impl Obscurant {
    pub fn ratio(self, c: Channel) -> f64 {
        use Obscurant::*;
        match (self, c) {
            (_, Channel::Visible) => 1.0,
            (Haze, Channel::NearIr) => 0.7,
            (Haze, Channel::Thermal) => 0.65,
            (Fog, Channel::NearIr) => 1.0,
            (Fog, Channel::Thermal) => 0.3,
            (DenseFog | Rain, _) => 1.0,
            (Snow, Channel::NearIr) => 1.0,
            (Snow, Channel::Thermal) => 1.4,
            (Dust, Channel::NearIr) => 1.0,
            (Dust, Channel::Thermal) => k::DUST_THERMAL_RATIO.v(),
            (Smoke, Channel::NearIr) => 1.0,
            (Smoke, Channel::Thermal) => 0.05,
        }
    }
    pub fn from_code(c: f64) -> Obscurant {
        match c.round() as i64 { 1 => Obscurant::Fog, 2 => Obscurant::DenseFog, 3 => Obscurant::Rain, 4 => Obscurant::Snow, 5 => Obscurant::Dust, 6 => Obscurant::Smoke, _ => Obscurant::Haze }
    }
}

/// Koschmieder: the visible extinction for a visibility of `v_m` (a black object on the horizon
/// at 2 % contrast), per m: 3.912 / V (WMO CIMO Guide ch. 9; A).
pub fn sigma_of_visibility(v_m: f64) -> f64 { (1.0f64 / 0.02).ln() / v_m }
/// The meteorological optical range (5 %) for an extinction: 2.996 / sigma (WMO; A).
pub fn mor_of_sigma(s: f64) -> f64 { (1.0f64 / 0.05).ln() / s }
/// Clear air, 23 km (docs/42 §1.1, A): the visible extinction the search law was calibrated in.
pub const SIGMA_CLEAR_PER_M: f64 = 0.17e-3;

/// The air between observer and target this step: the excess visible extinction over clear
/// air (per m), what makes it, and the sky-to-ground ratio.
#[derive(Clone, Copy, Debug)]
pub struct Atmosphere {
    pub sigma_vis: f64,
    pub kind: Obscurant,
    pub sgr: f64,
}

impl Atmosphere {
    /// Clear air: nothing beyond what the search law was calibrated in.
    pub const CLEAR: Atmosphere = Atmosphere { sigma_vis: 0.0, kind: Obscurant::Haze, sgr: 1.0 };
    /// From a visibility (Koschmieder, m), what makes it and the sky-to-ground ratio.
    pub fn of_visibility(v_m: f64, kind: Obscurant, sgr: f64) -> Atmosphere {
        if v_m <= 0.0 { return Atmosphere::CLEAR }
        // Less than 1 % of clear air in excess is clear air (23 km by Koschmieder is 0.1701 /km).
        let ex = sigma_of_visibility(v_m) - SIGMA_CLEAR_PER_M;
        Atmosphere { sigma_vis: if ex <= 0.01 * SIGMA_CLEAR_PER_M { 0.0 } else { ex }, kind, sgr }
    }
    /// This run's atmosphere. Interim: the pack's `WEATHER_VIS_M`, `WEATHER_OBSCURANT`,
    /// `WEATHER_SGR` until the scenario's `[weather] visibility_m / obscurant / sgr` is read
    /// (docs/37 §8.5: the reader lines are written for R1).
    pub fn current() -> Atmosphere {
        let v = k::WEATHER_VIS_M.v();
        if v <= 0.0 { Atmosphere::CLEAR } else { Atmosphere::of_visibility(v, Obscurant::from_code(k::WEATHER_OBSCURANT.v()), k::WEATHER_SGR.v()) }
    }
    /// The world's atmosphere: the scenario's `[weather] visibility_m / obscurant / sgr`
    /// (rb-core `Weather`; sgr 0 = WEATHER_SGR), else the pack's interim keys (`current`).
    /// No visibility anywhere: clear air, the calibrated case.
    pub fn of_world(w: &rb_core::world::World) -> Atmosphere {
        let x = &w.weather;
        if x.visibility_m <= 0.0 { return Atmosphere::current() }
        Atmosphere::of_visibility(x.visibility_m, Obscurant::from_code(x.obscurant as f64), if x.sgr > 0.0 { x.sgr } else { k::WEATHER_SGR.v() })
    }
    pub fn active(&self) -> bool { self.sigma_vis > 0.0 }
    /// Excess extinction in channel `c`, per m.
    pub fn sigma(&self, c: Channel) -> f64 { self.sigma_vis * self.kind.ratio(c) }
    /// Apparent over inherent contrast at range `r` (m) in channel `c` (visible and near-IR:
    /// the sky-to-ground form; thermal: plain transmission); `two_way`: an active-IR lamp's
    /// light goes out and back.
    pub fn contrast_fraction(&self, c: Channel, r: f64, two_way: bool) -> f64 {
        let s = self.sigma(c) * r * if two_way { 2.0 } else { 1.0 };
        if s <= 0.0 { return 1.0 }
        match c {
            Channel::Thermal => (-s).exp(),
            _ => 1.0 / (1.0 + self.sgr * (s.exp() - 1.0)),
        }
    }
}

/// How a sensor sees a target through the air: the factor on the *range* at which the search
/// law (made for the unaided eye in clear daylight) is read, and the light the law then uses.
/// `gain` is the sensor's resolving power against the eye's in clear air (the magnification for
/// an optical sight in clear air); R_eff = R / gain. None: below its threshold, not found at
/// all. `light`: the scene's light at the target (the model's 0..1 reach of the eye); `r` m;
/// `dt0`: the target's temperature difference, K (thermal only).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View { pub gain: f64, pub light: f64 }

pub fn view(s: &Sensor, atm: &Atmosphere, light: f64, r: f64, dt0: f64) -> Option<View> { view_in(s, atm, light, r, dt0, 1.0) }

/// `view` through smoke as well: `smoke_t` the smoke's visible transmittance on the line (1
/// none). In the visible and near-IR a smoke screen takes contrast as Koschmieder with SGR 1
/// (C x T: the person rule SMOKE_MAN_CONTRAST already used), and under SMOKE_OPAQUE nothing is
/// seen; a thermal imager sees through it at the smoke row's ratio (fog oil, HC: T^0.05).
pub fn view_in(s: &Sensor, atm: &Atmosphere, light: f64, r: f64, dt0: f64, smoke_t: f64) -> Option<View> {
    let smoke_t = smoke_t.clamp(0.0, 1.0);
    if smoke_t < 1.0 && s.channel != Channel::Thermal && smoke_t < k::SMOKE_OPAQUE.v() { return None }
    // The light the search law uses: the scene's for the eye and optics; amplified by an
    // intensifier; none needed by a thermal imager; a lamp's own within its reach.
    let lit = match s.channel {
        Channel::Thermal => 1.0,
        Channel::NearIr if s.lamp_m > 0.0 => { if r > s.lamp_m { return None } 1.0 }
        _ if s.light_gain != 1.0 && light < 1.0 => crate::canopy::light_of(crate::canopy::lux_of(light) * s.light_gain).max(light),
        _ => light,
    };
    let two_way = s.lamp_m > 0.0;
    if !atm.active() && smoke_t >= 1.0 && s.channel != Channel::Thermal {
        // Clear air, eye-curve sensors: exactly the magnification (the calibrated law).
        return Some(View { gain: s.mag, light: lit });
    }
    let eye_ref = eye().f_star(c0_visible());
    let f = match s.channel {
        Channel::Thermal => s.f_star(dt0 * atm.contrast_fraction(Channel::Thermal, r, false) * smoke_t.powf(Obscurant::Smoke.ratio(Channel::Thermal))),
        c => s.f_star(c0_visible() * atm.contrast_fraction(c, r, two_way) * smoke_t),
    };
    if f <= 0.0 { return None }
    Some(View { gain: f / eye_ref, light: lit })
}

/// The critical dimension (Johnson: the root of the area shown) of a standing man, m: 1.75 m
/// by 0.5 m (D). The person law's night edge (`lit_ranges`: a man is not seen beyond
/// MAX_VISUAL_RANGE x light) is for him.
pub fn man_crit_m() -> f64 { (1.75f64 * 0.5).sqrt() }

/// The range beyond which nothing of critical dimension `crit_m` is seen by the light the law
/// reads (`light` < 1; at or above 1 there is no edge): the person law's edge, MAX_VISUAL_RANGE x
/// light, scaled by the target's critical dimension over a man's (Johnson 1958: the range of a
/// given task scales with the critical dimension; B for the law). A tank (~3 m) on a dark night
/// (0.04): ~150 m, under a full moon (0.125) ~500 m; docs/42 §1.3 proposes 2-3 times a man (D).
/// Magnification does not move it, as for men (the person law's edge reads no port).
pub fn night_edge_m(light: f64, crit_m: f64) -> f64 {
    if light >= 1.0 { return f64::INFINITY }
    k::MAX_VISUAL_RANGE.v() * light.max(1e-3) * crit_m / man_crit_m()
}

/// For the vehicle detection law (rb-sim `platform_senses`, docs/37 §8.4): the factor that
/// replaces `mag * light.sqrt()` in its r0 (DETECT_R0_M x this). Exactly `mag * light.sqrt()` for
/// an optical sight in clear air without smoke in daylight, and by night within the night edge
/// (`night_edge_m` for a target of critical dimension `crit_m`); None when the sensor cannot find
/// it at all.
pub fn vehicle_scale(s: &Sensor, atm: &Atmosphere, light: f64, r: f64, dt0: f64, smoke_t: f64, crit_m: f64) -> Option<f64> {
    if smoke_t >= 1.0 && !atm.active() && s.channel == Channel::Visible && s.light_gain == 1.0 {
        if r > night_edge_m(light, crit_m) { return None }
        return Some(s.mag * light.sqrt())
    }
    let v = view_in(s, atm, light, r, dt0, smoke_t)?;
    if r > night_edge_m(v.light, crit_m) { return None }
    Some(v.gain * v.light.sqrt())
}

/// The best of a crewman's sights that hold `bearing` (rb-core `platform::view_sights`:
/// bearing, half width, magnification, sight name; "" = an optical sight of that
/// magnification), as a `View` on a target at `r` of light `light` and thermal contrast `dt0`:
/// the one with the largest `gain * sqrt(light)` (the factor of the vehicle law). None: no sight
/// holds the bearing, or none finds the target. In clear air with plain optical sights this is
/// the best magnification and the light unchanged (the old `port_mag`).
pub fn best_sight(ports: &[(f64, f64, f64, &'static str)], bearing: f64, atm: &Atmosphere, light: f64, r: f64, dt0: f64, smoke_t: f64) -> Option<View> {
    let mut best: Option<(f64, View)> = None;
    for &(b, h, m, name) in ports {
        if rb_core::geom::angle_diff(bearing, b).abs() > h { continue }
        let o = optical("port", m, "");
        let s = if name.is_empty() { &o } else { sensor(name).unwrap_or(&o) };
        let Some(v) = view_in(s, atm, light, r, dt0, smoke_t) else { continue };
        // (light floored so that, all lights equal, the order is the gain's: the old max)
        let score = v.gain * v.light.max(1e-9).sqrt();
        if best.map_or(true, |(x, _)| score > x) { best = Some((score, v)) }
    }
    best.map(|x| x.1)
}

/// The range (m) to which a sensor finds anything of critical dimension `h_m` with at least
/// `n` cycles across it, in atmosphere `atm` (bisection; for the docs and tests).
pub fn range_for_cycles(s: &Sensor, atm: &Atmosphere, h_m: f64, n: f64, dt0: f64) -> f64 {
    let ok = |r: f64| {
        let c = match s.channel { Channel::Thermal => dt0 * atm.contrast_fraction(Channel::Thermal, r, false), ch => c0_visible() * atm.contrast_fraction(ch, r, s.lamp_m > 0.0) };
        s.f_star(c) * h_m / r * 1000.0 >= n
    };
    let (mut a, mut b) = (1.0f64, 50_000.0f64);
    if !ok(a) { return 0.0 }
    if ok(b) { return b }
    for _ in 0..80 { let c = 0.5 * (a + b); if ok(c) { a = c } else { b = c } }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn koschmieder_and_mor_are_the_wmo_forms() {
        assert!((sigma_of_visibility(1000.0) * 1000.0 - 3.912).abs() < 1e-3);
        assert!((mor_of_sigma(1e-3) - 2995.7).abs() < 1.0);
    }

    #[test]
    fn table_ratios_are_the_sheet() {
        // docs/42 §1.1: rain neutral, advection fog neutral, radiation fog thermal 2.7 / 8.7,
        // haze 0.51 / 0.78, smoke 0.01-0.1, dust 0.4-0.7.
        assert_eq!(Obscurant::Rain.ratio(Channel::Thermal), 1.0);
        assert_eq!(Obscurant::DenseFog.ratio(Channel::Thermal), 1.0);
        assert!((Obscurant::Fog.ratio(Channel::Thermal) - 2.7 / 8.7).abs() < 0.02);
        assert!((Obscurant::Haze.ratio(Channel::Thermal) - 0.51 / 0.78).abs() < 0.01);
        assert!((0.01..=0.1).contains(&Obscurant::Smoke.ratio(Channel::Thermal)));
        assert!((0.4..=0.7).contains(&Obscurant::Dust.ratio(Channel::Thermal)));
    }

    #[test]
    fn clear_air_is_the_calibrated_law() {
        for s in SENSORS.iter().filter(|s| s.channel == Channel::Visible) {
            assert_eq!(view(s, &Atmosphere::CLEAR, 1.0, 900.0, 0.0), Some(View { gain: s.mag, light: 1.0 }));
            assert_eq!(view(s, &Atmosphere::CLEAR, 0.3, 300.0, 0.0), Some(View { gain: s.mag, light: 0.3 }));
        }
        // A visibility of 23 km is clear air: no excess.
        assert!(!Atmosphere::of_visibility(23_000.0, Obscurant::Haze, 1.4).active());
    }

    #[test]
    fn flir1_meets_howes_calibration() {
        // Howe 1993 §2.5: an M60's front (3.4 m, 1.25 K) recognised (N50 = 4) at ~3.8 km in
        // 0.16 /km and ~3.1 km in 0.51 /km. The excess over clear air (0.17 /km) is what the
        // atmosphere carries; here the whole extinction is given directly.
        let tis = sensor("tis-flir1-10x").unwrap();
        let good = Atmosphere { sigma_vis: 0.16e-3, kind: Obscurant::Rain, sgr: 1.0 };
        let poor = Atmosphere { sigma_vis: 0.51e-3, kind: Obscurant::Rain, sgr: 1.0 };
        let rg = range_for_cycles(tis, &good, 3.4, 4.0, DT0_VEHICLE_COLD_K);
        let rp = range_for_cycles(tis, &poor, 3.4, 4.0, DT0_VEHICLE_COLD_K);
        assert!((3600.0..4000.0).contains(&rg), "{rg}");
        assert!((2900.0..3300.0).contains(&rp), "{rp}");
        // Detection (N50 = 1) still at 6 km in the good atmosphere (Howe).
        assert!(range_for_cycles(tis, &good, 3.4, 1.0, DT0_VEHICLE_COLD_K) > 6000.0);
    }

    #[test]
    fn the_1991_storm_by_channel() {
        // IDA P-2770 p. 10: the eye 400-600 m, thermal 1,500 m and more. A dust storm of
        // Koschmieder visibility 500 m over desert (SGR 1.4, V&J Table 8.1): a tank (critical
        // dimension ~2.5 m, C0 0.4) found (N >= 1) by a 10x day sight only to ~0.4-0.6 km; by the
        // FLIR1 at 10x on a running engine to well over 1 km.
        let atm = Atmosphere::of_visibility(500.0, Obscurant::Dust, 1.4);
        let day = range_for_cycles(sensor("sight-10x").unwrap(), &atm, 2.5, 1.0, 0.0);
        let eye = range_for_cycles(eye(), &atm, 2.5, 1.0, 0.0);
        let th = range_for_cycles(sensor("tis-flir1-10x").unwrap(), &atm, 2.5, 1.0, DT0_VEHICLE_RUNNING_K);
        assert!((350.0..650.0).contains(&day), "{day}");
        assert!(eye < day && eye > 200.0, "{eye}");
        assert!(th > 1100.0 && th < 2500.0, "{th}");
        // Clear weather: the thermal advantage shrinks to the sights' resolution.
        assert!(view(sensor("sight-10x").unwrap(), &Atmosphere::CLEAR, 1.0, 2000.0, 0.0).is_some());
    }

    #[test]
    fn active_ir_ends_at_its_lamp() {
        let ir = sensor("ir-tpn1-l2").unwrap();
        assert!(view(ir, &Atmosphere::CLEAR, 0.0, 700.0, 0.0).is_some());
        assert!(view(ir, &Atmosphere::CLEAR, 0.0, 900.0, 0.0).is_none());
        assert_eq!(ir.lamp_m, 800.0);
        assert!(view(sensor("ir-tkn1-ou3").unwrap(), &Atmosphere::CLEAR, 0.0, 450.0, 0.0).is_none());
    }

    #[test]
    fn vehicle_scale_is_the_old_factor_in_clear_air() {
        // By day at any range; by night within the night edge (a 3 m tank: 0.3 -> 900 m, 0.02 -> 60 m).
        for &(m, l, r) in &[(1.0, 1.0, 1500.0), (8.0, 1.0, 4000.0), (10.0, 0.3, 800.0), (5.5, 0.02, 50.0)] {
            let s = optical("x", m, "");
            assert_eq!(vehicle_scale(&s, &Atmosphere::CLEAR, l, r, 0.0, 1.0, 3.0), Some(m * l.sqrt()));
        }
        // Smoke now hides a vehicle from the eye; a thermal imager sees through it.
        assert_eq!(vehicle_scale(eye(), &Atmosphere::CLEAR, 1.0, 300.0, 0.0, 0.01, 3.0), None);
        assert!(vehicle_scale(sensor("tis-flir1-10x").unwrap(), &Atmosphere::CLEAR, 1.0, 300.0, DT0_VEHICLE_RUNNING_K, 0.01, 3.0).is_some());
    }

    #[test]
    fn the_night_edge_is_the_person_laws_scaled_by_size() {
        // A man: the person law's MAX_VISUAL_RANGE x light (dark night 0.04: 48 m).
        assert!((night_edge_m(0.04, man_crit_m()) - 48.0).abs() < 1e-9);
        // A 3 m tank on a dark night ~150 m, under the full moon ~500 m; none by day.
        assert!((140.0..170.0).contains(&night_edge_m(0.04, 3.0)));
        assert!((450.0..550.0).contains(&night_edge_m(0.125, 3.0)));
        assert!(night_edge_m(1.0, 3.0).is_infinite());
        // On a dark night the eye and a 6x sight miss a tank at 600 m; the T-62's lamp sight finds it.
        let dark = 0.04;
        assert_eq!(vehicle_scale(&optical("x", 6.0, ""), &Atmosphere::CLEAR, dark, 600.0, 0.0, 1.0, 3.0), None);
        assert!(vehicle_scale(sensor("ir-tpn1-l2").unwrap(), &Atmosphere::CLEAR, dark, 600.0, 0.0, 1.0, 3.0).is_some());
        assert!(vehicle_scale(sensor("tis-flir1-10x").unwrap(), &Atmosphere::CLEAR, dark, 2000.0, DT0_VEHICLE_RUNNING_K, 1.0, 3.0).is_some());
    }

    #[test]
    fn every_sight_named_in_a_pack_is_a_row() {
        // A port's fourth element names a row (docs/37 §8.4); rb-data cannot see this table.
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/eras");
        let mut n = 0;
        for e in std::fs::read_dir(root).unwrap().flatten() {
            let Ok(t) = std::fs::read_to_string(e.path().join("platforms.toml")) else { continue };
            for line in t.lines().filter(|l| l.contains("ports = ")) {
                for part in line.split('"').skip(1).step_by(2) {
                    if line.contains(&format!(", \"{part}\"]")) { assert!(sensor(part).is_some(), "{part} in {:?}", e.path()); n += 1; }
                }
            }
        }
        assert!(n > 0);
    }

    #[test]
    fn best_sight_is_the_old_port_mag_in_clear_air() {
        // Plain optical ports: the best magnification holding the bearing, the light unchanged,
        // at any light (the old `port_mag`, so a clear day with plain sights is bit-identical).
        let ports: Vec<(f64, f64, f64, &'static str)> = vec![(0.0, 0.1, 7.0, ""), (0.0, 0.5, 1.0, ""), (1.0, 0.1, 12.0, "")];
        for &l in &[1.0, 0.3, 0.0] {
            let v = best_sight(&ports, 0.05, &Atmosphere::CLEAR, l, 900.0, 0.0, 1.0).unwrap();
            assert_eq!((v.gain, v.light), (7.0, l));
        }
        assert!(best_sight(&ports, -2.0, &Atmosphere::CLEAR, 1.0, 900.0, 0.0, 1.0).is_none());
    }

    #[test]
    fn a_night_sight_beside_a_day_sight_wins_only_in_the_dark() {
        // The T-55 / T-62 gunner (1973 pack): day sight 7x and the TPN-1 with its lamp on the
        // same arc. By day the day sight is always the better (a day battle is unchanged); on a
        // dark night the lamp's sight within its 800 m.
        let ports: Vec<(f64, f64, f64, &'static str)> = vec![(0.0, 0.08, 7.0, ""), (0.0, 0.08, 5.5, "ir-tpn1-l2")];
        let day = best_sight(&ports, 0.0, &Atmosphere::CLEAR, 1.0, 600.0, 0.0, 1.0).unwrap();
        assert_eq!((day.gain, day.light), (7.0, 1.0));
        let night = best_sight(&ports, 0.0, &Atmosphere::CLEAR, 0.02, 600.0, 0.0, 1.0).unwrap();
        assert_eq!((night.gain, night.light), (5.5, 1.0));
        let far = best_sight(&ports, 0.0, &Atmosphere::CLEAR, 0.02, 1200.0, 0.0, 1.0).unwrap();
        assert_eq!((far.gain, far.light), (7.0, 0.02));
    }

    #[test]
    fn radiation_fog_hides_a_tank_beyond_about_300_m() {
        // ARL-MR-35's moderate radiation fog (V 450 m), SGR 3, C0 0.4: the eye's contrast edge
        // (0.01) at ~310 m; a 10x sight resolves more but cannot pass that edge; a thermal sight
        // on a running engine (fog: thermal 0.3 of visible) sees much farther.
        let fog = Atmosphere::of_visibility(450.0, Obscurant::Fog, 3.0);
        for s in [eye(), sensor("sight-10x").unwrap()] {
            assert!(view(s, &fog, 1.0, 280.0, 0.0).is_some(), "{}", s.name);
            assert!(view(s, &fog, 1.0, 340.0, 0.0).is_none(), "{}", s.name);
        }
        assert!(view(sensor("tis-flir1-10x").unwrap(), &fog, 1.0, 1200.0, DT0_VEHICLE_RUNNING_K).is_some());
    }

    #[test]
    fn eye_curve_from_its_sources() {
        // 20/20: 30 cycles per degree = 1.72 cycles/mrad at full contrast; threshold 0.01.
        assert!((eye().f_star(1.0) - 1.72).abs() < 1e-9);
        assert_eq!(eye().f_star(0.01), 0.0);
    }
}
