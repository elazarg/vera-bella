//! Elevation data files of a pack (`terrain/<name>.toml`, docs/11 §2 "Real elevation"): a
//! regular grid of ground heights, read by a scenario's `[map] height_file`. Like the scenario
//! files they are hashed with the pack but not merged into its root table.
//!
//! The format (text, so it embeds in the binary like every other pack file; `tools/dem-crop`
//! writes it from SRTM):
//!
//! ```toml
//! origin = [0, 0]      # m, map frame (x east, y north): where sample (0, 0) lies
//! cell_m = 30          # sample spacing, m
//! nx = 3               # samples per row (east)
//! ny = 2               # rows (north)
//! z0 = 0               # m, added to every sample (optional, default 0)
//! heights = [ 0, 1, 2,      # row 0 (southmost), west to east
//!             3, 4, 5 ]     # row 1, ...
//! ```
//!
//! `z_ref_m`, `source`, `centre` and `rotation_deg` are allowed as provenance and not read.
use crate::{err, read, Error, Result, Table};

/// A height grid, checked: `heights[j * nx + i]` is the ground at
/// `origin + (i, j) * cell_m`, with `z0` already added.
#[derive(Clone, Debug, PartialEq)]
pub struct HeightGrid {
    pub origin: (f64, f64),
    pub cell_m: f64,
    pub nx: usize,
    pub ny: usize,
    pub heights: Vec<f64>,
}

impl HeightGrid {
    /// Read and check a height file's table (`ctx`: its path, for errors).
    pub fn parse(t: &Table, ctx: &str) -> Result<HeightGrid> {
        read::only(t, &["origin", "cell_m", "nx", "ny", "z0", "heights", "z_ref_m", "source", "centre", "rotation_deg"], ctx)?;
        let origin = read::pair(read::get(t, "origin", ctx)?, &format!("{ctx}: origin"))?;
        if !origin.0.is_finite() || !origin.1.is_finite() { return err(format!("{ctx}: origin must be finite")) }
        let cell_m = read::num(t, "cell_m", ctx)?;
        if !(cell_m.is_finite() && cell_m > 0.0) { return err(format!("{ctx}: cell_m must be > 0")) }
        let (nx, ny) = (read::int(t, "nx", ctx)? as usize, read::int(t, "ny", ctx)? as usize);
        if nx < 2 || ny < 2 { return err(format!("{ctx}: nx and ny must each be at least 2 (found {nx} x {ny})")) }
        let z0 = if t.get("z0").is_some() { read::num(t, "z0", ctx)? } else { 0.0 };
        let hs = read::array(t, "heights", ctx)?;
        if hs.len() != nx * ny { return err(format!("{ctx}: heights holds {} values, nx * ny = {nx} * {ny} = {}", hs.len(), nx * ny)) }
        let heights = hs.iter().enumerate().map(|(k, v)| {
            let h = read::num_of(v, &format!("{ctx}: heights[{k}] (row {}, column {})", k / nx, k % nx))?;
            if !h.is_finite() { return err(format!("{ctx}: heights[{k}] is not finite")) }
            Ok(h + z0)
        }).collect::<Result<Vec<f64>>>()?;
        Ok(HeightGrid { origin, cell_m, nx, ny, heights })
    }

    /// The far (north-east) corner of the samples, m.
    pub fn extent(&self) -> (f64, f64) {
        (self.origin.0 + (self.nx - 1) as f64 * self.cell_m, self.origin.1 + (self.ny - 1) as f64 * self.cell_m)
    }

    /// An error unless the samples cover the map `[0, width] x [0, depth]`.
    pub fn covers(&self, width_m: f64, depth_m: f64, ctx: &str) -> Result<()> {
        let (x1, y1) = self.extent();
        let eps = 1e-6 * self.cell_m;
        if self.origin.0 > eps || self.origin.1 > eps || x1 < width_m - eps || y1 < depth_m - eps {
            return Err(Error(format!(
                "{ctx}: the samples span x {:.1}..{x1:.1}, y {:.1}..{y1:.1} m; the map needs 0..{width_m} by 0..{depth_m} m",
                self.origin.0, self.origin.1)));
        }
        Ok(())
    }

    /// Ground height at map point (x, y): bilinear between the four samples around it
    /// (clamped to the edge outside the samples).
    pub fn at(&self, x: f64, y: f64) -> f64 {
        let u = ((x - self.origin.0) / self.cell_m).clamp(0.0, (self.nx - 1) as f64);
        let v = ((y - self.origin.1) / self.cell_m).clamp(0.0, (self.ny - 1) as f64);
        let (i, j) = ((u.floor() as usize).min(self.nx - 2), (v.floor() as usize).min(self.ny - 2));
        let (fx, fy) = (u - i as f64, v - j as f64);
        let h = |i: usize, j: usize| self.heights[j * self.nx + i];
        let s = h(i, j) * (1.0 - fx) + h(i + 1, j) * fx;
        let n = h(i, j + 1) * (1.0 - fx) + h(i + 1, j + 1) * fx;
        s * (1.0 - fy) + n * fy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(src: &str) -> Result<HeightGrid> { HeightGrid::parse(&crate::toml::parse(src).unwrap(), "terrain/t.toml") }

    #[test]
    fn bilinear_from_the_south_west_corner() {
        // 3 x 2 samples 10 m apart from (-5, -5): row 0 (south) 0 10 20, row 1 (north) 4 14 24, plus z0 = 100.
        let g = grid("origin = [-5, -5]\ncell_m = 10\nnx = 3\nny = 2\nz0 = 100\nz_ref_m = 312.0\nheights = [\n 0, 10, 20,\n 4, 14, 24,\n]\n").unwrap();
        assert_eq!(g.extent(), (15.0, 5.0));
        assert_eq!(g.at(-5.0, -5.0), 100.0);
        assert_eq!(g.at(15.0, 5.0), 124.0);
        assert_eq!(g.at(0.0, -5.0), 105.0, "halfway east along the south row");
        assert_eq!(g.at(-5.0, 0.0), 102.0, "halfway north on the west edge");
        assert!((g.at(0.0, 0.0) - 107.0).abs() < 1e-12, "centre of the first cell: mean of 0 10 4 14");
        assert!((g.at(12.5, 2.5) - (100.0 + 17.5 + 3.0)).abs() < 1e-12);
        assert_eq!(g.at(-50.0, 50.0), 104.0, "clamped to the north-west sample");
        assert!(g.covers(10.0, 5.0, "t").is_ok());
        assert!(g.covers(10.0, 6.0, "t").unwrap_err().0.contains("the map needs"));
    }

    #[test]
    fn checks() {
        assert!(grid("origin = [0, 0]\ncell_m = 10\nnx = 2\nny = 2\nheights = [1, 2, 3]\n").unwrap_err().0.contains("nx * ny = 2 * 2 = 4"));
        assert!(grid("origin = [0, 0]\ncell_m = 0\nnx = 2\nny = 2\nheights = [1, 2, 3, 4]\n").is_err());
        assert!(grid("origin = [0, 0]\ncell_m = 1\nnx = 2\nny = 2\nheights = [1, 2, \"x\", 4]\n").unwrap_err().0.contains("row 1, column 0"));
        assert!(grid("origin = [0, 0]\ncell_m = 1\nnx = 2\nny = 2\nheight = 3\nheights = [1, 2, 3, 4]\n").is_err(), "unknown key");
    }
}
