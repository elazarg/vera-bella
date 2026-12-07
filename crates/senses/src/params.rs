//! Model constants with provenance. Most are tuned (grade T) against the calibration cases in
//! the task description and docs/02-platoon.md section 3.2 / 3.5; see the unit tests that pin them.
use rb_core::data::{Grade, Param};

// ---------------------------------------------------------------- vision

/// Maximum range at which visual detection is attempted, m.
pub const MAX_VISUAL_RANGE: Param = Param::new(1200.0, "m", Grade::D, "beyond ~1.2 km a man is a sub-mrad dot; NVL-style search gives negligible P");
/// Base detection hazard for a fully favourable target, 1/s.
/// Tuned so that a standing walking man in the open at 300 m is found by an alert observer in
/// ~2-3 s (median), a still prone man behind a hedge at 300 m survives minutes, and a firing
/// prone rifleman at 200-400 m is found in ~5-25 s.
pub const LAMBDA0: Param = Param::new(0.10, "1/s", Grade::T, "tuned to the three calibration cases (tests::calib_*)");
/// Apparent size (sqrt of frontal area over range) at which g = 0.5, mrad.
pub const SIZE50_MRAD: Param = Param::new(2.0, "mrad", Grade::T, "Johnson-criteria shape: detection needs ~1-2 resolvable cycles; tuned");
/// Exponent of the size response g = x^k / (x^k + x50^k).
pub const SIZE_EXP: Param = Param::new(2.5, "1", Grade::T, "steepness of search-model size response; tuned");
/// Transmittance below which a line of sight is treated as blocked.
pub const MIN_TRANSMITTANCE: Param = Param::new(0.02, "1", Grade::D, "less than 2 % of light through foliage: no usable image");
/// Height on the target's silhouette used for the main sight line, fraction of top height.
pub const AIM_HEIGHT_FRAC: Param = Param::new(0.7, "1", Grade::D, "centre of upper body");

/// Motion factors (moving targets are far easier to find).
pub const MOTION_CRAWL: Param = Param::new(1.5, "1", Grade::T, "crawling: small, slow motion");
pub const MOTION_WALK: Param = Param::new(3.0, "1", Grade::T, "motion detection literature: x3-5 vs still");
pub const MOTION_QUICK: Param = Param::new(4.0, "1", Grade::T, "faster motion");
pub const MOTION_RUSH: Param = Param::new(5.0, "1", Grade::T, "rushing: upright, fast, abrupt");
/// Fraction by which a moving man's fieldcraft reduces the motion cue (times fieldcraft).
pub const FIELDCRAFT_MOVING: Param = Param::new(0.2, "1", Grade::T, "use of dead ground and pauses");
/// Fraction by which a still man's fieldcraft reduces detectability (times fieldcraft).
pub const FIELDCRAFT_STILL: Param = Param::new(0.5, "1", Grade::T, "camouflage, shadow, stillness discipline");

/// Firing signature: window after a shot in which flash/blast/dust apply, s.
pub const SIGNATURE_WINDOW_S: Param = Param::new(2.0, "s", Grade::D, "flash + smoke + dust cloud persists 1-3 s");
pub const SIGNATURE_RIFLE: Param = Param::new(6.0, "1", Grade::T, "muzzle blast, dust, movement of bolt; tuned to 10-30 s spotting");
pub const SIGNATURE_MG: Param = Param::new(10.0, "1", Grade::T, "sustained bursts, dust from muzzle blast; tuned");
pub const SIGNATURE_PISTOL: Param = Param::new(3.0, "1", Grade::T, "small report");

/// Attention: inside the watched sector, outside it, and all-round scan.
pub const ATT_IN_SECTOR: Param = Param::new(1.0, "1", Grade::T, "reference");
pub const ATT_OUT_SECTOR: Param = Param::new(0.3, "1", Grade::T, "peripheral only");
pub const ATT_ALL_ROUND: Param = Param::new(0.6, "1", Grade::T, "attention spread over 360 degrees");
/// Suppressed observers: attention divided by (1 + k * suppression).
pub const ATT_SUPPRESSION_K: Param = Param::new(2.0, "1", Grade::T, "heads down under fire");
/// Extra attention multiplier when pinned (face in the dirt).
pub const ATT_PINNED: Param = Param::new(0.5, "1", Grade::T, "pinned man barely observes");

/// Friends are perceived by distance only (no LOS): within this range always, m.
pub const FRIEND_RANGE: Param = Param::new(60.0, "m", Grade::D, "comrades nearby are known by sight and sound");
/// ... or within this range if the friend is standing, m.
pub const FRIEND_RANGE_STANDING: Param = Param::new(150.0, "m", Grade::D, "upright friends visible at section scale");

/// Side identification by uniform and silhouette within this range, m.
pub const IDENT_RANGE: Param = Param::new(150.0, "m", Grade::D, "uniform/helmet shape readable at ~150 m");
/// Half-width of the "enemy direction" cone for identification by firing, rad.
pub const ENEMY_CONE_RAD: Param = Param::new(1.05, "rad", Grade::D, "+-60 degrees around the threat direction");

/// Position error: base, plus fraction of range (1 sd radius), m and 1.
pub const POS_ERR_BASE_M: Param = Param::new(1.0, "m", Grade::D, "eyeball placement");
pub const POS_ERR_RANGE_FRAC: Param = Param::new(0.02, "1", Grade::D, "range-estimation error by eye ~10-20 % along, small across; 2 % radial-equivalent");
/// Tracking shrinks the error towards this fraction with time constant TRACK_TAU_S.
pub const POS_ERR_TRACK_FLOOR: Param = Param::new(0.35, "1", Grade::T, "prolonged observation improves placement");
pub const TRACK_TAU_S: Param = Param::new(8.0, "s", Grade::T, "observation time constant");

// ---------------------------------------------------------------- hearing

/// Excess atmospheric/ground attenuation, dB/m.
pub const ATM_DB_PER_M: Param = Param::new(0.005, "dB/m", Grade::D, "ISO 9613 order of magnitude for impulse noise over grass");
/// Bearing error of a shot heard by an inexperienced man, rad (1 sd).
pub const BEARING_SD_NOVICE: Param = Param::new(0.44, "rad", Grade::D, "~25 deg; localisation of gunfire in the field 15-30 deg");
/// Bearing error of an experienced man, rad (1 sd).
pub const BEARING_SD_VETERAN: Param = Param::new(0.26, "rad", Grade::D, "~15 deg");
/// Multiplier on bearing error when the shot is barely audible (SNR < 10 dB).
pub const BEARING_LOW_SNR: Param = Param::new(1.5, "1", Grade::D, "faint sounds localise poorly");
/// Bearing error from a supersonic crack alone, rad (1 sd).
pub const CRACK_BEARING_SD: Param = Param::new(1.05, "rad", Grade::D, "crack seems to come from the side of the trajectory; ~60 deg");
/// Range estimate by ear: log-normal error factor (1 sd).
pub const RANGE_EST_FACTOR: Param = Param::new(1.5, "1", Grade::D, "untrained range by sound within x1.5");
/// Weapon class recognition probability: novice, veteran.
pub const CLASS_P_NOVICE: Param = Param::new(0.3, "1", Grade::D, "estimate");
pub const CLASS_P_VETERAN: Param = Param::new(0.9, "1", Grade::D, "veterans tell MG42 from Bren at once");
/// Blast percept radius, m.
pub const BLAST_RANGE_M: Param = Param::new(50.0, "m", Grade::D, "grenade/mortar felt within ~50 m");

// ---------------------------------------------------------------- belief

/// Growth of a contact's error while unseen, m/s, and its cap, m.
pub const AGE_ERR_RATE: Param = Param::new(1.0, "m/s", Grade::D, "a man can move ~1-3 m/s; belief spreads accordingly");
pub const AGE_ERR_CAP_M: Param = Param::new(150.0, "m", Grade::D, "cap");
/// Contacts unseen and unheard for longer than this are forgotten, s.
pub const FORGET_S: Param = Param::new(300.0, "s", Grade::D, "5 minutes");
/// Base error of a reported (radioed/shouted) contact, m, plus ageing of the report.
pub const REPORT_ERR_M: Param = Param::new(25.0, "m", Grade::D, "verbal description of a position");
/// Heard shot within this estimated range counts as fire at me (sets under_fire_at), m.
pub const HEARD_FIRE_NEAR_M: Param = Param::new(200.0, "m", Grade::D, "close fire");
/// Friend considered "with me" for isolation within this radius and age, m / s.
pub const ISOLATION_R_M: Param = Param::new(20.0, "m", Grade::D, "within voice/touch");
pub const ISOLATION_AGE_S: Param = Param::new(30.0, "s", Grade::D, "recently seen");

// ---------------------------------------------------------------- nerve

/// Suppression decay time constant, s.
pub const SUPP_TAU_S: Param = Param::new(5.0, "s", Grade::T, "Rowland/DSTL: suppression lasts seconds after fire stops");
/// Near-miss weight: w = (REF / miss)^EXP, capped. Crack at 2 m ~ 1.0, at 10 m ~ 0.1.
pub const NM_REF_M: Param = Param::new(2.0, "m", Grade::T, "crack at 2 m = one unit");
pub const NM_EXP: Param = Param::new(1.43, "1", Grade::T, "gives 0.1 at 10 m");
pub const NM_CAP: Param = Param::new(2.0, "1", Grade::T, "cap per round");
/// Blast weight: (REF / dist)^1.5, capped at 3.
pub const BLAST_REF_M: Param = Param::new(15.0, "m", Grade::T, "grenade at 15 m = one unit");
/// Suppression from being hit.
pub const HIT_SUPP: Param = Param::new(3.0, "1", Grade::T, "being hit: drops at once");
/// Thresholds: Pinned above PIN_ON, released below PIN_OFF.
pub const PIN_ON: Param = Param::new(1.5, "1", Grade::T, "hysteresis upper");
pub const PIN_OFF: Param = Param::new(0.5, "1", Grade::T, "hysteresis lower");
pub const SHAKEN_ON: Param = Param::new(0.6, "1", Grade::T, "stress index");
pub const SHAKEN_OFF: Param = Param::new(0.45, "1", Grade::T, "stress index");
pub const BROKEN_ON: Param = Param::new(0.9, "1", Grade::T, "stress index; sticky");
/// Stress rates, 1/s per unit suppression, while wounded, isolated under fire, isolated quiet.
pub const STRESS_SUPP_RATE: Param = Param::new(0.003, "1/s", Grade::T, "~2 min pinned (s~2) to Shaken");
pub const STRESS_WOUND_RATE: Param = Param::new(0.001, "1/s", Grade::T, "wounded man's fear grows");
pub const STRESS_ISOLATED_FIRE_RATE: Param = Param::new(0.0015, "1/s", Grade::T, "alone under fire");
pub const STRESS_ISOLATED_RATE: Param = Param::new(0.0003, "1/s", Grade::T, "alone, quiet");
/// Stress impulses: friend seen going down within 30 m; own hit.
pub const STRESS_FRIEND_DOWN: Param = Param::new(0.08, "1", Grade::T, "casualty seen nearby");
pub const FRIEND_DOWN_R_M: Param = Param::new(30.0, "m", Grade::D, "nearby");
pub const STRESS_HIT: Param = Param::new(0.2, "1", Grade::T, "own wound");
/// Stress recovery: after QUIET_S without fire; with leader within LEADER_R_M (times leadership).
pub const QUIET_S: Param = Param::new(30.0, "s", Grade::D, "lull");
pub const STRESS_QUIET_RATE: Param = Param::new(0.002, "1/s", Grade::T, "recovers over minutes");
pub const LEADER_R_M: Param = Param::new(25.0, "m", Grade::D, "leader present");
pub const STRESS_LEADER_RATE: Param = Param::new(0.003, "1/s", Grade::T, "leader presence");
