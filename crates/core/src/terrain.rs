//! Terrain: heightmap and vegetation rasters on a square grid, plus vector walls.
//! Port-level queries (sight and fire paths) are here because every model needs them;
//! a refined terrain model replaces this struct behind the same query methods.
use crate::geom::{seg_intersect, V2, V3};
use crate::person::Posture;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material { Stone, Brick, Earth, Timber, Hedge,
    /// The edge of water too deep to wade (`[[map.water]]` past `REFUSE_FOOT_M`, docs/11 §2.6):
    /// a line of no height that sight and fire pass over and no man or vehicle crosses but at a
    /// ford or a bridge (gaps cut in it).
    Water }

impl Material {
    /// Thickness (m) of this material that stops a full-power rifle ball round (~3.5 kJ).
    /// Grade D placeholder from common field-fortification tables (e.g. FM 5-15 era
    /// protection tables give roughly 0.5 m brick, 1 m packed earth for rifle fire);
    /// to be checked against the source before calibration.
    /// A hedge's figure is its leaves and twigs only (grade D: a rifle bullet loses about a
    /// tenth of its energy in 2 m of them); the stems and trunks in it are drawn round by round
    /// from the map's `HedgeWood` (rb-effects ballistics).
    pub fn stop_thickness_m(self) -> f64 {
        match self { Material::Stone => 0.30, Material::Brick => 0.45, Material::Earth => 0.90, Material::Timber => 0.60, Material::Hedge => 20.0, Material::Water => 1.0 }
    }
    /// Optical: is this material see-through? Hedges are treated as dense vegetation.
    pub fn opaque(self) -> bool { !matches!(self, Material::Hedge | Material::Water) }
    /// Optical depth per metre of path through the material (non-opaque materials only).
    /// Mature bocage hedges are described as impenetrable to sight except at gaps and cut
    /// firing ports (Doubler 1988, ch. II): 2.5 /m makes a 1.5 m hedge pass ~2% (grade D).
    pub fn optical_depth_per_m(self) -> f64 { match self { Material::Hedge => 2.5, Material::Water => 0.0, _ => f64::INFINITY } }
}

// ------------------------------------------------------------------ the wood in a hedge
//
// A hedge is concealment, not cover: leaves and twigs hardly slow a bullet or a ball ("bushes,
// hedges ... afford concealment but little or no protection from fire", the cover-and-
// concealment rule of every field manual, e.g. FM 21-75, 1944; grade C for the rule). What
// stops or turns a round is the wood in it: the stems of the hedge plants and the trunks of the
// trees standing in the line. They are a random field in the hedge's footprint: a round going
// a path L through it meets on average n·(d + c)·L of them (n per m² of footprint, d their
// diameter, c the round's calibre). Each strike costs it the wood it goes through (the chord
// at its offset, against `Material::Timber`'s stopping thickness) and turns it by a random
// angle (`STEM_DEFLECT`). A thin trimmed hedge holds a few thin stems and mostly turns rounds;
// a Normandy hedge on its bank (the bank is an earth wall of its own) holds coppice stools and
// a tree every few metres, which stop what strikes them squarely.
//
// Figures (grade D): stems from hedge planting practice (a staggered double row of 5-7 whips per
// metre, each laid or cut back into several stems; Rackham 1986, *The History of the
// Countryside*, ch. 9, for quickset hedges since the 17th century; modern planting guides give
// the same rows), diameters by management: trimmed every year or two (2 cm), a farm hedge left
// to grow out (4 cm, an occasional tree), bocage coppiced on a 10-15-year cycle with pollard or
// standard oaks, chestnuts and ashes every 8-10 m (8 cm stems, 40 cm trunks; Doubler 1988,
// *Busting the Bocage*, ch. II; the hedges of Normandy as described in US Army CMH, *St-Lo*,
// 1946). The deflection per strike is an estimate (several degrees: bullets turned or set
// yawing by twigs and dowels in shooting-reconstruction tests, Haag 2006, *Shooting Incident
// Reconstruction*, ch. on intermediate targets).

/// The wood in the hedges of a map (`Material::Hedge` walls), per m² of their footprint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HedgeWood {
    /// Woody stems of the hedge plants, per m², and their mean diameter, m.
    pub stems_per_m2: f64,
    pub stem_diam_m: f64,
    /// Trunks of trees standing in the hedge line (standards, pollards), per m², diameter, m.
    pub trunks_per_m2: f64,
    pub trunk_diam_m: f64,
}

/// The kinds a scenario may name (`[map] hedge = "..."`), with their wood (`HedgeWood::kind`).
pub const HEDGE_KINDS: &[&str] = &["trimmed", "field", "bocage"];

/// 1-sd angle a round is turned by each stem or trunk it strikes and goes through, rad (grade D,
/// see above).
pub const STEM_DEFLECT: crate::data::Param = crate::data::Param::new(0.06, "rad", crate::data::Grade::D, "deflection per woody strike in a hedge; estimate (Haag 2006, intermediate targets)");

impl HedgeWood {
    /// A farm hedge left to grow out: the default of a map that names none.
    pub const FIELD: HedgeWood = HedgeWood { stems_per_m2: 12.0, stem_diam_m: 0.04, trunks_per_m2: 0.03, trunk_diam_m: 0.30 };
    pub fn kind(name: &str) -> Option<HedgeWood> {
        Some(match name {
            "trimmed" => HedgeWood { stems_per_m2: 20.0, stem_diam_m: 0.02, trunks_per_m2: 0.0, trunk_diam_m: 0.0 },
            "field" => HedgeWood::FIELD,
            "bocage" => HedgeWood { stems_per_m2: 6.0, stem_diam_m: 0.08, trunks_per_m2: 0.08, trunk_diam_m: 0.40 },
            _ => return None,
        })
    }
    /// The wood a round of calibre `calibre_m` meets along `path_m` of hedge: the summed chord
    /// through what it strikes, m, and the number of strikes. Strikes are Poisson with mean
    /// n·(d + c)·L per class; each strike's offset is uniform across d + c, and a strike outside
    /// the stem's own width (it grazes the round's edge) goes through no wood but still turns it.
    pub fn draw(&self, path_m: f64, calibre_m: f64, rng: &mut crate::rng::Rng) -> (f64, u32) {
        let (mut wood, mut strikes) = (0.0, 0);
        for (n, d) in [(self.stems_per_m2, self.stem_diam_m), (self.trunks_per_m2, self.trunk_diam_m)] {
            let width = d + calibre_m;
            let mean = n * width * path_m;
            if mean <= 0.0 { continue }
            // Poisson by multiplication (the means here are a few at most).
            let lim = (-mean).exp();
            let mut p = rng.f64();
            while p > lim && strikes < 64 {
                strikes += 1;
                let x = (rng.f64() - 0.5) * width;
                let h = 0.5 * d;
                if x.abs() < h { wood += 2.0 * (h * h - x * x).sqrt() }
                p *= rng.f64();
            }
        }
        (wood, strikes)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Wall {
    pub a: V2,
    pub b: V2,
    /// Height above local ground, m.
    pub height_m: f64,
    /// Thickness, m.
    pub thickness_m: f64,
    pub material: Material,
}

impl Wall {
    /// Length of a straight line's path through the wall, m: its thickness over the cosine of
    /// the line's angle to the wall's normal, the cosine held at 0.2 or more (at most five times
    /// the thickness: a wall is not infinitely long, and a line nearly along it soon leaves it).
    /// The same rule as a bullet's path through it (`crossings`, rb-effects ballistics); sight
    /// through a hedge uses it too (`sight`), so a hedge seen obliquely is as much thicker to
    /// the eye as to the bullet. `dir`: the line's direction (unit, horizontal).
    pub fn path_m(&self, dir: V2) -> f64 {
        let wn = (self.b - self.a).norm().perp();
        let cos = dir.dot(wn).abs().max(0.2);
        self.thickness_m / cos
    }
}

// ------------------------------------------------------------------ crossing walls on foot
//
// With `TerrainRules::walls_block`, a wall is an obstacle to movement. A man crosses it at a gap
// (an end of the segment: gates and ports are cut by splitting walls, `Terrain::cut_gaps`) or
// climbs it, taking `Wall::climb_s`; a wall he cannot climb (`None`) he must go round. Within its
// footprint (the wall's thickness plus `FOOT_MARGIN_M` either side, along the segment only) he
// moves no faster than the footprint's width over the climbing time (`Terrain::climb_cap`).
//
// Climbing times (grade D estimates, not from a source; to be checked against obstacle-course
// and assault-course timings): stepping over anything up to 0.5 m high takes about a second; a
// loaded man vaults or scrambles over a 1 m wall in ~3 s, 4 s per metre of height up to 1.5 m,
// then 10 s per metre to 2.2 m, above which a vertical wall needs a ladder or a comrade's back
// (impassable here). Earth banks are slopes: 3 s per metre of height, climbable to 3.5 m. Going
// across the top adds 0.5 s per metre of thickness beyond 0.5 m. A hedge is pushed or cut
// through at 10 s per metre of thickness whatever its height: mature bocage hedges were
// described as impassable except at gaps (Doubler 1988, ch. II), which the router honours by
// preferring a gap within ~50 m (`crate::nav::CLIMB_COST_M_PER_S`).

/// Footprint of a wall beyond each face, m: where a man counts as on or at the wall. Under the
/// 0.6 m stand-off of `Terrain::cover_near`, so men in cover behind a wall are not on it.
pub const FOOT_MARGIN_M: f64 = 0.3;

impl Wall {
    /// Time for a man on foot to cross this wall, s; None if he cannot (grade D, see above).
    pub fn climb_s(&self) -> Option<f64> {
        let (h, th) = (self.height_m, self.thickness_m);
        let top = 0.5 * (th - 0.5).max(0.0);
        match self.material {
            Material::Hedge => Some(10.0 * th),
            Material::Water => None,
            Material::Earth => (h <= 3.5).then(|| 1.0 + 3.0 * (h - 0.5).max(0.0) + top),
            _ => (h <= 2.2).then(|| 1.0 + 4.0 * (h.min(1.5) - 0.5).max(0.0) + 10.0 * (h - 1.5).max(0.0) + top),
        }
    }
    /// Half the width of the footprint, m.
    pub fn foot_half_m(&self) -> f64 { 0.5 * self.thickness_m + FOOT_MARGIN_M }
    /// Is p in the footprint (within `foot_half_m` of the line, and beside the segment, not
    /// beyond its ends)?
    pub fn on_foot(&self, p: V2) -> bool {
        let (d, t) = crate::geom::point_segment(p, self.a, self.b);
        t > 0.0 && t < 1.0 && d <= self.foot_half_m()
    }
}

// ------------------------------------------------------------------ openings in a building outline
//
// A building drawn from a map (tools/osm-crop) is a closed ring of walls: with walls that block,
// a sealed box no man can enter or leave. `outline_walls` cuts openings in such a ring by a rule
// in data (docs/36 §5): doors (gaps), one on the face toward the street (or the longest face)
// and one more per `door_per_m` of outline; windows as pieces of the wall lowered to the sill,
// which pass sight and fire above the sill and which a man can climb through (`Wall::climb_s`
// of the sill: ~2.6 s for a 0.9 m stone sill). With `door_w_m` 0 the ring stays sealed: entered
// only through a breach (`Terrain::lower_span`, `rubble_span`, docs/14 §12).

/// Openings cut in a building outline (docs/36 §5).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Openings {
    /// Width of a door, m; 0: no door (sealed).
    pub door_w_m: f64,
    /// One door more per this length of outline, m (at least one when `door_w_m` > 0).
    pub door_per_m: f64,
    /// Width of a window, m; 0: no window.
    pub window_w_m: f64,
    /// One window per this length of each face, m.
    pub window_every_m: f64,
    /// Height of the wall left under a window, m.
    pub sill_m: f64,
}

impl Openings {
    /// A closed ring: no door, no window.
    pub const SEALED: Openings = Openings { door_w_m: 0.0, door_per_m: f64::INFINITY, window_w_m: 0.0, window_every_m: f64::INFINITY, sill_m: 0.0 };
}

/// Clearance of a door or window from a corner of the outline, m.
const OPENING_CORNER_M: f64 = 0.6;

/// The walls of the closed ring `pts` (a building outline: a wall from each point to the next
/// and from the last to the first), `height_m` high and `thickness_m` thick, with the openings
/// of `o`. Doors go on distinct faces: first the face whose middle is nearest `front` (a point
/// on the street; None: the longest face), then the longest of the rest; a face too short for
/// a door with its corner clearance takes none. Windows are spaced evenly along each face, one
/// per `window_every_m`, clear of the corners and of the doors.
pub fn outline_walls(pts: &[V2], height_m: f64, thickness_m: f64, material: Material, o: &Openings, front: Option<V2>) -> Vec<Wall> {
    let n = pts.len();
    if n < 2 { return vec![] }
    let edges: Vec<(V2, V2)> = (0..n).map(|k| (pts[k], pts[(k + 1) % n])).collect();
    let len: Vec<f64> = edges.iter().map(|e| e.0.dist(e.1)).collect();
    let perim: f64 = len.iter().sum();
    // faces in the order doors are given to them
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| len[j].total_cmp(&len[i]));
    if let Some(f) = front {
        if let Some(k) = (0..n).min_by(|&i, &j| edges[i].0.lerp(edges[i].1, 0.5).dist(f).total_cmp(&edges[j].0.lerp(edges[j].1, 0.5).dist(f))) {
            order.retain(|&i| i != k);
            order.insert(0, k);
        }
    }
    let n_doors = if o.door_w_m > 0.0 { ((perim / o.door_per_m).floor() as usize).max(1) } else { 0 };
    let mut door = vec![false; n];
    let mut given = 0;
    for &k in &order {
        if given == n_doors { break }
        if len[k] >= o.door_w_m + 2.0 * OPENING_CORNER_M { door[k] = true; given += 1; }
    }
    let mut out = vec![];
    for (k, &(a, b)) in edges.iter().enumerate() {
        let l = len[k];
        if l < 1e-6 { continue }
        // openings on this face: (from, to, height of what is left: None = a gap), along it, m
        let mut open: Vec<(f64, f64, Option<f64>)> = vec![];
        if door[k] { open.push((0.5 * (l - o.door_w_m), 0.5 * (l + o.door_w_m), None)); }
        if o.window_w_m > 0.0 && o.sill_m < height_m {
            let m = (l / o.window_every_m).floor() as usize;
            for j in 0..m {
                let c = l * (j as f64 + 0.5) / m as f64;
                let (s0, s1) = (c - 0.5 * o.window_w_m, c + 0.5 * o.window_w_m);
                if s0 < OPENING_CORNER_M || s1 > l - OPENING_CORNER_M { continue }
                if open.iter().any(|q| s1 > q.0 - OPENING_CORNER_M && s0 < q.1 + OPENING_CORNER_M) { continue }
                open.push((s0, s1, Some(o.sill_m)));
            }
        }
        open.sort_by(|x, y| x.0.total_cmp(&y.0));
        let at = |s: f64| a.lerp(b, s / l);
        let wall = |p: V2, q: V2, h: f64| Wall { a: p, b: q, height_m: h, thickness_m, material };
        let mut s = 0.0;
        for (s0, s1, h) in open {
            if s0 > s { out.push(wall(at(s), at(s0), height_m)); }
            if let Some(h) = h { if h > 0.0 { out.push(wall(at(s0), at(s1), h)); } }
            s = s1;
        }
        if s < l { out.push(wall(at(s), b, height_m)); }
    }
    out
}

// ------------------------------------------------------------------ loopholes and roofs
//
// A loophole is a fire port through a wall that a man cannot pass (docs/36 §5, §9): the wall
// stays whole for movement (the router and the body see the wall), and a line of sight or fire
// passes the wall only through the hole: within its height (`sill_m` to `sill_m + height_m`
// over the ground at the wall) and through both faces within its width, so its field of view
// narrows with the wall's thickness (a 0.2 m hole through 0.6 m of wall: about ±18°). Hougoumont's
// garden wall and Rorke's Drift's hospital and store were loopholed this way (docs/36 §5;
// docs/43 §1.3). A roof is the top of a building: it stops sight from above into the building
// (a slab at the eaves over the outline); what it does to a falling round is the fire model's
// (`Terrain::roof_over`), and whether it burns is data only (`RoofKind::burns`).

/// A fire port through a wall at `at` (a point on the wall's centre line).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loophole {
    pub at: V2,
    /// Height of the hole's bottom over the ground at the wall, m.
    pub sill_m: f64,
    /// Height of the hole, m.
    pub height_m: f64,
    /// Width of the hole, m (under a man's shoulders: he cannot pass it).
    pub width_m: f64,
}

/// What a roof is made of (data only: whether it burns; the fire model reads the rest).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoofKind { Thatch, Timber, Tile, Slate, Iron, Concrete }

pub const ROOF_KINDS: &[&str] = &["thatch", "timber", "tile", "slate", "iron", "concrete"];

impl RoofKind {
    pub fn named(s: &str) -> Option<RoofKind> {
        Some(match s { "thatch" => RoofKind::Thatch, "timber" => RoofKind::Timber, "tile" => RoofKind::Tile, "slate" => RoofKind::Slate, "iron" => RoofKind::Iron, "concrete" => RoofKind::Concrete, _ => return None })
    }
    /// Thatch and shingle or plank roofs burn (Rorke's Drift's hospital, 1879; grade A for the
    /// kind); tile, slate, corrugated iron and concrete do not.
    pub fn burns(self) -> bool { matches!(self, RoofKind::Thatch | RoofKind::Timber) }
}

/// A roof over a closed outline, at `eaves_m` over the ground (the walls' height).
#[derive(Clone, Debug, PartialEq)]
pub struct Roof {
    pub outline: Vec<V2>,
    pub eaves_m: f64,
    pub kind: RoofKind,
    /// Bounding box of the outline (min, max).
    pub bbox: (V2, V2),
}

impl Roof {
    pub fn new(outline: Vec<V2>, eaves_m: f64, kind: RoofKind) -> Roof {
        let mut lo = V2::new(f64::INFINITY, f64::INFINITY);
        let mut hi = V2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &outline { lo = V2::new(lo.x.min(p.x), lo.y.min(p.y)); hi = V2::new(hi.x.max(p.x), hi.y.max(p.y)); }
        Roof { outline, eaves_m, kind, bbox: (lo, hi) }
    }
    /// Is p under the roof (inside the outline; even-odd rule)?
    pub fn covers(&self, p: V2) -> bool {
        if p.x < self.bbox.0.x || p.x > self.bbox.1.x || p.y < self.bbox.0.y || p.y > self.bbox.1.y { return false }
        let n = self.outline.len();
        let mut inside = false;
        for k in 0..n {
            let (a, b) = (self.outline[k], self.outline[(k + 1) % n]);
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y) { inside = !inside }
        }
        inside
    }
}

impl Loophole {
    /// Does the line a→b cross wall `w` through this hole? `t`, `u`: where it crosses the wall's
    /// centre line (along a→b, along the wall), `z` its height there, `g` the ground there.
    pub fn passes(&self, w: &Wall, a: V2, b: V2, u: f64, z: f64, g: f64) -> bool {
        if z < g + self.sill_m || z > g + self.sill_m + self.height_m { return false }
        let wd = (w.b - w.a).norm();
        let (d, _) = crate::geom::point_segment(self.at, w.a, w.b);
        if d > 0.5 * w.thickness_m + 0.05 { return false }
        let p = w.a.lerp(w.b, u);
        let along = (p - self.at).dot(wd).abs();
        let dir = (b - a).norm();
        let cos = dir.dot(wd.perp()).abs();
        if cos < 1e-6 { return false }
        let tan = dir.dot(wd).abs() / cos;
        along + 0.5 * w.thickness_m * tan <= 0.5 * self.width_m
    }
}

// ------------------------------------------------------------------ excavations
//
// Dug positions: foxholes, trenches, weapon pits. A man in one stands on its floor (or on its
// fire step), so his feet are below ground: his body spans [base, base + posture height] with
// base = ground − floor depth. The cut's walls are solid ground; the spoil thrown up round it
// is a low parapet; log cover over a hole is a roof at ground level.
//
// Dimensions (grade D unless stated). FM 21-100, *Soldier's Handbook* (1941), and FM 5-15,
// *Field Fortifications* (1944), describe the standing foxhole as "deep enough for a man to stand
// and fire with only his head and shoulders exposed", about 4–4.5 ft (1.2–1.4 m) deep, the
// spoil kept low and camouflaged; a fire trench is about 4.5–5 ft deep with a fire step, and a
// parapet of earth at least 3 ft thick stops rifle bullets (the same 0.9 m as
// `Material::Earth::stop_thickness_m`). Figures quoted from memory of those manuals, not
// checked against the text: hence grade D. Head and shoulders of a 1.75 m man: the top
// ~0.40 m (shoulder height ≈ 0.82 × stature, anthropometric rule of thumb, grade C).

/// Height above the floor of a standing man's top, m (`Posture::Standing.top_m()`).
pub const STAND_TOP_M: f64 = 1.75;
/// What a man standing to fire shows above the parapet crest: head and shoulders, m (grade C/D).
pub const FIRE_SHOW_M: f64 = 0.40;
/// Width of the spoil parapet round a cut, m: at least 3 ft of earth to stop rifle fire
/// (FM 5-15, 1944, from memory; grade D).
pub const PARAPET_WIDTH_M: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExcavationKind { Foxhole, Trench, MgPit, GunPit }

/// A dug position. Its outline is a centre line (`trace`) with a width: one point makes a round
/// pit, two or more a slot or a trench (a zig-zag trace gives traverses).
#[derive(Clone, Debug, PartialEq)]
pub struct Excavation {
    pub kind: ExcavationKind,
    trace: Vec<V2>,
    /// Width of the cut at ground level, m.
    pub width_m: f64,
    /// Depth of the floor below ground, m.
    pub depth_m: f64,
    /// Height of the spoil parapet above ground round the cut, m.
    pub parapet_height_m: f64,
    /// A step along the wall to stand on and fire (trenches, weapon pits).
    pub has_fire_step: bool,
    /// Thickness of overhead cover (logs and earth) over the hole, m; 0 = open.
    pub overhead_cover_m: f64,
    /// Bounding box of the cut and its parapet (min, max), m.
    bbox: (V2, V2),
}

impl Excavation {
    pub fn new(kind: ExcavationKind, trace: Vec<V2>, width_m: f64, depth_m: f64, parapet_height_m: f64, has_fire_step: bool, overhead_cover_m: f64) -> Excavation {
        assert!(!trace.is_empty(), "an excavation needs a trace");
        let r = 0.5 * width_m + PARAPET_WIDTH_M;
        let mut lo = V2::new(f64::INFINITY, f64::INFINITY);
        let mut hi = V2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &trace { lo = V2::new(lo.x.min(p.x - r), lo.y.min(p.y - r)); hi = V2::new(hi.x.max(p.x + r), hi.y.max(p.y + r)); }
        Excavation { kind, trace, width_m, depth_m, parapet_height_m, has_fire_step, overhead_cover_m, bbox: (lo, hi) }
    }
    /// A one-man standing foxhole (FM 21-100, 1941; FM 5-15, 1944): 0.9 m across, 1.2 m deep
    /// (4 ft), spoil kept to a 0.15 m parapet. Standing on the floor a 1.75 m man shows the top
    /// 0.40 m above the parapet; kneeling he is 0.2 m below it. Grade D.
    pub fn foxhole(at: V2, overhead_cover_m: f64) -> Excavation {
        Excavation::new(ExcavationKind::Foxhole, vec![at], 0.9, 1.2, 0.15, false, overhead_cover_m)
    }
    /// A fire trench along `trace` (FM 5-15, 1944): 1.2 m wide at the top, 1.5 m deep (5 ft), a
    /// 0.3 m parapet (logs, sandbags), with a fire step. Grade D.
    pub fn trench(trace: Vec<V2>) -> Excavation {
        Excavation::new(ExcavationKind::Trench, trace, 1.2, 1.5, 0.3, true, 0.0)
    }
    /// A machine-gun pit: a round pit 1.8 m across for the gun and two numbers, 1.2 m deep,
    /// fire step, 0.3 m parapet. Grade D.
    pub fn mg_pit(at: V2) -> Excavation {
        Excavation::new(ExcavationKind::MgPit, vec![at], 1.8, 1.2, 0.3, true, 0.0)
    }
    /// A field-gun or howitzer pit: ~7 m across, dug 0.6 m down, a 0.6 m sandbag or spoil
    /// parapet; the crew works standing. Grade D.
    pub fn gun_pit(at: V2) -> Excavation {
        Excavation::new(ExcavationKind::GunPit, vec![at], 7.0, 0.6, 0.6, false, 0.0)
    }
    pub fn trace(&self) -> &[V2] { &self.trace }
    /// (min, max) corners of the cut and its parapet.
    pub fn bbox(&self) -> (V2, V2) { self.bbox }
    /// Depth below ground of the place a man stands to fire: the fire step if there is one
    /// (FIRE_SHOW_M above the parapet), else the floor, m.
    pub fn stand_depth_m(&self) -> f64 {
        if self.has_fire_step { (STAND_TOP_M - FIRE_SHOW_M - self.parapet_height_m).clamp(0.0, self.depth_m) } else { self.depth_m }
    }
    /// Depth below ground of a man's feet in this posture: standing he is on the fire step,
    /// otherwise crouched or lying on the floor, m.
    pub fn floor_depth_m(&self, posture: Posture) -> f64 {
        if posture == Posture::Standing { self.stand_depth_m() } else { self.depth_m }
    }
    /// Distance from the centre line, m.
    pub fn dist(&self, p: V2) -> f64 {
        if self.trace.len() == 1 { return p.dist(self.trace[0]) }
        self.trace.windows(2).map(|s| crate::geom::point_segment(p, s[0], s[1]).0).fold(f64::INFINITY, f64::min)
    }
    fn in_bbox(&self, p: V2) -> bool { p.x >= self.bbox.0.x && p.y >= self.bbox.0.y && p.x <= self.bbox.1.x && p.y <= self.bbox.1.y }
    /// Is p inside the cut (within half its width of the centre line)?
    pub fn contains(&self, p: V2) -> bool { self.in_bbox(p) && self.dist(p) <= 0.5 * self.width_m }
    /// Nearest point inside the cut to p (0.1 m in from the edge).
    pub fn snap(&self, p: V2) -> V2 {
        let (mut best, mut on) = (f64::INFINITY, self.trace[0]);
        if self.trace.len() > 1 {
            for s in self.trace.windows(2) {
                let (d, t) = crate::geom::point_segment(p, s[0], s[1]);
                if d < best { best = d; on = s[0].lerp(s[1], t); }
            }
        } else { best = p.dist(on); }
        let r = (0.5 * self.width_m - 0.1).max(0.0);
        if best <= r { p } else { on + (p - on).norm() * r }
    }
    /// Parameter intervals [t0, t1] ⊂ [0, 1] of the segment a→b inside the cut widened by
    /// `extra` m (0: the cut itself; PARAPET_WIDTH_M: cut and parapet), merged and sorted.
    fn intervals(&self, a: V2, b: V2, extra: f64, out: &mut Vec<(f64, f64)>) {
        out.clear();
        let r = 0.5 * self.width_m + extra;
        if self.trace.len() == 1 {
            if let Some(iv) = ray_capsule(a, b, self.trace[0], self.trace[0], r) { out.push(iv) }
        } else {
            for s in self.trace.windows(2) { if let Some(iv) = ray_capsule(a, b, s[0], s[1], r) { out.push(iv) } }
        }
        if out.len() > 1 {
            out.sort_by(|x, y| x.0.total_cmp(&y.0));
            let mut k = 0;
            for i in 1..out.len() {
                if out[i].0 <= out[k].1 { out[k].1 = out[k].1.max(out[i].1) } else { k += 1; out[k] = out[i]; }
            }
            out.truncate(k + 1);
        }
    }
}

/// Segment a→b (parameter t in [0,1]) against the capsule of radius r round segment p→q:
/// the interval of t inside it, if any. The capsule is convex, so the interval is the hull of
/// the intervals inside its two end discs and its rectangle.
fn ray_capsule(a: V2, b: V2, p: V2, q: V2, r: f64) -> Option<(f64, f64)> {
    let d = b - a;
    if d.len2() < 1e-18 {
        return (crate::geom::point_segment(a, p, q).0 <= r).then_some((0.0, 1.0));
    }
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut disc = |c: V2| {
        let f = a - c;
        let (qa, qb, qc) = (d.dot(d), 2.0 * f.dot(d), f.dot(f) - r * r);
        let disc = qb * qb - 4.0 * qa * qc;
        if disc >= 0.0 {
            let s = disc.sqrt();
            lo = lo.min((-qb - s) / (2.0 * qa));
            hi = hi.max((-qb + s) / (2.0 * qa));
        }
    };
    disc(p);
    if q != p { disc(q); }
    let l = p.dist(q);
    if l > 1e-9 {
        let u = (q - p) * (1.0 / l);
        let v = u.perp();
        let (ou, ov) = ((a - p).dot(u), (a - p).dot(v));
        let (du, dv) = (d.dot(u), d.dot(v));
        let (mut t0, mut t1) = (f64::NEG_INFINITY, f64::INFINITY);
        let mut ok = true;
        for (o, dd, mn, mx) in [(ou, du, 0.0, l), (ov, dv, -r, r)] {
            if dd.abs() < 1e-12 {
                if o < mn || o > mx { ok = false }
            } else {
                let (x, y) = ((mn - o) / dd, (mx - o) / dd);
                t0 = t0.max(x.min(y));
                t1 = t1.min(x.max(y));
            }
        }
        if ok && t0 <= t1 { lo = lo.min(t0); hi = hi.max(t1); }
    }
    let (lo, hi) = (lo.max(0.0), hi.min(1.0));
    (lo <= hi).then_some((lo, hi))
}

#[derive(Clone, Debug)]
pub struct Terrain {
    /// Grid spacing, m.
    pub cell_m: f64,
    pub nx: usize,
    pub ny: usize,
    /// Ground height above datum at grid nodes, m.
    pub height_m: Raster<f32>,
    /// Vegetation height above ground per cell, m.
    pub veg_height_m: Raster<f32>,
    /// Optical extinction coefficient of the vegetation per cell, 1/m. Transmittance through
    /// a path of length L inside vegetation is exp(-k L). Open field ~0; crops ~0.05; dense wood ~0.15.
    pub veg_extinction: Raster<f32>,
    pub walls: Vec<Wall>,
    /// Dug positions (foxholes, trenches, weapon pits). Empty on ground without fieldworks, where
    /// every query below behaves exactly as it did before excavations existed.
    pub excavations: Vec<Excavation>,
    /// Spatial index of `walls` (performance only; see `crate::wallgrid`).
    pub wall_grid: crate::wallgrid::WallGrid,
    /// Amplitude of the ground's micro-relief, m: folds, furrows, hoof-trodden hummocks and
    /// tussock lines far below the height grid's resolution. 0 (the default) is a billiard
    /// table. See `relief_mask_m` and `RELIEF_OPEN_FIELD`.
    pub relief_m: f64,
    /// Obstacles to movement that do not stop sight or fire (barbed-wire entanglements). Empty
    /// on ground without them, where movement is exactly as before obstacles existed.
    pub obstacles: Vec<Obstacle>,
    /// Depth of standing water at each grid node, m (`[[map.water]]`; the ground height there is
    /// the water's surface). Empty on maps without water. Read by the replay export only: the
    /// kernel reads water through `going` and the edges of deep water.
    pub water_m: Vec<f32>,
    /// Bridge decks (`[[map.bridge]]`): centre line from, to and width, m. Their cells are a road
    /// (`going`); kept here for the replay export.
    pub bridges: Vec<(V2, V2, f64)>,
    /// Feature version: bumped by every change made through the mutation API (`add_wall`,
    /// `remove_wall`, `alter_wall`, the same for excavations and obstacles, `cut_gaps`,
    /// `cut_obstacles`). Caches of anything derived from features key on it. Pushing to the
    /// vectors directly (scenario builders, before a run) does not bump it.
    pub version: u64,
    /// Bumped by the changes that can alter a sight line (walls, excavations; not obstacle belts,
    /// which do not stop sight). The senses' sight cache keys on it.
    pub sight_version: u64,
    /// Rules of the map; all off by default (men walk through walls, controllers read truth).
    pub rules: TerrainRules,
    /// One starting feature set and the edits made through the mutation API.
    /// Kept only with `rules.believed_maps`. Personal maps replay the observed subset.
    pub changes: Vec<Change>,
    /// Going of the vegetation per cell (`Going`): 0 none given (read from the optics, as before
    /// going existed: `Going::from_optics`), k > 0 the entry `goings[k - 1]`. Empty when no cell
    /// has any (every cell 0).
    pub going: Raster<u8>,
    pub goings: Vec<Going>,
    /// Damage done to walls (structures, docs/14 §12): one record per spot struck, the
    /// equivalent contact charge accumulated there. Empty until something strikes a wall with
    /// `rules.walls_damage`.
    pub wall_damage: Vec<WallDamage>,
    /// The wood in the map's hedges (`HedgeWood`): stems and trunks that stop or turn rounds.
    pub hedge: HedgeWood,
    /// Fire ports through walls (`Loophole`); empty: every wall is whole to sight and fire.
    pub loopholes: Vec<Loophole>,
    /// Roofs over buildings (`Roof`); empty: nothing over any outline.
    pub roofs: Vec<Roof>,
}

// ------------------------------------------------------------------ going (trafficability)
//
// What vegetation does to movement, apart from what it hides (`veg_extinction` is optical). A
// cell's going is a description of what is on the ground: stems (spacing, trunk diameter, in
// rows or at random), low growth (brush, crops, bramble), the ground itself, and a road or track
// through it. Men and vehicles read the same description (`Going::foot`, rb-core platform
// `vehicle_going_mps`). Scenario files give a `kind` with defaults (`Going::kind`) and may
// override each field. A cell with none given keeps the law of before: men slowed by the optical
// extinction (`foot_legacy`), vehicles by the kind inferred from height and extinction
// (`Going::from_optics`). Grades: D throughout (field manuals and forestry rules of thumb, docs/14 §11).

/// A road or track through a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Way { #[default] None, Track, Road }

/// Going of a cell's vegetation (see above).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Going {
    /// Mean spacing of stems (trunks) a vehicle must go round or push over, m (0: none).
    pub stem_spacing_m: f64,
    /// Their diameter at breast height, m.
    pub stem_diam_m: f64,
    /// Low growth that hinders walking and, less, driving (brush, bramble, standing crops), 0..1.
    pub brush: f64,
    /// Speed factor of the ground itself, 0..1 (1 firm; a soft forest floor or wet meadow less).
    pub ground: f64,
    pub way: Way,
}

/// The kinds a scenario may name, with their default going (grade D: stem spacings and
/// diameters are typical forestry figures, 400-600 stems/ha of 30-40 cm in a mature stand, an
/// orchard planted 8-10 m apart, a young plantation 1.5 m apart).
pub const GOING_KINDS: &[&str] = &["open", "crops", "orchard", "hedgerow", "plantation", "forest", "brush", "track", "road"];

impl Going {
    pub const OPEN: Going = Going { stem_spacing_m: 0.0, stem_diam_m: 0.0, brush: 0.0, ground: 1.0, way: Way::None };
    /// Defaults of a named kind (`GOING_KINDS`).
    pub fn kind(name: &str) -> Option<Going> {
        let g = |s: f64, d: f64, brush: f64, ground: f64| Going { stem_spacing_m: s, stem_diam_m: d, brush, ground, way: Way::None };
        Some(match name {
            "open" => Going::OPEN,
            "crops" => g(0.0, 0.0, 0.1, 1.0),
            "orchard" => g(9.0, 0.25, 0.05, 1.0),
            "hedgerow" => g(1.2, 0.15, 0.8, 1.0),
            "plantation" => g(1.5, 0.08, 0.4, 0.95),
            "forest" => g(4.5, 0.35, 0.25, 0.9),
            "brush" => g(2.0, 0.05, 0.4, 1.0),
            "track" => Going { way: Way::Track, ground: 0.95, ..Going::OPEN },
            "road" => Going { way: Way::Road, ..Going::OPEN },
            _ => return None,
        })
    }
    /// The going a cell with no description is taken to have, from its optics (for vehicles; men
    /// keep `foot_legacy`): tall dense growth a forest, tall thin growth an orchard, low growth
    /// brush or crops.
    pub fn from_optics(vh: f64, vk: f64) -> Going {
        if vk <= 0.0 { Going::OPEN }
        else if vh > 2.0 { Going::kind(if vk >= 0.1 { "forest" } else { "orchard" }).unwrap() }
        else if vh > 0.5 { Going::kind(if vk >= 0.08 { "brush" } else { "crops" }).unwrap() }
        else { Going::OPEN }
    }
    /// Speed factor for a man on foot (1 in the open): low growth hinders most, stems a little
    /// (each metre crossed brings 1/spacing of them to step round), and the ground.
    pub fn foot(&self) -> f64 {
        if self.way != Way::None { return self.ground }
        let stems = if self.stem_spacing_m > 0.0 { 0.5 / self.stem_spacing_m.max(0.5) } else { 0.0 };
        self.ground / (1.0 + 2.0 * self.brush + stems)
    }
}

/// A man wading: his speed over his speed on firm ground at water `depth_m` deep (piecewise
/// linear between the points; past the last he swims or is carried: the floor of `Going::ground`).
/// Grade D: walking in water at a self-selected pace falls to about half the speed on land at
/// waist depth (aquatic-treadmill and pool studies, e.g. Masumoto et al. 2004, Barela et al.
/// 2006: 0.5-0.7 m/s against 1.2-1.4 m/s); knee-deep water costs about a quarter; at chest
/// depth a loaded man barely keeps his feet (field manuals' fording limit, FM 90-13: men wade
/// to about 1.2 m with equipment held up). Read by `[[map.water]]` (rb-data scenario).
pub const WADE_FOOT: [(f64, f64); 6] = [(0.0, 1.0), (0.2, 0.9), (0.5, 0.72), (0.9, 0.5), (1.3, 0.25), (1.5, 0.05)];

/// `WADE_FOOT` at a depth, m.
pub fn wade_foot(depth_m: f64) -> f64 {
    let d = depth_m.max(0.0);
    for w in WADE_FOOT.windows(2) {
        if d <= w[1].0 { return w[0].1 + (w[1].1 - w[0].1) * (d - w[0].0) / (w[1].0 - w[0].0) }
    }
    WADE_FOOT[WADE_FOOT.len() - 1].1
}

/// The law of men's speed in vegetation before going existed (from the optics): kept for cells
/// with no going given, so maps without it move men exactly as before.
pub fn foot_legacy(vh: f64, vk: f64) -> f64 { if vh > 0.3 { 1.0 / (1.0 + 4.0 * vk) } else { 1.0 } }

/// Damage at one spot of a wall (structures, docs/14 §12): where (on the wall's line), the height
/// struck, the wall's material and thickness there, and the equivalent contact charge, kg TNT,
/// accumulated by the bursts and shots that struck it.
#[derive(Clone, Debug)]
pub struct WallDamage {
    pub at: V2,
    /// Unit vector along the wall.
    pub along: V2,
    pub z_m: f64,
    pub material: Material,
    pub thickness_m: f64,
    pub height_m: f64,
    pub charge_kg: f64,
    /// State reached: 0 intact (cratered), 1 holed, 2 breached, 3 collapsed.
    pub state: u8,
    /// Width of the opening made, m.
    pub open_m: f64,
}

/// Name of a `WallDamage::state`.
pub fn wall_state_name(s: u8) -> &'static str { ["cratered", "holed", "breached", "collapsed"][s.min(3) as usize] }

/// Rules of a map (scenario or pack options). Default: all off, the behaviour before they existed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TerrainRules {
    /// Walls block movement (docs/09 WP 3.2): a man routes to a gap or climbs, at the cost of
    /// `Wall::climb_s` (kernel `movement`, `crate::nav`). Off: he walks through walls.
    pub walls_block: bool,
    /// Controllers read the starting map updated by personal observations
    /// (`crate::believed`). When disabled, they read the current world.
    pub believed_maps: bool,
    /// Walls take damage (structures, docs/14 §12): HE bursts, shots and vehicles pushing
    /// through hole, breach or bring down sections. Off: walls are indestructible except for
    /// gaps cut on purpose (as before).
    pub walls_damage: bool,
}

/// The features a mutation can change.
#[derive(Clone, Debug, Default)]
pub struct Features {
    pub walls: Vec<Wall>,
    pub excavations: Vec<Excavation>,
    pub obstacles: Vec<Obstacle>,
}

mod history;
mod raster;
pub use history::Change;
pub use raster::Raster;

// ------------------------------------------------------------------ obstacles
//
// An obstacle belt (a barbed-wire entanglement) hinders movement but not sight or fire: a man
// inside it, away from its gaps, moves at most `pass_speed_mps` (picking his way through,
// cutting, or caught on it). Gaps are cut through it before the action (by shellfire or by
// patrols with cutters) or during it (`Terrain::cut_obstacles`, a shell bursting in the belt).
// Men know where the gaps are (the wire is in plain sight by day, gaps are reconnoitred and
// marked with tape for a raid) and route through them (`Terrain::obstacle_detour`).

/// A straight belt of obstacle from `a` to `b`, `depth_m` deep across the line (centred on it),
/// with gaps: (distance of the gap's centre along the line from `a`, width), m.
#[derive(Clone, Debug, PartialEq)]
pub struct Obstacle {
    pub a: V2,
    pub b: V2,
    pub depth_m: f64,
    /// Highest speed of a man inside the belt away from a gap, m/s.
    pub pass_speed_mps: f64,
    pub gaps: Vec<(f64, f64)>,
    /// What the wire is (docs/20 §2): how it catches men, how fast it is cut. None: a plain
    /// belt (a pass speed only), as before wire kinds existed.
    pub wire: Option<crate::engineering::WireSpec>,
}

impl Obstacle {
    pub fn len(&self) -> f64 { self.a.dist(self.b) }
    pub fn dir(&self) -> V2 { (self.b - self.a).norm() }
    /// (along the line from `a`, signed distance across it) of `p`.
    pub fn frame(&self, p: V2) -> (f64, f64) { let d = self.dir(); let r = p - self.a; (r.dot(d), d.cross(r)) }
    /// Is `p` within the belt (gaps included)?
    pub fn covers(&self, p: V2) -> bool {
        let (s, n) = self.frame(p);
        s >= 0.0 && s <= self.len() && n.abs() <= 0.5 * self.depth_m
    }
    /// Is `p` within `margin` m of the belt (its footprint grown by `margin` all round)?
    pub fn covers_within(&self, p: V2, margin: f64) -> bool {
        let (s, n) = self.frame(p);
        s >= -margin && s <= self.len() + margin && n.abs() <= 0.5 * self.depth_m + margin
    }
    /// Is `p` within a gap's lane (the gap's width, across the whole belt)?
    pub fn in_gap(&self, p: V2) -> bool {
        let (s, _) = self.frame(p);
        self.gaps.iter().any(|&(c, w)| (s - c).abs() <= 0.5 * w)
    }
    /// Does the belt hinder a man at `p` (inside it and not in a gap)?
    pub fn hinders(&self, p: V2) -> bool { self.covers(p) && !self.in_gap(p) }
    /// Does the straight path `from`–`to` cross the belt outside its gaps (sampled every metre)?
    pub fn blocks_path(&self, from: V2, to: V2) -> bool {
        let n = (from.dist(to).ceil() as usize).max(1);
        (0..=n).any(|i| self.hinders(from.lerp(to, i as f64 / n as f64)))
    }
    /// The two ends of gap `g`'s lane, a metre outside the belt on either side: (on the side
    /// of `from`, on the far side).
    pub fn gap_ends(&self, g: usize, from: V2) -> (V2, V2) {
        let d = self.dir();
        let c = self.a + d * self.gaps[g].0;
        let off = d.perp() * (0.5 * self.depth_m + 1.0);
        let (p, q) = (c + off, c - off);
        if from.dist(p) <= from.dist(q) { (p, q) } else { (q, p) }
    }
}

impl Terrain {
    /// The speed limit obstacles put on a man at `p`, m/s (None: no obstacle hinders him).
    pub fn obstacle_speed(&self, p: V2) -> Option<f64> {
        self.obstacles.iter().filter(|o| o.hinders(p)).map(|o| o.pass_speed_mps).reduce(f64::min)
    }

    /// Where a man at `from` heading for `to` should make for, given the obstacle belts: `to`
    /// itself if no belt lies across his way; else the near end of the gap that makes his way
    /// shortest, or its far end once he is at the near end. In a belt, he leaves it on the side
    /// he is going to: along the centre of the gap's lane if he is in one; caught in the wire,
    /// by stepping sideways into a lane if one is nearer than the edge of the belt, else
    /// straight across. Unchanged (`to`) on ground without obstacles.
    pub fn obstacle_detour(&self, from: V2, to: V2) -> V2 {
        for o in &self.obstacles {
            if o.covers(from) {
                let (s, n) = o.frame(from);
                let (_, nt) = o.frame(to);
                if nt.abs() <= 0.5 * o.depth_m { continue }
                let side = if nt != 0.0 { nt.signum() } else { n.signum() };
                let (d, out) = (o.dir(), side * (0.5 * o.depth_m + 1.0));
                // nearest lane: (centre along, half width)
                let lane = o.gaps.iter().map(|&(c, w)| (c, 0.5 * w)).min_by(|x, y| (s - x.0).abs().total_cmp(&(s - y.0).abs()));
                return match lane {
                    Some((c, hw)) if (s - c).abs() <= hw => o.a + d * c + d.perp() * out,
                    Some((c, hw)) if (s - c).abs() - hw < (out - n).abs() => {
                        // a step into the lane, half a metre inside its edge
                        let into = c + (s - c).signum() * (hw - 0.5).max(0.0);
                        o.a + d * into + d.perp() * n
                    }
                    _ => from + d.perp() * (out - n),
                };
            }
            if o.gaps.is_empty() || !o.blocks_path(from, to) { continue }
            let best = (0..o.gaps.len()).map(|g| (g, o.gap_ends(g, from))).min_by(|x, y| {
                let len = |e: &(V2, V2)| from.dist(e.0) + e.0.dist(e.1) + e.1.dist(to);
                len(&x.1).total_cmp(&len(&y.1))
            });
            if let Some((_, (near, far))) = best {
                return if from.dist(near) <= 1.5 { far } else { near };
            }
        }
        to
    }

    /// A burst at `at` cuts a gap `width` m wide through every belt it falls in (shellfire
    /// cutting wire). Returns whether any belt was cut.
    pub fn cut_obstacles(&mut self, at: V2, width: f64) -> bool {
        if !self.obstacles.iter().any(|o| o.covers(at) && !o.in_gap(at)) { return false }
        self.edit_at(at, Touch::Obstacles, move |t| {
            for o in t.obstacles.iter_mut() {
                if !o.covers(at) || o.in_gap(at) { continue }
                let (s, _) = o.frame(at);
                o.gaps.push((s, width));
            }
        });
        true
    }
}

/// Micro-relief amplitude of farmland (pasture, stubble, plough): the height of the fold of
/// ground in front of a man lying on it is taken as uniform in [0, this]. Estimate (grade D):
/// plough furrows and ridges stand 0.15-0.3 m, trodden pasture and tussock lines 0.1-0.2 m; period
/// infantry manuals stress that a fold of a few inches hides and shields a prone man (FM 21-75,
/// 1944, and FM 7-10 on use of cover: the text was not checked for a figure). It does the job
/// of target exposure in the fire fight: ORO-T-160 Table 1's Ph is for a fully exposed
/// silhouette on a range, while the commonest combat target is a man lying in a field.
pub const RELIEF_OPEN_FIELD: crate::data::Param = crate::data::Param::new(0.25, "m", crate::data::Grade::D, "micro-relief amplitude of farmland; estimate, see doc comment");
/// Horizontal size of one micro-relief fold (correlation length), m. Grade D estimate: plough
/// ridges and hummocks repeat every 1-3 m.
pub const RELIEF_CELL: crate::data::Param = crate::data::Param::new(2.0, "m", crate::data::Grade::D, "micro-relief correlation length; estimate");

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
        Terrain { cell_m, nx, ny, height_m: vec![0.0; nx * ny].into(), veg_height_m: vec![0.0; nx * ny].into(), veg_extinction: vec![0.0; nx * ny].into(), walls: vec![], excavations: vec![], wall_grid: Default::default(), relief_m: 0.0, obstacles: vec![], version: 0, sight_version: 0, rules: TerrainRules::default(), changes: vec![], going: vec![].into(), goings: vec![], wall_damage: vec![], hedge: HedgeWood::FIELD, loopholes: vec![], roofs: vec![], water_m: vec![], bridges: vec![] }
    }
    pub fn width_m(&self) -> f64 { (self.nx - 1) as f64 * self.cell_m }
    pub fn depth_m(&self) -> f64 { (self.ny - 1) as f64 * self.cell_m }
    pub fn contains(&self, p: V2) -> bool { p.x >= 0.0 && p.y >= 0.0 && p.x <= self.width_m() && p.y <= self.depth_m() }
    pub fn clamp(&self, p: V2) -> V2 { V2::new(p.x.clamp(0.0, self.width_m()), p.y.clamp(0.0, self.depth_m())) }
    fn idx(&self, i: usize, j: usize) -> usize { j.min(self.ny - 1) * self.nx + i.min(self.nx - 1) }
    fn cell_of(&self, p: V2) -> (usize, usize) {
        // Float-to-usize truncates and saturates negative coordinates at zero.
        let i = ((p.x / self.cell_m) as usize).min(self.nx - 1);
        let j = ((p.y / self.cell_m) as usize).min(self.ny - 1);
        (i, j)
    }
    /// Are a and b in the same cell (same vegetation, `veg_at`)?
    pub fn same_cell(&self, a: V2, b: V2) -> bool { self.cell_of(a) == self.cell_of(b) }
    /// Ground height at p (bilinear), m.
    pub fn ground(&self, p: V2) -> f64 { self.ground_cell(p).0 }

    /// Ground and the vegetation cell at the same point. At the far edge the
    /// last cell still supplies vegetation, but ground interpolates from the
    /// penultimate node. Keep the divisions exact at cell boundaries.
    #[inline]
    fn ground_cell(&self, p: V2) -> (f64, usize) {
        let fx = (p.x / self.cell_m).clamp(0.0, (self.nx - 1) as f64);
        let fy = (p.y / self.cell_m).clamp(0.0, (self.ny - 1) as f64);
        let (ci, cj) = (fx as usize, fy as usize);
        let i = ci.min(self.nx.saturating_sub(2));
        let j = cj.min(self.ny.saturating_sub(2));
        let tx = fx - i as f64; let ty = fy - j as f64;
        let h = |a, b| self.height_m[self.idx(a, b)] as f64;
        let h0 = h(i, j) * (1.0 - tx) + h(i + 1, j) * tx;
        let h1 = h(i, j + 1) * (1.0 - tx) + h(i + 1, j + 1) * tx;
        (h0 * (1.0 - ty) + h1 * ty, cj * self.nx + ci)
    }
    pub fn veg_at(&self, p: V2) -> (f64, f64) {
        let (i, j) = self.cell_of(p);
        let k = self.idx(i, j);
        (self.veg_height_m[k] as f64, self.veg_extinction[k] as f64)
    }
    /// The stems of the going at p as the scenario describes it (`[[map.vegetation]] kind`, a
    /// trunk field that stops or turns rounds, rb-effects ballistics): stems per m², their
    /// diameter and the vegetation's height, m. None where the going is inferred from the
    /// optics (the law of before: such woods stop nothing) or has no stems.
    pub fn stems_at(&self, p: V2) -> Option<(f64, f64, f64)> {
        let (i, j) = self.cell_of(p);
        let k = self.idx(i, j);
        let g = self.going.get(k).copied().unwrap_or(0);
        if g == 0 { return None }
        let go = self.goings[g as usize - 1];
        if go.stem_spacing_m <= 0.0 || go.stem_diam_m <= 0.0 { return None }
        Some((1.0 / (go.stem_spacing_m * go.stem_spacing_m), go.stem_diam_m, self.veg_height_m[k] as f64))
    }
    /// Going at p (`Going`): the description given, else the one inferred from the optics.
    pub fn going_at(&self, p: V2) -> Going {
        let (i, j) = self.cell_of(p);
        let k = self.idx(i, j);
        match self.going.get(k).copied().unwrap_or(0) {
            0 => Going::from_optics(self.veg_height_m[k] as f64, self.veg_extinction[k] as f64),
            g => self.goings[g as usize - 1],
        }
    }
    /// Speed factor of a man on foot at p from the vegetation (1 in the open): the going given,
    /// else the law of before (`foot_legacy`).
    pub fn foot_going(&self, p: V2) -> f64 {
        let (i, j) = self.cell_of(p);
        let k = self.idx(i, j);
        match self.going.get(k).copied().unwrap_or(0) {
            0 => foot_legacy(self.veg_height_m[k] as f64, self.veg_extinction[k] as f64),
            g => self.goings[g as usize - 1].foot(),
        }
    }
    /// Set the going of the cell at grid node (i, j) (scenario builders): its index in `goings`
    /// (added if new).
    pub fn set_going(&mut self, k: usize, g: Going) {
        if self.going.is_empty() { self.going = vec![0; self.nx * self.ny].into(); }
        let gi = match self.goings.iter().position(|x| *x == g) { Some(i) => i, None => { assert!(self.goings.len() < 255, "too many kinds of going"); self.goings.push(g); self.goings.len() - 1 } };
        self.going[k] = (gi + 1) as u8;
    }
    /// Height of the micro-relief fold that masks the lowest part of a man lying (or standing)
    /// at p, m above the ground: uniform in [0, relief_m], fixed per `RELIEF_CELL` square of
    /// ground (a fixed property of the terrain, the same in every run). 0 inside an excavation
    /// (its parapet is the cover there) and when the terrain has no micro-relief.
    pub fn relief_mask_m(&self, p: V2) -> f64 {
        if self.relief_m <= 0.0 || self.excavation_at(p).is_some() { return 0.0 }
        let c = RELIEF_CELL.v();
        let (i, j) = ((p.x / c).floor() as i64 as u64, (p.y / c).floor() as i64 as u64);
        // splitmix64 of the cell index: a deterministic texture, no stored raster needed.
        let mut z = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ j.wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ 0x5DEE_CE66_D1CE_4E5B;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        self.relief_m * ((z >> 11) as f64 / (1u64 << 53) as f64)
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
        // Index (crate::wallgrid): skip runs of samples provably above every ground node and
        // vegetation top they can touch; valid only while every per-sample test below can fire
        // only below that top.
        let runs = self.sight_runs(a, b, n);
        let mut start = 1;
        while start < n {
            let (end, clear) = runs.run(start);
            if !clear {
                for s in start..end {
                    let p = a.lerp(b, s as f64 / n as f64);
                    let (g, cell) = self.ground_cell(p.xy());
                    if p.z < g && !self.cut_air(p) { return Sight { blocked: true, transmittance: 0.0 } }
                    let vk = self.veg_extinction[cell] as f64;
                    if vk > 0.0 && p.z < g + self.veg_height_m[cell] as f64 { optical_depth += vk * (len / n as f64); }
                }
            }
            start = end;
        }
        let dir = (b.xy() - a.xy()).norm();
        let opaque = self.any_wall_crossing(a.xy(), b.xy(), |_, w| {
            if let Some((t, u)) = seg_intersect(a.xy(), b.xy(), w.a, w.b) {
                let z = a.z + (b.z - a.z) * t;
                let g = self.ground(w.a.lerp(w.b, u));
                let top = g + w.height_m;
                if z < top {
                    if self.loopholes.iter().any(|l| l.passes(w, a.xy(), b.xy(), u, z, g)) { return false }
                    if w.material.opaque() { return true }
                    // (the path through the foliage, longer when seen obliquely: `Wall::path_m`)
                    optical_depth += w.material.optical_depth_per_m() * w.path_m(dir);
                }
            }
            false
        });
        if opaque || self.roof_block(a, b) { return Sight { blocked: true, transmittance: 0.0 } }
        if self.cut_block(a, b).is_some() { return Sight { blocked: true, transmittance: 0.0 } }
        Sight { blocked: false, transmittance: (-optical_depth).exp() }
    }

    /// Does the line a→b pass through a roof (from above the eaves to below them, or the
    /// reverse, inside the outline)? False on a map without roofs.
    pub fn roof_block(&self, a: V3, b: V3) -> bool {
        self.roofs.iter().any(|r| {
            let c = r.outline.first().map_or(0.0, |&p| self.ground(p)) + r.eaves_m;
            if (a.z - c) * (b.z - c) >= 0.0 { return false }
            let t = (c - a.z) / (b.z - a.z);
            r.covers(a.xy().lerp(b.xy(), t))
        })
    }
    /// The roof over p, if any (for the fire model: a round falling on a building meets it).
    pub fn roof_over(&self, p: V2) -> Option<&Roof> { self.roofs.iter().find(|r| r.covers(p)) }

    /// Obstacles crossed by a straight path a→b, sorted by t. Used for fire and splinters.
    pub fn crossings(&self, a: V3, b: V3) -> Vec<Crossing> {
        let mut out = Vec::new();
        let len = a.xy().dist(b.xy());
        let step = (self.cell_m * 0.5).max(0.5);
        let n = ((len / step).ceil() as usize).max(1);
        for s in 1..=n {
            let t = s as f64 / n as f64;
            let p = a.lerp(b, t);
            if p.z < self.ground(p.xy()) && !self.cut_air(p) { out.push(Crossing { t, kind: CrossingKind::Ground }); break; }
        }
        if let Some(t) = self.cut_block(a, b) {
            if out.first().is_none_or(|c| t < c.t) { out.clear(); out.push(Crossing { t, kind: CrossingKind::Ground }); }
        }
        let dir = (b.xy() - a.xy()).norm();
        self.for_walls_crossing(a.xy(), b.xy(), |index, w| {
            if let Some((t, u)) = seg_intersect(a.xy(), b.xy(), w.a, w.b) {
                let z = a.z + (b.z - a.z) * t;
                let g = self.ground(w.a.lerp(w.b, u));
                let top = g + w.height_m;
                if z < top && !self.loopholes.iter().any(|l| l.passes(w, a.xy(), b.xy(), u, z, g)) {
                    out.push(Crossing { t, kind: CrossingKind::Wall { index, path_thickness_m: w.path_m(dir) } });
                }
            }
        });
        out.sort_by(|x, y| x.t.partial_cmp(&y.t).unwrap());
        out
    }

    // ---------------------------------------------------------------- excavation queries

    /// The excavation p is in, if any (the deepest where two overlap).
    pub fn excavation_at(&self, p: V2) -> Option<&Excavation> {
        if self.excavations.is_empty() { return None }
        self.excavations.iter().filter(|e| e.contains(p)).max_by(|a, b| a.depth_m.total_cmp(&b.depth_m))
    }
    /// Floor depth below ground at p for a man in `posture` (0 outside any excavation), m.
    pub fn floor_depth(&self, p: V2, posture: Posture) -> f64 {
        self.excavation_at(p).map_or(0.0, |e| e.floor_depth_m(posture))
    }
    /// Height of a man's feet at p in `posture`, m above datum: ground, less the floor depth
    /// if he is in an excavation.
    pub fn base_z(&self, p: V2, posture: Posture) -> f64 { self.ground(p) - self.floor_depth(p, posture) }
    /// Height a grenade landing at p bursts from, before its burst height: the floor of an open
    /// cut (it drops in), else the ground (on top of log cover over a covered hole), m.
    pub fn burst_base(&self, p: V2) -> f64 {
        match self.excavation_at(p) { Some(e) if e.overhead_cover_m <= 0.0 => self.ground(p) - e.depth_m, _ => self.ground(p) }
    }
    /// Nearest point inside an excavation within `reach` m of p, if any.
    pub fn snap_into_cut(&self, p: V2, reach: f64) -> Option<V2> {
        self.excavations.iter()
            .filter(|e| e.dist(p) <= 0.5 * e.width_m + reach)
            .map(|e| e.snap(p))
            .min_by(|a, b| a.dist(p).total_cmp(&b.dist(p)))
    }
    /// Is the 3D point p in the open air of a cut (inside its outline, above its floor)? A
    /// point below ground level there is not in the ground.
    pub fn cut_air(&self, p: V3) -> bool {
        if self.excavations.is_empty() { return false }
        let q = p.xy();
        self.excavations.iter().any(|e| e.contains(q) && p.z >= self.ground(q) - e.depth_m)
    }
    /// Does the segment a→b come near any excavation (its cut or parapet)? Cheap bounding-box
    /// test, for callers that skip exact checks on most segments.
    pub fn near_cut(&self, a: V2, b: V2) -> bool {
        if self.excavations.is_empty() { return false }
        let (lo, hi) = (V2::new(a.x.min(b.x), a.y.min(b.y)), V2::new(a.x.max(b.x), a.y.max(b.y)));
        self.excavations.iter().any(|e| { let (el, eh) = e.bbox(); lo.x <= eh.x && hi.x >= el.x && lo.y <= eh.y && hi.y >= el.y })
    }
    /// First point (parameter t in (0, 1]) where the straight path a→b is stopped by an
    /// excavation: the solid wall of a cut it passes into or out of below ground level, the floor,
    /// a parapet it passes through below the crest, or overhead cover it passes through (a roof
    /// at ground level over the cut). None if no excavation stops it. Combined with the sampled
    /// ground test (which treats `cut_air` points as open), this is the excavation-aware
    /// version of "does the line go into the ground".
    pub fn cut_block(&self, a: V3, b: V3) -> Option<f64> {
        if self.excavations.is_empty() { return None }
        let (a2, b2) = (a.xy(), b.xy());
        let (lo, hi) = (V2::new(a2.x.min(b2.x), a2.y.min(b2.y)), V2::new(a2.x.max(b2.x), a2.y.max(b2.y)));
        let z = |t: f64| a.z + (b.z - a.z) * t;
        let g = |t: f64| self.ground(a2.lerp(b2, t));
        let mut best: Option<f64> = None;
        let mut cand = |t: f64| if best.is_none_or(|b| t < b) { best = Some(t) };
        let (mut fi, mut oi) = (Vec::new(), Vec::new());
        const EPS: f64 = 1e-9;
        // Where two excavations meet (a weapon pit dug on a trench) the cut is open from one into
        // the other: the wall of one is no wall where the other's cut lies beyond it, its floor
        // none where the other is deeper, and there is no spoil parapet over the other's cut.
        // Before this, two men crouched a metre apart in a trench beside an MG pit could not see
        // or shoot each other (the line crossed the pit's wall and parapet below ground).
        let n_exc = self.excavations.len();
        let open_other = |skip: usize, t: f64| -> bool {
            if n_exc < 2 { return false }
            let q = a2.lerp(b2, t);
            let zt = z(t);
            self.excavations.iter().enumerate().any(|(j, o)| j != skip && o.contains(q) && zt >= self.ground(q) - o.depth_m)
        };
        let over_other = |skip: usize, t: f64| -> bool {
            if n_exc < 2 { return false }
            let q = a2.lerp(b2, t);
            self.excavations.iter().enumerate().any(|(j, o)| j != skip && o.contains(q))
        };
        for (ei, e) in self.excavations.iter().enumerate() {
            let (el, eh) = e.bbox();
            if lo.x > eh.x || hi.x < el.x || lo.y > eh.y || hi.y < el.y { continue }
            e.intervals(a2, b2, 0.0, &mut fi);
            for &(f0, f1) in &fi {
                let (z0, z1, g0, g1) = (z(f0), z(f1), g(f0), g(f1));
                // the cut's walls: entering or leaving it below ground level
                if f0 > EPS && z0 < g0 && !open_other(ei, f0) { cand(f0) }
                if f1 < 1.0 - EPS && z1 < g1 && !open_other(ei, f1) { cand(f1) }
                // the floor
                let (d0, d1) = (z0 - (g0 - e.depth_m), z1 - (g1 - e.depth_m));
                if d0 < 0.0 { if !open_other(ei, f0) { cand(f0) } } else if d1 < 0.0 {
                    let tf = f0 + (f1 - f0) * d0 / (d0 - d1);
                    if !open_other(ei, tf) { cand(tf) }
                }
                // overhead cover: a roof at ground level over the cut
                if e.overhead_cover_m > 0.0 {
                    let (s0, s1) = (z0 - g0, z1 - g1);
                    if s0 * s1 < 0.0 { cand(f0 + (f1 - f0) * s0 / (s0 - s1)) }
                }
            }
            if e.parapet_height_m > 0.0 {
                // parapet pieces: the widened intervals less the cut's
                e.intervals(a2, b2, PARAPET_WIDTH_M, &mut oi);
                for &(o0, o1) in &oi {
                    let mut s = o0;
                    let mut pieces: [(f64, f64); 8] = [(0.0, 0.0); 8];
                    let mut n = 0;
                    for &(f0, f1) in &fi {
                        if f1 <= o0 || f0 >= o1 { continue }
                        if f0 > s && n < 8 { pieces[n] = (s, f0); n += 1; }
                        s = s.max(f1);
                    }
                    if s < o1 && n < 8 { pieces[n] = (s, o1); n += 1; }
                    for &(p0, p1) in &pieces[..n] {
                        let top = |t: f64| g(t) + e.parapet_height_m;
                        let hit = if p0 > EPS && z(p0) < top(p0) { p0 } else if p1 < 1.0 - EPS && z(p1) < top(p1) { p1 } else { continue };
                        if !over_other(ei, 0.5 * (p0 + p1)) { cand(hit) }
                    }
                }
            }
        }
        best
    }

    /// Cut gaps of `width` m centred on each point in `at` through every wall of `material` that passes
    /// within 1 m of it (gates, firing ports cut through hedges).
    pub fn cut_gaps(&mut self, material: Material, at: &[V2], width: f64) {
        for &p in at {
            self.edit_at(p, Touch::Walls, move |tr| {
                let mut out = Vec::new();
                for w in std::mem::take(&mut tr.walls) {
                    let (d, t) = crate::geom::point_segment(p, w.a, w.b);
                    let len = w.a.dist(w.b);
                    if w.material != material || d > 1.0 || len < 1e-6 { out.push(w); continue }
                    let h = 0.5 * width / len;
                    if t - h > 0.0 { out.push(Wall { b: w.a.lerp(w.b, t - h), ..w.clone() }); }
                    if t + h < 1.0 { out.push(Wall { a: w.a.lerp(w.b, t + h), ..w.clone() }); }
                }
                tr.walls = out;
            });
        }
    }

    /// Lower every wall on the line through `at` (direction `along`) to `height_m` over `half_m`
    /// either side of `at`, the lowered piece thickened by `spread_m` (rubble): a hole, a breach
    /// or a collapse (structures, docs/14 §12). Walls already that low are left; a lowered piece
    /// under 0.05 m is removed (a clean gap). One change of the features.
    pub fn lower_span(&mut self, at: V2, along: V2, half_m: f64, height_m: f64, spread_m: f64) {
        let along = along.norm();
        self.edit_at(at, Touch::Walls, move |tr| {
            let mut out = Vec::with_capacity(tr.walls.len() + 2);
            for w in std::mem::take(&mut tr.walls) {
                let len = w.a.dist(w.b);
                if len < 1e-6 || w.height_m <= height_m { out.push(w); continue }
                let dir = (w.b - w.a) * (1.0 / len);
                let c = (at - w.a).dot(dir);
                let off = (at - w.a).dot(dir.perp()).abs();
                let (s0, s1) = ((c - half_m).max(0.0), (c + half_m).min(len));
                if off > 0.5 * w.thickness_m + 0.3 || dir.cross(along).abs() > 0.2 || s1 <= s0 { out.push(w); continue }
                if s0 > 1e-3 { out.push(Wall { b: w.a + dir * s0, ..w.clone() }); }
                if height_m >= 0.05 { out.push(Wall { a: w.a + dir * s0, b: w.a + dir * s1, height_m, thickness_m: w.thickness_m + spread_m, ..w.clone() }); }
                if s1 < len - 1e-3 { out.push(Wall { a: w.a + dir * s1, ..w.clone() }); }
            }
            tr.walls = out;
        });
    }

    /// A span of the wall line through `at` (direction `along`) comes down: every piece on the
    /// line is cut away over `half_m` either side of `at` (whatever its height: holes, sills,
    /// gaps) and one heap of rubble `height_m` high and `spread_m` thicker than the wall is put
    /// in its place, within the line's extent (structures, docs/14 §12). One change.
    pub fn rubble_span(&mut self, at: V2, along: V2, half_m: f64, height_m: f64, spread_m: f64) {
        let along = along.norm();
        self.edit_at(at, Touch::Walls, move |tr| {
            let mut out = Vec::with_capacity(tr.walls.len() + 2);
            let (mut lo, mut hi, mut heap): (f64, f64, Option<Wall>) = (f64::INFINITY, f64::NEG_INFINITY, None);
            for w in std::mem::take(&mut tr.walls) {
                let len = w.a.dist(w.b);
                if len < 1e-6 { out.push(w); continue }
                let dir = (w.b - w.a) * (1.0 / len);
                let c = (at - w.a).dot(dir);
                let off = (at - w.a).dot(dir.perp()).abs();
                let (s0, s1) = ((c - half_m).max(0.0), (c + half_m).min(len));
                if off > 0.5 * w.thickness_m + 0.3 || dir.cross(along).abs() > 0.2 || s1 <= s0 { out.push(w); continue }
                if s0 > 1e-3 { out.push(Wall { b: w.a + dir * s0, ..w.clone() }); }
                if s1 < len - 1e-3 { out.push(Wall { a: w.a + dir * s1, ..w.clone() }); }
                // The heap's extent along `along` from `at`.
                for p in [w.a + dir * s0, w.a + dir * s1] { let u = (p - at).dot(along); lo = lo.min(u); hi = hi.max(u); }
                if heap.as_ref().is_none_or(|h| w.thickness_m > h.thickness_m) { heap = Some(w.clone()); }
            }
            if let Some(h) = heap {
                if height_m >= 0.05 && hi > lo { out.push(Wall { a: at + along * lo, b: at + along * hi, height_m, thickness_m: h.thickness_m + spread_m, ..h }); }
            }
            tr.walls = out;
        });
    }

    /// Nearest point within `radius` that is behind a wall relative to `threat` (cover search).
    /// Returns None if there is no wall nearby. Simple M1 helper for doctrine.
    pub fn cover_near(&self, p: V2, threat: V2, radius: f64) -> Option<V2> {
        self.cover_where(p, threat, radius, |_| true)
    }

    /// A short move from the person's actual position. A closed building
    /// can put the nearest spot on the other side of an impassable wall.
    pub fn cover_from_here(&self, p: V2, threat: V2, radius: f64) -> Option<V2> {
        self.cover_where(p, threat, radius, |c| !crate::nav::sealed_apart(self, p, c))
    }

    fn cover_where(&self, p: V2, threat: V2, radius: f64, accept: impl Fn(V2) -> bool) -> Option<V2> {
        let mut best: Option<(f64, V2)> = None;
        self.for_walls_near(p, radius, |_, w| {
            let (d, t) = crate::geom::point_segment(p, w.a, w.b);
            if d > radius { return }
            let on = w.a.lerp(w.b, t);
            let n = (w.b - w.a).norm().perp();
            let side = if (threat - on).dot(n) > 0.0 { -1.0 } else { 1.0 };
            let spot = on + n * (side * (w.thickness_m * 0.5 + 0.6));
            let dd = spot.dist(p);
            if best.map_or(true, |(bd, _)| dd < bd) && accept(spot) { best = Some((dd, spot)); }
        });
        best.map(|b| b.1)
    }
}

// ------------------------------------------------------------------ mutation API
//
// Everything that changes walls, excavations or obstacle belts during a run goes through
// the helpers in `history`. They update versions and indexes and, with `rules.believed_maps`,
// record the edit for personal maps. A map built once and left alone keeps version 0.

/// Which features a mutation touches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch { Walls, Excavations, Obstacles }

impl Terrain {
    /// A copy of the features.
    pub fn features(&self) -> Features {
        Features { walls: self.walls.clone(), excavations: self.excavations.clone(), obstacles: self.obstacles.clone() }
    }
    /// Add a wall (built, or found to be there); its index.
    pub fn add_wall(&mut self, w: Wall) -> usize {
        let at = w.a.lerp(w.b, 0.5);
        self.append_feature(at, Touch::Walls, |t| &mut t.walls, w)
    }
    /// Remove wall `i` (demolished); later walls move down one index.
    pub fn remove_wall(&mut self, i: usize) -> Wall {
        let at = self.walls[i].a.lerp(self.walls[i].b, 0.5);
        let mut out = None;
        self.mutate(at, Touch::Walls, |t| out = Some(t.walls.remove(i)));
        out.unwrap()
    }
    /// Change wall `i` in place (lowered, thickened, breached in height).
    pub fn alter_wall(&mut self, i: usize, f: impl FnOnce(&mut Wall)) {
        let at = self.walls[i].a.lerp(self.walls[i].b, 0.5);
        self.mutate(at, Touch::Walls, |t| f(&mut t.walls[i]));
    }
    /// Add an excavation (dug during the run); its index.
    pub fn add_excavation(&mut self, e: Excavation) -> usize {
        let at = e.trace()[0];
        self.append_feature(at, Touch::Excavations, |t| &mut t.excavations, e)
    }
    /// Remove excavation `i` (filled in).
    pub fn remove_excavation(&mut self, i: usize) -> Excavation {
        let at = self.excavations[i].trace()[0];
        let mut out = None;
        self.mutate(at, Touch::Excavations, |t| out = Some(t.excavations.remove(i)));
        out.unwrap()
    }
    /// Change excavation `i` in place (deepened, roofed).
    pub fn alter_excavation(&mut self, i: usize, f: impl FnOnce(&mut Excavation)) {
        let at = self.excavations[i].trace()[0];
        self.mutate(at, Touch::Excavations, |t| f(&mut t.excavations[i]));
    }
    /// Add an obstacle belt (wire put out); its index.
    pub fn add_obstacle(&mut self, o: Obstacle) -> usize {
        let at = o.a.lerp(o.b, 0.5);
        self.append_feature(at, Touch::Obstacles, |t| &mut t.obstacles, o)
    }
    /// Remove obstacle belt `i` (cleared).
    pub fn remove_obstacle(&mut self, i: usize) -> Obstacle {
        let at = self.obstacles[i].a.lerp(self.obstacles[i].b, 0.5);
        let mut out = None;
        self.mutate(at, Touch::Obstacles, |t| out = Some(t.obstacles.remove(i)));
        out.unwrap()
    }
    /// Change obstacle belt `i` in place (a gap cut by hand: push to `gaps`).
    pub fn alter_obstacle(&mut self, i: usize, at: V2, f: impl FnOnce(&mut Obstacle)) {
        self.mutate(at, Touch::Obstacles, |t| f(&mut t.obstacles[i]));
    }

    fn clone_rasters(&self) -> Terrain {
        Terrain { cell_m: self.cell_m, nx: self.nx, ny: self.ny, height_m: self.height_m.clone(), veg_height_m: self.veg_height_m.clone(), veg_extinction: self.veg_extinction.clone(),
            walls: vec![], excavations: vec![], wall_grid: Default::default(), relief_m: self.relief_m, obstacles: vec![], version: self.version, sight_version: self.sight_version, rules: self.rules, changes: vec![], going: self.going.clone(), goings: self.goings.clone(), wall_damage: vec![], hedge: self.hedge, loopholes: self.loopholes.clone(), roofs: self.roofs.clone(), water_m: self.water_m.clone(), bridges: self.bridges.clone() }
    }

    /// The speed limit walls put on a man at `p` heading `dir` (None: any heading), m/s, with
    /// `TerrainRules::walls_block`: the widest footprint he is in over the summed climbing time of
    /// the walls there (a hedge on a bank: both). In the margin beside a wall (outside its
    /// thickness) a wall counts only if he heads into it: walking along a wall or away from it is
    /// free. `Some(0.0)` if one of them cannot be climbed; None if no wall holds him.
    pub fn climb_cap(&self, p: V2, dir: Option<V2>) -> Option<f64> {
        let (mut width, mut secs, mut blocked) = (0.0f64, 0.0, false);
        let r = self.max_wall_half_thickness() + FOOT_MARGIN_M;
        self.for_walls_near(p, r, |_, w| {
            if !w.on_foot(p) { return }
            if let Some(dir) = dir {
                let (d, t) = crate::geom::point_segment(p, w.a, w.b);
                let into = (w.a.lerp(w.b, t) - p).dot(dir);
                if d > 0.5 * w.thickness_m && into <= 0.3 * d { return }
            }
            match w.climb_s() { Some(s) => { secs += s; width = width.max(2.0 * w.foot_half_m()); } None => blocked = true }
        });
        if blocked { Some(0.0) } else if secs > 0.0 { Some(width / secs) } else { None }
    }
}

#[cfg(test)]
mod mutation_tests {
    use super::*;

    #[test]
    fn sight_runs_match_individual_samples_including_the_last_row_and_column() {
        let mut t = Terrain::flat(240.0, 120.0, 5.0);
        for j in 0..t.ny {
            for i in 0..t.nx {
                let k = j * t.nx + i;
                t.height_m[k] = (i + 2 * j) as f32 / 32.0;
                if (20..24).contains(&i) || i == t.nx - 1 || j == t.ny - 1 {
                    t.veg_height_m[k] = 4.0;
                    t.veg_extinction[k] = (i + j) as f32 / 2048.0;
                }
            }
        }
        t.index_walls();
        for (a, b) in [
            (V3::new(-5., 10., 3.), V3::new(250., 98., 4.)),
            (V3::new(240., 125., 5.), V3::new(240., -10., 3.)),
            (V3::new(0., 120., 5.), V3::new(242., 120., 4.)),
            (V3::new(230., 95., 7.), V3::new(0., 0., -1.)),
            (V3::new(230., 95., 7.), V3::new(0., 0., 7.)),
        ] {
            let len = a.xy().dist(b.xy());
            let n = (len / 2.5).ceil() as usize;
            let mut depth = 0.0;
            for s in 1..n {
                let p = a.lerp(b, s as f64 / n as f64);
                let g = t.ground(p.xy());
                if p.z < g { depth = f64::INFINITY; break }
                let (vh, vk) = t.veg_at(p.xy());
                if vk > 0.0 && p.z < g + vh { depth += vk * (len / n as f64); }
            }
            let got = t.sight(a, b);
            assert_eq!(got.blocked, depth.is_infinite());
            assert_eq!(got.transmittance.to_bits(), (-depth).exp().to_bits());
        }
    }

    #[test]
    fn a_loophole_passes_sight_and_fire_in_its_cone_and_a_roof_stops_sight_from_above() {
        let mut t = Terrain::flat(100.0, 100.0, 4.0);
        t.walls.push(Wall { a: V2::new(10.0, 50.0), b: V2::new(90.0, 50.0), height_m: 3.0, thickness_m: 0.6, material: Material::Brick });
        let eye = V3::new(50.0, 49.0, 1.45);
        let straight = V3::new(50.0, 90.0, 1.45);
        assert!(t.sight(eye, straight).blocked, "no loophole: the wall");
        t.loopholes.push(Loophole { at: V2::new(50.0, 50.0), sill_m: 1.3, height_m: 0.3, width_m: 0.2 });
        assert!(!t.sight(eye, straight).blocked, "through the hole");
        assert!(t.crossings(eye, straight).is_empty(), "fire through the hole");
        // through the hole's centre 10 degrees off the normal passes (0.3 x tan 10 = 0.05 < 0.1 m); 30 degrees does not
        let through = |tan: f64| t.sight(V3::new(50.0 - tan, 49.0, 1.45), V3::new(50.0 + 40.0 * tan, 90.0, 1.45)).blocked;
        assert!(!through(0.176) && through(0.577));
        // below the sill (kneeling) and beside the hole: the wall
        assert!(t.sight(V3::new(50.0, 49.0, 1.0), V3::new(50.0, 90.0, 1.0)).blocked);
        assert!(t.sight(V3::new(52.0, 49.0, 1.45), V3::new(52.0, 90.0, 1.45)).blocked);
        // a roof: seen from a tower over the building, a man inside is hidden; with no roof, not
        let ring = vec![V2::new(20.0, 10.0), V2::new(40.0, 10.0), V2::new(40.0, 30.0), V2::new(20.0, 30.0)];
        let (tower, inside) = (V3::new(5.0, 20.0, 30.0), V3::new(30.0, 20.0, 1.0));
        assert!(!t.sight(tower, inside).blocked);
        t.roofs.push(Roof::new(ring, 5.0, RoofKind::Tile));
        assert!(t.sight(tower, inside).blocked && t.roof_over(V2::new(30.0, 20.0)).is_some() && t.roof_over(V2::new(50.0, 20.0)).is_none());
        assert!(!t.sight(V3::new(30.0, 20.0, 1.5), V3::new(35.0, 25.0, 1.5)).blocked, "under the roof, below the eaves");
        assert!((wade_foot(0.9) - 0.5).abs() < 1e-12 && wade_foot(3.0) == 0.05 && wade_foot(0.0) == 1.0);
    }

    #[test]
    fn a_building_outline_gets_a_door_on_the_street_and_windows() {
        let pts = [V2::new(0.0, 0.0), V2::new(12.0, 0.0), V2::new(12.0, 8.0), V2::new(0.0, 8.0)];
        let o = Openings { door_w_m: 1.0, door_per_m: 30.0, window_w_m: 1.0, window_every_m: 3.0, sill_m: 0.9 };
        let w = outline_walls(&pts, 6.0, 0.6, Material::Stone, &o, Some(V2::new(6.0, 20.0)));
        // the door: a gap in the north face (toward the street), none elsewhere (perimeter 40 m: one door)
        let north: f64 = w.iter().filter(|w| w.a.y == 8.0 && w.b.y == 8.0).map(|w| w.a.dist(w.b)).sum();
        assert!((north - 11.0).abs() < 1e-9, "north face less its door: {north}");
        let south: f64 = w.iter().filter(|w| w.a.y == 0.0 && w.b.y == 0.0).map(|w| w.a.dist(w.b)).sum();
        assert!((south - 12.0).abs() < 1e-9);
        // windows: sill pieces a man can climb through; the full walls he cannot climb
        let sills = w.iter().filter(|w| w.height_m == 0.9).count();
        assert!(sills >= 6, "{sills} windows");
        assert!(w.iter().all(|w| if w.height_m == 0.9 { w.climb_s().is_some() } else { w.climb_s().is_none() }));
        // sealed: the ring as it was
        let s = outline_walls(&pts, 6.0, 0.6, Material::Stone, &Openings::SEALED, None);
        assert_eq!(s.len(), 4);
    }

    fn stone(a: V2, b: V2) -> Wall { Wall { a, b, height_m: 1.0, thickness_m: 0.5, material: Material::Stone } }

    #[test]
    fn mutations_bump_the_versions_and_obstacles_leave_sight_alone() {
        let mut t = Terrain::flat(100.0, 100.0, 4.0);
        assert_eq!((t.version, t.sight_version), (0, 0));
        let i = t.add_wall(stone(V2::new(10.0, 50.0), V2::new(90.0, 50.0)));
        assert_eq!((t.version, t.sight_version), (1, 1));
        // a wall moved in place (same count) is seen by the index and by the version
        t.alter_wall(i, |w| { w.a.y = 60.0; w.b.y = 60.0; });
        assert_eq!(t.sight_version, 2);
        let mut hit = vec![];
        t.for_walls_crossing(V2::new(50.0, 55.0), V2::new(50.0, 65.0), |k, _| hit.push(k));
        assert_eq!(hit, vec![0]);
        t.add_obstacle(Obstacle { a: V2::new(0.0, 20.0), b: V2::new(100.0, 20.0), depth_m: 5.0, pass_speed_mps: 0.1, gaps: vec![], wire: None });
        assert_eq!((t.version, t.sight_version), (3, 2));
        assert!(t.cut_obstacles(V2::new(50.0, 20.0), 3.0));
        assert_eq!((t.version, t.sight_version), (4, 2));
        assert!(t.changes.is_empty(), "no log without believed maps");
    }

    #[test]
    fn personal_maps_restore_independent_feature_and_sight_versions() {
        let mut t = Terrain::flat(100.0, 100.0, 4.0);
        t.rules.believed_maps = true;
        t.add_obstacle(Obstacle { a: V2::new(0.0, 20.0), b: V2::new(100.0, 20.0), depth_m: 5.0, pass_speed_mps: 0.1, gaps: vec![], wire: None });
        t.add_wall(stone(V2::new(10.0, 50.0), V2::new(90.0, 50.0)));
        for (known, versions) in [(0, (0, 0)), (1, (1, 0)), (2, (2, 1))] {
            let map = t.personal_map(|i| i < known);
            assert_eq!((map.version, map.sight_version), versions);
            assert!(map.changes.is_empty());
        }
    }

    #[test]
    fn a_believed_map_lacks_the_changes_not_yet_known() {
        let mut t = Terrain::flat(100.0, 100.0, 4.0);
        t.rules.believed_maps = true;
        t.walls.push(stone(V2::new(10.0, 50.0), V2::new(90.0, 50.0)));
        t.cut_gaps(Material::Stone, &[V2::new(50.0, 50.0)], 4.0); // a breach
        t.add_wall(stone(V2::new(10.0, 80.0), V2::new(90.0, 80.0))); // a new wall
        assert_eq!(t.changes.len(), 2);
        let k0 = t.as_known(0).unwrap();
        assert_eq!(k0.walls.len(), 1, "knows neither the breach nor the new wall");
        let k1 = t.as_known(1).unwrap();
        assert_eq!(k1.walls.len(), 2, "knows the breach (two pieces), not the new wall");
        assert!(t.as_known(2).is_none(), "knows everything: truth");
    }

    #[test]
    fn climbing_times_and_the_footprint_cap() {
        let bank = Wall { a: V2::new(0.0, 50.0), b: V2::new(100.0, 50.0), height_m: 1.0, thickness_m: 1.8, material: Material::Earth };
        let hedge = Wall { height_m: 2.8, thickness_m: 1.5, material: Material::Hedge, ..bank.clone() };
        assert!((bank.climb_s().unwrap() - 3.15).abs() < 1e-9);
        assert!((hedge.climb_s().unwrap() - 15.0).abs() < 1e-9);
        assert!(Wall { height_m: 3.0, ..stone(V2::ZERO, V2::new(1.0, 0.0)) }.climb_s().is_none());
        let mut t = Terrain::flat(100.0, 100.0, 4.0);
        t.walls.push(bank); t.walls.push(hedge);
        t.index_walls();
        assert!(t.climb_cap(V2::new(50.0, 40.0), None).is_none());
        let cap = t.climb_cap(V2::new(50.0, 50.0), None).unwrap();
        assert!((cap - 2.4 / 18.15).abs() < 1e-9, "{cap}");
        assert!(t.climb_cap(V2::new(50.0, 48.9), None).unwrap() > cap, "outer band: the bank only");
        assert!(t.climb_cap(V2::new(-0.5, 50.0), None).is_none(), "beyond the end: off the wall");
        // in the margin (outside the bank's 0.9 m half thickness): heading in is held, along or away is free
        let m = V2::new(50.0, 48.95);
        assert!(t.climb_cap(m, Some(V2::new(0.0, 1.0))).is_some());
        assert!(t.climb_cap(m, Some(V2::new(1.0, 0.0))).is_none());
        assert!(t.climb_cap(m, Some(V2::new(0.0, -1.0))).is_none());
    }
}

#[cfg(test)]
mod excavation_tests {
    use super::*;

    fn field() -> Terrain { Terrain::flat(400.0, 400.0, 4.0) }

    #[test]
    fn a_parapet_only_blocks_below_its_crest_and_outside_other_cuts() {
        let mut t = field();
        let (a, b) = (V2::new(200., 200.), V2::new(204., 200.));
        t.excavations.push(Excavation::foxhole(a, 0.0));
        let crest = t.excavations[0].parapet_height_m;
        assert!(t.cut_block(a.with_z(crest), b.with_z(crest)).is_none());
        assert!(t.cut_block(a.with_z(0.1), b.with_z(0.1)).is_some());
        t.excavations.push(Excavation::trench(vec![a, b]));
        assert!(t.cut_block(a.with_z(0.1), b.with_z(0.1)).is_none());
    }

    #[test]
    fn a_man_standing_in_a_foxhole_shows_head_and_shoulders_and_crouched_is_below_ground() {
        let mut t = field();
        let hole = V2::new(200.0, 200.0);
        t.excavations.push(Excavation::foxhole(hole, 0.0));
        let e = t.excavation_at(hole).unwrap();
        // standing on the floor: top 0.55 m above ground, 0.40 m above the 0.15 m parapet
        let base = t.base_z(hole, Posture::Standing);
        let top = base + Posture::Standing.top_m();
        assert!((top - e.parapet_height_m - FIRE_SHOW_M).abs() < 1e-9, "{top}");
        // kneeling (crouched) on the floor: wholly below ground
        assert!(t.base_z(hole, Posture::Kneeling) + Posture::Kneeling.top_m() < t.ground(hole));
        // from 150 m in front, kneeling eye: the head is seen, the chest at ground level is not
        let eye = V2::new(200.0, 50.0).with_z(1.0);
        assert!(!t.sight(eye, hole.with_z(top - 0.05)).blocked, "head");
        assert!(t.sight(eye, hole.with_z(-0.3)).blocked, "chest below the rim");
        let crouched_top = t.base_z(hole, Posture::Kneeling) + Posture::Kneeling.top_m();
        assert!(t.sight(eye, hole.with_z(crouched_top)).blocked, "crouched");
        // from directly above (a point over the hole) the floor of an open hole is seen ...
        assert!(!t.sight(V2::new(200.2, 200.0).with_z(5.0), hole.with_z(base + 0.3)).blocked);
        // ... but not through log cover
        t.excavations[0].overhead_cover_m = 0.3;
        assert!(t.sight(V2::new(200.2, 200.0).with_z(5.0), hole.with_z(base + 0.3)).blocked);
        // his own view out over the parapet while standing, none from the crouch
        let my_eye = hole.with_z(base + Posture::Standing.eye_height_m());
        assert!(!t.sight(my_eye, V2::new(200.0, 50.0).with_z(1.0)).blocked);
        let my_eye_low = hole.with_z(t.base_z(hole, Posture::Kneeling) + Posture::Kneeling.eye_height_m());
        assert!(t.sight(my_eye_low, V2::new(200.0, 50.0).with_z(1.0)).blocked);
        // crossings (fire) agree with sight
        assert!(t.crossings(eye, hole.with_z(-0.3)).iter().any(|c| matches!(c.kind, CrossingKind::Ground)));
        assert!(t.crossings(eye, hole.with_z(top - 0.05)).is_empty());
    }

    #[test]
    fn a_trench_with_traverses_limits_the_view_along_it() {
        let mut t = field();
        // zig-zag: legs of 10 m swinging ±1 m about y = 200
        let trace: Vec<V2> = (0..=10).map(|k| V2::new(100.0 + 10.0 * k as f64, 200.0 + if k % 2 == 0 { 1.0 } else { -1.0 })).collect();
        t.excavations.push(Excavation::trench(trace));
        let e = &t.excavations[0];
        assert!(e.has_fire_step && e.stand_depth_m() < e.depth_m);
        // a crouched man's eye in the middle of leg 2 (x 120..130)
        let at = |x: f64| { let k = ((x - 100.0) / 10.0).floor(); let y0 = if k as i64 % 2 == 0 { 201.0 } else { 199.0 }; V2::new(x, y0 + (400.0 - 2.0 * y0) * (x - 100.0 - 10.0 * k) / 10.0) };
        let low = |p: V2| p.with_z(t.base_z(p, Posture::Kneeling) + 0.8);
        let me = low(at(122.0));
        assert!(t.excavation_at(at(122.0)).is_some() && t.excavation_at(at(155.0)).is_some());
        // along his own leg he sees a crouched man; two legs on he does not (the traverse)
        assert!(!t.sight(me, low(at(128.0))).blocked, "same leg");
        assert!(t.sight(me, low(at(155.0))).blocked, "beyond the traverse");
        // snap: a point on the axis is put inside the cut
        let p = t.snap_into_cut(V2::new(130.0, 200.0), 3.0).unwrap();
        assert!(t.excavation_at(p).is_some());
    }

    #[test]
    fn without_excavations_queries_are_unchanged() {
        let t = field();
        assert!(t.excavation_at(V2::new(10.0, 10.0)).is_none());
        assert_eq!(t.base_z(V2::new(10.0, 10.0), Posture::Standing), t.ground(V2::new(10.0, 10.0)));
        assert!(t.cut_block(V2::new(0.0, 0.0).with_z(1.0), V2::new(300.0, 300.0).with_z(-1.0)).is_none());
    }
}
