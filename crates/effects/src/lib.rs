//! rb-effects: fire and its physical effects on bodies (platoon document sections 3.3, 3.4).
//!
//! Three port implementations:
//!
//! - [`PointMassBallistics`] (`BallisticsModel`).
//!   *Aim*: per shot, a two-axis Gaussian angular error with
//!   `sigma^2 = sigma_weapon^2 + sigma_hold^2 + sigma_lead^2`. `sigma_hold` starts from the
//!   man's `skills.hold_mrad` (prone supported) and is scaled by posture (bipod 0.8, kneeling 2,
//!   standing 3.5), firing on the move, short aim time (`1 + 4.9 exp(-t / 1.1 s)`, fitted to ORO-T-160 Tables A1/A3), fatigue, lost
//!   arm capacity, impaired consciousness and stress; suppression, stress and nerve state add an
//!   unaimed component (up to ~35 mrad) so a suppressed man fires nearly blind; any man in a
//!   fight (under fire, or knowing of an enemy) has at least `COMBAT_UNAIMED` of it (~10 mrad).
//!   A crosswind turns the path by the lag rule (no allowance made by the shooter); a body is
//!   struck only above the micro-relief fold in front of it (core `Terrain::relief_mask_m`).
//!   The range-estimation term is not a fixed sigma but emerges: the man estimates the range
//!   (lognormal error, smaller with fieldcraft) and either keeps battle sight (zero from the
//!   catalogue's `battle_zero_m`, 250 m if absent, holding centre) or, beyond 350 m (or zero
//!   + 100 m) estimated, sets the sight for his estimate. The vertical
//!   error from mis-set superelevation therefore grows with range.
//!   *Bursts*: the aim error is drawn once per burst; each further round adds a random-walk
//!   step (0.8 mrad bipod prone .. 6 mrad standing) with upward climb, plus weapon dispersion.
//!   *Flight*: point mass with G1 drag (`a = rho pi Cd_G1(M) / (8 BC) v^2`, BC converted from
//!   lb/in^2), RK2 in 7.5 m steps from the muzzle (eye height - 5 cm), up to 1500 m, the map edge,
//!   ground, a wall it cannot perforate, a body, or spent velocity. Walls are perforated if the
//!   path thickness is below `stop_thickness * E / 3.5 kJ`, losing energy in proportion and
//!   deflecting slightly. Bodies are cylinders (r 0.2 m, 0.25 kneeling) to the posture's top,
//!   or for prone/dead/unconscious men a 1.7 x 0.5 x 0.35 m box along their facing. Region is
//!   picked from hit height (or position along a lying body) with lateral arm probability.
//!   The bullet stops in the first body (no over-penetration at M1); no ricochets.
//!   *Near misses*: every person (not the shooter, not the victim) whose body centre comes within
//!   10 m of the flown path, with supersonic = speed there above 343 m/s.
//!   *Grenades*: landing error `0.1 d + 0.7 m x skill + unaimed term` per axis, max 35 m standing;
//!   tall walls stop the throw. Fragments per person within 15 m with line of sight from 0.3 m
//!   above the burst: Poisson with mean `N_eff A / (4 pi r^2)`, `N_eff = 400` (grade D), each a
//!   Fragment hit with lognormal mass and velocity decaying with range (tens to ~200 J).
//!   People within 5 m who take no fragment get a near miss. Fuse delay is the kernel's job.
//!
//! - [`RegionalBody`] (`BodyModel`). AIS 1-6 from region tables (bullet / fragment), shifted by
//!   impact energy; bleed rate from region and severity; immediate incapacitation probability;
//!   capacity loss (legs: mobility, arms: arm use, torso: both). AIS 6 kills at once. Physiology
//!   bleeds the blood volume (Impaired > 30 % loss, Unconscious > 40 %, dead at 55 %), lets small
//!   wounds clot (raising haemostasis), applies a death hazard to AIS 5 wounds, caps mobility
//!   by blood loss, recovers hearing shift (fatigue: rb-sim `physique`). Treatment is a pressure dressing
//!   (one per wound, sets `Wound::dressed`, from the helper's kit first): haemostasis rises with
//!   tau 20 s toward 0.8 on limbs, 0.2 on the torso.
//!
//! - [`FieldSmoke`] (`ObscurantModel`). Smoke grenades (HC, WP, Nb.Hgr. 39) as Gaussian puffs:
//!   a burning canister stays where it landed and sheds a puff every 3 s; puffs drift with the
//!   wind, grow (`sigma += 0.2 x distance`, height toward 10-12 m) and thin while conserving
//!   obscurant. WP bursts may burn people within 3 m. See [`smoke`].
//!
//! Every scalar constant is a [`rb_core::data::Param`] in [`mod@params`]; [`params()`] lists them.
pub mod armour;
pub mod ballistics;
pub mod cover;
pub mod body;
pub mod missile;
pub mod params;
pub mod powder;
pub mod smoke;
pub mod structures;
pub mod suppress;

pub use ballistics::{flat_fire, g1_cd, FlightPoint, PointMassBallistics};
pub use body::RegionalBody;
pub use smoke::FieldSmoke;

/// All scalar parameters of this crate with provenance.
pub fn params() -> Vec<(&'static str, rb_core::data::Param)> { params::all() }

#[cfg(test)]
mod tests;
#[cfg(test)]
mod smoke_tests;
#[cfg(test)]
mod missile_tests;
