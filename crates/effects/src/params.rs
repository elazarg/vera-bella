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
pub const MAX_RANGE_GUN: Param = Param::new(5000.0, "m", Grade::D, "a vehicle or towed gun's round: its zero table goes this far, and it is followed to 500 m past its aim point (at least MAX_RANGE, at most this); tank fire to 3-4 km (Golan 1973, docs/24 §5)");
pub const SPENT_SPEED: Param = Param::new(90.0, "m/s", Grade::D, "a rifle bullet below this speed is treated as spent (estimate; ~40 J for a 10 g ball)");
pub const NEAR_MISS_RADIUS: Param = Param::new(10.0, "m", Grade::D, "closest approach within which a passing round is reported as a near miss (platoon doc 3.3)");
pub const BODY_RADIUS_STANDING: Param = Param::new(0.20, "m", Grade::D, "radius of the vertical cylinder standing for an upright body (estimate: 0.4 m shoulder-chest width presented)");
pub const BODY_RADIUS_KNEELING: Param = Param::new(0.25, "m", Grade::D, "cylinder radius for a kneeling body (bent legs widen the footprint; estimate)");
pub const LYING_LENGTH: Param = Param::new(1.7, "m", Grade::D, "length of the box standing for a lying body (estimate)");
pub const LYING_WIDTH: Param = Param::new(0.5, "m", Grade::D, "width of the lying-body box (estimate)");
pub const LYING_HEIGHT: Param = Param::new(0.35, "m", Grade::D, "height of the lying-body box (equals Posture::Prone top)");
pub const FALL_S: Param = Param::new(0.7, "s", Grade::D, "time for a man struck by a bullet to drop: later rounds of the same burst meet him lying (free fall of the centre of mass from standing ~0.4 s, plus the knees giving; estimate)");
pub const LYING_HEAD_HALF_WIDTH: Param = Param::new(0.14, "m", Grade::D, "half width of the head strip at the head end of the lying box; strikes further out are shoulder or arm (M1 helmet ~0.28 m wide; estimate)");
pub const RELIEF_FOLD_DIST: Param = Param::new(1.5, "m", Grade::D, "distance in front of a body at which the micro-relief fold masking it stands (core Terrain::relief_mask_m; estimate: furrows and hummocks repeat every 1-3 m)");
pub const MUZZLE_BELOW_EYE: Param = Param::new(0.05, "m", Grade::D, "bore line below the eye when aiming (estimate)");

// ---- Aim error ------------------------------------------------------------------------------

pub const POSTURE_PRONE_BIPOD: Param = Param::new(0.8, "x", Grade::D, "hold-error factor prone on a bipod relative to prone supported (estimate)");
pub const POSTURE_KNEELING: Param = Param::new(2.0, "x", Grade::D, "hold-error factor kneeling vs prone (estimate from marksmanship-manual group sizes)");
pub const POSTURE_STANDING: Param = Param::new(3.5, "x", Grade::D, "hold-error factor standing off-hand vs prone (estimate)");
pub const POSTURE_RESTED: Param = Param::new(1.3, "x", Grade::D, "hold-error factor standing in a dug fire position with the weapon rested on the parapet, vs prone supported: a rested (supported) position steadies the weapon nearly as well as prone (FM 23-5, 1943, supported positions; group sizes not checked: estimate). MGs and bipod weapons on the parapet take POSTURE_PRONE_BIPOD");
pub const HEAVY_WEAPON_UPRIGHT: Param = Param::new(1.6, "x", Grade::D, "extra hold factor for a weapon heavier than 8 kg fired kneeling or standing (MG from the hip/shoulder; estimate)");
pub const MOVING_FACTOR: Param = Param::new(2.5, "x", Grade::D, "hold-error factor when the shooter fires while moving (estimate)");
/// Aim settling, factor = 1 + K exp(-t/tau) on the hold error after t s of aim. Fitted to the
/// Fort Belvoir trials in ORO-T-160 (docs/03 section 4 rows 1 and 3, grade B): trained men
/// prone against an E-type silhouette hit 0.53-0.92 at 110 yd and 0.15-0.47 at 205-310 yd with
/// 3 s exposures, but only 0.18-0.50 at 110 yd and 0.00-0.19 at 265 yd with 1 s exposures.
/// Taking ~2 s and ~0.5 s of aim inside those exposures (finding the target and bringing the
/// rifle to bear take the rest; grade D), a man of hold 0.8-1.3 mrad lands inside both rows
/// with K = 4.9, tau = 1.1 s (tests::aim_model_matches_oro_trials). The earlier estimate
/// (K = 3, tau = 1.5 s) gave the same 3 s figures but snap shots twice as good as the trials.
pub const AIM_TIME_EXCESS: Param = Param::new(4.9, "x", Grade::B, "fitted to ORO-T-160 Tables A1 and A3 (3 s vs 1 s exposures); see doc comment");
pub const AIM_TIME_TAU: Param = Param::new(1.1, "s", Grade::B, "fitted to ORO-T-160 Tables A1 and A3; see AIM_TIME_EXCESS");
pub const FATIGUE_FACTOR: Param = Param::new(1.0, "x per unit fatigue", Grade::D, "hold-error growth with fatigue 0..1 (estimate)");
pub const ARM_FACTOR: Param = Param::new(2.0, "x per unit lost handling", Grade::D, "hold-error growth with lost weapon-handling capacity (estimate)");
pub const IMPAIRED_FACTOR: Param = Param::new(2.0, "x", Grade::D, "hold-error factor when consciousness is Impaired (estimate)");
pub const STRESS_HOLD_FACTOR: Param = Param::new(1.0, "x per unit stress", Grade::T, "hold-error growth with stress 0..1 (tremor; calibration)");
pub const UNAIMED_MRAD: Param = Param::new(35.0, "mrad", Grade::T, "angular error of fire that is not aimed at all (head down, weapon pointed in the general direction; calibration)");
pub const SUPPRESSION_HALF: Param = Param::new(1.5, "near-miss eq.", Grade::T, "suppression at which fire is half way to unaimed: u = s/(s + half) (calibration)");
pub const STRESS_UNAIMED: Param = Param::new(0.3, "per unit stress", Grade::T, "contribution of stress to unaimedness u (calibration)");
pub const PINNED_UNAIMED: Param = Param::new(0.7, "u", Grade::T, "minimum unaimedness of a Pinned man (platoon doc 3.5: pinned men fire blindly; calibration)");
pub const SHAKEN_UNAIMED: Param = Param::new(0.4, "u", Grade::T, "minimum unaimedness of a Shaken man (calibration)");
/// Combat degradation of a man who is not suppressed: least unaimedness of a shooter in a fight,
/// that is one who has been under fire (near misses, hits, blasts, or hostile shots heard close)
/// within COMBAT_WINDOW_S or who knows of an enemy (a hostile contact not believed down). Only
/// fire on a range, with no enemy about, is free of it (the ORO-T-160 trials,
/// tests::aim_model_matches_oro_trials). It stands for haste, arousal tremor, flinch and a
/// sight picture not fully taken, and acts as an angular error (UNAIMED_MRAD x u, ~10 mrad at
/// 0.3), so it costs most at long range, where the target is small against it.
///
/// Calibration (grade T), against three combat-record targets at once:
/// - docs/03 row 6 (Rowland, RUSI Journal 1986, via Dupuy, grade C, primary unread): combat hit
///   rates 7-10x below instrumented field exercises, which are themselves a "similar" factor
///   below the range. Against ORO-T-160 Table 1's Ph (range, seen target) rifle fire should
///   therefore lie 15-100x lower at every range (`rb validate` per-range table);
/// - row 7 (ORO-T-160 p. 8, grade C): ~80 % of effective fire under 200 yd, ~90 % under 300 yd;
/// - row 18 (Rowland via Salt, grade D): 75-300 rounds per hit.
/// At 0.15 (the earlier value, fitted to row 18 alone when only men under fire were degraded)
/// rifle fire was only 5-19x below Ph, 52 % of hits fell under 200 yd and rounds per hit were
/// ~50. At 0.30 (`rb validate --runs 24`): 20-43x below Ph from 50 to 400 yd (6x inside 50 yd),
/// 73 % of hits under 200 yd and 86 % under 300 yd, 88 rounds per hit. One value brings all
/// three into band; the steeper fall-off with range follows from the error being angular.
pub const COMBAT_UNAIMED: Param = Param::new(0.30, "u", Grade::T, "calibrated to docs/03 rows 6, 7 and 18 (combat degradation vs range Ph, hit ranges, rounds per hit); see doc comment");
pub const COMBAT_WINDOW_S: Param = Param::new(60.0, "s", Grade::D, "a man under fire in the last minute is still in the fight (estimate)");
pub const RANGE_EST_BASE: Param = Param::new(0.30, "log-sd", Grade::D, "range-estimation error of an untrained man, 1 sd of ln(estimate/true) (estimate; wartime range-estimation tests reported errors of tens of %)");
pub const RANGE_EST_SKILL: Param = Param::new(0.15, "log-sd per fieldcraft", Grade::D, "reduction of range-estimation error with fieldcraft 0..1 (estimate)");
pub const BATTLE_SIGHT_ZERO: Param = Param::new(250.0, "m", Grade::D, "fallback battle-sight zero when the catalogue WeaponType::battle_zero_m is missing (<= 0) (estimate; US M1 battle sight about 250-300 yd)");
pub const BATTLE_SIGHT_MAX: Param = Param::new(350.0, "m", Grade::D, "estimated range below which the man keeps battle sight and holds centre (estimate)");
pub const BATTLE_SIGHT_MARGIN: Param = Param::new(100.0, "m", Grade::D, "a man also keeps battle sight up to this far beyond his weapon's zero (so long-zeroed weapons are not re-sighted inside their zero; estimate)");
pub const LEAD_ERROR_FRAC: Param = Param::new(0.5, "fraction", Grade::D, "1-sd error of the lead taken on a crossing target, as a fraction of the true lead (estimate)");
/// Swing onto a new target. A fast aimed movement ends with a scatter proportional to its
/// amplitude over its duration (Schmidt's law: effective target width W_e = a + b A / MT,
/// b ~ 0.013 for arm movements with W_e the 1-sd scatter; Schmidt, Zelaznik, Hawkins, Frank &
/// Quinn, "Motor-output variability", Psychological Review 86, 1979; grade B for the law). For
/// a rifle swung onto a man in ~0.3 s (MT) that is ~4 % of the angle swung, 1 sd per axis, and
/// it settles out with the hold, as AIM_TIME_TAU (the residual is multiplied by
/// exp(-t / AIM_TIME_TAU) after t s on the new point). Grade D for carrying arm-movement figures
/// over to swinging a rifle or SMG. On the range (ORO-T-160, AIM_TIME_EXCESS) the targets appear
/// within a few degrees of the line the man watches, so the term is ~1-3 mrad there and is
/// absorbed in that fit; in close combat a man appearing round a corner or abreast is 45-90
/// degrees off the muzzle, and a snap shot at him carries 30-60 mrad, 0.3-0.6 m at 10 m.
pub const SWING_ERR_FRAC: Param = Param::new(0.04, "sd/rad swung", Grade::D, "Schmidt et al. 1979 speed-accuracy law (B) applied to a ~0.3 s weapon swing; see doc comment");
/// Visuomotor delay: the sight picture the trigger is pressed on is ~0.2 s old (simple visual
/// reaction time ~0.2 s; Welford (ed.), *Reaction Times*, 1980; grade B for the delay). A man
/// tracking a moving target lags it by v x delay unless he leads it, and the lead he takes is in
/// error by LEAD_ERROR_FRAC: the lead error is LEAD_ERROR_FRAC x v_perp x (time of flight +
/// delay). Negligible at range for walking men (the time of flight dominates beyond ~300 m);
/// at 10 m a man rushing across the line at 4 m/s is missed by ~0.4 m (1 sd).
pub const VISUOMOTOR_DELAY_S: Param = Param::new(0.2, "s", Grade::B, "simple visual reaction time (Welford 1980); see doc comment");
pub const LEAD_MATCH_RADIUS: Param = Param::new(1.5, "m", Grade::D, "a person within this distance of the aim point is taken as the target for lead (model bookkeeping)");

// ---- Automatic fire -------------------------------------------------------------------------

pub const BURST_STEP_BIPOD: Param = Param::new(0.8, "mrad/round", Grade::D, "random-walk step of the aim point per round, prone on bipod (estimate; MG beaten zones of a few mils at 500 m)");
pub const BURST_STEP_PRONE: Param = Param::new(2.0, "mrad/round", Grade::D, "burst random-walk step prone without bipod (estimate)");
pub const BURST_STEP_KNEELING: Param = Param::new(3.5, "mrad/round", Grade::D, "burst random-walk step kneeling (estimate)");
pub const BURST_STEP_STANDING: Param = Param::new(6.0, "mrad/round", Grade::D, "burst random-walk step standing / from the hip (estimate)");
pub const BURST_CLIMB: Param = Param::new(0.4, "x step", Grade::D, "upward muzzle climb per round as a fraction of the random-walk step, weapon on a bipod or rested (estimate)");
/// Muzzle climb per round of an automatic weapon fired without bipod or rest (shoulder or hip),
/// per m/s of the weapon's free-recoil velocity from the bullet (bullet momentum / weapon mass:
/// BAR 0.92, MG 42 0.83, Thompson 0.76, MP 40 0.67 m/s). Anchor (grade B, a trial): ORO-T-160
/// (Hitchman 1952) p. 21, Fort Benning, expert riflemen and marksmen firing "current models of
/// full automatic rifles" in controlled 5-round bursts at a Type E silhouette before a 6 x 6 ft
/// screen: at 100 yd "never did more than one round hit the target or screen from any of the
/// short bursts"; at 50 yd the screen took more than one strike but the silhouette was "not hit
/// more than once from any burst"; "only the first round in a short, fully automatic burst can
/// actually be directed at a point target", the others "fall off a man-size target in an
/// approximately linear pattern" (p. 22). Round 2 off the screen at 100 yd needs more than
/// ~15 mrad of departure (screen top 1.3 m over the aim point), on the screen but off the
/// silhouette at 50 yd between ~11 and ~29 mrad: ~23 mrad for the BAR, the automatic rifle of
/// the trial's period. The scaling to other weapons by recoil velocity is grade D (an SMG climbs
/// less than a full-power automatic rifle). On a bipod or rest BURST_CLIMB applies instead; a gun
/// with a bipod counts as on it unless it is fired on the move (rb-effects `fire`). Before 2026-12-08 unsupported fire climbed 0.4 x the random-walk step
/// (1-3 mrad a round): a hitting SMG burst put ~1 more round into the same man at 15-46 m and
/// ~0.5 at 46-100 m (2 more inside 15 m, which stays so), and 37 % of the men hit by bullets
/// took two or more (`rb validate`: bullet-only men killed 0.42, now 0.40).
pub const BURST_CLIMB_RECOIL: Param = Param::new(25.0, "mrad/round per m/s", Grade::D, "ORO-T-160 p. 21 automatic rifle trial (B) as the anchor, scaled by recoil velocity (D); see doc comment");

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
/// A hand grenade bursts where it lies: its centre is half its diameter up, ~29 mm for a Mk II
/// lying on its side (body ~2.25 in / 57 mm across) and ~35 mm for the head of an M24 (70 mm
/// across); dimensions as commonly published (Wikipedia "Mk 2 grenade", "Model 24 grenade"),
/// period manuals (FM 23-30, 1944) not checked; the larger is taken for both. Until 2026-12-08
/// an "effective height" of 0.3 m (grade D) was used, which put the burst above every fold of
/// the micro-relief (rb-effects `relief_masked_m`). Throwable-item data (docs/06-eras.md E8).
pub const BURST_HEIGHT: Param = Param::new(0.035, "m", Grade::C, "centre of a hand grenade lying on the ground: half its body diameter (Mk II ~57 mm, M24 head 70 mm; secondary)");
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
pub const BLEED_FLOW_AT_DEATH: Param = Param::new(0.35, "fraction", Grade::D, "bleeding rate at LOSS_DEATH as a fraction of the rate at normal pressure (flow follows arterial pressure; mean pressure about a third to half of normal in class IV shock; estimate, docs/17 §3)");
pub const LOSS_MOBILITY_ONSET: Param = Param::new(0.15, "fraction", Grade::D, "blood loss above which mobility falls (class II onset; estimate)");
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

// ---- Smoke (obscurants) ---------------------------------------------------------------------
//
// Optical quantities are for visible light. A cloud's "content" is its total extinction cross
// section, m^2 (= mass of aerosol x mass extinction coefficient). Physical ballpark for the
// emission rates: a hand smoke grenade burns a few hundred grams to ~1 kg of fill in ~1-2 min;
// hygroscopic aerosols (ZnCl2 from HC, phosphoric acid from WP) gain mass from humid air
// (yield factor ~2-4); visible mass extinction coefficients are a few m^2/g. All estimates.

pub const HC_BUILD: Param = Param::new(15.0, "s", Grade::D, "time for an HC grenade (US M8 type) to reach full emission (estimate; 10-20 s build-up, TM 3-300 / FM 3-50 era general description)");
pub const HC_BURN: Param = Param::new(125.0, "s", Grade::D, "burn time of an HC grenade (estimate within the 105-150 s usually quoted for the M8)");
pub const HC_EMIT: Param = Param::new(95.0, "m^2/s", Grade::T, "extinction cross section emitted per second at full burn, HC (tuned (95) to the grade D screening target: one grenade in 3-5 m/s wind screens 20-40 m of frontage at 50-100 m downwind for 1-2 min; physical estimate 40-80 m^2/s)");
pub const HC_SIGMA0: Param = Param::new(1.5, "m", Grade::D, "initial 1-sd radius of HC smoke leaving the canister (estimate)");
pub const HC_HEIGHT0: Param = Param::new(2.0, "m", Grade::D, "initial height of HC smoke at the canister (estimate)");
pub const HC_HEIGHT_MAX: Param = Param::new(10.0, "m", Grade::D, "height an HC cloud grows to (estimate; ground-hugging, slightly buoyant smoke)");
pub const HC_LOSS_TAU: Param = Param::new(900.0, "s", Grade::D, "time constant of loss of HC obscurant other than dilution (deposition, lift-off; estimate: small)");

pub const NB39_BUILD: Param = Param::new(10.0, "s", Grade::D, "build-up time of the German Nebelhandgranate 39 (estimate)");
pub const NB39_BURN: Param = Param::new(100.0, "s", Grade::D, "burn time of the Nebelhandgranate 39 (estimate; ~100 s)");
pub const NB39_EMIT: Param = Param::new(65.0, "m^2/s", Grade::D, "emission at full burn, Nb.Hgr. 39 (estimate: taken as slightly below HC_EMIT, similar zinc/chloride smoke mixture)");

pub const WP_BURN: Param = Param::new(1.0, "s", Grade::D, "time over which a WP grenade (US M15 type) releases its smoke (estimate: dense cloud within 1-2 s of the burst)");
pub const WP_CONTENT: Param = Param::new(6000.0, "m^2", Grade::D, "total extinction cross section of an M15 WP cloud (estimate: ~0.4 kg WP x yield ~3.5 x ~4 m^2/g)");
pub const WP_SIGMA0: Param = Param::new(5.0, "m", Grade::D, "initial 1-sd radius of the WP cloud (estimate; burning particles are thrown ~10-20 m)");
pub const WP_HEIGHT0: Param = Param::new(5.0, "m", Grade::D, "initial height of the WP cloud (estimate)");
pub const WP_HEIGHT_MAX: Param = Param::new(12.0, "m", Grade::D, "height the hot WP cloud grows to (estimate; WP smoke pillars)");
pub const WP_LOSS_TAU: Param = Param::new(30.0, "s", Grade::D, "time constant of loss of WP obscurant from the ground layer by buoyant rise (pillaring) (estimate; gives ~60 s useful screen)");
pub const WP_BURN_RADIUS: Param = Param::new(3.0, "m", Grade::D, "radius within which burning phosphorus may wound (estimate; particles fly further but rarely wound)");
pub const WP_BURN_P: Param = Param::new(0.6, "probability", Grade::D, "chance of a phosphorus burn at the burst point, falling linearly to 0 at WP_BURN_RADIUS (estimate)");
pub const SHELL_SMOKE_SPREAD_M: Param = Param::new(6.0, "m", Grade::D, "1-sd scatter of the smoke sources of a bursting smoke shell or mortar bomb round its burst point (estimate: WP particles and ejected HC canisters land ~5-20 m from the burst, FM 23-90 / TM 9-1901 general descriptions)");
pub const WP_BURN_ENERGY: Param = Param::new(30.0, "J", Grade::D, "equivalent fragment energy used to grade a phosphorus burn in the fragment AIS table (estimate: mostly AIS 1-2)");

pub const SMOKE_SIGMA_GROWTH: Param = Param::new(0.2, "m per m travelled", Grade::D, "growth of a puff's 1-sd radius with distance drifted (Gaussian puff; Pasquill-Gifford neutral-stability ballpark, near-ground meander included; estimate within 0.15-0.3)");
pub const SMOKE_HEIGHT_GROWTH: Param = Param::new(0.1, "m per m travelled", Grade::D, "growth of cloud height with distance drifted (vertical spread ~ 0.06 x in neutral stability; top ~ 2 sigma_z; estimate)");
pub const SMOKE_CALM_SPEED: Param = Param::new(0.5, "m/s", Grade::D, "minimum effective drift speed for dispersion, so smoke still spreads in calm air (estimate)");
pub const SMOKE_PUFF_INTERVAL: Param = Param::new(3.0, "s", Grade::T, "a burning canister is represented as puffs released every this many seconds (numerical; spacing ~ wind x interval should stay below the puff size)");
pub const SMOKE_RELEASE_FRACTION: Param = Param::new(0.5, "fraction", Grade::T, "fraction of the smoke at the canister released as a drifting puff each interval (numerical; smooths the source)");
pub const SMOKE_MIN_DEPTH: Param = Param::new(0.05, "optical depth", Grade::D, "a drifting cloud whose centre optical depth falls below this is removed (transmittance > 0.95)");

// ---- Black-powder smoke (docs/07 §1.6) ------------------------------------------------------
// A discharge puts ~56 % of the charge's mass into the air as solids (K2CO3, K2SO4, K2S; grade A
// chemistry, docs/07 §1.1); the pack gives that mass per shot (`WeaponExtra::smoke_kg`). What a
// gram of it does to sight is not measured anywhere found (docs/07 §1.6, §9): BP_EXTINCTION is a
// calibration knob against Kincaid's band (lines 80 yd apart in sustained fire see each other
// only by the flashes).
pub const BP_EXTINCTION: Param = Param::new(2500.0, "m^2/kg", Grade::T, "mass extinction coefficient of fresh black-powder smoke (hygroscopic potassium-salt aerosol), visible light; tuned to Kincaid 1830 (docs/07 §1.6: 73 m between firing lines, only flashes seen); hygroscopic salt smokes are of order 2-5 m^2/g, estimate");
pub const BP_SIGMA0: Param = Param::new(1.0, "m", Grade::D, "1-sd radius of the puff a musket leaves at its muzzle (estimate: the cloud of one shot is 2-3 m across within a second)");
pub const BP_HEIGHT0: Param = Param::new(2.5, "m", Grade::D, "height of a fresh discharge puff (estimate: fired at shoulder height, the hot gas rises a little)");
pub const BP_HEIGHT_MAX: Param = Param::new(8.0, "m", Grade::D, "height black-powder smoke grows to as it drifts (estimate; it hangs low on a still day, Kincaid)");
pub const BP_LOSS_TAU: Param = Param::new(600.0, "s", Grade::D, "time constant of loss of black-powder obscurant other than dilution (deposition; estimate: the smoke of a battle hangs for many minutes)");
pub const BP_MERGE_M: Param = Param::new(2.0, "m", Grade::T, "a discharge joins the smoke cloud whose centre is within this distance plus the cloud's 1-sd radius, rather than starting a new puff (numerical: keeps the number of clouds near frontage / spacing, conserves obscurant)");

// ---- Dust raised by vehicles (docs/23; raised by rb-sim kernel `weather` on dusty ground) ------
pub const DUST_SIGMA0: Param = Param::new(3.0, "m", Grade::D, "1-sd radius of fresh dust behind a hull ~3 m wide");
pub const DUST_HEIGHT0: Param = Param::new(3.0, "m", Grade::D, "height of fresh dust (thrown up by tracks and wheels: the height of the hull)");
pub const DUST_HEIGHT_MAX: Param = Param::new(12.0, "m", Grade::D, "height the dust grows to as it drifts (estimate)");
pub const DUST_LOSS_TAU: Param = Param::new(60.0, "s", Grade::D, "coarse dust settles within a minute or two (Stokes settling of 20-50 um grains from a few metres: 30-120 s)");

/// All scalar parameters, by name, for the harness's provenance listing.
pub fn all() -> Vec<(&'static str, Param)> {
    macro_rules! list { ($($n:ident),* $(,)?) => { vec![$((stringify!($n), $n)),*] } }
    list!(
        GRAVITY, AIR_DENSITY, SOUND_SPEED, BC_LB_IN2_TO_KG_M2,
        FLIGHT_STEP, MAX_RANGE, MAX_RANGE_GUN, SPENT_SPEED, NEAR_MISS_RADIUS, BODY_RADIUS_STANDING, BODY_RADIUS_KNEELING,
        LYING_LENGTH, LYING_WIDTH, LYING_HEIGHT, FALL_S, LYING_HEAD_HALF_WIDTH, RELIEF_FOLD_DIST, MUZZLE_BELOW_EYE,
        POSTURE_PRONE_BIPOD, POSTURE_KNEELING, POSTURE_STANDING, POSTURE_RESTED, HEAVY_WEAPON_UPRIGHT, MOVING_FACTOR,
        AIM_TIME_EXCESS, AIM_TIME_TAU, FATIGUE_FACTOR, ARM_FACTOR, IMPAIRED_FACTOR, STRESS_HOLD_FACTOR,
        UNAIMED_MRAD, SUPPRESSION_HALF, STRESS_UNAIMED, PINNED_UNAIMED, SHAKEN_UNAIMED,
        RANGE_EST_BASE, RANGE_EST_SKILL, BATTLE_SIGHT_ZERO, BATTLE_SIGHT_MAX, BATTLE_SIGHT_MARGIN, LEAD_ERROR_FRAC, SWING_ERR_FRAC, VISUOMOTOR_DELAY_S, LEAD_MATCH_RADIUS,
        BURST_STEP_BIPOD, BURST_STEP_PRONE, BURST_STEP_KNEELING, BURST_STEP_STANDING, BURST_CLIMB, BURST_CLIMB_RECOIL,
        STOP_REF_ENERGY, PEN_DEFLECT_MRAD,
        GRENADE_MAX_RANGE, GRENADE_KNEELING, GRENADE_PRONE, GRENADE_ERR_FRAC, GRENADE_ERR_BASE, GRENADE_ERR_UNAIMED,
        GRENADE_WALL_BLOCK, BURST_HEIGHT, FRAG_RADIUS, FRAG_COUNT, FRAG_MASS_MEDIAN, FRAG_MASS_LOGSD, FRAG_V0,
        FRAG_DECAY_M, FRAG_E_MAX, BLAST_NEAR,
        BULLET_E_REF, FRAG_E_REF, MAJOR_VESSEL_P, AIS5_DEATH_RATE, CLOT_TAU_AIS1, CLOT_TAU_AIS2, CLOT_TAU_AIS3,
        LOSS_IMPAIRED, LOSS_UNCONSCIOUS, LOSS_DEATH, BLEED_FLOW_AT_DEATH, LOSS_MOBILITY_ONSET, REST_SPEED, HEARING_TAU,
        TREAT_TAU, TREAT_LIMB, TREAT_HEAD, TREAT_NECK, TREAT_TORSO, TREAT_MEDIC_SPEEDUP, TREAT_REACH,
        HC_BUILD, HC_BURN, HC_EMIT, HC_SIGMA0, HC_HEIGHT0, HC_HEIGHT_MAX, HC_LOSS_TAU,
        NB39_BUILD, NB39_BURN, NB39_EMIT,
        WP_BURN, WP_CONTENT, WP_SIGMA0, WP_HEIGHT0, WP_HEIGHT_MAX, WP_LOSS_TAU, WP_BURN_RADIUS, WP_BURN_P, WP_BURN_ENERGY, SHELL_SMOKE_SPREAD_M,
        SMOKE_SIGMA_GROWTH, SMOKE_HEIGHT_GROWTH, SMOKE_CALM_SPEED, SMOKE_PUFF_INTERVAL, SMOKE_RELEASE_FRACTION, SMOKE_MIN_DEPTH,
        BP_EXTINCTION, BP_SIGMA0, BP_HEIGHT0, BP_HEIGHT_MAX, BP_LOSS_TAU, BP_MERGE_M,
        DUST_SIGMA0, DUST_HEIGHT0, DUST_HEIGHT_MAX, DUST_LOSS_TAU,
    )
}
