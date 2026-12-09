//! Outcome and loss metrics over the runs of one scenario (the band's `scenario`): attacker
//! success, losses of each side and their ratio, and the raid measures (`Kind::Raid`).
use super::{Ctx, Fin, Metric, Scope, Stat};
use rb_sim::stats::Outcome;

pub const METRICS: &[Metric] = &[
    Metric { name: "attacker_wins", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![wins(c), n(c)]) },
    Metric { name: "attacker_fails", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::OneMinusRatio, vec![wins(c), n(c)]) },
    Metric { name: "attacker_incapacitated", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![incap(c, c.att()), n(c)]) },
    Metric { name: "defender_incapacitated", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![incap(c, c.def()), n(c)]) },
    Metric { name: "attacker_defender_losses", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::MeansRatio, vec![incap(c, c.att()), incap(c, c.def()), n(c)]) },
    Metric { name: "defender_attacker_losses", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::MeansRatio, vec![incap(c, c.def()), incap(c, c.att()), n(c)]) },
    // raids (`Kind::Raid`): mean prisoners taken (defenders who gave themselves up), mean share
    // of the raiders incapacitated or taken, share of runs ending with the raiders back out
    Metric { name: "prisoners_taken", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.runs.iter().map(|r| r.sides[c.def()].surrendered as f64).sum::<f64>(), n(c)]) },
    Metric { name: "attacker_loss_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let ai = c.att(); Stat::new(Fin::Ratio, vec![c.runs.iter().map(|r| (r.sides[ai].incapacitated + r.sides[ai].surrendered) as f64 / r.sides[ai].strength.max(1) as f64).sum::<f64>(), n(c)]) } },
    // vehicles (docs/14): mean knocked out per run of the attacker's and the defender's, mean
    // share of all vehicles knocked out by infantry anti-tank weapons, mean crewmen incapacitated
    // per vehicle knocked out (both sides)
    Metric { name: "attacker_vehicles_lost", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let a = c.att(); Stat::new(Fin::Ratio, vec![c.sum(|r| r.vehicles.knocked_out[a] as f64), n(c)]) } },
    Metric { name: "defender_vehicles_lost", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let d = c.def(); Stat::new(Fin::Ratio, vec![c.sum(|r| r.vehicles.knocked_out[d] as f64), n(c)]) } },
    Metric { name: "vehicles_lost_to_infantry_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::RatioMax1, vec![c.sum(|r| (r.vehicles.ko_by[0][1] + r.vehicles.ko_by[1][1]) as f64), c.sum(|r| (r.vehicles.knocked_out[0] + r.vehicles.knocked_out[1]) as f64)]) },
    Metric { name: "crew_hit_per_vehicle_lost", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::RatioMax1, vec![c.sum(|r| (r.vehicles.crew_incapacitated[0] + r.vehicles.crew_incapacitated[1]) as f64), c.sum(|r| (r.vehicles.knocked_out[0] + r.vehicles.knocked_out[1]) as f64)]) },
    Metric { name: "attacker_withdrew", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.runs.iter().filter(|r| r.outcome == Outcome::Withdrew).count() as f64, n(c)]) },
];

/// The number of runs.
fn n(c: &Ctx) -> f64 { c.runs.len() as f64 }

/// Runs the attacker took the objective or broke the defender.
fn wins(c: &Ctx) -> f64 { c.runs.iter().filter(|r| matches!(r.outcome, Outcome::AttackerTookObjective | Outcome::DefenderBroken)).count() as f64 }

/// Men incapacitated of side index `s`, over the runs.
fn incap(c: &Ctx, s: usize) -> f64 { c.runs.iter().map(|r| r.sides[s].incapacitated as f64).sum::<f64>() }

/// Share of runs the attacker took the objective or broke the defender.
pub(super) fn attacker_wins(c: &Ctx) -> f64 { wins(c) / n(c) }

/// Mean men incapacitated of side index `s`.
pub(super) fn incapacitated(c: &Ctx, s: usize) -> f64 { incap(c, s) / n(c) }
