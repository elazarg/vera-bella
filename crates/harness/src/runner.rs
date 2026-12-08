//! Running the seeds of a command: one run, a batch on the worker pool, and the scenarios of
//! other era packs in child processes (one pack per process, rb-sim `pack`).
use crate::opts::{experiment, scenarios, Opts};
use rb_sim::scenario::Scenario;
use rb_sim::stats::RunSummary;
use std::io::Write;

pub fn run_one(o: &Opts, seed: u64, verbose: bool) -> (rb_sim::Sim, RunSummary) {
    let sc = &scenarios(o)[0];
    experiment(o, sc, seed).run(&(sc.terrain)(), verbose && !o.quiet, o.profile)
}

/// Run seeds in parallel on all cores; results in seed order.
pub fn batch(o: &Opts) -> Vec<RunSummary> { batch_sc(o, &scenarios(o)[0]) }

pub fn batch_sc(o: &Opts, sc: &Scenario) -> Vec<RunSummary> {
    let threads = crate::pool::threads();
    let terrain = std::sync::Arc::new((sc.terrain)());
    let next = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let results = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            let (terrain, next, results, o, sc) = (terrain.clone(), next.clone(), results.clone(), o.clone(), sc.clone());
            s.spawn(move || loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= o.runs { break }
                let (_, r) = experiment(&o, &sc, o.seed0 + i as u64).run(&terrain, false, false);
                results.lock().unwrap().push(r);
                if (i + 1) % 50 == 0 { eprint!("."); }
            });
        }
    });
    eprintln!();
    let mut v = std::mem::take(&mut *results.lock().unwrap());
    v.sort_by_key(|r| r.seed);
    v
}

/// Packs other than the one in use with registry scenarios, when every scenario is wanted
/// (`whole`: `--scenario all` for batch and facing; always for validate and gallery) and no pack
/// was chosen (`--era`, `--pack`): each runs in a child process.
pub fn other_packs(a: &Opts, whole: bool) -> Vec<&'static str> {
    if !whole || a.era.is_some() || a.pack.is_some() || a.child { return vec![] }
    let mut v: Vec<&'static str> = vec![];
    for sc in rb_sim::scenario::registry() { if !rb_sim::pack::in_use(&sc) && !v.contains(&sc.pack) { v.push(sc.pack); } }
    v
}

/// Run the same command for each further pack (`other_packs`) in a child process, `rb <args>
/// --era ID --child`, its standard output after this process's; exits with the first failing
/// child's status. One pack per process (rb-sim `pack`): the role traits a pack installs are
/// process-wide.
pub fn run_other_packs(a: &Opts, args: &[String], whole: bool) {
    for id in other_packs(a, whole) {
        println!("# era pack {id}: scenarios run by `rb ... --era {id}`");
        let _ = std::io::stdout().flush();
        let status = child(args, id).status().unwrap_or_else(|e| { eprintln!("rb --era {id}: {e}"); std::process::exit(1) });
        if !status.success() { std::process::exit(status.code().unwrap_or(1)) }
    }
}

/// `rb <args> --era <id> --child`, this executable.
pub fn child(args: &[String], id: &str) -> std::process::Command {
    let exe = std::env::current_exe().unwrap_or_else(|e| { eprintln!("rb: {e}"); std::process::exit(1) });
    let mut c = std::process::Command::new(exe);
    c.args(args).args(["--era", id, "--child"]);
    c
}
