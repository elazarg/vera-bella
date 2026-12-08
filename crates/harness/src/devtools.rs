//! Development tools (docs/08-dev-loop.md): run fingerprints for byte-identity checks, A/B
//! comparisons of two builds on common random numbers, and a result cache.
//!
//! The tools drive child processes of any `rb` binary (`--bin`, `--a`, `--b`; default this
//! one), so a reference build of an older commit (`tools/refbin.sh`) can be compared with the
//! current one. A child's result is cached under the hash of the binary's bytes and its
//! arguments (plus the files of a `--pack DIR`): the same build and the same run are never
//! simulated twice. Everything here is outside the simulation; nothing changes its results.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

/// 128-bit FNV-1a in two lanes (fixed across toolchains, unlike `DefaultHasher`: fingerprints
/// printed by two different builds must hash alike).
#[derive(Clone)]
pub(crate) struct Fnv(u64, u64);

impl Fnv {
    pub(crate) fn new() -> Fnv { Fnv(0xcbf2_9ce4_8422_2325, 0x6c62_272e_07bb_0142) }
    pub(crate) fn bytes(&mut self, b: &[u8]) {
        for &x in b {
            self.0 = (self.0 ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3);
            self.1 = (self.1 ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(5);
        }
    }
    pub(crate) fn hex(&self) -> String { format!("{:016x}{:016x}", self.0, self.1) }
}

impl std::fmt::Write for Fnv {
    fn write_str(&mut self, s: &str) -> std::fmt::Result { self.bytes(s.as_bytes()); Ok(()) }
}

fn die(msg: &str) -> ! { eprintln!("{msg}"); std::process::exit(2) }

/// Output lines that depend on the machine or the build, not on the simulation.
fn volatile(line: &str) -> bool {
    line.starts_with('#') || ["cpu per run", "speed:", "memory:", "wall", "µs/man-s"].iter().any(|k| line.contains(k))
}

// ---------------------------------------------------------------------------------------------
// The result cache.

struct Cache { dir: Option<PathBuf> }

impl Cache {
    /// `$RB_RUN_CACHE`, default `~/.cache/rb-runs`; none with `--no-cache`.
    fn new(enabled: bool) -> Cache {
        let dir = enabled.then(|| std::env::var_os("RB_RUN_CACHE").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cache/rb-runs")))).flatten();
        Cache { dir }
    }

    fn path(&self, bin: &Bin, kind: &str, args: &[String]) -> Option<PathBuf> {
        let mut h = Fnv::new();
        h.bytes(kind.as_bytes());
        for (i, a) in args.iter().enumerate() {
            h.bytes(a.as_bytes()); h.bytes(&[0]);
            // A pack read from a directory is an input the binary does not contain.
            if i > 0 && args[i - 1] == "--pack" { hash_dir(&mut h, Path::new(a)); }
        }
        Some(self.dir.as_ref()?.join(&bin.hash).join(h.hex()))
    }

    fn get(&self, bin: &Bin, kind: &str, args: &[String]) -> Option<String> { std::fs::read_to_string(self.path(bin, kind, args)?).ok() }

    fn put(&self, bin: &Bin, kind: &str, args: &[String], value: &str) {
        let Some(p) = self.path(bin, kind, args) else { return };
        let tmp = p.with_extension(format!("tmp{}", std::process::id()));
        if std::fs::create_dir_all(p.parent().unwrap()).is_ok() && std::fs::write(&tmp, value).is_ok() { std::fs::rename(&tmp, &p).ok(); }
    }

    /// Keep the results of the 32 most recently used binaries.
    fn prune(&self) {
        let Some(dir) = &self.dir else { return };
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut v: Vec<(std::time::SystemTime, PathBuf)> = rd.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.0));
        for (_, p) in v.into_iter().skip(32) { std::fs::remove_dir_all(p).ok(); }
    }
}

fn hash_dir(h: &mut Fnv, dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    v.sort();
    for p in v {
        h.bytes(p.file_name().map(|n| n.as_encoded_bytes()).unwrap_or_default());
        if p.is_dir() { hash_dir(h, &p) } else if let Ok(b) = std::fs::read(&p) { h.bytes(&b) }
    }
}

/// A binary to run, with the hash of its bytes (the cache key).
struct Bin { path: PathBuf, hash: String }

impl Bin {
    fn new(path: Option<&str>) -> Bin {
        let path = match path { Some(p) => PathBuf::from(p), None => std::env::current_exe().unwrap_or_else(|e| die(&format!("current exe: {e}"))) };
        let bytes = std::fs::read(&path).unwrap_or_else(|e| die(&format!("{}: {e}", path.display())));
        let mut h = Fnv::new(); h.bytes(&bytes);
        Bin { path, hash: h.hex() }
    }

    /// Run with `args`; stdout, or the exit status and stderr.
    fn run(&self, args: &[String]) -> Result<String, String> {
        let out = Command::new(&self.path).args(args).output().map_err(|e| format!("{}: {e}", self.path.display()))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("{} ({})", err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim(), out.status));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Run through the cache; `digest` reduces the output to what is stored.
    fn cached(&self, cache: &Cache, kind: &str, args: &[String], digest: &dyn Fn(&str) -> String) -> Result<String, String> {
        if let Some(v) = cache.get(self, kind, args) { return Ok(v) }
        let v = digest(&self.run(args)?);
        cache.put(self, kind, args, &v);
        Ok(v)
    }

    /// Whether this binary has the `fingerprint-one` command (state digests).
    fn has_state_digest(&self) -> bool {
        Command::new(&self.path).args(["fingerprint-one", "--limit", "0.1"]).output().map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).starts_with("state ")).unwrap_or(false)
    }

    /// The scenario names the binary knows (from its unknown-scenario message).
    fn scenarios(&self) -> Vec<String> {
        let out = Command::new(&self.path).args(["run", "--scenario", "?", "--limit", "0"]).output().map(|o| String::from_utf8_lossy(&o.stderr).into_owned()).unwrap_or_default();
        out.lines().find_map(|l| l.split_once("known: ").map(|(_, k)| k.split(", ").map(|s| s.trim().to_string()).collect())).unwrap_or_default()
    }
}

/// Run `jobs` on `workers` threads; results in job order.
fn parallel<T: Sync, R: Send>(jobs: Vec<T>, workers: usize, f: &(dyn Fn(&T) -> R + Sync)) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out: Vec<std::sync::Mutex<Option<R>>> = jobs.iter().map(|_| std::sync::Mutex::new(None)).collect();
    std::thread::scope(|s| {
        for _ in 0..workers.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= jobs.len() { break }
                *out[i].lock().unwrap() = Some(f(&jobs[i]));
            });
        }
    });
    out.into_iter().map(|m| m.into_inner().unwrap().unwrap()).collect()
}

fn cores() -> usize { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4) }

/// Options shared by the tools; the arguments they do not know are passed on to every run.
struct ToolOpts { bins: BTreeMap<String, String>, scenarios: Vec<String>, seed0: u64, runs: u64, limit: Option<String>, jobs: usize, cache: bool, mode: Option<String>, rest: Vec<String> }

fn tool_opts(args: &[String], runs: u64, limit: Option<&str>) -> ToolOpts {
    let mut o = ToolOpts { bins: BTreeMap::new(), scenarios: vec![], seed0: 1, runs, limit: limit.map(String::from), jobs: cores(), cache: true, mode: None, rest: vec![] };
    let mut i = 0;
    while i < args.len() {
        let val = |i: &mut usize| { *i += 1; args.get(*i).cloned().unwrap_or_else(|| die(&format!("{} needs a value", args[*i - 1]))) };
        match args[i].as_str() {
            k @ ("--bin" | "--vs" | "--a" | "--b") => { let k = k.to_string(); o.bins.insert(k, val(&mut i)); }
            "--scenario" => { o.scenarios = val(&mut i).split(',').map(String::from).collect(); }
            "--seed0" => { o.seed0 = val(&mut i).parse().unwrap_or_else(|_| die("--seed0 N")); }
            "--runs" | "--seeds" => { o.runs = val(&mut i).parse().unwrap_or_else(|_| die("--runs N")); }
            "--limit" => { let v = val(&mut i); o.limit = (v != "0").then_some(v); }
            "--jobs" => { o.jobs = val(&mut i).parse().unwrap_or_else(|_| die("--jobs N")); }
            "--mode" => { o.mode = Some(val(&mut i)); }
            "--no-cache" => o.cache = false,
            a => o.rest.push(a.to_string()),
        }
        i += 1;
    }
    o
}

fn scenario_list(o: &ToolOpts, bins: &[&Bin], default: &[&str]) -> Vec<String> {
    let want: Vec<String> = if o.scenarios.is_empty() { default.iter().map(|s| s.to_string()).collect() } else { o.scenarios.clone() };
    if want.iter().any(|s| s == "all") {
        // Every scenario every binary knows.
        let mut known = bins[0].scenarios();
        for b in &bins[1..] { let k = b.scenarios(); known.retain(|s| k.contains(s)); }
        if known.is_empty() { die("could not list the binary's scenarios") }
        return known
    }
    want
}

// ---------------------------------------------------------------------------------------------
// rb fingerprint

const FP_USAGE: &str = "rb fingerprint [--bin RB] [--vs RB2] [--scenario all|A,B] [--runs N] [--seed0 N] [--limit S|0]
               [--mode state|text] [--jobs N] [--no-cache] [run flags...]
  one hash per scenario × seed of a run of RB (default: this binary); with --vs, the same for
  RB2 and the runs that differ. Mode state (default when both binaries have it): the final
  persons, units, event log and summary, every float bit; text: the `run --log` output without
  build, cpu and speed lines (works with any rb binary). Defaults: all scenarios, seeds 1-3,
  --limit 300.";

pub(crate) fn fingerprint(args: &[String]) {
    if args.iter().any(|a| a == "-h" || a == "--help") { println!("{FP_USAGE}"); return }
    let o = tool_opts(args, 3, Some("300"));
    let a = Bin::new(o.bins.get("--bin").map(String::as_str));
    let b = o.bins.get("--vs").map(|p| Bin::new(Some(p)));
    let bins: Vec<&Bin> = std::iter::once(&a).chain(b.as_ref()).collect();
    let mode = o.mode.clone().unwrap_or_else(|| if bins.iter().all(|b| b.has_state_digest()) { "state".into() } else { "text".into() });
    if mode != "state" && mode != "text" { die("--mode state|text") }
    let scs = scenario_list(&o, &bins, &["all"]);
    let cache = Cache::new(o.cache);
    let start = std::time::Instant::now();
    let mut jobs = vec![];
    for (bi, _) in bins.iter().enumerate() { for sc in &scs { for seed in o.seed0..o.seed0 + o.runs { jobs.push((bi, sc.clone(), seed)); } } }
    let res = parallel(jobs.clone(), o.jobs, &|(bi, sc, seed)| {
        let mut args: Vec<String> = vec![if mode == "state" { "fingerprint-one" } else { "run" }.into(), "--scenario".into(), sc.clone(), "--seed".into(), seed.to_string()];
        if let Some(l) = &o.limit { args.extend(["--limit".into(), l.clone()]); }
        if mode == "text" { args.push("--log".into()); }
        args.extend(o.rest.iter().cloned());
        bins[*bi].cached(&cache, &format!("fingerprint-{mode}"), &args, &|out| {
            if mode == "state" { return out.lines().find_map(|l| l.strip_prefix("state ")).unwrap_or("?").to_string() }
            let mut h = Fnv::new();
            for l in out.lines().filter(|l| !volatile(l)) { h.bytes(l.as_bytes()); h.bytes(b"\n"); }
            h.hex()
        }).unwrap_or_else(|e| format!("ERROR {e}"))
    });
    cache.prune();
    let n = scs.len() * o.runs as usize;
    let mut total = Fnv::new();
    for (j, r) in jobs[..n].iter().zip(&res[..n]) { total.bytes(format!("{} {} {r}\n", j.1, j.2).as_bytes()); }
    println!("# fingerprint mode {mode} · {} scenarios × seeds {}..{} · limit {} · {}", scs.len(), o.seed0, o.seed0 + o.runs - 1, o.limit.as_deref().unwrap_or("scenario"), o.rest.join(" "));
    match &b {
        None => {
            for (j, r) in jobs.iter().zip(&res) { println!("{:<20} {:>4} {r}", j.1, j.2); }
            println!("total {}", total.hex());
        }
        Some(bb) => {
            let diff: Vec<usize> = (0..n).filter(|&i| res[i] != res[n + i] || res[i].starts_with("ERROR")).collect();
            for &i in &diff { println!("DIFFERS {:<20} {:>4}  {}  vs  {}", jobs[i].1, jobs[i].2, res[i], res[n + i]); }
            println!("# {} = {}\n# {} = {}", a.path.display(), a.hash, bb.path.display(), bb.hash);
            if diff.is_empty() { println!("IDENTICAL: {n} of {n} runs ({:.0} s)", start.elapsed().as_secs_f64()); } else { println!("DIFFERENT: {} of {n} runs differ", diff.len()); std::process::exit(1) }
        }
    }
}

/// `rb fingerprint-one [run flags]` (the child of `rb fingerprint`): run one seed and print the
/// state digest: every person, unit and event and the summary (but its wall-clock time),
/// formatted with `{:?}` (floats print their shortest exact form, so equal digests mean equal
/// bits).
pub(crate) fn fingerprint_one(a: &super::Opts) {
    use std::fmt::Write;
    let (sim, mut r) = super::run_one(a, a.cfg.seed, true);
    r.cpu_s = 0.0;
    let mut h = Fnv::new();
    write!(h, "{:?}|{}|{:?}|{:?}|{:?}|{r:?}", sim.w.t, sim.w.tick, sim.w.persons, sim.w.units, sim.w.log.events).unwrap();
    println!("state {}", h.hex());
    println!("outcome {:?} after {:.0} s, {} events", r.outcome, r.duration_s, sim.w.log.events.len());
}

// ---------------------------------------------------------------------------------------------
// rb xab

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

pub(crate) fn xab(args: &[String]) {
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

// ---------------------------------------------------------------------------------------------
// rb memo

const MEMO_USAGE: &str = "rb memo [--bin RB] [--no-cache] -- COMMAND [ARGS...]
  run `RB COMMAND ARGS` (default RB: this binary) through the result cache and print its
  standard output: the same binary bytes and arguments give the stored output at once.
  For deterministic commands only (validate, batch, cqb, drill, lodcheck, run).";

pub(crate) fn memo(args: &[String]) {
    let Some(sep) = args.iter().position(|a| a == "--") else { println!("{MEMO_USAGE}"); return };
    let o = tool_opts(&args[..sep], 0, None);
    let bin = Bin::new(o.bins.get("--bin").map(String::as_str));
    let cache = Cache::new(o.cache);
    let cmd = &args[sep + 1..];
    if cmd.is_empty() { die(MEMO_USAGE) }
    if cache.get(&bin, "memo", cmd).is_some() { eprintln!("memo: stored result of {} {}", bin.path.display(), cmd.join(" ")); }
    match bin.cached(&cache, "memo", cmd, &|out| out.to_string()) {
        Ok(out) => { print!("{out}"); cache.prune(); }
        Err(e) => die(&e),
    }
}

// ---------------------------------------------------------------------------------------------
// rb validate-quick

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

pub(crate) fn validate_quick(args: &[String]) {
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
