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
        FireOrderDoctrine { rate_per_min: r, fire_at_will_m: 91.0, rapid_m: 183.0, rapid_s: 120.0 }
    }
}

impl FireOrderDoctrine {
    /// `[doctrine.<id>.fire_order]`: `fire_at_will_m`, `rapid_m` (params), and a group
    /// `rate_per_min` with provenance and `class = [slow, rapid]` for the classes it names; every
    /// key may be left out (the default).
    pub fn from_table(t: &'static Table, ctx: &str) -> Result<FireOrderDoctrine> {
        read::only(t, &["fire_at_will_m", "rapid_m", "rapid_s", "rate_per_min"], ctx)?;
        let none = |_: &str| None;
        let mut d = FireOrderDoctrine::default();
        if t.get("fire_at_will_m").is_some() { d.fire_at_will_m = read::param(t, "fire_at_will_m", None, &none, ctx)?.value; }
        if t.get("rapid_m").is_some() { d.rapid_m = read::param(t, "rapid_m", None, &none, ctx)?.value; }
        if t.get("rapid_s").is_some() { d.rapid_s = read::param(t, "rapid_s", None, &none, ctx)?.value; }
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
