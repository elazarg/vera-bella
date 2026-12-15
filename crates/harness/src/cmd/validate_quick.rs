//! `rb validate-quick`: validate in cached chunks of seeds, 95% interval per band.
use super::{Command, Group};
use crate::devtools::{die, tool_opts, Bin, Cache};
use crate::validate::{Stat, STAT_PREFIX};
use std::collections::BTreeMap;

pub const CMD: Command = Command { name: "validate-quick", group: Group::Dev, run: main, help:
"  rb validate-quick [--chunk N] [--max-runs N]      validate in cached chunks of seeds, 95% interval per band,
                                                    uses the specified budget of whole chunks
" };

const VQ_USAGE: &str = "rb validate-quick [--bin RB] [--chunk N] [--max-runs N] [--seed0 N] [--limit S] [--no-cache] [validate flags...]
  `rb validate` in chunks of N seeds (default 6: seeds 1-6, 7-12, ...), each chunk a cached
  `RB validate --runs N --seed0 S --stats`. A band's value pools the chunks' statistics (the full
  validation's value over the same seeds), with a 95% t-interval from the spread of the chunk
  values (batch means, full precision). Uses every whole chunk that fits in --max-runs
  (default 48, at least one chunk). Reference ranges are hints only.
  --limit and the validate flags go to every chunk. The interval of a metric that is a minimum or maximum over
  range bins comes from biased small chunks: confirm a close result with a full `rb validate`.";

/// Two-sided 95% Student t quantile for `df` degrees of freedom.
fn t95(df: usize) -> f64 {
    const T: [f64; 10] = [12.706, 4.303, 3.182, 2.776, 2.571, 2.447, 2.365, 2.306, 2.262, 2.228];
    if df == 0 { f64::INFINITY } else if df <= 10 { T[df - 1] } else { 1.96 + 2.5 / df as f64 }
}

/// A band of one chunk: label (with its occurrence number), value, lo, hi, and its stat when
/// the child printed one (`rb validate --stats`; older binaries print only the rounded value).
#[derive(Clone, Debug)]
struct BandValue { label: String, value: f64, lo: f64, hi: f64, stat: Option<Stat> }

/// Numbers repeated labels: `label (2)`, ...
fn number(seen: &mut BTreeMap<String, usize>, label: &str) -> String {
    let k = seen.entry(label.to_string()).or_default(); *k += 1;
    if *k > 1 { format!("{label} ({k})") } else { label.to_string() }
}

/// The bands of a `rb validate --stats` output, from its full-precision `#stat` lines; without
/// them (a binary before `--stats`), the printed band lines, values rounded to 2 decimals.
fn band_lines(out: &str) -> Vec<BandValue> {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut v = vec![];
    for l in out.lines() {
        let Some(rest) = l.strip_prefix(STAT_PREFIX) else { continue };
        let Some((nums, label)) = rest.split_once(" | ") else { die(&format!("bad stat line: {l}")) };
        let mut w = nums.splitn(4, ' ');
        let mut num = || w.next().and_then(|x| x.parse::<f64>().ok());
        let (Some(lo), Some(hi), Some(value)) = (num(), num(), num()) else { die(&format!("bad stat line: {l}")) };
        let stat = w.next().and_then(Stat::parse).unwrap_or_else(|| die(&format!("bad stat line: {l}")));
        v.push(BandValue { label: number(&mut seen, label.trim()), value, lo, hi, stat: Some(stat) });
    }
    if !v.is_empty() { return v }
    for l in out.lines() {
        let Some(i) = l.find("   band ") else { continue };
        let left = l[..i].trim_end();
        let Some((label, value)) = left.rsplit_once(' ') else { continue };
        let mut range = l[i + 8..].split('–');
        let (Some(lo), Some(hi)) = (range.next(), range.next()) else { continue };
        let num = |s: &str| s.split_whitespace().next().and_then(|x| x.parse::<f64>().ok());
        let (Some(value), Some(lo), Some(hi)) = (num(value), num(lo), num(hi)) else { continue };
        v.push(BandValue { label: number(&mut seen, label.trim()), value, lo, hi, stat: None });
    }
    v
}

fn main(args: &[String]) {
    let args = &args[1..];
    if args.iter().any(|a| a == "-h" || a == "--help") { println!("{VQ_USAGE}"); return }
    let p = plan(args).unwrap_or_else(|e| die(&e));
    let (chunk, max_runs) = (p.chunk, p.max_runs);
    let o = &p.o;
    let bin = Bin::new(o.bins.get("--bin").map(String::as_str));
    let cache = Cache::new(o.cache);
    let start = std::time::Instant::now();
    let mut chunks: Vec<Vec<BandValue>> = vec![];
    let mut header = String::new();
    loop {
        let seed0 = o.seed0 + chunks.len() as u64 * chunk;
        let a = p.child_args(seed0);
        let hit = cache.get(&bin, "memo", &a).is_some();
        let out = bin.cached(&cache, "memo", &a, &|out| Ok(out.to_string())).unwrap_or_else(|e| die(&e));
        if header.is_empty() { header = out.lines().find(|l| l.starts_with("# build")).unwrap_or("").to_string(); }
        let bands = band_lines(&out);
        if bands.is_empty() { die("no band lines in the validate output") }
        if bands[0].stat.is_none() && chunks.is_empty() { eprintln!("validate-quick: no #stat lines (binary before `validate --stats`): means of the rounded chunk values"); }
        eprintln!("validate-quick: seeds {seed0}..{} {}", seed0 + chunk - 1, if hit { "(stored)" } else { "" });
        chunks.push(bands);
        let k = chunks.len();
        for line in out.lines().filter(|l| l.starts_with("  window ")) {
            println!("  seeds {seed0}..{} · {}", seed0 + chunk - 1, line.trim());
        }
        if k as u64 >= max_runs / chunk {
            cache.prune();
            println!("{header}");
            println!("== validate-quick: {k} chunks × {chunk} seeds from {} = {} runs per scenario ({:.0} s)", o.seed0, k as u64 * chunk, start.elapsed().as_secs_f64());
            println!("  {:<46} {:>8} {:>7}   reference (hint only)", "measurement", "value", "±95%");
            for (label, m, ci, (lo, hi)) in summarize(&chunks) {
                println!("  {label:<46} {m:8.3} {ci:7.3}   {lo:>6.2}–{hi:<6.2}");
            }
            return
        }
    }
}

/// What `validate-quick` runs: chunks of `chunk` seeds, at most `max_runs` seeds, each chunk
/// a child `validate` with the effective validation flags (the time limit too).
struct Plan { chunk: u64, max_runs: u64, limit: Option<String>, o: crate::devtools::ToolOpts }

/// The plan of the arguments; an error for a budget smaller than one chunk (no chunk would be
/// run whole: the interval needs equal-sized chunks) and for flags that only the other tools
/// take (`--runs`: the chunks decide; `--scenario`: `--only S` selects scenarios of validate).
fn plan(args: &[String]) -> Result<Plan, String> {
    let (mut chunk, mut max_runs, mut limit) = (6u64, 48u64, None);
    let mut rest = vec![];
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].clone();
        let mut val = |what: &str| { i += 1; args.get(i).cloned().ok_or_else(|| format!("{what} needs a value")) };
        match flag.as_str() {
            "--chunk" => { chunk = val("--chunk N")?.parse::<u64>().map_err(|_| "--chunk N")?.max(1); }
            "--max-runs" => { max_runs = val("--max-runs N")?.parse::<u64>().map_err(|_| "--max-runs N")?; }
            // (forwarded as given: `0`, each scenario's own limit, too)
            "--limit" => { let v = val("--limit S")?; v.parse::<f64>().map_err(|_| format!("--limit {v}: seconds"))?; limit = Some(v); }
            "--runs" | "--seeds" => return Err("validate-quick: --runs is set by the chunks (--chunk N, --max-runs N)".into()),
            "--scenario" => return Err("validate-quick: --scenario is not a validate flag (--only S[,S...] selects scenarios)".into()),
            a => rest.push(a.to_string()),
        }
        i += 1;
    }
    if max_runs < chunk { return Err(format!("validate-quick: --max-runs {max_runs} is less than one chunk of {chunk} seeds (--chunk N)")) }
    Ok(Plan { chunk, max_runs, limit, o: tool_opts(&rest, 0, None) })
}

impl Plan {
    /// The child invocation of the chunk starting at `seed0`.
    fn child_args(&self, seed0: u64) -> Vec<String> {
        let mut a: Vec<String> = vec!["validate".into(), "--runs".into(), self.chunk.to_string(), "--seed0".into(), seed0.to_string(), "--stats".into()];
        if let Some(l) = &self.limit { a.extend(["--limit".into(), l.clone()]); }
        a.extend(self.o.rest.iter().cloned());
        a
    }
}

/// A band over the chunks: label, value, 95% half-width, (lo, hi).
type BandRow = (String, f64, f64, (f64, f64));

/// The value of a band over the chunks: the pooled stat's (equal to a full validation over the
/// same seeds), else (no stats) the mean of the chunk values.
fn pooled(bs: &[&BandValue]) -> f64 {
    let stats: Option<Vec<&Stat>> = bs.iter().map(|b| b.stat.as_ref()).collect();
    match stats {
        Some(st) if !st.is_empty() => st[1..].iter().try_fold(st[0].clone(), |a, b| a.pool(b)).unwrap_or_else(|e| die(&e)).value(),
        _ => { let v: Vec<f64> = bs.iter().map(|b| b.value).filter(|x| x.is_finite()).collect(); v.iter().sum::<f64>() / v.len() as f64 }
    }
}

/// Per band over the chunks: label, value (`pooled`), 95% half-width from the spread of the
/// chunk values, reference band.
fn summarize(chunks: &[Vec<BandValue>]) -> Vec<BandRow> {
    chunks[0].iter().map(|first| {
        let (label, lo, hi) = (&first.label, first.lo, first.hi);
        let bs: Vec<&BandValue> = chunks.iter().filter_map(|c| c.iter().find(|b| &b.label == label)).collect();
        let m = pooled(&bs);
        let v: Vec<f64> = bs.iter().map(|b| b.value).filter(|x| x.is_finite()).collect();
        let n = v.len() as f64;
        let mean = v.iter().sum::<f64>() / n.max(1.0);
        let sd = (v.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
        let ci = if v.len() < 2 { f64::INFINITY } else { t95(v.len() - 1) * sd / n.sqrt() };
        (label.clone(), m, ci, (lo, hi))
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate::Fin;

    fn band(label: &str, value: f64, stat: Option<Stat>) -> BandValue { BandValue { label: label.into(), value, lo: 0.0, hi: 0.2, stat } }

    /// The review's cases: two chunks of 1 of 1 and 0 of 9 pool to 10%, not 50%; three chunks of
    /// 0.204 retain their full precision.
    #[test]
    fn pooled_and_full_precision() {
        let r = |a: f64, b: f64| Stat::new(Fin::RatioMax1, vec![a, b]);
        let rows = summarize(&[vec![band("x", 1.0, Some(r(1.0, 1.0)))], vec![band("x", 0.0, Some(r(0.0, 9.0)))]]);
        assert_eq!(rows[0].1, 0.1);
        let c = || vec![band("x", 0.204, Some(r(204.0, 1000.0)))];
        let rows = summarize(&[c(), c(), c()]);
        assert_eq!(rows[0].1, 0.204);
        assert!(pooled(&[&band("empty", f64::NAN, None)]).is_nan());
    }

    fn argv(s: &str) -> Vec<String> { s.split_whitespace().map(String::from).collect() }

    /// The review's case (938cc52, finding 3): `--limit 60` reaches every child, after the seed
    /// range; a budget below one chunk is refused before any child runs.
    #[test]
    fn child_args_carry_the_limit() {
        let p = plan(&argv("--limit 60 --chunk 4 --only bocage --no-cache")).unwrap();
        assert_eq!(p.child_args(1), argv("validate --runs 4 --seed0 1 --stats --limit 60 --only bocage"));
        assert_eq!(p.child_args(5), argv("validate --runs 4 --seed0 5 --stats --limit 60 --only bocage"));
        assert!(!p.o.cache);
        assert_eq!(plan(&argv("--limit 0")).unwrap().child_args(7), argv("validate --runs 6 --seed0 7 --stats --limit 0"));
        assert_eq!(plan(&argv("")).unwrap().child_args(1), argv("validate --runs 6 --seed0 1 --stats"));
        assert!(plan(&argv("--chunk 6 --max-runs 2")).is_err());
        assert!(plan(&argv("--chunk 6 --max-runs 6")).is_ok());
        assert!(plan(&argv("--runs 12")).is_err() && plan(&argv("--scenario bocage")).is_err() && plan(&argv("--limit x")).is_err());
    }

    /// `#stat` lines round-trip through `band_lines`, labels numbered as repeated.
    #[test]
    fn stat_lines_parsed() {
        let st = Stat { fin: Fin::PhMin, sums: vec![3.0, 1000.0, 0.1 + 0.2, 7.0], consts: vec![0.75, 1.0 / 3.0] };
        let out = format!("  a label   0.10   band ...\n{STAT_PREFIX}0.0 0.2 {:?} {} | a label\n{STAT_PREFIX}0.0 0.2 NaN mean 0.0,0.0 - | a label\n", st.value(), st.line());
        let b = band_lines(&out);
        assert_eq!(b.len(), 2);
        assert_eq!((b[0].label.as_str(), b[0].value, b[0].stat.as_ref()), ("a label", st.value(), Some(&st)));
        assert_eq!(b[1].label, "a label (2)");
        assert!(b[1].value.is_nan() && b[1].stat.as_ref().unwrap().value().is_nan());
    }
}
