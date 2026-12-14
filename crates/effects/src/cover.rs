//! Terminal ballistics against cover: how deep any projectile goes into earth, timber, brick,
//! stone or concrete, and what is left of it when it comes out of the far face (docs/40).
//!
//! Behind the pack switch `COVER_PEN` (0 = the energy-linear stopping rule of rb-core
//! `Material::stop_thickness_m` as before, bit for bit; 1 = this rule).
//!
//! The law (Young 1997, *Penetration Equations*, SAND97-2426, metric form): a projectile of mass
//! m (kg), presented area A (m^2) and nose factor N striking at V (m/s) reaches a depth
//!
//! ```text
//! D = 1.8e-5 S N K(m) (m/A)^0.7 (V - 30.5)                  V >= 61 m/s
//! D = 8.0e-4 S N K(m) (m/A)^0.7 ln(1 + 2.15e-4 V^2)         V <  61 m/s
//! ```
//!
//! in a material of penetrability S (`Medium::s`). K(m) is Young's small-mass factor for
//! concrete and rock, 0.46 m^0.15 below 182 kg, used here for every material (see
//! `small_mass_k` for why not his soil factor). Young's depth is linear in
//! V - 30.5, so a round that has gone x into a medium where it would reach D has the speed of a
//! round that would reach D - x: `residual` inverts D. Its yaw grows with the share of the depth
//! used (`YAW_*`), and the far face turns it by that.
//!
//! The penetrability S of each material is the one at which this law gives the 1944 manual's
//! thickness proof against single rounds from a 7.92 mm bullet to an 88 mm shot (`medium`).
//! A shell with an impact fuze (HE, HEAT) bursts at the face. A long rod (APDS, APFSDS) goes
//! through earth as a rigid body and erodes in masonry (`depth_m`); it keeps its speed while it is
//! shortened, and the speed passed on stands for the shorter rod (`pass_share`).
use rb_core::data::{Drag, Grade, Param, Tunable, WeaponClass, WeaponType};
use rb_core::platform::{RoundKind, RoundType};
use rb_core::terrain::Material;

/// The switch (pack `[params]`): 1 = this rule, 0 = the energy-linear stopping rule.
pub static COVER_PEN: Tunable = Tunable::new("COVER_PEN", 0.0, "1", Grade::T, "switch (docs/40): penetration of cover by Young's law; off = the energy-linear stopping rule");

/// The parameters of this module an era pack may override (`[params]`, rb-sim `pack`).
pub fn tunables() -> Vec<&'static Tunable> { vec![&COVER_PEN] }

/// Is the rule on in this process?
#[inline]
pub fn on() -> bool { COVER_PEN.v() > 0.5 }

/// What a projectile does in a solid medium.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A jacketed rifle, MG or pistol bullet (an ogival nose).
    Bullet,
    /// A round ball (musket, rifle ball, canister, shrapnel ball, roundshot).
    Ball,
    /// Full-calibre shot (AP, APC, APHE, solid shot).
    Shot,
    /// The core of a composite-rigid round (APCR, HVAP): the light body strips at the face.
    Core,
    /// A long rod (APDS, APFSDS): erodes in the medium.
    Rod,
    /// A shell with an impact fuze (HE, HEAT, a rocket): bursts at the face.
    Shell,
}

/// A projectile as cover sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Penetrator {
    pub kind: Kind,
    /// Mass that goes into the medium, kg.
    pub mass_kg: f64,
    /// Diameter presented, m.
    pub diam_m: f64,
    /// Young's nose performance coefficient N.
    pub nose_n: f64,
    /// Density of the penetrator, kg/m^3 (a rod's erosion).
    pub rho: f64,
    /// Length of a rod, m (0 otherwise).
    pub length_m: f64,
}

/// Young's nose factor for a tangent ogive of `crh` calibre radius head:
/// N = 0.18 (CRH - 0.25)^0.5 + 0.56 (SAND97-2426, nose performance coefficient; a hemisphere is
/// CRH 0.5, a flat nose 0.56). Grade B (the formula).
pub fn nose_ogive(crh: f64) -> f64 { 0.18 * (crh - 0.25).max(0.0).sqrt() + 0.56 }

/// Nose factors used, by kind (CRH of each: grade D, typical shapes).
/// Spitzer bullet CRH ~7 (US M2 ball, 7.92 mm s.S., .303 Mk VII: 6-8 calibres): 1.03.
pub const N_BULLET: f64 = 1.03;
/// A sphere (CRH 0.5): 0.65.
pub const N_BALL: f64 = 0.65;
/// AP shot under its cap, CRH ~1.5-2 (75 mm M61, APHE BR-412D, Pzgr 39): 0.78.
pub const N_SHOT: f64 = 0.78;
/// A rod's conical tip, about one calibre long: cone N = 0.25 L/d + 0.56 = 0.81.
pub const N_ROD: f64 = 0.81;

/// Diameter of a bullet whose weapon gives no calibre, m: a lead-cored cylinder of its mass,
/// 2.5 calibres long, density 11,000 kg/m^3 (gives 7.6 mm for the 9.7 g 7.62 mm ball, 8.0 mm
/// for the 11.3 g .303, 11.4 mm for a 32 g Minie ball of 14.7 mm, hollow-based). Grade D.
fn bullet_diam_m(mass_kg: f64) -> f64 { (4.0 * mass_kg / (std::f64::consts::PI * 11000.0 * 2.5)).cbrt() }

/// APCR: the core's share of the round's mass and its diameter as a share of the calibre.
/// Grade D: Pzgr 40 (7.5 cm) ~0.9 kg tungsten carbide core in a 4.1 kg round, ~28-30 mm;
/// HVAP M93 (76 mm) ~0.9 kg core in ~3.4-4.2 kg, ~38 mm (Hunnicutt; Jentz; as recalled).
pub const CORE_MASS_SHARE: f64 = 0.25;
pub const CORE_DIAM_SHARE: f64 = 0.42;
/// A sub-calibre round (kind `apcr`) at this muzzle velocity or more is a discarding-sabot rod
/// (APDS 1,430-1,480 m/s, APFSDS 1,550-1,700 m/s; the war-time APCR 850-1,200 m/s). Grade C.
pub const ROD_V: f64 = 1300.0;
/// A rod's density, kg/m^3, and its length in diameters (D: tungsten alloy 17,000-18,500,
/// steel 7,850, DU 18,600; APDS cores L/d 4-6, the first APFSDS (3BM3, M735) ~10, M829 ~20).
pub const ROD_RHO: f64 = 15000.0;
pub const ROD_LD: f64 = 10.0;

impl Penetrator {
    /// The penetrator of a weapon's round: from the round's terminal data when it has some
    /// (a gun's or an anti-tank weapon's), else the weapon's bullet or ball.
    pub fn of(wt: &WeaponType, round: Option<&RoundType>) -> Penetrator {
        let mass = wt.bullet_kg.v().max(1e-4);
        if let Drag::Sphere { diameter_m } = wt.extra.drag {
            return Penetrator { kind: Kind::Ball, mass_kg: mass, diam_m: diameter_m, nose_n: N_BALL, rho: 11340.0, length_m: 0.0 };
        }
        let bullet = |d: f64| Penetrator { kind: Kind::Bullet, mass_kg: mass, diam_m: d, nose_n: N_BULLET, rho: 11000.0, length_m: 0.0 };
        let Some(r) = round else { return bullet(wt.extra.calibre_mm.map_or(bullet_diam_m(mass), |c| c.v() / 1000.0)) };
        let cal = r.calibre_mm / 1000.0;
        let m = r.mass_kg.v().max(1e-4);
        match r.kind {
            RoundKind::Bullet => bullet(if cal > 0.0 { cal } else { wt.extra.calibre_mm.map_or(bullet_diam_m(mass), |c| c.v() / 1000.0) }),
            RoundKind::He | RoundKind::Heat => Penetrator { kind: Kind::Shell, mass_kg: m, diam_m: cal, nose_n: N_SHOT, rho: 7850.0, length_m: 0.0 },
            RoundKind::Ap => Penetrator { kind: Kind::Shot, mass_kg: m, diam_m: cal, nose_n: N_SHOT, rho: 7850.0, length_m: 0.0 },
            RoundKind::Apcr if r.muzzle_v.v() >= ROD_V => {
                let d = (4.0 * m / (std::f64::consts::PI * ROD_RHO * ROD_LD)).cbrt();
                Penetrator { kind: Kind::Rod, mass_kg: m, diam_m: d, nose_n: N_ROD, rho: ROD_RHO, length_m: ROD_LD * d }
            }
            RoundKind::Apcr => Penetrator { kind: Kind::Core, mass_kg: m * CORE_MASS_SHARE, diam_m: cal * CORE_DIAM_SHARE, nose_n: N_SHOT, rho: 14000.0, length_m: 0.0 },
        }
    }
    /// The penetrator of a weapon with no round data and no class hint (tests).
    pub fn bullet(mass_kg: f64, diam_m: f64) -> Penetrator { Penetrator { kind: Kind::Bullet, mass_kg, diam_m, nose_n: N_BULLET, rho: 11000.0, length_m: 0.0 } }
    pub fn area_m2(&self) -> f64 { std::f64::consts::FRAC_PI_4 * self.diam_m * self.diam_m }
    /// Is this a man-portable weapon's ball or bullet (for the docs' tables)?
    pub fn small_arm(wt: &WeaponType) -> bool { !matches!(wt.class, WeaponClass::Cannon | WeaponClass::AntiTank) }
}

/// A cover material: Young's penetrability S and its density.
#[derive(Clone, Copy, Debug)]
pub struct Medium { pub s: Param, pub rho: Param }

/// The media. S here is the penetrability at which Young's law gives the thickness the 1944
/// manual makes proof against a single round (FM 5-15, *Field Fortifications*, 14 Feb 1944,
/// Table XXIII, pp. 222-223: columns for the 7.92 mm AT rifle at 100 yd, 20 mm at 200 yd, 37 mm
/// at 400 yd, 50 mm at 400 yd, 75 mm at 500-1,000 yd, 88 mm; the median over the columns the
/// material has), so it is a perforation figure, not a depth in a thick block: for concrete it
/// is twice Young's own S 0.9, as Petry puts perforation at twice the penetration depth (Kennedy
/// 1976 via Ben-Dor et al. 2013). One S per material fits that table from a 15 g bullet to a 10 kg
/// shot within its own spread (docs/40 §2, the table of S by column).
pub fn medium(m: Material) -> Medium {
    match m {
        Material::Earth => Medium { s: Param::new(6.5, "1", Grade::B, "FM 5-15 (1944) Table XXIII loam parapet (S 4.5-6.6 by column; sand 3.4-5.2, clay 5.6-7.7); Young 1997 Table 4-2: fill 8-10, stiff silt and clay 5-10 (docs/40 §2)"), rho: Param::new(1800.0, "kg/m^3", Grade::B, "tamped earth 1,600-2,000") },
        Material::Stone => Medium { s: Param::new(1.9, "1", Grade::B, "FM 5-15 (1944) Table XXIII stone masonry (S 1.7-3.2 by column, median 1.9) and plain 3,000 psi concrete (1.6-2.6, median 1.7); Young's concrete S 0.9 x Petry's perforation 2 (docs/40 §2)"), rho: Param::new(2300.0, "kg/m^3", Grade::B, "concrete 2,300-2,400; limestone masonry 2,200-2,500") },
        Material::Brick => Medium { s: Param::new(2.7, "1", Grade::B, "FM 5-15 (1944) Table XXIII brick masonry (S 2.2-3.3 by column); Mahan 1862: brick masonry takes 1.75 x the limestone penetration (docs/40 §2)"), rho: Param::new(1900.0, "kg/m^3", Grade::B, "brickwork 1,800-2,000") },
        Material::Timber => Medium { s: Param::new(4.3, "1", Grade::C, "FM 5-15 (1944) Table XXIII wood (S 3.4-5.2), timber 5.6-6.6; oak and pine differ by 1.75 (Mahan 1862), one figure here (docs/40 §2)"), rho: Param::new(700.0, "kg/m^3", Grade::B, "seasoned oak 650-750, pine 450-550") },
        Material::Hedge => Medium { s: Param::new(4.3, "1", Grade::C, "the wood in a hedge is timber (rb-core HedgeWood)"), rho: Param::new(700.0, "kg/m^3", Grade::D, "as timber") },
        // A deep water's edge has no height: no round crosses it above the ground (K6).
        Material::Water => Medium { s: Param::new(6.5, "1", Grade::D, "never read: a water edge (rb-core Material::Water) is a line of no height; as earth"), rho: Param::new(1000.0, "kg/m^3", Grade::A, "water") },
    }
}

/// Does a long rod erode in this medium (masonry, concrete) rather than go through it as a
/// rigid body (earth, timber)? docs/40 §3.
pub fn rod_erodes(m: Material) -> bool { matches!(m, Material::Stone | Material::Brick) }

/// Young's small-mass factor for concrete and rock, K = 0.46 m^0.15 (m < 182 kg, else 1;
/// SAND97-2426 App. A, grade B), used for every material and below his 5 kg: with it one S per
/// material fits the 1944 manual's proof thicknesses from 13 g to 10 kg (docs/40 §2). His soil
/// factor 0.27 m^0.4 (m < 27 kg, "may not be applicable when m < 2 kg") would put a rifle
/// bullet 0.15 m into a parapet the manuals make 0.9 m thick against it.
pub fn small_mass_k(m: f64) -> f64 { if m < 182.0 { 0.46 * m.max(1e-4).powf(0.15) } else { 1.0 } }

/// The depth a rigid projectile reaches in the medium, m (Young).
pub fn young_depth_m(s: f64, p: &Penetrator, v: f64) -> f64 {
    if v <= 0.0 { return 0.0 }
    let q = s * p.nose_n * small_mass_k(p.mass_kg) * (p.mass_kg / p.area_m2().max(1e-8)).powf(0.7);
    if v >= 61.0 { 1.8e-5 * q * (v - 30.5) } else { 8.0e-4 * q * (1.0 + 2.15e-4 * v * v).ln() }
}

/// A rod's hydrodynamic depth scale: L sqrt(rho_p / rho_t) (Birkhoff et al. 1948; Tate 1967:
/// the eroding long rod at high speed). Grade B for the law.
pub fn rod_hydro_m(p: &Penetrator, rho_t: f64) -> f64 { p.length_m * (p.rho / rho_t).sqrt() }

/// The depth the projectile reaches in the material at speed v, m. A long rod in masonry is
/// held to its hydrodynamic depth (Tate 1967: an eroding rod at 1.5 km/s goes about
/// L sqrt(rho_p / rho_t) into a target whose strength is a fraction of its own); in earth and
/// timber it stays whole as a rigid penetrator and Young's depth applies (extrapolated beyond
/// his 1,220 m/s): "it is impossible to construct parapets thick enough" against kinetic-energy
/// tank rounds (FM 5-103, 1985, p. 4-13), and at 73 Easting crews fired sabot through the berms
/// (2nd ACR oral history; C/D). Docs/40 §3.
pub fn depth_m(mat: Material, p: &Penetrator, v: f64) -> f64 {
    let md = medium(mat);
    let d = young_depth_m(md.s.v(), p, v);
    if p.kind == Kind::Rod && rod_erodes(mat) { d.min(rod_hydro_m(p, md.rho.v())) } else { d }
}

/// Yaw after a passage, 1-sd angle the far face turns the round by, rad: grows with the share
/// f of its depth it used. sd = YAW_LIN f + YAW_END f^4: a bullet through a board (f ~0.1) is
/// turned by a few mrad as before (rb-effects `PEN_DEFLECT_MRAD` 30 mrad x share); one near the
/// end of its depth tumbles (projectiles in soil turn and come back up near the end of their
/// path, the "J-hook": Young 1997, Forrestal and Luk). Grade D.
pub const YAW_LIN: Param = Param::new(0.030, "rad", Grade::D, "as the old PEN_DEFLECT_MRAD per share lost");
pub const YAW_END: Param = Param::new(0.30, "rad", Grade::D, "a round at the end of its depth turned by ~17 degrees (J-hook; estimate)");

/// De Marre's exponent of striking velocity in armour penetration (b ~ v^(1/0.7) at a given
/// mass and calibre). Grade B (the classical formula, as in docs/13).
pub const DEMARRE_EXP: f64 = 1.43;

/// What comes out of the far face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Passage {
    Stopped,
    /// Through, with this speed (m/s) and a 1-sd turn (rad).
    Through { v: f64, yaw_sd: f64 },
}

/// The speed of a projectile that would still go `rest` m into the medium (`depth_m` inverted).
fn speed_for_depth(mat: Material, p: &Penetrator, rest: f64, v_max: f64) -> f64 {
    let (mut lo, mut hi) = (0.0, v_max);
    for _ in 0..48 {
        let mid = 0.5 * (lo + hi);
        if depth_m(mat, p, mid) < rest { lo = mid } else { hi = mid }
    }
    hi
}

/// A projectile striking the material at `v` m/s with `path_m` of it on its line.
pub fn pass(mat: Material, p: &Penetrator, v: f64, path_m: f64) -> Passage {
    if p.kind == Kind::Shell { return Passage::Stopped }
    let d = depth_m(mat, p, v);
    if d <= path_m || d <= 0.0 { return Passage::Stopped }
    let f = path_m / d;
    pass_share(mat, p, v, f)
}

/// As `pass`, given the share of the depth used (several media summed by the caller).
pub fn pass_share(mat: Material, p: &Penetrator, v: f64, f: f64) -> Passage {
    if f >= 1.0 { return Passage::Stopped }
    let f = f.max(0.0);
    let yaw_sd = YAW_LIN.v() * f + YAW_END.v() * f.powi(4);
    let out = if p.kind == Kind::Rod {
        // A rod loses length, not speed: the speed passed on is the one at which a whole rod
        // would penetrate armour as the shortened one does (penetration ~ length, ~ v^1.43 by
        // De Marre: `DEMARRE_EXP`).
        v * (1.0 - f).powf(1.0 / DEMARRE_EXP)
    } else {
        speed_for_depth(mat, p, depth_m(mat, p, v) * (1.0 - f), v)
    };
    Passage::Through { v: out, yaw_sd }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FT: f64 = 0.3048;
    const IN: f64 = 0.0254;
    fn shot(m: f64, d: f64) -> Penetrator { Penetrator { kind: Kind::Shot, mass_kg: m, diam_m: d, nose_n: N_SHOT, rho: 7850.0, length_m: 0.0 } }
    fn ball(m: f64, d: f64) -> Penetrator { Penetrator { kind: Kind::Ball, mass_kg: m, diam_m: d, nose_n: N_BALL, rho: 11340.0, length_m: 0.0 } }

    /// FM 5-15 (1944) Table XXIII, single-round columns: the law within the table's own spread
    /// (a factor 1.7 either way of each entry; the median S per material is the one used).
    #[test]
    fn fm_5_15_table_xxiii() {
        // (round, striking speed m/s): 7.92 mm AT rifle at 100 yd, 20 mm at 200 yd, US 37 mm M51
        // at 400 yd, 50 mm at 400 yd, US 75 mm M61 at 500-1,000 yd, 88 mm.
        let cols = [(Penetrator::bullet(0.0146, 0.0079), 1150.0), (shot(0.13, 0.020), 760.0), (shot(0.87, 0.037), 840.0),
            (shot(2.06, 0.050), 800.0), (shot(6.79, 0.075), 575.0), (shot(10.2, 0.088), 780.0)];
        let table: [(Material, [f64; 6]); 4] = [
            (Material::Stone, [1.5, 2.5, 3.5, 4.5, 5.0, 0.0]),
            (Material::Brick, [2.0, 2.5, 5.0, 0.0, 0.0, 0.0]),
            (Material::Timber, [3.0, 4.0, 0.0, 0.0, 0.0, 0.0]),
            (Material::Earth, [4.0, 5.0, 0.0, 0.0, 0.0, 0.0]),
        ];
        for (mat, row) in table {
            for ((p, v), t) in cols.iter().zip(row) {
                if t == 0.0 { continue }
                let r = depth_m(mat, p, *v) / (t * FT);
                assert!((0.58..1.72).contains(&r), "{mat:?} {p:?} at {v}: model / table {r:.2}");
            }
        }
    }

    /// The rifle bullet: the old stopping thicknesses were FM 5-15's column (a) (a burst of five
    /// 7.92 mm at 100 yd): the single round stops in 0.75-1.0 of them.
    #[test]
    fn rifle_bullet_against_the_old_figures() {
        let b = Penetrator::bullet(0.0128, 0.0082);
        for mat in [Material::Stone, Material::Brick, Material::Earth, Material::Timber] {
            let r = depth_m(mat, &b, 700.0) / mat.stop_thickness_m();
            assert!((0.75..1.05).contains(&r), "{mat:?}: {r:.2}");
        }
    }

    /// Mahan (1862) pp. 19-20: roundshot into rammed earth and limestone masonry, musket ball into
    /// earth and oak, as penetrations; his parapet rule is 1.5 x the penetration. The law's
    /// (perforation) figure lies between 0.75 x the penetration and the 1.5 x of the rule, with
    /// the lead ball in oak (it flattens) above it.
    #[test]
    fn mahan_roundshot_and_musket_ball() {
        let (b9, b18, mb) = (ball(4.08, 0.106), ball(8.16, 0.133), ball(0.031, 0.0174));
        let cases = [(Material::Earth, b9, 390.0, 3.33 * FT), (Material::Earth, b18, 390.0, 5.5 * FT), (Material::Stone, b9, 440.0, 1.25 * FT),
            (Material::Stone, b18, 440.0, 1.67 * FT), (Material::Brick, b18, 440.0, 1.75 * 1.67 * FT), (Material::Earth, mb, 370.0, 8.5 * IN), (Material::Earth, mb, 300.0, 6.0 * IN)];
        for (mat, p, v, pen) in cases {
            let r = depth_m(mat, &p, v) / pen;
            assert!((0.75..1.55).contains(&r), "{mat:?} {p:?} {v}: {r:.2} of the penetration");
        }
        let r = depth_m(Material::Timber, &mb, 370.0) / (2.5 * IN);
        assert!((1.0..2.5).contains(&r), "musket ball in oak {r:.2}");
    }

    #[test]
    fn residual_speed_follows_youngs_line() {
        let p = shot(6.79, 0.075);
        let d = depth_m(Material::Stone, &p, 600.0);
        assert!((1.3..2.0).contains(&d), "75 mm APC at 600 m/s in stone: {d:.2} m");
        let Passage::Through { v, yaw_sd } = pass(Material::Stone, &p, 600.0, 0.4) else { panic!("0.4 m stops a 75 mm shot") };
        let want = 30.5 + (600.0 - 30.5) * (1.0 - 0.4 / d);
        assert!((v - want).abs() < 0.5, "{v} against {want}");
        assert!(yaw_sd > 0.005 && yaw_sd < 0.05);
        assert_eq!(pass(Material::Stone, &p, 600.0, d + 0.01), Passage::Stopped);
        let Passage::Through { v: v0, .. } = pass(Material::Stone, &p, 600.0, 0.0) else { panic!() };
        assert!((v0 - 600.0).abs() < 0.1);
        // below 61 m/s the log branch: still monotone and stopping at the end
        let b = Penetrator::bullet(0.0097, 0.00762);
        let Passage::Through { v, .. } = pass(Material::Earth, &b, 100.0, 0.5 * depth_m(Material::Earth, &b, 100.0)) else { panic!() };
        assert!(v > 0.0 && v < 100.0);
    }

    #[test]
    fn shells_burst_at_the_face() {
        let p = Penetrator { kind: Kind::Shell, ..shot(6.67, 0.075) };
        assert_eq!(pass(Material::Hedge, &p, 600.0, 0.01), Passage::Stopped);
    }

    /// The Golan ramp: 3 m of earth. A 100 mm APHE (15.9 kg, ~800 m/s) is slowed, the 115 mm
    /// rod passes nearly whole; a rod in 1 m of masonry is held to its hydrodynamic depth.
    #[test]
    fn berm_against_tank_rounds() {
        let aphe = shot(15.9, 0.100);
        let Passage::Through { v, .. } = pass(Material::Earth, &aphe, 800.0, 3.0) else { panic!("3 m of earth stops the APHE") };
        assert!(v > 450.0 && v < 700.0, "APHE after the berm {v:.0}");
        let rod = { let d = (4.0f64 * 4.0 / (std::f64::consts::PI * ROD_RHO * ROD_LD)).cbrt(); Penetrator { kind: Kind::Rod, mass_kg: 4.0, diam_m: d, nose_n: N_ROD, rho: ROD_RHO, length_m: ROD_LD * d } };
        let Passage::Through { v, .. } = pass(Material::Earth, &rod, 1550.0, 3.0) else { panic!() };
        assert!(v > 1350.0, "rod after the berm {v:.0}");
        assert_eq!(pass(Material::Stone, &rod, 1550.0, 1.0), Passage::Stopped);
    }
}
