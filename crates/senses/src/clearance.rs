//! Fast sight-line query for perception: the same sampled model as `Terrain::sight` (same sample
//! points, ground and vegetation test, wall rule), accelerated by a coarse grid of block maxima.
//!
//! A run of samples whose chord lies wholly above the highest ground node and vegetation top of
//! every block it can touch cannot be blocked by the ground nor lie inside vegetation, so it is
//! skipped without sampling. The remaining samples use a bilinear lookup equivalent to
//! `Terrain::ground` (truncating casts instead of `floor`, which is a libm call on baseline
//! x86-64). The march also stops as soon as the optical depth makes the line unusable.
use rb_core::geom::seg_intersect;
use rb_core::terrain::Terrain;
use rb_core::V3;

/// Cells per block side (5 m cells: 40 m blocks).
const B: usize = 8;

#[derive(Debug, Default)]
pub(crate) struct Clearance {
    nx: usize,
    ny: usize,
    cell_m: f64,
    bx: usize,
    by: usize,
    /// Per block: max of ground node heights (including the next node row/column, which
    /// bilinear interpolation inside the block may touch) and of ground+vegetation top
    /// where the vegetation has nonzero extinction.
    top: Vec<f64>,
    /// Max over all blocks.
    global: f64,
    inv_cell: f64,
    max_fx: f64,
    max_fy: f64,
}

impl Clearance {
    pub fn invalidate(&mut self) { self.nx = 0; }

    fn ensure(&mut self, t: &Terrain) {
        if self.nx == t.nx && self.ny == t.ny && self.cell_m == t.cell_m { return }
        self.nx = t.nx;
        self.ny = t.ny;
        self.cell_m = t.cell_m;
        self.bx = t.nx.div_ceil(B).max(1);
        self.by = t.ny.div_ceil(B).max(1);
        self.inv_cell = 1.0 / t.cell_m;
        self.max_fx = (t.nx - 1) as f64;
        self.max_fy = (t.ny - 1) as f64;
        self.top = vec![f64::NEG_INFINITY; self.bx * self.by];
        for j in 0..t.ny {
            for i in 0..t.nx {
                let k = j * t.nx + i;
                let g = t.height_m[k] as f64;
                let veg = if t.veg_extinction[k] > 0.0 { g + t.veg_height_m[k] as f64 } else { g };
                // A node influences the block containing it and the blocks to its west/south
                // (as the +1 node of their last cell). Vegetation of cell (i,j) belongs to its block.
                let (bi, bj) = (i / B, j / B);
                let mut put = |bi: usize, bj: usize, v: f64| {
                    let e = &mut self.top[bj.min(self.by - 1) * self.bx + bi.min(self.bx - 1)];
                    if v > *e { *e = v; }
                };
                put(bi, bj, veg.max(g));
                if i % B == 0 && bi > 0 { put(bi - 1, bj, g); }
                if j % B == 0 && bj > 0 { put(bi, bj - 1, g); }
                if i % B == 0 && j % B == 0 && bi > 0 && bj > 0 { put(bi - 1, bj - 1, g); }
            }
        }
        self.global = self.top.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    }

    #[inline]
    fn block_of(&self, x: f64, y: f64) -> (usize, usize) {
        // Saturating casts: negative -> 0, as Terrain's own clamping.
        let i = ((x * self.inv_cell) as usize).min(self.nx - 1);
        let j = ((y * self.inv_cell) as usize).min(self.ny - 1);
        ((i / B).min(self.bx - 1), (j / B).min(self.by - 1))
    }
    #[inline]
    fn top_at(&self, b: (usize, usize)) -> f64 { self.top[b.1 * self.bx + b.0] }

    /// Sight line a→b: `None` if ground or an opaque wall blocks it, or if its transmittance is
    /// at or below `min_tau`; otherwise the transmittance (as `Terrain::sight`).
    pub fn sight(&mut self, t: &Terrain, a: V3, b: V3, min_tau: f64) -> Option<f64> {
        if t.nx < 2 || t.ny < 2 {
            let s = t.sight(a, b);
            return (!s.blocked && s.transmittance > min_tau).then_some(s.transmittance);
        }
        self.ensure(t);
        let max_depth = -min_tau.max(1e-300).ln();
        let (a2, b2) = (a.xy(), b.xy());
        let mut depth = 0.0;
        // Walls first: an opaque crossing ends the query at once.
        let opaque = t.any_wall_crossing(a2, b2, |_, w| {
            if let Some((s, u)) = seg_intersect(a2, b2, w.a, w.b) {
                let z = a.z + (b.z - a.z) * s;
                let top = t.ground(w.a.lerp(w.b, u)) + w.height_m;
                if z < top {
                    if w.material.opaque() { return true }
                    depth += w.material.optical_depth_per_m() * w.thickness_m; // as Terrain::sight
                }
            }
            false
        });
        if opaque { return None }
        if depth >= max_depth { return None }
        // Excavations: walls, floor, parapet and roof of a cut (exact; nothing to do without any).
        if t.cut_block(a, b).is_some() { return None }
        if a.z.min(b.z) > self.global + 1e-6 { return Some((-depth).exp()) }
        let len = a2.dist(b2);
        let step = (t.cell_m * 0.5).max(0.5);
        let n = ((len / step).ceil() as usize).max(1);
        let seg = len / n as f64;
        let inv_n = 1.0 / n as f64;
        // Samples per run: the run's chord is at most half a block long, so it touches at most
        // the 2x2 blocks spanned by its end blocks.
        let run = (((B as f64 * t.cell_m * 0.5) / seg.max(1e-9)) as usize).max(1);
        let (nx, h, vh, vk) = (t.nx, &t.height_m, &t.veg_height_m, &t.veg_extinction);
        let mut s0 = 1;
        while s0 < n {
            let s1 = (s0 + run).min(n); // samples s0..s1
            let p0 = a.lerp(b, s0 as f64 * inv_n);
            let p1 = a.lerp(b, (s1 - 1) as f64 * inv_n);
            let (b0, b1) = (self.block_of(p0.x, p0.y), self.block_of(p1.x, p1.y));
            let m = self.top_at(b0).max(self.top_at(b1)).max(self.top_at((b0.0, b1.1))).max(self.top_at((b1.0, b0.1)));
            if p0.z.min(p1.z) <= m + 1e-6 {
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
