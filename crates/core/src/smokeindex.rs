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
    /// Each cloud's 3-sigma square (x0, x1, y0, y1), the bounds `SmokeCloud::misses_box` tests,
    /// computed with the same arithmetic. Contiguous, so the box scan over a plume of hundreds of
    /// puffs reads 32 bytes per cloud instead of the whole record.
    pub boxes: Vec<[f64; 4]>,
    /// Union of the clouds' 3-sigma squares (x0, y0, x1, y1): a line whose bounding box misses
    /// it misses every cloud (`SmokeCloud::misses_box`), so its transmittance is exactly 1.
    pub bbox: (f64, f64, f64, f64),
}

impl World {
    /// (Re)build `ix` for the current clouds and terrain.
    pub fn index_smoke(&self, ix: &mut SmokeIndex) {
        ix.grounds.clear();
        ix.grounds.extend(self.smoke.iter().map(|c| self.terrain.ground(c.pos)));
        ix.boxes.clear();
        ix.boxes.extend(self.smoke.iter().map(|c| { let m = 3.0 * c.sigma_m; [c.pos.x - m, c.pos.x + m, c.pos.y - m, c.pos.y + m] }));
        ix.bbox = self.smoke.iter().fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |b, c| {
            let m = 3.0 * c.sigma_m;
            (b.0.min(c.pos.x - m), b.1.min(c.pos.y - m), b.2.max(c.pos.x + m), b.3.max(c.pos.y + m))
        });
    }

    /// `smoke_transmittance` with `ix` from [`World::index_smoke`] this tick (falls back to the
    /// plain query if stale). The sum stops once the optical depth exceeds `stop_depth` (the
    /// result is then some value below `exp(-stop_depth)`); with `f64::INFINITY` it has the
    /// same bits as `smoke_transmittance`.
    pub fn smoke_transmittance_on(&self, a: V3, b: V3, ix: &SmokeIndex, stop_depth: f64) -> f64 {
        if self.smoke.is_empty() { return 1.0 }
        if ix.grounds.len() != self.smoke.len() || ix.boxes.len() != self.smoke.len() { return self.smoke_transmittance(a, b) }
        // Same test as `misses_box`, against the union of the boxes (exact: depth stays 0).
        let bb = ix.bbox;
        let (x0, x1, y0, y1) = (a.x.min(b.x), a.x.max(b.x), a.y.min(b.y), a.y.max(b.y));
        if bb.2 < x0 || bb.0 > x1 || bb.3 < y0 || bb.1 > y1 { return 1.0 }
        let mut depth = 0.0;
        // `misses_box` per cloud, on the precomputed boxes and the segment's box hoisted out of
        // the loop (same comparisons, same order of accumulation: same bits). Blocks of 16
        // consecutive puffs with a union box were tried and cost more: a queried line crosses
        // most of the plume (docs/05-performance.md §10).
        for (i, q) in ix.boxes.iter().enumerate() {
            if q[1] < x0 || q[0] > x1 || q[3] < y0 || q[2] > y1 { continue }
            depth += self.smoke[i].depth_along(a, b, ix.grounds[i]);
            if depth > stop_depth { break }
        }
        (-depth).exp()
    }
}

// Test: rb-effects smoke_tests::indexed_smoke_sum_is_bit_identical (needs a World).
