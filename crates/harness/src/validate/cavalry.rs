//! Cavalry against infantry (docs/22), over the runs of one scenario (rb-sim `linefight`
//! `LineLog`, the cavalry fields): the scenario's attacker is the horse. Men of the defender
//! ridden down per man; horses of the attacker killed by fire per man, and their count per run; share of runs a colour
//! is taken; the time half the defender stands in square (runs where it does) and the most of
//! it ever in square at once.
use super::{Ctx, Fin, Metric, Scope, Stat};
use rb_sim::stats::RunSummary;

pub const METRICS: &[Metric] = &[
    Metric { name: "ridden_down_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let (a, d) = (c.att(), c.def());
        Stat::new(Fin::Ratio, vec![c.sum(|r| r.stats.line.ridden_down[a] as f64), c.sum(|r| r.sides[d].strength as f64).max(1.0)])
    } },
    Metric { name: "horses_killed_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let (a, d) = (c.att(), c.def());
        Stat::new(Fin::Ratio, vec![c.sum(|r| r.stats.line.horses_killed[d] as f64), c.sum(|r| r.sides[a].strength as f64).max(1.0)])
    } },
    // (the count, mean per run: a dossier's "horses killed", E15 Beersheba #15)
    Metric { name: "horses_killed", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let d = c.def();
        Stat::new(Fin::Mean, vec![c.sum(|r| r.stats.line.horses_killed[d] as f64), c.runs.len() as f64])
    } },
    Metric { name: "colour_taken", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let a = c.att() as u8;
        Stat::new(Fin::RatioMax1, vec![c.runs.iter().filter(|r| r.stats.line.colours.iter().any(|x| x.1 == a)).count() as f64, c.runs.len() as f64])
    } },
    Metric { name: "square_formed_s", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let d = c.def();
        let v: Vec<f64> = c.runs.iter().filter_map(|r| square_curve(r, d).into_iter().find(|x| x.1 >= 0.5).map(|x| x.0)).collect();
        Stat::new(Fin::Mean, vec![v.iter().sum(), v.len() as f64])
    } },
    Metric { name: "square_peak_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let d = c.def();
        let v: Vec<f64> = c.runs.iter().map(|r| square_curve(r, d).into_iter().map(|x| x.1).fold(0.0, f64::max)).collect();
        Stat::new(Fin::Mean, vec![v.iter().sum(), v.len() as f64])
    } },
];

/// Share of side `s`'s strength in its places in square after each change: (time, share).
fn square_curve(r: &RunSummary, s: usize) -> Vec<(f64, f64)> {
    let n = r.sides[s].strength.max(1) as f64;
    let mut k = 0i64;
    r.stats.line.square[s].iter().map(|&(t, d)| { k += d as i64; (t, k as f64 / n) }).collect()
}
