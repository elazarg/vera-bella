//! Smoke: hand smoke grenades as Gaussian puffs drifting with the wind.
//!
//! A cloud is a vertical cylinder of height `H` with a horizontal Gaussian profile of 1-sd
//! radius `sigma` (see `rb_core::world::SmokeCloud`). Its *content* `S` (total extinction cross
//! section, m^2) relates to the optical depth along a horizontal line through the centre by
//! `centre_depth = S / (sqrt(2 pi) sigma H)`; the model evolves `S`, `sigma` and `H` and writes
//! `centre_depth` back, so dilution conserves obscurant.
//!
//! - **Emitter** (`emit_until > born`): the burning canister, fixed where it landed. While it
//!   burns, content flows in at `E(tau) = E_max min(1, tau / build)`; every
//!   `SMOKE_PUFF_INTERVAL` seconds (of its age) a fraction `SMOKE_RELEASE_FRACTION` of its
//!   content is released as a new drifting puff at the canister. Its own depth therefore rises
//!   toward a plateau (sawtooth between `E P` and `E P / f`). When the burn ends the emitter
//!   becomes a drifting puff itself. A continuous plume is thus a chain of puffs, which also
//!   follows wind shifts.
//! - **Puff** (`emit_until == born`) or burnt-out emitter: the centre moves with `w.wind`; with
//!   `d = max(|wind|, calm) dt` the distance drifted, `sigma += k_sigma d` and
//!   `H = min(H_max, H + k_z d)`; content decays slowly by `exp(-dt / loss_tau)` (deposition; for
//!   WP the buoyant rise of the hot cloud off the ground layer). Removed when
//!   `centre_depth < SMOKE_MIN_DEPTH` or when it has drifted off the map by more than 3 sigma.
//!
//! Kinds: HC (US M8 type) builds over ~15 s and burns ~125 s; Nb.Hgr. 39 builds ~10 s and burns
//! ~100 s; WP (US M15 type) releases its whole cloud within ~1 s, then drifts, rises and thins
//! (useful ~1 min). Every number is in [`mod@crate::params`] (grade D/T).
//!
//! Screening target (grade D, from the brief, not a sourced figure): one HC grenade in a
//! 3-5 m/s wind screens a frontage of ~20-40 m at 50-100 m downwind for ~1-2 min. `HC_EMIT` is
//! tuned to that; see the tests for the measured values.
//!
//! WP casualties: people within `WP_BURN_RADIUS` of the burst may be burnt by phosphorus
//! particles. Since `deploy` cannot return hits, the burn is applied directly through
//! [`RegionalBody::apply_hit`] as a low-energy `Fragment` hit (graded in the fragment table at
//! `WP_BURN_ENERGY`). This writes `Wounded`/`Incapacitated` events but produces no `Stimulus`
//! (the victim's senses see the wound only through his body state). Fires are not modelled.
//!
//! The landing point uses the same throw model as fragmentation grenades
//! ([`crate::ballistics::throw_landing`]). `deploy` logs `Event::Smoke` at the landing point;
//! it does not touch the thrower's kit (the kernel decrements `smoke_grenades`).
use rb_core::body::{Mechanism, Region};
use rb_core::events::Event;
use rb_core::ports::{BodyModel, Hit, ObscurantModel, SmokeCloud, SmokeKind};
use rb_core::{PersonId, Rng, World, V2};

use crate::ballistics::throw_landing;
use crate::body::RegionalBody;
use crate::params as P;

const ROOT_2PI: f64 = 2.506_628_274_631_000_5;

/// Per-kind parameters, resolved from [`mod@crate::params`].
#[derive(Clone, Copy, Debug)]
pub struct KindParams {
    /// Time to full emission, s (0 = instant).
    pub build_s: f64,
    /// Emission duration, s.
    pub burn_s: f64,
    /// Emission at full burn, m^2/s.
    pub emit_m2_s: f64,
    pub sigma0_m: f64,
    pub height0_m: f64,
    pub height_max_m: f64,
    pub loss_tau_s: f64,
}

/// Parameters of a smoke kind.
pub fn kind_params(kind: SmokeKind) -> KindParams {
    match kind {
        SmokeKind::Hc => KindParams {
            build_s: P::HC_BUILD.v(), burn_s: P::HC_BURN.v(), emit_m2_s: P::HC_EMIT.v(),
            sigma0_m: P::HC_SIGMA0.v(), height0_m: P::HC_HEIGHT0.v(), height_max_m: P::HC_HEIGHT_MAX.v(), loss_tau_s: P::HC_LOSS_TAU.v(),
        },
        SmokeKind::Nb39 => KindParams {
            build_s: P::NB39_BUILD.v(), burn_s: P::NB39_BURN.v(), emit_m2_s: P::NB39_EMIT.v(),
            sigma0_m: P::HC_SIGMA0.v(), height0_m: P::HC_HEIGHT0.v(), height_max_m: P::HC_HEIGHT_MAX.v(), loss_tau_s: P::HC_LOSS_TAU.v(),
        },
        SmokeKind::Wp => KindParams {
            build_s: 0.0, burn_s: P::WP_BURN.v(), emit_m2_s: P::WP_CONTENT.v() / P::WP_BURN.v(),
            sigma0_m: P::WP_SIGMA0.v(), height0_m: P::WP_HEIGHT0.v(), height_max_m: P::WP_HEIGHT_MAX.v(), loss_tau_s: P::WP_LOSS_TAU.v(),
        },
        // Discharge puffs are born drifting (`crate::powder`): no emitter phase.
        SmokeKind::BlackPowder => KindParams {
            build_s: 0.0, burn_s: 0.0, emit_m2_s: 0.0,
            sigma0_m: P::BP_SIGMA0.v(), height0_m: P::BP_HEIGHT0.v(), height_max_m: P::BP_HEIGHT_MAX.v(), loss_tau_s: P::BP_LOSS_TAU.v(),
        },
        // Dust behind a vehicle (rb-sim kernel `weather`): born drifting, settles fast.
        SmokeKind::Dust => KindParams {
            build_s: 0.0, burn_s: 0.0, emit_m2_s: 0.0,
            sigma0_m: P::DUST_SIGMA0.v(), height0_m: P::DUST_HEIGHT0.v(), height_max_m: P::DUST_HEIGHT_MAX.v(), loss_tau_s: P::DUST_LOSS_TAU.v(),
        },
    }
}

/// Total extinction cross section of a cloud, m^2.
pub fn content(c: &SmokeCloud) -> f64 { c.centre_depth * ROOT_2PI * c.sigma_m * c.height_m }

fn set_content(c: &mut SmokeCloud, s: f64) { c.centre_depth = s.max(0.0) / (ROOT_2PI * c.sigma_m * c.height_m).max(1e-9) }

/// The canister is still burning (this cloud is a fixed emitter) at time t.
fn emitting(c: &SmokeCloud, t: f64) -> bool { c.emit_until > c.born && t < c.emit_until }

/// Integral over [0, tau] of the normalised emission ramp min(1, s / build).
fn ramp(tau: f64, build: f64) -> f64 {
    let tau = tau.max(0.0);
    if build <= 0.0 { tau } else if tau < build { tau * tau / (2.0 * build) } else { tau - 0.5 * build }
}

/// Number of puff-release boundaries (multiples of `interval` of the emitter's age) in (a, b].
fn releases(a: f64, b: f64, interval: f64) -> u32 {
    let k = |x: f64| (x / interval + 1e-9).floor();
    (k(b) - k(a)).max(0.0) as u32
}

/// The first obscurant model. See the module documentation.
#[derive(Clone, Debug, Default)]
pub struct FieldSmoke;

impl FieldSmoke {
    pub fn new() -> Self { FieldSmoke }

    /// Phosphorus burns around a WP burst (see the module documentation).
    fn wp_burns(&self, w: &mut World, source: PersonId, at: V2, radius: f64, rng: &mut Rng) {
        let victims: Vec<(PersonId, f64)> = w.persons.iter()
            .filter(|p| !p.body.dead)
            .map(|p| (p.id, p.pos.dist(at)))
            .filter(|&(_, r)| r < radius)
            .collect();
        let body = RegionalBody::new();
        for (victim, r) in victims {
            if !rng.chance(P::WP_BURN_P.v() * (1.0 - r / radius)) { continue }
            let region = Region::ALL[rng.below(Region::ALL.len())];
            let hit = Hit { shooter: source, victim, region, mechanism: Mechanism::Fragment, energy_j: P::WP_BURN_ENERGY.v(), velocity: 0.0, range_m: r };
            body.apply_hit(w, &hit, rng);
        }
    }
}

impl ObscurantModel for FieldSmoke {
    fn deploy(&self, w: &mut World, source: PersonId, at: V2, kind: SmokeKind, rng: &mut Rng) {
        let land = if (source.0 as usize) < w.persons.len() { throw_landing(w, source, at, rng) } else { w.terrain.clamp(at) };
        let k = kind_params(kind);
        let t = w.t;
        w.smoke.push(SmokeCloud {
            kind, source: Some(source), pos: land, sigma_m: k.sigma0_m, height_m: k.height0_m,
            centre_depth: 0.0, born: t, emit_until: t + k.burn_s.max(1e-3),
        });
        w.log.push(Event::Smoke { t, thrower: source, at: land });
        if kind == SmokeKind::Wp { self.wp_burns(w, source, land, P::WP_BURN_RADIUS.v(), rng) }
    }

    /// A smoke shell or bomb: `grenades` grenade fillings, as round(grenades) clouds of the
    /// kind (at least one) scattered by its burster round the burst point (sd
    /// SHELL_SMOKE_SPREAD_M); WP burns within WP_BURN_RADIUS x sqrt(grenades) (the burster
    /// throws a larger filling further).
    fn shell(&self, w: &mut World, source: PersonId, at: V2, kind: SmokeKind, grenades: f64, rng: &mut Rng) {
        let k = kind_params(kind);
        let t = w.t;
        let n = grenades.round().max(1.0) as usize;
        let sd = P::SHELL_SMOKE_SPREAD_M.v();
        for _ in 0..n {
            let pos = w.terrain.clamp(at + V2::new(rng.gauss(0.0, sd), rng.gauss(0.0, sd)));
            w.smoke.push(SmokeCloud { kind, source: Some(source), pos, sigma_m: k.sigma0_m, height_m: k.height0_m, centre_depth: 0.0, born: t, emit_until: t + k.burn_s.max(1e-3) });
        }
        w.log.push(Event::Smoke { t, thrower: source, at });
        if kind == SmokeKind::Wp { self.wp_burns(w, source, at, P::WP_BURN_RADIUS.v() * grenades.max(1.0).sqrt(), rng) }
    }

    fn discharge(&self, w: &mut World, source: PersonId, at: V2, solids_kg: f64) { crate::powder::discharge(w, source, at, solids_kg) }

    /// Advances the clouds from `w.t` to `w.t + dt` (the kernel calls it before advancing the clock).
    fn step(&self, w: &mut World, dt: f64) {
        if dt <= 0.0 || w.smoke.is_empty() { return }
        let (t0, t1) = (w.t, w.t + dt);
        let wind = w.wind;
        let travel = wind.len().max(P::SMOKE_CALM_SPEED.v()) * dt;
        let (k_sigma, k_z) = (P::SMOKE_SIGMA_GROWTH.v(), P::SMOKE_HEIGHT_GROWTH.v());
        let (interval, frac) = (P::SMOKE_PUFF_INTERVAL.v(), P::SMOKE_RELEASE_FRACTION.v());
        let mut puffs: Vec<SmokeCloud> = Vec::new();
        for c in w.smoke.iter_mut() {
            let k = kind_params(c.kind);
            let mut s = content(c) * (-dt / k.loss_tau_s).exp();
            if emitting(c, t0) {
                // Fixed canister: inflow, then release puffs at the interval boundaries.
                let a = (t0 - c.born).max(0.0);
                let b = (t1.min(c.emit_until) - c.born).max(a);
                s += k.emit_m2_s * (ramp(b, k.build_s) - ramp(a, k.build_s));
                for _ in 0..releases(a, b, interval) {
                    let out = s * frac;
                    s -= out;
                    let mut p = SmokeCloud {
                        kind: c.kind, source: c.source, pos: c.pos, sigma_m: k.sigma0_m, height_m: k.height0_m,
                        centre_depth: 0.0, born: t1, emit_until: t1,
                    };
                    set_content(&mut p, out);
                    puffs.push(p);
                }
            } else {
                // Drifting puff: advect, disperse.
                c.pos = c.pos + wind * dt;
                c.sigma_m += k_sigma * travel;
                c.height_m = (c.height_m + k_z * travel).min(k.height_max_m.max(c.height_m));
            }
            set_content(c, s);
        }
        w.smoke.extend(puffs);
        let min = P::SMOKE_MIN_DEPTH.v();
        let terrain = &w.terrain;
        w.smoke.retain(|c| emitting(c, t1) || (c.centre_depth >= min && terrain.clamp(c.pos).dist(c.pos) <= 3.0 * c.sigma_m));
    }
}
