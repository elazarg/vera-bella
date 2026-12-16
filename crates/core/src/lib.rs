//! Vera Bella core: shared records, ports (subsystem interfaces) and the control contract.
//!
//! Design rules (see docs/01-framework.md):
//! - P1 every stored quantity is physical, with a unit in its name or doc comment.
//! - P3 controllers only ever receive an `Observation`, never `&World`.
//! - P8 subsystems are reached through traits in `ports`; any model can be swapped in.
pub mod geom;
pub mod rng;
pub mod terrain;
pub mod wallgrid;
pub mod nav;
pub mod believed;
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
pub mod platform;
pub mod guided;
pub mod mount;
pub mod engineering;
pub mod sun;
pub mod arrival;

pub use geom::{V2, V3};
pub use rng::Rng;
pub use world::World;

/// Numerical shortcuts that change results only at the rounding level (docs/05-performance.md
/// §4): `V2::len` by `sqrt(x² + y²)` instead of `hypot`, the voice-reach solver by Newton
/// steps instead of 50 bisections, and `exp_fast` in the smoke optical depth. The
/// `legacy-numerics` feature turns them off and restores the former arithmetic bit for bit.
pub const FAST_NUMERICS: bool = !cfg!(feature = "legacy-numerics");

/// `e^x` for the smoke optical depth (`SmokeCloud::depth_along`, `world::erf`). With
/// `FAST_NUMERICS`, an inlined table method: `x = (64 m + j) ln2/64 + r`, |r| <= ln2/128,
/// `e^x = 2^m 2^(j/64) e^r` with a 64-entry table and a degree-5 polynomial for `e^r`: within a
/// few ulp of libm (relative error below 1e-15), at about half the instructions of the call.
/// Below -708 (and for non-finite or large x) it is `f64::exp`.
#[inline]
pub fn exp_fast(x: f64) -> f64 {
    if !FAST_NUMERICS || !(x > -708.0 && x < 709.0) { return x.exp() }
    // Round 64 x / ln2 to the nearest integer with the 1.5 * 2^52 shift (no libm `round` call
    // on baseline x86-64); the integer is in the low mantissa bits.
    const SHIFT: f64 = 6_755_399_441_055_744.0;
    // ln2/64 in two parts (fdlibm's ln2_hi has 32 significant bits: n * hi is exact).
    const LN2_64_HI: f64 = 6.931_471_803_691_238e-1 / 64.0;
    const LN2_64_LO: f64 = 1.908_214_929_270_587_7e-10 / 64.0;
    let kf = x * (64.0 * std::f64::consts::LOG2_E) + SHIFT;
    let n = kf - SHIFT;
    let ni = (kf.to_bits() as i64).wrapping_sub(SHIFT.to_bits() as i64);
    let r = (x - n * LN2_64_HI) - n * LN2_64_LO;
    let p = 1.0 + r * (1.0 + r * (0.5 + r * (1.0 / 6.0 + r * (1.0 / 24.0 + r * (1.0 / 120.0)))));
    // 2^(j/64) with 2^m added into its exponent field (the result stays normal above -708).
    let t = EXP2_64[(ni & 63) as usize];
    f64::from_bits((t.to_bits() as i64).wrapping_add((ni >> 6) << 52) as u64) * p
}

/// 2^(j/64), j = 0..63, correctly rounded.
const EXP2_64: [f64; 64] = [
    1.0, 1.0108892860517005, 1.0218971486541166, 1.0330248790212284,
    1.0442737824274138, 1.0556451783605572, 1.0671404006768237, 1.0787607977571199,
    1.0905077326652577, 1.102382583307841, 1.1143867425958924, 1.1265216186082418,
    1.1387886347566916, 1.1511892299529827, 1.1637248587775775, 1.1763969916502812,
    1.189207115002721, 1.202156731452703, 1.215247359980469, 1.22848053610687,
    1.241857812073484, 1.255380757024691, 1.2690509571917332, 1.2828700160787783,
    1.2968395546510096, 1.3109612115247644, 1.3252366431597413, 1.339667524053303,
    1.3542555469368927, 1.3690024229745905, 1.383909881963832, 1.3989796725383112,
    std::f64::consts::SQRT_2, 1.42961333839197, 1.4451808069770467, 1.460917794180647,
    1.4768261459394993, 1.4929077282912648, 1.5091644275934228, 1.5255981507445384,
    1.5422108254079407, 1.559004400237837, 1.5759808451078865, 1.593142151342267,
    1.6104903319492543, 1.6280274218573478, 1.645755478153965, 1.6636765803267364,
    1.681792830507429, 1.7001063537185235, 1.718619298122478, 1.7373338352737062,
    1.7562521603732995, 1.7753764925265212, 1.7947090750031072, 1.8142521755003989,
    1.8340080864093424, 1.8539791250833855, 1.8741676341103, 1.8945759815869656,
    1.9152065613971474, 1.9360617934922943, 1.9571441241754002, 1.978456026387951,
];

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
        assert!(worst < 1e-15, "relative error {worst:e}");
        assert_eq!(super::exp_fast(0.0), 1.0);
        assert!(super::exp_fast(-800.0) >= 0.0 && super::exp_fast(-800.0) < 1e-300);
    }
}
