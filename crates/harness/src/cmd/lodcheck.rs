//! `rb lodcheck`: P9 consistency test. The same seeds with and without the fidelity policy must
//! agree, within the declared tolerance (framework §13a).
//!
//! An event that may not happen in a run (the first shot, the arrival at the end of a march) is
//! compared in two steps: first whether it happened, seed by seed (any seed where it happened
//! in one run and not in the other fails the check), then its time over the seeds where it
//! happened in both. Subtracting first would turn every unmatched arrival into a NaN and drop
//! it, so half the coarse runs missing their arrival could read as no difference.
use super::{Command, Group};
use crate::{opts::{scenarios, sim_opts, Opts}, runner::batch};
use rb_sim::stats::{Outcome, RunSummary};
use std::collections::BTreeMap;

/// Seeds where an optional event happened in one run of the pair and not in the other, and the
/// differences (a − b) where it happened in both.
#[derive(Debug, PartialEq)]
pub struct Paired { pub mismatched: Vec<usize>, pub diffs: Vec<f64> }

pub fn pair_optional(a: &[Option<f64>], b: &[Option<f64>]) -> Paired {
    let mut p = Paired { mismatched: vec![], diffs: vec![] };
    for (k, (x, y)) in a.iter().zip(b).enumerate() {
        match (x, y) {
            (Some(x), Some(y)) => p.diffs.push(x - y),
            (None, None) => {}
            _ => p.mismatched.push(k),
        }
    }
    p
}

/// A metric of a run: always present (a count, the duration) or an event that may not happen.
enum Metric { Always(fn(&RunSummary) -> f64), Event(fn(&RunSummary) -> Option<f64>) }

/// Compare one metric over the paired runs `ra` (coarse-enabled) and `rb` (all-fine): the
/// report line(s) and whether it passes. `is_time`: a time, which carries a declared tolerance.
fn compare(name: &str, m: &Metric, ra: &[RunSummary], rb: &[RunSummary], is_time: bool) -> (Vec<String>, bool) {
    let mut lines = vec![];
    let mut ok = true;
    let (d, fine): (Vec<f64>, Vec<f64>) = match m {
        Metric::Always(f) => (ra.iter().zip(rb).map(|(x, y)| f(x) - f(y)).filter(|v| v.is_finite()).collect(), rb.iter().map(f).filter(|v| v.is_finite()).collect()),
        Metric::Event(f) => {
            let (a, b): (Vec<_>, Vec<_>) = (ra.iter().map(f).collect(), rb.iter().map(f).collect());
            let p = pair_optional(&a, &b);
            let (na, nb) = (a.iter().filter(|x| x.is_some()).count(), b.iter().filter(|x| x.is_some()).count());
            if !p.mismatched.is_empty() {
                ok = false;
                let seeds: Vec<String> = p.mismatched.iter().map(|&k| ra.get(k).map_or(k as u64, |r| r.seed).to_string()).collect();
                lines.push(format!("  {:<24} occurs {na} vs {nb} of {}: DIFFERENT on seeds {}", format!("{name}?"), ra.len(), seeds.join(",")));
            } else {
                lines.push(format!("  {:<24} occurs {na} vs {nb} of {}: consistent", format!("{name}?"), ra.len()));
            }
            let both: Vec<usize> = a.iter().zip(&b).enumerate().filter(|(_, (x, y))| x.is_some() && y.is_some()).map(|(k, _)| k).collect();
            (p.diffs, both.iter().map(|&k| b[k].unwrap()).collect())
        }
    };
    if d.is_empty() { lines.push(format!("  {name:<24} no data")); return (lines, ok) }
    let n = d.len() as f64; let mean = d.iter().sum::<f64>() / n;
    let sd = (d.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
    let ci = 1.96 * sd / n.sqrt();
    // Times carry a declared tolerance (framework §13a: agreement within tolerance): 0.2 % of
    // the all-fine mean, at least the 1 s step of the element model. Paired marches diverge so
    // little that a bias of a second over half an hour is significant; counts have no tolerance.
    let tol = if is_time { (0.002 * fine.iter().sum::<f64>() / fine.len().max(1) as f64).max(1.0) } else { 0.0 };
    let (pass, within) = (mean.abs() <= ci.max(1e-9), mean.abs() <= tol);
    ok &= pass || within;
    lines.push(format!("  {name:<24} diff {mean:+9.2} ± {ci:7.2}  {}", if pass { "consistent".to_string() } else if within { format!("within tolerance ({tol:.1})") } else { "DIFFERENT".to_string() }));
    (lines, ok)
}

/// The metric table: report lines and the overall verdict.
fn check(ra: &[RunSummary], rb: &[RunSummary], exercise: bool) -> (Vec<String>, bool) {
    let mut metrics: Vec<(&str, Metric)> = vec![
        ("first shot (s)", Metric::Event(|r| r.stats.first_shot_t)),
        ("arrival 1.5 km out (s)", Metric::Event(|r| r.arrival_t)),
        ("duration (s)", Metric::Always(|r| r.duration_s)),
        ("US incapacitated", Metric::Always(|r| r.sides[0].incapacitated as f64)),
        ("German incapacitated", Metric::Always(|r| r.sides[1].incapacitated as f64)),
        ("US rounds fired", Metric::Always(|r| r.sides[0].rounds as f64)),
        ("German rounds fired", Metric::Always(|r| r.sides[1].rounds as f64)),
        ("attacker success", Metric::Always(|r| (r.outcome == Outcome::AttackerTookObjective) as u8 as f64)),
    ];
    // Vehicles (docs/14 §5: a coarse vehicle's commander perceives and decides for its crew):
    // compared only where there are any.
    if ra.iter().chain(rb).any(|r| r.vehicles.fielded.iter().sum::<u32>() + r.vehicles.strikes.iter().sum::<u32>() > 0) {
        metrics.extend([
            ("US vehicle strikes", Metric::Always(|r| r.vehicles.strikes[0] as f64)),
            ("German vehicle strikes", Metric::Always(|r| r.vehicles.strikes[1] as f64)),
            ("US perforations", Metric::Always(|r| r.vehicles.perforations[0] as f64)),
            ("German perforations", Metric::Always(|r| r.vehicles.perforations[1] as f64)),
            ("US vehicles knocked out", Metric::Always(|r| r.vehicles.knocked_out[0] as f64)),
            ("German vehicles knocked out", Metric::Always(|r| r.vehicles.knocked_out[1] as f64)),
        ]);
    }
    let (mut lines, mut ok) = (vec![], true);
    for (name, m) in &metrics {
        // An exercise ends when every man is at rest; fine men keep adjusting their places
        // after arrival (an auto-rifleman between two slots), so its duration is not a port output.
        if exercise && *name == "duration (s)" { lines.push(format!("  {name:<24} not compared (exercise)")); continue }
        let (l, k) = compare(name, m, ra, rb, name.ends_with("(s)"));
        lines.extend(l);
        ok &= k;
    }
    (lines, ok)
}

pub const CMD: Command = Command { name: "lodcheck", group: Group::Sim, run: main, help:
"  rb lodcheck [--runs N]                            fidelity-switch consistency test (P9)
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    run(&a);
}

pub fn run(a: &Opts) {
    let mut fine = a.clone(); fine.no_lod = true;
    let (ra, rb) = (batch(a), batch(&fine));
    println!("== fidelity consistency, {} paired seeds (coarse-enabled minus all-fine)", ra.len());
    let exercise = scenarios(a)[0].kind == rb_sim::scenario::Kind::Exercise;
    let (lines, ok) = check(&ra, &rb, exercise);
    for l in lines { println!("{l}"); }
    let (ca, cb): (f64, f64) = (ra.iter().map(|r| r.cpu_s).sum(), rb.iter().map(|r| r.cpu_s).sum());
    println!("  summed run wall time: coarse-enabled {ca:.1} s, all-fine {cb:.1} s");
    let man_s: f64 = ra.iter().map(|r| r.duration_s * r.sides.iter().map(|s| s.strength).sum::<usize>() as f64).sum();
    let mut why: BTreeMap<&str, u64> = BTreeMap::new();
    for r in &ra { for (k, v) in &r.refined { *why.entry(k).or_default() += v; } }
    println!("  element share {:.1} % of man-seconds; refinements per run: {}", 100.0 * ra.iter().map(|r| r.element_man_s).sum::<f64>() / man_s.max(1e-9),
        why.iter().map(|(k, v)| format!("{k} {:.1}", *v as f64 / ra.len() as f64)).collect::<Vec<_>>().join(", "));
    if !ok { std::process::exit(1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two seeds: every fine run arrives; the coarse run of seed 2 never does, and seed 1 arrives
    /// at exactly the fine time. Subtracting first reported zero difference; the occurrence
    /// check fails.
    #[test]
    fn missing_arrival_fails() {
        let fine = [Some(1200.0), Some(1250.0)];
        let coarse = [Some(1200.0), None];
        let p = pair_optional(&coarse, &fine);
        assert_eq!(p, Paired { mismatched: vec![1], diffs: vec![0.0] });
        // The same through the metric comparison.
        let (lines, ok) = compare("arrival (s)", &Metric::Event(|r| r.arrival_t), &[summary(1, coarse[0]), summary(2, coarse[1])], &[summary(1, fine[0]), summary(2, fine[1])], true);
        assert!(!ok, "{lines:?}");
        assert!(lines[0].contains("DIFFERENT on seeds 2"), "{lines:?}");
        // Both arriving, same times: passes.
        let (lines, ok) = compare("arrival (s)", &Metric::Event(|r| r.arrival_t), &[summary(1, fine[0]), summary(2, fine[1])], &[summary(1, fine[0]), summary(2, fine[1])], true);
        assert!(ok, "{lines:?}");
    }

    fn summary(seed: u64, arrival: Option<f64>) -> RunSummary {
        let sc = rb_sim::scenario::find("relay").unwrap();
        let cfg = rb_sim::scenario::ScenarioConfig { seed, time_limit_s: 1.0, ..Default::default() };
        let (_, mut r) = rb_sim::run(&sc, &cfg, &(sc.terrain)(), false, false);
        r.arrival_t = arrival;
        r
    }
}
