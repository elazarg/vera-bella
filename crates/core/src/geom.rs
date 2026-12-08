use std::ops::{Add, Mul, Neg, Sub};

/// Ground-plane position in metres. x east, y north.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 { pub x: f64, pub y: f64 }

/// Position in metres; z is absolute height above datum.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f64, pub y: f64, pub z: f64 }

impl V2 {
    pub const ZERO: V2 = V2 { x: 0.0, y: 0.0 };
    pub fn new(x: f64, y: f64) -> Self { V2 { x, y } }
    /// Length. With `FAST_NUMERICS` (default) `sqrt(x² + y²)`, within an ulp of `hypot` for
    /// every distance in the simulation and several times cheaper; `hypot` with the
    /// `legacy-numerics` feature.
    #[inline]
    pub fn len(self) -> f64 { if crate::FAST_NUMERICS { (self.x * self.x + self.y * self.y).sqrt() } else { self.x.hypot(self.y) } }
    pub fn len2(self) -> f64 { self.x * self.x + self.y * self.y }
    pub fn dist(self, o: V2) -> f64 { (self - o).len() }
    /// Exactly `self.dist(o) < r` (same result bit for bit), without the hypot call unless the
    /// squared distance is within a relative 1e-9 of r².
    #[inline]
    pub fn dist_lt(self, o: V2, r: f64) -> bool {
        let (d2, r2) = ((self - o).len2(), r * r);
        if r < 0.0 { return false }
        if d2 < r2 * (1.0 - 1e-9) { true } else if d2 > r2 * (1.0 + 1e-9) { false } else { self.dist(o) < r }
    }
    /// Exactly `self.dist(o) <= r` (see `dist_lt`).
    #[inline]
    pub fn dist_le(self, o: V2, r: f64) -> bool {
        let (d2, r2) = ((self - o).len2(), r * r);
        if r < 0.0 { return false }
        if d2 < r2 * (1.0 - 1e-9) { true } else if d2 > r2 * (1.0 + 1e-9) { false } else { self.dist(o) <= r }
    }
    pub fn dot(self, o: V2) -> f64 { self.x * o.x + self.y * o.y }
    pub fn cross(self, o: V2) -> f64 { self.x * o.y - self.y * o.x }
    pub fn norm(self) -> V2 { let l = self.len(); if l > 1e-12 { self * (1.0 / l) } else { V2::ZERO } }
    /// Bearing in radians, 0 = east, counter-clockwise.
    pub fn angle(self) -> f64 { self.y.atan2(self.x) }
    pub fn from_angle(a: f64) -> V2 { V2 { x: a.cos(), y: a.sin() } }
    pub fn perp(self) -> V2 { V2 { x: -self.y, y: self.x } }
    pub fn rotate(self, a: f64) -> V2 { let (s, c) = a.sin_cos(); V2 { x: c * self.x - s * self.y, y: s * self.x + c * self.y } }
    pub fn lerp(self, o: V2, t: f64) -> V2 { self + (o - self) * t }
    pub fn with_z(self, z: f64) -> V3 { V3 { x: self.x, y: self.y, z } }
}
impl V3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self { V3 { x, y, z } }
    pub fn xy(self) -> V2 { V2 { x: self.x, y: self.y } }
    pub fn len(self) -> f64 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
    pub fn dist(self, o: V3) -> f64 { (self - o).len() }
    pub fn dot(self, o: V3) -> f64 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn norm(self) -> V3 { let l = self.len(); if l > 1e-12 { self * (1.0 / l) } else { self } }
    pub fn lerp(self, o: V3, t: f64) -> V3 { self + (o - self) * t }
}
impl Add for V2 { type Output = V2; fn add(self, o: V2) -> V2 { V2 { x: self.x + o.x, y: self.y + o.y } } }
impl Sub for V2 { type Output = V2; fn sub(self, o: V2) -> V2 { V2 { x: self.x - o.x, y: self.y - o.y } } }
impl Mul<f64> for V2 { type Output = V2; fn mul(self, k: f64) -> V2 { V2 { x: self.x * k, y: self.y * k } } }
impl Neg for V2 { type Output = V2; fn neg(self) -> V2 { V2 { x: -self.x, y: -self.y } } }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { V3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z } } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { V3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } } }
impl Mul<f64> for V3 { type Output = V3; fn mul(self, k: f64) -> V3 { V3 { x: self.x * k, y: self.y * k, z: self.z * k } } }

/// Smallest signed difference between two angles, radians, in (-pi, pi].
pub fn angle_diff(a: f64, b: f64) -> f64 {
    let mut d = (a - b) % std::f64::consts::TAU;
    if d > std::f64::consts::PI { d -= std::f64::consts::TAU }
    if d <= -std::f64::consts::PI { d += std::f64::consts::TAU }
    d
}

/// Distance from point p to segment ab, and the parameter t in [0,1] of the closest point.
pub fn point_segment(p: V2, a: V2, b: V2) -> (f64, f64) {
    let ab = b - a;
    let l2 = ab.len2();
    let t = if l2 < 1e-12 { 0.0 } else { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) };
    ((a + ab * t).dist(p), t)
}

/// Intersection parameter of segments p0p1 and q0q1: returns (t along p, u along q) if they cross.
pub fn seg_intersect(p0: V2, p1: V2, q0: V2, q1: V2) -> Option<(f64, f64)> {
    let r = p1 - p0; let s = q1 - q0;
    let d = r.cross(s);
    if d.abs() < 1e-12 { return None }
    let qp = q0 - p0;
    let t = qp.cross(s) / d; let u = qp.cross(r) / d;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) { Some((t, u)) } else { None }
}
