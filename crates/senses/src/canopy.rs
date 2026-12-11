//! Light under a canopy (docs/37 §3; switch `CANOPY_LIGHT`). The light on a man is the sky's
//! (or a flare's) times what the vegetation over him lets through. The model's light level is a
//! fraction of daylight's reach of the eye, not an illuminance, so the product is taken in lux
//! through the eye's response (`params::LIGHT_ANCHORS`) and mapped back. By day nothing changes
//! (the floor of a rainforest at 2 % of an overcast sky is still ~200 lux, photopic); at dusk and
//! at night the canopy decides.
use crate::params as k;
use rb_core::terrain::Terrain;
use rb_core::V2;

/// Illuminance, lux, that the model's light `l` stands for (inverse of `light_of`).
pub fn lux_of(l: f64) -> f64 {
    let a = &k::LIGHT_ANCHORS;
    if l >= 1.0 { return k::LIGHT_DAY_LUX.v() * l }
    let l = l.max(1e-6);
    for i in 0..a.len() - 1 {
        let (e0, l0) = a[i];
        let (e1, l1) = a[i + 1];
        if l >= l1 || i == a.len() - 2 {
            let s = (l1.ln() - l0.ln()) / (e1.ln() - e0.ln());
            return (e0.ln() + (l.ln() - l0.ln()) / s).exp();
        }
    }
    unreachable!()
}

/// The model's light for an illuminance `e`, lux: piecewise log-log through the anchors, 1 at and
/// over the first, the last segment's slope below the last.
pub fn light_of(e: f64) -> f64 {
    let a = &k::LIGHT_ANCHORS;
    if e >= a[0].0 { return 1.0 }
    let e = e.max(1e-12);
    for i in 0..a.len() - 1 {
        let (e0, l0) = a[i];
        let (e1, l1) = a[i + 1];
        if e >= e1 || i == a.len() - 2 {
            let s = (l1.ln() - l0.ln()) / (e1.ln() - e0.ln());
            return (l0.ln() + (e.ln() - e0.ln()) * s).exp();
        }
    }
    unreachable!()
}

/// Fraction of the open sky's light reaching the floor at one cell: 1 under no canopy (growth
/// under CANOPY_MIN_H_M); else the stand's own density (Beer-Lambert with a clumping index,
/// exp(-CANOPY_CLUMP x extinction x height)) and, for a stand of closed crowns (stems not more
/// than 8 m apart: a forest or plantation, not an orchard), at most CANOPY_CLOSED_T.
fn cell_t(t: &Terrain, p: V2) -> f64 {
    let (h, kh) = t.veg_at(p);
    if h < k::CANOPY_MIN_H_M.v() || kh <= 0.0 { return 1.0 }
    let dens = (-k::CANOPY_CLUMP.v() * kh * h).exp();
    let g = t.going_at(p);
    let closed = g.stem_spacing_m > 0.0 && g.stem_spacing_m <= 8.0;
    if closed { dens.min(k::CANOPY_CLOSED_T.v()) } else { dens }
}

/// Fraction of the open sky's light reaching a man at `p`: the geometric mean over his cell and
/// four points CANOPY_CROWN_M off (crowns close over a narrow track or a small gap).
pub fn transmittance(t: &Terrain, p: V2) -> f64 {
    let c = k::CANOPY_CROWN_M.v();
    let here = cell_t(t, p);
    let pts = [V2::new(p.x + c, p.y), V2::new(p.x - c, p.y), V2::new(p.x, p.y + c), V2::new(p.x, p.y - c)];
    let mut s = here.ln();
    for q in pts { s += cell_t(t, q).ln(); }
    if s == 0.0 { 1.0 } else { (s / 5.0).exp() }
}

/// The light `l` (sky or flare) under a canopy passing `tr` of it.
#[inline]
pub fn under(l: f64, tr: f64) -> f64 {
    if tr >= 1.0 { return l }
    light_of(lux_of(l) * tr)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchors_round_trip_and_day_is_unchanged() {
        for &(e, l) in &k::LIGHT_ANCHORS {
            assert!((light_of(e) - l).abs() < 1e-9, "{e} {l}");
            if l < 1.0 { assert!((lux_of(l) / e - 1.0).abs() < 1e-9); }
        }
        // Daylight under a 2 % rainforest canopy is still daylight to the eye.
        assert_eq!(under(1.0, 0.02), 1.0);
        // Starlight (dark_night 0.04) under 2 %: ~0.003 (a standing man made out at ~4 m).
        let x = under(0.04, 0.02);
        assert!((x - 0.003).abs() < 2e-4, "{x}");
        // Full moon under a 5 % beech canopy: darker than starlight in the open.
        assert!(under(0.125, 0.05) < 0.07);
    }
}
