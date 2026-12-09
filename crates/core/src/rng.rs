//! Counter-based random streams (P7). A stream is keyed by (seed, tags...), so draws do not
//! depend on iteration order and runs that differ in one parameter share unrelated draws
//! (common random numbers).

#[inline]
pub fn mix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Well-known stream tags. Systems should use their own tag so they never share draws.
pub mod tag {
    pub const PERCEPTION: u64 = 1;
    pub const BALLISTICS: u64 = 2;
    pub const WOUNDS: u64 = 3;
    pub const COMMS: u64 = 4;
    pub const NERVE: u64 = 5;
    pub const DOCTRINE: u64 = 6;
    pub const MOVEMENT: u64 = 7;
    pub const SETUP: u64 = 8;
    pub const FIDELITY: u64 = 9;
    pub const ARBITRATION: u64 = 10;
    /// Vehicles (docs/14): their fire, armour and crews.
    pub const PLATFORM: u64 = 11;
}

#[derive(Clone, Debug)]
pub struct Rng { key: u64, ctr: u64 }

impl Rng {
    /// A stream for (seed, tags). Typical tags: system tag, entity id, tick or event index.
    pub fn stream(seed: u64, tags: &[u64]) -> Rng {
        let mut k = mix64(seed);
        for &t in tags { k = mix64(k ^ t.wrapping_mul(0xD6E8_FEB8_6659_FD93)); }
        Rng { key: k, ctr: 0 }
    }
    /// Derive a sub-stream.
    pub fn fork(&self, tag: u64) -> Rng { Rng { key: mix64(self.key ^ mix64(tag ^ 0xA5A5)), ctr: 0 } }
    pub fn u64(&mut self) -> u64 { self.ctr += 1; mix64(self.key ^ mix64(self.ctr)) }
    /// Uniform in [0,1).
    pub fn f64(&mut self) -> f64 { (self.u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64) }
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.f64() }
    pub fn chance(&mut self, p: f64) -> bool { self.f64() < p }
    pub fn below(&mut self, n: usize) -> usize { (self.f64() * n as f64) as usize % n.max(1) }
    /// Standard normal (Box-Muller).
    pub fn normal(&mut self) -> f64 {
        let u1 = self.f64().max(1e-300); let u2 = self.f64();
        (-2.0 * u1.ln()).sqrt() * (std::f64::consts::TAU * u2).cos()
    }
    pub fn gauss(&mut self, mean: f64, sd: f64) -> f64 { mean + sd * self.normal() }
    /// Exponential with given rate.
    pub fn exp(&mut self, rate: f64) -> f64 { -(1.0 - self.f64()).ln() / rate }
    /// Probability that an event with hazard `rate` (1/s) occurs within dt seconds.
    pub fn hazard(&mut self, rate: f64, dt: f64) -> bool { self.chance(1.0 - (-rate * dt).exp()) }
}
