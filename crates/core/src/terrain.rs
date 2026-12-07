//! Terrain: heightmap and vegetation rasters on a square grid, plus vector walls.
//! Port-level queries (sight and fire paths) are here because every model needs them;
//! a refined terrain model replaces this struct behind the same query methods.
use crate::geom::{seg_intersect, V2, V3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material { Stone, Brick, Earth, Timber, Hedge }

impl Material {
    /// Thickness (m) of this material that stops a full-power rifle ball round (~3.5 kJ).
    /// Grade D placeholder from common field-fortification tables (e.g. FM 5-15 era
    /// protection tables give roughly 0.5 m brick, 1 m packed earth for rifle fire);
    /// to be checked against the source before calibration.
    pub fn stop_thickness_m(self) -> f64 {
        match self { Material::Stone => 0.30, Material::Brick => 0.45, Material::Earth => 0.90, Material::Timber => 0.60, Material::Hedge => 4.0 }
    }
    /// Optical: is this material see-through? Hedges are treated as dense vegetation.
    pub fn opaque(self) -> bool { !matches!(self, Material::Hedge) }
    /// Optical depth per metre of path through the material (non-opaque materials only).
    /// Mature bocage hedges are described as impenetrable to sight except at gaps and cut
    /// firing ports (Doubler 1988, ch. II): 2.5 /m makes a 1.5 m hedge pass ~2% (grade D).
    pub fn optical_depth_per_m(self) -> f64 { match self { Material::Hedge => 2.5, _ => f64::INFINITY } }
}

#[derive(Clone, Debug)]
pub struct Wall {
    pub a: V2,
    pub b: V2,
    /// Height above local ground, m.
    pub height_m: f64,
    /// Thickness, m.
    pub thickness_m: f64,
    pub material: Material,
}

#[derive(Clone, Debug)]
pub struct Terrain {
    /// Grid spacing, m.
    pub cell_m: f64,
    pub nx: usize,
    pub ny: usize,
    /// Ground height above datum at grid nodes, m.
    pub height_m: Vec<f32>,
    /// Vegetation height above ground per cell, m.
    pub veg_height_m: Vec<f32>,
    /// Optical extinction coefficient of the vegetation per cell, 1/m. Transmittance through
    /// a path of length L inside vegetation is exp(-k L). Open field ~0; crops ~0.05; dense wood ~0.15.
    pub veg_extinction: Vec<f32>,
    pub walls: Vec<Wall>,
}

/// Result of a sight-line query.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    /// Ground or an opaque wall blocks the line entirely.
    pub blocked: bool,
    /// Fraction of light that gets through vegetation and hedges, 0..1.
    pub transmittance: f64,
}

/// One obstacle crossed by a fire path, in order of distance from the shooter.
#[derive(Clone, Copy, Debug)]
pub struct Crossing {
    /// Parameter along the path, 0 = from, 1 = to.
    pub t: f64,
    pub kind: CrossingKind,
}
#[derive(Clone, Copy, Debug)]
pub enum CrossingKind {
    /// The path goes into the ground here.
    Ground,
    /// The path crosses wall `index` (thickness along the path in metres).
    Wall { index: usize, path_thickness_m: f64 },
}

impl Terrain {
    pub fn flat(width_m: f64, height_m: f64, cell_m: f64) -> Terrain {
        let nx = (width_m / cell_m).ceil() as usize + 1;
        let ny = (height_m / cell_m).ceil() as usize + 1;
        Terrain { cell_m, nx, ny, height_m: vec![0.0; nx * ny], veg_height_m: vec![0.0; nx * ny], veg_extinction: vec![0.0; nx * ny], walls: vec![] }
    }
    pub fn width_m(&self) -> f64 { (self.nx - 1) as f64 * self.cell_m }
    pub fn depth_m(&self) -> f64 { (self.ny - 1) as f64 * self.cell_m }
    pub fn contains(&self, p: V2) -> bool { p.x >= 0.0 && p.y >= 0.0 && p.x <= self.width_m() && p.y <= self.depth_m() }
    pub fn clamp(&self, p: V2) -> V2 { V2::new(p.x.clamp(0.0, self.width_m()), p.y.clamp(0.0, self.depth_m())) }
    fn idx(&self, i: usize, j: usize) -> usize { j.min(self.ny - 1) * self.nx + i.min(self.nx - 1) }
    fn cell_of(&self, p: V2) -> (usize, usize) {
        let i = (p.x / self.cell_m).floor().clamp(0.0, (self.nx - 1) as f64) as usize;
        let j = (p.y / self.cell_m).floor().clamp(0.0, (self.ny - 1) as f64) as usize;
        (i, j)
    }
    /// Ground height at p (bilinear), m.
    pub fn ground(&self, p: V2) -> f64 {
        let fx = (p.x / self.cell_m).clamp(0.0, (self.nx - 1) as f64);
        let fy = (p.y / self.cell_m).clamp(0.0, (self.ny - 1) as f64);
        let i = (fx.floor() as usize).min(self.nx.saturating_sub(2));
        let j = (fy.floor() as usize).min(self.ny.saturating_sub(2));
        let tx = fx - i as f64; let ty = fy - j as f64;
        let h = |a, b| self.height_m[self.idx(a, b)] as f64;
        let h0 = h(i, j) * (1.0 - tx) + h(i + 1, j) * tx;
        let h1 = h(i, j + 1) * (1.0 - tx) + h(i + 1, j + 1) * tx;
        h0 * (1.0 - ty) + h1 * ty
    }
    pub fn veg_at(&self, p: V2) -> (f64, f64) {
        let (i, j) = self.cell_of(p);
        let k = self.idx(i, j);
        (self.veg_height_m[k] as f64, self.veg_extinction[k] as f64)
    }
    /// Ground slope along direction `dir` at p (rise over run).
    pub fn slope(&self, p: V2, dir: V2) -> f64 {
        let d = dir.norm() * (self.cell_m * 0.5);
        (self.ground(p + d) - self.ground(p - d)) / (2.0 * d.len()).max(1e-9)
    }

    /// Sight line between two absolute 3D points (eye to target point).
    pub fn sight(&self, a: V3, b: V3) -> Sight {
        let len = a.xy().dist(b.xy());
        let step = (self.cell_m * 0.5).max(0.5);
        let n = ((len / step).ceil() as usize).max(1);
        let mut optical_depth = 0.0;
        for s in 1..n {
            let t = s as f64 / n as f64;
            let p = a.lerp(b, t);
            let g = self.ground(p.xy());
            if p.z < g { return Sight { blocked: true, transmittance: 0.0 } }
            let (vh, vk) = self.veg_at(p.xy());
            if vk > 0.0 && p.z < g + vh { optical_depth += vk * (len / n as f64); }
        }
        for w in &self.walls {
            if let Some((t, u)) = seg_intersect(a.xy(), b.xy(), w.a, w.b) {
                let z = a.z + (b.z - a.z) * t;
                let top = self.ground(w.a.lerp(w.b, u)) + w.height_m;
                if z < top {
                    if w.material.opaque() { return Sight { blocked: true, transmittance: 0.0 } }
                    optical_depth += w.material.optical_depth_per_m() * w.thickness_m;
                }
            }
        }
        Sight { blocked: false, transmittance: (-optical_depth).exp() }
    }

    /// Obstacles crossed by a straight path a→b, sorted by t. Used for fire and splinters.
    pub fn crossings(&self, a: V3, b: V3) -> Vec<Crossing> {
        let mut out = Vec::new();
        let len = a.xy().dist(b.xy());
        let step = (self.cell_m * 0.5).max(0.5);
        let n = ((len / step).ceil() as usize).max(1);
        for s in 1..=n {
            let t = s as f64 / n as f64;
            let p = a.lerp(b, t);
            if p.z < self.ground(p.xy()) { out.push(Crossing { t, kind: CrossingKind::Ground }); break; }
        }
        let dir = (b.xy() - a.xy()).norm();
        for (index, w) in self.walls.iter().enumerate() {
            if let Some((t, u)) = seg_intersect(a.xy(), b.xy(), w.a, w.b) {
                let z = a.z + (b.z - a.z) * t;
                let top = self.ground(w.a.lerp(w.b, u)) + w.height_m;
                if z < top {
                    let wn = (w.b - w.a).norm().perp();
                    let cos = dir.dot(wn).abs().max(0.2);
                    out.push(Crossing { t, kind: CrossingKind::Wall { index, path_thickness_m: w.thickness_m / cos } });
                }
            }
        }
        out.sort_by(|x, y| x.t.partial_cmp(&y.t).unwrap());
        out
    }

    /// Cut gaps of `width` m centred on each point in `at` through every wall of `material` that passes
    /// within 1 m of it (gates, firing ports cut through hedges).
    pub fn cut_gaps(&mut self, material: Material, at: &[V2], width: f64) {
        for &p in at {
            let mut out = Vec::new();
            for w in std::mem::take(&mut self.walls) {
                let (d, t) = crate::geom::point_segment(p, w.a, w.b);
                let len = w.a.dist(w.b);
                if w.material != material || d > 1.0 || len < 1e-6 { out.push(w); continue }
                let h = 0.5 * width / len;
                if t - h > 0.0 { out.push(Wall { b: w.a.lerp(w.b, t - h), ..w.clone() }); }
                if t + h < 1.0 { out.push(Wall { a: w.a.lerp(w.b, t + h), ..w.clone() }); }
            }
            self.walls = out;
        }
    }

    /// Nearest point within `radius` that is behind a wall relative to `threat` (cover search).
    /// Returns None if there is no wall nearby. Simple M1 helper for doctrine.
    pub fn cover_near(&self, p: V2, threat: V2, radius: f64) -> Option<V2> {
        let mut best: Option<(f64, V2)> = None;
        for w in &self.walls {
            let (d, t) = crate::geom::point_segment(p, w.a, w.b);
            if d > radius { continue }
            let on = w.a.lerp(w.b, t);
            let n = (w.b - w.a).norm().perp();
            let side = if (threat - on).dot(n) > 0.0 { -1.0 } else { 1.0 };
            let spot = on + n * (side * (w.thickness_m * 0.5 + 0.6));
            let dd = spot.dist(p);
            if best.map_or(true, |(bd, _)| dd < bd) { best = Some((dd, spot)); }
        }
        best.map(|b| b.1)
    }
}
