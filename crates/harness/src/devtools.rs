//! What the development tools share (docs/08-dev-loop.md; the commands are `cmd/fingerprint.rs`,
//! `cmd/xab.rs`, `cmd/memo.rs`, `cmd/validate_quick.rs`): run fingerprints for byte-identity
//! checks, A/B comparisons of two builds on common random numbers, and a result cache.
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

pub(crate) fn die(msg: &str) -> ! { eprintln!("{msg}"); std::process::exit(2) }

/// Output lines that depend on the machine or the build, not on the simulation.
pub(crate) fn volatile(line: &str) -> bool {
    line.starts_with('#') || ["cpu per run", "speed:", "memory:", "wall", "µs/man-s"].iter().any(|k| line.contains(k))
}

// ---------------------------------------------------------------------------------------------
// The result cache.

pub(crate) struct Cache { dir: Option<PathBuf> }

impl Cache {
    /// `$RB_RUN_CACHE`, default `~/.cache/rb-runs`; none with `--no-cache`.
    pub(crate) fn new(enabled: bool) -> Cache {
        let dir = enabled.then(|| std::env::var_os("RB_RUN_CACHE").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cache/rb-runs")))).flatten();
        Cache { dir }
    }

    pub(crate) fn path(&self, bin: &Bin, kind: &str, args: &[String]) -> Option<PathBuf> {
        let mut h = Fnv::new();
        h.bytes(kind.as_bytes());
        for (i, a) in args.iter().enumerate() {
            h.bytes(a.as_bytes()); h.bytes(&[0]);
            // A pack read from a directory is an input the binary does not contain.
            if i > 0 && args[i - 1] == "--pack" { hash_dir(&mut h, Path::new(a)); }
        }
        Some(self.dir.as_ref()?.join(&bin.hash).join(h.hex()))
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

pub(crate) fn hash_dir(h: &mut Fnv, dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
    v.sort();
    for p in v {
        h.bytes(p.file_name().map(|n| n.as_encoded_bytes()).unwrap_or_default());
        if p.is_dir() { hash_dir(h, &p) } else if let Ok(b) = std::fs::read(&p) { h.bytes(&b) }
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

    /// Run through the cache; `digest` reduces the output to what is stored.
    pub(crate) fn cached(&self, cache: &Cache, kind: &str, args: &[String], digest: &dyn Fn(&str) -> String) -> Result<String, String> {
        if let Some(v) = cache.get(self, kind, args) { return Ok(v) }
        let v = digest(&self.run(args)?);
        cache.put(self, kind, args, &v);
        Ok(v)
    }

    /// Whether this binary has the `fingerprint-one` command (state digests).
    pub(crate) fn has_state_digest(&self) -> bool {
        Command::new(&self.path).args(["fingerprint-one", "--limit", "0.1"]).output().map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).starts_with("state ")).unwrap_or(false)
    }

    /// The scenario names the binary knows (from its unknown-scenario message).
    pub(crate) fn scenarios(&self) -> Vec<String> {
        let out = Command::new(&self.path).args(["run", "--scenario", "?", "--limit", "0"]).output().map(|o| String::from_utf8_lossy(&o.stderr).into_owned()).unwrap_or_default();
        out.lines().find_map(|l| l.split_once("known: ").map(|(_, k)| k.split(", ").map(|s| s.trim().to_string()).collect())).unwrap_or_default()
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

pub(crate) fn scenario_list(o: &ToolOpts, bins: &[&Bin], default: &[&str]) -> Vec<String> {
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
