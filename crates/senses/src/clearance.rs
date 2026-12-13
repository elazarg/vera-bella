//! Fast sight-line query for perception: the same sampled model as `Terrain::sight` (same sample
//! points, ground and vegetation test, wall rule), accelerated by core's block maxima
//! (`Terrain::sight_run`, the index `Terrain::sight` uses too).
//!
//! A run of samples whose chord lies wholly above the highest ground node and vegetation top of
//! every block it can touch cannot be blocked by the ground nor lie inside vegetation, so it is
//! skipped without sampling. The remaining samples use a bilinear lookup equivalent to
//! `Terrain::ground` (truncating casts instead of `floor`, which is a libm call on baseline
//! x86-64). The march also stops as soon as the optical depth makes the line unusable.
use rb_core::geom::seg_intersect;
use rb_core::terrain::Terrain;
use rb_core::V3;

/// Bounded per-observer memo of exact terrain rays used for group and event observations.
/// It has no track state. Smoke is tested live by the caller.
#[derive(Debug, Default, Clone)]
pub(crate) struct RayMemo {
    eye: V3,
    entries: Vec<Option<RayEntry>>,
}

#[derive(Debug, Clone, Copy)]
struct RayEntry {
    end: V3,
    tau: Option<f64>,
}

impl RayMemo {
    pub(crate) fn clear(&mut self) { self.entries.fill(None); }

    pub(crate) fn trace(&mut self, eye: V3, target: usize, end: V3, compute: impl FnOnce() -> Option<f64>) -> Option<f64> {
        const SLOTS: usize = 128;
        if self.eye != eye {
            self.eye = eye;
            self.clear();
        }
        if self.entries.is_empty() { self.entries.resize(SLOTS, None); }
        let entry = &mut self.entries[target % SLOTS];
        if let Some(ray) = entry.filter(|ray| ray.end == end) { return ray.tau }
        let tau = compute();
        *entry = Some(RayEntry { end, tau });
        tau
    }
}

#[derive(Debug, Default)]
pub(crate) struct Clearance {
    nx: usize,
    ny: usize,
    cell_m: f64,
    /// Highest ground node or vegetation top (with nonzero extinction) of the whole map.
    global: f64,
    inv_cell: f64,
    max_fx: f64,
    max_fy: f64,
}

impl Clearance {
    pub fn invalidate(&mut self) { self.nx = 0; }

    /// Derive the map constants for `t` (a no-op when they are current). Call before `sight`;
    /// `sight` itself only reads, so one `Clearance` serves every thread of a perception call.
    pub fn prepare(&mut self, t: &Terrain) {
        if self.nx == t.nx && self.ny == t.ny && self.cell_m == t.cell_m { return }
        self.nx = t.nx;
        self.ny = t.ny;
        self.cell_m = t.cell_m;
        self.inv_cell = 1.0 / t.cell_m;
        self.max_fx = (t.nx - 1) as f64;
        self.max_fy = (t.ny - 1) as f64;
        let mut global = f64::NEG_INFINITY;
        for k in 0..t.nx * t.ny {
            let g = t.height_m[k] as f64;
            let veg = if t.veg_extinction[k] > 0.0 { g + t.veg_height_m[k] as f64 } else { g };
            global = global.max(veg.max(g));
        }
        self.global = global;
    }

    /// All raster cells are below this height, including any vegetation that attenuates sight.
    pub(crate) fn above_raster(&self, height: f64) -> bool {
        height > self.global + 1e-6
    }

    /// Sight line a→b: `None` if ground or an opaque wall blocks it, or if its transmittance is
    /// at or below `min_tau`; otherwise the transmittance (as `Terrain::sight`).
    pub fn sight(&self, t: &Terrain, a: V3, b: V3, min_tau: f64) -> Option<f64> {
        if t.nx < 2 || t.ny < 2 {
            let s = t.sight(a, b);
            return (!s.blocked && s.transmittance > min_tau).then_some(s.transmittance);
        }
        assert!(self.nx == t.nx && self.ny == t.ny && self.cell_m == t.cell_m, "Clearance::prepare not called for this map");
        let max_depth = -min_tau.max(1e-300).ln();
        let (a2, b2) = (a.xy(), b.xy());
        let mut depth = 0.0;
        let dir = (b2 - a2).norm();
        // Walls first: an opaque crossing ends the query at once.
        let opaque = t.any_wall_crossing(a2, b2, |_, w| {
            if let Some((s, u)) = seg_intersect(a2, b2, w.a, w.b) {
                let z = a.z + (b.z - a.z) * s;
                let g = t.ground(w.a.lerp(w.b, u));
                let top = g + w.height_m;
                if z < top {
                    // Through a loophole the wall is no obstacle (docs/36 §10; as Terrain::sight).
                    if !t.loopholes.is_empty() && t.loopholes.iter().any(|l| l.passes(w, a2, b2, u, z, g)) { return false }
                    if w.material.opaque() { return true }
                    depth += w.material.optical_depth_per_m() * w.path_m(dir); // as Terrain::sight
                }
            }
            false
        });
        if opaque || t.roof_block(a, b) { return None }
        if depth >= max_depth { return None }
        // Excavations: walls, floor, parapet and roof of a cut (exact; nothing to do without any).
        if t.cut_block(a, b).is_some() { return None }
        if a.z.min(b.z) > self.global + 1e-6 { return Some((-depth).exp()) }
        let len = a2.dist(b2);
        let step = (t.cell_m * 0.5).max(0.5);
        let n = ((len / step).ceil() as usize).max(1);
        let seg = len / n as f64;
        let inv_n = 1.0 / n as f64;
        let (nx, h, vh, vk) = (t.nx, &t.height_m, &t.veg_height_m, &t.veg_extinction);
        let runs = t.sight_runs(a, b, n);
        let mut s0 = 1;
        while s0 < n {
            // Samples s0..s1; skipped when provably clear (core block maxima).
            let (s1, clear) = runs.run(s0);
            if !clear {
                for s in s0..s1 {
                    let p = a.lerp(b, s as f64 * inv_n);
                    // Bilinear ground, as Terrain::ground.
                    let fx = (p.x * self.inv_cell).clamp(0.0, self.max_fx);
                    let fy = (p.y * self.inv_cell).clamp(0.0, self.max_fy);
                    let (ci, cj) = (fx as usize, fy as usize);
                    let i = ci.min(nx - 2);
                    let j = cj.min(self.ny - 2);
                    let (tx, ty) = (fx - i as f64, fy - j as f64);
                    let k = j * nx + i;
                    let h0 = h[k] as f64 * (1.0 - tx) + h[k + 1] as f64 * tx;
                    let h1 = h[k + nx] as f64 * (1.0 - tx) + h[k + nx + 1] as f64 * tx;
                    let g = h0 * (1.0 - ty) + h1 * ty;
                    if p.z < g && !t.cut_air(p) { return None }
                    let kv = cj * nx + ci;
                    let ext = vk[kv];
                    if ext > 0.0 && p.z < g + vh[kv] as f64 {
                        depth += ext as f64 * seg;
                        if depth >= max_depth { return None }
                    }
                }
            }
            s0 = s1;
        }
        Some((-depth).exp())
    }
}
