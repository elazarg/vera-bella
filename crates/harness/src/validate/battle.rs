//! Outcome and loss metrics over the runs of one scenario (the band's `scenario`): attacker
//! success, losses of each side and their ratio, and the raid measures (`Kind::Raid`).
use super::{Ctx, Metric, Scope};
use rb_sim::stats::Outcome;

pub const METRICS: &[Metric] = &[
    Metric { name: "attacker_wins", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| attacker_wins(c) },
    Metric { name: "attacker_fails", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| 1.0 - attacker_wins(c) },
    Metric { name: "attacker_incapacitated", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| incapacitated(c, c.att()) },
    Metric { name: "defender_incapacitated", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| incapacitated(c, c.def()) },
    Metric { name: "attacker_defender_losses", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| incapacitated(c, c.att()) / incapacitated(c, c.def()).max(0.1) },
    Metric { name: "defender_attacker_losses", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| incapacitated(c, c.def()) / incapacitated(c, c.att()).max(0.1) },
    // raids (`Kind::Raid`): mean prisoners taken (defenders who gave themselves up), mean share
    // of the raiders incapacitated or taken, share of runs ending with the raiders back out
    Metric { name: "prisoners_taken", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| c.runs.iter().map(|r| r.sides[c.def()].surrendered as f64).sum::<f64>() / c.runs.len() as f64 },
    Metric { name: "attacker_loss_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let ai = c.att(); c.runs.iter().map(|r| (r.sides[ai].incapacitated + r.sides[ai].surrendered) as f64 / r.sides[ai].strength.max(1) as f64).sum::<f64>() / c.runs.len() as f64 } },
    Metric { name: "attacker_withdrew", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| c.runs.iter().filter(|r| r.outcome == Outcome::Withdrew).count() as f64 / c.runs.len() as f64 },
];

/// Share of runs the attacker took the objective or broke the defender.
pub(super) fn attacker_wins(c: &Ctx) -> f64 {
    c.runs.iter().filter(|r| matches!(r.outcome, Outcome::AttackerTookObjective | Outcome::DefenderBroken)).count() as f64 / c.runs.len() as f64
}

/// Mean men incapacitated of side index `s`.
pub(super) fn incapacitated(c: &Ctx, s: usize) -> f64 { c.runs.iter().map(|r| r.sides[s].incapacitated as f64).sum::<f64>() / c.runs.len() as f64 }
