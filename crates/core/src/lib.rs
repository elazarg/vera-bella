//! Real Bellum core: shared records, ports (subsystem interfaces) and the control contract.
//!
//! Design rules (see docs/01-framework.md):
//! - P1 every stored quantity is physical, with a unit in its name or doc comment.
//! - P3 controllers only ever receive an `Observation`, never `&World`.
//! - P8 subsystems are reached through traits in `ports`; any model can be swapped in.
pub mod geom;
pub mod rng;
pub mod terrain;
pub mod wallgrid;
pub mod smokeindex;
pub mod data;
pub mod body;
pub mod person;
pub mod org;
pub mod c2;
pub mod belief;
pub mod control;
pub mod events;
pub mod world;
pub mod ports;

pub use geom::{V2, V3};
pub use rng::Rng;
pub use world::World;

/// Numerical shortcuts that change results only at the rounding level (docs/05-performance.md
/// §4): `V2::len` by `sqrt(x² + y²)` instead of `hypot`, the voice-reach solver by Newton
/// steps instead of 50 bisections, and `exp_fast` in the smoke optical depth. The
/// `legacy-numerics` feature turns them off and restores the former arithmetic bit for bit.
pub const FAST_NUMERICS: bool = !cfg!(feature = "legacy-numerics");

/// `e^x` for the smoke optical depth (`SmokeCloud::depth_along`, `world::erf`). With
/// `FAST_NUMERICS`, an inlined Cody–Waite reduction `x = n ln 2 + r`, |r| <= ln 2 / 2, and a
/// degree-11 Taylor polynomial for `e^r`: relative error below 1e-14 (the libm call it replaces
/// costs about twice as many instructions plus the call; the A–S erf it feeds is itself only good
/// to 1.5e-7). Underflows to 0 below -708 (libm gives a subnormal there). Otherwise `f64::exp`.
#[inline]
pub fn exp_fast(x: f64) -> f64 {
    if !FAST_NUMERICS { return x.exp() }
    if !(x > -708.0 && x < 709.0) { return x.exp() }
    // Round x/ln2 to the nearest integer with the 1.5 * 2^52 shift (no libm `round` call on
    // baseline x86-64); the integer is in the low mantissa bits.
    const SHIFT: f64 = 6_755_399_441_055_744.0;
    const LN2_HI: f64 = 6.931_471_803_691_238_164_90e-01;
    const LN2_LO: f64 = 1.908_214_929_270_587_700_02e-10;
    let kf = x * std::f64::consts::LOG2_E + SHIFT;
    let n = kf - SHIFT;
    let ni = (kf.to_bits() as i64).wrapping_sub(SHIFT.to_bits() as i64);
    let r = (x - n * LN2_HI) - n * LN2_LO;
    let p = 1.0 + r * (1.0 + r * (0.5 + r * (1.0 / 6.0 + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r * (1.0 / 720.0 + r * (1.0 / 5040.0
        + r * (1.0 / 40320.0 + r * (1.0 / 362_880.0 + r * (1.0 / 3_628_800.0 + r * (1.0 / 39_916_800.0)))))))))));
    p * f64::from_bits(((ni + 1023) as u64) << 52)
}

/// Simulation time in seconds since scenario start.
pub type Time = f64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PersonId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UnitId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Side(pub u8);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MsgId(pub u64);

#[cfg(test)]
mod tests {
    #[test]
    fn exp_fast_matches_libm() {
        // The smoke depth's arguments lie in [-16, 0] (erf up to 4, Gaussian to 3 sigma).
        let mut worst = 0.0f64;
        for i in 0..=200_000 {
            let x = -20.0 * i as f64 / 200_000.0;
            let (a, b) = (super::exp_fast(x), x.exp());
            worst = worst.max(((a - b) / b).abs());
        }
        assert!(worst < 1e-14, "relative error {worst:e}");
        assert_eq!(super::exp_fast(0.0), 1.0);
        assert!(super::exp_fast(-800.0) >= 0.0 && super::exp_fast(-800.0) < 1e-300);
    }
}
