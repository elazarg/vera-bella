//! `rb drill`: the training-field measures.
use super::{Command, Group};
use crate::{build, opts::{sim_opts, Opts}, pool};
use rb_sim::scenario::{Quality, ScenarioConfig};

pub const CMD: Command = Command { name: "drill", group: Group::Sim, run: main, help:
"  rb drill  [--runs N] [--scenario NAME|all]        training field: measures of order (spacing, shape, cohesion,
            [--combat]                              signal response, rushes, leader place, jitter, idle, refusals)
            [--umpire-casualties rate=1/120s]       by training level (green, trained, veteran); --combat: the
            [--umpire-kill ROLE@T] [--umpire-wound ROLE@T]  same on bocage, hedgerow, meeting before/after first shot
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    // (the default scenario of the options is not a selection: no --scenario means every drill)
    let chosen = args.iter().any(|x| x == "--scenario");
    drill_cmd(&a, chosen);
}

/// `rb drill`: the training-field measures for each drill (or, with --combat, for the combat
/// scenarios split at the first shot), by training level of the exercising side.
/// `chosen`: a scenario was named (`--scenario X`: X alone, whatever its name; `all`: every drill).
fn drill_cmd(a: &Opts, chosen: bool) {
    use rb_sim::drills::{run_measured, summary_rows, DrillMetrics, Phase};
    println!("# build {}", build());
    let runs = if a.runs == 200 { 12 } else { a.runs };
    let names: Vec<String> = if a.combat { ["bocage", "hedgerow", "meeting"].iter().map(|s| s.to_string()).collect() }
        else if chosen && a.scenario != "all" { vec![a.scenario.clone()] }
        else { rb_sim::drills::registry().iter().map(|s| s.name.to_string()).collect() };
    let levels = [("green", Quality::GREEN), ("trained", Quality::TRAINED), ("veteran", Quality::VETERAN)];
    for name in names {
        let sc = rb_sim::scenario::find(&name).unwrap_or_else(|| { eprintln!("unknown scenario {name}"); std::process::exit(2) });
        println!("== {} — {}", sc.name, sc.summary);
        let side = sc.attacker;
        let terrain = std::sync::Arc::new((sc.terrain)());
        let mut cols: Vec<(String, Vec<DrillMetrics>)> = vec![];
        for (ln, q) in levels {
            let mut cfg = a.cfg.clone();
            cfg.quality[(side.0 as usize).min(cfg.quality.len() - 1)] = q;
            if cfg.time_limit_s == ScenarioConfig::default().time_limit_s && !a.combat { cfg.time_limit_s = 1200.0; }
            let threads = pool::threads();
            let next = std::sync::atomic::AtomicUsize::new(0);
            let res = std::sync::Mutex::new(Vec::new());
            std::thread::scope(|s| { for _ in 0..threads { s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= runs { break }
                let mut c = cfg.clone(); c.seed = a.seed0 + i as u64;
                let (_, m) = run_measured(&sc, &c, &terrain, side, &a.umpire, a.combat);
                res.lock().unwrap().push((i, m));
            }); } });
            let mut res = res.into_inner().unwrap(); res.sort_by_key(|x| x.0);
            let phases: Vec<Phase> = res.first().map(|r| r.1.iter().map(|x| x.0).collect()).unwrap_or_default();
            for ph in phases {
                let ms: Vec<DrillMetrics> = res.iter().flat_map(|r| r.1.iter().filter(|x| x.0 == ph).map(|x| x.1.clone())).collect();
                let label = if ph == Phase::All { ln.to_string() } else { format!("{ln} {}", if ph == Phase::PreContact { "pre" } else { "contact" }) };
                cols.push((label, ms));
            }
        }
        let tables: Vec<Vec<(String, String)>> = cols.iter().map(|(_, ms)| summary_rows(&ms.iter().collect::<Vec<_>>())).collect();
        let mut keys: Vec<String> = vec![];
        for t in &tables { for (k, _) in t { if !keys.contains(k) { keys.push(k.clone()); } } }
        print!("  {:<42}", "measure (runs: ".to_string() + &runs.to_string() + ")");
        for (l, _) in &cols { print!(" | {:<28}", l); }
        println!();
        for k in keys {
            print!("  {:<42}", k);
            for t in &tables { print!(" | {:<28}", t.iter().find(|x| &x.0 == &k).map_or("–", |x| x.1.as_str())); }
            println!();
        }
    }
}
