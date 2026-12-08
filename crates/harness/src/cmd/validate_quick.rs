//! `rb validate-quick`: validate in cached chunks of seeds, 95% interval per band.
use super::{Command, Group};
use crate::devtools::{die, tool_opts, Bin, Cache};
use std::collections::BTreeMap;

pub const CMD: Command = Command { name: "validate-quick", group: Group::Dev, run: main, help:
"  rb validate-quick [--chunk N] [--max-runs N]      validate in cached chunks of seeds, 95% interval per band,
                                                    stops when every band is decided
" };

const VQ_USAGE: &str = "rb validate-quick [--bin RB] [--chunk N] [--max-runs N] [--seed0 N] [--no-cache] [validate flags...]
  `rb validate` in chunks of N seeds (default 6: seeds 1-6, 7-12, ...), each chunk a cached
  `RB validate --runs N --seed0 S`. A band's value is the mean of its chunk values, with a 95%
  t-interval from their spread (batch means). Stops once every band is decided, the interval
  inside the band (ok) or outside it (MISS), after at least 3 chunks, or at --max-runs (default
  48). Undecided bands are marked `?`. Metrics that are a minimum or maximum over range bins are
  biased in small chunks: confirm a final result with a full `rb validate`.";

/// Two-sided 95% Student t quantile for `df` degrees of freedom.
fn t95(df: usize) -> f64 {
    const T: [f64; 10] = [12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228];
    if df == 0 { f64::INFINITY } else if df <= 10 { T[df - 1] } else { 1.96 + 2.5 / df as f64 }
}

/// The band lines of a `rb validate` output: (label with its occurrence number, value, lo, hi).
fn band_lines(out: &str) -> Vec<BandValue> {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut v = vec![];
    for l in out.lines() {
        let Some(i) = l.find("   band ") else { continue };
        let left = l[..i].trim_end();
        let Some((label, value)) = left.rsplit_once(' ') else { continue };
        let mut range = l[i + 8..].split('–');
        let (Some(lo), Some(hi)) = (range.next(), range.next()) else { continue };
        let num = |s: &str| s.split_whitespace().next().and_then(|x| x.parse::<f64>().ok());
        let (Some(value), Some(lo), Some(hi)) = (num(value), num(lo), num(hi)) else { continue };
        let label = label.trim().to_string();
        let k = seen.entry(label.clone()).or_default(); *k += 1;
        v.push((if *k > 1 { format!("{label} ({k})") } else { label }, value, lo, hi));
    }
    v
}

fn main(args: &[String]) {
    let args = &args[1..];
    if args.iter().any(|a| a == "-h" || a == "--help") { println!("{VQ_USAGE}"); return }
    let (mut chunk, mut max_runs) = (6u64, 48u64);
    let mut rest = vec![];
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--chunk" => { i += 1; chunk = args.get(i).and_then(|x| x.parse::<u64>().ok()).unwrap_or_else(|| die("--chunk N")).max(1); }
            "--max-runs" => { i += 1; max_runs = args.get(i).and_then(|x| x.parse::<u64>().ok()).unwrap_or_else(|| die("--max-runs N")); }
            a => rest.push(a.to_string()),
        }
        i += 1;
    }
    let o = tool_opts(&rest, 0, None);
    let bin = Bin::new(o.bins.get("--bin").map(String::as_str));
    let cache = Cache::new(o.cache);
    let start = std::time::Instant::now();
    let mut chunks: Vec<Vec<BandValue>> = vec![];
    let mut header = String::new();
    loop {
        let seed0 = o.seed0 + chunks.len() as u64 * chunk;
        let mut a: Vec<String> = vec!["validate".into(), "--runs".into(), chunk.to_string(), "--seed0".into(), seed0.to_string()];
        a.extend(o.rest.iter().cloned());
        let hit = cache.get(&bin, "memo", &a).is_some();
        let out = bin.cached(&cache, "memo", &a, &|out| out.to_string()).unwrap_or_else(|e| die(&e));
        if header.is_empty() { header = out.lines().find(|l| l.starts_with("# build")).unwrap_or("").to_string(); }
        let bands = band_lines(&out);
        if bands.is_empty() { die("no band lines in the validate output") }
        eprintln!("validate-quick: seeds {seed0}..{} {}", seed0 + chunk - 1, if hit { "(stored)" } else { "" });
        chunks.push(bands);
        let k = chunks.len();
        let rows = summarize(&chunks);
        let decided = rows.iter().all(|r| r.4 != "?");
        if (k >= 3 && decided) || (k as u64 + 1) * chunk > max_runs {
            cache.prune();
            println!("{header}");
            println!("== validate-quick: {k} chunks × {chunk} seeds from {} = {} runs per scenario ({:.0} s)", o.seed0, k as u64 * chunk, start.elapsed().as_secs_f64());
            println!("  {:<46} {:>8} {:>7}   {:<15} verdict", "band", "value", "±95%", "band");
            for (label, m, ci, (lo, hi), verdict) in &rows { println!("  {label:<46} {m:8.2} {ci:7.2}   {lo:>6.2}–{hi:<6.2}   {verdict}"); }
            let n = |v: &str| rows.iter().filter(|r| r.4 == v).count();
            println!("  ok {} · MISS {} · undecided {}", n("ok"), n("MISS"), n("?"));
            return
        }
    }
}

/// A band of one chunk: label, value, lo, hi.
type BandValue = (String, f64, f64, f64);
/// A band over the chunks: label, mean, 95% half-width, (lo, hi), verdict.
type BandRow = (String, f64, f64, (f64, f64), &'static str);

/// Per band over the chunks: label, mean, 95% half-width, band, verdict (`ok`, `MISS`, `?`).
fn summarize(chunks: &[Vec<BandValue>]) -> Vec<BandRow> {
    chunks[0].iter().map(|(label, _, lo, hi)| {
        let v: Vec<f64> = chunks.iter().filter_map(|c| c.iter().find(|b| &b.0 == label).map(|b| b.1)).filter(|x| x.is_finite()).collect();
        let n = v.len() as f64;
        let m = v.iter().sum::<f64>() / n.max(1.0);
        let sd = (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
        let ci = if v.len() < 2 { f64::INFINITY } else { t95(v.len() - 1) * sd / n.sqrt() };
        let verdict = if m - ci >= *lo && m + ci <= *hi { "ok" } else if m + ci < *lo || m - ci > *hi { "MISS" } else { "?" };
        (label.clone(), m, ci, (*lo, *hi), verdict)
    }).collect()
}
