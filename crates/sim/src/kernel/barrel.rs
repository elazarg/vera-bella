//! Barrel heat of machine guns (docs/23): every round fired heats the barrel; it cools toward
//! the air with time constant `barrel_cool_s` (`WeaponExtra`). Past `barrel_hot_rounds` of
//! heat, held as rounds of continuous fire, the gun jams and cooks off `HOT_STOPPAGE_F` times as
//! often. Clearing a stoppage on a hot gun with a quick-change barrel (`barrel_change_s`) is a
//! barrel change: it takes that long and the gun goes on with the spare, which has cooled since
//! it came off; a gun without one (a BAR, a tripod M1919) clears the jam and stays hot, so it
//! keeps jamming until fire slackens. The gunner's drill is the stoppage drill he has; nothing
//! here decides for him. Weapons without `barrel_hot_rounds` keep no state and draw as before.
use super::Sim;
use rb_core::data::{Grade, Param, WeaponType};
use rb_core::{PersonId, Time};

/// Stoppage rate of a hot barrel against a cool one.
pub const HOT_STOPPAGE_F: Param = Param::new(10.0, "1", Grade::D, "an overheated barrel: cook-offs, expanded chamber and extraction failures; estimate (FM 23-45, 1943, and FM 23-55: cook-offs after ~150-250 rounds of continuous fire; the gun is held to bursts of rapid fire then rested); the factor is not measured anywhere found");

/// Per gunner: heat of the barrel in the gun and of the spare (rounds of continuous fire), and
/// when each was last brought up to date. Sized lazily; empty in runs without such weapons.
#[derive(Clone, Debug, Default)]
pub struct BarrelState {
    heat: Vec<[(f64, Time); 2]>,
    /// Barrel changes made (stats).
    pub changes: u64,
}

fn cooled(h: (f64, Time), t: Time, tau: f64) -> f64 { h.0 * (-(t - h.1).max(0.0) / tau).exp() }

impl Sim {
    /// The stoppage chance per round of `who`'s weapon `wt` at the burst he fires now (`p` cold),
    /// after adding the burst's `rounds` to the barrel's heat. Exactly `p` for a weapon without
    /// barrel data.
    pub(super) fn barrel_fire(&mut self, who: PersonId, wt: &WeaponType, rounds: u32, p: f64) -> f64 {
        let (Some(hot), Some(tau)) = (wt.extra.barrel_hot_rounds, wt.extra.barrel_cool_s) else { return p };
        let i = who.0 as usize;
        let n = self.w.persons.len();
        if self.barrel.heat.len() < n { self.barrel.heat.resize(n, [(0.0, 0.0); 2]); }
        let t = self.w.t;
        let h = cooled(self.barrel.heat[i][0], t, tau.v());
        let hot_now = h >= hot.v();
        self.barrel.heat[i][0] = (h + rounds as f64, t);
        if hot_now { (p * HOT_STOPPAGE_F.v()).min(1.0) } else { p }
    }

    /// Time to clear `who`'s stoppage, s: a barrel change on a hot gun that has a quick-change
    /// barrel (the barrels swap), else the drill's 4 s.
    pub(super) fn clear_stoppage_s(&mut self, who: PersonId) -> f64 {
        const DRILL_S: f64 = 4.0;
        let i = who.0 as usize;
        if i >= self.barrel.heat.len() { return DRILL_S }
        let Some(ty) = self.w.person(who).kit.weapon.as_ref().map(|w| w.ty) else { return DRILL_S };
        let wt = self.w.catalogue.weapon(ty);
        let (Some(hot), Some(tau), Some(change)) = (wt.extra.barrel_hot_rounds, wt.extra.barrel_cool_s, wt.extra.barrel_change_s) else { return DRILL_S };
        let t = self.w.t;
        let h = cooled(self.barrel.heat[i][0], t, tau.v());
        if h < hot.v() { return DRILL_S }
        let spare = cooled(self.barrel.heat[i][1], t, tau.v());
        self.barrel.heat[i] = [(spare, t), (h, t)];
        self.barrel.changes += 1;
        change.v()
    }
}
