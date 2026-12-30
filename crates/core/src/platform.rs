//! Platforms (docs/14-platforms.md; docs/arch-review/arms.md §2.1; docs/09 WP 3.4, 3.7): vehicles
//! with seats, weapon mounts, armour plates and components. The crew are Persons who sit in
//! the platform's slots (`World::aboard`); their acts are routed through the slot they hold
//! (the driver drives, the gunner lays and fires). A platform is truth (P3): the kernel moves
//! it and resolves hits on it, the senses decide who sees and hears it.
//!
//! Frames: a platform's position is the centre of its hull's footprint on the ground; its hull
//! frame has x forward (along `heading`), y to the left, z up from the ground. The turret frame
//! is the hull frame turned by `turret_az` about the turret ring (`TurretBox::ring_x_m`).
//!
//! Fidelity (P9): a platform is `coarse` when nothing is near it and it has not been hit: its
//! commander perceives and decides for the crew (the other crew are carried, like the men of
//! an Element); it refines on any hit, boarding or dismounting, infantry close by or a seat.
//! The physics (slots, mounts, plates, components, hits at points) is the same in both modes.
use crate::data::{FragSpec, Param, WeaponTypeId};
use crate::terrain::Material;
use crate::{PersonId, Side, Time, UnitId, V2, V3};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlatformId(pub u32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PlatformTypeId(pub u16);
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RoundTypeId(pub u16);

/// What kind of vehicle it is, as an observer could tell (recognition class). `Gun`: a towed or
/// emplaced gun (a field howitzer in its pit): not armoured, no tank fright, not stalked as a
/// tank; its crew fight on foot beside it. Destroyed by a demolition charge set at it
/// (rb-doctrine `demolition`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformClass { Tank, AssaultGun, TankDestroyer, HalfTrack, Truck, Gun }
impl PlatformClass {
    pub fn name(self) -> &'static str { match self { PlatformClass::Tank => "tank", PlatformClass::AssaultGun => "assault_gun", PlatformClass::TankDestroyer => "tank_destroyer", PlatformClass::HalfTrack => "half_track", PlatformClass::Truck => "truck", PlatformClass::Gun => "gun" } }
    pub fn from_name(s: &str) -> Option<PlatformClass> { [PlatformClass::Tank, PlatformClass::AssaultGun, PlatformClass::TankDestroyer, PlatformClass::HalfTrack, PlatformClass::Truck, PlatformClass::Gun].into_iter().find(|c| c.name() == s) }
    pub fn armoured(self) -> bool { !matches!(self, PlatformClass::Truck | PlatformClass::Gun) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part { Hull, Turret }

/// Face of a box a round strikes. Left and right sides share their plate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face { Front, Side, Rear, Top, Bottom }
impl Face {
    pub fn name(self) -> &'static str { match self { Face::Front => "front", Face::Side => "side", Face::Rear => "rear", Face::Top => "top", Face::Bottom => "bottom" } }
    pub fn from_name(s: &str) -> Option<Face> { [Face::Front, Face::Side, Face::Rear, Face::Top, Face::Bottom].into_iter().find(|f| f.name() == s) }
}

/// An armour plate covering one face of the hull or turret: thickness and slope from the
/// vertical (0 = upright; a glacis at 56° is laid back 56° from the vertical). Top and bottom
/// plates are horizontal (slope ignored).
#[derive(Clone, Copy, Debug)]
///
/// A face may have several plates one above the other (an upper glacis over a nose):
/// `z_range` (frame of the part) says which height each covers. `quality`: resistance relative
/// to rolled homogeneous plate of the same thickness (cast armour ~0.9).
pub struct Plate { pub part: Part, pub face: Face, pub thickness_mm: Param, pub slope_deg: f64, pub quality: f64, pub z_range: Option<(f64, f64)> }

/// Hull box: `length_m` along x, `width_m` along y, from `clearance_m` above the ground to
/// `clearance_m + height_m` (tracks and running gear fill the space below and on the sides).
#[derive(Clone, Copy, Debug)]
pub struct HullBox { pub length_m: f64, pub width_m: f64, pub height_m: f64, pub clearance_m: f64 }
impl HullBox { pub fn top_m(&self) -> f64 { self.clearance_m + self.height_m } }

/// Turret box on the hull roof, turning about the ring at `ring_x_m` (hull frame x).
#[derive(Clone, Copy, Debug)]
pub struct TurretBox { pub length_m: f64, pub width_m: f64, pub height_m: f64, pub ring_x_m: f64 }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ComponentKind { Engine, Transmission, Track, Fuel, Ammo, MainGun, TurretRing, Radio, Optics, Mg }
impl ComponentKind {
    pub fn name(self) -> &'static str {
        match self { ComponentKind::Engine => "engine", ComponentKind::Transmission => "transmission", ComponentKind::Track => "track", ComponentKind::Fuel => "fuel", ComponentKind::Ammo => "ammo",
            ComponentKind::MainGun => "main_gun", ComponentKind::TurretRing => "turret_ring", ComponentKind::Radio => "radio", ComponentKind::Optics => "optics", ComponentKind::Mg => "mg" }
    }
    pub fn from_name(s: &str) -> Option<ComponentKind> {
        use ComponentKind::*;
        [Engine, Transmission, Track, Fuel, Ammo, MainGun, TurretRing, Radio, Optics, Mg].into_iter().find(|c| c.name() == s)
    }
    /// Losing it stops the vehicle moving (mobility kill).
    pub fn mobility(self) -> bool { matches!(self, ComponentKind::Engine | ComponentKind::Transmission | ComponentKind::Track) }
    /// Losing it stops the main armament (firepower kill).
    pub fn firepower(self) -> bool { matches!(self, ComponentKind::MainGun | ComponentKind::TurretRing) }
}

/// A component: a sphere of `radius_m` at `at` (frame of `part`). `p_kill`: chance a spall
/// fragment (or the projectile) striking it disables it; `p_fire`: chance a strike that
/// disables it sets it alight (fuel, ammunition). `external`: on the outside of the armour
/// (tracks, optics heads): struck by any round that meets it, not only by what perforates.
#[derive(Clone, Copy, Debug)]
pub struct ComponentType { pub name: &'static str, pub kind: ComponentKind, pub part: Part, pub at: V3, pub radius_m: f64, pub external: bool, pub p_kill: Param, pub p_fire: Param }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlotRole { Commander, Gunner, Loader, Driver, BowGunner, Passenger }
impl SlotRole {
    /// Succession aboard a vehicle. The first able seat of equal rank takes command.
    pub fn command_rank(self) -> u8 {
        match self { Self::Commander => 0, Self::Gunner => 1, Self::Loader => 2, Self::Driver => 3, Self::BowGunner => 4, Self::Passenger => 5 }
    }
    pub fn name(self) -> &'static str { match self { SlotRole::Commander => "commander", SlotRole::Gunner => "gunner", SlotRole::Loader => "loader", SlotRole::Driver => "driver", SlotRole::BowGunner => "bow_gunner", SlotRole::Passenger => "passenger" } }
    pub fn from_name(s: &str) -> Option<SlotRole> {
        use SlotRole::*;
        [Commander, Gunner, Loader, Driver, BowGunner, Passenger].into_iter().find(|r| r.name() == s)
    }
}

/// What a man in a slot sees through, buttoned up: a vision port, periscope or sight, centred
/// on `az` (rad, relative to the part's x axis), `half_width` rad either side, magnifying `mag`.
#[derive(Clone, Copy, Debug)]
pub struct ViewPort { pub az: f64, pub half_width: f64, pub mag: f64,
    /// Its sight: a row of rb-senses `optics::SENSORS` by name (a thermal imager, an active-IR or
    /// intensifier sight); "" = an optical sight or vision block of `mag` (docs/37 §8.4).
    pub sight: &'static str }

/// A seat. `seat`: centre of the man's torso, frame of `part`; `eye`: his eye buttoned up;
/// `eye_open_z`: height of his eye above the ground with his hatch open, head out (a commander
/// standing in his cupola); `hatch`: he has a hatch of his own; `exit_s`: time to get out
/// through it (bailing out).
#[derive(Clone, Debug)]
pub struct SlotType { pub role: SlotRole, pub part: Part, pub seat: V3, pub eye: V3, pub hatch: bool, pub eye_open_z: f64, pub ports: Vec<ViewPort>, pub exit_s: Param }

/// What a mount fires: a gun with its rounds (stowed counts), or a machine gun of the
/// catalogue fed from belts.
#[derive(Clone, Debug)]
pub enum Armament {
    Gun { rounds: Vec<(RoundTypeId, u32)>, load_s: Param, lay_s: Param },
    Mg { weapon: WeaponTypeId, rounds: u32 },
}

/// A weapon mount: where its muzzle is (`at`, frame of `part`), the slot that lays and fires it,
/// the slot that loads it (a gun), and for a hull mount the arc it traverses (`arc_half` rad
/// either side of the hull's x axis; a turret mount turns with the turret). `head_out`: fired
/// only by a man with his head out of his hatch (a pintle or AA machine gun on the roof).
/// A gun on a hull mount of a vehicle without a turret (an assault gun) is laid beyond its arc
/// by slewing the whole hull (`Platform::slew_to`).
#[derive(Clone, Debug)]
/// `elev`: the mount's laying limits in the vertical, (depression, elevation), rad, measured from
/// the hull, which pitches with the ground under it (docs/24 §7); None: no limit (the 1944 packs).
/// `arc_az`: the centre of a hull mount's arc, rad left of the bow (0: the bow, as before; a
/// sponson or side gun's beam, docs/33 §8): the arc is `arc_half` either side of it, and a hull
/// laid to bring it to bear turns its bow `arc_az` off the target.
pub struct MountType { pub name: &'static str, pub part: Part, pub at: V3, pub arc_half: f64, pub arc_az: f64, pub operator: usize, pub loader: Option<usize>, pub armament: Armament, pub dispersion_mrad: Param, pub head_out: bool, pub elev: Option<(f64, f64)> }

/// Mobility. Speeds are on firm level ground; vegetation, slope and walls reduce them.
/// `breach`: materials of walls the vehicle can push through and the seconds it takes
/// (a hedge; a bocage bank only with a cutter, so not listed for a plain tank).
#[derive(Clone, Debug)]
pub struct Mobility {
    pub road_mps: Param,
    pub cross_mps: Param,
    pub reverse_mps: Param,
    pub turn_rad_s: Param,
    pub turret_rad_s: Param,
    /// Steepest slope it climbs, rad.
    pub max_slope: Param,
    /// Accelerating from rest to cross-country speed, m/s².
    pub accel_mps2: Param,
    pub mass_t: Param,
    pub breach: Vec<(Material, f64)>,
    /// Engine and tracks at speed, dB at 1 m (sound for hearing and masking); idling.
    pub moving_db: Param,
    pub idle_db: Param,
    /// Largest trunk it pushes over, m (diameter at breast height; going, docs/14 §11).
    pub fell_m: Param,
    /// Masonry it pushes through: a wall of stone or brick whose thickness × height is at most
    /// this, m² (0: none; structures, docs/14 §12).
    pub push_wall_m2: f64,
    /// Fuel (None: not tracked).
    pub fuel: Option<FuelSpec>,
    /// Gap crossing (docs/33 §8): the widest cut (a trench, ditch or anti-tank ditch) the hull
    /// spans, m; a wider one stops it and its routes go round. None: every cut is crossed (as
    /// before).
    pub trench_m: Option<Param>,
    /// The highest vertical step (a wall, a bank) it climbs, m. None: `CLIMB_MAX_M` (rb-sim).
    pub step_m: Option<Param>,
    /// Mean distance between mechanical failures that stop it, km (a breakdown, drawn per metre
    /// driven). None: it never breaks down (as before).
    pub mtbf_km: Option<Param>,
    /// A belt of wire it drives through is crushed: a lane this wide, m. None: it leaves the wire
    /// as it was (as before).
    pub wire_lane_m: Option<Param>,
    /// Centre-to-centre distance of the tracks, m: with it, the wire is crushed in two lanes of
    /// `wire_lane_m` (a track's width), one under each track (Fuller 1920: "two paths ...
    /// passable by two single files of infantry"). None: one lane on the hull's centre line.
    pub track_gauge_m: Option<Param>,
}

/// Fuel of a vehicle type (docs/14 §13): capacity, use per km on roads and across country, and
/// idling per hour. The coarse law: litres per km driven (road or cross-country, more in heavy
/// going) or per hour idling; a fine model would draw per tank (`ComponentKind::Fuel`).
#[derive(Clone, Copy, Debug)]
pub struct FuelSpec { pub capacity_l: Param, pub road_l_km: Param, pub cross_l_km: Param, pub idle_l_h: Param }

/// Weaving between stems: speed per metre of mean free path, 1/s (grade T/D: an orchard at
/// 8 km/h for a medium tank).
pub const WEAVE_PER_S: f64 = 0.08;
/// Weaving needs a mean free path of this many hull lengths; below it the vehicle must push
/// the stems over or cannot pass.
pub const WEAVE_MIN_LENGTHS: f64 = 1.5;
/// Pushing stems over: speed between them at the largest diameter it can fell (a crawl; less
/// thick, nearer cross-country speed), m/s, and seconds per trunk at that diameter (∝ diameter²)
/// (grade D: "a crawl" in tank manuals).
pub const FELL_CRAWL_MPS: f64 = 1.5;
pub const FELL_S: f64 = 4.0;

/// Speed of a vehicle of type `ty` through going `g` on the level, m/s (0: it cannot pass): road
/// speed on a road, cross-country speed on a track or in the open; among stems it weaves if
/// their mean free path (spacing² over its width plus a trunk) is long enough, else pushes them
/// over at a crawl if it can, else cannot pass; brush and the ground slow it further. The
/// shared route-cost law (vehicles' routes, and doctrine if it wants one).
pub fn vehicle_going_mps(ty: &PlatformType, g: &crate::terrain::Going) -> f64 {
    use crate::terrain::Way;
    let m = &ty.mobility;
    let cross = m.cross_mps.v();
    match g.way { Way::Road => return m.road_mps.v() * g.ground, Way::Track => return cross * g.ground, Way::None => {} }
    let mut v = cross;
    if g.stem_spacing_m > 0.0 {
        let (s, d, w) = (g.stem_spacing_m, g.stem_diam_m, ty.hull.width_m);
        let free = s * s / (w + d);
        v = if free >= WEAVE_MIN_LENGTHS * ty.hull.length_m { (WEAVE_PER_S * free).min(cross) }
            else if d <= m.fell_m.v() {
                // Between trunks: from cross-country speed for saplings to a crawl at the largest
                // it fells; then the time to push each over. A stem's strength goes as the cube
                // of its diameter (bending), so both go as f³: saplings barely slow a tank.
                let f = d / m.fell_m.v().max(1e-3);
                let f3 = f * f * f;
                let per_m = (w + d) / (s * s);
                (1.0 / (f3 / FELL_CRAWL_MPS + (1.0 - f3) / cross + per_m * FELL_S * f3)).min(cross)
            }
            else { 0.0 };
    }
    v * g.ground / (1.0 + 0.5 * g.brush)
}

/// How a vehicle's (or gun's) crew lays its guns with the sights it has (docs/12 §7a): the
/// range error of a gunner laying on a new target (1 sd, a fraction of the range; machine-gun
/// mounts half of it), the share of it left after each observed round (bracketing), the error of
/// the lead on a moving target (1 sd, a share of the lead), the laying error at the start of a
/// lay and once settled (1 sd per axis, mrad; it settles over the mount's `lay_s`), and its
/// factor when firing on the move. A stadiametric sight, a coincidence or laser rangefinder, a
/// stabiliser each change these. Pack key `gunnery`; absent, the 1944 figures (`Default`).
#[derive(Clone, Copy, Debug)]
pub struct Gunnery { pub range_err_sd: Param, pub bracket_keep: Param, pub lead_err: Param, pub lay_start_mrad: Param, pub lay_settled_mrad: Param, pub moving_mult: Param,
    /// How the gunner's training moves his range estimate and his laying (docs/24 §6): the
    /// figures above are those of a gunner of `skill_ref_months` of training; another's range
    /// error and laying error are × (ref / his months)^`skill_exp`. `skill_exp` 0 (the default):
    /// the same for every crew.
    pub skill_ref_months: f64, pub skill_exp: Param,
    /// The least eye-estimate error training reaches (1 sd, a fraction of the range): the
    /// skill law above stops here (Ogorkiewicz 1991 p. 169: "in general, not below 20 per cent";
    /// docs/42 §8.2). 0: no floor (the packs before 2026-12-16).
    pub eye_floor: Param,
    /// The ranging instrument the crew has besides the eye (docs/42 §8; docs/65 §65.18.1).
    /// None: the eye (or a sight's graticule taken as such) alone.
    pub ranging: Option<Ranging> }

/// A ranging instrument (docs/42 §8): its error, 1 sd in metres at range R,
/// sqrt((`frac_floor` R)^2 + (`sd_1km_m` (R/1000 m)^`exp`)^2): a stadiametric sight (a fixed
/// angular reading error on a target of assumed height: the error in metres goes as R^2, with a
/// floor from the target's unknown aspect and height), a ranging machine gun (~R), an optical
/// rangefinder (R^2), a laser (R^0). Used out to `max_m`; beyond it, and wherever the eye is
/// better, the crew estimate by eye. Not scaled by training (docs/42 §8.1 "for the
/// parameters" (2)). `means` names it for the record.
#[derive(Clone, Copy, Debug)]
pub struct Ranging { pub means: &'static str, pub sd_1km_m: Param, pub exp: Param, pub frac_floor: Param, pub max_m: Param }
impl Ranging {
    /// Its error at `range` m, 1 sd, m (infinite beyond `max_m`).
    pub fn sd_m(&self, range: f64) -> f64 {
        if range > self.max_m.v() { return f64::INFINITY }
        let a = self.frac_floor.v() * range;
        let b = self.sd_1km_m.v() * (range / 1000.0).max(0.0).powf(self.exp.v());
        (a * a + b * b).sqrt()
    }
}
impl Gunnery {
    /// The factor on the range and laying errors of a gunner with `months` of training.
    pub fn skill_k(&self, months: f64) -> f64 {
        if self.skill_exp.v() == 0.0 { return 1.0 }
        (self.skill_ref_months / months.max(0.5)).powf(self.skill_exp.v())
    }
    /// The range error (1 sd, a fraction of the range) of a gunner with `months` of training
    /// estimating by eye: the skill law, not below `eye_floor`.
    pub fn range_err(&self, months: f64) -> f64 { (self.range_err_sd.v() * self.skill_k(months)).max(self.eye_floor.v()) }
    /// The crew's range error at `range` m (1 sd, a fraction of the range): their instrument
    /// where it reaches and is better than the eye, else the eye (docs/65 §65.18.1).
    pub fn range_err_at(&self, months: f64, range: f64) -> f64 {
        let eye = self.range_err(months);
        match &self.ranging { Some(r) if range > 1.0 => (r.sd_m(range) / range).min(eye), _ => eye }
    }
}
impl Default for Gunnery {
    fn default() -> Gunnery {
        let p = |v: f64, unit: &'static str| Param::new(v, unit, crate::data::Grade::T, "1944 figure (rb-sim platform, fitted on drill-tank-gunnery; docs/13 §2.4)");
        Gunnery { range_err_sd: p(0.11, "fraction of range"), bracket_keep: p(0.5, "1"), lead_err: p(0.3, "fraction of lead"), lay_start_mrad: p(3.0, "mrad"), lay_settled_mrad: p(0.5, "mrad"), moving_mult: p(4.0, "1"), skill_ref_months: 8.0, skill_exp: p(0.0, "1"), eye_floor: p(0.0, "fraction of range"), ranging: None }
    }
}

/// What a fire in the vehicle's ammunition does (docs/12 §7a): the chance that an ammunition
/// fire explodes at once (catastrophic), and the time after which a fire takes the vehicle
/// (the ammunition cooks off), s. Stowage (wet, armoured bins, below the turret ring) and
/// propellant change both. Pack key `ammo_fire`; absent, the 1944 figures.
#[derive(Clone, Copy, Debug)]
pub struct AmmoFire { pub explode_p: Param, pub cook_off_s: Param }
impl Default for AmmoFire {
    fn default() -> AmmoFire {
        let p = |v: f64, unit: &'static str| Param::new(v, unit, crate::data::Grade::D, "1944 figure (rb-sim platform; the draft's p_explode / p_fire ~0.25-0.33)");
        AmmoFire { explode_p: p(0.3, "probability"), cook_off_s: p(90.0, "s") }
    }
}

#[derive(Clone, Debug)]
pub struct PlatformType {
    pub name: &'static str,
    pub class: PlatformClass,
    pub hull: HullBox,
    pub turret: Option<TurretBox>,
    pub plates: Vec<Plate>,
    pub components: Vec<ComponentType>,
    pub slots: Vec<SlotType>,
    pub mounts: Vec<MountType>,
    pub mobility: Mobility,
    /// Grade T placeholder values (no source yet) are in this type.
    pub placeholder: bool,
    /// A towed gun served by a detachment on foot (docs/21): None for vehicles and crewless guns.
    pub gun: Option<GunSpec>,
    /// How its guns are laid (sights, rangefinding) and what an ammunition fire does.
    pub gunnery: Gunnery,
    pub ammo_fire: AmmoFire,
    /// Its night devices (docs/24 §4): None, none.
    pub night: Option<NightKit>,
}

/// Night devices of a vehicle (docs/24 §4): active infrared. `viewer_mag`: magnification of its
/// IR sights (gunner's and commander's), which see what an IR source lights and any IR source
/// shining toward them; `searchlight_m`: reach of its IR searchlight (on the gun mantlet,
/// turning with the gun), within `beam_half_rad` of the gun's line; `searchlight_db`: none (it
/// is silent). A vehicle without a searchlight but with a viewer (a passive watcher) still sees
/// the beams of others.
#[derive(Clone, Copy, Debug)]
pub struct NightKit { pub viewer_mag: Param, pub searchlight_m: Param, pub beam_half_rad: f64 }

/// A towed gun served by its detachment on foot (docs/21-anti-tank-guns.md): its men are not
/// aboard (`World::aboard`) but serve it from their posts (`slots`: the seat is the man's place
/// in the hull frame, kneeling beside or behind the shield). The hull box is the shield, cradle
/// and carriage; the trail is not modelled as a body. What it takes to bring it into action,
/// swing its trail beyond the carriage's traverse (the mount's `arc_deg`), how it shows and how
/// its doctrine opens fire. Moving it by hand is the kernel's (rb-sim `atgun`: rolling resistance
/// of the ground against what its men can push, docs/19).
#[derive(Clone, Copy, Debug)]
pub struct GunSpec {
    /// The full detachment, men.
    pub crew_full: u32,
    /// Fewest men who can bring it into action, limber it or swing its trail.
    pub min_men: u32,
    /// Bringing it into action from the move (trail legs opened, spades set, sight fitted) and
    /// closing it up again, s, with the full detachment (longer with fewer: × full / n).
    pub emplace_s: Param,
    pub limber_s: Param,
    /// Swinging the trail beyond the carriage's traverse, rad/s with the full detachment.
    pub shift_rad_s: Param,
    /// Depth it sits in its pit when dug in, m (the shield top shows over the parapet).
    pub dug_sink_m: Param,
    /// Detection-rate factors against a tank's: still in the open (its low silhouette), dug in,
    /// camouflaged (nets, cut branches).
    pub conceal_open: Param,
    pub conceal_dug: Param,
    pub conceal_camo: Param,
    /// Muzzle blast and the dust it raises: detection rate × `blast_mult` for `blast_s` after a
    /// round (in place of the vehicles' firing factor).
    pub blast_mult: Param,
    pub blast_s: Param,
    /// Fire discipline of its doctrine: under a hold-fire order, open on armour only within
    /// `open_fire_m`, or on a flank shown within `effective_m`.
    pub open_fire_m: Param,
    pub effective_m: Param,
}

/// What a towed gun is doing (docs/21).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GunMode {
    /// Trails closed: it can be moved (towed or by hand), not fired.
    Limbered,
    /// Coming into action until `done`.
    Emplacing { done: crate::Time },
    /// In action: trails spread, spades in, it can be laid and fired.
    InAction,
    /// Being limbered up until `done`.
    Limbering { done: crate::Time },
}
impl GunMode {
    pub fn code(self) -> u8 { match self { GunMode::Limbered => 0, GunMode::Emplacing { .. } => 1, GunMode::InAction => 2, GunMode::Limbering { .. } => 3 } }
}

/// The state of a towed gun on the field (docs/21): its mode, whether it is dug in and
/// camouflaged, how many men served it at the last step, and whether they are moving it.
#[derive(Clone, Debug)]
pub struct GunState {
    pub mode: GunMode,
    pub dug_in: bool,
    pub camouflaged: bool,
    /// Men at their posts serving it (rb-sim `atgun::servers`), counted each tick.
    pub servers: u8,
    /// Being moved by hand (to `Platform::move_to`).
    pub pushing: bool,
    /// Its trail being swung toward `Platform::slew_to` (spades out since).
    pub shifting_since: Option<crate::Time>,
}
impl PlatformType {
    pub fn plate(&self, part: Part, face: Face) -> Option<&Plate> { self.plates.iter().find(|p| p.part == part && p.face == face) }
    /// The plate of a face at height `z` (frame of the part): the one whose height range holds
    /// it, else the nearest in height.
    pub fn plate_at(&self, part: Part, face: Face, z: f64) -> Option<&Plate> {
        let d = |p: &Plate| p.z_range.map_or(0.0, |(a, b)| if z < a { a - z } else if z > b { z - b } else { 0.0 });
        self.plates.iter().filter(|p| p.part == part && p.face == face).min_by(|a, b| d(a).total_cmp(&d(b)))
    }
    pub fn slot_of(&self, role: SlotRole) -> Option<usize> { self.slots.iter().position(|s| s.role == role) }
    /// Height of the highest point (turret roof or hull roof), m above the ground.
    pub fn height_m(&self) -> f64 { self.hull.top_m() + self.turret.map_or(0.0, |t| t.height_m) }
    /// Frontal area presented, m² (hull + turret front), for sight.
    pub fn frontal_m2(&self) -> f64 { self.hull.width_m * self.hull.height_m + self.turret.map_or(0.0, |t| t.width_m * t.height_m) }
}

/// What strikes armour and how it defeats it (docs/14 §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundKind {
    /// Full-calibre armour piercing shot (capped or not; a filler in `filler_kg` bursts behind the plate).
    Ap,
    /// Composite-rigid / HVAP: a hard core; high penetration close in, falling fast.
    Apcr,
    /// Shaped charge (bazooka, Panzerfaust, Panzerschreck, rifle grenade): penetration does not
    /// fall with range.
    Heat,
    /// High explosive: bursts on impact; defeats thin plate only, fragments outside.
    He,
    /// Small-arms bullet (ball or AP).
    Bullet,
}
impl RoundKind {
    pub fn name(self) -> &'static str { match self { RoundKind::Ap => "ap", RoundKind::Apcr => "apcr", RoundKind::Heat => "heat", RoundKind::He => "he", RoundKind::Bullet => "bullet" } }
    pub fn from_name(s: &str) -> Option<RoundKind> { [RoundKind::Ap, RoundKind::Apcr, RoundKind::Heat, RoundKind::He, RoundKind::Bullet].into_iter().find(|k| k.name() == s) }
}

/// A round (projectile) with its terminal data. `pen_mm`: penetration of rolled homogeneous
/// plate, mm, against range, m, at plate angle `pen_ref_deg` from the vertical (the convention
/// of the source table); interpolated, held flat past the ends. `obliquity_exp`: line-of-sight
/// law exponent n, effective plate = t / cos(θ)^n (n = 1 pure geometry; > 1 for shot that
/// does not normalise, < 1 for capped shot that does). `weapon`: the catalogue weapon it is
/// fired from when a man fires it (a bazooka) or the small-arms weapon it is the bullet of.
#[derive(Clone, Debug)]
pub struct RoundType {
    pub name: &'static str,
    pub kind: RoundKind,
    pub calibre_mm: f64,
    pub mass_kg: Param,
    pub muzzle_v: Param,
    pub bc_g1: Param,
    pub pen_mm: Vec<(f64, f64)>,
    pub pen_ref_deg: f64,
    pub obliquity_exp: f64,
    /// Exponent above 45° obliquity, and the obliquity beyond which full-calibre shot glances
    /// off, degrees.
    pub obliquity_exp_high: f64,
    pub ricochet_deg: f64,
    /// Explosive filler, kg (APHE shell, HE shell, shaped charge): blast and fragments.
    pub filler_kg: f64,
    /// Fragments of its burst (HE): as an area-fire munition's.
    pub frag: Option<FragSpec>,
    pub report_db: Param,
    pub weapon: Option<WeaponTypeId>,
    /// A guided missile (docs/66): flown by the kernel tick by tick under its operator's control
    /// (rb-sim `kernel/guided`) at `muzzle_v`, not resolved as a ray at the shot. None: a round.
    pub guidance: Option<Guidance>,
}

/// How a wire-guided missile is steered (docs/66): MCLOS, the operator flies the missile onto
/// the target with a joystick watching both; SACLOS, he keeps his sight on the target and the
/// set steers the missile onto his line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuidanceKind { Mclos, Saclos }
impl GuidanceKind {
    pub fn name(self) -> &'static str { match self { GuidanceKind::Mclos => "mclos", GuidanceKind::Saclos => "saclos" } }
    pub fn from_name(s: &str) -> Option<GuidanceKind> { [GuidanceKind::Mclos, GuidanceKind::Saclos].into_iter().find(|k| k.name() == s) }
}

/// The operator-in-the-loop model of a guided missile (docs/66 §2), per axis (across the line
/// of sight and in height): launched off his line with an offset of sd `sd_gather_m`, brought
/// onto it with time constant `settle_s` (below `min_m` it cannot be gathered and is not fired);
/// then held on it with a stationary error of sd `sd_settled_m`, correlated over `response_s`;
/// he steers toward where he sees the target `response_s` late, leading by his running estimate
/// of its crossing speed, which lags by `lead_s`. `max_m`: the wire's length.
#[derive(Clone, Copy, Debug)]
pub struct Guidance { pub kind: GuidanceKind, pub min_m: Param, pub max_m: Param, pub sd_settled_m: Param, pub sd_gather_m: Param, pub settle_s: Param, pub response_s: Param, pub lead_s: Param }
impl RoundType {
    /// Penetration at range `r`, mm, against a plate at `pen_ref_deg`.
    pub fn pen_at(&self, r: f64) -> f64 {
        let t = &self.pen_mm;
        if t.is_empty() { return 0.0 }
        if r <= t[0].0 { return t[0].1 }
        for w in t.windows(2) { if r <= w[1].0 { let f = (r - w[0].0) / (w[1].0 - w[0].0).max(1e-9); return w[0].1 + (w[1].1 - w[0].1) * f } }
        t[t.len() - 1].1
    }
}

/// Where a man sits: the platform and the slot index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aboard { pub platform: PlatformId, pub slot: u8 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompState { Ok, Damaged, Destroyed }

/// State of a mount: the round in the breech (a gun) or rounds in the belt (an MG), rounds
/// stowed by type, when it can fire next, and the man's laying on a target: the target, when
/// he started laying, and his range error (fraction), corrected after each observed shot.
#[derive(Clone, Debug)]
pub struct MountState {
    pub loaded: Option<RoundTypeId>,
    pub stowed: Vec<(RoundTypeId, u32)>,
    pub belt: u32,
    pub ready_at: Time,
    pub laid_on: Option<crate::control::AimPoint>,
    pub laid_since: Time,
    pub range_err: f64,
    pub shots_at_target: u32,
    /// Rounds at the present target whose strike the crew saw (each closes the bracket).
    pub sensed: u32,
}

/// A hit on a platform, recorded at the point it struck (hull coordinates), whatever the
/// fidelity of its effects: the face, the plate and the nearest component, what defeated what.
#[derive(Clone, Debug)]
pub struct PlatformHit {
    pub t: Time,
    pub by: PersonId,
    pub round: &'static str,
    /// Point struck in the frame of `part`, m.
    pub at: V3,
    pub part: Part,
    pub face: Face,
    /// Plate thickness, mm, angle of the strike to the plate's normal, rad, and the
    /// line-of-sight thickness the round met, mm.
    pub plate_mm: f64,
    pub obliquity: f64,
    pub los_mm: f64,
    /// Penetration of the round at that range and velocity, mm (normalised to the plate's angle).
    pub pen_mm: f64,
    pub perforated: bool,
    pub range_m: f64,
    /// Index of the component nearest the point struck.
    pub nearest: Option<u8>,
    /// What it did: components disabled, crew struck.
    pub effects: Vec<String>,
}

/// Last round through the armour. Cause attribution and the crew's view
/// both need the latest event, including after the detail buffer fills.
#[derive(Clone, Copy, Debug)]
pub struct Perforation {
    pub t: Time,
    pub by: PersonId,
    pub round: &'static str,
    pub range_m: f64,
}

/// Fixed-size state independent of impact geometry and the event log.
#[derive(Clone, Debug, Default)]
pub struct ImpactSummary {
    pub count: u32,
    pub perforations: u32,
    pub hit_at: Option<Time>,
    pub last_perforation: Option<Perforation>,
}

/// First applicable knockout rule. A perforation alone only counts on the range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnockoutRule { TargetPerforated, Destroyed, Burning, GunDisabled, ImmobileAndDisarmed, NoAbleCrew }

/// A crew member's ability at the instant the vehicle was lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrewCondition { Able, Dead, Unconscious, OutOfAction, CannotWalk, UnableToAct }

/// Evidence at the first transition. Later hits, fires and dismounts can
/// change every one of these facts before the end of a run.
#[derive(Clone, Debug)]
pub struct KnockoutRecord {
    pub t: Time,
    pub rule: KnockoutRule,
    /// In seat order. Empty seats are distinct from incapacitated occupants.
    pub crew: Vec<Option<(PersonId, CrewCondition)>>,
    pub perforations: u32,
    pub last_perforation: Option<Perforation>,
}

/// A vehicle on the field. `crew[i]` is the man in slot i; `hatch_open[i]` his hatch.
#[derive(Clone, Debug)]
pub struct Platform {
    pub id: PlatformId,
    pub ty: PlatformTypeId,
    pub name: String,
    pub side: Side,
    /// Unit of its crew (their organisation), if any.
    pub unit: Option<UnitId>,
    pub pos: V2,
    /// Heading of the hull, rad (0 = east).
    pub heading: f64,
    /// Turret bearing relative to the hull, rad.
    pub turret_az: f64,
    /// Turret bearing it is turning to (relative to the hull).
    pub turret_to: f64,
    /// Ground speed, m/s (negative reversing).
    pub speed: f64,
    pub move_to: Option<V2>,
    /// Speed the driver was told, m/s.
    pub speed_cmd: f64,
    pub crew: Vec<Option<PersonId>>,
    pub hatch_open: Vec<bool>,
    pub mounts: Vec<MountState>,
    pub components: Vec<CompState>,
    /// Burning since (fuel or ammunition fire).
    pub burning: Option<Time>,
    /// Ammunition exploded / gutted: a wreck.
    pub destroyed: bool,
    /// Knocked out: abandoned by its crew or unable to move and fire.
    pub knocked_out: bool,
    /// Present for a knockout observed by the kernel, including with logging off.
    pub loss: Option<Box<KnockoutRecord>>,
    /// Coarse (commander perceives for the crew) or fine.
    pub coarse: bool,
    pub refined_at: Time,
    /// Pushing through a wall: (wall index, done at).
    pub breaching: Option<(usize, Time)>,
    /// First HIT_DETAIL_LIMIT impacts, including local geometry and damage.
    /// The event log also records all subsequent strikes without that geometry.
    pub hits: Vec<PlatformHit>,
    /// All strikes. Use record_hit to update both views together.
    pub impacts: ImpactSummary,
    /// Last time it fired a main gun (flash, sound).
    pub last_fired: Time,
    /// A range target: no crew, never counted knocked out for want of one.
    pub target: bool,
    /// A vehicle without a turret: the bearing its hull is to be slewed to (its gun laid), world, rad.
    pub slew_to: Option<f64>,
    /// Driving backwards to `move_to` (reversing out of a threat's sight, hull to the front).
    pub reversing: bool,
    /// Waypoints round a wall it cannot cross, taken before `move_to` (first is next).
    pub detour: Vec<V2>,
    /// Its planned route to `route_for` (waypoints round costly going and walls, first is next).
    pub route: Vec<V2>,
    pub route_for: Option<V2>,
    /// Fuel aboard, litres (infinite when the type does not track it), and litres still to leak
    /// from holed tanks.
    pub fuel_l: f64,
    pub fuel_leak_l: f64,
    /// Engine running time, s.
    pub engine_s: f64,
    /// A towed gun's state (docs/21); None for a vehicle.
    pub gun: Option<GunState>,
    /// Sunk below the ground in its pit, m (a gun dug in): its frames sit this much lower.
    pub sink_m: f64,
}
impl Platform {
    pub const HIT_DETAIL_LIMIT: usize = 200;

    /// Keep every hit in the running totals, including simultaneous strikes.
    pub fn record_hit(&mut self, hit: PlatformHit) {
        self.impacts.count += 1;
        self.impacts.hit_at = Some(hit.t);
        if hit.perforated {
            self.impacts.perforations += 1;
            self.impacts.last_perforation = Some(Perforation {
                t: hit.t, by: hit.by, round: hit.round, range_m: hit.range_m,
            });
        }
        if self.hits.len() < Self::HIT_DETAIL_LIMIT { self.hits.push(hit); }
    }

    /// A vehicle of type `ty` at `pos` heading `heading`, crewless, its mounts stowed, every
    /// part working, fine (the policy coarsens it).
    pub fn new(id: PlatformId, tyid: PlatformTypeId, ty: &PlatformType, name: String, side: Side, pos: V2, heading: f64) -> Platform {
        Platform { id, ty: tyid, name, side, unit: None, pos, heading, turret_az: 0.0, turret_to: 0.0, speed: 0.0, move_to: None, speed_cmd: 0.0,
            crew: vec![None; ty.slots.len()], hatch_open: vec![false; ty.slots.len()], mounts: ty.mounts.iter().map(initial_mount).collect(),
            components: vec![CompState::Ok; ty.components.len()], burning: None, destroyed: false, knocked_out: false, loss: None, coarse: false, refined_at: 0.0,
            breaching: None, hits: vec![], impacts: ImpactSummary::default(), last_fired: -1e9, target: false, slew_to: None, reversing: false, detour: vec![],
            route: vec![], route_for: None, fuel_l: ty.mobility.fuel.map_or(f64::INFINITY, |f| f.capacity_l.v()), fuel_leak_l: 0.0, engine_s: 0.0,
            gun: ty.gun.map(|_| GunState { mode: GunMode::InAction, dug_in: false, camouflaged: false, servers: 0, pushing: false, shifting_since: None }), sink_m: 0.0 }
    }
    pub fn can_move(&self, ty: &PlatformType) -> bool {
        !self.destroyed && !ty.components.iter().zip(&self.components).any(|(c, s)| c.kind.mobility() && *s == CompState::Destroyed)
    }
    pub fn gun_ok(&self, ty: &PlatformType) -> bool {
        !self.destroyed && !ty.components.iter().zip(&self.components).any(|(c, s)| c.kind.firepower() && *s == CompState::Destroyed)
    }
    /// Bearing of the turret in the world, rad.
    pub fn turret_bearing(&self) -> f64 { self.heading + self.turret_az }
    /// Frame of `part`: origin (world, z = height above the ground under the platform) and
    /// bearing of its x axis.
    pub fn frame(&self, ty: &PlatformType, part: Part) -> (V3, f64) {
        match (part, ty.turret) {
            (Part::Turret, Some(tb)) => { let o = self.pos + V2::from_angle(self.heading) * tb.ring_x_m; (o.with_z(ty.hull.top_m() - self.sink_m), self.turret_bearing()) }
            _ => (self.pos.with_z(-self.sink_m), self.heading),
        }
    }
    /// A point of `part`'s frame in the world (z above the ground under the platform's centre).
    pub fn to_world(&self, ty: &PlatformType, part: Part, p: V3) -> V3 {
        let (o, b) = self.frame(ty, part);
        let xy = o.xy() + p.xy().rotate(b);
        xy.with_z(o.z + p.z)
    }
    /// A world point (z above the ground under the platform) in `part`'s frame.
    pub fn to_local(&self, ty: &PlatformType, part: Part, p: V3) -> V3 {
        let (o, b) = self.frame(ty, part);
        let xy = (p.xy() - o.xy()).rotate(-b);
        xy.with_z(p.z - o.z)
    }
    /// The man in the slot of `role`, if any.
    pub fn crew_in(&self, ty: &PlatformType, role: SlotRole) -> Option<PersonId> { ty.slot_of(role).and_then(|s| self.crew[s]) }
}

/// Entry and exit parameters of a ray (origin `o`, direction `d`, any length) through an
/// axis-aligned box [lo, hi], and the axis and sign of the entry face (axis 0 x, 1 y, 2 z;
/// sign -1 the low face). None if it misses or the box is behind.
pub fn ray_aabb(o: V3, d: V3, lo: V3, hi: V3) -> Option<(f64, f64, usize, f64)> {
    let (mut t0, mut t1, mut ax, mut sg) = (f64::NEG_INFINITY, f64::INFINITY, 0usize, 0.0);
    for (k, (oo, dd, l, h)) in [(o.x, d.x, lo.x, hi.x), (o.y, d.y, lo.y, hi.y), (o.z, d.z, lo.z, hi.z)].into_iter().enumerate() {
        if dd.abs() < 1e-12 {
            if oo < l || oo > h { return None }
        } else {
            let (a, b) = ((l - oo) / dd, (h - oo) / dd);
            let (near, far, s) = if a < b { (a, b, -1.0) } else { (b, a, 1.0) };
            if near > t0 { t0 = near; ax = k; sg = s; }
            if far < t1 { t1 = far; }
        }
    }
    if t0 > t1 || t1 < 0.0 { return None }
    Some((t0, t1, ax, sg))
}

/// A box of a platform: its part, half extents and centre in the part's frame.
pub fn part_box(ty: &PlatformType, part: Part) -> Option<(V3, V3)> {
    match part {
        Part::Hull => { let h = ty.hull; Some((V3::new(-h.length_m / 2.0, -h.width_m / 2.0, h.clearance_m), V3::new(h.length_m / 2.0, h.width_m / 2.0, h.top_m()))) }
        Part::Turret => ty.turret.map(|t| (V3::new(-t.length_m / 2.0, -t.width_m / 2.0, 0.0), V3::new(t.length_m / 2.0, t.width_m / 2.0, t.height_m))),
    }
}

/// The face of a box from the entry axis and sign (x+ front, x- rear, y side, z+ top).
pub fn face_of(axis: usize, sign: f64) -> Face {
    match (axis, sign > 0.0) { (0, true) => Face::Front, (0, false) => Face::Rear, (1, _) => Face::Side, (2, true) => Face::Top, _ => Face::Bottom }
}

/// Where a segment a→b (world, z above datum; `ground` the height of the ground under the
/// platform) first meets the platform: (fraction along the segment, part, face, point in the
/// part's frame, the segment's direction in that frame).
pub fn segment_hit(p: &Platform, ty: &PlatformType, ground: f64, a: V3, b: V3) -> Option<(f64, Part, Face, V3, V3)> {
    let mut best: Option<(f64, Part, Face, V3, V3)> = None;
    for part in [Part::Hull, Part::Turret] {
        let Some((lo, hi)) = part_box(ty, part) else { continue };
        let la = p.to_local(ty, part, V3::new(a.x, a.y, a.z - ground));
        let lb = p.to_local(ty, part, V3::new(b.x, b.y, b.z - ground));
        let d = lb - la;
        if let Some((t0, _t1, ax, sg)) = ray_aabb(la, d, lo, hi) {
            let t = t0.max(0.0);
            if t > 1.0 { continue }
            if best.as_ref().is_none_or(|x| t < x.0) {
                // The entry face is the face crossed going in (`ray_aabb`'s sign).
                let face = face_of(ax, sg);
                best = Some((t, part, face, la + d * t, d.norm()));
            }
        }
    }
    best
}

/// Outward normal of a plate in its part's frame (front leans back by its slope).
pub fn plate_normal(face: Face, slope_deg: f64, local_y: f64) -> V3 {
    let s = slope_deg.to_radians();
    match face {
        Face::Front => V3::new(s.cos(), 0.0, s.sin()),
        Face::Rear => V3::new(-s.cos(), 0.0, s.sin()),
        Face::Side => V3::new(0.0, local_y.signum() * s.cos(), s.sin()),
        Face::Top => V3::new(0.0, 0.0, 1.0),
        Face::Bottom => V3::new(0.0, 0.0, -1.0),
    }
}

/// Default number of rounds a mount starts with.
pub fn initial_mount(m: &MountType) -> MountState {
    match &m.armament {
        Armament::Gun { rounds, .. } => MountState { loaded: rounds.first().map(|r| r.0), stowed: rounds.iter().map(|&(r, n)| (r, if Some(r) == rounds.first().map(|x| x.0) { n.saturating_sub(1) } else { n })).collect(), belt: 0, ready_at: 0.0, laid_on: None, laid_since: 0.0, range_err: 0.0, shots_at_target: 0, sensed: 0 },
        Armament::Mg { rounds, .. } => MountState { loaded: None, stowed: vec![], belt: *rounds, ready_at: 0.0, laid_on: None, laid_since: 0.0, range_err: 0.0, shots_at_target: 0, sensed: 0 },
    }
}

/// What a man aboard sees through, buttoned up: his ports as (world bearing, half width,
/// magnification), from his seat's part. None: he is not aboard, or his head is out of his
/// hatch (he sees all round, as a man on foot).
pub fn view_ports(w: &crate::world::World, p: &crate::person::Person) -> Option<Vec<(f64, f64, f64)>> {
    let a = w.aboard_of(p.id)?;
    if w.head_out(p, a) { return None }
    let pl = w.platform(a.platform);
    let ty = w.catalogue.platform(pl.ty);
    let sl = &ty.slots[a.slot as usize];
    let base = if sl.part == Part::Turret { pl.turret_bearing() } else { pl.heading };
    Some(sl.ports.iter().map(|v| (base + v.az, v.half_width, v.mag)).collect())
}

/// The sights of a man aboard, buttoned up: (world bearing, half width, magnification, sight
/// name; "" optical) per port, as `view_ports`; None when he is not aboard or has his head out.
pub fn view_sights(w: &crate::world::World, p: &crate::person::Person) -> Option<Vec<(f64, f64, f64, &'static str)>> {
    let a = w.aboard_of(p.id)?;
    if w.head_out(p, a) { return None }
    let pl = w.platform(a.platform);
    let sl = &w.catalogue.platform(pl.ty).slots[a.slot as usize];
    let base = if sl.part == Part::Turret { pl.turret_bearing() } else { pl.heading };
    Some(sl.ports.iter().map(|v| (base + v.az, v.half_width, v.mag, v.sight)).collect())
}

/// The best magnification of the ports that hold `bearing` (None: outside every port).
pub fn port_mag(ports: &[(f64, f64, f64)], bearing: f64) -> Option<f64> {
    ports.iter().filter(|(b, h, _)| crate::geom::angle_diff(bearing, *b).abs() <= *h).map(|x| x.2).fold(None, |a: Option<f64>, m| Some(a.map_or(m, |a| a.max(m))))
}

/// Search of a man buttoned up, through ports and vision blocks, against a man on foot,
/// relative to the same man looking out (grade T: narrow fields, thick glass, the noise and
/// motion inside; the crews' own accounts say they were near blind to infantry buttoned).
pub const BUTTONED_SEARCH: f64 = 0.3;

/// Height of a man's head and shoulders out of a hatch, m (from the top of his silhouette).
pub const HEAD_OUT_M: f64 = 0.45;

/// Base of the contact keys of platforms (rb-core `ContactKey`): a platform seen is a contact
/// `PLATFORM_KEY_BASE + id`, never a person's key.
pub const PLATFORM_KEY_BASE: u32 = 0xF000_0000;
pub fn platform_key(id: PlatformId) -> crate::belief::ContactKey { crate::belief::ContactKey(PLATFORM_KEY_BASE + id.0) }
pub fn key_platform(k: crate::belief::ContactKey) -> Option<PlatformId> { (k.0 >= PLATFORM_KEY_BASE).then(|| PlatformId(k.0 - PLATFORM_KEY_BASE)) }
