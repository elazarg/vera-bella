//! `rb check-pack [DIR|ID...]`: load an era pack and run every check the loaders, `rb
//! validate` and the scenario builders make, without simulating (docs/09 WP 0.5). For pack
//! authors: edit the TOML, `rb check-pack data/eras/<id>` (read from disk, so no rebuild), then
//! `rb run --pack data/eras/<id> ...`.
//!
//! Checks, in order (a failed load stops the later ones):
//! 1. parse: every `*.toml` (the TOML subset), no key defined twice, `pack.toml` with `id` and
//!    `title`, doctrine `parent` chains;
//! 2. load (rb-sim `pack::select`): role traits, the weapon and throwable catalogue (with
//!    `param =` references to model parameters), armies and sides, each army's doctrine and
//!    signal plan, its grenade and smoke types, every organisation table and its members'
//!    weapons, area-fire munitions;
//! 3. validation bands: metric names and scopes against the metric registry (`validate::MODULES`),
//!    band arguments, band scenarios, the `[oro_ph]` table when a band needs it;
//! 4. scenario files (`scenarios/*.toml`, docs/11): unknown keys, organisation tables and
//!    formed bodies, sides, points outside the map, formulas, orders, end conditions, troop
//!    quality names, names shared with another scenario (rb-data `scenario`, rb-sim
//!    `scenario_data::check`);
//! 5. scenarios: every scenario that names the pack is built (forces, kit, orders, terrain;
//!    nothing is stepped): a builder asking for an organisation table, army or munition the pack
//!    lacks fails here.
//!
//! With no argument every built-in pack is checked. One pack per process (its role traits are
//! process-wide): with several, each is checked by a child process. Exit status 1 if any check
//! fails, 2 for a bad argument.
use super::{Command, Group};
use rb_sim::scenario::{Scenario, ScenarioConfig};

pub const CMD: Command = Command { name: "check-pack", group: Group::Dev, run: main, help:
"  rb check-pack [DIR|ID...]                         load a pack and run every cross-check, no simulation
" };

fn main(args: &[String]) {
    let targets: Vec<String> = if args.len() > 1 { args[1..].to_vec() } else { rb_data::BUILTIN.iter().map(|s| s.to_string()).collect() };
    if targets.iter().any(|t| t.starts_with('-')) { eprintln!("usage: rb check-pack [DIR|ID...] (a pack directory or a built-in pack id: {})", rb_data::BUILTIN.join(", ")); std::process::exit(2) }
    if let [one] = &targets[..] { std::process::exit(check(one)) }
    let exe = std::env::current_exe().unwrap_or_else(|e| { eprintln!("rb: {e}"); std::process::exit(1) });
    let mut worst = 0;
    for t in &targets {
        let st = std::process::Command::new(&exe).args(["check-pack", t]).status().unwrap_or_else(|e| { eprintln!("rb check-pack {t}: {e}"); std::process::exit(1) });
        worst = worst.max(st.code().unwrap_or(1));
    }
    std::process::exit(worst)
}

/// Check one pack; the exit status.
fn check(target: &str) -> i32 {
    let start = std::time::Instant::now();
    let path = std::path::Path::new(target);
    let (pack, from) = if path.is_dir() {
        (rb_data::from_dir(path), path.display().to_string())
    } else if let Some(p) = rb_data::parse_builtin(target) {
        (p, if rb_data::embedded() { "built-in".into() } else { "built-in, from the source tree".into() })
    } else {
        eprintln!("rb check-pack: {target}: neither a directory nor a built-in pack ({})", rb_data::BUILTIN.join(", "));
        return 2
    };
    let pack: &'static rb_data::Pack = match pack {
        Ok(p) => Box::leak(Box::new(p)),
        Err(e) => { println!("check-pack {target} ({from})\n  FAIL parse: {e}\ncheck-pack {target}: 1 problem"); return 1 }
    };
    println!("check-pack {} ({from}) · hash {} · {} files", pack.id, pack.hash_hex(), pack.files.len());
    // (the scenarios listed below are this pack's files, not the built-in pack's)
    rb_sim::scenario_data::use_pack(pack);
    rb_sim::scenario_data::quiet();
    let mut problems = 0;
    let mut fail = |what: &str, e: &str| { println!("  FAIL {what}: {e}"); problems += 1; };

    // 2. The typed load the scenario layer does before any scenario is built.
    let era = match rb_sim::pack::select(pack) {
        Ok(era) => {
            let ids = |v: Vec<&str>| v.join(", ");
            println!("  ok   load: {} weapons, {} throwables, {} munitions, sides {}, {} organisation tables, variant flags [{}]",
                era.catalogue.weapons.len(), era.catalogue.throwables.len(), era.munitions.len(),
                ids(era.sides.iter().map(|a| a.id).collect()), era.units.len(), ids(era.variant_flags()));
            Some(era)
        }
        Err(e) => { fail("load", &e.to_string()); None }
    };
    // Horses, blades and mounted bodies (docs/22).
    if let Err(e) = rb_data::mounted::check(pack) { fail("mounted", &e.to_string()); }

    // 3. Validation bands against the metric registry and the pack's scenarios.
    let mine = |v: Vec<Scenario>| -> Vec<Scenario> { v.into_iter().filter(|s| s.pack == pack.id).collect() };
    let registry = mine(rb_sim::scenario::registry());
    let (bands, oro, errs) = crate::validate::check(pack, &registry);
    if errs.is_empty() {
        println!("  ok   validation: {} bands ({} over all scenarios, {} of one), metrics known{}", bands.len(), bands.iter().filter(|b| b.scenario.is_none()).count(), bands.iter().filter(|b| b.scenario.is_some()).count(),
            if oro.is_empty() { String::new() } else { format!(", oro_ph table {} bins", oro.len()) });
    }
    for e in &errs { fail("validation", e); }

    // 4. The scenario files.
    if era.is_some() {
        let (n, errs) = rb_sim::scenario_data::check(pack);
        if errs.is_empty() { if n > 0 { println!("  ok   scenario files: {n} ({})", pack.scenarios.iter().map(|s| s.0.trim_start_matches("scenarios/")).collect::<Vec<_>>().join(", ")); } }
        for e in &errs { fail("scenario file", e); }
    }

    // 5. Every scenario of the pack, built (not run).
    if era.is_some() {
        let scs = mine(rb_sim::scenario::ready());
        let quiet = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let mut built = vec![];
        for sc in &scs {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let e = rb_sim::experiment::Experiment::resolve(sc, &ScenarioConfig::default(), true, &Default::default());
                e.sim(&(sc.terrain)(), false).w.persons.len()
            }));
            match r {
                Ok(n) => built.push(format!("{} {n}", sc.name)),
                Err(p) => fail(&format!("scenario {}", sc.name), p.downcast_ref::<String>().map(String::as_str).or_else(|| p.downcast_ref::<&str>().copied()).unwrap_or("panicked")),
            }
        }
        std::panic::set_hook(quiet);
        if scs.is_empty() { println!("  note scenarios: none names pack {}", pack.id); }
        else if built.len() == scs.len() { println!("  ok   scenarios: {} built (men: {})", built.len(), built.join(", ")); }
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    if problems == 0 { println!("check-pack {target}: ok ({ms:.0} ms)"); 0 } else { println!("check-pack {target}: {problems} problem{} ({ms:.0} ms)", if problems == 1 { "" } else { "s" }); 1 }
}
