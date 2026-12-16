//! Weather and light that change the fight (docs/23): rain (lock misfires of flintlocks, rain
//! noise masking sound), the ground (wet and muddy going slows men on foot; dry, dusty ground
//! puts a dust cloud behind a moving vehicle), and dawn or dusk (the ambient light changes over
//! time). Everything here reads `World::weather` and `Light::change`; with their defaults (no
//! rain, normal ground, no change) no path below changes a number, so runs without weather are
//! bit for bit as before.
use super::Sim;
use rb_core::data::{Grade, Param};
use rb_core::world::{Ground, SmokeCloud, SmokeKind, Weather};
use rb_core::V2;

/// Extra chance per pull that a flintlock's lock fails in rain, at `RAIN_MISFIRE_REF_MM_H`, on
/// top of its dry misfire rate (wet priming in the pan, a damp flint); it grows with the rain
/// rate to `RAIN_MISFIRE_MAX`.
pub const RAIN_MISFIRE_AT_REF: Param = Param::new(0.25, "1/pull", Grade::D, "extra misfires in steady rain, estimate: British trials gave ~1 in 6.5 dry (docs/07 §1.5); in rain the pan's priming gets wet and accounts agree muskets largely failed in heavy rain (Katzbach 26 Aug 1813 and Dresden 27 Aug 1813: infantry reduced to the bayonet; Hughes, Firepower, 1974, ch. 2: misfires rose steeply in wet weather). ~1 in 3 total at moderate rain");
pub const RAIN_MISFIRE_REF_MM_H: Param = Param::new(4.0, "mm/h", Grade::D, "moderate rain (meteorological convention: 2.5-7.6 mm/h)");
pub const RAIN_MISFIRE_MAX: Param = Param::new(0.6, "1/pull", Grade::D, "extra misfire chance in a downpour, ceiling (estimate: 'not one musket in ten would fire' at the Katzbach is the extreme of the accounts; a man shielding his lock keeps some)");

/// Noise of rain at 1 mm/h, dB, at the listener; +10 dB per tenfold rate.
pub const RAIN_NOISE_DB_AT_1MM: Param = Param::new(45.0, "dB SPL", Grade::D, "rain on ground, leaves and helmet: light rain ~40-50 dB(A), heavy rain 55-65 dB(A) (estimate from environmental-noise surveys of rain events; the rate law is a power law of drop impacts, sound power ~ rain rate)");

/// Foot speed on wet and muddy ground, fraction of the dry going.
pub const WET_FOOT_F: Param = Param::new(0.9, "1", Grade::D, "wet grass and soft ground after rain: slipping, heavier boots (estimate; Pandolf et al. 1977 terrain factors: dirt road 1.1, soft ground higher)");
pub const MUD_FOOT_F: Param = Param::new(0.65, "1", Grade::D, "deep mud (estimate: Pandolf et al. 1977 swamp/bog terrain factor 1.8 at the same metabolic rate means ~0.6 of the speed; accounts of Passchendaele and the Hürtgen: men 'wading' at a slow walk)");

/// Dust raised by a vehicle driving on dry ground: obscurant per metre driven, and how often a
/// puff is released (the puff's size and settling: rb-effects `DUST_*`).
pub const DUST_PER_M: Param = Param::new(12.0, "m^2/m", Grade::D, "extinction cross section of the dust a tank or truck raises per metre driven on a dry dirt track or field; set so that the plume 20-30 m behind a vehicle at 5 m/s has an optical depth of ~2 across (it hides what is behind it; FM 17-10, 1942, and North-Africa accounts: dust columns marked every move by day)");
pub const DUST_STEP_M: Param = Param::new(8.0, "m", Grade::D, "a dust puff is released every this many metres driven (numerical: a few puffs per vehicle length scale)");

/// Ambient noise with rain added (power sum), dB. Exactly `ambient_db` without rain.
pub fn with_rain_noise(ambient_db: f64, rain_mm_h: f64) -> f64 {
    if rain_mm_h <= 0.0 { return ambient_db }
    let rain = RAIN_NOISE_DB_AT_1MM.v() + 10.0 * rain_mm_h.log10();
    10.0 * (10f64.powf(ambient_db / 10.0) + 10f64.powf(rain / 10.0)).log10()
}

/// Extra misfire chance of a flintlock lock in `rain_mm_h` of rain (0 without rain).
pub fn rain_misfire(rain_mm_h: f64) -> f64 {
    if rain_mm_h <= 0.0 { return 0.0 }
    (RAIN_MISFIRE_AT_REF.v() * rain_mm_h / RAIN_MISFIRE_REF_MM_H.v()).min(RAIN_MISFIRE_MAX.v())
}

/// Foot speed factor of the ground (exactly 1 on normal and dusty ground).
pub fn foot_f(w: &Weather) -> f64 {
    match w.ground { Ground::Wet => WET_FOOT_F.v(), Ground::Mud => MUD_FOOT_F.v(), Ground::Normal | Ground::Dusty => 1.0 }
}

/// Per-vehicle distance driven since its last dust puff, m (empty unless the ground is dusty).
#[derive(Clone, Debug, Default)]
pub struct WeatherState {
    dust_m: Vec<f64>,
}

impl Sim {
    /// Dawn or dusk: the ambient light of this tick (`Light::change`). Nothing without a change.
    pub(super) fn light_step(&mut self) {
        if let Some(c) = self.w.light.change { self.w.light.ambient = c.at(self.w.t); }
    }

    /// The probability that a flintlock's lock fails, its dry rate `p` with rain added.
    pub(super) fn misfire_p(&self, p: f64) -> f64 {
        let r = rain_misfire(self.w.weather.rain_mm_h);
        if r <= 0.0 { p } else { 1.0 - (1.0 - p) * (1.0 - r) }
    }

    /// Dust behind vehicle `i`, which moved `moved` m this tick, on dusty ground: a puff at its
    /// trailing end every `DUST_STEP_M` driven, with the obscurant of that stretch. It drifts, spreads
    /// and settles as smoke does (rb-effects `smoke`, kind `Dust`).
    pub(super) fn raise_dust(&mut self, i: usize, moved: f64) {
        if self.w.weather.ground != Ground::Dusty || moved <= 0.0 { return }
        if self.weather.dust_m.len() < self.w.platforms.len() { self.weather.dust_m.resize(self.w.platforms.len(), 0.0); }
        self.weather.dust_m[i] += moved;
        let step = DUST_STEP_M.v();
        if self.weather.dust_m[i] < step { return }
        let d = std::mem::take(&mut self.weather.dust_m[i]);
        let pl = &self.w.platforms[i];
        let ty = self.w.catalogue.platform(pl.ty);
        // At its trailing end: the rear driving forward, the front reversing (before, always the
        // rear by heading: ahead of a tank backing away, in its own line of sight; docs/65 §65.18.4).
        let back = if pl.speed < 0.0 { -1.0 } else { 1.0 };
        let at = self.w.terrain.clamp(pl.pos - V2::from_angle(pl.heading) * (back * 0.5 * ty.hull.length_m));
        // The puff is keyed in the replay by its birth and source: the vehicle's first crew seat.
        let source = pl.crew.iter().flatten().copied().next();
        let (sigma, h) = (rb_effects::params::DUST_SIGMA0.v(), rb_effects::params::DUST_HEIGHT0.v());
        let content = DUST_PER_M.v() * d;
        let t = self.w.t;
        self.w.smoke.push(SmokeCloud { kind: SmokeKind::Dust, source, pos: at, sigma_m: sigma, height_m: h, centre_depth: content / (2.506_628_274_631_000_5 * sigma * h), born: t, emit_until: t });
    }
}
