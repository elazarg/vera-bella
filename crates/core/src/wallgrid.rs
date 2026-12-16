//! Spatial index of terrain walls: a uniform grid of wall indices (performance only).
//!
//! Every query returns a *superset* of the walls that can satisfy a distance or crossing test,
//! in ascending wall index, so a caller that loops over the candidates instead of over
//! `Terrain::walls` gets bit-identical results (same walls, same order of floating-point
//! accumulation, same tie-breaking).
//!
//! The index is built by `Terrain::index_walls` (the kernel calls it in `Sim::new`). It is
//! valid only while `walls` is unchanged; a change in wall count is detected and the queries
//! fall back to all walls, but a wall moved in place after indexing is not: change walls through
//! the mutation API (`Terrain::add_wall` etc.), which re-indexes, or call `index_walls`.
use crate::geom::V2;
use crate::terrain::{Terrain, Wall};
use std::cell::Cell;

/// Grid cell, m. Walls are tens to hundreds of metres long; queries are 1–40 m radii or
/// sight lines.
const CELL_M: f64 = 25.0;

#[derive(Clone, Debug, Default)]
pub struct WallGrid {
    /// Number of walls indexed (validity check).
    n: usize,
    x0: f64,
    y0: f64,
    inv: f64,
    nx: usize,
    ny: usize,
    /// CSR: cell c holds ids[start[c]..start[c + 1]], ascending.
    start: Vec<u32>,
    ids: Vec<u32>,
    /// Largest half thickness of any wall, m.
    pub max_half_thickness_m: f64,
    /// Is any wall one a man cannot climb (`Wall::climb_s` None)?
    pub unclimbable: bool,
    /// Per wall: bounding box (min x, min y, max x, max y), widened by 1 µm.
    bb: Vec<[f64; 4]>,
    /// Ground and vegetation tops per block of cells, for skipping sight-line samples.
    blocks: BlockTops,
    /// A number unique to this build of the index (0: none built): the walls are unchanged
    /// while it is (every change to them reindexes; `Terrain::walls_gen`).
    gen: u64,
}

/// Builds of a wall index so far (`WallGrid::gen`).
static GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Per block of BLOCK x BLOCK cells: the highest ground node the bilinear ground of any point in
/// it can use (its own nodes and the next row/column), and the highest vegetation top where the
/// vegetation has nonzero extinction (as `rb_senses` Clearance).
#[derive(Clone, Debug, Default)]
struct BlockTops { nx: usize, ny: usize, cell_m: f64, bx: usize, by: usize, inv_cell: f64, top: std::sync::Arc<[f64]> }
const BLOCK: usize = 8;

impl BlockTops {
    fn build(t: &Terrain) -> BlockTops {
        if t.nx < 2 || t.ny < 2 || t.height_m.len() != t.nx * t.ny { return BlockTops::default() }
        let (bx, by) = (t.nx.div_ceil(BLOCK).max(1), t.ny.div_ceil(BLOCK).max(1));
        let mut top = vec![f64::NEG_INFINITY; bx * by];
        for j in 0..t.ny {
            for i in 0..t.nx {
                let k = j * t.nx + i;
                let g = t.height_m[k] as f64;
                let veg = if t.veg_extinction[k] > 0.0 { g + t.veg_height_m[k] as f64 } else { g };
                let (bi, bj) = (i / BLOCK, j / BLOCK);
                let mut put = |bi: usize, bj: usize, v: f64| { let e = &mut top[bj.min(by - 1) * bx + bi.min(bx - 1)]; if v > *e { *e = v; } };
                put(bi, bj, veg.max(g));
                if i % BLOCK == 0 && bi > 0 { put(bi - 1, bj, g); }
                if j % BLOCK == 0 && bj > 0 { put(bi, bj - 1, g); }
                if i % BLOCK == 0 && j % BLOCK == 0 && bi > 0 && bj > 0 { put(bi - 1, bj - 1, g); }
            }
        }
        BlockTops { nx: t.nx, ny: t.ny, cell_m: t.cell_m, bx, by, inv_cell: 1.0 / t.cell_m, top: top.into() }
    }
    fn valid(&self, t: &Terrain) -> bool { !self.top.is_empty() && self.nx == t.nx && self.ny == t.ny && self.cell_m == t.cell_m }
    #[inline]
    fn block_of(&self, x: f64, y: f64) -> (usize, usize) {
        let i = ((x * self.inv_cell).max(0.0) as usize).min(self.nx - 1);
        let j = ((y * self.inv_cell).max(0.0) as usize).min(self.ny - 1);
        ((i / BLOCK).min(self.bx - 1), (j / BLOCK).min(self.by - 1))
    }
    #[inline]
    fn top_at(&self, b: (usize, usize)) -> f64 { self.top[b.1 * self.bx + b.0] }
}

/// Up to this many walls, segment queries scan all walls with a bounding-box test instead of
/// walking the grid (cheaper for the few dozen walls of a platoon field).
const LINEAR_SEGMENT_MAX: usize = 256;

thread_local! {
    static SCRATCH: Cell<Vec<u32>> = const { Cell::new(Vec::new()) };
    static BITS: Cell<Vec<u64>> = const { Cell::new(Vec::new()) };
}

/// Union of the cells' id lists, ascending and without duplicates, into `out` (a bitset over
/// wall indices: no sort).
fn gather(g: &WallGrid, cells: impl Iterator<Item = usize>, out: &mut Vec<u32>) {
    out.clear();
    let mut bits = BITS.take();
    bits.clear();
    bits.resize(g.n.div_ceil(64), 0);
    for c in cells {
        for &i in &g.ids[g.start[c] as usize..g.start[c + 1] as usize] { bits[(i >> 6) as usize] |= 1u64 << (i & 63); }
    }
    for (k, w) in bits.iter().enumerate() {
        let mut w = *w;
        while w != 0 { out.push((k as u32) << 6 | w.trailing_zeros()); w &= w - 1; }
    }
    BITS.set(bits);
}

impl WallGrid {
    pub fn build(walls: &[Wall]) -> WallGrid {
        if walls.is_empty() { return WallGrid::default() }
        let (mut lo, mut hi) = (V2::new(f64::INFINITY, f64::INFINITY), V2::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
        for w in walls {
            for p in [w.a, w.b] { lo = V2::new(lo.x.min(p.x), lo.y.min(p.y)); hi = V2::new(hi.x.max(p.x), hi.y.max(p.y)); }
        }
        let inv = 1.0 / CELL_M;
        let nx = (((hi.x - lo.x) * inv) as usize + 1).min(4096);
        let ny = (((hi.y - lo.y) * inv) as usize + 1).min(4096);
        let mut g = WallGrid { n: walls.len(), x0: lo.x, y0: lo.y, inv, nx, ny, start: vec![0; nx * ny + 1], ids: vec![], max_half_thickness_m: 0.0, unclimbable: false, bb: vec![], blocks: BlockTops::default(), gen: GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1 };
        const EPS: f64 = 1e-6;
        g.bb = walls.iter().map(|w| [w.a.x.min(w.b.x) - EPS, w.a.y.min(w.b.y) - EPS, w.a.x.max(w.b.x) + EPS, w.a.y.max(w.b.y) + EPS]).collect();
        let mut cells: Vec<Vec<u32>> = vec![vec![]; nx * ny];
        for (i, w) in walls.iter().enumerate() {
            g.max_half_thickness_m = g.max_half_thickness_m.max(0.5 * w.thickness_m);
            g.unclimbable |= w.climb_s().is_none();
            let (wl, wh) = (V2::new(w.a.x.min(w.b.x), w.a.y.min(w.b.y)), V2::new(w.a.x.max(w.b.x), w.a.y.max(w.b.y)));
            let (i0, j0, i1, j1) = g.cell_range(wl, wh);
            for j in j0..=j1 { for k in i0..=i1 { cells[j * nx + k].push(i as u32); } }
        }
        for (c, v) in cells.iter().enumerate() { g.start[c + 1] = g.start[c] + v.len() as u32; g.ids.extend_from_slice(v); }
        g
    }

    fn ci(&self, x: f64) -> usize { (((x - self.x0) * self.inv).max(0.0) as usize).min(self.nx - 1) }
    fn cj(&self, y: f64) -> usize { (((y - self.y0) * self.inv).max(0.0) as usize).min(self.ny - 1) }
    fn cell_range(&self, lo: V2, hi: V2) -> (usize, usize, usize, usize) { (self.ci(lo.x), self.cj(lo.y), self.ci(hi.x), self.cj(hi.y)) }

    fn valid(&self, walls: &[Wall]) -> bool { self.n == walls.len() && self.n > 0 }

    /// Candidate walls for anything inside the box [lo, hi], ascending, into `out`.
    fn collect_box(&self, lo: V2, hi: V2, out: &mut Vec<u32>) {
        let (i0, j0, i1, j1) = self.cell_range(lo, hi);
        if i0 == i1 && j0 == j1 {
            let c = j0 * self.nx + i0;
            out.clear();
            out.extend_from_slice(&self.ids[self.start[c] as usize..self.start[c + 1] as usize]);
            return;
        }
        let nx = self.nx;
        gather(self, (j0..=j1).flat_map(|j| (i0..=i1).map(move |k| j * nx + k)), out);
    }

    /// Candidate walls within `r` of a segment a→b, ascending, into `out` (`r` < `CELL_M`): the
    /// rows within `r` of its y extent, each the cells of the segment's x extent over that row
    /// widened by `r`, then by one cell.
    fn collect_segment_r(&self, a: V2, b: V2, r: f64, out: &mut Vec<u32>) {
        let (j0, j1) = (self.cj(a.y.min(b.y) - r), self.cj(a.y.max(b.y) + r));
        let (xlo, xhi) = (a.x.min(b.x), a.x.max(b.x));
        let dy = b.y - a.y;
        let rows = (j0..=j1).flat_map(|j| {
            let (ylo, yhi) = (self.y0 + j as f64 / self.inv - r, self.y0 + (j + 1) as f64 / self.inv + r);
            let (mut x0, mut x1) = (xlo, xhi);
            if dy.abs() > 1e-9 {
                let ta = ((ylo - a.y) / dy).clamp(0.0, 1.0);
                let tb = ((yhi - a.y) / dy).clamp(0.0, 1.0);
                let (p, q) = (a.x + (b.x - a.x) * ta, a.x + (b.x - a.x) * tb);
                x0 = p.min(q); x1 = p.max(q);
            }
            let (i0, i1) = (self.ci(x0 - r).saturating_sub(1), (self.ci(x1 + r) + 1).min(self.nx - 1));
            let nx = self.nx;
            (i0..=i1).map(move |k| j * nx + k)
        });
        gather(self, rows, out);
    }

    /// Candidate walls a segment a→b can cross, ascending, into `out`: for each grid row the
    /// segment spans, the cells between its x extent in that row, widened by one cell.
    fn collect_segment(&self, a: V2, b: V2, out: &mut Vec<u32>) {
        let (j0, j1) = (self.cj(a.y.min(b.y)), self.cj(a.y.max(b.y)));
        let (xlo, xhi) = (a.x.min(b.x), a.x.max(b.x));
        let dy = b.y - a.y;
        let rows = (j0..=j1).flat_map(|j| {
            // x extent of the segment inside row j (whole extent when nearly horizontal).
            let (ylo, yhi) = (self.y0 + j as f64 / self.inv, self.y0 + (j + 1) as f64 / self.inv);
            let (mut x0, mut x1) = (xlo, xhi);
            if dy.abs() > 1e-9 {
                let ta = ((ylo - a.y) / dy).clamp(0.0, 1.0);
                let tb = ((yhi - a.y) / dy).clamp(0.0, 1.0);
                let (p, q) = (a.x + (b.x - a.x) * ta, a.x + (b.x - a.x) * tb);
                x0 = p.min(q); x1 = p.max(q);
            }
            let (i0, i1) = (self.ci(x0).saturating_sub(1), (self.ci(x1) + 1).min(self.nx - 1));
            let nx = self.nx;
            (i0..=i1).map(move |k| j * nx + k)
        });
        gather(self, rows, out);
    }
}

impl Terrain {
    /// (Re)build the wall index. Call after changing `walls` (the kernel does at start).
    pub fn index_walls(&mut self) { let bt = BlockTops::build(self); self.wall_grid = WallGrid::build(&self.walls); self.wall_grid.blocks = bt; }
    /// Build an index for personal features on the same fixed ground.
    pub(crate) fn index_personal_walls(&mut self, source: &Terrain) {
        self.wall_grid = WallGrid::build(&self.walls);
        self.wall_grid.blocks = source.wall_grid.blocks.clone();
    }
    /// Re-index the walls after they changed, keeping the ground and vegetation tops (the
    /// mutation API, `Terrain::mutate`, calls it).
    /// The build of the wall index the walls are under now: the same number means the same
    /// walls (0 when none is built). Cheaper than `version`, which also moves with every
    /// trench dug or obstacle placed.
    pub fn walls_gen(&self) -> u64 { if self.wall_grid.valid(&self.walls) { self.wall_grid.gen } else { 0 } }
    pub fn reindex_walls(&mut self) { let bt = std::mem::take(&mut self.wall_grid.blocks); self.wall_grid = WallGrid::build(&self.walls); self.wall_grid.blocks = bt; }

    /// For a sampled march along a→b (sample s of n at t = s/n, s in 1..n): the end (exclusive)
    /// of the run of samples starting at `s`, and whether every sample in it is provably above
    /// the ground and the top of any vegetation it can touch (so it can neither be blocked by
    /// the ground nor gather optical depth). Runs are at most half a block long, so they touch
    /// at most the 2 x 2 blocks spanned by their end samples. Without a valid index: (n, false).
    pub fn sight_run(&self, a: crate::geom::V3, b: crate::geom::V3, s: usize, n: usize) -> (usize, bool) {
        self.sight_runs(a, b, n).run(s)
    }

    /// `sight_run` for many runs of one march: the per-line setup (length, run size, index
    /// check) done once.
    #[inline]
    pub fn sight_runs(&self, a: crate::geom::V3, b: crate::geom::V3, n: usize) -> SightRuns<'_> {
        let bt = &self.wall_grid.blocks;
        let valid = bt.valid(self);
        let run = if valid {
            let seg = a.xy().dist(b.xy()) / n as f64;
            (((BLOCK as f64 * self.cell_m * 0.5) / seg.max(1e-9)) as usize).max(1)
        } else { n };
        SightRuns { bt, a, b, n, run, valid }
    }
}

/// Runs of one sampled sight line (`Terrain::sight_runs`).
pub struct SightRuns<'a> { bt: &'a BlockTops, a: crate::geom::V3, b: crate::geom::V3, n: usize, run: usize, valid: bool }
impl SightRuns<'_> {
    /// The run starting at sample `s`: (end exclusive, provably clear), as `Terrain::sight_run`.
    #[inline]
    pub fn run(&self, s: usize) -> (usize, bool) {
        if !self.valid { return (self.n, false) }
        let (bt, a, b, n) = (self.bt, self.a, self.b, self.n);
        let e = (s + self.run).min(n);
        let p0 = a.lerp(b, s as f64 / n as f64);
        let p1 = a.lerp(b, (e - 1) as f64 / n as f64);
        let (b0, b1) = (bt.block_of(p0.x, p0.y), bt.block_of(p1.x, p1.y));
        let m = bt.top_at(b0).max(bt.top_at(b1)).max(bt.top_at((b0.0, b1.1))).max(bt.top_at((b1.0, b0.1)));
        (e, p0.z.min(p1.z) > m + 1e-6)
    }
}

impl Terrain {

    /// Visit, in ascending index, every wall that may come within `r` m of `p` (a superset).
    #[inline]
    pub fn for_walls_near(&self, p: V2, r: f64, f: impl FnMut(usize, &Wall)) {
        self.for_walls_in(V2::new(p.x - r, p.y - r), V2::new(p.x + r, p.y + r), f)
    }

    /// Visit, in ascending index, every wall that may touch the box [lo, hi] (a superset).
    pub fn for_walls_in(&self, lo: V2, hi: V2, mut f: impl FnMut(usize, &Wall)) {
        let g = &self.wall_grid;
        if !g.valid(&self.walls) { for (i, w) in self.walls.iter().enumerate() { f(i, w) } return }
        let mut v = SCRATCH.take();
        g.collect_box(lo, hi, &mut v);
        for &i in &v { f(i as usize, &self.walls[i as usize]) }
        SCRATCH.set(v);
    }

    /// Visit, in ascending index, every wall the segment a→b may cross (a superset).
    pub fn for_walls_crossing(&self, a: V2, b: V2, mut f: impl FnMut(usize, &Wall)) {
        let g = &self.wall_grid;
        if !g.valid(&self.walls) { for (i, w) in self.walls.iter().enumerate() { f(i, w) } return }
        if g.n <= LINEAR_SEGMENT_MAX {
            let (x0, y0, x1, y1) = (a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y));
            for (i, bb) in g.bb.iter().enumerate() {
                if bb[0] <= x1 && bb[2] >= x0 && bb[1] <= y1 && bb[3] >= y0 { f(i, &self.walls[i]) }
            }
            return;
        }
        let mut v = SCRATCH.take();
        g.collect_segment(a, b, &mut v);
        for &i in &v { f(i as usize, &self.walls[i as usize]) }
        SCRATCH.set(v);
    }

    /// Visit, in ascending index, every wall whose line may come within `r` of the segment a→b
    /// (a superset; `r` under the grid cell). For tests against a wall's footprint (`crate::nav`).
    pub fn for_walls_near_segment(&self, a: V2, b: V2, r: f64, mut f: impl FnMut(usize, &Wall)) {
        let g = &self.wall_grid;
        if !g.valid(&self.walls) { for (i, w) in self.walls.iter().enumerate() { f(i, w) } return }
        if g.n <= LINEAR_SEGMENT_MAX {
            let (x0, y0, x1, y1) = (a.x.min(b.x) - r, a.y.min(b.y) - r, a.x.max(b.x) + r, a.y.max(b.y) + r);
            for (i, bb) in g.bb.iter().enumerate() {
                if bb[0] <= x1 && bb[2] >= x0 && bb[1] <= y1 && bb[3] >= y0 { f(i, &self.walls[i]) }
            }
            return;
        }
        let mut v = SCRATCH.take();
        g.collect_segment_r(a, b, r, &mut v);
        for &i in &v { f(i as usize, &self.walls[i as usize]) }
        SCRATCH.set(v);
    }

    /// Is `f` true of any wall whose line may come within `r` of the segment a→b? The cells of
    /// `for_walls_near_segment`, walked from a's end toward b's, each cell's walls tested as it
    /// is reached (a wall in several cells may be tested more than once), stopping at the first:
    /// a long blocked walk across a town is settled near its start instead of after gathering
    /// every wall along it (docs/67 §67.14).
    pub fn any_wall_near_segment(&self, a: V2, b: V2, r: f64, mut f: impl FnMut(usize, &Wall) -> bool) -> bool {
        let g = &self.wall_grid;
        if !g.valid(&self.walls) { return self.walls.iter().enumerate().any(|(i, w)| f(i, w)) }
        if g.n <= LINEAR_SEGMENT_MAX {
            let (x0, y0, x1, y1) = (a.x.min(b.x) - r, a.y.min(b.y) - r, a.x.max(b.x) + r, a.y.max(b.y) + r);
            return g.bb.iter().enumerate().any(|(i, bb)| bb[0] <= x1 && bb[2] >= x0 && bb[1] <= y1 && bb[3] >= y0 && f(i, &self.walls[i]));
        }
        let (j0, j1) = (g.cj(a.y.min(b.y) - r), g.cj(a.y.max(b.y) + r));
        let (xlo, xhi) = (a.x.min(b.x), a.x.max(b.x));
        let dy = b.y - a.y;
        let up = dy >= 0.0;
        let right = b.x >= a.x;
        for jj in 0..=(j1 - j0) {
            let j = if up { j0 + jj } else { j1 - jj };
            let (ylo, yhi) = (g.y0 + j as f64 / g.inv - r, g.y0 + (j + 1) as f64 / g.inv + r);
            let (mut x0, mut x1) = (xlo, xhi);
            if dy.abs() > 1e-9 {
                let ta = ((ylo - a.y) / dy).clamp(0.0, 1.0);
                let tb = ((yhi - a.y) / dy).clamp(0.0, 1.0);
                let (p, q) = (a.x + (b.x - a.x) * ta, a.x + (b.x - a.x) * tb);
                x0 = p.min(q); x1 = p.max(q);
            }
            let (i0, i1) = (g.ci(x0 - r).saturating_sub(1), (g.ci(x1 + r) + 1).min(g.nx - 1));
            for ii in 0..=(i1 - i0) {
                let c = j * g.nx + if right { i0 + ii } else { i1 - ii };
                for &i in &g.ids[g.start[c] as usize..g.start[c + 1] as usize] {
                    if f(i as usize, &self.walls[i as usize]) { return true }
                }
            }
        }
        false
    }

    /// Like `for_walls_crossing`, stopping early when `f` returns true; returns whether it did.
    pub fn any_wall_crossing(&self, a: V2, b: V2, mut f: impl FnMut(usize, &Wall) -> bool) -> bool {
        let g = &self.wall_grid;
        if !g.valid(&self.walls) { return self.walls.iter().enumerate().any(|(i, w)| f(i, w)) }
        if g.n <= LINEAR_SEGMENT_MAX {
            let (x0, y0, x1, y1) = (a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y));
            return g.bb.iter().enumerate().any(|(i, bb)| bb[0] <= x1 && bb[2] >= x0 && bb[1] <= y1 && bb[3] >= y0 && f(i, &self.walls[i]));
        }
        let mut v = SCRATCH.take();
        g.collect_segment(a, b, &mut v);
        let r = v.iter().any(|&i| f(i as usize, &self.walls[i as usize]));
        SCRATCH.set(v);
        r
    }

    /// Largest half thickness of any wall, m (for conservative query radii).
    /// Is any wall one a man on foot cannot climb?
    pub fn has_unclimbable(&self) -> bool {
        if self.wall_grid.valid(&self.walls) { self.wall_grid.unclimbable } else { self.walls.iter().any(|w| w.climb_s().is_none()) }
    }

    pub fn max_wall_half_thickness(&self) -> f64 {
        if self.wall_grid.valid(&self.walls) { self.wall_grid.max_half_thickness_m } else { self.walls.iter().fold(0.0, |m, w| m.max(0.5 * w.thickness_m)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain::Material;
    use crate::geom::{point_segment, seg_intersect};

    fn terrain() -> Terrain { terrain_n(300) }
    fn terrain_n(nw: usize) -> Terrain {
        let mut t = Terrain::flat(600.0, 600.0, 2.0);
        let mut s = 12345u64;
        let mut r = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 11) as f64 / (1u64 << 53) as f64 };
        for _ in 0..nw {
            let a = V2::new(r() * 600.0, r() * 600.0);
            let b = a + V2::new((r() - 0.5) * 200.0, (r() - 0.5) * 200.0);
            t.walls.push(Wall { a, b, height_m: 1.0, thickness_m: r() * 2.0, material: Material::Earth });
        }
        t.index_walls();
        t
    }

    #[test]
    fn near_is_a_superset_in_order() {
        let t = terrain();
        let mut s = 99u64;
        let mut r = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 11) as f64 / (1u64 << 53) as f64 };
        for _ in 0..2000 {
            let p = V2::new(r() * 700.0 - 50.0, r() * 700.0 - 50.0);
            let rad = r() * 40.0;
            let truth: Vec<usize> = t.walls.iter().enumerate().filter(|(_, w)| point_segment(p, w.a, w.b).0 <= rad).map(|(i, _)| i).collect();
            let mut got = vec![];
            t.for_walls_near(p, rad, |i, w| if point_segment(p, w.a, w.b).0 <= rad { got.push(i) });
            assert_eq!(truth, got);
        }
    }

    #[test]
    fn crossing_is_a_superset_in_order() { crossing_case(terrain()); crossing_case(terrain_n(90)); }

    fn crossing_case(t: Terrain) {
        let mut s = 7u64;
        let mut r = || { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 11) as f64 / (1u64 << 53) as f64 };
        for k in 0..3000 {
            let a = V2::new(r() * 700.0 - 50.0, r() * 700.0 - 50.0);
            let b = if k % 3 == 0 { V2::new(a.x + (r() - 0.5) * 600.0, a.y) } else if k % 3 == 1 { V2::new(a.x, a.y + (r() - 0.5) * 600.0) } else { V2::new(r() * 700.0 - 50.0, r() * 700.0 - 50.0) };
            let truth: Vec<usize> = t.walls.iter().enumerate().filter(|(_, w)| seg_intersect(a, b, w.a, w.b).is_some()).map(|(i, _)| i).collect();
            let mut got = vec![];
            t.for_walls_crossing(a, b, |i, w| if seg_intersect(a, b, w.a, w.b).is_some() { got.push(i) });
            assert_eq!(truth, got);
        }
    }
}
