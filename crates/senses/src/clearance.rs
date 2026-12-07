//! Conservative "provably clear" test for sight lines, used to skip `Terrain::sight` sampling
//! where the line passes well above everything. Exact with respect to `Terrain::sight`: it only
//! answers "clear, transmittance 1" when no sample of `Terrain::sight` could be blocked by the
//! ground or fall inside vegetation and no wall crosses the line; otherwise the caller falls back
//! to the full query.
use rb_core::geom::seg_intersect;
use rb_core::terrain::Terrain;
use rb_core::{V2, V3};

/// Cells per block side.
const B: usize = 16;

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

    fn block_of(&self, p: V2) -> (usize, usize) {
        // Saturating casts: negative -> 0, as Terrain's own clamping.
        let i = ((p.x * self.inv_cell) as usize).min(self.nx - 1);
        let j = ((p.y * self.inv_cell) as usize).min(self.ny - 1);
        ((i / B).min(self.bx - 1), (j / B).min(self.by - 1))
    }
    fn top_at(&self, b: (usize, usize)) -> f64 { self.top[b.1 * self.bx + b.0] }

    /// True if the line a→b is certainly unobstructed with transmittance 1.
    pub fn clear(&mut self, t: &Terrain, a: V3, b: V3) -> bool {
        self.ensure(t);
        let no_walls = || !t.walls.iter().any(|w| seg_intersect(a.xy(), b.xy(), w.a, w.b).is_some());
        if a.z.min(b.z) > self.global + 1e-6 { return no_walls() }
        let len = a.xy().dist(b.xy());
        let step = (B as f64 * t.cell_m * 0.5).max(1.0);
        let n = ((len / step).ceil() as usize).max(1);
        let mut p0 = a;
        let mut b0 = self.block_of(a.xy());
        for s in 1..=n {
            let p1 = a.lerp(b, s as f64 / n as f64);
            let b1 = self.block_of(p1.xy());
            let zmin = p0.z.min(p1.z);
            let m = self.top_at(b0).max(self.top_at(b1)).max(self.top_at((b0.0, b1.1))).max(self.top_at((b1.0, b0.1)));
            // Small margin for float differences with the sampled query.
            if zmin <= m + 1e-6 { return false }
            p0 = p1;
            b0 = b1;
        }
        no_walls()
    }
}
