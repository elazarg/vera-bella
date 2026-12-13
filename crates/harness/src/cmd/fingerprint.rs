//! `rb fingerprint`: one hash per scenario × seed, and with `--vs` which runs of two builds
//! differ; `rb fingerprint-one`, its child.
use super::{Command, Group};
use crate::devtools::{die, parallel, roster, tool_opts, volatile, Bin, Cache, Fnv};

pub const CMD: Command = Command { name: "fingerprint", group: Group::Dev, run: main, help:
"  rb fingerprint [--bin RB] [--vs RB2] [--runs N]   one hash per scenario × seed; with --vs, which runs differ
" };

/// The child of `rb fingerprint` (not listed in the usage).
pub const ONE: Command = Command { name: "fingerprint-one", group: Group::Hidden, run: one, help: "" };

const FP_USAGE: &str = "rb fingerprint [--bin RB] [--vs RB2] [--scenario all|A,B] [--runs N] [--seed0 N] [--limit S|0]
               [--mode state|text] [--jobs N] [--no-cache] [--allow-missing A,B] [run flags...]
  one hash per scenario × seed of a run of RB (default: this binary); with --vs, the same for
  RB2 and the runs that differ. Mode state (default when both binaries have it): the final
  persons, units, event log and summary, every float bit; text: the `run --log` output without
  build, cpu and speed lines (works with any rb binary). Defaults: all scenarios, seeds 1-3,
  --limit 300 (0: each scenario's own limit). With all scenarios, each binary's list is read
  with the runs' --pack/--era; the scenarios only RB has (added) and only RB2 has (missing) are
  printed, and a missing one fails the comparison unless --allow-missing names it. A migration
  check names its scenario and passes --limit 0 (docs/11).";

fn main(args: &[String]) {
    let args = &args[1..];
    if args.iter().any(|a| a == "-h" || a == "--help") { println!("{FP_USAGE}"); return }
    // (a flag of this command alone: not passed on to the runs)
    let mut allow_missing: Vec<String> = vec![];
    let mut rest: Vec<String> = vec![];
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--allow-missing" { i += 1; allow_missing.extend(args.get(i).unwrap_or_else(|| die("--allow-missing A,B")).split(',').map(String::from)); } else { rest.push(args[i].clone()); }
        i += 1;
    }
    let o = tool_opts(&rest, 3, Some("300"));
    let a = Bin::new(o.bins.get("--bin").map(String::as_str));
    let b = o.bins.get("--vs").map(|p| Bin::new(Some(p)));
    let bins: Vec<&Bin> = std::iter::once(&a).chain(b.as_ref()).collect();
    let mode = o.mode.clone().unwrap_or_else(|| if bins.iter().all(|b| b.has_state_digest()) { "state".into() } else { "text".into() });
    if mode != "state" && mode != "text" { die("--mode state|text") }
    let ros = roster(&o, &bins, &["all"]);
    let scs = ros.names.clone();
    let unexpected: Vec<&String> = ros.missing.iter().filter(|s| !allow_missing.contains(s)).collect();
    let cache = Cache::new(o.cache);
    let start = std::time::Instant::now();
    let mut jobs = vec![];
    for (bi, _) in bins.iter().enumerate() { for sc in &scs { for seed in o.seed0..o.seed0 + o.runs { jobs.push((bi, sc.clone(), seed)); } } }
    let res: Vec<Result<String, String>> = parallel(jobs.clone(), o.jobs, &|(bi, sc, seed)| {
        let mut args: Vec<String> = vec![if mode == "state" { "fingerprint-one" } else { "run" }.into(), "--scenario".into(), sc.clone(), "--seed".into(), seed.to_string()];
        if let Some(l) = &o.limit { args.extend(["--limit".into(), l.clone()]); }
        if mode == "text" { args.push("--log".into()); }
        args.extend(o.rest.iter().cloned());
        if mode == "state" { bins[*bi].cached_valid(&cache, "fingerprint-state", &args, &state_digest, &is_digest) }
        else { bins[*bi].cached_valid(&cache, "fingerprint-text", &args, &|out| Ok(text_digest(out)), &is_digest) }
    });
    cache.prune();
    let n = scs.len() * o.runs as usize;
    println!("# fingerprint mode {mode} · {} scenarios × seeds {}..{} · limit {} · {}", scs.len(), o.seed0, o.seed0 + o.runs - 1, o.limit.as_deref().unwrap_or("scenario"), o.rest.join(" "));
    for l in ros.lines("RB") { println!("{l}"); }
    let runs: Vec<(String, u64)> = jobs[..n].iter().map(|j| (j.1.clone(), j.2)).collect();
    let (lines, code) = match &b {
        None => report_one(&runs, &res),
        Some(bb) => {
            let (mut lines, code) = report_vs(&runs, &res[..n], &res[n..]);
            lines.insert(lines.len() - 1, format!("# {} = {}\n# {} = {}", a.path.display(), a.hash, bb.path.display(), bb.hash));
            if !unexpected.is_empty() {
                let differ = lines.iter().filter(|l| l.starts_with("DIFFERS")).count();
                lines.pop();
                lines.push(format!("MISSING: {} scenario(s) of {} not in {}: {} (--allow-missing to accept); {differ} of {n} compared runs differ",
                    unexpected.len(), bb.path.display(), a.path.display(), unexpected.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")));
                for l in &lines { println!("{l}"); }
                std::process::exit(1)
            }
            (lines, code)
        }
    };
    let mut lines = lines;
    if let Some(l) = lines.last_mut().filter(|l| l.starts_with("IDENTICAL")) { *l = format!("{l} ({:.0} s)", start.elapsed().as_secs_f64()); }
    for l in &lines { println!("{l}"); }
    if code != 0 { std::process::exit(code) }
}

/// A run's digest: 32 lowercase hex digits (`Fnv::hex`).
fn is_digest(s: &str) -> bool { s.len() == 32 && s.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c)) }

/// The state digest a `fingerprint-one` child printed; an error when it printed none (a
/// successful child with no digest is not a measurement, and two of them must not compare equal).
fn state_digest(out: &str) -> Result<String, String> {
    out.lines().find_map(|l| l.strip_prefix("state ")).map(|d| d.trim().to_string()).filter(|d| is_digest(d)).ok_or_else(|| "no state digest in the output".to_string())
}

/// The digest of a `run --log` output without its volatile lines (text mode, any binary).
fn text_digest(out: &str) -> String {
    let mut h = Fnv::new();
    for l in out.lines().filter(|l| !volatile(l)) { h.bytes(l.as_bytes()); h.bytes(b"\n"); }
    h.hex()
}

/// One binary: a line per run and the total over every run; the total only when every run gave
/// a digest (else the failed runs are listed and the status is 1).
fn report_one(runs: &[(String, u64)], res: &[Result<String, String>]) -> (Vec<String>, i32) {
    let mut lines = vec![];
    let mut total = Fnv::new();
    for ((sc, seed), r) in runs.iter().zip(res) {
        match r {
            Ok(d) => { lines.push(format!("{sc:<20} {seed:>4} {d}")); total.bytes(format!("{sc} {seed} {d}\n").as_bytes()); }
            Err(e) => lines.push(format!("{sc:<20} {seed:>4} ERROR {e}")),
        }
    }
    let failed = res.iter().filter(|r| r.is_err()).count();
    if failed == 0 { lines.push(format!("total {}", total.hex())); (lines, 0) }
    else { lines.push(format!("INCOMPLETE: {failed} of {} runs failed ({} completed); no total", runs.len(), runs.len() - failed)); (lines, 1) }
}

/// Two binaries: the runs whose digests differ, the runs that failed on either side; the
/// verdict last (IDENTICAL only when every requested run of both was measured and agrees).
fn report_vs(runs: &[(String, u64)], ra: &[Result<String, String>], rb: &[Result<String, String>]) -> (Vec<String>, i32) {
    let mut lines = vec![];
    let (mut differ, mut failed) = (0, 0);
    for (((sc, seed), x), y) in runs.iter().zip(ra).zip(rb) {
        match (x, y) {
            (Ok(x), Ok(y)) if x == y => {}
            (Ok(x), Ok(y)) => { differ += 1; lines.push(format!("DIFFERS {sc:<20} {seed:>4}  {x}  vs  {y}")); }
            _ => {
                failed += 1;
                let side = |r: &Result<String, String>| r.as_ref().map_or_else(|e| format!("ERROR {e}"), |d| d.clone());
                lines.push(format!("FAILED  {sc:<20} {seed:>4}  {}  vs  {}", side(x), side(y)));
            }
        }
    }
    let n = runs.len();
    let verdict = if failed > 0 { format!("INCOMPLETE: {failed} of {n} runs failed on either side, {differ} of the {} measured differ", n - failed) }
        else if differ > 0 { format!("DIFFERENT: {differ} of {n} runs differ") }
        else { format!("IDENTICAL: {n} of {n} runs") };
    lines.push(verdict);
    (lines, (failed > 0 || differ > 0) as i32)
}

/// `rb fingerprint-one [run flags]` (the child of `rb fingerprint`): run one seed and print the
/// state digest: every person, unit and event and the summary (but its wall-clock time),
/// formatted with `{:?}` (floats print their shortest exact form, so equal digests mean equal
/// bits). The `reply` of `MsgReceived` (an export-only record of what a receiver understood,
/// added 2026-12-08), the summary's `lived_s` (2026-12-09), `SignalPlan::flare` (2026-12-09) and empty `Kit::second`/`radio` are cut from the digest so that
/// digests compare with older binaries.
fn one(args: &[String]) {
    use std::fmt::Write;
    let (a, _) = crate::opts::sim_opts(args);
    let (sim, mut r) = crate::runner::run_one(&a, a.cfg.seed, true);
    r.cpu_s = 0.0;
    let mut h = Fnv::new();
    let mut evs = format!("{:?}", sim.w.log.events);
    for k in ["None", "Some(Ack)", "Some(Unable)", "Some(SayAgain)"] { evs = evs.replace(&format!(", reply: {k} }}"), " }"); }
    // (`NerveSummary::lived_s`, added 2026-12-09, derived from the events digested above: cut,
    // so that digests compare with older binaries)
    // (`RunSummary::vehicles`, added 2026-12-09 with the vehicles: cut, the same)
    // (`RunSummary::eng`, added 2026-12-10 with field engineering, docs/20: cut, the same)
    // (`RunSummary::rec` and `Stats::shot_class`, added 2026-12-11 for the general measures,
    // docs/38 §13, read from the events and the men digested above: cut, the same)
    // (emptied first: a big battle's track would make a long string for nothing)
    r.rec = Default::default();
    r.stats.shot_class.clear();
    // (`Stats::shot_sight`, added 2026-12-13 with the sight kept, docs/31 §13: cut, the same)
    r.stats.shot_sight.clear();
    let mut rs = format!("{r:?}").replace(&format!(", rec: {:?}", r.rec), "").replace(&format!(", shot_class: {:?}", r.stats.shot_class), "").replace(", shot_sight: []", "")
        .replace(&format!(", vehicles: {:?}", r.vehicles), "").replace(&format!(", eng: {:?}", r.eng), "");
    while let Some(a) = rs.find(", lived_s: [") { let b = a + rs[a..].find(']').unwrap(); rs.replace_range(a..=b, ""); }
    // (`Kit::second` and `Kit::radio`, added 2026-12-09 with combined arms, docs/15: cut when
    // empty, the same; a man issued either digests differently, as he should)
    let persons = format!("{:?}", sim.w.persons).replace(", second: None, radio: None }", " }");
    // (`Nerve::readiness`, added 2026-12-13 with surprise, docs/37 §10: cut at its default, the
    // same; a man not at his post digests differently, as he should)
    let persons = persons.replace(", readiness: Posts", "");
    // (`WeaponState::sight_m`, added 2026-12-13 with the sight kept, docs/31 §13: cut when
    // none is kept, the same; a man whose sight is set digests differently, as he should)
    let persons = persons.replace(", sight_m: None }", " }");
    // (`SignalPlan::flare`, added 2026-12-09 with lift signals, docs/16 §2.3: cut, the same;
    // a flare fired shows in the events)
    let cut_flare = |mut s: String| { while let Some(a) = s.find(", flare: [") { let b = a + s[a..].find(']').unwrap(); s.replace_range(a..=b, ""); } s };
    let persons = cut_flare(persons);
    let units = cut_flare(format!("{:?}", sim.w.units));
    write!(h, "{:?}|{}|{persons}|{units}|{evs}|{rs}", sim.w.t, sim.w.tick).unwrap();
    println!("state {}", h.hex());
    println!("outcome {:?} after {:.0} s, {} events", r.outcome, r.duration_s, sim.w.log.events.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(n: u64) -> Vec<(String, u64)> { (1..=n).map(|s| ("hedgerow".to_string(), s)).collect() }
    const D1: &str = "0123456789abcdef0123456789abcdef";
    const D2: &str = "fedcba9876543210fedcba9876543210";

    /// The review's cases (938cc52, finding 4): a failed seed among successful ones fails the
    /// single-build total and the comparison; equal runs compare identical.
    #[test]
    fn failed_runs_fail_the_fingerprint() {
        let ok = |d: &str| Ok::<String, String>(d.to_string());
        let res = vec![ok(D1), Err("panicked (exit status: 101)".to_string()), ok(D1)];
        let (lines, code) = report_one(&runs(3), &res);
        assert_eq!(code, 1);
        assert!(lines.last().unwrap().starts_with("INCOMPLETE: 1 of 3 runs failed"), "{lines:?}");
        assert!(!lines.iter().any(|l| l.starts_with("total")));
        let (lines, code) = report_vs(&runs(3), &[ok(D1), ok(D1), ok(D1)], &res);
        assert_eq!(code, 1);
        assert!(lines.iter().any(|l| l.starts_with("FAILED")) && lines.last().unwrap().starts_with("INCOMPLETE"), "{lines:?}");
        let (lines, code) = report_vs(&runs(3), &[ok(D1), ok(D2), ok(D1)], &[ok(D1), ok(D1), ok(D1)]);
        assert_eq!((code, lines.last().unwrap().as_str()), (1, "DIFFERENT: 1 of 3 runs differ"));
        let (lines, code) = report_vs(&runs(3), &[ok(D1), ok(D2), ok(D1)], &[ok(D1), ok(D2), ok(D1)]);
        assert_eq!((code, lines.as_slice()), (0, &["IDENTICAL: 3 of 3 runs".to_string()][..]));
        let (lines, code) = report_one(&runs(2), &[ok(D1), ok(D2)]);
        assert_eq!(code, 0);
        assert!(lines.last().unwrap().starts_with("total "));
    }

    /// A successful child that printed no digest is an error, never `?` (two of them compared
    /// equal), and is neither stored nor taken from the cache.
    #[test]
    fn missing_digest_is_an_error() {
        assert!(state_digest("outcome Timeout after 300 s, 12 events\n").is_err());
        assert!(state_digest("state ?\n").is_err());
        assert_eq!(state_digest(&format!("state {D1}\noutcome X\n")), Ok(D1.to_string()));
        assert!(is_digest(&text_digest("")) && !is_digest("?") && !is_digest("ERROR x"));
        // through a real child: a script that succeeds without a digest
        let dir = std::env::temp_dir().join(format!("rb-fp-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("rb");
        std::fs::write(&exe, "#!/bin/sh\necho 'outcome Timeout after 300 s, 0 events'\n").unwrap();
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap(); }
        let bin = Bin::new(Some(exe.to_str().unwrap()));
        let cache = Cache::at(dir.join("cache"));
        let args: Vec<String> = vec!["fingerprint-one".into(), "--seed".into(), "1".into()];
        assert!(bin.cached_valid(&cache, "fingerprint-state", &args, &state_digest, &is_digest).is_err());
        assert!(cache.get(&bin, "fingerprint-state", &args).is_none(), "nothing stored");
        cache.put(&bin, "fingerprint-state", &args, "?");
        assert!(bin.cached_valid(&cache, "fingerprint-state", &args, &state_digest, &is_digest).is_err(), "a stored `?` is not used");
        std::fs::remove_dir_all(&dir).ok();
    }
}
