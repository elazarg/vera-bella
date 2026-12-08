//! `rb xab`: two builds on common random numbers, z per metric.
use super::{Command, Group};
use crate::devtools::{parallel, scenario_list, tool_opts, volatile, Bin, Cache};
use std::collections::BTreeMap;

pub const CMD: Command = Command { name: "xab", group: Group::Dev, run: main, help:
"  rb xab --a RB_A --b RB_B [--scenario S] [--runs N] two builds on common random numbers, z per metric
" };

const XAB_USAGE: &str = "rb xab --a RB_A --b RB_B [--scenario NAME[,NAME..]|all] [--runs N] [--seed0 N] [--jobs N]
       [--no-cache] [run flags...]
  A/B of two builds on common random numbers: the same seeds and run flags with each binary
  (`rb run --quiet`), every reported metric compared seed by seed. Prints per metric the means,
  the paired difference with its 95% interval and z = mean / standard error, largest |z| first;
  runs identical in every metric are counted. Either binary defaults to this one. Defaults:
  hedgerow, 48 runs.";

/// The metrics of one `rb run` report: every `label p10 x median y p90 z` line (one run: the
/// median is the value) and one indicator per outcome.
fn metrics(out: &str) -> BTreeMap<String, f64> {
    let mut m = BTreeMap::new();
    for l in out.lines() {
        if let (Some(i), Some(j)) = (l.find(" p10 "), l.find(" median ")) {
            let v = l[j + 8..].split_whitespace().next().and_then(|x| x.parse::<f64>().ok()).unwrap_or(f64::NAN);
            m.insert(l[..i].trim().to_string(), v);
        } else if let Some(rest) = l.trim().strip_prefix("outcome: ") {
            m.insert(format!("outcome {}", rest.split_whitespace().next().unwrap_or("?")), 1.0);
        }
    }
    m
}

fn main(args: &[String]) {
    let args = &args[1..];
    if args.iter().any(|a| a == "-h" || a == "--help") || args.is_empty() { println!("{XAB_USAGE}"); return }
    let o = tool_opts(args, 48, None);
    let bins = [Bin::new(o.bins.get("--a").map(String::as_str)), Bin::new(o.bins.get("--b").map(String::as_str))];
    let scs = scenario_list(&o, &[&bins[0], &bins[1]], &["hedgerow"]);
    let cache = Cache::new(o.cache);
    let start = std::time::Instant::now();
    let mut jobs = vec![];
    for sc in &scs { for seed in o.seed0..o.seed0 + o.runs { for bi in 0..2 { jobs.push((bi, sc.clone(), seed)); } } }
    let res = parallel(jobs.clone(), o.jobs, &|(bi, sc, seed)| {
        let mut args: Vec<String> = vec!["run".into(), "--quiet".into(), "--scenario".into(), sc.clone(), "--seed".into(), seed.to_string()];
        if let Some(l) = &o.limit { args.extend(["--limit".into(), l.clone()]); }
        args.extend(o.rest.iter().cloned());
        bins[*bi].cached(&cache, "run", &args, &|out| out.lines().filter(|l| !volatile(l)).collect::<Vec<_>>().join("\n"))
    });
    cache.prune();
    println!("# xab · A {} · B {}", bins[0].path.display(), bins[1].path.display());
    println!("# {} · seeds {}..{} · {}", scs.join(","), o.seed0, o.seed0 + o.runs - 1, o.rest.join(" "));
    for sc in &scs {
        let mut pairs: Vec<(BTreeMap<String, f64>, BTreeMap<String, f64>)> = vec![];
        let mut identical = 0;
        for (k, j) in jobs.chunks(2).zip(res.chunks(2)) {
            if &k[0].1 != sc { continue }
            match (&j[0], &j[1]) {
                (Ok(x), Ok(y)) => { identical += (x == y) as usize; pairs.push((metrics(x), metrics(y))); }
                (x, y) => { for e in [x, y].into_iter().filter_map(|r| r.as_ref().err()) { println!("  seed {}: {e}", k[0].2); } }
            }
        }
        println!("== {sc}: {} paired seeds, {identical} identical", pairs.len());
        let mut names: Vec<&String> = pairs.iter().flat_map(|(a, b)| a.keys().chain(b.keys())).collect();
        names.sort(); names.dedup();
        let mut rows = vec![];
        for nm in names {
            // An outcome missing from a run's report is 0 for that run; a metric with no value is skipped.
            let get = |m: &BTreeMap<String, f64>| m.get(nm).copied().unwrap_or(if nm.starts_with("outcome ") { 0.0 } else { f64::NAN });
            let v: Vec<(f64, f64)> = pairs.iter().map(|(a, b)| (get(a), get(b))).filter(|(a, b)| a.is_finite() && b.is_finite()).collect();
            if v.is_empty() { continue }
            let n = v.len() as f64;
            let (ma, mb) = (v.iter().map(|x| x.0).sum::<f64>() / n, v.iter().map(|x| x.1).sum::<f64>() / n);
            let d: Vec<f64> = v.iter().map(|(a, b)| b - a).collect();
            let md = mb - ma;
            let sd = (d.iter().map(|x| (x - md).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
            let se = sd / n.sqrt();
            let z = if se > 0.0 { md / se } else if md == 0.0 { 0.0 } else { f64::INFINITY.copysign(md) };
            rows.push((nm.clone(), v.len(), ma, mb, md, 1.96 * se, z));
        }
        rows.sort_by(|x, y| y.6.abs().total_cmp(&x.6.abs()).then(x.0.cmp(&y.0)));
        println!("  {:<36} {:>4} {:>10} {:>10} {:>10} {:>9} {:>7}", "metric", "n", "A mean", "B mean", "B-A", "±95%", "z");
        for (nm, n, ma, mb, md, ci, z) in rows {
            let flag = if z.abs() >= 3.0 { " **" } else if z.abs() >= 2.0 { " *" } else { "" };
            println!("  {nm:<36} {n:>4} {ma:>10.2} {mb:>10.2} {md:>+10.2} {ci:>9.2} {z:>7.2}{flag}");
        }
    }
    println!("# {:.0} s; * |z| >= 2, ** |z| >= 3 (with many metrics a few * are expected by chance)", start.elapsed().as_secs_f64());
}
