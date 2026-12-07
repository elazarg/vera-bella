//! Every scalar constant used by the effects models, with unit, grade and source note
//! (framework section 14). Tables (AIS distributions, bleed bands, incapacitation
//! probabilities, region bands) live next to the code that uses them and are grade D
//! estimates as a whole; they are documented there.
//!
//! Nothing here is a precise citation. "Estimate" means an informed guess to be replaced
//! when the source is checked; "T" means a calibration knob.
use rb_core::data::{Grade, Param};

// ---- Atmosphere and physics ---------------------------------------------------------------

pub const GRAVITY: Param = Param::new(9.80665, "m/s^2", Grade::A, "standard gravity");
pub const AIR_DENSITY: Param = Param::new(1.204, "kg/m^3", Grade::A, "dry air at 20 C, 1013 hPa (ICAO-like standard day; no weather at M1)");
pub const SOUND_SPEED: Param = Param::new(343.0, "m/s", Grade::A, "speed of sound in air at 20 C; used for Mach and for the supersonic-crack test");
pub const BC_LB_IN2_TO_KG_M2: Param = Param::new(703.0696, "kg/m^2 per lb/in^2", Grade::A, "unit conversion of sectional density / ballistic coefficient");

// ---- Flight integration ---------------------------------------------------------------------

pub const FLIGHT_STEP: Param = Param::new(7.5, "m", Grade::T, "integration step length (RK2 midpoint); numerical, checked against finer steps in tests");
pub const MAX_RANGE: Param = Param::new(1500.0, "m", Grade::D, "horizontal distance after which a round is no longer followed (estimate; beyond any M1 map)");
pub const SPENT_SPEED: Param = Param::new(90.0, "m/s", Grade::D, "a rifle bullet below this speed is treated as spent (estimate; ~40 J for a 10 g ball)");
pub const NEAR_MISS_RADIUS: Param = Param::new(10.0, "m", Grade::D, "closest approach within which a passing round is reported as a near miss (platoon doc 3.3)");
pub const BODY_RADIUS_STANDING: Param = Param::new(0.20, "m", Grade::D, "radius of the vertical cylinder standing for an upright body (estimate: 0.4 m shoulder-chest width presented)");
pub const BODY_RADIUS_KNEELING: Param = Param::new(0.25, "m", Grade::D, "cylinder radius for a kneeling body (bent legs widen the footprint; estimate)");
pub const LYING_LENGTH: Param = Param::new(1.7, "m", Grade::D, "length of the box standing for a lying body (estimate)");
pub const LYING_WIDTH: Param = Param::new(0.5, "m", Grade::D, "width of the lying-body box (estimate)");
pub const LYING_HEIGHT: Param = Param::new(0.35, "m", Grade::D, "height of the lying-body box (equals Posture::Prone top)");
pub const MUZZLE_BELOW_EYE: Param = Param::new(0.05, "m", Grade::D, "bore line below the eye when aiming (estimate)");

// ---- Aim error ------------------------------------------------------------------------------

pub const POSTURE_PRONE_BIPOD: Param = Param::new(0.8, "x", Grade::D, "hold-error factor prone on a bipod relative to prone supported (estimate)");
pub const POSTURE_KNEELING: Param = Param::new(2.0, "x", Grade::D, "hold-error factor kneeling vs prone (estimate from marksmanship-manual group sizes)");
pub const POSTURE_STANDING: Param = Param::new(3.5, "x", Grade::D, "hold-error factor standing off-hand vs prone (estimate)");
pub const HEAVY_WEAPON_UPRIGHT: Param = Param::new(1.6, "x", Grade::D, "extra hold factor for a weapon heavier than 8 kg fired kneeling or standing (MG from the hip/shoulder; estimate)");
pub const MOVING_FACTOR: Param = Param::new(2.5, "x", Grade::D, "hold-error factor when the shooter fires while moving (estimate)");
pub const AIM_TIME_EXCESS: Param = Param::new(3.0, "x", Grade::D, "extra hold error of a snap shot: factor = 1 + K exp(-t/tau) (estimate)");
pub const AIM_TIME_TAU: Param = Param::new(1.5, "s", Grade::D, "time constant of aim settling (estimate; 1-2 s)");
pub const FATIGUE_FACTOR: Param = Param::new(1.0, "x per unit fatigue", Grade::D, "hold-error growth with fatigue 0..1 (estimate)");
pub const ARM_FACTOR: Param = Param::new(2.0, "x per unit lost handling", Grade::D, "hold-error growth with lost weapon-handling capacity (estimate)");
pub const IMPAIRED_FACTOR: Param = Param::new(2.0, "x", Grade::D, "hold-error factor when consciousness is Impaired (estimate)");
pub const STRESS_HOLD_FACTOR: Param = Param::new(1.0, "x per unit stress", Grade::T, "hold-error growth with stress 0..1 (tremor; calibration)");
pub const UNAIMED_MRAD: Param = Param::new(35.0, "mrad", Grade::T, "angular error of fire that is not aimed at all (head down, weapon pointed in the general direction; calibration)");
pub const SUPPRESSION_HALF: Param = Param::new(1.5, "near-miss eq.", Grade::T, "suppression at which fire is half way to unaimed: u = s/(s + half) (calibration)");
pub const STRESS_UNAIMED: Param = Param::new(0.3, "per unit stress", Grade::T, "contribution of stress to unaimedness u (calibration)");
pub const PINNED_UNAIMED: Param = Param::new(0.7, "u", Grade::T, "minimum unaimedness of a Pinned man (platoon doc 3.5: pinned men fire blindly; calibration)");
pub const SHAKEN_UNAIMED: Param = Param::new(0.4, "u", Grade::T, "minimum unaimedness of a Shaken man (calibration)");
pub const RANGE_EST_BASE: Param = Param::new(0.30, "log-sd", Grade::D, "range-estimation error of an untrained man, 1 sd of ln(estimate/true) (estimate; wartime range-estimation tests reported errors of tens of %)");
pub const RANGE_EST_SKILL: Param = Param::new(0.15, "log-sd per fieldcraft", Grade::D, "reduction of range-estimation error with fieldcraft 0..1 (estimate)");
pub const BATTLE_SIGHT_ZERO: Param = Param::new(250.0, "m", Grade::D, "range at which the battle-sight setting puts the round on the aim point (estimate; US M1 battle sight about 250-300 yd)");
pub const BATTLE_SIGHT_MAX: Param = Param::new(350.0, "m", Grade::D, "estimated range below which the man keeps battle sight and holds centre (estimate)");
pub const LEAD_ERROR_FRAC: Param = Param::new(0.5, "fraction", Grade::D, "1-sd error of the lead taken on a crossing target, as a fraction of the true lead (estimate)");
pub const LEAD_MATCH_RADIUS: Param = Param::new(1.5, "m", Grade::D, "a person within this distance of the aim point is taken as the target for lead (model bookkeeping)");

// ---- Automatic fire -------------------------------------------------------------------------

pub const BURST_STEP_BIPOD: Param = Param::new(0.8, "mrad/round", Grade::D, "random-walk step of the aim point per round, prone on bipod (estimate; MG beaten zones of a few mils at 500 m)");
pub const BURST_STEP_PRONE: Param = Param::new(2.0, "mrad/round", Grade::D, "burst random-walk step prone without bipod (estimate)");
pub const BURST_STEP_KNEELING: Param = Param::new(3.5, "mrad/round", Grade::D, "burst random-walk step kneeling (estimate)");
pub const BURST_STEP_STANDING: Param = Param::new(6.0, "mrad/round", Grade::D, "burst random-walk step standing / from the hip (estimate)");
pub const BURST_CLIMB: Param = Param::new(0.4, "x step", Grade::D, "upward muzzle climb per round as a fraction of the random-walk step (estimate)");

// ---- Penetration ----------------------------------------------------------------------------

pub const STOP_REF_ENERGY: Param = Param::new(3500.0, "J", Grade::D, "energy of the reference rifle ball for Material::stop_thickness_m (core terrain doc)");
pub const PEN_DEFLECT_MRAD: Param = Param::new(30.0, "mrad", Grade::D, "1-sd deflection after perforating a wall, scaled by fraction of energy lost (estimate)");

// ---- Hand grenade ---------------------------------------------------------------------------

pub const GRENADE_MAX_RANGE: Param = Param::new(35.0, "m", Grade::D, "maximum throw standing, trained man, ~0.6 kg grenade (estimate; FM 23-30 era figures of 30-40 m)");
pub const GRENADE_KNEELING: Param = Param::new(0.85, "x", Grade::D, "throw range factor kneeling (estimate)");
pub const GRENADE_PRONE: Param = Param::new(0.55, "x", Grade::D, "throw range factor prone (estimate)");
pub const GRENADE_ERR_FRAC: Param = Param::new(0.10, "sd/range", Grade::D, "1-sd landing error per axis as a fraction of throw distance (estimate)");
pub const GRENADE_ERR_BASE: Param = Param::new(0.7, "m", Grade::D, "base 1-sd landing error per axis of a man with hold_mrad 1.0 (estimate)");
pub const GRENADE_ERR_UNAIMED: Param = Param::new(3.0, "m", Grade::T, "extra 1-sd landing error of a fully unaimed (suppressed) throw (calibration)");
pub const GRENADE_WALL_BLOCK: Param = Param::new(3.0, "m", Grade::D, "a wall taller than this above the thrower's ground stops a throw (estimate)");
pub const BURST_HEIGHT: Param = Param::new(0.3, "m", Grade::D, "effective height of the fragment source above ground (estimate)");
pub const FRAG_RADIUS: Param = Param::new(15.0, "m", Grade::D, "distance beyond which fragment hits are ignored (estimate; stray fragments fly further but rarely hit)");
pub const FRAG_COUNT: Param = Param::new(400.0, "fragments", Grade::D, "effective number of wounding fragments of a 1944 fragmentation grenade, spread over 4 pi (estimate: Mk II fragmented poorly, giving a few hundred useful fragments plus dust)");
pub const FRAG_MASS_MEDIAN: Param = Param::new(0.0002, "kg", Grade::D, "median fragment mass (estimate)");
pub const FRAG_MASS_LOGSD: Param = Param::new(0.8, "log-sd", Grade::D, "spread of fragment mass, lognormal (estimate)");
pub const FRAG_V0: Param = Param::new(1300.0, "m/s", Grade::D, "initial fragment velocity (estimate; Gurney-type values for a TNT-filled cast-iron body)");
pub const FRAG_DECAY_M: Param = Param::new(12.0, "m", Grade::D, "distance over which a median fragment's velocity falls by 1/e; scales with mass^(1/3) (estimate)");
pub const FRAG_E_MAX: Param = Param::new(400.0, "J", Grade::D, "cap on sampled fragment energy (estimate)");
pub const BLAST_NEAR: Param = Param::new(5.0, "m", Grade::D, "distance within which a burst counts as a near miss (platoon doc 3.3)");

// ---- Wounds ---------------------------------------------------------------------------------

pub const BULLET_E_REF: Param = Param::new(3000.0, "J", Grade::D, "impact energy at which the bullet AIS tables apply (full-power rifle within ~400 m; estimate)");
pub const FRAG_E_REF: Param = Param::new(150.0, "J", Grade::D, "impact energy at which the fragment AIS tables apply (estimate)");
pub const MAJOR_VESSEL_P: Param = Param::new(0.25, "probability", Grade::D, "chance an AIS 3 limb wound involves a major vessel (estimate)");
pub const AIS5_DEATH_RATE: Param = Param::new(1.0 / 900.0, "1/s", Grade::D, "death hazard of each untreated AIS 5 wound apart from bleeding (estimate: most die within tens of minutes without surgery)");
pub const CLOT_TAU_AIS1: Param = Param::new(120.0, "s", Grade::D, "time constant of spontaneous clotting, AIS 1 (estimate)");
pub const CLOT_TAU_AIS2: Param = Param::new(300.0, "s", Grade::D, "time constant of spontaneous clotting, AIS 2 (estimate)");
pub const CLOT_TAU_AIS3: Param = Param::new(1200.0, "s", Grade::D, "time constant of spontaneous clotting, AIS 3 (estimate); AIS 4+ do not clot unaided");

// ---- Physiology -----------------------------------------------------------------------------

pub const LOSS_IMPAIRED: Param = Param::new(0.30, "fraction", Grade::B, "blood loss giving class III haemorrhage: confusion, impaired (ATLS classes)");
pub const LOSS_UNCONSCIOUS: Param = Param::new(0.40, "fraction", Grade::B, "blood loss giving class IV haemorrhage: loss of consciousness (ATLS classes)");
pub const LOSS_DEATH: Param = Param::new(0.55, "fraction", Grade::D, "blood loss treated as fatal without resuscitation (estimate within the 50-60 % band)");
pub const LOSS_MOBILITY_ONSET: Param = Param::new(0.15, "fraction", Grade::D, "blood loss above which mobility falls (class II onset; estimate)");
pub const FATIGUE_REST_TAU: Param = Param::new(120.0, "s", Grade::D, "time constant of short-term fatigue recovery at rest (estimate; minutes)");
pub const REST_SPEED: Param = Param::new(0.2, "m/s", Grade::D, "below this ground speed a man counts as resting (matches Person::moving)");
pub const HEARING_TAU: Param = Param::new(600.0, "s", Grade::D, "time constant of recovery of temporary hearing threshold shift (estimate; real recovery is slower and non-exponential)");

// ---- First aid ------------------------------------------------------------------------------

pub const TREAT_TAU: Param = Param::new(20.0, "s", Grade::D, "time constant of haemostasis rising under a pressure dressing (estimate: ~0.75 of target after 60 s of work)");
pub const TREAT_LIMB: Param = Param::new(0.8, "fraction", Grade::D, "haemostasis reachable by pressure dressing on a limb (estimate; no routine tourniquet in 1944)");
pub const TREAT_HEAD: Param = Param::new(0.6, "fraction", Grade::D, "haemostasis reachable on the head (scalp bleeding compressible; estimate)");
pub const TREAT_NECK: Param = Param::new(0.4, "fraction", Grade::D, "haemostasis reachable on the neck (estimate)");
pub const TREAT_TORSO: Param = Param::new(0.2, "fraction", Grade::D, "haemostasis reachable on thorax, abdomen, pelvis (torso bleeding not field-controllable; estimate)");
pub const TREAT_MEDIC_SPEEDUP: Param = Param::new(1.5, "x", Grade::D, "aid man works faster than a buddy (estimate)");
pub const TREAT_REACH: Param = Param::new(2.0, "m", Grade::D, "maximum distance between helper and patient for first aid (model bookkeeping)");

/// All scalar parameters, by name, for the harness's provenance listing.
pub fn all() -> Vec<(&'static str, Param)> {
    macro_rules! list { ($($n:ident),* $(,)?) => { vec![$((stringify!($n), $n)),*] } }
    list!(
        GRAVITY, AIR_DENSITY, SOUND_SPEED, BC_LB_IN2_TO_KG_M2,
        FLIGHT_STEP, MAX_RANGE, SPENT_SPEED, NEAR_MISS_RADIUS, BODY_RADIUS_STANDING, BODY_RADIUS_KNEELING,
        LYING_LENGTH, LYING_WIDTH, LYING_HEIGHT, MUZZLE_BELOW_EYE,
        POSTURE_PRONE_BIPOD, POSTURE_KNEELING, POSTURE_STANDING, HEAVY_WEAPON_UPRIGHT, MOVING_FACTOR,
        AIM_TIME_EXCESS, AIM_TIME_TAU, FATIGUE_FACTOR, ARM_FACTOR, IMPAIRED_FACTOR, STRESS_HOLD_FACTOR,
        UNAIMED_MRAD, SUPPRESSION_HALF, STRESS_UNAIMED, PINNED_UNAIMED, SHAKEN_UNAIMED,
        RANGE_EST_BASE, RANGE_EST_SKILL, BATTLE_SIGHT_ZERO, BATTLE_SIGHT_MAX, LEAD_ERROR_FRAC, LEAD_MATCH_RADIUS,
        BURST_STEP_BIPOD, BURST_STEP_PRONE, BURST_STEP_KNEELING, BURST_STEP_STANDING, BURST_CLIMB,
        STOP_REF_ENERGY, PEN_DEFLECT_MRAD,
        GRENADE_MAX_RANGE, GRENADE_KNEELING, GRENADE_PRONE, GRENADE_ERR_FRAC, GRENADE_ERR_BASE, GRENADE_ERR_UNAIMED,
        GRENADE_WALL_BLOCK, BURST_HEIGHT, FRAG_RADIUS, FRAG_COUNT, FRAG_MASS_MEDIAN, FRAG_MASS_LOGSD, FRAG_V0,
        FRAG_DECAY_M, FRAG_E_MAX, BLAST_NEAR,
        BULLET_E_REF, FRAG_E_REF, MAJOR_VESSEL_P, AIS5_DEATH_RATE, CLOT_TAU_AIS1, CLOT_TAU_AIS2, CLOT_TAU_AIS3,
        LOSS_IMPAIRED, LOSS_UNCONSCIOUS, LOSS_DEATH, LOSS_MOBILITY_ONSET, FATIGUE_REST_TAU, REST_SPEED, HEARING_TAU,
        TREAT_TAU, TREAT_LIMB, TREAT_HEAD, TREAT_NECK, TREAT_TORSO, TREAT_MEDIC_SPEEDUP, TREAT_REACH,
    )
}
