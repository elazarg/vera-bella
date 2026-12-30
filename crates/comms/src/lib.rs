//! rb-comms: field communication for M1 — voice (spoken or shouted), whistle and hand and arm
//! signals (docs/01-framework.md section 8, docs/02-platoon.md section 3.6).
//!
//! Runners are not handled here: the kernel moves the messenger physically. A `Channel::Runner`
//! message passed to [`FieldComms::emit`] is ignored.
//!
//! # Model
//!
//! * **Duration.** Voice ~2.5 words/s (shout ~2.0 words/s) from `Content::words()`; whistle
//!   0.5 s per blast (the code is the number of blasts); hand signal ~1.5 s. If the kernel already
//!   put a positive `duration_s` on the message (normally from [`expected_duration`]) it is used.
//! * **Acoustic channels (voice, whistle).** Level at the listener
//!   `L = L_1m − 20·log10(r) − a·r − B`, with `a` an excess attenuation (air, ground, wind) and
//!   `B` a penalty when the ground or an opaque wall blocks the line between head heights.
//!   Masking is the noise field at the listener ([`speech_masking_db`]: ambient plus the median
//!   level of the impulsive noise over the last second, so listeners are credited with hearing in
//!   the gaps between shots) power-summed with the listener's hearing floor (threshold + gunfire threshold shift + loss from hearing capacity).
//!   The signal-to-noise margin `m = L − masking` sets the reception probabilities.
//! * **Voice** — `s = clamp((m − m_lo) / (m_hi − m_lo))`; P(clear) = s² (squared again for a full
//!   order, which has far more words to lose); P(heard at all) = clamp((m − m_lo + 3) / (m_hi −
//!   m_lo)); a heard-but-not-clear message is Partial with probability `s`, else Garbled.
//! * **Whistle** — a tone is detected with much less margin: P(detect) rises linearly from 0 at
//!   −3 dB to 1 at +3 dB; a detected signal is miscounted (±1 blast) with a probability that grows
//!   as the margin falls.
//! * **Whistle code convention.** A whistle carries `Content::Code(n)` only — the number of
//!   blasts. Commands are translated by the *sender* through his unit's `SignalPlan`
//!   (`whistle_code`) before emitting, and receivers translate back with `whistle_meaning`. Any
//!   other content on a whistle is delivered as a Garbled `Code(0)` (a blast of unknown meaning).
//! * **Hand signal** — needs line of sight between eye heights, range below ~150 m, and the
//!   receiver's attention: high if the sender is inside the receiver's watch sector or within
//!   ~60° of his facing, low otherwise; a suppressed receiver rarely notices; vegetation and smoke
//!   transmittance (`World::smoke_transmittance`) and the receiver's vision scale it. Only `Content::Command` makes sense.
//!
//! * **Interruption.** A speaker who breaks off ([`CommsModel::interrupt`]) has said the
//!   fraction `said` of the message. It is resolved at once for every listener, then capped:
//!   under 0.25 said nothing usable, under 0.5 at best Garbled, else at best Partial. A whistle
//!   signal broken off delivers the blasts already blown. `MsgInterrupted` is logged.
//!
//! # Addressing
//!
//! `Person(p)` → p only. `Unit(u)` → members of u and of all its descendant units. `All` →
//! everyone in reach regardless of side.
//!
//! # Eavesdropping
//!
//! Signals are physical events (framework section 8): with [`FieldComms::eavesdrop`] on (the
//! default), a voice or whistle message is also delivered to every other person within acoustic
//! reach, friend or enemy. Such a delivery is not marked separately: the receiver tells he was not
//! the addressee from `received.msg.to` (see [`is_addressee`]) and must not adopt orders meant
//! for others. The candidate set is bounded by the farthest distance at which the source could
//! be heard at all over the ambient noise and hearing floor (~350 m for a shout, ~1.5 km for a
//! whistle in 40 dB countryside); failed overhearing is not logged. Hand signals are not
//! overheard (they are aimed at someone).
//!
//! Language barrier: an enemy listener (side ≠ `msg.sender_side`) understands voice only within
//! `ENEMY_UNDERSTAND_M` (by tone and context) and then at best `Partial` with the content as
//! sent; farther away it is `Garbled`. This applies to `Addressee::All` broadcasts too. Whistle
//! codes reach the enemy as blast counts (he does not know the signal plan).
//!
//! # Randomness
//!
//! Each listener draws from a stream keyed by seed, sender, sender's transmission
//! sequence and listener. Global log numbering and listener iteration order are irrelevant.
use rb_core::c2::{Addressee, Channel, Command, Content, Message, Order, Received, Reception, Report, Task, Trigger};
use rb_core::events::Event;
use rb_core::geom::angle_diff;
use rb_core::org::Formation;
use rb_core::ports::{CommsModel, Delivery};
use rb_core::rng::tag;
use rb_core::world::{NoiseField, Sound, SoundKind};
use rb_core::{PersonId, Rng, Time, UnitId, World, V2, V3};

/// Every constant of the model, with grade and source note.
pub mod params {
    use rb_core::data::{Grade::*, Param};

    // --- levels at 1 m -----------------------------------------------------------------------
    pub const VOICE_NORMAL_DB_1M: Param = Param::new(60.0, "dB SPL @1m", D,
        "normal speech level at 1 m; general speech-intelligibility references (e.g. ANSI S3.5 speech spectra), estimate");
    pub const VOICE_SHOUT_DB_1M: Param = Param::new(88.0, "dB SPL @1m", D,
        "shouted speech at 1 m, ~85-90 dB; general speech-level references (e.g. ANSI S3.5), estimate");
    pub const WHISTLE_DB_1M: Param = Param::new(110.0, "dB SPL @1m", D,
        "pea whistle blown hard, ~110 dB at 1 m; estimate");

    // --- propagation -------------------------------------------------------------------------
    pub const EXCESS_ATTEN_DB_PER_M: Param = Param::new(0.005, "dB/m", D,
        "excess attenuation (air absorption, ground effect, wind) ~0.5 dB per 100 m over open ground; estimate");
    pub const TERRAIN_BLOCK_DB: Param = Param::new(12.0, "dB", D,
        "insertion loss when ground or an opaque wall breaks the line between heads (barrier, ~10-15 dB); estimate");
    pub const SHOT_TAIL_DB_PER_S: Param = Param::new(1448.0, "dB/s", D,
        "decay rate of a shot's masking envelope at the listener; = 10/(ln 10 * 3 ms), i.e. the same ~3 ms energy duration \
         that NoiseField::level_parts assumes for a shot (-25 dB to a 1 s equivalent), so the envelope carries the same energy (estimate)");
    pub const EXPLOSION_TAIL_DB_PER_S: Param = Param::new(145.0, "dB/s", D,
        "decay rate of an explosion's masking envelope; = 10/(ln 10 * 30 ms), matching level_parts' -15 dB (estimate)");
    pub const FORWARD_MASKING_DB_PER_S: Param = Param::new(1050.0, "dB/s", T,
        "decay of the ear's masking after a loud impulse (forward masking plus echoes from terrain and woods): far slower than \
         the ~3 ms acoustic pulse; forward masking fades within ~100-200 ms in psychoacoustic studies (grade D shape). Value \
         tuned to the firefight calibration (T): masking from an MG round arriving at ~113 dB is gone after ~70 ms. Sensitive: \
         +-5 % moves the fixture's reliable shouting range between ~10 and ~20 m");
    pub const MASKING_EXCEEDANCE: Param = Param::new(0.5, "1", T,
        "speech and tones are masked by the impulsive noise level exceeded this fraction of the last second (L50), not by its \
         energy average: listeners understand speech from the gaps between impulses (glimpsing; interrupted-noise studies, e.g. \
         Miller & Licklider 1950, keep short messages intelligible with about half the time free). Fraction from that literature \
         (grade D), kept at 0.5 because it gives ~10-25 m reliable shouting in the squad-firefight fixture (calibration, T)");

    // --- listener ----------------------------------------------------------------------------
    pub const HEARING_FLOOR_DB: Param = Param::new(20.0, "dB SPL", D,
        "speech level needed in silence for good intelligibility by a normal listener (~20 dB SPL); estimate");
    pub const HEARING_LOSS_DB_AT_ZERO_CAPACITY: Param = Param::new(40.0, "dB", D,
        "threshold rise when Capacities::hearing = 0 (linear in capacity); estimate");

    // --- voice intelligibility ---------------------------------------------------------------
    pub const VOICE_MARGIN_LO_DB: Param = Param::new(-3.0, "dB", D,
        "SNR margin below which speech is practically never understood clearly; shape after speech-intelligibility curves, estimate");
    pub const VOICE_MARGIN_HI_DB: Param = Param::new(10.0, "dB", D,
        "SNR margin above which short commands are understood reliably; estimate");
    pub const VOICE_MARGIN_RELIABLE_DB: Param = Param::new(8.6, "dB", D,
        "margin giving P(clear) ~0.8 for a short command under this model; for planning");
    pub const VOICE_WORDS_PER_S: Param = Param::new(2.5, "words/s", D,
        "deliberate field speech rate (docs/02 section 3.6); estimate");
    pub const SHOUT_WORDS_PER_S: Param = Param::new(2.0, "words/s", D,
        "shouted speech is slower and more clipped; estimate");

    // --- eavesdropping -----------------------------------------------------------------------
    pub const ENEMY_UNDERSTAND_M: Param = Param::new(30.0, "m", D,
        "within this distance an enemy listener understands a shouted command from tone, gesture and context (at best Partial); \
         farther it is only noise (Garbled). Language barrier, estimate");

    // --- whistle -----------------------------------------------------------------------------
    pub const WHISTLE_S_PER_BLAST: Param = Param::new(0.5, "s", D, "one blast and pause; estimate");
    pub const WHISTLE_DETECT_LO_DB: Param = Param::new(-3.0, "dB", D,
        "tonal signal margin at which detection probability is 0 (tones are detected near or below broadband masking); estimate");
    pub const WHISTLE_DETECT_HI_DB: Param = Param::new(3.0, "dB", D, "margin at which detection is certain; estimate");
    pub const WHISTLE_MISCOUNT_BASE: Param = Param::new(0.02, "1", D, "blast-count error with a clear signal; estimate");
    pub const WHISTLE_MISCOUNT_LOW_SNR: Param = Param::new(0.25, "1", D,
        "additional blast-count error at the detection limit (falls linearly to 0 at +6 dB); estimate");

    // --- hand signals ------------------------------------------------------------------------
    pub const HAND_SIGNAL_S: Param = Param::new(1.5, "s", D, "time to give one arm-and-hand signal; estimate");
    pub const HAND_MAX_RANGE_M: Param = Param::new(150.0, "m", D,
        "range beyond which arm-and-hand signals are not reliably read by day; estimate");
    pub const HAND_FACING_HALF_ANGLE: Param = Param::new(std::f64::consts::FRAC_PI_3, "rad", D,
        "sender within ~60 deg of the receiver's facing counts as in view; estimate");
    pub const HAND_P_ATTENDING: Param = Param::new(0.9, "1", D, "P(noticed) when the receiver looks toward the sender; estimate");
    pub const HAND_P_SCANNING: Param = Param::new(0.3, "1", D,
        "P(noticed) when the receiver scans all round (no watch sector) and faces away; estimate");
    pub const HAND_P_AWAY: Param = Param::new(0.1, "1", D,
        "P(noticed) per signal when the receiver watches another sector; estimate");
    pub const HAND_SUPPRESSED_FACTOR: Param = Param::new(0.15, "1", D,
        "multiplier on P(noticed) when nerve.suppression > 1 (head down); estimate");
    pub const HAND_MISREAD: Param = Param::new(0.04, "1", D, "P(a seen signal is misread as another); estimate");

    // --- radio, vehicle telephone and hull, target indication (docs/15) ---------------------
    pub const RADIO_CALL_S: Param = Param::new(3.0, "s", D,
        "net call-up and procedure words before and after a voice message on a radio net (call sign, 'over'); estimate");
    pub const RADIO_TANK_RANGE_M: Param = Param::new(8000.0, "m", C,
        "tank sets on the move by voice: SCR-508/528 FM some 10 miles vehicle to vehicle (TM 11-600), Fu 5 (10 W) some 4-6 km by voice; \
         the shorter German figure taken as the reliable range of both (beyond the battlefields modelled)");
    pub const RADIO_INFANTRY_RANGE_M: Param = Param::new(1500.0, "m", C,
        "SCR-536 'handie-talkie' about 1 mile over open ground, much less in woods and villages (TM 11-235; units' complaints); \
         SCR-300 3-5 miles; the 536's figure taken for the platoon sets");
    pub const RADIO_P_CLEAR_TANK: Param = Param::new(0.95, "1", D,
        "P(a voice message on the tank net is understood) within range: FM sets worked well vehicle to vehicle; estimate");
    pub const RADIO_P_CLEAR_INFANTRY: Param = Param::new(0.8, "1", D,
        "P(understood) on an infantry set within range: the SCR-536 was fragile and its batteries short-lived; estimate");
    pub const RADIO_P_CROSS_NET: Param = Param::new(0.1, "1", D,
        "P(an infantry set's message reaches a tank crew): the SCR-536 (3.5-6 MHz AM) and the tank SCR-508/528 (20-27.9 MHz FM) \
         could not talk; it worked only where a tank carried an infantry set or a liaison set was netted (after-action reports \
         of 1944 call radio contact between tanks and infantry rarely working; Doubler, Closing with the Enemy, 1994); estimate");
    pub const PHONE_S: Param = Param::new(2.0, "s", D, "taking the handset from the box on the hull and calling the crew; estimate");
    pub const PHONE_P_CLEAR: Param = Param::new(0.95, "1", D,
        "P(understood) on the infantry telephone (an EE-8 field telephone in a box on the rear of the hull, wired into the \
         interphone; fitted in the field from mid-1944, e.g. 2nd Armored and 29th Infantry Divisions in Normandy; Doubler 1994); estimate");
    pub const HULL_S: Param = Param::new(8.0, "s", D,
        "climbing onto the hull, banging on the turret and shouting through the hatch or vision port; estimate");
    pub const HULL_P_CLEAR_OPEN: Param = Param::new(0.85, "1", D, "P(understood) by a commander with his head out, shouted from the deck; estimate");
    pub const HULL_P_CLEAR_SHUT: Param = Param::new(0.4, "1", D,
        "P(understood) through a shut hatch over the engine: the banging is noticed, the words mostly not; estimate");
    pub const INDICATE_S: Param = Param::new(3.0, "s", D, "a burst of tracer (or a smoke round) on the target and the watching of it; estimate");
    pub const INDICATE_MAX_M: Param = Param::new(800.0, "m", D,
        "farthest a target marked by tracer is picked out by the man it is meant for (tracer burns out at ~700-900 m); estimate");
    pub const INDICATE_P_HEAD_OUT: Param = Param::new(0.8, "1", D, "P(noticed) by a man on foot or with his head out who can see the target; estimate");
    pub const INDICATE_P_BUTTONED: Param = Param::new(0.3, "1", D,
        "P(noticed) through periscopes and vision blocks (narrow fields, crews buttoned up saw little; docs/13 §5); estimate");

    // --- signal flares (docs/16 §2.3) --------------------------------------------------------
    pub const FLARE_S: Param = Param::new(3.0, "s", D,
        "loading the signal pistol (Leuchtpistole, M8 pyrotechnic pistol) and firing a star; estimate");
    pub const FLARE_HEIGHT_M: Param = Param::new(60.0, "m", C,
        "a star fired from a 26.7 mm signal pistol bursts some 60-90 m up and burns ~6-8 s (H.Dv. 481-series pistol tables, \
         FM 23-30 ground signals, read secondhand); the lower figure taken");
    pub const FLARE_RANGE_M: Param = Param::new(2000.0, "m", D,
        "a star cluster seen by day out to 1-2 km (far further at night); beyond any field modelled here; estimate");
    pub const FLARE_P_FACING: Param = Param::new(0.9, "1", D,
        "P(seen) by a man facing within 90 deg of it while it burns (several seconds, high in the sky); estimate");
    pub const FLARE_P_AWAY: Param = Param::new(0.5, "1", D,
        "P(seen) by a man facing away: caught from the corner of the eye, or pointed out by a comrade; estimate");
    pub const FLARE_SUPPRESSED_FACTOR: Param = Param::new(0.5, "1", D,
        "multiplier on P(seen) when nerve.suppression > 1 (head down in the dirt); estimate");
    pub const FLARE_MISREAD: Param = Param::new(0.03, "1", D,
        "P(a seen star's colour is mistaken, by day against the sky); estimate");

    /// All parameters, for the harness's provenance listing.
    pub fn all() -> Vec<(&'static str, Param)> {
        vec![
            ("comms.voice_normal_db_1m", VOICE_NORMAL_DB_1M), ("comms.voice_shout_db_1m", VOICE_SHOUT_DB_1M),
            ("comms.whistle_db_1m", WHISTLE_DB_1M), ("comms.excess_atten_db_per_m", EXCESS_ATTEN_DB_PER_M),
            ("comms.terrain_block_db", TERRAIN_BLOCK_DB), ("comms.shot_tail_db_per_s", SHOT_TAIL_DB_PER_S),
            ("comms.explosion_tail_db_per_s", EXPLOSION_TAIL_DB_PER_S), ("comms.masking_exceedance", MASKING_EXCEEDANCE),
            ("comms.forward_masking_db_per_s", FORWARD_MASKING_DB_PER_S),
("comms.enemy_understand_m", ENEMY_UNDERSTAND_M),
            ("comms.hearing_floor_db", HEARING_FLOOR_DB), ("comms.hearing_loss_db_at_zero", HEARING_LOSS_DB_AT_ZERO_CAPACITY),
            ("comms.voice_margin_lo_db", VOICE_MARGIN_LO_DB), ("comms.voice_margin_hi_db", VOICE_MARGIN_HI_DB),
            ("comms.voice_margin_reliable_db", VOICE_MARGIN_RELIABLE_DB),
            ("comms.voice_words_per_s", VOICE_WORDS_PER_S), ("comms.shout_words_per_s", SHOUT_WORDS_PER_S),
            ("comms.whistle_s_per_blast", WHISTLE_S_PER_BLAST), ("comms.whistle_detect_lo_db", WHISTLE_DETECT_LO_DB),
            ("comms.whistle_detect_hi_db", WHISTLE_DETECT_HI_DB), ("comms.whistle_miscount_base", WHISTLE_MISCOUNT_BASE),
            ("comms.whistle_miscount_low_snr", WHISTLE_MISCOUNT_LOW_SNR), ("comms.hand_signal_s", HAND_SIGNAL_S),
            ("comms.hand_max_range_m", HAND_MAX_RANGE_M), ("comms.hand_facing_half_angle", HAND_FACING_HALF_ANGLE),
            ("comms.hand_p_attending", HAND_P_ATTENDING), ("comms.hand_p_scanning", HAND_P_SCANNING),
            ("comms.hand_p_away", HAND_P_AWAY), ("comms.hand_suppressed_factor", HAND_SUPPRESSED_FACTOR),
            ("comms.hand_misread", HAND_MISREAD),
            ("comms.radio_call_s", RADIO_CALL_S), ("comms.radio_tank_range_m", RADIO_TANK_RANGE_M),
            ("comms.radio_infantry_range_m", RADIO_INFANTRY_RANGE_M), ("comms.radio_p_clear_tank", RADIO_P_CLEAR_TANK),
            ("comms.radio_p_clear_infantry", RADIO_P_CLEAR_INFANTRY), ("comms.radio_p_cross_net", RADIO_P_CROSS_NET),
            ("comms.phone_s", PHONE_S), ("comms.phone_p_clear", PHONE_P_CLEAR), ("comms.hull_s", HULL_S),
            ("comms.hull_p_clear_open", HULL_P_CLEAR_OPEN), ("comms.hull_p_clear_shut", HULL_P_CLEAR_SHUT),
            ("comms.indicate_s", INDICATE_S), ("comms.indicate_max_m", INDICATE_MAX_M),
            ("comms.indicate_p_head_out", INDICATE_P_HEAD_OUT), ("comms.indicate_p_buttoned", INDICATE_P_BUTTONED),
            ("comms.flare_s", FLARE_S), ("comms.flare_height_m", FLARE_HEIGHT_M), ("comms.flare_range_m", FLARE_RANGE_M),
            ("comms.flare_p_facing", FLARE_P_FACING), ("comms.flare_p_away", FLARE_P_AWAY),
            ("comms.flare_suppressed_factor", FLARE_SUPPRESSED_FACTOR), ("comms.flare_misread", FLARE_MISREAD),
        ]
    }
}
use params::*;

// ------------------------------------------------------------------------------------------------
// Public helpers for planning (doctrine AI) and for the kernel.
// ------------------------------------------------------------------------------------------------

/// Source level at 1 m (dB SPL) of an acoustic channel; None for silent channels.
pub fn source_level_db(channel: Channel) -> Option<f64> {
    match channel {
        Channel::Voice { shout: false } => Some(VOICE_NORMAL_DB_1M.v()),
        Channel::Voice { shout: true } => Some(VOICE_SHOUT_DB_1M.v()),
        Channel::Whistle => Some(WHISTLE_DB_1M.v()),
        Channel::HandSignal | Channel::Runner { .. } | Channel::Radio { .. } | Channel::Vehicle { .. } | Channel::Indicate | Channel::Flare => None,
    }
}

/// Number of whistle blasts needed to send `content` (the code is the blast count; anything else
/// is sent as one blast).
fn whistle_blasts(content: &Content) -> u8 {
    match content { Content::Code(n) => (*n).max(1), _ => 1 }
}

/// Time to transmit `content` on `channel`, s. Runner: 0 (the kernel moves the messenger).
pub fn expected_duration(content: &Content, channel: Channel) -> f64 {
    match channel {
        Channel::Voice { shout } => {
            let rate = if shout { SHOUT_WORDS_PER_S.v() } else { VOICE_WORDS_PER_S.v() };
            content.words() as f64 / rate
        }
        Channel::Whistle => whistle_blasts(content) as f64 * WHISTLE_S_PER_BLAST.v(),
        Channel::HandSignal => HAND_SIGNAL_S.v(),
        Channel::Runner { .. } => 0.0,
        Channel::Radio { .. } => RADIO_CALL_S.v() + content.words() as f64 / VOICE_WORDS_PER_S.v(),
        Channel::Vehicle { phone: true, .. } => PHONE_S.v() + content.words() as f64 / VOICE_WORDS_PER_S.v(),
        Channel::Vehicle { phone: false, .. } => HULL_S.v() + content.words() as f64 / SHOUT_WORDS_PER_S.v(),
        Channel::Indicate => INDICATE_S.v(),
        Channel::Flare => FLARE_S.v(),
    }
}

/// Level at distance `r_m` over open ground with no obstruction, dB SPL.
pub fn open_ground_level_db(level_db_1m: f64, r_m: f64) -> f64 {
    let r = r_m.max(1.0);
    level_db_1m - 20.0 * r.log10() - EXCESS_ATTEN_DB_PER_M.v() * r
}

/// Distance (m) over open, unobstructed ground at which a source of `level_db_1m` exceeds the
/// masking level `noise_db` by `margin_db`. 0 if not even at 1 m. Use with
/// [`params::VOICE_MARGIN_RELIABLE_DB`] for "reliably understood"
/// shouting range, and with [`speech_masking_db`] for the noise.
pub fn voice_reach_m(level_db_1m: f64, noise_db: f64, margin_db: f64) -> f64 {
    let f = |r: f64| open_ground_level_db(level_db_1m, r) - noise_db - margin_db;
    if f(1.0) < 0.0 { return 0.0 }
    let (mut lo, mut hi) = (1.0f64, 1.0e5f64);
    if f(hi) >= 0.0 { return hi }
    for _ in 0..80 {
        let mid = (lo * hi).sqrt();
        if f(mid) >= 0.0 { lo = mid } else { hi = mid }
    }
    lo
}

/// Masking level for speech and tonal signals at `p`, dB.
///
/// The ambient part of [`NoiseField::level_parts`] masks continuously. The impulsive part is
/// re-spread in time: each impulse of the last second becomes an envelope starting at its arrival
/// and decaying at `SHOT_TAIL_DB_PER_S` / `EXPLOSION_TAIL_DB_PER_S`, and the envelopes are scaled
/// together so that their total energy equals level_parts' impulsive 1-s equivalent (core owns
/// the energy; this function only decides how it is distributed in time). The masker is then the
/// level exceeded for `MASKING_EXCEEDANCE` of the second (L50: listeners hear between shots),
/// never below ambient. The envelope keeps the acoustic peak but decays no faster than
/// `FORWARD_MASKING_DB_PER_S` (the ear stays masked for tens of ms after a loud impulse).
pub fn speech_masking_db(noise: &NoiseField, p: V2, t: Time) -> f64 {
    let (ambient, impulsive) = noise.level_parts(p, t);
    // (arrival time, envelope start level at p, decay dB/s)
    let mut imp: Vec<(f64, f64, f64)> = Vec::new();
    let mut energy = 0.0;
    for s in &noise.recent {
        if !(0.0..=1.0).contains(&(t - s.t)) { continue }
        let decay = match s.kind {
            SoundKind::Shot | SoundKind::Crack => SHOT_TAIL_DB_PER_S.v(),
            SoundKind::Explosion => EXPLOSION_TAIL_DB_PER_S.v(),
            SoundKind::Voice | SoundKind::Whistle => continue,
        };
        let r = s.pos.dist(p).max(1.0);
        let l = s.db_1m - 20.0 * r.log10() - EXCESS_ATTEN_DB_PER_M.v() * r;
        // ∫ 10^((l − D·τ)/10) dτ over τ ≥ 0 = 10^(l/10) · 10 / (D · ln 10)
        energy += db_to_pow(l) * 10.0 / (decay * std::f64::consts::LN_10);
        imp.push((s.t, l, FORWARD_MASKING_DB_PER_S.v().min(decay)));
    }
    if imp.is_empty() || energy <= 0.0 { return ambient }
    let k = impulsive - pow_to_db(energy);
    for i in imp.iter_mut() { i.1 += k; }
    imp.sort_by(|a, b| a.0.total_cmp(&b.0));
    let q = MASKING_EXCEEDANCE.v().clamp(0.0, 1.0);
    // Fraction of the window [t − 1, t] during which some envelope is at or above x.
    let frac_above = |x: f64| -> f64 {
        let (mut total, mut cur): (f64, Option<(f64, f64)>) = (0.0, None);
        for &(t0, l, d) in &imp {
            if l <= x { continue }
            let (a, b) = (t0.max(t - 1.0), (t0 + (l - x) / d).min(t));
            if b <= a { continue }
            cur = match cur {
                Some((ca, cb)) if a <= cb => Some((ca, cb.max(b))),
                Some((ca, cb)) => { total += cb - ca; Some((a, b)) }
                None => Some((a, b)),
            };
        }
        if let Some((ca, cb)) = cur { total += cb - ca; }
        total
    };
    if frac_above(ambient) < q { return ambient }
    let (mut lo, mut hi) = (ambient, imp.iter().map(|i| i.1).fold(ambient, f64::max));
    for _ in 0..60 {
        let mid = 0.5 * (lo + hi);
        if frac_above(mid) >= q { lo = mid } else { hi = mid }
    }
    lo
}

fn db_to_pow(db: f64) -> f64 { 10f64.powf(db / 10.0) }
fn pow_to_db(p: f64) -> f64 { 10.0 * p.max(1e-30).log10() }

// ------------------------------------------------------------------------------------------------
// The model.
// ------------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
struct InFlight {
    msg: Message,
    duration_s: f64,
    /// MsgSent and the sound have been written to the world.
    announced: bool,
}

/// Voice, whistle and hand-signal communication (`CommsModel`). See the module documentation;
/// in particular a whistle carries `Content::Code` only, commands being translated by the sender
/// through the `SignalPlan`.
#[derive(Clone, Debug)]
pub struct FieldComms {
    inflight: Vec<InFlight>,
    /// Deliver voice and whistle messages to non-addressed persons in reach, enemy included.
    pub eavesdrop: bool,
}

impl Default for FieldComms {
    fn default() -> Self { Self { inflight: Vec::new(), eavesdrop: true } }
}

impl FieldComms {
    pub fn new() -> Self { Self::default() }
    /// Number of transmissions still in progress.
    pub fn in_flight(&self) -> usize { self.inflight.len() }
}

/// Outcome for one receiver.
enum Outcome {
    Got(Reception, Content),
    Lost(&'static str),
}

impl CommsModel for FieldComms {
    fn emit(&mut self, _w: &World, msg: Message) {
        if matches!(msg.channel, Channel::Runner { .. }) { return } // handled physically by the kernel
        let duration_s = if msg.duration_s > 0.0 { msg.duration_s } else { expected_duration(&msg.content, msg.channel) };
        self.inflight.push(InFlight { msg, duration_s, announced: false });
    }

    fn step(&mut self, w: &mut World, _dt: f64) -> Vec<Delivery> {
        // 1. Announce new transmissions: the sound enters the noise field and MsgSent is logged.
        for f in self.inflight.iter_mut().filter(|f| !f.announced) {
            f.announced = true;
            let m = &f.msg;
            if let Some(db) = source_level_db(m.channel) {
                let kind = if m.channel == Channel::Whistle { SoundKind::Whistle } else { SoundKind::Voice };
                w.noise.recent.push(Sound { pos: m.origin, db_1m: db, t: m.emitted_at, source: Some(m.sender), kind });
            }
            w.log.push(Event::MsgSent { t: m.emitted_at, id: m.id, sender: m.sender, channel: m.channel, summary: summary(m), to: m.to, order: m.content.order_id(), re: m.content.answers(), dur_s: f.duration_s });
        }
        // 2. Complete finished transmissions (in emission order, which is deterministic).
        let t = w.t;
        let mut finished = Vec::new();
        self.inflight.retain(|f| {
            if f.msg.emitted_at + f.duration_s <= t + 1e-9 { finished.push(f.msg.clone()); false } else { true }
        });
        let mut out = Vec::new();
        // Simultaneous voice/whistle receptions share each listener's
        // acoustic environment. Resolve changes only the event log.
        // Rebuild on the next tick, even at the very same positions.
        let mut masks = if finished.len() > 1 { vec![None; w.persons.len()] } else { vec![] };
        for msg in finished { resolve(w, msg, self.eavesdrop, 1.0, &mut out, &mut masks); }
        out
    }

    /// Broken off: the part said so far is resolved now (see [`truncate`]).
    fn interrupt(&mut self, w: &mut World, id: rb_core::MsgId) -> Option<Vec<Delivery>> {
        let k = self.inflight.iter().position(|f| f.msg.id == id)?;
        let f = self.inflight.remove(k);
        let m = f.msg;
        if !f.announced {
            if let Some(db) = source_level_db(m.channel) {
                let kind = if m.channel == Channel::Whistle { SoundKind::Whistle } else { SoundKind::Voice };
                w.noise.recent.push(Sound { pos: m.origin, db_1m: db, t: m.emitted_at, source: Some(m.sender), kind });
            }
            w.log.push(Event::MsgSent { t: m.emitted_at, id: m.id, sender: m.sender, channel: m.channel, summary: summary(&m), to: m.to, order: m.content.order_id(), re: m.content.answers(), dur_s: f.duration_s });
        }
        let said = if f.duration_s > 0.0 { ((w.t - m.emitted_at) / f.duration_s).clamp(0.0, 1.0) } else { 1.0 };
        w.log.push(Event::MsgInterrupted { t: w.t, id: m.id, sender: m.sender, said });
        let mut out = Vec::new();
        resolve(w, m, self.eavesdrop, said, &mut out, &mut []);
        Some(out)
    }
}

/// What a listener can get from an utterance broken off after the fraction `said` of it
/// (grade D, estimate): under a quarter said, nothing usable ("cut off before the gist");
/// under half, at best a garbled message; from half on, at best a partial one (the gist with a
/// detail missing, `partial`). A whistle signal broken off delivers the blasts already blown
/// (handled before reception, in `resolve`).
fn truncate(o: Outcome, msg: &Message, said: f64, rng: &mut Rng) -> Outcome {
    if said >= 1.0 { return o }
    match o {
        Outcome::Got(..) if said < 0.25 => Outcome::Lost("broken off before the gist"),
        Outcome::Got(Reception::Garbled, c) => Outcome::Got(Reception::Garbled, c),
        Outcome::Got(..) if said < 0.5 => Outcome::Got(Reception::Garbled, garble(&msg.content, rng)),
        Outcome::Got(Reception::Clear, _) => Outcome::Got(Reception::Partial, partial(&msg.content, rng)),
        other => other,
    }
}

/// Short text for MsgSent, e.g. "Voice shout → Unit(3): Order Move".
pub fn summary(m: &Message) -> String {
    let ch = match m.channel {
        Channel::Voice { shout: true } => "Voice shout".to_string(),
        Channel::Voice { shout: false } => "Voice".to_string(),
        Channel::Whistle => "Whistle".to_string(),
        Channel::HandSignal => "Hand signal".to_string(),
        Channel::Runner { messenger } => format!("Runner {}", messenger.0),
        Channel::Radio { net } => format!("Radio {net:?}"),
        Channel::Vehicle { platform, phone } => format!("{} vehicle {}", if phone { "Telephone" } else { "Hull" }, platform.0),
        Channel::Indicate => "Tracer".to_string(),
        Channel::Flare => "Flare".to_string(),
    };
    let to = match m.to {
        Addressee::Person(p) => format!("Person({})", p.0),
        Addressee::Unit(u) => format!("Unit({})", u.0),
        Addressee::All => "All".to_string(),
    };
    format!("{ch} → {to}: {}", content_summary(&m.content))
}

fn content_summary(c: &Content) -> String {
    match c {
        Content::Order(o) => format!("Order {}", task_name(&o.task)),
        Content::Report(r) => {
            let s = format!("{r:?}");
            format!("Report {}", s.split([' ', '(', '{']).next().unwrap_or(""))
        }
        Content::Command(cmd) => {
            let s = format!("{cmd:?}");
            format!("Command {}", s.split([' ', '{']).next().unwrap_or(""))
        }
        Content::Code(n) => format!("Code {n}"),
    }
}

fn task_name(t: &Task) -> &'static str {
    match t {
        Task::Move { .. } => "Move", Task::Halt => "Halt", Task::Defend { .. } => "Defend",
        Task::SupportByFire { .. } => "SupportByFire", Task::Assault { .. } => "Assault",
        Task::Suppress { .. } => "Suppress", Task::Withdraw { .. } => "Withdraw", Task::Rally { .. } => "Rally",
        Task::Signal { .. } => "Signal", Task::Word { .. } => "Word",
    }
}

/// True if `p` is one of the intended receivers of `msg` (by `msg.to`; the sender is not).
pub fn is_addressee(w: &World, msg: &Message, p: PersonId) -> bool { receivers(w, msg).binary_search(&p).is_ok() }

/// Farthest distance (m) at which `channel` could produce any delivery: open ground, a listener
/// masked only by the ambient level and the bare hearing floor, lowest margin that can still give
/// a reception. None for silent channels.
fn max_acoustic_reach_m(channel: Channel, ambient_db: f64) -> Option<f64> {
    let l1 = source_level_db(channel)?;
    let min_margin = match channel {
        Channel::Whistle => WHISTLE_DETECT_LO_DB.v(),
        _ => VOICE_MARGIN_LO_DB.v() - 3.0,
    };
    let masking = pow_to_db(db_to_pow(ambient_db) + db_to_pow(HEARING_FLOOR_DB.v()));
    Some(voice_reach_m(l1, masking, min_margin))
}

/// Intended receivers (excluding the sender), sorted and deduplicated.
fn receivers(w: &World, msg: &Message) -> Vec<PersonId> {
    let mut v = match msg.to {
        Addressee::Person(p) => vec![p],
        Addressee::Unit(u) => {
            let mut v = Vec::new();
            let mut stack = vec![u];
            let mut seen: Vec<UnitId> = Vec::new();
            while let Some(u) = stack.pop() {
                if seen.contains(&u) || u.0 as usize >= w.units.len() { continue }
                seen.push(u);
                let unit = w.unit(u);
                v.extend(unit.members.iter().copied());
                stack.extend(unit.children.iter().copied());
            }
            v
        }
        // Everyone, either side: the enemy can hear a broadcast shout (and in reality any shout).
        Addressee::All => w.persons.iter().map(|p| p.id).collect(),
    };
    v.retain(|&p| p != msg.sender && (p.0 as usize) < w.persons.len());
    v.sort();
    v.dedup();
    v
}

/// Is `p` carried by an Element (P9: his unit is at Element fidelity, he is not its leader and
/// not detached on an errand)? Such a man perceives nothing man by man: his leader hears for the
/// element, as for shots (rb-senses, INACTIVE persons). He still receives what is addressed to
/// him or his unit (that refines the unit, rb-sim `Sim::deliver`), but overhears nothing else;
/// what he overheard would otherwise pile up unread until the unit refines.
fn carried(w: &World, p: &rb_core::person::Person) -> bool {
    w.unit(p.unit).fidelity != rb_core::org::Fidelity::Entity && p.carrying.is_none() && w.unit_leader(p.unit) != Some(p.id)
}

/// Resolve a finished (`said` = 1) or broken-off (`said` < 1) transmission for every listener.
fn resolve(w: &mut World, msg: Message, eavesdrop: bool, said: f64, out: &mut Vec<Delivery>, masks: &mut [Option<f64>]) {
    let t = w.t;
    let mut msg = msg;
    if said < 1.0 && msg.channel == Channel::Whistle {
        // The blasts already blown are the signal heard.
        let n = whistle_blasts(&msg.content) as f64;
        let k = (n * said + 1e-9).floor() as u8;
        if k == 0 { w.log.push(Event::MsgLost { t, id: msg.id, receiver: None, why: "whistle broken off" }); return }
        msg.content = Content::Code(k);
    }
    let said = if msg.channel == Channel::Whistle { 1.0 } else { said };
    let sender_ok = (msg.sender.0 as usize) < w.persons.len() && w.person(msg.sender).can_act();
    if !sender_ok {
        // Cut off mid-transmission.
        w.log.push(Event::MsgLost { t, id: msg.id, receiver: None, why: "sender down before finishing" });
        return;
    }
    let broadcast = msg.to == Addressee::All;
    let rx = receivers(w, &msg);
    // Overhearing: everyone else within acoustic reach (bounded by the best-case reach).
    let mut over = Vec::new();
    if eavesdrop && !broadcast {
        if let Some(reach) = max_acoustic_reach_m(msg.channel, w.noise.ambient_db) {
            over = w.persons.iter()
                .filter(|p| p.id != msg.sender && p.can_act() && p.pos.dist(msg.origin) <= reach && rx.binary_search(&p.id).is_err() && !carried(w, p))
                .map(|p| p.id).collect();
        }
    }
    let mut results = Vec::with_capacity(rx.len() + over.len());
    for (&r, addressed) in rx.iter().map(|r| (r, true)).chain(over.iter().map(|r| (r, false))) {
        let mut rng = Rng::stream(w.seed, &[tag::COMMS, msg.sender.0 as u64, msg.sequence, r.0 as u64]);
        let o = receive(w, &msg, r, &mut rng, masks);
        results.push((r, addressed, truncate(o, &msg, said, &mut rng)));
    }
    results.sort_by_key(|x| x.0);
    let mut any = false;
    for (r, addressed, o) in results {
        match o {
            Outcome::Got(quality, understood) => {
                any = true;
                w.log.push(Event::MsgReceived { t, id: msg.id, receiver: r, quality, addressed: addressed || broadcast, reply: understood.reply() });
                out.push(Delivery { receiver: r, received: Received { msg: msg.clone(), at: t, quality, understood } });
            }
            // A broadcast is not "lost" on every person on the field; one summary event below.
            Outcome::Lost(why) => if addressed && !broadcast { w.log.push(Event::MsgLost { t, id: msg.id, receiver: Some(r), why }) },
        }
    }
    if broadcast && !any {
        w.log.push(Event::MsgLost { t, id: msg.id, receiver: None, why: "no one in reach" });
    }
}

fn receive(w: &World, msg: &Message, r: PersonId, rng: &mut Rng, masks: &mut [Option<f64>]) -> Outcome {
    let rp = w.person(r);
    if !rp.can_act() { return Outcome::Lost("receiver incapacitated") }
    let sp = w.person(msg.sender);
    let src = msg.origin.with_z(w.ground_at(msg.origin) + sp.posture.eye_height_m());
    let dst = rp.eye(w.ground_at(rp.pos));
    match msg.channel {
        Channel::Voice { .. } | Channel::Whistle => {
            let l1 = source_level_db(msg.channel).unwrap_or(0.0);
            let masking = match masks.get_mut(r.0 as usize) {
                Some(slot) => *slot.get_or_insert_with(|| listener_masking_db(w, r)),
                None => listener_masking_db(w, r),
            };
            // The sight line (the costly part) only matters when the 12 dB of a blocked line can
            // change the outcome: skip it when even the open-ground margin is hopeless, or when
            // even the blocked margin is certain (same outcome either way, exactly).
            let open = open_ground_level_db(l1, src.dist(dst));
            let (m_open, m_blocked) = (open - masking, (open - TERRAIN_BLOCK_DB.v()) - masking);
            let decided = if msg.channel == Channel::Whistle {
                m_open < WHISTLE_DETECT_LO_DB.v() || (((m_blocked - WHISTLE_DETECT_LO_DB.v()) / (WHISTLE_DETECT_HI_DB.v() - WHISTLE_DETECT_LO_DB.v())) >= 1.0 && m_blocked >= 6.0)
            } else {
                m_open <= VOICE_MARGIN_LO_DB.v() - 3.0 || ((m_blocked - VOICE_MARGIN_LO_DB.v()) / (VOICE_MARGIN_HI_DB.v() - VOICE_MARGIN_LO_DB.v())) >= 1.0
            };
            let margin = if decided { m_open } else { acoustic_level_db(w, l1, src, dst) - masking };
            if msg.channel == Channel::Whistle { return whistle(msg, margin, rng) }
            let o = voice(msg, margin, rng);
            if rp.side == msg.sender_side { return o }
            // Language barrier: the enemy gets at most the gist, and only close by.
            match o {
                Outcome::Got(Reception::Clear, _) if src.dist(dst) < ENEMY_UNDERSTAND_M.v() => {
                    let gist = match msg.content {
                        Content::Report(Report::Place(_)) => partial(&msg.content, rng),
                        _ => msg.content.clone(),
                    };
                    Outcome::Got(Reception::Partial, gist)
                }
                Outcome::Got(Reception::Partial, c) if src.dist(dst) < ENEMY_UNDERSTAND_M.v() => Outcome::Got(Reception::Partial, c),
                Outcome::Got(Reception::Garbled, c) => Outcome::Got(Reception::Garbled, c),
                Outcome::Got(..) => Outcome::Got(Reception::Garbled, garble(&msg.content, rng)),
                lost => lost,
            }
        }
        Channel::HandSignal => hand_signal(w, msg, r, src, dst, rng),
        Channel::Runner { .. } => Outcome::Lost("runner not handled by comms"),
        Channel::Radio { net } => radio(w, msg, net, r, rng),
        Channel::Vehicle { platform, phone } => at_vehicle(w, msg, platform, phone, r, rng),
        Channel::Indicate => indicate(w, msg, r, rng),
        Channel::Flare => flare(w, msg, r, dst, rng),
    }
}

/// A signal flare: seen by whoever is within `FLARE_RANGE_M` and has a sight line to the star
/// (`FLARE_HEIGHT_M` over the place it was fired from: a wood's canopy or a crest can hide it),
/// with a chance by where he is looking and how hard he is pinned; its colour now and then
/// mistaken. Friend and enemy see it alike (the enemy does not know its meaning).
fn flare(w: &World, msg: &Message, r: PersonId, dst: V3, rng: &mut Rng) -> Outcome {
    let rp = w.person(r);
    let d = msg.origin.dist(rp.pos);
    if d > FLARE_RANGE_M.v() { return Outcome::Lost("flare too far") }
    let star = msg.origin.with_z(w.ground_at(msg.origin) + FLARE_HEIGHT_M.v());
    let sight = w.terrain.sight(dst, star);
    if sight.blocked { return Outcome::Lost("flare hidden") }
    let bearing = (msg.origin - rp.pos).angle();
    let facing = angle_diff(bearing, rp.facing).abs() <= std::f64::consts::FRAC_PI_2;
    let mut p = if facing { FLARE_P_FACING.v() } else { FLARE_P_AWAY.v() };
    p *= sight.transmittance.clamp(0.0, 1.0) * w.smoke_transmittance(dst, star).clamp(0.0, 1.0) * rp.body.capacities.vision.clamp(0.0, 1.0);
    if rp.nerve.suppression > 1.0 { p *= FLARE_SUPPRESSED_FACTOR.v(); }
    if !rng.chance(p) { return Outcome::Lost("flare not seen") }
    match msg.content {
        Content::Code(c) if rng.chance(FLARE_MISREAD.v()) => Outcome::Got(Reception::Garbled, Content::Code(c.wrapping_add(1))),
        Content::Code(_) => Outcome::Got(Reception::Clear, msg.content.clone()),
        _ => Outcome::Got(Reception::Garbled, Content::Code(0)),
    }
}

/// Does `r` have a set on `net`: his own, or (the tank net) the vehicle he is in?
fn on_net(w: &World, r: PersonId, net: rb_core::c2::Net) -> bool {
    let p = w.person(r);
    p.kit.radio == Some(net) || (net == rb_core::c2::Net::Tank && w.aboard_of(r).is_some_and(|a| !w.platforms[a.platform.0 as usize].destroyed))
}

/// A voice message on a radio net (docs/15): received by the men with a set on the net within
/// its range; a tank crew gets an infantry set's message only rarely (`RADIO_P_CROSS_NET`).
/// Never by the enemy (other nets, other language, codes).
fn radio(w: &World, msg: &Message, net: rb_core::c2::Net, r: PersonId, rng: &mut Rng) -> Outcome {
    use rb_core::c2::Net;
    let rp = w.person(r);
    if rp.side != msg.sender_side { return Outcome::Lost("not on our nets") }
    let cross = !on_net(w, r, net);
    if cross && !(net == Net::Infantry && on_net(w, r, Net::Tank)) { return Outcome::Lost("no set on the net") }
    let (range, p) = match net { Net::Tank => (RADIO_TANK_RANGE_M.v(), RADIO_P_CLEAR_TANK.v()), Net::Infantry => (RADIO_INFANTRY_RANGE_M.v(), RADIO_P_CLEAR_INFANTRY.v()) };
    let d = msg.origin.dist(rp.pos);
    let fall = (1.0 - (d - range) / (0.5 * range)).clamp(0.0, 1.0);
    let p = p * fall * if cross { RADIO_P_CROSS_NET.v() } else { 1.0 };
    let u = rng.f64();
    if u < p { Outcome::Got(Reception::Clear, msg.content.clone()) }
    else if u < p + 0.5 * (1.0 - p) * fall { Outcome::Got(Reception::Partial, partial(&msg.content, rng)) }
    else { Outcome::Lost(if fall < 1.0 { "out of radio range" } else { "radio: not got through" }) }
}

/// At the vehicle: its telephone, or a man on the hull. Only the crew of `platform` receive it.
fn at_vehicle(w: &World, msg: &Message, platform: rb_core::platform::PlatformId, phone: bool, r: PersonId, rng: &mut Rng) -> Outcome {
    let Some(a) = w.aboard_of(r).filter(|a| a.platform == platform) else { return Outcome::Lost("not of that crew") };
    let p = if phone { PHONE_P_CLEAR.v() } else if w.head_out(w.person(r), a) { HULL_P_CLEAR_OPEN.v() } else { HULL_P_CLEAR_SHUT.v() };
    let u = rng.f64();
    if u < p { Outcome::Got(Reception::Clear, msg.content.clone()) }
    else if u < p + 0.6 * (1.0 - p) { Outcome::Got(Reception::Partial, partial(&msg.content, rng)) }
    else { Outcome::Got(Reception::Garbled, Content::Command(Command::OnMe)) }
}

/// Tracer (or smoke) on a target: the addressee picks it out if he can see the target point
/// within `INDICATE_MAX_M`, better on foot or with his head out than through periscopes.
/// Only a target report (contact, armour) can be shown this way.
fn indicate(w: &World, msg: &Message, r: PersonId, rng: &mut Rng) -> Outcome {
    let at = match msg.content { Content::Report(Report::Contact { at, .. }) | Content::Report(Report::Armour { at, .. }) => at, _ => return Outcome::Lost("nothing to show") };
    let rp = w.person(r);
    if rp.side != msg.sender_side { return Outcome::Lost("enemy") }
    if at.dist(rp.pos) > INDICATE_MAX_M.v() { return Outcome::Lost("too far to pick out the tracer") }
    let eye = rp.eye(w.body_base(rp));
    let tgt = at.with_z(w.ground_at(at) + 0.5);
    let sight = w.terrain.sight(eye, tgt);
    if sight.blocked { return Outcome::Lost("target not in view") }
    let buttoned = w.aboard_of(r).is_some_and(|a| !w.head_out(rp, a));
    let p = if buttoned { INDICATE_P_BUTTONED.v() } else { INDICATE_P_HEAD_OUT.v() } * sight.transmittance.clamp(0.0, 1.0) * w.smoke_transmittance(eye, tgt).clamp(0.0, 1.0);
    if rng.chance(p) { Outcome::Got(Reception::Clear, msg.content.clone()) } else { Outcome::Lost("tracer not picked out") }
}

/// Level at the listener's head, dB SPL.
fn acoustic_level_db(w: &World, l1: f64, src: V3, dst: V3) -> f64 {
    let mut l = open_ground_level_db(l1, src.dist(dst));
    if w.terrain.sight(src, dst).blocked { l -= TERRAIN_BLOCK_DB.v(); }
    l
}

/// Effective masking at the listener: noise field plus his own hearing floor, dB.
fn listener_masking_db(w: &World, r: PersonId) -> f64 {
    let p = w.person(r);
    let noise = speech_masking_db(&w.noise, p.pos, w.t);
    let hearing = p.body.capacities.hearing.clamp(0.0, 1.0);
    let floor = HEARING_FLOOR_DB.v() + p.body.hearing_shift_db.max(0.0) + (1.0 - hearing) * HEARING_LOSS_DB_AT_ZERO_CAPACITY.v();
    pow_to_db(db_to_pow(noise) + db_to_pow(floor))
}

fn voice(msg: &Message, margin: f64, rng: &mut Rng) -> Outcome {
    let (lo, hi) = (VOICE_MARGIN_LO_DB.v(), VOICE_MARGIN_HI_DB.v());
    let s = ((margin - lo) / (hi - lo)).clamp(0.0, 1.0);
    let mut p_clear = s * s;
    if matches!(msg.content, Content::Order(_)) { p_clear *= p_clear; } // a full order has many more words to lose
    let p_heard = ((margin - lo + 3.0) / (hi - lo)).clamp(0.0, 1.0).max(p_clear);
    let u = rng.f64();
    if u < p_clear { return Outcome::Got(Reception::Clear, msg.content.clone()) }
    if u >= p_heard { return Outcome::Lost("masked by noise") }
    if rng.chance(s) {
        Outcome::Got(Reception::Partial, partial(&msg.content, rng))
    } else {
        Outcome::Got(Reception::Garbled, garble(&msg.content, rng))
    }
}

fn whistle(msg: &Message, margin: f64, rng: &mut Rng) -> Outcome {
    let (lo, hi) = (WHISTLE_DETECT_LO_DB.v(), WHISTLE_DETECT_HI_DB.v());
    let p_detect = ((margin - lo) / (hi - lo)).clamp(0.0, 1.0);
    if !rng.chance(p_detect) { return Outcome::Lost("whistle not heard") }
    let n = match msg.content {
        Content::Code(n) => n.max(1),
        // A whistle carries only codes: the kernel should translate commands through the signal
        // plan first. Anything else is heard as a blast of unknown meaning (code 0).
        _ => return Outcome::Got(Reception::Garbled, Content::Code(0)),
    };
    let p_miscount = WHISTLE_MISCOUNT_BASE.v() + WHISTLE_MISCOUNT_LOW_SNR.v() * ((6.0 - margin) / (6.0 - lo)).clamp(0.0, 1.0);
    if rng.chance(p_miscount) {
        let wrong = if n == 1 || rng.chance(0.5) { n.saturating_add(1) } else { n - 1 };
        Outcome::Got(Reception::Garbled, Content::Code(wrong))
    } else {
        Outcome::Got(Reception::Clear, Content::Code(n))
    }
}

fn hand_signal(w: &World, msg: &Message, r: PersonId, src: V3, dst: V3, rng: &mut Rng) -> Outcome {
    let rp = w.person(r);
    let d = msg.origin.dist(rp.pos);
    if d > HAND_MAX_RANGE_M.v() { return Outcome::Lost("too far for hand signal") }
    let sight = w.terrain.sight(dst, src);
    if sight.blocked { return Outcome::Lost("no line of sight") }
    let bearing = (msg.origin - rp.pos).angle();
    let facing_ok = angle_diff(bearing, rp.facing).abs() <= HAND_FACING_HALF_ANGLE.v();
    let p_att = match rp.watch {
        _ if facing_ok => HAND_P_ATTENDING.v(),
        Some((c, half)) if angle_diff(bearing, c).abs() <= half => HAND_P_ATTENDING.v(),
        Some(_) => HAND_P_AWAY.v(),
        None => HAND_P_SCANNING.v(),
    };
    let smoke = w.smoke_transmittance(dst, src).clamp(0.0, 1.0);
    let mut p = p_att * sight.transmittance.clamp(0.0, 1.0) * smoke * rp.body.capacities.vision.clamp(0.0, 1.0);
    if rp.nerve.suppression > 1.0 { p *= HAND_SUPPRESSED_FACTOR.v(); }
    if !rng.chance(p) { return Outcome::Lost("signal not seen") }
    match msg.content {
        Content::Command(c) => {
            if rng.chance(HAND_MISREAD.v()) { Outcome::Got(Reception::Garbled, Content::Command(confuse_command(c, rng))) }
            else { Outcome::Got(Reception::Clear, msg.content.clone()) }
        }
        // Arm-waving that is not a drill signal reads at best as "attention, come here".
        _ => Outcome::Got(Reception::Garbled, Content::Command(Command::OnMe)),
    }
}

// ------------------------------------------------------------------------------------------------
// Loss of detail.
// ------------------------------------------------------------------------------------------------

/// Partial reception: the gist arrives, one detail does not.
/// * Order: one of — trigger lost (heard the task, missed "on my signal": executes Now);
///   fire control lost (fire_at_will reverts to false, the conservative default: hold fire unless
///   fired upon); or a location misheard (positions displaced, 1 sd 20 m).
/// * Contact report: position displaced (1 sd 30 m). Enemy bearing: ±0.3 rad (1 sd).
/// * For a place report, the listener misses the witness and observation time.
/// * Other short content is kept as sent.
fn partial(c: &Content, rng: &mut Rng) -> Content {
    match c {
        Content::Order(o) => {
            let mut o = o.clone();
            let trigger_lost = o.trigger != Trigger::Now;
            let k = rng.below(if trigger_lost { 3 } else { 2 });
            match (k, trigger_lost) {
                (0, _) if o.fire_at_will => o.fire_at_will = false,
                (0, _) | (1, _) => jitter_task(&mut o.task, 20.0, rng),
                _ => o.trigger = Trigger::Now,
            }
            Content::Order(o)
        }
        Content::Report(Report::Contact { at, err_m, count, side, observed_at }) => Content::Report(Report::Contact {
            at: jitter(*at, 30.0, rng), err_m: *err_m, count: *count, side: *side, observed_at: *observed_at,
        }),
        Content::Report(Report::Armour { key, at, observed_at }) => Content::Report(Report::Armour {
            key: *key, at: jitter(*at, 30.0, rng), observed_at: *observed_at,
        }),
        Content::Report(Report::Formation(mark)) => {
            let mut mark = *mark;
            mark.pos = jitter(mark.pos, 30.0, rng);
            mark.err_m = mark.err_m.hypot(30.0 * std::f64::consts::SQRT_2);
            mark.size = rb_core::belief::ApparentSize::Unclear;
            mark.motion = rb_core::ports::RelDir::None;
            Content::Report(Report::Formation(mark))
        }
        Content::Report(Report::Place(claim)) => {
            Content::Report(Report::Place(rb_core::belief::places::PlaceClaim { source: None, ..*claim }))
        }
        Content::Command(Command::Enemy { bearing }) => Content::Command(Command::Enemy { bearing: bearing + rng.gauss(0.0, 0.3) }),
        // "Grenade!" heard, the throw half seen: where it goes is known roughly (1 sd 5 m).
        Content::Command(Command::Grenade { at }) => Content::Command(Command::Grenade { at: jitter(*at, 5.0, rng) }),
        // A warning of an enemy grenade half heard: "grenade" and roughly where the shouter is.
        Content::Command(Command::Incoming { at }) => Content::Command(Command::Incoming { at: jitter(*at, 5.0, rng) }),
        other => other.clone(),
    }
}

/// Garbled reception: understood as a different, plausible message.
/// * Order: the task becomes a plausible confusion (see `confuse_task`), positions displaced
///   (1 sd 50 m), trigger lost half the time, fire control flipped 30 % of the time.
/// * Command: a plausible confusion ("cease fire" heard as "fire", etc.).
/// * Report: numbers and positions corrupted. Code: off by one.
fn garble(c: &Content, rng: &mut Rng) -> Content {
    match c {
        Content::Order(o) => {
            let mut o: Order = o.clone();
            o.task = confuse_task(&o.task, rng);
            jitter_task(&mut o.task, 50.0, rng);
            if rng.chance(0.5) { o.trigger = Trigger::Now; }
            if rng.chance(0.3) { o.fire_at_will = !o.fire_at_will; }
            Content::Order(o)
        }
        Content::Command(cmd) => Content::Command(confuse_command(*cmd, rng)),
        Content::Report(r) => Content::Report(match r {
            Report::Contact { at, err_m, count, side, observed_at } => Report::Contact {
                at: jitter(*at, 80.0, rng), err_m: *err_m,
                count: if rng.chance(0.5) { count + 1 } else { count.saturating_sub(1).max(1) },
                side: *side, observed_at: *observed_at,
            },
            // The site was recognizable but neither the description nor its source survived.
            Report::Place(claim) => Report::Place(rb_core::belief::places::PlaceClaim {
                at: claim.at, state: rb_core::belief::places::PlaceState::Unclear, source: None,
            }),
            Report::Position { at } => Report::Position { at: jitter(*at, 80.0, rng) },
            Report::Casualties { wounded, killed } => Report::Casualties { wounded: *killed, killed: *wounded },
            Report::Ammo { .. } => Report::Ammo { fraction: rng.f64() },
            Report::InPosition => Report::Complete,
            Report::Complete => Report::InPosition,
            Report::Ack(id) | Report::Unable(id) => Report::SayAgain(*id),
            other => other.clone(),
        }),
        Content::Code(n) => Content::Code(if *n <= 1 || rng.chance(0.5) { n.saturating_add(1) } else { n - 1 }),
    }
}

/// Plausible confusions between drill commands (similar sound or similar arm movement).
fn confuse_command(c: Command, rng: &mut Rng) -> Command {
    match c {
        Command::OpenFire => Command::CeaseFire,
        Command::CeaseFire => if rng.chance(0.5) { Command::OpenFire } else { Command::ShiftFire },
        Command::ShiftFire => Command::CeaseFire,
        Command::Advance => Command::FallBack,
        Command::FallBack => Command::Advance,
        Command::GetDown => Command::FollowMe,
        Command::FollowMe => Command::GetDown,
        Command::Rally => Command::OnMe,
        Command::OnMe => Command::Rally,
        // A shout of "grenade!" half heard still reads as "get down!".
        Command::Grenade { .. } | Command::Incoming { .. } => Command::GetDown,
        // Arm signals for formations read as another formation; halt and forward as each other.
        Command::Formation(f) => Command::Formation(match f { Formation::Column | Formation::File => Formation::Wedge, Formation::Wedge => Formation::Line, _ => Formation::Wedge }),
        Command::Halt => Command::Forward,
        Command::Forward => Command::Halt,
        // "slow" and "rapid" misheard for each other
        Command::FireRate(r) => Command::FireRate(match r { rb_core::c2::FireRate::Slow => rb_core::c2::FireRate::Rapid, rb_core::c2::FireRate::Rapid => rb_core::c2::FireRate::Slow }),
        // a range misheard: no confusion is modelled (none sourced); it is heard as said
        Command::Sight(m) => Command::Sight(m),
        // Left/right confusion: the bearing is mirrored to the other side by a quarter turn.
        Command::Enemy { bearing } => Command::Enemy { bearing: bearing + if rng.chance(0.5) { 1.0 } else { -1.0 } * std::f64::consts::FRAC_PI_2 },
    }
}

/// Plausible confusions between tasks, keeping the place named.
fn confuse_task(t: &Task, rng: &mut Rng) -> Task {
    match t {
        Task::Move { to, .. } => if rng.chance(0.5) { Task::Withdraw { to: *to } } else { Task::Assault { obj: *to } },
        Task::Halt => Task::Halt,
        Task::Defend { pos, facing } => Task::SupportByFire { pos: *pos, target: *pos + V2::from_angle(*facing) * 200.0 },
        Task::SupportByFire { target, .. } => Task::Assault { obj: *target },
        Task::Assault { obj } => Task::Suppress { target: *obj },
        Task::Suppress { target } => Task::Assault { obj: *target },
        Task::Withdraw { to } => Task::Rally { at: *to },
        Task::Rally { at } => Task::Withdraw { to: *at },
        Task::Signal { cmd } => Task::Signal { cmd: *cmd },
        Task::Word { word } => Task::Word { word },
    }
}

fn jitter(p: V2, sd: f64, rng: &mut Rng) -> V2 { V2::new(p.x + rng.gauss(0.0, sd), p.y + rng.gauss(0.0, sd)) }

fn jitter_task(t: &mut Task, sd: f64, rng: &mut Rng) {
    match t {
        Task::Move { to, .. } | Task::Withdraw { to } => *to = jitter(*to, sd, rng),
        Task::Defend { pos, .. } => *pos = jitter(*pos, sd, rng),
        Task::SupportByFire { pos, target } => { *pos = jitter(*pos, sd, rng); *target = jitter(*target, sd, rng); }
        Task::Assault { obj } => *obj = jitter(*obj, sd, rng),
        Task::Suppress { target } => *target = jitter(*target, sd, rng),
        Task::Rally { at } => *at = jitter(*at, sd, rng),
        Task::Halt | Task::Signal { .. } | Task::Word { .. } => {}
    }
}

#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod tests;
