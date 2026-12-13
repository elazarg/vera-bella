//! The rate of fire set by order in open order (docs/31 §11; sources docs/42 §31). Behind the
//! switch `I7_FIRE_RATE` (util.rs), off by default until measured.
//!
//! Every army controlled its fire: the close-order packs by volleys on the word of command
//! (`close_order`, `fire_control = "volley"`, `first_volley_m`, `fire_at_will_m`); in open order
//! the leader's fire order names the target, the range and the rate (or a number of rounds), and
//! the men keep to it. Without this a man fired at the doctrine's sustained interval
//! (`fire_interval_s`) at any enemy in sight until his pouches were empty (docs/53 §1.1, §4).
//!
//! The rule, for any army in open order:
//! - the leader of a squad, section or team decides the rate from what he believes: **rapid**
//!   while his own men are rushing forward under his order (the base covers the rush), while the
//!   element he supports by fire is closing on its target (inside his own stand-off from it), or
//!   when an enemy he believes is within `rapid_m` (meeting an assault); **slow** in any other
//!   fire fight; a leader who has heard a man of his call for ammunition (`Report::Ammo`) orders
//!   no rapid fire (he conserves) except to meet an assault;
//! - he gives it as a drill command (`Command::FireRate`, by voice) when it changes, and keeps to
//!   it himself;
//! - each man who hears it fires no faster than the ordered rate for his weapon
//!   (`rate_per_min`; an automatic weapon counts the rounds of its bursts), until a new rate is
//!   ordered, and fires at will (his own interval, as before) at an enemy within
//!   `fire_at_will_m`;
//! - holding fire to a range is the existing opening range (`open_range_m`, ledger I23) and the
//!   "open fire" command; a man who has heard no rate order fires as before.
use rb_core::c2::FireRate;
use rb_core::data::WeaponClass;
use rb_data::{read, Error, Result, Table};

/// Weapon-class keys, in `WeaponClass` declaration order (as rb-doctrine `pack`).
const CLASSES: [&str; 7] = ["rifle", "carbine", "smg", "lmg", "gpmg", "pistol", "grenade"];

/// An army's named rates (`[doctrine.<id>.fire_order]`). Absent: the defaults below (docs/42
/// §31, the general values every army's manuals agree on within their spread).
#[derive(Clone, Debug)]
pub struct FireOrderDoctrine {
    /// Rounds a minute at the slow (deliberate) and the rapid rate, by weapon class; 0: no rate
    /// named for that class (the man keeps his own interval).
    pub rate_per_min: [(f64, f64); 7],
    /// Within this range of his target a man fires at will, m.
    pub fire_at_will_m: f64,
    /// A leader orders rapid fire to meet an enemy he believes within this, m.
    pub rapid_m: f64,
    /// Rapid fire lasts at most this long, s; then the slow rate until the need has passed.
    pub rapid_s: f64,
    /// The range of a man's own (individual) fire with the rifle, m (docs/42 §29.4: British
    /// 549, German 400, US 549); beyond it fire is collective, by the leader's order and with
    /// the sight he names (`I9_SIGHT`, `I9_OPEN_RANGE`, docs/31 §13). 0: not stated (no
    /// collective fire order; the man's own sight as below `OWN_BATTLE_SIGHT_MAX_M`).
    pub individual_fire_max_m: f64,
    /// Against horsemen the leader orders no new sight inside this range, m (Schv 1909 §152:
    /// "Innerhalb 700 m ist gegen Reiterziele Visierwechsel nicht mehr erforderlich"; MR 1909
    /// ¶161: 700 yd with Mark VII; docs/42 §29.1, A). 0: not stated.
    pub no_reset_mounted_m: f64,
    /// The doctrine's `open_range_m` was stated for night (`open_range_for = "night"`): by day,
    /// with `I9_OPEN_RANGE` on, it is no cap; what the man can see and know for an enemy limits
    /// fire at night (rb-senses), and the individual and collective ranges by day.
    pub open_range_night: bool,
}

impl Default for FireOrderDoctrine {
    fn default() -> Self {
        // docs/42 §31.1; ledger I35-I38. Rifle: slow 5 a minute (SAT Vol I Pam 3, 1942: "Slow fire
        // is only five rounds per minute", A; IDR 1911 ¶147: about 3 at effective ranges, 5-6 at
        // close, A), rapid 25 (FM 23-5, 1940, ¶60b: "25 or more accurate shots per minute", A; for
        // a bolt rifle the man's own interval is already slower). Automatic rifle and light MG:
        // slow 40 (FM 23-15, 1943, ¶3: BAR sustained 40-60; FM 23-45, 1943, ¶204: M1919A4 slow
        // about 40; SAT Pam 4, 1942: Bren slow about one magazine a minute, A), rapid 120 (SAT
        // Pam 4, 1937, ¶4: Bren "rapid rate of 120 rounds ... a minute"; FM 23-15: BAR effective
        // 120-150, A). Medium MG: slow 60 (FM 23-45, 1943, ¶2: accurate at 60 a minute for about
        // 30 minutes; FM 7-10, 1944: the final protective line goes on at 60, A), rapid 150 (FM
        // 23-45 ¶204: "Rapid, about 150 rounds per minute", A). No rate named for sub-machine
        // guns and pistols (none found).
        let mut r = [(0.0, 0.0); 7];
        r[WeaponClass::Rifle as usize] = (5.0, 25.0);
        r[WeaponClass::Carbine as usize] = (5.0, 25.0);
        r[WeaponClass::Lmg as usize] = (40.0, 120.0);
        r[WeaponClass::Gpmg as usize] = (60.0, 150.0);
        // fire_at_will_m: 100 yd, where FM 23-15 (1943) ¶132c turns to "larger bursts ... against
        // mass assaults" and FM 7-10 (1944) ¶149 reduces the order to "commence firing" (C for the
        // reading). rapid_m: 200 yd, where FM 23-15 ¶132c begins bursts against moving men (C).
        // rapid_s: 2 minutes, the final protective line's rapid rate "for two minutes and then
        // 60 rounds per minute" (FM 7-10, 1944, A).
        FireOrderDoctrine { rate_per_min: r, fire_at_will_m: 91.0, rapid_m: 183.0, rapid_s: 120.0, individual_fire_max_m: 0.0, no_reset_mounted_m: 0.0, open_range_night: false }
    }
}

impl FireOrderDoctrine {
    /// `[doctrine.<id>.fire_order]`: `fire_at_will_m`, `rapid_m` (params), and a group
    /// `rate_per_min` with provenance and `class = [slow, rapid]` for the classes it names; every
    /// key may be left out (the default).
    pub fn from_table(t: &'static Table, ctx: &str) -> Result<FireOrderDoctrine> {
        read::only(t, &["fire_at_will_m", "rapid_m", "rapid_s", "rate_per_min", "individual_fire_max_m", "no_reset_mounted_m", "open_range_for"], ctx)?;
        let none = |_: &str| None;
        let mut d = FireOrderDoctrine::default();
        if t.get("fire_at_will_m").is_some() { d.fire_at_will_m = read::param(t, "fire_at_will_m", None, &none, ctx)?.value; }
        if t.get("rapid_m").is_some() { d.rapid_m = read::param(t, "rapid_m", None, &none, ctx)?.value; }
        if t.get("rapid_s").is_some() { d.rapid_s = read::param(t, "rapid_s", None, &none, ctx)?.value; }
        if t.get("individual_fire_max_m").is_some() { d.individual_fire_max_m = read::param(t, "individual_fire_max_m", None, &none, ctx)?.value; }
        if t.get("no_reset_mounted_m").is_some() { d.no_reset_mounted_m = read::param(t, "no_reset_mounted_m", None, &none, ctx)?.value; }
        if t.get("open_range_for").is_some() {
            d.open_range_night = match read::string(t, "open_range_for", ctx)? {
                "night" => true,
                "any" => false,
                o => return Err(Error(format!("{ctx}.open_range_for: {o:?} is not night or any"))),
            };
        }
        if t.get("rate_per_min").is_some() {
            let gctx = format!("{ctx}.rate_per_min");
            let g = read::table(t, "rate_per_min", &gctx)?;
            read::provenance(g, &gctx)?;
            let mut known = vec!["unit", "grade", "source"];
            known.extend(CLASSES);
            read::only(g, &known, &gctx)?;
            for (i, c) in CLASSES.iter().enumerate() {
                if let Some(v) = g.get(c) {
                    let (slow, rapid) = read::pair(v, &format!("{gctx}.{c}"))?;
                    if slow < 0.0 || rapid < slow { return Err(Error(format!("{gctx}.{c}: 0 <= slow <= rapid"))) }
                    d.rate_per_min[i] = (slow, rapid);
                }
            }
        }
        Ok(d)
    }

    /// Rounds a minute at `rate` for `class`; 0: none named.
    pub fn per_min(&self, class: WeaponClass, rate: FireRate) -> f64 {
        let (slow, rapid) = self.rate_per_min.get(class as usize).copied().unwrap_or((0.0, 0.0));
        match rate { FireRate::Slow => slow, FireRate::Rapid => rapid }
    }

    /// The least interval between trigger pulls under an ordered rate, s, after a pull of
    /// `rounds` rounds, given the doctrine's own interval `own_s`: the rate never makes a man fire
    /// faster than he would at will.
    pub fn interval(&self, class: WeaponClass, rate: FireRate, rounds: u32, own_s: f64) -> f64 {
        let n = self.per_min(class, rate);
        if n <= 0.0 { return own_s }
        own_s.max(rounds.max(1) as f64 * 60.0 / n)
    }
}

// The sight kept set (docs/31 §13.2; docs/42 §29.4): the general values, every army alike.

/// A man carries out an ordered re-setting of his sight with this chance (D: GLEAVES 1909, "many
/// men in the second platoon failed to lower their sights as instructed" under rapid fire;
/// docs/42 §29.4 `sight_reset_p`, ordered and controlled).
pub const SIGHT_RESET_P: f64 = 0.8;
/// The same against a fast closer (or by surprise): D (GRANT-2: the Ottoman sights "never lowered
/// below 800 metres"; LANDOR, TIGER, STNAZ: "in the excitement ... forgot to lower their sights").
pub const SIGHT_RESET_P_HURRIED: f64 = 0.1;
/// Seconds from hearing a setting to having set it (D; MR 1909 ¶325 iii: 30 s to judge and set
/// in the peacetime test, A).
pub const SIGHT_RESET_DELAY_S: f64 = 10.0;
/// With no order, a man re-sets his sight on his own judgment with this chance every
/// `SIGHT_SELF_RESET_S` (D: STEEVENS, men in a static defence "altering their sights", the upper
/// case); against a fast closer it falls in the ratio of the ordered chances (D).
pub const SIGHT_SELF_RESET_P: f64 = 0.05;
pub const SIGHT_SELF_RESET_S: f64 = 30.0;
/// A target closing faster than this is a fast closer, m/s (D: a trot or a gallop; docs/42 §23).
pub const FAST_CLOSER_MPS: f64 = 4.0;
/// A leader's error in judging a range, log-sd (B: MR 1909 ¶305, "about 10 per cent" with
/// practice; GLEAVES's leaders 0.18; docs/42 §29.4 0.15).
pub const LEADER_RANGE_LOGSD: f64 = 0.15;
/// A man's own error, log-sd (B: AMRL, median 20 %, mean 26.6 %: 0.30; as rb-effects
/// `RANGE_EST_BASE`).
pub const OWN_RANGE_LOGSD: f64 = 0.30;
/// The sight's graduation, m (A for the Gew 98: Schv 1909 §23 gives the path every 50 m).
pub const SIGHT_STEP_M: f64 = 50.0;
/// The leader orders a new setting when the range he judges is this far from the one in force,
/// m (Schv 1909 §150: 100 m on poor effect, 200 m on none, 50 m to fine-tune, A; as the trigger
/// for a new order D).
pub const SIGHT_REORDER_M: f64 = 100.0;
/// A man firing on his own with no individual range stated keeps his battle sight up to this
/// range, m (as rb-effects `BATTLE_SIGHT_MAX`, D).
pub const OWN_BATTLE_SIGHT_MAX_M: f64 = 350.0;

/// A range set on the sight's graduation, m (at least one step).
pub fn graduate(m: f64) -> f64 { ((m / SIGHT_STEP_M).round() * SIGHT_STEP_M).max(SIGHT_STEP_M) }

/// The chance a man carries out a setting ordered (or, `own`, re-sets on his own), with a fast
/// closer before him or not.
pub fn reset_p(own: bool, hurried: bool) -> f64 {
    let p = if own { SIGHT_SELF_RESET_P } else { SIGHT_RESET_P };
    if hurried { p * SIGHT_RESET_P_HURRIED / SIGHT_RESET_P } else { p }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(s: &str) -> &'static Table { Box::leak(Box::new(rb_data::toml::parse(s).expect("toml"))) }

    #[test]
    fn rates_cap_the_interval_and_never_speed_it_up() {
        let d = FireOrderDoctrine::default();
        // a rifleman at the slow rate: one round every 12 s, not his own 3 s
        assert!((d.interval(WeaponClass::Rifle, FireRate::Slow, 1, 3.0) - 12.0).abs() < 1e-9);
        // at the rapid rate his own interval may already be slower
        assert!((d.interval(WeaponClass::Rifle, FireRate::Rapid, 1, 5.0) - 5.0).abs() < 1e-9);
        // a light MG counts the rounds of its bursts
        assert!((d.interval(WeaponClass::Lmg, FireRate::Slow, 5, 3.0) - 7.5).abs() < 1e-9);
        // a class with no rate named keeps its own interval
        assert!((d.interval(WeaponClass::Smg, FireRate::Slow, 4, 2.0) - 2.0).abs() < 1e-9);
    }

    #[test]
    fn sights_graduate_and_a_fast_closer_is_rarely_resighted() {
        assert_eq!(graduate(812.0), 800.0);
        assert_eq!(graduate(830.0), 850.0);
        assert_eq!(graduate(10.0), SIGHT_STEP_M);
        assert!((reset_p(false, false) - 0.8).abs() < 1e-12);
        assert!((reset_p(false, true) - 0.1).abs() < 1e-12);
        assert!(reset_p(true, true) < reset_p(true, false));
        let d = FireOrderDoctrine::from_table(table("individual_fire_max_m = { value = 400.0, unit = \"m\", grade = \"A\", source = \"t\" }\nopen_range_for = \"night\""), "t").unwrap();
        assert_eq!(d.individual_fire_max_m, 400.0);
        assert!(d.open_range_night);
        assert!(FireOrderDoctrine::from_table(table("open_range_for = \"dusk\""), "t").is_err());
    }

    #[test]
    fn reads_a_partial_table_and_refuses_nonsense() {
        let t = table(r#"
            rapid_m = { value = 150.0, unit = "m", grade = "D", source = "test" }
            [rate_per_min]
            unit = "rounds/min"
            grade = "D"
            source = "test"
            lmg = [20.0, 100.0]
        "#);
        let d = FireOrderDoctrine::from_table(t, "t").unwrap();
        assert_eq!(d.rapid_m, 150.0);
        assert_eq!(d.rate_per_min[WeaponClass::Lmg as usize], (20.0, 100.0));
        assert_eq!(d.rate_per_min[WeaponClass::Rifle as usize], FireOrderDoctrine::default().rate_per_min[WeaponClass::Rifle as usize]);
        assert!(FireOrderDoctrine::from_table(table("nonsense = 1"), "t").is_err());
        assert!(FireOrderDoctrine::from_table(table("[rate_per_min]\nunit = \"x\"\ngrade = \"D\"\nsource = \"s\"\nrifle = [10.0, 5.0]"), "t").is_err());
    }
}
