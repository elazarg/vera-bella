//! General measures over the runs of one scenario (docs/38 §12): each takes the side, the
//! quantile, the count or the outcome it reads from the band (`side = "attacker"` or
//! `"defender"`, `q`, `what`, `outcome`), so one metric serves any battle. They read only the
//! run summaries (rb-sim `stats::RunSummary`) and change nothing in a run.
//!
//! - `side_count` (`side`, `what`, optional `share`): mean per run of the side's men killed,
//!   wounded, killed or wounded (`kw`), incapacitated, taken prisoner (`surrendered`), or
//!   killed, wounded or taken (`kwc`); with `share = true`, per man of the side's strength.
//! - `vehicle_kill_range_q` (`side`, `q`): quantile `q` (0 the nearest, 1 the farthest) of the
//!   ranges at which the side's gun and anti-tank rounds went through an enemy vehicle's
//!   armour, pooled over the runs, m.
//! - `first_vehicle_kill_range_m` (`side`): the range of the side's first round through an
//!   enemy vehicle's armour, mean over the runs that had one, m.
//! - `first_vehicle_hit_range_m` (`side`): the same for the side's first round to strike an
//!   enemy vehicle at all, m.
//! - `vehicle_gun_rounds` (`side`): rounds fired by the side's vehicle and towed guns, mean
//!   per run (every gun of the side: main guns, autocannon, anti-tank guns).
//! - `side_crew_hit_per_vehicle_lost` (`side`): the side's crewmen incapacitated per vehicle
//!   of the side knocked out, pooled.
//! - `hit_range_q` (`q`): quantile `q` of the ranges of the hits on enemy men of both sides
//!   (`Stats::hit_ranges`, as `share_hits_under` reads them; area fire not included), pooled
//!   over the runs, m.
use super::{Ctx, Fin, Metric, Scope, Stat};
use rb_data::bands::Band;
use rb_sim::stats::SideSummary;

pub const METRICS: &[Metric] = &[
    Metric { name: "side_count", scope: Scope::Scenario, oro_ph: false, args: Some(count_args), value: |c, b| {
        let (s, f, share) = count(c, b);
        Stat::new(Fin::Ratio, vec![c.sum(|r| { let x = &r.sides[s]; f(x) as f64 / if share { x.strength.max(1) as f64 } else { 1.0 } }), n(c)])
    } },
    Metric { name: "vehicle_kill_range_q", scope: Scope::Scenario, oro_ph: false, args: Some(|b| { side_arg(b)?; q_arg(b) }), value: |c, b| {
        let s = side(c, b);
        quantile(c.runs.iter().flat_map(|r| r.vehicles.gun_perforation_ranges[s].iter().copied()).collect(), q(b))
    } },
    Metric { name: "first_vehicle_kill_range_m", scope: Scope::Scenario, oro_ph: false, args: Some(side_arg), value: |c, b| {
        let s = side(c, b);
        mean(c.runs.iter().filter_map(|r| r.vehicles.gun_perforation_ranges[s].first().copied()).collect())
    } },
    Metric { name: "first_vehicle_hit_range_m", scope: Scope::Scenario, oro_ph: false, args: Some(side_arg), value: |c, b| {
        let s = side(c, b);
        mean(c.runs.iter().filter_map(|r| r.vehicles.gun_hit_ranges[s].first().copied()).collect())
    } },
    Metric { name: "vehicle_gun_rounds", scope: Scope::Scenario, oro_ph: false, args: Some(side_arg), value: |c, b| {
        let s = side(c, b);
        Stat::new(Fin::Ratio, vec![c.sum(|r| r.vehicles.gun_rounds[s] as f64), n(c)])
    } },
    Metric { name: "side_crew_hit_per_vehicle_lost", scope: Scope::Scenario, oro_ph: false, args: Some(side_arg), value: |c, b| {
        let s = side(c, b);
        Stat::new(Fin::RatioMax1, vec![c.sum(|r| r.vehicles.crew_incapacitated[s] as f64), c.sum(|r| r.vehicles.knocked_out[s] as f64)])
    } },
    Metric { name: "hit_range_q", scope: Scope::Scenario, oro_ph: false, args: Some(q_arg), value: |c, b| {
        quantile(c.runs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect(), q(b))
    } },
];

/// The counts `side_count` reads, by `what`.
const COUNTS: &[(&str, fn(&SideSummary) -> usize)] = &[
    ("killed", |s| s.killed),
    ("wounded", |s| s.wounded),
    ("kw", |s| s.killed + s.wounded),
    ("incapacitated", |s| s.incapacitated),
    ("surrendered", |s| s.surrendered),
    ("kwc", |s| s.killed + s.wounded + s.taken_unhurt),
];

/// The band's `side` as attacker or defender.
fn side_arg(b: &Band) -> Result<(), String> {
    match b.args.get("side").and_then(|v| v.as_str()) {
        Some("attacker") | Some("defender") => Ok(()),
        _ => Err(format!("{:?}: side must be \"attacker\" or \"defender\"", b.label)),
    }
}

/// The side index the band names (checked by `side_arg` before any run).
fn side(c: &Ctx, b: &Band) -> usize {
    if b.args.get("side").and_then(|v| v.as_str()) == Some("attacker") { c.att() } else { c.def() }
}

fn q_arg(b: &Band) -> Result<(), String> {
    match b.num("q") {
        Ok(q) if (0.0..=1.0).contains(&q) => Ok(()),
        Ok(q) => Err(format!("{:?}: q {q} is not in 0-1", b.label)),
        Err(e) => Err(e.to_string()),
    }
}

fn q(b: &Band) -> f64 { b.num("q").unwrap_or_else(|e| super::fail(e.to_string())) }

fn count_args(b: &Band) -> Result<(), String> {
    side_arg(b)?;
    let w = b.args.get("what").and_then(|v| v.as_str()).unwrap_or("");
    if !COUNTS.iter().any(|c| c.0 == w) {
        return Err(format!("{:?}: what must be one of {}", b.label, COUNTS.iter().map(|c| c.0).collect::<Vec<_>>().join(", ")));
    }
    match b.args.get("share") { None => Ok(()), Some(v) if v.as_bool().is_some() => Ok(()), Some(_) => Err(format!("{:?}: share must be true or false", b.label)) }
}

/// Side index, count and whether per man of strength, of a `side_count` band.
fn count(c: &Ctx, b: &Band) -> (usize, fn(&SideSummary) -> usize, bool) {
    let w = b.args.get("what").and_then(|v| v.as_str()).unwrap_or("");
    let f = COUNTS.iter().find(|x| x.0 == w).map(|x| x.1).unwrap_or_else(|| super::fail(format!("{:?}: unknown what {w}", b.label)));
    (side(c, b), f, b.args.get("share").and_then(|v| v.as_bool()).unwrap_or(false))
}

fn n(c: &Ctx) -> f64 { c.runs.len() as f64 }

/// The mean of `v` (NaN when empty), as its sum and count.
fn mean(v: Vec<f64>) -> Stat { Stat::new(Fin::Mean, vec![v.iter().sum::<f64>(), v.len() as f64]) }

/// Quantile `p` of the finite observations `v`.
fn quantile(v: Vec<f64>, p: f64) -> Stat { Stat { fin: Fin::Quantile, sums: v.into_iter().filter(|x| x.is_finite()).collect(), consts: vec![p] } }
