//! What the development tools share (docs/08-dev-loop.md; the commands are `cmd/fingerprint.rs`,
//! `cmd/xab.rs`, `cmd/memo.rs`, `cmd/validate_quick.rs`): run fingerprints for byte-identity
//! checks, A/B comparisons of two builds on common random numbers, and a result cache.
//!
//! The tools drive child processes of any `rb` binary (`--bin`, `--a`, `--b`; default this
//! one), so a reference build of an older commit (`tools/refbin.sh`) can be compared with the
//! current one. A child's result is cached under the hash of the binary's bytes and its
//! arguments: the same build and the same run are never simulated twice. A run reading a pack
//! from a directory (`--pack DIR`) is never cached: the files can change while it runs. Everything here is outside the simulation; nothing changes its results.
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

pub(crate) fn die(msg: &str) -> ! { eprintln!("{msg}"); std::process::exit(2) }

/// Output lines that depend on the machine or the build, not on the simulation.
pub(crate) fn volatile(line: &str) -> bool {
    line.starts_with('#') || ["cpu per run", "speed:", "memory:", "wall", "µs/man-s"].iter().any(|k| line.contains(k))
}

// ---------------------------------------------------------------------------------------------
// The result cache.

/// The key of a cached result, shared with tools/rbq (`cache_key`; both are checked against
/// tools/cache-key-fixture.tsv): the kind, the effective work-in-progress policy (`RB_WIP=1`,
/// inherited by the children: it changes the rosters of `all`, validate and batch) and the
/// two doctrine override lists in application order, and the arguments. v3 invalidates
/// results computed before these lists were part of the key.
pub(crate) fn cache_key(kind: &str, wip: bool, off: &str, on: &str, args: &[String]) -> String {
    let mut h = Fnv::new();
    h.bytes(b"rb-cache-key v3\0");
    h.bytes(kind.as_bytes());
    h.bytes(if wip { b"\0wip=1\0" } else { b"\0wip=0\0" });
    for setting in [off, on] { h.bytes(setting.as_bytes()); h.bytes(&[0]); }
    for a in args { h.bytes(a.as_bytes()); h.bytes(&[0]); }
    h.hex()
}

pub(crate) struct Cache { dir: Option<PathBuf> }

impl Cache {
    /// `$RB_RUN_CACHE`, default `~/.cache/rb-runs`; none with `--no-cache`.
    pub(crate) fn new(enabled: bool) -> Cache {
        let dir = enabled.then(|| std::env::var_os("RB_RUN_CACHE").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cache/rb-runs")))).flatten();
        Cache { dir }
    }

    /// A cache in `dir` (tests).
    #[cfg(test)]
    pub(crate) fn at(dir: PathBuf) -> Cache { Cache { dir: Some(dir) } }

    /// The entry of a run; none for a run reading a pack from a directory (`--pack DIR`): its
    /// files can change while the child runs, so the output of one edit could be stored under
    /// the key of the next (such runs are never cached; the built-in packs are in the binary).
    pub(crate) fn path(&self, bin: &Bin, kind: &str, args: &[String]) -> Option<PathBuf> {
        if args.iter().any(|a| a == "--pack" || a.starts_with("--pack=")) { return None }
        let [off, on] = crate::doctrine_overrides();
        Some(self.dir.as_ref()?.join(&bin.hash).join(cache_key(kind, rb_sim::scenario::with_wip(), &off, &on, args)))
    }

    pub(crate) fn get(&self, bin: &Bin, kind: &str, args: &[String]) -> Option<String> { std::fs::read_to_string(self.path(bin, kind, args)?).ok() }

    pub(crate) fn put(&self, bin: &Bin, kind: &str, args: &[String], value: &str) {
        let Some(p) = self.path(bin, kind, args) else { return };
        let tmp = p.with_extension(format!("tmp{}", std::process::id()));
        if std::fs::create_dir_all(p.parent().unwrap()).is_ok() && std::fs::write(&tmp, value).is_ok() { std::fs::rename(&tmp, &p).ok(); }
    }

    /// Keep the results of the 32 most recently used binaries.
    pub(crate) fn prune(&self) {
        let Some(dir) = &self.dir else { return };
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut v: Vec<(std::time::SystemTime, PathBuf)> = rd.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
        v.sort_by_key(|e| std::cmp::Reverse(e.0));
        for (_, p) in v.into_iter().skip(32) { std::fs::remove_dir_all(p).ok(); }
    }
}

/// A binary to run, with the hash of its bytes (the cache key).
pub(crate) struct Bin { pub(crate) path: PathBuf, pub(crate) hash: String }

impl Bin {
    pub(crate) fn new(path: Option<&str>) -> Bin {
        let path = match path { Some(p) => PathBuf::from(p), None => std::env::current_exe().unwrap_or_else(|e| die(&format!("current exe: {e}"))) };
        let bytes = std::fs::read(&path).unwrap_or_else(|e| die(&format!("{}: {e}", path.display())));
        let mut h = Fnv::new(); h.bytes(&bytes);
        Bin { path, hash: h.hex() }
    }

    /// Run with `args`; stdout, or the exit status and stderr.
    pub(crate) fn run(&self, args: &[String]) -> Result<String, String> {
        let out = Command::new(&self.path).args(args).output().map_err(|e| format!("{}: {e}", self.path.display()))?;
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            return Err(format!("{} ({})", err.lines().rev().find(|l| !l.trim().is_empty()).unwrap_or("").trim(), out.status));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// Run through the cache; `digest` reduces the output to what is stored (an error: nothing
    /// usable in the output, not stored).
    pub(crate) fn cached(&self, cache: &Cache, kind: &str, args: &[String], digest: &dyn Fn(&str) -> Result<String, String>) -> Result<String, String> {
        self.cached_valid(cache, kind, args, digest, &|_| true)
    }

    /// `cached`, a stored value used only if `valid` (else the run is made again), a digest stored
    /// only if `valid` (else an error).
    pub(crate) fn cached_valid(&self, cache: &Cache, kind: &str, args: &[String], digest: &dyn Fn(&str) -> Result<String, String>, valid: &dyn Fn(&str) -> bool) -> Result<String, String> {
        if let Some(v) = cache.get(self, kind, args).filter(|v| valid(v)) { return Ok(v) }
        let v = digest(&self.run(args)?)?;
        if !valid(&v) { return Err(format!("unusable result {v:?}")) }
        cache.put(self, kind, args, &v);
        Ok(v)
    }

    /// Whether this binary has the `fingerprint-one` command (state digests).
    pub(crate) fn has_state_digest(&self) -> bool {
        Command::new(&self.path).args(["fingerprint-one", "--limit", "0.1"]).output().map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).starts_with("state ")).unwrap_or(false)
    }

    /// The scenario names the binary knows with the pack flags `pack` (`--pack DIR`, `--era ID`)
    /// of the runs, from its unknown-scenario message; the reason when it lists none (a scenario
    /// file of the pack that does not load is an error, not a shorter list).
    pub(crate) fn scenarios(&self, pack: &[String]) -> Result<Vec<String>, String> {
        let out = Command::new(&self.path).args(["run", "--scenario", "?", "--limit", "0"]).args(pack).output().map_err(|e| format!("{}: {e}", self.path.display()))?;
        let err = String::from_utf8_lossy(&out.stderr);
        err.lines().find_map(|l| l.split_once("known: ").map(|(_, k)| k.split(", ").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect::<Vec<_>>()))
            .filter(|v| !v.is_empty())
            .ok_or_else(|| format!("{}: no scenario list ({})", self.path.display(), err.lines().filter(|l| !l.trim().is_empty()).collect::<Vec<_>>().join(" | ")))
    }
}

/// Run `jobs` on `workers` threads; results in job order.
pub(crate) fn parallel<T: Sync, R: Send>(jobs: Vec<T>, workers: usize, f: &(dyn Fn(&T) -> R + Sync)) -> Vec<R> {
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

pub(crate) fn cores() -> usize { crate::pool::threads() }

/// Options shared by the tools; the arguments they do not know are passed on to every run.
pub(crate) struct ToolOpts { pub(crate) bins: BTreeMap<String, String>, pub(crate) scenarios: Vec<String>, pub(crate) seed0: u64, pub(crate) runs: u64, pub(crate) limit: Option<String>, pub(crate) jobs: usize, pub(crate) cache: bool, pub(crate) mode: Option<String>, pub(crate) rest: Vec<String> }

pub(crate) fn tool_opts(args: &[String], runs: u64, limit: Option<&str>) -> ToolOpts {
    let mut o = ToolOpts { bins: BTreeMap::new(), scenarios: vec![], seed0: 1, runs, limit: limit.map(String::from), jobs: cores(), cache: true, mode: None, rest: vec![] };
    let mut i = 0;
    while i < args.len() {
        let val = |i: &mut usize| { *i += 1; args.get(*i).cloned().unwrap_or_else(|| die(&format!("{} needs a value", args[*i - 1]))) };
        match args[i].as_str() {
            k @ ("--bin" | "--vs" | "--a" | "--b") => { let k = k.to_string(); o.bins.insert(k, val(&mut i)); }
            "--scenario" => { o.scenarios = val(&mut i).split(',').map(String::from).collect(); }
            "--seed" => die("use --seed0 N to choose the first seed of a comparison"),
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

/// The pack flags among the arguments passed on to every run (`--pack DIR`, `--era ID`): the
/// rosters are discovered with them, since a pack read from a directory adds and replaces files.
pub(crate) fn pack_args(rest: &[String]) -> Vec<String> {
    let mut v = vec![];
    for (i, a) in rest.iter().enumerate() {
        if (a == "--pack" || a == "--era") && i + 1 < rest.len() { v.extend([a.clone(), rest[i + 1].clone()]); }
    }
    v
}

/// The scenarios to run. With `--scenario all`: those every binary knows, plus what the first
/// binary has that another lacks (`added`) and what another has that the first lacks
/// (`missing`); never a silent intersection.
pub(crate) struct Roster { pub(crate) names: Vec<String>, pub(crate) added: Vec<String>, pub(crate) missing: Vec<String> }

impl Roster {
    /// The roster lines (`# roster ...`), empty when every binary knows the same scenarios.
    pub(crate) fn lines(&self, first: &str) -> Vec<String> {
        let mut v = vec![];
        if !self.added.is_empty() { v.push(format!("# roster: added in {first} (not compared): {}", self.added.join(", "))); }
        if !self.missing.is_empty() { v.push(format!("# roster: missing from {first} (not compared): {}", self.missing.join(", "))); }
        v
    }
}

pub(crate) fn roster(o: &ToolOpts, bins: &[&Bin], default: &[&str]) -> Roster {
    let want: Vec<String> = if o.scenarios.is_empty() { default.iter().map(|s| s.to_string()).collect() } else { o.scenarios.clone() };
    if !want.iter().any(|s| s == "all") { return Roster { names: want, added: vec![], missing: vec![] } }
    let pack = pack_args(&o.rest);
    let rosters: Vec<Vec<String>> = bins.iter().map(|b| b.scenarios(&pack).unwrap_or_else(|e| die(&format!("could not list the scenarios: {e}")))).collect();
    let first = &rosters[0];
    let names: Vec<String> = first.iter().filter(|s| rosters[1..].iter().all(|r| r.contains(s))).cloned().collect();
    let added: Vec<String> = first.iter().filter(|s| !names.contains(s)).cloned().collect();
    let mut missing: Vec<String> = vec![];
    for r in &rosters[1..] { for s in r { if !first.contains(s) && !missing.contains(s) { missing.push(s.clone()); } } }
    Roster { names, added, missing }
}

/// `roster`, its differences reported on stderr.
pub(crate) fn scenario_list(o: &ToolOpts, bins: &[&Bin], default: &[&str]) -> Vec<String> {
    let r = roster(o, bins, default);
    for l in r.lines(&bins[0].path.display().to_string()) { eprintln!("{l}"); }
    r.names
}

#[cfg(test)]
mod tests {
    use super::cache_key;

    /// The cache key agrees with tools/rbq's on the shared fixture (and rbq's own check of it,
    /// when python3 is there), and differs when only the work-in-progress policy does.
    #[test]
    fn cache_key_fixture() {
        let fixture = include_str!("../../../tools/cache-key-fixture.tsv");
        let mut n = 0;
        for line in fixture.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let mut f = line.split('\t');
            let (key, kind, wip) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
            let (off, on) = (f.next().unwrap(), f.next().unwrap());
            assert_eq!(f.next_back(), Some("END"));
            let args: Vec<String> = f.map(String::from).collect();
            assert_eq!(cache_key(kind, wip == "1", off, on, &args), key, "{line:?}");
            assert_ne!(cache_key(kind, wip != "1", off, on, &args), key, "the WIP policy must change the key: {line:?}");
            n += 1;
        }
        assert!(n >= 10);
        let tools = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools");
        match std::process::Command::new("python3").arg(tools.join("rbq")).arg("_keycheck").arg(tools.join("cache-key-fixture.tsv")).output() {
            Ok(o) => assert!(o.status.success(), "rbq _keycheck: {}", String::from_utf8_lossy(&o.stderr)),
            Err(e) => eprintln!("cache_key_fixture: python3 not run ({e}); the Rust side agrees"),
        }
    }
}
