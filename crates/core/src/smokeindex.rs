//! Per-tick cache for many smoke-transmittance queries (performance only).
//!
//! `World::smoke_transmittance` looks up the ground under every cloud on every query. A caller
//! making many queries per tick (perception, ~10^5-10^6 per minute with a plume of a few hundred
//! puffs) builds a [`SmokeIndex`] once per tick with `World::index_smoke` and queries with
//! `World::smoke_transmittance_on`: same clouds, same order of accumulation, same bits.
//! Valid while the clouds are unchanged (in the kernel: one tick); a change in cloud count is
//! detected and falls back to the plain query, a cloud moved in place is not.
//!
//! A spatial grid of clouds was tried (candidates in ascending index, exact) and was slower on
//! Lanzerath: the puffs of a plume are compact and the queried lines cross it, so nearly every
//! cloud is a candidate anyway (docs/05-performance.md).
use crate::geom::V3;
use crate::world::World;

#[derive(Clone, Debug, Default)]
pub struct SmokeIndex {
    /// Ground height under each cloud.
    pub grounds: Vec<f64>,
}

impl World {
    /// (Re)build `ix` for the current clouds and terrain.
    pub fn index_smoke(&self, ix: &mut SmokeIndex) {
        ix.grounds.clear();
        ix.grounds.extend(self.smoke.iter().map(|c| self.terrain.ground(c.pos)));
    }

    /// `smoke_transmittance` with `ix` from [`World::index_smoke`] this tick (falls back to the
    /// plain query if stale). The sum stops once the optical depth exceeds `stop_depth` (the
    /// result is then some value below `exp(-stop_depth)`); with `f64::INFINITY` it has the
    /// same bits as `smoke_transmittance`.
    pub fn smoke_transmittance_on(&self, a: V3, b: V3, ix: &SmokeIndex, stop_depth: f64) -> f64 {
        if self.smoke.is_empty() { return 1.0 }
        if ix.grounds.len() != self.smoke.len() { return self.smoke_transmittance(a, b) }
        let mut depth = 0.0;
        for (c, &g) in self.smoke.iter().zip(&ix.grounds) {
            if c.misses_box(a, b) { continue }
            depth += c.depth_along(a, b, g);
            if depth > stop_depth { break }
        }
        (-depth).exp()
    }
}

// Test: rb-effects smoke_tests::indexed_smoke_sum_is_bit_identical (needs a World).
