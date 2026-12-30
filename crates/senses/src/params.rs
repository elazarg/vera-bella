//! Model constants with provenance. Most are tuned (grade T) against the calibration cases in
//! the task description and docs/02-platoon.md section 3.2 / 3.5; see the unit tests that pin them.
use rb_core::data::{Grade, Param, Tunable};

// ---------------------------------------------------------------- vision

/// Maximum range at which visual detection is attempted, m.
pub const MAX_VISUAL_RANGE: Param = Param::new(1200.0, "m", Grade::D, "beyond ~1.2 km a man is a sub-mrad dot; NVL-style search gives negligible P");
/// Base detection hazard for a fully favourable target, 1/s.
/// Tuned so that a standing walking man in the open at 300 m is found by an alert observer in
/// ~2-3 s (median), a still prone man behind a hedge at 300 m survives minutes, and a firing
/// prone rifleman at 200-400 m is found in ~5-25 s.
pub const LAMBDA0: Param = Param::new(0.10, "1/s", Grade::T, "tuned to the three calibration cases (tests::calib_*)");
/// Near-field detection: a man within a few metres fills a large part of the visual field and
/// is seen in peripheral vision at a glance, wherever the observer is looking; the search model
/// above (LAMBDA0 caps it at one detection per ~10 s even for a large, fully exposed target)
/// describes searching a field at range, not a man at one's elbow. Extra hazard
/// LAMBDA_NEAR * exp(-r / NEAR_FIELD_M) times the target factor and the observer's attention
/// (no sector factor); it vanishes beyond 8 * NEAR_FIELD_M (64 m; at 30 m it is ~0.07/s against LAMBDA0 0.1/s, so it
/// still matters there), and fights beyond ~60 m are untouched. With it a still man crouched in the same trench 2 m away is noticed in about half
/// a second, at 5 m in ~1 s, a still man showing head and shoulders over a parapet 10 m off in
/// a few seconds, and the same man firing (signature) in well under a second.
/// Sources: force-on-force room entries, both sides expecting the fight, gave 0.55 s from the
/// door to the entering officer's shot at a hidden man 3-5 m inside and 0.59 s for the hidden
/// man (Blair & Martaindale 2013, as cited in Blair & Martaindale, IJPSM 19(2), 2017, p. 112;
/// grade B, secondary for the 2013 trial), i.e. detection well under half a second at room
/// distance; fixation rates of ~3 per second (Yarbus 1967) bound it from above. Grade D for the
/// fall-off with range: no trial of detection at 5-30 m was found. (Before 2026-12-08:
/// LAMBDA_NEAR 1.5/s, NEAR_FIELD_M 4 m, which took ~5 s at 10 m for a man in plain view and
/// ~15 s for one firing from a trench; in the close-combat test beds, rb-sim `exercises`, the
/// defender saw the attackers first in 90-98 % of runs and the attackers found him only after
/// he had fired several times.)
pub const LAMBDA_NEAR: Param = Param::new(3.0, "1/s", Grade::D, "peripheral detection of a man within a few metres (see doc comment; Blair & Martaindale 2013/2017, B, for the room-distance end)");
pub const NEAR_FIELD_M: Param = Param::new(8.0, "m", Grade::D, "e-folding range of the near-field term (see LAMBDA_NEAR)");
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

/// Comrades are looked for within this range, m (candidates of `friend_pass`; each is then
/// perceived only if heard within FRIEND_HEAR_M or seen: sight line, light, smoke).
pub const FRIEND_RANGE: Param = Param::new(60.0, "m", Grade::D, "comrades nearby are known by sight and sound");
/// ... or within this range if the friend is standing, m.
pub const FRIEND_RANGE_STANDING: Param = Param::new(150.0, "m", Grade::D, "upright friends visible at section scale");

/// Side identification by uniform and silhouette within this range, m.
pub const IDENT_RANGE: Param = Param::new(150.0, "m", Grade::D, "uniform/helmet shape readable at ~150 m");
/// ... and a man on a horse within this range, m (docs/22): a horseman stands ~2.5 m, and the
/// colour of his coat, his headdress and a lance's pennon read farther than a man's shape on foot;
/// not in standing corn above his horse's withers (only his head and shoulders show).
pub const IDENT_RANGE_MOUNTED: Param = Param::new(400.0, "m", Grade::D, "horse told friend from foe at ~400 m by the colour of the coats, the headdress and lance pennons on a body of horse ~2.5 m high (British judging-distance tables: the colour of a uniform reads to ~400 yd, cited from memory, unverified); estimate. Not farther: at Quatre Bras the 44th and 42nd took French lancers for allied horse until close (Siborne, cited second-hand)");
/// Half-width of the "enemy direction" cone for identification by firing, rad.
pub const ENEMY_CONE_RAD: Param = Param::new(1.05, "rad", Grade::D, "+-60 degrees around the threat direction");

/// Weapon class recognisable by sight within these ranges, m: an MG firing (bursts, muzzle
/// blast, crew), an MG set up on its bipod, an MG carried, and small arms (rifle vs SMG vs pistol).
pub const CLASS_SIGHT_MG_FIRING_M: Param = Param::new(350.0, "m", Grade::D, "long barrel, bipod, two-man crew and burst rhythm; estimate");
pub const CLASS_SIGHT_MG_M: Param = Param::new(300.0, "m", Grade::D, "MG on bipod with crew; estimate");
pub const CLASS_SIGHT_MG_CARRIED_M: Param = Param::new(150.0, "m", Grade::D, "carried MG reads as a long, heavy weapon at uniform range; estimate");
pub const CLASS_SIGHT_SMALL_M: Param = Param::new(100.0, "m", Grade::D, "rifle vs SMG differ in length/magazine only; ~1 mrad detail; estimate");

/// Smoke transmittance below which a sight line is opaque (Beer-Lambert optical depth ~3).
pub const SMOKE_OPAQUE: Param = Param::new(0.05, "1", Grade::D, "optical depth 3: screening-smoke criterion; nothing of a man is seen");
/// A man seen through smoke: his apparent contrast is his inherent contrast times the smoke's
/// transmittance (Koschmieder's law, the path radiance of sunlit white smoke being about that of
/// the sky behind it; Middleton, Vision through the Atmosphere, 1952, grade B for the law), and
/// he is seen only while that is above the eye's threshold contrast for his angular size, which
/// for small targets rises as the inverse of their area (Ricco's law; Blackwell, "Contrast
/// thresholds of the human eye", JOSA 36, 1946: daylight thresholds ~0.003-0.005 for large
/// targets, ~0.02 at 3.6 arcmin, ~0.3 at 0.6 arcmin, 50 % in the laboratory). Threshold
/// C_th = SMOKE_CONTRAST_INF x (1 + (SMOKE_RICCO_MRAD / x)^2), x = sqrt(frontal area) / range,
/// mrad (magnified by an optic). So the same cloud that leaves a man 50 m off in plain view (at
/// least SMOKE_OPAQUE) hides a prone man 650 m off at a transmittance of ~0.25 (Omaha Dog White:
/// a flanking MG 42 kept its tracks on prone men 650 m off through T ~0.15 of HC smoke for an
/// hour, docs/20 §9). Nothing changes without smoke.
pub const SMOKE_MAN_CONTRAST: Param = Param::new(0.4, "1", Grade::D, "inherent contrast of a man in field uniform against grass, sand or the smoke's own luminance, 0.3-0.5 (estimate)");
pub const SMOKE_CONTRAST_INF: Param = Param::new(0.01, "1", Grade::D, "Blackwell 1946 large-target daylight threshold ~0.004 x a field factor ~2-3 for search outside the laboratory (Middleton 1952; Duntley)");
/// Light (fraction of daylight) below which a firing man's muzzle flash shows through smoke as a
/// point source (only its intensity counts) instead of being read as contrast like the man.
pub const SMOKE_FLASH_LIGHT: Param = Param::new(0.5, "1", Grade::D, "dusk: small-arms flash is faint in daylight (flash-hiders, smokeless powder), plain at dusk and at night; estimate");
pub const SMOKE_RICCO_MRAD: Param = Param::new(1.8, "mrad", Grade::D, "~6 arcmin: below it Blackwell's thresholds follow Ricco's law (C x area constant); gives ~0.04 at 3.6 arcmin with the field factor");

/// Position error: base, plus fraction of range (1 sd radius), m and 1.
pub const POS_ERR_BASE_M: Param = Param::new(1.0, "m", Grade::D, "eyeball placement");
pub const POS_ERR_RANGE_FRAC: Param = Param::new(0.02, "1", Grade::D, "range-estimation error by eye ~10-20 % along, small across; 2 % radial-equivalent");
/// Across the line of sight a man seen is placed by his bearing, which the eye reads far better
/// than his range: 1 sd, mrad. Visual acuity is ~0.3 mrad (1 arcmin); pointing at a man-sized
/// object against a background, relating it to features and the body's own hold limit placement
/// to roughly a mil. The isotropic error above (POS_ERR_*) is kept along the line of sight, where
/// range estimation by eye is the limit. Without this split a man aimed at a seen head 300 m off
/// was placed ~5 m to one side and every shot missed by that much.
pub const POS_ERR_BEARING_MRAD: Param = Param::new(1.0, "mrad", Grade::D, "visual acuity 0.3 mrad (Snellen 1 arcmin) and ~1 mil pointing/reference error; estimate");
/// Tracking shrinks the error towards this fraction with time constant TRACK_TAU_S.
pub const POS_ERR_TRACK_FLOOR: Param = Param::new(0.35, "1", Grade::T, "prolonged observation improves placement");
pub const TRACK_TAU_S: Param = Param::new(8.0, "s", Grade::T, "observation time constant");

// ---------------------------------------------------------------- hearing

/// Excess atmospheric/ground attenuation, dB/m.
pub const ATM_DB_PER_M: Param = Param::new(0.005, "dB/m", Grade::D, "ISO 9613 order of magnitude for impulse noise over grass");
/// Rise of the hearing threshold when Capacities::hearing = 0 (linear in capacity), dB.
pub const HEARING_LOSS_DB: Param = Param::new(40.0, "dB", Grade::D, "estimate; same as comms");
/// Speed of sound, m/s.
pub const SOUND_SPEED: Param = Param::new(343.0, "m/s", Grade::A, "dry air at 20 C");
/// A report is masked only by other impulses arriving within this window of it, s.
pub const IMPULSE_MASK_WINDOW_S: Param = Param::new(0.05, "s", Grade::D, "temporal (forward) masking lasts ~50-100 ms; listeners hear single reports between others");
/// Masking by a neighbouring impulse falls off with the gap between arrivals, dB/ms.
pub const IMPULSE_MASK_DECAY_DB_PER_MS: Param = Param::new(0.4, "dB/ms", Grade::D, "forward masking decays ~20 dB over 50 ms; estimate");
/// Battle din: impulsive equivalent level (NoiseField::level_parts) mapped to an index 0..1
/// between these levels, dB; it degrades localisation and recognition of weapon class.
pub const DIN_LO_DB: Param = Param::new(80.0, "dB", Grade::D, "occasional distant firing: no effect");
pub const DIN_HI_DB: Param = Param::new(115.0, "dB", Grade::D, "own squad in a firefight (~115 dB 1-s level)");
/// Bearing error multiplier at full din: sd * (1 + K * din).
pub const DIN_BEARING_K: Param = Param::new(0.8, "1", Grade::D, "reports overlap, echoes confuse direction; estimate");
/// Class-recognition probability multiplier at full din: p * (1 - K * din).
pub const DIN_CLASS_K: Param = Param::new(0.5, "1", Grade::D, "hard to pick out one weapon's signature; estimate");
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
/// Close in, the range of a shot is not guessed: at a few metres the muzzle blast is a physical
/// blow, loud enough to hurt, with flash and smoke where it came from, and the binaural cues
/// (level and the difference between the ears) fix a near source well; the x1.5 estimate above
/// is for reports from tens to hundreds of metres. The log-normal sd of the estimate scales with
/// r / RANGE_EST_CLEAR_M up to that range (floor RANGE_EST_CLOSE_MIN of the far sd). Grade D:
/// no trial of ranging gunfire by ear at under 20 m was found. Qualitative support: perceived
/// auditory distance is compressive, its error growing with source distance, and level and
/// interaural cues dominate close in (Zahorik, Brungart & Bronkhorst, "Auditory distance
/// perception in humans: a summary of past and present research", Acta Acustica united with
/// Acustica 91, 2005; figures not taken from it). Before this, a burst from 8 m was
/// placed at ~25 m often enough that pinned men lost the close contact and aimed at a phantom.
pub const RANGE_EST_CLEAR_M: Param = Param::new(15.0, "m", Grade::D, "muzzle blast within ~15 m is unmistakable (see doc comment)");
pub const RANGE_EST_CLOSE_MIN: Param = Param::new(0.15, "1", Grade::D, "floor on the error factor's log-sd fraction at point blank (estimate)");

/// Log-normal sd of a range estimated by ear at range r (see RANGE_EST_FACTOR, RANGE_EST_CLEAR_M).
pub fn range_est_ln_sd(r: f64) -> f64 {
    RANGE_EST_FACTOR.v().ln() * (r / RANGE_EST_CLEAR_M.v()).clamp(RANGE_EST_CLOSE_MIN.v(), 1.0)
}
/// Weapon class recognition probability: novice, veteran.
pub const CLASS_P_NOVICE: Param = Param::new(0.3, "1", Grade::D, "estimate");
pub const CLASS_P_VETERAN: Param = Param::new(0.9, "1", Grade::D, "veterans tell MG42 from Bren at once");
/// Probability of telling a heard shot as one of ours or the enemy's (at least that of naming
/// the class): novice, veteran.
pub const SIDE_P_NOVICE: Param = Param::new(0.5, "1", Grade::D, "own weapons are familiar from training; estimate");
pub const SIDE_P_VETERAN: Param = Param::new(0.95, "1", Grade::D, "estimate");
/// Blast percept radius, m.
pub const BLAST_RANGE_M: Param = Param::new(50.0, "m", Grade::D, "grenade/mortar felt within ~50 m");
/// A burst at least this loud at 1 m is a shell, a bomb or a mine, noticed as such at a distance
/// (`Percept::Burst`); a grenade (165-172 dB) is not.
pub const BURST_SHELL_DB: Param = Param::new(178.0, "dB SPL @1m", Grade::D, "between the pack's grenades (165-172) and its mortar bombs and shells (176-194); estimate");
/// ... out to where its level has fallen to this (spherical spreading): a 190 dB shell at 500 m,
/// a 194 dB one at 800 m. The flash, smoke and report of a shell place it for anyone that near.
pub const BURST_NOTICE_DB: Param = Param::new(136.0, "dB SPL", Grade::D, "shell bursts are watched and counted from several hundred metres (fall of shot observed at 500-1000 m by the naked eye, FM 6-40, 1945); estimate");

// ---------------------------------------------------------------- belief

/// Growth of a contact's error while unseen, m/s, and its cap, m.
pub const AGE_ERR_RATE: Param = Param::new(1.0, "m/s", Grade::D, "a man can move ~1-3 m/s; belief spreads accordingly");
pub const AGE_ERR_CAP_M: Param = Param::new(150.0, "m", Grade::D, "cap");
/// Contacts unseen and unheard for longer than this are forgotten, s.
pub const FORGET_S: Param = Param::new(300.0, "s", Grade::D, "5 minutes");
/// Base error of a reported (radioed/shouted) contact, m, plus ageing of the report.
pub const REPORT_ERR_M: Param = Param::new(25.0, "m", Grade::D, "verbal description of a position");
/// A heard shot places (or moves) a contact only if its bearing sd is at most this, rad; vaguer
/// shots count as fire from that quarter only. 0.6 rad (~35 deg): a novice's quiet-field 25 deg
/// passes, a novice in the din or a faint report does not.
pub const HEARD_PLACE_MAX_RAD: Param = Param::new(0.6, "rad", Grade::D, "estimate (see doc comment)");
/// Floor on the error of a position fixed by ear from repeated shots, as a fraction of its range.
/// Single-shot errors (bearing 15-25 deg, range x1.5) average down with independent shots, but
/// systematic errors (echoes off hedges and buildings, the listener's bias, several firers
/// heard as one) do not; 0.2 is ~11 deg in bearing with ~x1.2 in range. Grade D: chosen so that
/// fused heard contacts are calibrated (rb facing: ~60 % within 1 err_m of the nearest firer).
pub const HEARD_FLOOR_FRAC: Param = Param::new(0.2, "1", Grade::D, "systematic error of localisation by ear (see doc comment)");
/// A heard shot is put down to a known hostile contact only if the contact lies within this many
/// combined sd of the sound, in bearing and log-range together (chi, 2 degrees of freedom).
pub const HEARD_ASSOC_Z: Param = Param::new(3.0, "1", Grade::D, "~99 % gate for calibrated errors");
/// A heard shot from where a friend (or a friendly group) was seen within this long is taken as
/// friendly fire unless the report is recognised as an enemy weapon, s.
pub const FRIEND_SHOT_AGE_S: Param = Param::new(120.0, "s", Grade::D, "a man keeps track of where his own men went for a couple of minutes (estimate)");
/// Gate for that test, in sd of bearing and of log-range (each widened by the mark's position
/// uncertainty).
pub const FRIEND_SHOT_Z: Param = Param::new(2.5, "1", Grade::D, "~1 % of a friend's shots fall outside 2.5 sd on one of two axes");
/// Uncertainty of a friend's position as last seen, m (he shifts in his position, the mark is
/// where he was).
pub const FRIEND_SLACK_M: Param = Param::new(3.0, "m", Grade::D, "estimate");
/// Heard shot within this estimated range counts as fire at me (sets under_fire_at), m.
pub const HEARD_FIRE_NEAR_M: Param = Param::new(200.0, "m", Grade::D, "close fire");
/// Friend considered "with me" for isolation within this radius and age, m / s.
pub const ISOLATION_R_M: Param = Param::new(20.0, "m", Grade::D, "within voice/touch");
pub const ISOLATION_AGE_S: Param = Param::new(30.0, "s", Grade::D, "recently seen");

// ---------------------------------------------------------------- nerve

/// Suppression decay time constant, s.
pub static SUPP_TAU_S: Tunable = Tunable::new("SUPP_TAU_S", 5.0, "s", Grade::T, "Rowland/DSTL: suppression lasts seconds after fire stops");
/// Near-miss weight: w = (REF / miss)^EXP, capped. Crack at 2 m ~ 1.0, at 10 m ~ 0.1.
pub const NM_REF_M: Param = Param::new(2.0, "m", Grade::T, "crack at 2 m = one unit");
pub const NM_EXP: Param = Param::new(1.43, "1", Grade::T, "gives 0.1 at 10 m");
pub const NM_CAP: Param = Param::new(2.0, "1", Grade::T, "cap per round");
/// Fraction of the near-miss weight for a round that is subsonic where it passes, or that strikes
/// the ground near the man (whizz, thud and dust spout, but no crack at the ear).
pub const NM_SUBSONIC: Param = Param::new(0.5, "1", Grade::T, "the crack (~130-150 dB at a few m) is the main suppressive cue; impacts and subsonic passes are still felt");
/// A comrade's round is outgoing fire, not a near miss, when the man is no farther from the
/// shooter than the round's closest approach plus this slack, m: the closest approach is then at
/// or behind the muzzle (he is beside or behind the shooter) and the round is moving away from
/// him. Soldiers tell their own fire going out (report beside them, crack receding) from incoming
/// fire, and suppression is by definition the response to incoming fire (fire perceived as a
/// threat to oneself); the exemption is qualitative, its geometry an estimate: grade D. Before
/// this a rifleman beside an MG firing 7-round bursts took ~2 suppression units a burst from his
/// own gun (Lanzerath: German friendly near-miss weight ~0.8 of the hostile).
pub const OUTGOING_SLACK_M: Param = Param::new(3.0, "m", Grade::D, "geometry: muzzle 0.7 m ahead of the shooter plus body widths; estimate");
/// Blast weight: (REF / dist)^1.5, capped at 3.
pub const BLAST_REF_M: Param = Param::new(15.0, "m", Grade::T, "grenade at 15 m = one unit");
/// A burst the man expects (he threw the grenade, saw a comrade throw it or heard his
/// "Grenade!" in the last BLAST_EXPECTED_S) and that is at least BLAST_EXPECTED_MIN_M away
/// weighs BLAST_EXPECTED_K of a surprise burst. Suppression is the response to fire perceived
/// as a threat to oneself (OUTGOING_SLACK_M above); a predictable, announced burst beyond the
/// fragment danger close is startling but not threatening (predictable aversive events produce
/// far less fear than unpredictable ones: Rachman, *Fear and Courage*, 1978/1990; grade D for
/// the factor). Before this, an assault team waiting 12-15 m short of its own grenades bursting
/// in the enemy trench was pinned by them.
pub const BLAST_EXPECTED_K: Param = Param::new(0.2, "1", Grade::D, "announced own burst vs surprise burst; estimate");
pub const BLAST_EXPECTED_MIN_M: Param = Param::new(8.0, "m", Grade::D, "inside it fragments still fly about the man (Mk II lethal radius ~5 m, docs/03 row 25)");
pub const BLAST_EXPECTED_S: Param = Param::new(8.0, "s", Grade::D, "fuse 4-5 s after the throw, with margin");
/// Suppression from being hit.
pub const HIT_SUPP: Param = Param::new(3.0, "1", Grade::T, "being hit: drops at once");
/// Thresholds: Pinned above PIN_ON, released below PIN_OFF.
pub static PIN_ON: Tunable = Tunable::new("PIN_ON", 1.5, "1", Grade::T, "hysteresis upper");
pub static PIN_OFF: Tunable = Tunable::new("PIN_OFF", 0.5, "1", Grade::T, "hysteresis lower");
pub static SHAKEN_ON: Tunable = Tunable::new("SHAKEN_ON", 0.6, "1", Grade::T, "stress index");
pub static SHAKEN_OFF: Tunable = Tunable::new("SHAKEN_OFF", 0.45, "1", Grade::T, "stress index");
// Graded responses to stress (docs/10). Stress (0..1) moves a man through: Shaken (gone to
// ground: stays in or crawls to the nearest cover, will not advance, fires little), FallingBack
// (goes back to cover in the rear, to his leader or to friends, then recovers and rejoins), and
// Routed (leaves the fight; recovers rarely). Each state has hysteresis and a way back.
/// Falls back above FALLBACK_ON (+ 0.05 leadership for a leader), back to Shaken below
/// FALLBACK_OFF (+ RALLY_SHAKEN_OFF r with a leader rallying him). Not in close order: a man in
/// the ranks holds or breaks with his body.
/// Grade T. Qualitative: men under fire they could not answer went to ground first, drifted back
/// to cover and to other men when it went on, and were collected and brought forward again
/// (Stouffer et al. 1949 vol. 2 ch. 2; Marshall, Men Against Fire, 1947; Rowland 2006 ch. 9;
/// docs/10 §2); German practice was to fall back to the next position and counterattack at
/// once (H.Dv. 130/2a; docs/10 §2).
pub static FALLBACK_ON: Tunable = Tunable::new("FALLBACK_ON", 0.8, "1", Grade::T, "stress index; docs/10 §3");
pub static FALLBACK_OFF: Tunable = Tunable::new("FALLBACK_OFF", 0.68, "1", Grade::T, "stress index; docs/10 §3");
/// Rout: stress above ROUT_ON (+ 0.05 leadership for a leader) and a drive of at least
/// ROUT_DRIVE_MIN, where drive adds ROUT_K_FLIGHT times the share of the friends he sees within
/// ROUT_SEE_R_M who are fleeing (contagion), ROUT_K_LEADER if his leader is believed down,
/// ROUT_K_FLANK times the evidence of an enemy on his flank or in his rear, ROUT_K_GREEN times
/// (1 - cohesion), and ROUT_K_CLOSE in close order. Stress alone, however high, leaves a man
/// gone to ground or falling back: he routs only when something besides the fire drives him.
/// With the defaults a trained man (cohesion 0.6: 0.2) routs with his leader down and a quarter
/// of the men around him running, or with an enemy in his rear and a few running; a green one
/// (0.35) with his leader down or an enemy in his rear; a man in close order whenever his stress is high enough.
/// Grade T. Qualitative: flight of individuals was the exception in WWII infantry and came with
/// green troops, the loss of the leader, a threat to flank or rear and the sight of others
/// running (Shils & Janowitz 1948; Rowland 2006; Marshall 1947; docs/10 §2); in close order
/// whole bodies broke together (docs/07 §8.2 item 9).
pub static ROUT_ON: Tunable = Tunable::new("ROUT_ON", 0.95, "1", Grade::T, "stress index; docs/10 §3");
pub static ROUT_DRIVE_MIN: Tunable = Tunable::new("ROUT_DRIVE_MIN", 0.6, "1", Grade::T, "drive index; docs/10 §3");
pub static ROUT_K_FLIGHT: Tunable = Tunable::new("ROUT_K_FLIGHT", 0.6, "1", Grade::T, "contagion of flight; docs/10 §3");
pub static ROUT_K_LEADER: Tunable = Tunable::new("ROUT_K_LEADER", 0.25, "1", Grade::T, "leader believed down; docs/10 §3");
pub static ROUT_K_FLANK: Tunable = Tunable::new("ROUT_K_FLANK", 0.3, "1", Grade::T, "enemy on the flank or in the rear; docs/10 §3");
pub static ROUT_K_GREEN: Tunable = Tunable::new("ROUT_K_GREEN", 0.5, "1", Grade::T, "times (1 - cohesion); docs/10 §3");
pub static ROUT_K_CLOSE: Tunable = Tunable::new("ROUT_K_CLOSE", 1.0, "1", Grade::T, "close order: the body breaks as a whole; docs/10 §3");
pub static ROUT_SEE_R_M: Tunable = Tunable::new("ROUT_SEE_R_M", 50.0, "m", Grade::D, "the men of his section and the next; estimate");
/// A routed man recovers (to Shaken) once his stress is below ROUT_OFF (+ RALLY_SHAKEN_OFF r
/// with a leader rallying him): far from the fight, after minutes of quiet. Grade T.
pub static ROUT_OFF: Tunable = Tunable::new("ROUT_OFF", 0.3, "1", Grade::T, "stress index; rarely reached in a fight; docs/10 §3");
/// Stress rates, 1/s per unit suppression, while wounded, isolated under fire, isolated quiet.
pub static STRESS_SUPP_RATE: Tunable = Tunable::new("STRESS_SUPP_RATE", 0.003, "1/s", Grade::T, "~2 min pinned (s~2) to Shaken");
pub static STRESS_WOUND_RATE: Tunable = Tunable::new("STRESS_WOUND_RATE", 0.001, "1/s", Grade::T, "wounded man's fear grows");
pub static STRESS_ISOLATED_FIRE_RATE: Tunable = Tunable::new("STRESS_ISOLATED_FIRE_RATE", 0.0015, "1/s", Grade::T, "alone under fire");
pub static STRESS_ISOLATED_RATE: Tunable = Tunable::new("STRESS_ISOLATED_RATE", 0.0003, "1/s", Grade::T, "alone, quiet");
/// Protection: a man behind a parapet facing the threat (foxhole, bank, wall) that he can drop
/// behind accumulates stress from suppression at PROTECTED_STRESS_K of the rate in the open.
/// Grade T, qualitative support only: men in good holes held under heavy small-arms fire
/// (docs/03 V1: the I&R platoon in log-covered foxholes held through three assaults); Stouffer et
/// al., The American Soldier vol. 2 (1949), ch. 2, report fear rising with felt helplessness and
/// exposure rather than with the noise of fire as such (unverified page). Value tuned, not measured.
pub static PROTECTED_STRESS_K: Tunable = Tunable::new("PROTECTED_STRESS_K", 0.35, "1", Grade::T, "estimate; dug-in men tolerate suppression longer");
/// Least parapet height that counts as protection, m (a man lying behind it is covered: prone
/// top 0.35 m), and how far his body may be from its near face, m.
pub const PROTECT_MIN_H_M: Param = Param::new(0.45, "m", Grade::D, "covers a prone man");
pub const PROTECT_REACH_M: Param = Param::new(1.0, "m", Grade::D, "lying against the parapet");
/// Stress impulses: friend seen going down within 30 m (superseded: friends seen down now act
/// through the situation estimate's severity, STRESS_SEVERITY_RATE; kept for reference); own hit.
pub const STRESS_FRIEND_DOWN: Param = Param::new(0.08, "1", Grade::T, "casualty seen nearby");
pub const FRIEND_DOWN_R_M: Param = Param::new(30.0, "m", Grade::D, "nearby");
pub static STRESS_HIT: Tunable = Tunable::new("STRESS_HIT", 0.2, "1", Grade::T, "own wound");
/// Stress recovery: after QUIET_S without fire; with leader within LEADER_R_M (times leadership).
pub static QUIET_S: Tunable = Tunable::new("QUIET_S", 30.0, "s", Grade::D, "lull");
pub static STRESS_QUIET_RATE: Tunable = Tunable::new("STRESS_QUIET_RATE", 0.002, "1/s", Grade::T, "recovers over minutes");
pub const LEADER_R_M: Param = Param::new(25.0, "m", Grade::D, "leader present");
/// Relief: stress recovery when nothing has come at him for QUIET_S though the fight goes on
/// around him (times 0.5 + 0.5 cohesion; on top of STRESS_QUIET_RATE once all is quiet). A man
/// who has got out of the fire, in cover behind the line, settles in minutes: men gone to ground
/// or fallen back were collected and sent forward again in the same action (docs/10 §2).
/// Grade T. Without it a man fallen back 50 m stayed shaken for the rest of a 30-min battle,
/// as long as he could hear shots within HEARD_FIRE_NEAR_M.
pub static STRESS_RELIEF_RATE: Tunable = Tunable::new("STRESS_RELIEF_RATE", 0.002, "1/s", Grade::T, "docs/10 §3; tuned on lanzerath, bocage, meeting");
pub static STRESS_LEADER_RATE: Tunable = Tunable::new("STRESS_LEADER_RATE", 0.003, "1/s", Grade::T, "leader presence");
/// Rallying (section 3.5: "leaders restore a pinned man by presence and voice"). A leader who can
/// act and is not shaken or broken rallies the men of his side within LEADER_R_M whom his voice
/// reaches (or within RALLY_TOUCH_M regardless of noise), with weight r = leadership (halved if
/// he is pinned himself). Effects, each scaled by r: stress falls faster (STRESS_LEADER_RATE),
/// suppression decays with time constant SUPP_TAU_S / (1 + RALLY_SUPP_DECAY_K r), the pinning
/// threshold rises by (1 + RALLY_PIN_ON_K r), the release threshold by (1 + RALLY_PIN_OFF_K r),
/// and a shaken man steadies RALLY_SHAKEN_OFF r earlier.
pub static RALLY_SUPP_DECAY_K: Tunable = Tunable::new("RALLY_SUPP_DECAY_K", 1.0, "1", Grade::T, "heads come up sooner when the leader calls; estimate");
pub static RALLY_PIN_ON_K: Tunable = Tunable::new("RALLY_PIN_ON_K", 0.3, "1", Grade::T, "men near a steady leader take more before going to ground; estimate");
pub static RALLY_PIN_OFF_K: Tunable = Tunable::new("RALLY_PIN_OFF_K", 1.5, "1", Grade::T, "a pinned man gets up and fires again at the leader's order; estimate");
/// Commitment of the assault. A man launched in the assault (an Assault order, going for its
/// objective at the double or a rush, within ASSAULT_COMMIT_M of it) takes more fire before he
/// goes to ground: the pinning threshold rises by (1 + ASSAULT_PIN_ON_K c), c the mean of his
/// unit's proficiency and cohesion (0..1). The assault, once launched, is pressed home without
/// halting: men who stop in the open under the defender's fire at close range are lost, and the
/// enemy position is the nearest cover (FM 7-10, 1944, the assault; FM 21-100, 1941; grade C,
/// qualitative). Trained and cohesive units press home; green ones go to ground man by man.
/// Grade T for the size: no measurement of the effect was found. Before 2026-12-08 a man in the
/// final rush was pinned at the same suppression as a man lying in a field, and assaults broke
/// up man by man 5-15 m short (cqb-pair, cqb-team).
pub static ASSAULT_PIN_ON_K: Tunable = Tunable::new("ASSAULT_PIN_ON_K", 1.0, "1", Grade::T, "assault momentum; qualitative support FM 7-10 (1944) and FM 21-100 (1941), see doc comment");
pub const ASSAULT_COMMIT_M: Param = Param::new(40.0, "m", Grade::D, "the final assault is launched from ~30-40 m (docs/04 6.3; the assault position)");
pub static RALLY_SHAKEN_OFF: Tunable = Tunable::new("RALLY_SHAKEN_OFF", 0.1, "1", Grade::T, "encouragement shortens recovery from shaken; estimate");
/// Shouted voice at 1 m, dB SPL (same as comms' shout).
pub const RALLY_SHOUT_DB_1M: Param = Param::new(88.0, "dB", Grade::D, "shouted speech ~85-90 dB at 1 m");
/// Reduction of the impulsive noise level for hearing a voice between shots, dB.
pub const RALLY_GLIMPSE_DB: Param = Param::new(52.0, "dB", Grade::T, "impulses fill ms of each second; tuned so the comms calibration firefight (115 dB impulsive 1-s level) leaves ~18 m of shouting range, as section 6");
/// Within this distance a leader's presence counts whatever the noise (touch, gestures), m.
pub const RALLY_TOUCH_M: Param = Param::new(3.0, "m", Grade::D, "beside the man");

// ---------------------------------------------------------------- person cues (docs/04 §2.1)
//
// Ranges at which a cue on a seen person can be made out by day, attended (in the watched
// sector, or a tracked contact) and peripheral, m. Grade D: docs/04 §2.1 table (estimates
// after the Johnson criteria and field-observation practice; need sources). Between the two
// the range is interpolated on the observer's attention; it is multiplied by the light factor
// and by the smoke transmittance of the sight line (the square root of it for a muzzle flash
// or tracer, which are bright point sources).

/// Neighbours within this range are glanced at more often (FRIEND_REFRESH_NEAR_S), m.
pub const FRIEND_NEAR_M: Param = Param::new(50.0, "m", Grade::D, "docs/04 §2.2: neighbours watched more closely");
/// Within this range a comrade is heard whatever the sight line (movement, kit, breathing,
/// calls, a cry when hit): his presence and a fall are known, not his cues, m. Beyond it he
/// must be seen. Grade D estimate: FM 21-75 (1944) and Dawkins (1916) put a man moving at
/// night audible at roughly 20-40 m in quiet; battle noise shortens it. docs/23 §1.
pub const FRIEND_HEAR_M: Param = Param::new(20.0, "m", Grade::D, "comrade moving heard at ~20 m in battle noise (estimate after FM 21-75, Dawkins 1916)");
pub const CUE_POSTURE_M: Param = Param::new(400.0, "m", Grade::D, "docs/04 §2.1: up/kneeling/down, attended");
pub const CUE_POSTURE_PERIPH_M: Param = Param::new(150.0, "m", Grade::D, "docs/04 §2.1");
pub const CUE_RUSH_M: Param = Param::new(400.0, "m", Grade::D, "docs/04 §2.1: rushing man, attended");
pub const CUE_RUSH_PERIPH_M: Param = Param::new(200.0, "m", Grade::D, "docs/04 §2.1");
pub const CUE_WALK_M: Param = Param::new(300.0, "m", Grade::D, "between rush and crawl; estimate");
pub const CUE_WALK_PERIPH_M: Param = Param::new(120.0, "m", Grade::D, "estimate");
pub const CUE_CRAWL_M: Param = Param::new(150.0, "m", Grade::D, "docs/04 §2.1");
pub const CUE_CRAWL_PERIPH_M: Param = Param::new(50.0, "m", Grade::D, "estimate");
/// Facing and aim bearing (L3).
pub const CUE_FACING_M: Param = Param::new(100.0, "m", Grade::D, "docs/04 §2.1");
pub const CUE_FACING_PERIPH_M: Param = Param::new(30.0, "m", Grade::D, "docs/04 §2.1");
/// Firing (L2): an MG, small arms.
pub const CUE_FIRE_MG_M: Param = Param::new(350.0, "m", Grade::D, "docs/04 §2.1");
pub const CUE_FIRE_SMALL_M: Param = Param::new(200.0, "m", Grade::D, "docs/04 §2.1");
pub const CUE_FIRE_PERIPH_M: Param = Param::new(150.0, "m", Grade::D, "docs/04 §2.1");
/// Tracer line seen, m.
pub const CUE_TRACER_M: Param = Param::new(1000.0, "m", Grade::D, "docs/04 §2.1: tracer 1000+ m");
pub const CUE_TRACER_PERIPH_M: Param = Param::new(500.0, "m", Grade::D, "docs/04 §2.1");
/// Strikes (dust spouts) seen around a man, m.
pub const CUE_STRIKES_M: Param = Param::new(300.0, "m", Grade::D, "docs/04 §2.1: on dry ground");
pub const CUE_STRIKES_PERIPH_M: Param = Param::new(120.0, "m", Grade::D, "estimate");
/// Throwing (L2).
pub const CUE_THROW_M: Param = Param::new(60.0, "m", Grade::D, "docs/04 §2.1");
pub const CUE_THROW_PERIPH_M: Param = Param::new(25.0, "m", Grade::D, "docs/04 §2.1");
/// Weapon state, reloading (L3); not peripherally.
pub const CUE_WEAPON_STATE_M: Param = Param::new(80.0, "m", Grade::D, "docs/04 §2.1");
/// Casualty handling (treating, carrying), and unarmed (L2).
pub const CUE_CASUALTY_M: Param = Param::new(100.0, "m", Grade::D, "docs/04 §2.1: still vs moving 100 m");
pub const CUE_CASUALTY_PERIPH_M: Param = Param::new(40.0, "m", Grade::D, "estimate");
/// Nerve display (L2): cowering, fleeing.
pub const CUE_DISPLAY_M: Param = Param::new(150.0, "m", Grade::D, "docs/04 §2.1");
pub const CUE_DISPLAY_PERIPH_M: Param = Param::new(50.0, "m", Grade::D, "docs/04 §2.1");
/// Minimum dwell (continuous observation) for L2 and L3 cues, attended, s; peripheral x2.
pub const DWELL_L2_S: Param = Param::new(0.5, "s", Grade::D, "docs/04 §2.1");
pub const DWELL_L3_S: Param = Param::new(1.0, "s", Grade::D, "docs/04 §2.1");
/// Light factor on cue ranges. The world has no illumination model yet: daylight (1.0).
pub const LIGHT_DAY: Param = Param::new(1.0, "1", Grade::D, "daylight reference");
/// Light levels (rb-core `Light`), as fractions of daylight's reach of the eye: a man is found
/// as by day at range r / L, and not at all beyond MAX_VISUAL_RANGE x L (rb-senses
/// `lit_ranges`). Reference values for scenarios, grade D, set so that this last range is the
/// distance at which a standing man is still seen: ~50 m on a dark night and ~150 m in full
/// moonlight (estimates; Dawkins, Night Operations for Infantry, 1916: fire is opened "within
/// 30 yards, or on dark nights even less", and scouts are spaced 50-100 yd "according to the
/// light"; the US Task MOONLIGHT study of the 1950s gives relative values only).
pub const LIGHT_DARK_NIGHT: Param = Param::new(0.04, "1", Grade::D, "dark night (starlight): a standing man seen out to ~50 m; see doc comment");
pub const LIGHT_MOON: Param = Param::new(0.125, "1", Grade::D, "full moonlight: a standing man seen out to ~150 m; see doc comment");
/// A man firing is shown by his muzzle flash at least as well as by day (grade D).
pub const LIGHT_FLASH: Param = Param::new(1.0, "1", Grade::D, "muzzle flash at night shows the firer, estimate");
/// Sun glare (only in a scenario with a `sun`, docs/11; rb-senses `sun_factor`). An observer
/// looking toward a low sun has the target's contrast veiled by light scattered in the eye
/// (disability glare: the veiling luminance of the Stiles-Holladay formula, L_v ~ 10 E / θ²,
/// θ in degrees, falls with the square of the angle between the glare source and the line of
/// sight; CIE 146:2002) and by the haze lit up around the sun. Detection of a man (and of a
/// vehicle, rb-sim `platform_senses`) is multiplied by 1 - g c f, where c = exp(-(1 - cos θ) /
/// (1 - cos θ0)) (~exp(-(θ/θ0)²): 0.78 at 5°, 0.37 at θ0, 0.02 at 2 θ0), θ the angle between
/// the (level) line of sight and the sun itself, so a sun high in the sky never glares on a
/// target on the ground, and f fades from 1 with the sun up to 0 with its disc set (elevation
/// -1° to +1°). Doctrine makes the same point qualitatively: attack "out of the sun" (air and
/// tank tactics alike), FM 17-12 (1943) on choosing firing positions with the sun behind the
/// gunner, FM 21-75 (1944, 1967) on observing: the sun in the observer's eyes hides the
/// enemy, and the sun behind him lights the enemy and the ground in front. Grade D for the
/// figures: no field trial of detection against a low sun was found.
pub static SUN_GLARE_EYE: Tunable = Tunable::new("SUN_GLARE_EYE", 0.7, "1", Grade::D, "share of detection lost looking straight at a low sun, naked eye or head out (disability glare, CIE 146; FM 21-75), estimate");
/// The same through a vehicle's sights and periscopes buttoned up: the narrow field, the
/// sunshade or brow pad and the glass's own coatings keep out part of the stray light, though a
/// sun in the field still floods the optic (FM 17-12: firing into the sun). Grade D.
pub static SUN_GLARE_BUTTONED: Tunable = Tunable::new("SUN_GLARE_BUTTONED", 0.5, "1", Grade::D, "as SUN_GLARE_EYE through sights and periscopes (sunshades, narrow field), estimate");
/// Angular width θ0 of the glare (see SUN_GLARE_EYE), degrees: the veiling luminance at 10° is
/// a quarter of that at 5° (Stiles-Holladay); beyond ~20° the target is seen as without sun.
pub static SUN_GLARE_DEG: Tunable = Tunable::new("SUN_GLARE_DEG", 10.0, "deg", Grade::D, "width of the glare cone (Stiles-Holladay 1/θ² fall-off; CIE 146:2002), estimate");
/// A target lit from the front by a low sun behind the observer is a little easier to find:
/// lit faces, kit and glints, shadows thrown behind him rather than toward the observer, his
/// contrast with the ground in front raised (FM 21-75: the sun behind the observer). The
/// detection is multiplied by 1 + h f (max(0, -cos θ))², θ the angle between the line of sight
/// and the sun: 1 + h with the sun on the horizon straight behind, nothing with it overhead. A
/// target with the sun behind him is a silhouette against it: the glare term covers that side;
/// no gain. Grade D.
pub static SUN_FRONT_LIT: Tunable = Tunable::new("SUN_FRONT_LIT", 0.15, "1", Grade::D, "gain with a low sun behind the observer lighting the target (FM 21-75), estimate");
/// Error of a fire bearing read from a man's aim (L3) and from a tracer line, rad (1 sd).
pub const FIRE_BEARING_SD_AIM: Param = Param::new(0.15, "rad", Grade::D, "~9 deg: reading where a rifle points at <100 m; estimate");
pub const FIRE_BEARING_SD_TRACER: Param = Param::new(0.05, "rad", Grade::D, "a tracer line is plain; estimate");
/// Two small-arms shots within this interval read as rapid fire, s.
pub const RAPID_INTERVAL_S: Param = Param::new(3.0, "s", Grade::D, "aimed fire ~1 shot per 5-10 s, rapid ~1-2 s; estimate");
/// Motion direction: |cos| of the angle to the reference above which motion is toward/away.
pub const MOTION_DIR_COS: Param = Param::new(0.5, "1", Grade::D, "within 60 degrees of the line");
/// Peripheral awareness of comrades (docs/05 §6.1, performance lever with a realism case): a
/// man re-reads a comrade's cues, sight line and smoke every FRIEND_REFRESH_S; a neighbour
/// within FRIEND_NEAR_M, or a man in his watched sector, every FRIEND_REFRESH_NEAR_S. Between
/// readings the comrade's position is current (known by sight and sound) and his cues are the
/// last read. Men check on comrades with glances every second or two while their attention is
/// on their own sector; a posture or a burst lasts longer than that.
pub const FRIEND_REFRESH_S: Param = Param::new(2.0, "s", Grade::T, "glance at comrades outside the sector every ~2 s");
pub const FRIEND_REFRESH_NEAR_S: Param = Param::new(1.0, "s", Grade::T, "neighbours and men in the watched sector every ~1 s");
/// Smoke transmittance of a seen (observer, target) pair is reused this long while both ends
/// stay within their 2-m cells. Clouds change at the puff release interval (3 s,
/// rb-effects SMOKE_PUFF_INTERVAL) and drift ~wind x 1.5 s (~5 m at 3 m/s), below a puff's
/// 1-sd size (>= 8 m); a new canister landing resets every pair.
pub const SMOKE_PAIR_REFRESH_S: Param = Param::new(1.5, "s", Grade::T, "half the puff release interval");

// ---------------------------------------------------------------- situation estimate (docs/04 §3)
//
// Evidence weights are log-odds added per observation event (a struck friend, a throw, a blast)
// or, for a state seen continuously (firing, rushing, cowering), per CUE_UNIT_S of observation.
// All grade T: fitted against the validation bands, docs/04 §7 (start values from §3.2).

/// One "observation" of a continuing state, s (a burst, a rush: the signature window).
pub const CUE_UNIT_S: Param = Param::new(2.0, "s", Grade::T, "one burst / one rush seen ~ 2 s of watching");
/// Prior log-odds of each evidence (p ~ 0.12), and of the phase belief.
pub const EV_PRIOR: Param = Param::new(-2.0, "log-odds", Grade::T, "nothing seen: unlikely");
/// Evidence saturation for severity terms: this many log-odds above the prior counts in full.
pub const EV_SAT: Param = Param::new(3.0, "log-odds", Grade::T, "p from 0.12 to 0.73");
/// Decay time constants, s.
pub const TAU_THREAT_S: Param = Param::new(30.0, "s", Grade::T, "a sector quiet for a minute is half forgotten");
pub const TAU_ASSAULT_S: Param = Param::new(30.0, "s", Grade::T, "estimate");
pub const TAU_FLANK_S: Param = Param::new(60.0, "s", Grade::T, "fire from a flank is remembered");
pub const TAU_DOWN_S: Param = Param::new(120.0, "s", Grade::T, "the shock of a man falling fades over minutes; sets the stress impulse with SEV_W_DOWN");
pub const TAU_PINNED_S: Param = Param::new(20.0, "s", Grade::T, "estimate");
pub const TAU_FALLBACK_S: Param = Param::new(30.0, "s", Grade::T, "estimate");
pub const TAU_ENGAGING_S: Param = Param::new(20.0, "s", Grade::T, "estimate");
pub const TAU_PHASE_S: Param = Param::new(60.0, "s", Grade::T, "an advance once seen started stays believed");
pub const TAU_MOMENTUM_S: Param = Param::new(120.0, "s", Grade::T, "estimate");
/// Threat weights (saturating: intensity = 1 - (1 - intensity) e^-w).
pub const W_THREAT_HEARD: Param = Param::new(0.15, "1", Grade::T, "hostile report heard, per shooter per step");
pub const W_THREAT_NEAR_MISS: Param = Param::new(0.4, "1", Grade::T, "crack with a bearing");
pub const W_THREAT_SEEN_FIRING: Param = Param::new(0.5, "1", Grade::T, "enemy seen firing, per CUE_UNIT_S");
pub const W_THREAT_SEEN: Param = Param::new(0.05, "1", Grade::T, "enemy seen, per CUE_UNIT_S");
pub const W_FRIEND_FIRE: Param = Param::new(0.3, "1", Grade::T, "docs/04 §3.2: friend fires at bearing b, per burst");
pub const W_FRIEND_STRUCK: Param = Param::new(1.0, "1", Grade::T, "docs/04 §3.2: friend seen struck");
pub const W_FRIEND_PRONE: Param = Param::new(0.2, "1", Grade::T, "docs/04 §3.2: friend goes prone facing b");
pub const W_TRACER: Param = Param::new(0.4, "1", Grade::T, "tracer line seen");
/// Range assumed for a friend's target when only the bearing of his fire is seen, m.
pub const FRIEND_TARGET_RANGE_M: Param = Param::new(250.0, "m", Grade::D, "typical small-arms engagement range");
/// Friend struck: seen going down within this many s of incoming fire noticed.
pub const STRUCK_WINDOW_S: Param = Param::new(3.0, "s", Grade::D, "falls just after the crack");
/// Friend-down weight falls off beyond FRIEND_DOWN_R_M as (R/d).
pub const W_FRIEND_DOWN: Param = Param::new(1.0, "log-odds", Grade::T, "docs/04 §3.2");
pub const W_PINNED: Param = Param::new(0.3, "log-odds", Grade::T, "friend seen cowering or flat and idle under fire, per CUE_UNIT_S");
pub const W_ACTIVE: Param = Param::new(0.1, "log-odds", Grade::T, "friend seen firing or moving: against pinned, per CUE_UNIT_S");
pub const W_ENGAGING: Param = Param::new(0.3, "log-odds", Grade::T, "docs/04 §3.2 (per burst seen)");
pub const W_ADVANCE: Param = Param::new(0.3, "log-odds", Grade::T, "docs/04 §3.2: friend rushing toward the enemy, per CUE_UNIT_S");
pub const W_MOMENTUM_ADVANCE: Param = Param::new(0.1, "log-odds", Grade::T, "friends going forward");
/// Ambiguity rule (docs/04 §3.2): weight on a friend moving rearward, per CUE_UNIT_S, times
/// multipliers for flight cues and benign cues, times the observer's interpretation weight.
pub const W_REARWARD: Param = Param::new(0.08, "log-odds", Grade::T, "a friend going back, nothing else known");
pub const AMB_RUSH_K: Param = Param::new(2.0, "1", Grade::T, "running back");
pub const AMB_UNARMED_K: Param = Param::new(2.0, "1", Grade::T, "weapon dropped");
pub const AMB_FLEEING_K: Param = Param::new(3.0, "1", Grade::T, "seen fleeing (close)");
pub const AMB_GROUP_K: Param = Param::new(0.6, "1", Grade::T, "each other man going back with him: x(1 + K (n-1))");
pub const AMB_NO_LEADER_K: Param = Param::new(1.5, "1", Grade::T, "several going back and the leader is not among them");
pub const AMB_BENIGN_CARRY: Param = Param::new(0.1, "1", Grade::T, "carrying a casualty");
pub const AMB_BENIGN_ALONE_WALK: Param = Param::new(0.2, "1", Grade::T, "alone, walking, armed: a runner");
pub const AMB_BENIGN_TO_LEADER: Param = Param::new(0.3, "1", Grade::T, "alone, going to the leader");
pub const AMB_LED: Param = Param::new(0.3, "1", Grade::T, "a unit leader is going back with them: led, orderly");
pub const AMB_ORDERED: Param = Param::new(0.1, "1", Grade::T, "a withdrawal is known to be ordered");
/// Several going back together, upright, weapons low or none: extra weight once (docs/04 §3.2: 0.8).
pub const W_ROUT: Param = Param::new(0.4, "log-odds", Grade::T, "docs/04 §3.2: the rout-contagion trigger, per CUE_UNIT_S");
/// Interpretation weight of flight cues: green (training and cohesion 0), veteran (both 1).
pub const FLIGHT_W_GREEN: Param = Param::new(1.5, "1", Grade::T, "docs/04 §6.4");
pub const FLIGHT_W_VETERAN: Param = Param::new(0.7, "1", Grade::T, "docs/04 §6.4");
pub const W_ASSAULT: Param = Param::new(0.6, "log-odds", Grade::T, "docs/04 §3.2: enemy rushing / grenade within 30 m");
pub const ASSAULT_BLAST_M: Param = Param::new(30.0, "m", Grade::D, "docs/04 §3.2");
/// Hostile seen within this range: assault evidence per CUE_UNIT_S at W_ASSAULT / 2.
pub const ASSAULT_CLOSE_M: Param = Param::new(50.0, "m", Grade::D, "docs/04 §3.2");
pub const W_FLANK: Param = Param::new(0.5, "log-odds", Grade::T, "docs/04 §3.2: fire > 60 deg off the expected sector");
/// Heard fire with a bearing error (1 sd) above this is too vague to call a flank, rad.
pub const FLANK_MAX_ERR_RAD: Param = Param::new(0.5, "rad", Grade::D, "~30 deg");
pub const FLANK_RAD: Param = Param::new(1.05, "rad", Grade::D, "60 degrees");
pub const W_ENEMY_BACK: Param = Param::new(0.5, "log-odds", Grade::T, "docs/04 §3.2: enemy seen running back");
pub const W_ENEMY_DOWN: Param = Param::new(0.3, "log-odds", Grade::T, "enemy seen falling: momentum");
pub const W_MG_SILENT: Param = Param::new(0.2, "log-odds", Grade::T, "docs/04 §3.2, per CUE_UNIT_S of silence");
pub const MG_SILENT_S: Param = Param::new(20.0, "s", Grade::D, "docs/04 §3.2");
/// Leader not seen or heard for this long under fire (FIRE) or otherwise, s.
pub const LEADER_CONTACT_FIRE_S: Param = Param::new(60.0, "s", Grade::D, "docs/04 §3.2");
pub const LEADER_CONTACT_S: Param = Param::new(300.0, "s", Grade::D, "estimate");
/// A leader believed down this long is replaced by the next in succession in the estimate, s.
pub const LEADER_DOWN_HOLD_S: Param = Param::new(90.0, "s", Grade::T, "succession settles over a minute or two");
/// Severity weights (docs/04 §3.2), sum clipped to 0..1.
pub const SEV_W_THREAT: Param = Param::new(0.25, "1", Grade::T, "max sector intensity");
pub const SEV_W_DOWN: Param = Param::new(0.5, "1", Grade::T, "recent friend down; with TAU_DOWN_S and STRESS_SEVERITY_RATE gives ~ the former STRESS_FRIEND_DOWN impulse (0.08) per friend seen down at <30 m");
pub const SEV_W_LOSSES: Param = Param::new(0.15, "1", Grade::T, "fraction of own unit believed down");
pub const SEV_W_PINNED: Param = Param::new(0.05, "1", Grade::T, "estimate");
pub const SEV_W_FALLBACK: Param = Param::new(0.15, "1", Grade::T, "friends seen fleeing: the strongest social cue");
pub const SEV_W_LEADER: Param = Param::new(0.2, "1", Grade::T, "leader down (x1), pinned or not seen (x0.3)");
pub const SEV_W_ASSAULT: Param = Param::new(0.4, "1", Grade::T, "estimate");
pub const SEV_W_FLANK: Param = Param::new(0.15, "1", Grade::T, "estimate");
pub const SEV_W_ISOLATED: Param = Param::new(0.15, "1", Grade::T, "estimate");
pub const SEV_W_WOUND: Param = Param::new(0.2, "1", Grade::T, "estimate");
/// Stress rate per unit of appraisal severity, 1/s (replaces the former friend-down impulse).
/// Shock of the close assault: a man who believes the enemy is assaulting him (the situation
/// estimate's enemy_assaulting evidence: men rushing at him, grenades thrown at him) with an enemy
/// seen within CLOSE_ASSAULT_M gains stress at STRESS_ASSAULTED_RATE times that evidence (0..1),
/// and his parapet does not lessen it, nor his suppression and appraisal (PROTECTED_STRESS_K):
/// a trench gives no shelter from an enemy at grenade range who grenades it and fires along it
/// from the end he has entered. Historically defenders seldom fought it out once the assault
/// reached them: they withdrew or surrendered (Rowland, *The Stress of Battle*, 2006, on the
/// close assault, seen via secondary summaries; docs/03 row 21: in history attacks usually
/// succeeded where exercises said the defence should hold; docs/03 V2: the Brécourt gun crews
/// ran or surrendered when the trench was entered). Grade T: no rate is published; with full
/// evidence a man of average resilience goes from calm to Shaken in about 40 s.
pub static STRESS_ASSAULTED_RATE: Tunable = Tunable::new("STRESS_ASSAULTED_RATE", 0.015, "1/s", Grade::T, "close-assault shock; calibrated to the qualitative target in the doc comment");
/// An enemy at grenade range, whatever he is doing (docs/23 §2): stress per second
/// STRESS_ENEMY_CLOSE_RATE x (1 - d / CLOSE_ASSAULT_M)² for the nearest enemy seen or placed by
/// his fire (within CLOSE_HEARD_ERR_M) in the last 10 s, not lessened by a parapet. An enemy
/// lying 5 m from a trench bay or a foxhole frightens its men whether or not he is rushing:
/// at that range the next grenade or burst decides (Rowland 2006 via docs/03 row 21: defenders
/// reached by the assault withdrew or surrendered; Stouffer 1949: fear rose with felt
/// helplessness). Felt by men holding a position (a Defend order): the attacker lying at the
/// lip has the initiative and the momentum of his own assault (tried on both sides: Brécourt's
/// team broke more often, 50 % -> 75 % of 16 paired seeds). Grade T: an
/// enemy at 5 m alone takes a calm man of average resilience to Shaken in ~3 min, an enemy at
/// 15 m in ~10 min (with the assault evidence of STRESS_ASSAULTED_RATE, much sooner).
pub static STRESS_ENEMY_CLOSE_RATE: Tunable = Tunable::new("STRESS_ENEMY_CLOSE_RATE", 0.005, "1/s", Grade::T, "close-combat fear; Brécourt German nerve (docs/23 §2)");
/// The fear of an enemy close as one rule for both sides (docs/29 §9.1; switch, 0 = off: the
/// rule above, felt under a Defend order only). On: every man weighs E, the enemies he believes
/// within CLOSE_ASSAULT_M (not down, not seen fleeing, not mounted), each (1 - d/R)², against F,
/// the friends up and not fleeing he has seen there in the last 10 s, each (1 - d/R)²:
/// T = min(E / (1 + F), CONTACT_T_MAX); stress per second STRESS_ENEMY_CLOSE_RATE x T, and the
/// assault evidence's STRESS_ASSAULTED_RATE term x min(1, T). For a man alone against one enemy
/// T is the rule above exactly.
pub static CONTACT_FEAR: Tunable = Tunable::new("CONTACT_FEAR", 0.0, "1", Grade::T, "switch (docs/29 §9.1); off in the compiled-in calibration");
pub static CONTACT_T_MAX: Tunable = Tunable::new("CONTACT_T_MAX", 3.0, "1", Grade::D, "a man alone with three enemies at his throat is as afraid as he gets from numbers; estimate");
/// An enemy heard firing counts as placed (STRESS_ENEMY_CLOSE_RATE) within this error, m.
pub const CLOSE_HEARD_ERR_M: Param = Param::new(8.0, "m", Grade::D, "a burst a few metres round a traverse is placed by ear to a few metres");
pub const CLOSE_ASSAULT_M: Param = Param::new(30.0, "m", Grade::D, "grenade range and the final rush (assault position ~30-40 m, docs/04 6.3)");
pub static STRESS_SEVERITY_RATE: Tunable = Tunable::new("STRESS_SEVERITY_RATE", 0.004, "1/s", Grade::T, "calibrated: SEV_W_DOWN x (1/EV_SAT) x TAU_DOWN_S x rate ~ 0.08 per friend down near");
/// Momentum speeds stress recovery: extra fall rate per unit of positive momentum, 1/s.
pub static STRESS_MOMENTUM_RATE: Tunable = Tunable::new("STRESS_MOMENTUM_RATE", 0.001, "1/s", Grade::T, "docs/04 §3.3: winning men recover faster; estimate");

// ------------------------------------------------------------------ thrown objects (thrown.rs)
// A hand grenade coming down near a man: seen in the air, seen lying, heard landing. No trial
// measures the detection of an incoming grenade; the figures are estimates bounded by what is
// known of the object and of vision. A Mk II or an M24 head is 6-7 cm across (the M24 with a
// 36 cm handle), dark, tumbling on a 1-2 s lob: at 10 m it subtends ~6 mrad, many times the
// ~0.3 mrad acuity limit, and moving objects in the visual field draw the eye at once (motion
// detection, MOTION_WALK); what limits it is where the man is looking and what he is doing.
// Memoirs of both wars describe men who saw the grenade come over and dived, and men killed
// by one they never saw (grade D for all of this block).
/// Only objects coming down within this distance are taken in (beyond the 15 m fragment
/// radius a grenade is no business of his).
pub const INCOMING_RANGE_M: Param = Param::new(20.0, "m", Grade::D, "fragment danger radius 15 m (rb-effects FRAG_RADIUS) with a margin");
/// Chance of seeing a grenade in the air, close, in the watched sector, fully attentive.
pub const INCOMING_SEE_AIR: Param = Param::new(0.5, "1", Grade::D, "a dark ~7 cm object on a 1-2 s lob, moving across the field of view; estimate");
/// e-folding distance of that chance (eye to the object).
pub const INCOMING_SEE_AIR_M: Param = Param::new(25.0, "m", Grade::D, "estimate: ~4 mrad at 15 m, still plain if looked at");
/// Factor on it when he has the thrower in view (he sees the throw and follows the object).
pub const INCOMING_SAW_THROW_K: Param = Param::new(1.8, "1", Grade::D, "the throwing motion draws the eye (docs/04 §2.1 activity cue); estimate");
/// Chance of seeing a grenade lying on the ground close to him, in his sector, attentive.
pub const INCOMING_SEE_GROUND: Param = Param::new(0.6, "1", Grade::D, "a still dark object on the ground, close; estimate");
/// e-folding distance of that chance.
pub const INCOMING_SEE_GROUND_M: Param = Param::new(8.0, "m", Grade::D, "a still object a few cm across is lost in grass and clutter beyond ~10 m; estimate");
/// Cap on any one sighting chance.
pub const INCOMING_SEE_MAX: Param = Param::new(0.9, "1", Grade::D, "estimate");
/// Landing sound on soft ground (grass, ploughed or soft earth) below its level on hard
/// ground (`ThrowableType::land_db`: a trench floor, duckboards, a road).
pub const LAND_SOFT_DB: Param = Param::new(15.0, "dB", Grade::D, "a thud on turf against a clatter on packed earth or boards; estimate");
/// Least margin of the landing sound over its masker (ambient noise and reports arriving within
/// ~50 ms, as for a shot) to be heard.
pub const LAND_SNR_DB: Param = Param::new(0.0, "dB", Grade::D, "a transient is detected near 0 dB against its masker; estimate");
/// Chance that an audible landing is taken for what it is.
pub const INCOMING_HEAR_P: Param = Param::new(0.7, "1", Grade::D, "a thud close by in a fight is a grenade until shown otherwise; estimate");
/// Error of the place he makes out (1 sd per axis): base and fraction of his distance to it,
/// seen in the air, seen lying, heard.
pub const INCOMING_ERR_AIR_BASE_M: Param = Param::new(1.0, "m", Grade::D, "where a lob comes down is judged from its arc; estimate");
pub const INCOMING_ERR_AIR_FRAC: Param = Param::new(0.15, "1", Grade::D, "estimate");
pub const INCOMING_ERR_GROUND_BASE_M: Param = Param::new(0.3, "m", Grade::D, "seen lying: placed well; estimate");
pub const INCOMING_ERR_GROUND_FRAC: Param = Param::new(0.03, "1", Grade::D, "estimate");
pub const INCOMING_ERR_HEARD_BASE_M: Param = Param::new(1.0, "m", Grade::D, "localisation by ear close in; estimate (BEARING_SD_* ~15-25 deg)");
pub const INCOMING_ERR_HEARD_FRAC: Param = Param::new(0.3, "1", Grade::D, "~bearing error 15-25 deg times range; estimate");
/// Belief: sightings within this distance are one object; a mark not seen or heard again
/// within INCOMING_KEEP_S is dropped (gone off unnoticed, or a dud).
pub const INCOMING_MERGE_M: Param = Param::new(3.0, "m", Grade::D, "a few times the placement error; estimate");
/// A burst within this distance of a mark is taken for that grenade going off (the place he
/// made out may be a few metres off).
pub const INCOMING_CLEAR_M: Param = Param::new(5.0, "m", Grade::D, "about twice the larger placement errors; estimate");
pub const INCOMING_KEEP_S: Param = Param::new(6.0, "s", Grade::D, "longer than any hand-grenade fuse (4-5 s)");

// Close order (docs/07 §8.2 items 8-9): men of a formed body (`Unit::close_order`) stand and
// fall together. Not applied to men of other units.
/// Formation comfort: a man in the ranks, shoulder to shoulder with his file closers behind,
/// does not go to ground under fire: the suppression at which he is pinned is this many times
/// the open-order threshold (drill makes the halt the only response to fire short of breaking).
pub static CO_PIN_K: Tunable = Tunable::new("CO_PIN_K", 3.0, "1", Grade::T, "docs/07 §4: close-order bodies took fire standing; tuned so a column falters (pinned: half pace) under volleys at 30-80 m rather than at the first volley");
/// Shock of the men falling around him: stress added for each friend he sees fall within
/// CO_SHOCK_R_M (a volley drops many at once). Reynier's column broke at 15 paces after three
/// volleys (docs/07 §7 N1).
pub static CO_DOWN_SHOCK: Tunable = Tunable::new("CO_DOWN_SHOCK", 0.03, "1/friend", Grade::T, "tuned to the Maida bands (break at 10-35 m after 2-4 volleys, docs/07 §7 N1)");
pub const CO_SHOCK_R_M: Param = Param::new(10.0, "m", Grade::D, "the files and ranks around him in a formed body, estimate");
/// Contagion of flight in a formed body: stress per second times the share of the friends he
/// sees within CO_SHOCK_R_M who are fleeing. When the files around a man turn, he goes with
/// them: a body breaks as a whole (docs/07 §8.2 item 9; Reynier: the column broke at 15 paces).
// Horsemen coming at a man on foot (docs/22 §5). Threat: the enemy horsemen he has seen in the
// last CAV_SEEN_S within CAV_FEAR_M, each weighted (1 - d/CAV_FEAR_M)^2, over CAV_FEAR_N (a
// squadron's front rank close by), at most 1. Stress per second CAV_FEAR_RATE times the threat
// times his exposure: 1 in a line or column, CAV_SQUARE_K in a square (`Nerve::in_square`: his
// rear is the other faces'), CAV_LOOSE_K out of the ranks (loose order, skirmishers: nothing
// between him and the sabre). Not felt by a man himself on a horse.
pub const CAV_FEAR_M: Param = Param::new(300.0, "m", Grade::D, "a charge launched at the trot from ~250 yd (1799 Regulations, docs/22 §2): fear from when it is coming");
pub const CAV_SEEN_S: Param = Param::new(10.0, "s", Grade::D, "as the close-assault evidence (CLOSE_ASSAULT_M)");
pub const CAV_FEAR_N: Param = Param::new(12.0, "horsemen", Grade::D, "estimate: a troop's front in view close by is the full threat");
pub static CAV_FEAR_RATE: Tunable = Tunable::new("CAV_FEAR_RATE", 0.02, "1/s", Grade::T, "tuned: a steady line facing a squadron at the gallop is shaken (0.6) after ~30 s, as the 44th at Quatre Bras was not broken (Siborne) but the 69th taken in flank was");
pub static CAV_SQUARE_K: Tunable = Tunable::new("CAV_SQUARE_K", 0.15, "1", Grade::T, "estimate: men in square 'felt safe' (Gronow, Mercer); squares broke only after fire or a falling horse (Garcia Hernandez)");
pub static CAV_LOOSE_K: Tunable = Tunable::new("CAV_LOOSE_K", 1.5, "1", Grade::T, "estimate: skirmishers caught by horse ran for the nearest formed body (Nosworthy, Battle Tactics of Napoleon, ch. 9)");
pub static CO_FLIGHT_RATE: Tunable = Tunable::new("CO_FLIGHT_RATE", 0.15, "1/s", Grade::T, "tuned: half the men around fleeing breaks a steady man in ~10 s");

// Body space and the fight at the front (docs/29 §9.2-9.3; read by the rb-sim kernel, kept here
// with the other per-pack parameters so a pack can switch them by name).
/// Body space (switch, 0 = off: men pass through each other). On: a man on foot standing or
/// walking occupies ground, an ellipse BODY_W_M across the shoulders and BODY_D_M chest to back
/// (his kit included); no step takes him into an enemy's; he passes a friend only at
/// SQUEEZE_M_S and only one who is not himself pressed (held by an enemy or by a pressed friend
/// in front: the ranks of a body in contact cannot pass through each other). Men down, prone or
/// on a horse take no part (horse against foot is the cavalry rule, docs/22).
pub static BODY_SPACE: Tunable = Tunable::new("BODY_SPACE", 0.0, "1", Grade::T, "switch (docs/29 §9.2); off in the compiled-in calibration");
pub static BODY_W_M: Tunable = Tunable::new("BODY_W_M", 0.5, "m", Grade::C, "shoulder breadth of men ~0.40-0.46 m (anthropometric surveys of soldiers, e.g. the US Army ANSUR bideltoid breadth, memory) with clothing and arms; drill books close files to 0.53-0.61 m 'elbows touching' (Dundas 1798 22 in, Hardee 1855 ~24 in)");
pub static BODY_D_M: Tunable = Tunable::new("BODY_D_M", 0.33, "m", Grade::C, "chest to back with pack: the Reglement of 1791 puts one pied (0.325 m) between the breast of one rank and the back of the next at 0.65 m from rank to rank; Hardee 13 in breast to knapsack at 0.66 m (memory)");
pub static SQUEEZE_M_S: Tunable = Tunable::new("SQUEEZE_M_S", 0.4, "m/s", Grade::D, "a man edging between the men of a rank, who turn to let him by: a short step a second; estimate");
/// The thrust reaches as far as the weapon does (switch, 0 = off: the close-order controller
/// thrusts within a constant 2.0 m and the kernel refuses beyond the weapon's reach). On: the
/// controller thrusts within the weapon's reach (`Strike::reach_m`) at the enemy in front of him,
/// from any rank his weapon reaches from (the second rank of spears over the first's shoulders).
pub static MELEE_REACH: Tunable = Tunable::new("MELEE_REACH", 0.0, "1", Grade::T, "switch (docs/29 §9.3); off in the compiled-in calibration");
/// A wound's effect on a man's fire and on his will (switch, 0 = off: only an arm wound and
/// the torso and blood-loss caps of rb-effects `body` touch his handling, and a man who can run
/// fights on). On (docs/41 §4; rb-sim kernel `wound_will`): a wound that leaves him on his feet
/// cuts his handling by its pain (rb-effects `body::pain_handling`), and he goes back out of
/// the fight with `body::leave_p` (his gait capped at a walk: the walking wounded).
pub static WOUND_WILL: Tunable = Tunable::new("WOUND_WILL", 0.0, "1", Grade::T, "switch (docs/41 §4); off in the compiled-in calibration");

// Bodies in contact, the second part (docs/41 §10-§13, agent N2; read by the rb-sim kernel
// `bodyspace` and `musket` and by rb-senses `close_nerve`). Each switch 0 = off: the rules of
// docs/29 §9 bit for bit.
/// Local yielding and physical occupancy in loose order. Close-order packs
/// keep their own body space, underfoot and crowd pressure model.
pub static FOOT_TRAFFIC: Tunable = Tunable::new("FOOT_TRAFFIC", 0.0, "1", Grade::D, "loose-order stepping and yielding (docs/69)");

/// Fallen men take up ground (switch). On (with BODY_SPACE): a man down, or lying (prone, a man
/// knocked over in the press), lies on a disc of UNDERFOOT_R_M; a man on foot whose step ends
/// on n of them goes at UNDERFOOT_PACE_K^n of his pace (stepping over, onto a heap) and falls
/// with UNDERFOOT_TRIP_RATE x n per second of such going (knocked over: lying, he must get up).
pub static BODY_UNDERFOOT: Tunable = Tunable::new("BODY_UNDERFOOT", 0.0, "1", Grade::T, "switch (docs/41 §10); off in the compiled-in calibration");
pub static UNDERFOOT_R_M: Tunable = Tunable::new("UNDERFOOT_R_M", 0.5, "m", Grade::C, "a man lying takes ~1.7 x 0.45 m (stature and shoulder breadth, ANSUR-type surveys, memory): ~0.77 m2, a disc of 0.5 m radius");
pub static UNDERFOOT_PACE_K: Tunable = Tunable::new("UNDERFOOT_PACE_K", 0.5, "1", Grade::D, "stepping over or onto a body ~0.25 m high is a high step on a soft, rolling surface, done at about half pace (obstacle-crossing gait studies slow walking by ~20-40 % for a 0.2-0.3 m bar on firm ground, memory; a body is worse footing); estimate. Two bodies (a heap) 0.25");
pub static UNDERFOOT_TRIP_RATE: Tunable = Tunable::new("UNDERFOOT_TRIP_RATE", 0.05, "1/s", Grade::D, "estimate: a man stepping over a body for about a second stumbles one time in twenty; the chronicles of Agincourt have men falling over the fallen and unable to rise (Gesta ch. 13; Waurin; docs/43 §2.7, disputed in scale)");
/// The press (switch). On (with BODY_SPACE): a man of the ranks whose step is held by a pressed
/// friend in front pushes him: the friend carries 1 + the push the pusher carries (one tick
/// later, split among the men holding him), so the weight of the rear ranks reaches the front
/// only when they actually close up behind it. A man pressed by CROWD_PUSH_N men's weight cannot
/// lift his arms: his blows go in at (1 - push / CROWD_PUSH_N) of their chance; at that weight or
/// more he is knocked off his feet at CROWD_FALL_RATE a second while he is held in front. Only
/// one's own side presses (the man in front of an enemy push has room behind him to yield).
pub static CROWD_PRESS: Tunable = Tunable::new("CROWD_PRESS", 0.0, "1", Grade::T, "switch (docs/41 §11); off in the compiled-in calibration");
pub static CROWD_PUSH_N: Tunable = Tunable::new("CROWD_PUSH_N", 6.0, "men", Grade::C, "Fruin 1993 (The causes and prevention of crowd disasters): forces of 4,500 N, enough to bend steel rails and to kill by compressive asphyxia, from 'only six or seven people pushing'; Still 2000: above ~6 persons/m2 a crowd moves as a fluid and people are pushed off their feet (memory); the low end taken");
pub static CROWD_FALL_RATE: Tunable = Tunable::new("CROWD_FALL_RATE", 0.1, "1/s", Grade::D, "estimate: in a crush men are knocked off their feet within seconds (Still 2000, crowd shockwaves, memory); one man in ten a second while the full weight is on him");
/// A man in contact cannot turn (switch). On: a man of a close-order body who believes an enemy
/// on foot within CO_HOLD_M in front of him and a friend up within CO_HOLD_BEHIND_M behind him
/// does not break: he stays (shaken) where he is, as the enemy at his face and the rank at his
/// back hold him; he goes when the men behind him have gone (du Picq: the rear and the wings go
/// first; the front 'makes an about and gets the bayonet in the back').
pub static CO_CONTACT_HOLD: Tunable = Tunable::new("CO_CONTACT_HOLD", 0.0, "1", Grade::T, "switch (docs/41 §12); off in the compiled-in calibration");
pub static CO_HOLD_M: Tunable = Tunable::new("CO_HOLD_M", 2.5, "m", Grade::D, "an enemy within the reach of his weapon and a step: the spear's 2.2 m (docs/29 §9.3) and a little; estimate");
/// Only the enemies who can come at him (switch). On (with CONTACT_FEAR): the fear of an enemy
/// close (E) and the evidence of being rushed count only the enemies not screened from him by a
/// nearer enemy (within the nearer man's half-width, BODY_W_M / 2, of the line to him): the
/// ranks behind the enemy's front cannot reach him until the men in front of them have gone.
pub static CONTACT_SCREEN: Tunable = Tunable::new("CONTACT_SCREEN", 0.0, "1", Grade::T, "switch (docs/41 §12.1); off in the compiled-in calibration");
pub static CO_HOLD_BEHIND_M: Tunable = Tunable::new("CO_HOLD_BEHIND_M", 1.5, "m", Grade::D, "the next rank behind him: rank to rank 0.65-0.9 m (Reglement 1791, Asclepiodotus 4.1) and the press closer; within a rank and a half");
/// Horse against a closed square (switch). On: a man in a square (`Nerve::in_square`) who sees
/// at least CAV_ORDER_N friends up within CAV_ORDER_R_M (his face closed round him) feels no fear
/// of the horsemen (they cannot reach him through the bayonets: the hits, the friends falling and
/// the flight of others are their own rules); a man whose face has opened feels them as a man in
/// line (exposure 1, not CAV_SQUARE_K).
pub static CAV_SQUARE_ORDER: Tunable = Tunable::new("CAV_SQUARE_ORDER", 0.0, "1", Grade::T, "switch (docs/41 §13); off in the compiled-in calibration");
pub static CAV_ORDER_R_M: Tunable = Tunable::new("CAV_ORDER_R_M", 2.0, "m", Grade::D, "his file neighbours and the ranks before and behind him: files 0.55-0.6 m, ranks 0.65 m (Dundas 1798; Reglement 1791); estimate");
pub static CAV_ORDER_N: Tunable = Tunable::new("CAV_ORDER_N", 4.0, "men", Grade::D, "a man of a four-deep face has 6-10 friends within 2 m: four of them up means his file and his neighbours stand; estimate");
/// A formed body breaks on a threat that can close, not on the dose of missiles alone (switch;
/// docs/41 §14, docs/42 §33). Off: a man in the ranks has the close-order drive ROUT_K_CLOSE
/// whenever his stress passes ROUT_ON (the body breaks as a whole on stress alone). On: that drive
/// is ROUT_K_CLOSE times what he believes can close with him now: an enemy on foot up within
/// CLOSE_ASSAULT_M (seen or placed by his fire in the last 10 s), the evidence of being rushed,
/// horsemen within CAV_FEAR_M, or friends round him (CO_SHOCK_R_M) seen fleeing (the body
/// breaking about him); an enemy on the flank who stands off is a missile threat, not one that
/// closes (ROUT_K_FLANK still counts). Under missiles from men who stand
/// off he grows shaken and stays in his rank ("fewer and fainter of heart", Xenophon Hell.
/// 4.5.16) until a closing threat comes ("seeing the Athenian hoplites also coming against
/// them, took to flight", 4.5.17; "attacked in front and behind, began to give way", Thucydides
/// 4.36). No new number: the distances are those already used for the close assault and horse.
pub static CO_BREAK_CLOSING: Tunable = Tunable::new("CO_BREAK_CLOSING", 0.0, "1", Grade::T, "switch (docs/41 §14); off in the compiled-in calibration");
/// The hold in contact only while he fights (switch, with CO_CONTACT_HOLD). On: a man is held by
/// the enemy at his face and the rank at his back only if he has struck or fired, or a blow or a
/// round has come at him (hit or near miss), within CO_FIGHT_S: a body that gives way as the
/// bayonets come still runs before they meet (du Picq), one locked in a fight cannot turn.
pub static CO_HOLD_FIGHTING: Tunable = Tunable::new("CO_HOLD_FIGHTING", 0.0, "1", Grade::T, "switch (docs/41 §14); off in the compiled-in calibration");
pub static CO_FIGHT_S: Tunable = Tunable::new("CO_FIGHT_S", 4.0, "s", Grade::D, "two thrusts and their recovery (bayonet_interval_s 2 s, docs/06 §2.3): a man between blows is still fighting; estimate");
/// The ranks felt (switch). On: a man in the ranks of a formed body perceives the men of his
/// side's formed bodies within CO_SHOCK_R_M round him (presence, and a fall) whatever the sight
/// line and the din, as the flat friend-hearing (FRIEND_HEAR_M) gave before hearing by physics
/// (HEAR_MOVE): by touch, the gap that opens beside him and the voices of his files ("the shot
/// every moment making great gaps in their squares, which the officers and sergeants were
/// actively employed in filling up", Mercer 1870 I p. 312). CO_DOWN_SHOCK was fitted with every
/// fall within 10 m perceived (docs/57 §2: under HEAR_MOVE a fall is heard within ~3 m in a
/// volley's din).
pub static CO_RANKS_FELT: Tunable = Tunable::new("CO_RANKS_FELT", 0.0, "1", Grade::T, "switch (docs/41 §14.4); off in the compiled-in calibration");
/// A threat that can close is an enemy body able to charge him (switch, a refinement of
/// CO_BREAK_CLOSING, docs/41 §15.2). On, with CO_BREAK_CLOSING: besides an enemy on foot within
/// CLOSE_ASSAULT_M, the close-order drive counts in full an enemy on foot he has seen in the last
/// 10 s within CO_CHARGE_REACH_M who stands in a body (at least CO_FORMED_N others of his side
/// seen within CO_FORMED_R_M of him: shoulder to shoulder, not a chain) and is not seen this step
/// going from him or fleeing. A formed line at 30-100 m with bayonets fixed can close with him
/// (Maida: the 78th's charge from 20-30 yd after its volleys, Oman 1930 p. 54; the 20th Maine's from
/// "less than 100 yards", Chamberlain); peltasts in a chain who give ground cannot (Xenophon Hell.
/// 4.5.15-16: "they caught no one"). Computed only for a man whose stress has passed ROUT_ON.
pub static CO_CLOSE_CHARGE: Tunable = Tunable::new("CO_CLOSE_CHARGE", 0.0, "1", Grade::T, "switch (docs/41 §15.2); off in the compiled-in calibration");
pub static CO_CHARGE_REACH_M: Tunable = Tunable::new("CO_CHARGE_REACH_M", 100.0, "m", Grade::D, "the distance from which formed foot went in at the charge: Kempt's line at Maida after its third volley at 20-30 yd (Oman 1930 p. 54, C), the 20th Maine from 'less than 100 yards' (Chamberlain's report, memory, D), the French column's pas de charge taken at 150 m (napoleonic french.toml charge_pace_m, D); an enemy body this near can be on him within a minute; estimate");
pub static CO_FORMED_R_M: Tunable = Tunable::new("CO_FORMED_R_M", 1.5, "m", Grade::D, "men in a body stand shoulder to shoulder: files 0.6-0.9 m and ranks 0.65-0.9 m (Reglement 1791, Asclepiodotus 4.1, as CO_HOLD_BEHIND_M); a skirmish chain's men stand 2-6 m apart (the drills' interval tables); estimate");
pub static CO_FORMED_N: Tunable = Tunable::new("CO_FORMED_N", 2.0, "men", Grade::D, "a man with a neighbour on either side, or one beside and one behind: a body, not a pair of skirmishers; estimate");

// Pinned as the man's own appraisal (docs/10 §6; `appraisal`): the fine model of the Pinned
// state. The coarse model compares his suppression S with PIN_ON / PIN_OFF; the fine one compares
// S x g, g the product of the factors below, each 1 in the reference situation (in the open, no
// cover within a short rush, fire half aimed at him, no task urging him on, no comrade moving,
// fresh and calm), where the two models are the same. Sources (none gives these numbers; all
// grade D/T): Rowland, *The Stress of Battle* (2006) and Rowland & Speight's DERA field trials
// as summarised there: suppression grows with the closeness and the volume of fire and lasts
// seconds after it; men who could see where the fire came from and had cover within reach went
// on fighting; the US Army (ARI) and DSTL work on suppression and behaviour under fire, known
// here only from secondary summaries: men weigh the danger of moving against the danger of
// staying, and an attack goes on where some men move and leaders are up. None was read for this
// change; the shape is theirs, every number an estimate.
/// Fidelity: 0 the coarse threshold model for everyone; 1 the appraisal for a man near contact
/// (an enemy believed within PIN_FINE_R_M, or rounds near him), the threshold elsewhere.
pub static PIN_FINE: Tunable = Tunable::new("PIN_FINE", 0.0, "1", Grade::T, "fidelity switch (docs/10 §6); off in the compiled-in (1944) calibration");
pub static PIN_FINE_R_M: Tunable = Tunable::new("PIN_FINE_R_M", 400.0, "m", Grade::D, "near contact: within effective rifle and musket range; P9 fidelity policy");
/// A round passing within this distance counts as aimed at him (`Nerve::aimed`).
pub static AIMED_MISS_M: Tunable = Tunable::new("AIMED_MISS_M", 1.0, "m", Grade::D, "aimed rifle fire at a man groups within about a metre of him at combat ranges (docs/02 dispersion); area fire spreads metres; estimate");
/// Aimed fire pins harder than area fire: g x (1 + PIN_AIM_K (a - 0.5)), a the aimed share.
pub static PIN_AIM_K: Tunable = Tunable::new("PIN_AIM_K", 0.6, "1", Grade::D, "aimed fire follows the man who moves, area fire does not; Rowland 2006 (proximity of rounds), estimate: g 0.7-1.3");
/// Cover within a short rush: rising costs T = rise + d / v of exposure instead of the
/// reference bound PIN_T0_S: g x clamp(T / PIN_T0_S, PIN_COVER_GMIN, 1).
pub static PIN_RUSH_M: Tunable = Tunable::new("PIN_RUSH_M", 15.0, "m", Grade::D, "a short rush, 3-5 s (FM 21-100 1941: 'I'm up, he sees me, I'm down'), as the reflex's cover search");
pub static PIN_CRAWL_M: Tunable = Tunable::new("PIN_CRAWL_M", 10.0, "m", Grade::D, "a pinned man crawls to cover this close rather than lying in the open; estimate");
pub static PIN_T0_S: Tunable = Tunable::new("PIN_T0_S", 5.0, "s", Grade::D, "the reference exposure of rising and moving on in the open: one 3-5 s bound");
pub static PIN_RISE_S: Tunable = Tunable::new("PIN_RISE_S", 1.5, "s", Grade::D, "prone to running, trained man (docs/19 rising; DERA trials ~1-2 s), estimate");
pub static PIN_RUSH_MPS: Tunable = Tunable::new("PIN_RUSH_MPS", 3.5, "m/s", Grade::C, "a loaded man's rush (docs/19)");
pub static PIN_COVER_GMIN: Tunable = Tunable::new("PIN_COVER_GMIN", 0.4, "1", Grade::D, "floor of the cover factor; estimate");
/// Task urgency: an Assault or Move order he is carrying out: g / (1 + PIN_TASK_K) (the final
/// assault's commitment is ASSAULT_PIN_ON_K, in both models).
pub static PIN_TASK_K: Tunable = Tunable::new("PIN_TASK_K", 0.3, "1", Grade::D, "a man with somewhere to go under orders gets up sooner; estimate");
/// Comrades moving: g / (1 + PIN_COMRADES_K s), s the share of the friends he sees within
/// ROUT_SEE_R_M who are on the move toward the enemy.
pub static PIN_COMRADES_K: Tunable = Tunable::new("PIN_COMRADES_K", 0.5, "1", Grade::D, "men go when the men beside them go (Marshall 1947, Stouffer 1949; qualitative), estimate");
/// Fatigue (docs/19): rising and rushing cost more: g x (1 + PIN_FATIGUE_K fatigue).
pub static PIN_FATIGUE_K: Tunable = Tunable::new("PIN_FATIGUE_K", 0.5, "1", Grade::D, "a blown man stays down (docs/19); estimate");
/// Fear: g x (1 + PIN_STRESS_K stress).
pub static PIN_STRESS_K: Tunable = Tunable::new("PIN_STRESS_K", 0.5, "1", Grade::D, "a frightened man rates the danger higher (Rachman 1978); estimate");
pub static PIN_G_MIN: Tunable = Tunable::new("PIN_G_MIN", 0.3, "1", Grade::D, "bounds of the factor: the fine model stays within a factor ~3 of the coarse (invariant, docs/10 §6)");
pub static PIN_G_MAX: Tunable = Tunable::new("PIN_G_MAX", 3.0, "1", Grade::D, "as PIN_G_MIN");

// ---------------------------------------------------------------- the senses as physics (docs/37)
//
// Three switches (0 = off: the behaviour before, bit for bit), each a physical rule, not a rule
// of one theatre; on in the 1943-pacific pack (the held-out jungle patrol, docs/32), queued for
// the others (docs/28 rows H1-H6).

/// The sound of a man moving, friend or foe, as one mechanism (docs/37 §1; rb-senses `sound`).
/// On: a man moving is a sound source (level by his speed, posture and what he moves through,
/// summed over the men moving within MOVE_GROUP_M of him), spreading, air and foliage loss,
/// masked at the listener by the ambient level, rain, the battle din between reports and his
/// own movement, against a threshold that depends on whether he is halted and listening. A
/// heard comrade is perceived where the ear puts him (bearing and range errors); a heard enemy
/// becomes a heard-only contact (`Percept::HeardMove`). Replaces the flat FRIEND_HEAR_M for
/// individuals. Off: FRIEND_HEAR_M, and no enemy is heard moving.
pub static HEAR_MOVE: Tunable = Tunable::new("HEAR_MOVE", 1.0, "1", Grade::T, "switch (docs/37 §1, §8): on in the compiled-in calibration since O1 (panel docs/37 §8.9)");
/// A voice or whistle of the other side heard is a heard contact (bearing, rough range; the side
/// told when the words are made out as foreign, comms `Reception::Partial`). Off: dropped unheard.
pub static HEAR_FOE_VOICE: Tunable = Tunable::new("HEAR_FOE_VOICE", 1.0, "1", Grade::T, "switch (docs/37 §2, §8): on in the compiled-in calibration since O1 (panel docs/37 §8.9)");
/// Light under a canopy (docs/37 §3; rb-senses `canopy`): the light on a man is the sky's (or a
/// flare's) times what the vegetation above him lets through, mapped through the eye's response
/// (CANOPY_* and LIGHT_ANCHORS). Off: the sky's light everywhere.
pub static CANOPY_LIGHT: Tunable = Tunable::new("CANOPY_LIGHT", 1.0, "1", Grade::T, "switch (docs/37 §3, §8): on in the compiled-in calibration since O1 (panel docs/37 §8.9)");

// ---------------------------------------------------------------- seeing through the air (docs/37 §8)

/// Thermal (8-12 um) over visible extinction of wind-raised dust and sand (rb-senses `optics`).
/// Laboratory heavy dust is neutral (ARL-MR-35 after Shirkey et al. 1987, B); on dry soils "dust
/// generally has less effect on IR sensors than on visual sensors" (FM 3-50, 1990, A
/// qualitative); docs/42 §1.1 gives 0.4-0.7 for dry-soil dust (D): the middle.
pub static DUST_THERMAL_RATIO: Tunable = Tunable::new("DUST_THERMAL_RATIO", 0.5, "1", Grade::D, "docs/42 §1.1: 0.4-0.7 for dry-soil dust (FM 3-50 qualitative A; ARL-MR-35 neutral B); the middle");
/// The run's visibility (Koschmieder, m; 0 = clear air, the calibrated case), what makes it
/// (`optics::Obscurant` code: 0 haze, 1 fog, 2 dense fog, 3 rain, 4 snow, 5 dust, 6 smoke) and the
/// sky-to-ground ratio (V&J 2004 Table 8.1: desert 1.4 clear, 7 overcast; forest 5 / 25; typical
/// 3; B). Interim: a pack states them until the scenario's `[weather]` carries them (docs/37 §8.5).
/// Switch (docs/37 §9.7): a vehicle in view stays in view only while a sight still finds it
/// through the air, smoke and the night edge (as a man is lost behind smoke). Off: a vehicle once
/// seen stays seen while the terrain lets it (the old continuation). Off until measured: it moves
/// the seven sampled battles with clouds (la-fiere, brecourt, valley-of-tears, drill-tank-he,
/// drill-tank-dust, kommerscheidt, singling; fingerprint job 6914). On since O4 (docs/37 §11.4):
/// G5's measure on one binary, 16 of 28 bands either way, two ranges toward their bands (La
/// Fière's first round 155 -> 113 m, the Valley's nearest perforation 601 -> 283 m; docs/57 §5).
pub static VEHICLE_LOST_IN_OBSCURANT: Tunable = Tunable::new("VEHICLE_LOST_IN_OBSCURANT", 1.0, "1", Grade::T, "switch (docs/37 §9.7, §11.4): on, G5's panel (docs/57 §5)");
pub static WEATHER_VIS_M: Tunable = Tunable::new("WEATHER_VIS_M", 0.0, "m", Grade::T, "interim: the scenario's visibility; 0 = clear air (docs/37 §8.5)");
pub static WEATHER_OBSCURANT: Tunable = Tunable::new("WEATHER_OBSCURANT", 0.0, "1", Grade::T, "interim: optics::Obscurant code (docs/37 §8.5)");
pub static WEATHER_SGR: Tunable = Tunable::new("WEATHER_SGR", 3.0, "1", Grade::B, "sky-to-ground ratio; V&J 2004 Table 8.1 'typical' 3");

// ---------------------------------------------------------------- surprise (docs/37 §10, docs/42 §30)

/// Switch: readiness before the alarm (rb-senses `readiness`). On, the scenario's `readiness`
/// keys set who is at his post, at rest or asleep; a man not at his post does not act until an
/// alarm and his time to turn out. Off: every man at his post from t = 0, whatever the file says
/// (the behaviour before, bit for bit).
pub static READINESS: Tunable = Tunable::new("READINESS", 0.0, "1", Grade::T, "switch (docs/37 §10): off until measured");
/// Switch: a seen man's detail is read at the light on him and through the sight (r / light /
/// magnification < IDENT_RANGE, the law detection and formed bodies already use). Off: within
/// IDENT_RANGE whatever the light.
pub static IDENT_BY_LIGHT: Tunable = Tunable::new("IDENT_BY_LIGHT", 0.0, "1", Grade::T, "switch (docs/37 §10): off until measured");
/// Switch: a man or a body seen beyond his detail, inside the enemy cone of the observer
/// (ENEMY_CONE_RAD about his threat, watch or facing) and where none of the observer's own is
/// believed to be (the test of a shot heard from friends, FRIEND_SHOT_*), is taken for the
/// enemy (docs/37 §8.11 rule 4). Off: only by detail, coat or his fire.
pub static IDENT_BY_FRONT: Tunable = Tunable::new("IDENT_BY_FRONT", 0.0, "1", Grade::T, "switch (docs/37 §10): off until measured");
/// Switch (docs/37 §11.2): a cue a man awake at rest cannot place (a figure or a movement of no
/// known side) rouses him: he is not alarmed by it, but a second such cue at least ROUSE_REPEAT_S
/// after the first and within ROUSE_WINDOW_S of it is the alarm (it is repeated: not the wind,
/// not the wreckage); with none, he settles back after ROUSE_WINDOW_S. Off: an unplaced cue is
/// nothing to him (O3's rule).
pub static READINESS_ROUSE: Tunable = Tunable::new("READINESS_ROUSE", 0.0, "1", Grade::T, "switch (docs/37 §11.2): off until measured");
pub static ROUSE_REPEAT_S: Tunable = Tunable::new("ROUSE_REPEAT_S", 20.0, "s", Grade::D, "docs/42 §30.4: a sentry 'usually waits for a repetition of the sound' (Armstrong 1941 p. 149, B/C); no interval is given: a second cue distinct from the first (D, queued)");
pub static ROUSE_WINDOW_S: Tunable = Tunable::new("ROUSE_WINDOW_S", 120.0, "s", Grade::C, "docs/42 §30.4: 'If nothing recurs inside of one or two minutes his attention is relaxed' (Armstrong, Fieldcraft, Sniping and Intelligence, 3rd ed. 1941, p. 149; B/C, an instructor's experience)");
/// Switch (docs/37 §11.1), with IDENT_BY_FRONT: by night (the light on the man under 1) a figure
/// is taken for the enemy by where he comes from only once the observer is in the fight (fire
/// at or near him, or an enemy he knows); before it, at night "objects are known by outline
/// only" (FM 21-75, 1944, par. 14, A) and a sentry challenges what he cannot name (FM 26-5, 1940,
/// par. 27j, A; the doctrine's IDENT_CHALLENGE). Off: the front rule by night as by day.
pub static IDENT_FRONT_NIGHT: Tunable = Tunable::new("IDENT_FRONT_NIGHT", 0.0, "1", Grade::T, "switch (docs/37 §11.1): off until measured");
/// Switch (docs/37 §11.3): the night edge of a man's detection (nothing found beyond
/// MAX_VISUAL_RANGE x light) scales with the critical dimension he shows (the root of his
/// frontal area, as the search term and the vehicles' night edge `optics::night_edge_m` read it:
/// Johnson 1958, B for the law): a man prone shows sqrt(0.15/0.75) = 0.45 of a standing man's,
/// kneeling 0.82. Off: the standing man's edge for every posture. No effect in daylight.
pub static NIGHT_EDGE_POSTURE: Tunable = Tunable::new("NIGHT_EDGE_POSTURE", 0.0, "1", Grade::T, "switch (docs/37 §11.3): off until measured");
/// The level at a sleeper's ear that wakes him, dB(A) (docs/42 §30).
pub static WAKE_DB: Tunable = Tunable::new("WAKE_DB", 55.0, "dB", Grade::C, "docs/42 §30: adults woke within 21 s to an alarm of 55 dB at the sleeper (Nober et al. 1981, as cited by Bruck 1998, C); 60 dB woke every adult (Bruck 1998, A); conscious awakening above 42 dB(A) (WHO 2009, B)");
/// Time from the alarm to a man fighting at his post, awake at rest: uniform in [LO, HI], s.
pub static TURN_OUT_REST_LO_S: Tunable = Tunable::new("TURN_OUT_REST_LO_S", 10.0, "s", Grade::D, "docs/42 §30: no manual gives it; arms at hand (Trench Orders 1917: rifles by their sides), a run of 10-50 m to the post at 3-5 m/s (docs/42 §3)");
pub static TURN_OUT_REST_HI_S: Tunable = Tunable::new("TURN_OUT_REST_HI_S", 60.0, "s", Grade::D, "docs/42 §30: as TURN_OUT_REST_LO_S, with a coat, equipment and the way out of a dug-out");
/// The same, asleep when the alarm came (waking, sleep inertia, dressing, arming, out of the shelter).
pub static TURN_OUT_ASLEEP_LO_S: Tunable = Tunable::new("TURN_OUT_ASLEEP_LO_S", 30.0, "s", Grade::C, "docs/42 §30: 95 % of adults awake within 32 s of a 60 dB alarm (Bruck 1998, A), then arms at hand");
pub static TURN_OUT_ASLEEP_HI_S: Tunable = Tunable::new("TURN_OUT_ASLEEP_HI_S", 180.0, "s", Grade::C, "docs/42 §30: the rest awake by 64 s, clear-headedness improves mostly in the first 3 min (Bruck 1998, A); sleep inertia rarely over 30 min (Tassi and Muzet 2000, B): the upper bound is the 3 min");

/// Level at 1 m of a man walking at MOVE_WALK_MPS on clear, soft ground (footfalls, kit,
/// clothing), dB SPL. Grade D: footfall noise of a walker is ~50-65 dB(A) at 1 m on floors and
/// paths (building-acoustics and acoustic-sensor measurements, from memory: not verified); FM
/// 21-75 (1944) §59 sets blindfolded listeners 50 yd from men approaching "noiselessly" and
/// scores how close they get, i.e. an ordinary walker is heard at about 50 yd in quiet: with
/// HEAR_SNR_STILL_DB and a 30 dB night this level gives 45 m.
pub const MOVE_WALK_DB_1M: Param = Param::new(60.0, "dB", Grade::D, "footfalls of a walker 50-65 dB(A) at 1 m (memory); FM 21-75 (1944) §59: heard at ~50 yd in quiet (see doc comment)");
pub const MOVE_WALK_MPS: Param = Param::new(1.3, "m/s", Grade::B, "ordinary walking pace (FM 21-18 quick time 120 x 30 in = 1.5 m/s; cross-country less)");
/// The level rises with speed: L = MOVE_WALK_DB_1M + this x log10(v / MOVE_WALK_MPS), dB per decade.
pub const MOVE_SPEED_DB_DEC: Param = Param::new(25.0, "dB", Grade::D, "heel impact energy grows with speed roughly as v^2-v^3 (impact mechanics); a run ~10 dB over a walk, estimate");
/// Level at 1 m of a man crawling or creeping (prone and moving), dB SPL.
pub const MOVE_CRAWL_DB_1M: Param = Param::new(40.0, "dB", Grade::D, "FM 21-75 (1944) §20, §59: creeping at night 'in absolute silence', a trained man reaching a listening man unheard; estimate");
/// Added to a man on foot pushing through undergrowth (`Going::brush` = 1, off a way), dB.
pub const MOVE_BRUSH_DB: Param = Param::new(10.0, "dB", Grade::D, "rustling and breaking of stems; FM 21-75 (1944) §20: the foot lifted high to clear grass and brush; estimate");
/// Less for a man moving deliberately (at most MOVE_CAREFUL_MPS) times his fieldcraft (0..1), dB.
pub const MOVE_FIELDCRAFT_DB: Param = Param::new(8.0, "dB", Grade::D, "FM 21-75 (1944) §20 and §59: the trained scout's silent walking against 'how much noise an untrained man makes'; estimate");
pub const MOVE_CAREFUL_MPS: Param = Param::new(0.8, "m/s", Grade::D, "the balanced night step of FM 21-75 (1944) §20 is slower than a walk; estimate");
/// A horse walking, at 1 m, dB SPL (the speed law as for a man).
pub const MOVE_HORSE_DB_1M: Param = Param::new(70.0, "dB", Grade::D, "hoofbeats and harness ~10 dB over a man's footfalls; estimate");
/// Men moving within this distance of each other are heard as one source (energy sum).
pub const MOVE_GROUP_M: Param = Param::new(5.0, "m", Grade::D, "sources closer than the listener can separate by ear at a few tens of m; estimate");
/// Excess attenuation through foliage along the part of the path in it, dB/m (applied over a
/// foliage path of 20 m or more; 1 dB for 10-20 m; none under 10 m).
pub const FOLIAGE_DB_PER_M: Param = Param::new(0.08, "dB/m", Grade::B, "ISO 9613-2:1996 Annex A Table A.1, dense foliage, 2 kHz band (0.06 at 1 kHz, 0.09 at 4 kHz)");
/// The vegetation's optical extinction (`Terrain::veg_extinction`) at which it counts as fully
/// dense foliage for sound (ISO 9613-2: 'sufficiently dense to block the view'); linear below.
pub const FOLIAGE_KH_FULL: Param = Param::new(0.1, "1/m", Grade::D, "the extinction rb-core `Going::from_optics` takes for a forest; ~1 % transmittance at 45 m");
/// Detection threshold: level over the masker at which a man halted and listening hears a
/// broadband sound, dB, and one on the move (his attention on his footing and route).
pub const HEAR_SNR_STILL_DB: Param = Param::new(-3.0, "dB", Grade::D, "masked threshold of a broadband signal in broadband noise ~ -3 to 0 dB for an alert listener (psychoacoustics texts, e.g. Moore, Introduction to the Psychology of Hearing); FM 21-75 (1944) §19: 'stop frequently and listen'");
pub const HEAR_SNR_MOVING_DB: Param = Param::new(3.0, "dB", Grade::D, "divided attention, estimate (6 dB worse than halted)");
/// A moving listener's own sound masks others at this much below his own level at 1 m, dB (the
/// ear 1.5 m above the feet: 3.5 dB; heard between his own footfalls: 10 dB).
pub const OWN_MASK_DB: Param = Param::new(13.5, "dB", Grade::D, "20 log10(1.5) for the ear's distance from the feet plus ~10 dB of glimpsing between footfalls; estimate");
/// Absolute threshold for a broadband sound, dB SPL (before threshold rise from gunfire).
pub const HEAR_ABS_DB: Param = Param::new(10.0, "dB", Grade::B, "normal hearing threshold ~0-10 dB SPL at 1-4 kHz (ISO 389-7)");
/// Rain noise at the listener: this level at 1 mm/h, plus MOVE_RAIN_DB_DEC per decade of rate.
pub const RAIN_DB_1MMH: Param = Param::new(40.0, "dB", Grade::D, "light rain on foliage ~40 dB(A), heavy rain 50-60; estimate");
pub const RAIN_DB_DEC: Param = Param::new(12.0, "dB", Grade::D, "rain noise rises ~10-15 dB per decade of rate; estimate");
/// Movement is not looked for beyond this range, m (bound of the pair search).
pub const HEAR_MAX_M: Param = Param::new(300.0, "m", Grade::D, "a horse troop at a trot in deep quiet; bound only");

/// Canopy: vegetation at least this tall is overhead cover for light, m.
pub const CANOPY_MIN_H_M: Param = Param::new(5.0, "m", Grade::D, "trees, not brush: a man stands under it");
/// Light reaching the floor under a closed forest canopy (a stand with stems, `Going`), fraction.
pub const CANOPY_CLOSED_T: Param = Param::new(0.05, "1", Grade::C, "closed temperate stands pass 2-10 % of open-sky light to the floor (beech in leaf 2-5 %, spruce 2-10 %), rainforest 0.5-3 % (Canham et al. 1990, Can. J. For. Res. 20:620; Chazdon & Fetcher 1984, J. Ecol. 72:553; from memory, not re-read)");
/// The vegetation's own density as an upper bound on the light through it: T <= exp(-CANOPY_CLUMP
/// x extinction x height) (Beer-Lambert through the stand with a clumping index).
pub const CANOPY_CLUMP: Param = Param::new(0.5, "1", Grade::C, "clumping index of forest canopies 0.5-0.8 (Chen & Black 1992; Nilson 1971); horizontal extinction taken as the stand's leaf area density x 0.5 (random leaf angles)");
/// The canopy over a man is read at his cell and four cells this far off (crowns close over a
/// narrow track), m: the geometric mean of the five.
pub const CANOPY_CROWN_M: Param = Param::new(5.0, "m", Grade::D, "crown radius of a tall tree 4-8 m; estimate");
/// The eye's response: the model's light (`Light::ambient`, a fraction of daylight's reach of
/// the eye) against illuminance, lux, piecewise log-log between these anchors. Day 1 at 100 lux
/// and over (Weber: contrast thresholds are flat in photopic light); full moon 0.2 lux = LIGHT_MOON;
/// clear starlight 1e-3 lux = LIGHT_DARK_NIGHT; 2e-5 lux (starlight under a 2 % canopy) 0.003, a
/// standing man made out to ~4 m (FM 21-75, 1944: night patrols in woods move by touch and
/// sound; docs/32 claim 4). Illuminances: IES Handbook values (full moon 0.1-0.3, clear starlight
/// ~1e-3 lux), grade B; the mapping grade D.
pub const LIGHT_ANCHORS: [(f64, f64); 4] = [(100.0, 1.0), (0.2, 0.125), (1e-3, 0.04), (2e-5, 0.003)];
/// The illuminance the model's daylight (light 1) stands for, lux (an overcast day).
pub const LIGHT_DAY_LUX: Param = Param::new(1.0e4, "lux", Grade::B, "overcast daylight ~1e3-1e4 lux, sun 1e5 (IES Handbook)");

/// The parameters an era pack may override by name (`[params]`; rb-sim `pack`; docs/10 §4).
pub fn tunables() -> Vec<&'static Tunable> {
    vec![
        &SUPP_TAU_S, &PIN_ON, &PIN_OFF, &SHAKEN_ON, &SHAKEN_OFF, &FALLBACK_ON, &FALLBACK_OFF, &ROUT_ON, &ROUT_OFF, &ROUT_DRIVE_MIN, &ROUT_SEE_R_M,
        &ROUT_K_FLIGHT, &ROUT_K_LEADER, &ROUT_K_FLANK, &ROUT_K_GREEN, &ROUT_K_CLOSE,
        &STRESS_SUPP_RATE, &STRESS_WOUND_RATE, &STRESS_ISOLATED_FIRE_RATE, &STRESS_ISOLATED_RATE, &PROTECTED_STRESS_K,
        &STRESS_HIT, &QUIET_S, &STRESS_QUIET_RATE, &STRESS_RELIEF_RATE, &STRESS_LEADER_RATE, &RALLY_SUPP_DECAY_K, &RALLY_PIN_ON_K,
        &RALLY_PIN_OFF_K, &ASSAULT_PIN_ON_K, &RALLY_SHAKEN_OFF, &STRESS_ASSAULTED_RATE, &STRESS_SEVERITY_RATE,
        &STRESS_MOMENTUM_RATE, &CO_PIN_K, &CO_DOWN_SHOCK, &CO_FLIGHT_RATE, &CAV_FEAR_RATE, &CAV_SQUARE_K, &CAV_LOOSE_K,
        &PIN_FINE, &PIN_FINE_R_M, &AIMED_MISS_M, &PIN_AIM_K, &PIN_RUSH_M, &PIN_CRAWL_M, &PIN_T0_S, &PIN_RISE_S, &PIN_RUSH_MPS, &PIN_COVER_GMIN,
        &PIN_TASK_K, &PIN_COMRADES_K, &PIN_FATIGUE_K, &PIN_STRESS_K, &PIN_G_MIN, &PIN_G_MAX,
        &STRESS_ENEMY_CLOSE_RATE, &CONTACT_FEAR, &CONTACT_T_MAX, &BODY_SPACE, &FOOT_TRAFFIC, &BODY_W_M, &BODY_D_M, &SQUEEZE_M_S, &MELEE_REACH, &WOUND_WILL,
        &BODY_UNDERFOOT, &UNDERFOOT_R_M, &UNDERFOOT_PACE_K, &UNDERFOOT_TRIP_RATE, &CROWD_PRESS, &CROWD_PUSH_N, &CROWD_FALL_RATE,
        &CO_CONTACT_HOLD, &CO_HOLD_M, &CO_HOLD_BEHIND_M, &CONTACT_SCREEN, &CAV_SQUARE_ORDER, &CAV_ORDER_R_M, &CAV_ORDER_N,
        &CO_BREAK_CLOSING, &CO_HOLD_FIGHTING, &CO_FIGHT_S, &CO_RANKS_FELT, &CO_CLOSE_CHARGE, &CO_CHARGE_REACH_M, &CO_FORMED_R_M, &CO_FORMED_N,
        &SUN_GLARE_EYE, &SUN_GLARE_BUTTONED, &SUN_GLARE_DEG, &SUN_FRONT_LIT,
        &HEAR_MOVE, &HEAR_FOE_VOICE, &CANOPY_LIGHT,
        &DUST_THERMAL_RATIO, &VEHICLE_LOST_IN_OBSCURANT, &WEATHER_VIS_M, &WEATHER_OBSCURANT, &WEATHER_SGR,
        &READINESS, &IDENT_BY_LIGHT, &IDENT_BY_FRONT, &READINESS_ROUSE, &ROUSE_REPEAT_S, &ROUSE_WINDOW_S, &IDENT_FRONT_NIGHT, &NIGHT_EDGE_POSTURE, &WAKE_DB, &TURN_OUT_REST_LO_S, &TURN_OUT_REST_HI_S, &TURN_OUT_ASLEEP_LO_S, &TURN_OUT_ASLEEP_HI_S,
    ]
}
