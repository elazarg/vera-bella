//! A regimental fight of 1863 (docs/25 §4): cartridges expended, prisoners taken, and whether
//! the defender charged. Over the runs of one scenario.
use super::{Ctx, Fin, Metric, Scope, Stat};

pub const METRICS: &[Metric] = &[
    // Rounds fired by the defender per man of its strength (mean over runs).
    Metric { name: "defender_rounds_per_man", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let d = c.def();
        mean(c.runs.iter().map(|r| r.sides[d].rounds as f64 / r.sides[d].strength.max(1) as f64).collect())
    } },
    Metric { name: "attacker_rounds_per_man", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let a = c.att();
        mean(c.runs.iter().map(|r| r.sides[a].rounds as f64 / r.sides[a].strength.max(1) as f64).collect())
    } },
    // Attackers who gave themselves up, share of the attacker's strength (mean over runs).
    Metric { name: "attacker_prisoner_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let a = c.att();
        mean(c.runs.iter().map(|r| r.sides[a].surrendered as f64 / r.sides[a].strength.max(1) as f64).collect())
    } },
    // Killed, wounded and captured of the attacker, share of strength (mean over runs).
    Metric { name: "attacker_kwc_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let a = c.att();
        mean(c.runs.iter().map(|r| { let s = &r.sides[a]; (s.killed + s.wounded + s.taken_unhurt) as f64 / s.strength.max(1) as f64 }).collect())
    } },
    // Share of runs in which the defender charged: its men made bayonet thrusts or took at least
    // CHARGE_PRISONERS prisoners (a defender standing in his line takes none: a broken man gives
    // himself up only to an enemy within a few metres of him). A proxy (docs/25 §4).
    Metric { name: "defender_charge_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let (a, d) = (c.att(), c.def());
        let k = c.runs.iter().filter(|r| r.stats.line.strikes[d] > 0 || r.sides[a].surrendered >= CHARGE_PRISONERS).count();
        Stat::new(Fin::RatioMax1, vec![k as f64, c.runs.len() as f64])
    } },
];

/// Prisoners that count as the mark of a charge (grade D convention).
pub const CHARGE_PRISONERS: usize = 5;

fn mean(v: Vec<f64>) -> Stat { Stat::new(Fin::Mean, vec![v.iter().sum::<f64>(), v.len() as f64]) }
