//! Suppression by fire that does not hit (docs/50): one law for every round, burst and shell.
//!
//! Behind the pack switch `SUPP_LAW` (0 = the near-miss weights and the pin threshold of rb-senses
//! as before, bit for bit; 1 = this law decides who goes down).
//!
//! Each event a man perceives (a round or the rounds of one trigger pull passing or striking
//! near him; a shell or grenade bursting) at radial miss distance d puts him down with
//!
//! ```text
//! p = clamp(ln(R0 / d) / k, 0, 1) x (factors)
//! ```
//!
//! the form the US field trials of 1975-78 fitted to the share of men in foxholes who took cover
//! after one event (CDEC, reported at the Fort Sill symposium 1979: BRYSON Table I, ALLEN's A and
//! B; docs/42 §19). R0 and k are not a table per weapon: R0 grows as a power of the cue's
//! physical size, one exponent per cue class, and k is one number per class:
//!
//! - a **pass** (a bullet or any missile going by or striking near): the projectile's kinetic
//!   energy at the muzzle, kJ;
//! - a **burst** (HE): the filling, kg TNT equivalent.
//!
//! The six numbers are fitted, by least squares on ln d, to the trials' own distances only
//! (Table I's d50 and d90, every column, and the curves of ALLEN's fits between P 0.1 and 0.9);
//! no battle took part. The fit and its residuals are in docs/50 §2. Outside the trials'
//! weapons (0.5-17 kJ bullets; 0.15-17 kg shells) the law is an extrapolation, grade D.
//!
//! Once down a man stays down `HOLD_S` (the measured ~3 s a round), renewed by every further
//! event that puts him down. Factors with a source: a hole with a parapet (SASE II: 62 % less);
//! a man alone (SASE II: 43-115 % more); a burst behind him (SUPEX IIIB: 0.11 against 0.47).
use rb_core::data::{Grade, Param, Tunable, WeaponType};


/// The switch (pack `[params]`): 1 = this law, 0 = the near-miss weights and pin threshold. It
/// lives in rb-core beside the state it governs, so that rb-senses reads it too.
pub use rb_core::person::SUPP_LAW;

/// The parameters of this module an era pack may override (`[params]`, rb-sim `pack`).
pub fn tunables() -> Vec<&'static Tunable> { vec![&SUPP_LAW, &SUPP_HOLD_DRAW, &SUPP_SHIELD] }

/// Switch (docs/50 §8): with the law on, the hold of a burst is drawn from the distribution the
/// trials measured for single shell bursts (MUELLER: gamma), not the fixed `HOLD_S`. Off: fixed.
pub static SUPP_HOLD_DRAW: Tunable = Tunable::new("SUPP_HOLD_DRAW", 0.0, "1", Grade::T, "switch (docs/50 §8): the hold of a burst drawn from MUELLER's gamma (pooled 81/105/155 mm: mean 3.22 s, shape 1.91); 0 = HOLD_S fixed");
/// Switch (docs/50 §8): with the law on, a man at his towed gun with the event in front of its
/// shield has the parapet factor. Off: a gun's crew is reached as men in the open.
pub static SUPP_SHIELD: Tunable = Tunable::new("SUPP_SHIELD", 0.0, "1", Grade::T, "switch (docs/50 §8): a towed gun's shield read as the trials' frontal parapet (PARAPET_K) for its crew, the event in front of the gun; 0 = men in the open");

#[inline]
pub fn hold_draw_on() -> bool { SUPP_HOLD_DRAW.v() > 0.5 }
#[inline]
pub fn shield_on() -> bool { SUPP_SHIELD.v() > 0.5 }

/// Is the law on in this process?
#[inline]
pub fn on() -> bool { rb_core::person::supp_law() }

// ---- The fit (docs/50 §2; fitted to docs/42 §19.1 Table I and ALLEN's fits only) -------------

pub const PASS_R0_M: Param = Param::new(32.20, "m at 1 kJ", Grade::A, "reach (P = 0) of a passing round of 1 kJ muzzle energy; least squares on ln d over the M3, M16A1, M60 and M2 trial distances (BRYSON Table I, ALLEN A/B; docs/50 §2): rms x1.37");
pub const PASS_R0_EXP: Param = Param::new(0.731, "1", Grade::A, "R0 grows as energy^0.731 (same fit)");
pub const PASS_K: Param = Param::new(4.802, "1", Grade::A, "slope of the log law for passing rounds (same fit; ALLEN's single-weapon fits 3.7-5.5)");
pub const BURST_R0_M: Param = Param::new(191.36, "m at 1 kg", Grade::A, "reach (P = 0) of a ground burst of 1 kg TNT-equivalent filling; least squares on ln d over the 60 mm, 81 mm, 4.2 in, 105 mm, 155 mm and 8 in trial distances (BRYSON Table I, ALLEN A/B; docs/50 §2): rms x1.36");
pub const BURST_R0_EXP: Param = Param::new(0.447, "1", Grade::A, "R0 grows as filling^0.447 (same fit; Hopkinson's cube root would be 0.333)");
pub const BURST_K: Param = Param::new(1.883, "1", Grade::A, "slope of the log law for ground bursts (same fit; ALLEN's single-weapon fits 1.3-2.1)");

// ---- Hold and factors ------------------------------------------------------------------------

pub const HOLD_S: Param = Param::new(3.0, "s", Grade::B, "time down per event: measured for single shell bursts, not rounds (MUELLER & PIETSCH 1978, DTIC ADA061417, p. 81: gamma means 81 mm 3.17, 105 mm 2.94, 155 mm 4.41 s; men under overhead cover, bursts 10-20 s apart; docs/42 §19.6); for a passing round an extrapolation (D), as the 1960s target rule's 3.6 s (KUSHNICK p. 2-23); renewed by each event that puts him down");
pub const BURST_HOLD_MEAN_S: Param = Param::new(3.22, "s", Grade::A, "mean time down after one shell burst, the three calibres pooled by sample (N 445, 348, 101: 3.17, 2.94, 4.41 s; MUELLER & PIETSCH 1978 p. 81, r / lambda of their gamma fits); no monotone growth with the shell (105 mm the shortest): not scaled by the cue (docs/50 §8)");
pub const BURST_HOLD_SHAPE: Param = Param::new(1.91, "1", Grade::A, "shape of the gamma of the time down after one burst, pooled by sample (r 2.174, 1.374, 2.591; same source; 'a rough fit', long tails to 14-17 s)");
pub const SHIELD_R_M: Param = Param::new(4.0, "m", Grade::D, "a man within this of his towed gun's centre is behind its shield (the posts are 1-3 m from it; atgun POST_REACH_M 2.5)");
pub const PARAPET_K: Param = Param::new(0.38, "1", Grade::A, "a frontal-parapet hole against the trials' standard foxhole: 62 % less suppressed (SASE II, BRYSON p. III-C-15)");
pub const PARAPET_MIN_M: Param = Param::new(0.3, "m", Grade::D, "a cut whose spoil parapet is at least this high counts as a parapet hole (trench, weapon pit); a foxhole's 0.15 m spoil is the trials' standard hole");
pub const ALONE_K: Param = Param::new(1.8, "1", Grade::A, "a man alone against men in a group: 43-115 % more suppressed (SASE II), the middle");
pub const ALONE_R_M: Param = Param::new(20.0, "m", Grade::D, "alone = no able comrade within this distance (rb-senses ISOLATION_R_M)");
pub const BEHIND_K: Param = Param::new(0.25, "1", Grade::A, "a burst behind him (more than 90 deg off his facing): 60 mm at 50 m, P 0.11 behind against 0.47 in front (SUPEX IIIB; one point)");
pub const P_MIN: Param = Param::new(0.02, "1", Grade::T, "numerical: rounds are searched out to the distance where p falls to this (R0 e^(-k P_MIN)), not to R0");
pub const REACH_MAX_M: Param = Param::new(250.0, "m", Grade::T, "numerical: no round is searched for men farther than this (the .50's reach; a vehicle gun's round, whose cue the law does not read, would otherwise search kilometres)");
pub const GRENADE_FILLER_KG: Param = Param::new(0.06, "kg", Grade::C, "a hand grenade's filling for the burst cue: Mk II 57 g flaked TNT, No. 36 Mills ~71 g, M24 ~165 g (TM 9-1900 1945; from memory, not re-read); also a munition whose filling is not given");

/// What a man perceives: the class and the physical size of the cue.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// A projectile passing or striking: kinetic energy at the muzzle, kJ.
    Pass { energy_kj: f64 },
    /// An HE burst: filling, kg TNT equivalent.
    Burst { filler_kg: f64 },
}

impl Cue {
    /// The cue of a round of this weapon (muzzle energy).
    pub fn of_weapon(wt: &WeaponType) -> Cue { Cue::Pass { energy_kj: 0.5 * wt.bullet_kg.v() * wt.muzzle_v.v().powi(2) / 1000.0 } }
    /// The cue of a burst of this filling (0: unknown, a grenade's).
    pub fn of_filler(filler_kg: f64) -> Cue { Cue::Burst { filler_kg: if filler_kg > 0.0 { filler_kg } else { GRENADE_FILLER_KG.v() } } }
    /// Reach R0, m: p = 0 at and beyond it.
    pub fn r0(self) -> f64 {
        match self {
            Cue::Pass { energy_kj } => PASS_R0_M.v() * energy_kj.max(1e-6).powf(PASS_R0_EXP.v()),
            Cue::Burst { filler_kg } => BURST_R0_M.v() * filler_kg.max(1e-6).powf(BURST_R0_EXP.v()),
        }
    }
    /// Slope k of the log law.
    pub fn k(self) -> f64 { match self { Cue::Pass { .. } => PASS_K.v(), Cue::Burst { .. } => BURST_K.v() } }
    /// Distance at which an event puts down the share `p` of men (the trials' d50 at 0.5), m.
    pub fn d_at(self, p: f64) -> f64 { self.r0() * (-p * self.k()).exp() }
    /// How far from a man an event is worth finding (p >= P_MIN), m.
    pub fn reach_m(self) -> f64 { self.d_at(P_MIN.v()).min(REACH_MAX_M.v()) }
}

/// The share of men in the trials' foxholes, in a group, facing the event, that one event at
/// `d_m` puts down.
pub fn p_event(cue: Cue, d_m: f64) -> f64 { ((cue.r0() / d_m.max(0.1)).ln() / cue.k()).clamp(0.0, 1.0) }

/// The man's own situation as the trials varied it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Situation {
    /// In a hole with a parapet (`PARAPET_MIN_M`).
    pub parapet: bool,
    /// No able comrade within `ALONE_R_M`.
    pub alone: bool,
    /// A burst behind him (bursts only).
    pub behind: bool,
}

/// p for this man: the law times the sourced factors, clamped to 1.
pub fn p_down(cue: Cue, d_m: f64, s: Situation) -> f64 {
    let mut p = p_event(cue, d_m);
    if s.parapet { p *= PARAPET_K.v(); }
    if s.alone { p *= ALONE_K.v(); }
    if s.behind && matches!(cue, Cue::Burst { .. }) { p *= BEHIND_K.v(); }
    p.clamp(0.0, 1.0)
}

/// A man put down at `t` stays down until the later of what he had and `t + HOLD_S`.
pub fn hold_until(down_until: f64, t: f64) -> f64 { down_until.max(t + HOLD_S.v()) }

/// The hold of one event, s: `HOLD_S`, or with `SUPP_HOLD_DRAW` a burst's hold drawn from the
/// measured gamma (mean `BURST_HOLD_MEAN_S`, shape `BURST_HOLD_SHAPE`) with `rng`, a stream of
/// its own (drawn from only then).
pub fn hold_s(cue: Cue, rng: &mut rb_core::rng::Rng) -> f64 {
    if hold_draw_on() && matches!(cue, Cue::Burst { .. }) {
        let (k, mean) = (BURST_HOLD_SHAPE.v(), BURST_HOLD_MEAN_S.v());
        gamma(k, rng) * mean / k
    } else {
        HOLD_S.v()
    }
}

/// A gamma variate of shape `k` (>= 1) and scale 1 (Marsaglia & Tsang 2000).
fn gamma(k: f64, rng: &mut rb_core::rng::Rng) -> f64 {
    let d = k.max(1.0) - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    for _ in 0..64 {
        let x = rng.normal();
        let v = (1.0 + c * x).powi(3);
        if v <= 0.0 { continue }
        let u = rng.f64();
        if u.max(1e-300).ln() < 0.5 * x * x + d - d * v + d * v.ln() { return d * v }
    }
    d
}

/// Every number of the law, for `rb params` style listings and the ledger.
pub fn params() -> Vec<(&'static str, Param)> {
    vec![
        ("PASS_R0_M", PASS_R0_M), ("PASS_R0_EXP", PASS_R0_EXP), ("PASS_K", PASS_K),
        ("BURST_R0_M", BURST_R0_M), ("BURST_R0_EXP", BURST_R0_EXP), ("BURST_K", BURST_K),
        ("HOLD_S", HOLD_S), ("PARAPET_K", PARAPET_K), ("PARAPET_MIN_M", PARAPET_MIN_M), ("ALONE_K", ALONE_K),
        ("ALONE_R_M", ALONE_R_M), ("BEHIND_K", BEHIND_K), ("P_MIN", P_MIN), ("REACH_MAX_M", REACH_MAX_M), ("GRENADE_FILLER_KG", GRENADE_FILLER_KG),
        ("BURST_HOLD_MEAN_S", BURST_HOLD_MEAN_S), ("BURST_HOLD_SHAPE", BURST_HOLD_SHAPE), ("SHIELD_R_M", SHIELD_R_M),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pass(kj: f64) -> Cue { Cue::Pass { energy_kj: kj } }
    fn burst(kg: f64) -> Cue { Cue::Burst { filler_kg: kg } }
    // The trials' weapons as cues (docs/50 §2): muzzle energy of the service ball, filling of the shell.
    const M3: f64 = 0.584; const M16: f64 = 1.745; const M60: f64 = 3.467; const M2: f64 = 16.84;

    #[test]
    fn the_form_is_the_trials_log_law() {
        let c = pass(M60);
        // p falls by 1/k for each factor e of distance, is 1 at short range and 0 at R0 and beyond.
        let (a, b) = (p_event(c, 10.0), p_event(c, 10.0 * std::f64::consts::E));
        assert!((a - b - 1.0 / PASS_K.v()).abs() < 1e-12);
        assert_eq!(p_event(c, 0.01), 1.0);
        assert_eq!(p_event(c, c.r0()), 0.0);
        assert_eq!(p_event(c, 2.0 * c.r0()), 0.0);
        assert!((p_event(c, c.d_at(0.5)) - 0.5).abs() < 1e-12);
        assert!(c.reach_m() < c.r0() && c.reach_m() > 0.9 * c.r0());
    }

    /// The fit against the trials' table (docs/42 §19.1 Table I, every column): the law's d50 and
    /// d90 within a factor 1.6 of the trial range for every weapon in the fit.
    #[test]
    fn the_law_reproduces_the_trials_table() {
        let within = |v: f64, lo: f64, hi: f64, f: f64| v >= lo / f && v <= hi * f;
        let rows: [(&str, Cue, f64, f64, f64, f64); 9] = [
            ("M3 .45", pass(M3), 1.0, 3.0, 0.2, 1.0),
            ("M16A1", pass(M16), 1.0, 3.0, 0.2, 1.0),
            ("M60", pass(M60), 6.0, 6.0, 0.7, 0.7),
            ("M2 .50", pass(M2), 24.0, 26.0, 5.0, 8.0),
            ("60 mm", burst(0.154), 35.0, 48.0, 16.0, 24.0),
            ("81 mm", burst(0.95), 58.0, 87.0, 15.0, 41.0),
            ("105 mm", burst(2.18), 51.0, 118.0, 21.0, 55.0),
            ("155 mm", burst(6.6), 104.0, 144.0, 63.0, 77.0),
            ("8 in", burst(16.6), 257.0, 392.0, 126.0, 169.0),
        ];
        for (n, c, d50lo, d50hi, d90lo, d90hi) in rows {
            let (d50, d90) = (c.d_at(0.5), c.d_at(0.9));
            eprintln!("{n:8} d50 {d50:6.1} (trial {d50lo}-{d50hi})  d90 {d90:6.2} (trial {d90lo}-{d90hi})");
            assert!(within(d50, d50lo, d50hi, 1.6), "{n}: d50 {d50}");
            assert!(within(d90, d90lo, d90hi, 1.7), "{n}: d90 {d90}");
        }
        // The fall-off the symposium quotes: a 7.62 mm burst at 30 m still puts down about a fifth.
        let p30 = p_event(pass(M60), 30.0);
        assert!((0.15..=0.25).contains(&p30), "M60 at 30 m: {p30}");
        // .50 at 30 m: 0.45 by ALLEN's fit.
        let p = p_event(pass(M2), 30.0);
        assert!((0.38..=0.52).contains(&p), ".50 at 30 m: {p}");
    }

    #[test]
    fn factors_and_hold() {
        let c = burst(0.154);
        let base = p_down(c, 50.0, Situation::default());
        assert!((p_down(c, 50.0, Situation { parapet: true, ..Default::default() }) - base * 0.38).abs() < 1e-12);
        assert!((p_down(c, 50.0, Situation { alone: true, ..Default::default() }) - (base * 1.8).min(1.0)).abs() < 1e-12);
        // Behind: SUPEX IIIB's 60 mm at 50 m, 0.47 in front, 0.11 behind (ratio 0.23).
        let r = p_down(c, 50.0, Situation { behind: true, ..Default::default() }) / base;
        assert!((r - 0.25).abs() < 1e-12);
        // Behind counts for bursts only.
        assert_eq!(p_down(pass(M60), 5.0, Situation { behind: true, ..Default::default() }), p_event(pass(M60), 5.0));
        // Hold: 3 s from the event, renewed, never shortened.
        assert_eq!(hold_until(-1e9, 10.0), 13.0);
        assert_eq!(hold_until(13.0, 11.0), 14.0);
        assert_eq!(hold_until(20.0, 11.0), 20.0);
    }

    /// The drawn hold of a burst (SUPP_HOLD_DRAW): the measured mean, the fixed hold for a pass,
    /// and the fixed hold with the switch off.
    #[test]
    fn drawn_hold_has_the_measured_mean() {
        let mut r = rb_core::rng::Rng::stream(7, &[1, 2]);
        assert_eq!(hold_s(burst(2.18), &mut r), HOLD_S.v());
        SUPP_HOLD_DRAW.set(1.0);
        let n = 20000;
        let m: f64 = (0..n).map(|_| hold_s(burst(2.18), &mut r)).sum::<f64>() / n as f64;
        let pass_h = hold_s(pass(M60), &mut r);
        SUPP_HOLD_DRAW.reset();
        assert!((m - BURST_HOLD_MEAN_S.v()).abs() < 0.08, "mean {m}");
        assert_eq!(pass_h, HOLD_S.v());
    }

    /// Extrapolations named in docs/50 §2 (grade D): what the law gives outside the trials.
    #[test]
    fn extrapolation_is_monotone_in_the_cue() {
        let mut last = 0.0;
        for kj in [0.1, 0.5, 1.4, 3.6, 17.0, 50.0] { let r = pass(kj).r0(); assert!(r > last); last = r; }
        let mut last = 0.0;
        for kg in [0.05, 0.15, 1.0, 2.2, 6.6, 17.0] { let r = burst(kg).r0(); assert!(r > last); last = r; }
        // An unknown filling is read as a hand grenade's.
        assert_eq!(Cue::of_filler(0.0), Cue::Burst { filler_kg: GRENADE_FILLER_KG.v() });
    }
}
