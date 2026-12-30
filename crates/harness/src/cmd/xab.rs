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
            // The old label counted the same two routes into captivity.
            let key = l[..i].trim();
            let label = key.strip_suffix(" gave themselves up")
                .map_or_else(|| key.to_string(), |side| format!("{side} taken prisoner"));
            m.insert(label, v);
        } else if let Some(rest) = l.trim().strip_prefix("outcome: ") {
            m.insert(format!("outcome {}", rest.split_whitespace().next().unwrap_or("?")), 1.0);
        }
    }
    m
}

/// Older single-run reports suppress whole groups when the count is zero.
/// Require evidence of the same side and leave unavailable ranges and ratios missing.
fn value(m: &BTreeMap<String, f64>, name: &str) -> f64 {
    if let Some(&x) = m.get(name) { return x }
    if name.starts_with("outcome ") { return 0.0 }
    let army = [" taken prisoner", " shells landed", " gun rounds fired",
                " vehicle MG bursts", " gun hits on vehicles"]
        .iter().find_map(|suffix| name.strip_suffix(*suffix))
        .or_else(|| name.strip_prefix("men struck by ")?.strip_suffix(" shells"));
    if army.is_some_and(|side| m.contains_key(&format!("{side} killed"))) { 0.0 } else { f64::NAN }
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
        bins[*bi].cached(&cache, "run", &args, &|out| Ok(out.lines().filter(|l| !volatile(l)).collect::<Vec<_>>().join("\n")))
    });
    cache.prune();
    println!("# xab · A {} · B {}", bins[0].path.display(), bins[1].path.display());
    println!("# {} · seeds {}..{} · {}", scs.join(","), o.seed0, o.seed0 + o.runs - 1, o.rest.join(" "));
    let (mut requested, mut failed) = (0, 0);
    for sc in &scs {
        let p = pairs_of(sc, &jobs, &res);
        requested += p.requested; failed += p.failed.len();
        for (seed, e) in &p.failed { println!("  seed {seed}: {e}"); }
        let (pairs, identical) = (p.pairs, p.identical);
        println!("== {sc}: {} paired seeds of {} requested, {} failed, {identical} identical", pairs.len(), p.requested, p.failed.len());
        let mut names: Vec<&String> = pairs.iter().flat_map(|(a, b)| a.keys().chain(b.keys())).collect();
        names.sort(); names.dedup();
        let mut rows = vec![];
        for nm in names {
            let v: Vec<(f64, f64)> = pairs.iter().map(|(a, b)| (value(a, nm), value(b, nm))).filter(|(a, b)| a.is_finite() && b.is_finite()).collect();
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
    println!("# pairs: {requested} requested, {} completed, {failed} failed", requested - failed);
    if failed > 0 {
        println!("INCOMPLETE: {failed} of {requested} pairs failed; the means above are over the completed pairs only");
        std::process::exit(1)
    }
}

/// The pairs of one scenario: the metrics of both runs of every seed that ran on both binaries,
/// how many of those were identical, and the seeds where either child failed (with its error).
struct Pairs { requested: usize, pairs: Vec<(BTreeMap<String, f64>, BTreeMap<String, f64>)>, identical: usize, failed: Vec<(u64, String)> }

fn pairs_of(sc: &str, jobs: &[(usize, String, u64)], res: &[Result<String, String>]) -> Pairs {
    let mut p = Pairs { requested: 0, pairs: vec![], identical: 0, failed: vec![] };
    for (k, j) in jobs.chunks(2).zip(res.chunks(2)) {
        if k[0].1 != sc { continue }
        p.requested += 1;
        match (&j[0], &j[1]) {
            (Ok(x), Ok(y)) => { p.identical += (x == y) as usize; p.pairs.push((metrics(x), metrics(y))); }
            (x, y) => {
                let e: Vec<String> = [("A", x), ("B", y)].into_iter().filter_map(|(w, r)| r.as_ref().err().map(|e| format!("{w}: {e}"))).collect();
                p.failed.push((k[0].2, e.join("; ")));
            }
        }
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_counts_keep_their_pairs() {
        let counts = |n| {
            let mut text = "  A killed p10 0 median 0 p90 0\n".to_string();
            if n > 0 { text.push_str(&format!("  A gave themselves up p10 {n} median {n} p90 {n}\n")); }
            metrics(&text)
        };
        let name = "A taken prisoner";
        assert_eq!(metrics("  A taken prisoner p10 2 median 2 p90 2")[name], counts(2)[name]);
        let diffs = [(0, 2), (1, 1)].map(|(a, b)| value(&counts(b), name) - value(&counts(a), name));
        assert_eq!(diffs, [2.0, 0.0]);
        assert!(value(&counts(0), "A gun hit range (m)").is_nan());
        assert!(value(&counts(0), "B taken prisoner").is_nan());
    }

    /// The review's cases (938cc52, finding 4): a failed seed among successful ones is counted
    /// (requested 3, completed 2, failed 1), not dropped; equal runs are paired and identical.
    #[test]
    fn failed_pairs_counted() {
        let out = "  incapacitated p10 1 median 2 p90 3\n  outcome: Timeout after 300 s\n".to_string();
        let jobs: Vec<(usize, String, u64)> = (1..=3).flat_map(|s| [(0, "hedgerow".to_string(), s), (1, "hedgerow".to_string(), s)]).collect();
        let mut res: Vec<Result<String, String>> = jobs.iter().map(|_| Ok(out.clone())).collect();
        let p = pairs_of("hedgerow", &jobs, &res);
        assert_eq!((p.requested, p.pairs.len(), p.identical, p.failed.len()), (3, 3, 3, 0));
        assert_eq!(p.pairs[0].0.get("incapacitated"), Some(&2.0));
        res[3] = Err("panicked (exit status: 101)".into());
        let p = pairs_of("hedgerow", &jobs, &res);
        assert_eq!((p.requested, p.pairs.len(), p.identical), (3, 2, 2));
        assert_eq!(p.failed, vec![(2, "B: panicked (exit status: 101)".to_string())]);
        assert_eq!(pairs_of("bocage", &jobs, &res).requested, 0);
    }
}
