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
    for l in ros.lines("RB") { println!("{l}"); }
    match &b {
        None => {
            for (j, r) in jobs.iter().zip(&res) { println!("{:<20} {:>4} {r}", j.1, j.2); }
            println!("total {}", total.hex());
        }
        Some(bb) => {
            let diff: Vec<usize> = (0..n).filter(|&i| res[i] != res[n + i] || res[i].starts_with("ERROR")).collect();
            for &i in &diff { println!("DIFFERS {:<20} {:>4}  {}  vs  {}", jobs[i].1, jobs[i].2, res[i], res[n + i]); }
            println!("# {} = {}\n# {} = {}", a.path.display(), a.hash, bb.path.display(), bb.hash);
            if !unexpected.is_empty() {
                println!("MISSING: {} scenario(s) of {} not in {}: {} (--allow-missing to accept); {} of {n} compared runs differ",
                    unexpected.len(), bb.path.display(), a.path.display(), unexpected.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "), diff.len());
                std::process::exit(1)
            }
            if diff.is_empty() { println!("IDENTICAL: {n} of {n} runs ({:.0} s)", start.elapsed().as_secs_f64()); } else { println!("DIFFERENT: {} of {n} runs differ", diff.len()); std::process::exit(1) }
        }
    }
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
    let mut rs = format!("{r:?}").replace(&format!(", vehicles: {:?}", r.vehicles), "");
    while let Some(a) = rs.find(", lived_s: [") { let b = a + rs[a..].find(']').unwrap(); rs.replace_range(a..=b, ""); }
    // (`Kit::second` and `Kit::radio`, added 2026-12-09 with combined arms, docs/15: cut when
    // empty, the same; a man issued either digests differently, as he should)
    let persons = format!("{:?}", sim.w.persons).replace(", second: None, radio: None }", " }");
    // (`SignalPlan::flare`, added 2026-12-09 with lift signals, docs/16 §2.3: cut, the same;
    // a flare fired shows in the events)
    let cut_flare = |mut s: String| { while let Some(a) = s.find(", flare: [") { let b = a + s[a..].find(']').unwrap(); s.replace_range(a..=b, ""); } s };
    let persons = cut_flare(persons);
    let units = cut_flare(format!("{:?}", sim.w.units));
    write!(h, "{:?}|{}|{persons}|{units}|{evs}|{rs}", sim.w.t, sim.w.tick).unwrap();
    println!("state {}", h.hex());
    println!("outcome {:?} after {:.0} s, {} events", r.outcome, r.duration_s, sim.w.log.events.len());
}
