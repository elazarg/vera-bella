//! Black-powder smoke from firearm discharges (docs/07 §1.6, docs/06 §2.2): every shot of a
//! weapon with `WeaponExtra::smoke_kg` puts that mass of solids into the air at its muzzle. The
//! smoke is the same Gaussian puff as a smoke grenade's (`crate::smoke`, kind
//! `SmokeKind::BlackPowder`): it drifts with the wind, spreads, and blocks sight by Beer–Lambert,
//! the firers' own as much as the enemy's.
//!
//! A shot joins the puff it is fired into when one is close (its centre within `BP_MERGE_M` plus
//! its 1-sd radius): the obscurant is added, the centre moves to the content-weighted mean, so the
//! cloud count stays near the frontage over the puff size instead of one puff per shot. A volley of
//! a company makes a bank of a few dozen clouds along its front.
use rb_core::ports::{SmokeCloud, SmokeKind};
use rb_core::{PersonId, World, V2};

use crate::params as P;
use crate::smoke::content;

const ROOT_2PI: f64 = 2.506_628_274_631_000_5;

/// Add the smoke of one discharge of `solids_kg` at `at` (see the module documentation).
pub fn discharge(w: &mut World, source: PersonId, at: V2, solids_kg: f64) {
    if solids_kg <= 0.0 { return }
    let at = w.terrain.clamp(at);
    let add = solids_kg * P::BP_EXTINCTION.v();
    let merge = P::BP_MERGE_M.v();
    // The nearest black-powder cloud that takes the shot in.
    let near = w.smoke.iter().enumerate()
        .filter(|(_, c)| c.kind == SmokeKind::BlackPowder)
        .map(|(i, c)| (i, c.pos.dist(at), c.sigma_m))
        .filter(|&(_, d, s)| d <= merge + s)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    match near {
        Some((i, _, _)) => {
            let c = &mut w.smoke[i];
            let s0 = content(c);
            let s = s0 + add;
            c.pos = (c.pos * s0 + at * add) * (1.0 / s);
            c.centre_depth = s / (ROOT_2PI * c.sigma_m * c.height_m).max(1e-9);
        }
        None => {
            let (sigma, h) = (P::BP_SIGMA0.v(), P::BP_HEIGHT0.v());
            let t = w.t;
            w.smoke.push(SmokeCloud { kind: SmokeKind::BlackPowder, source: Some(source), pos: at, sigma_m: sigma, height_m: h, centre_depth: add / (ROOT_2PI * sigma * h), born: t, emit_until: t });
        }
    }
}
