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
//! A pack on a base (docs/06 §3.10) prints where its base came from and, per kind, how many
//! entries and numbers it states itself and how many it takes from the base. `--origins`: one
//! line per entry with the pack that states it; `--dump`: the resolved tables, canonically, one
//! line per value (diff two dumps to prove a refactor of a pack exact); both stop after the parse.
//!
//! With no argument every built-in pack is checked. One pack per process (its role traits are
//! process-wide): with several, each is checked by a child process. Exit status 1 if any check
//! fails, 2 for a bad argument.
use super::{Command, Group};
use rb_sim::scenario::{Scenario, ScenarioConfig};

pub const CMD: Command = Command { name: "check-pack", group: Group::Dev, run: main, help:
"  rb check-pack [DIR|ID...] [--dump|--origins]      load a pack and run every cross-check, no simulation
  rb check-pack [DIR|ID...] --coverage              also emit initial roster statistics for tools/coverage
" };

fn main(args: &[String]) {
    let flag = args[1..].iter().find(|a| a.starts_with('-')).cloned();
    let given: Vec<String> = args[1..].iter().filter(|a| !a.starts_with('-')).cloned().collect();
    let targets: Vec<String> = if !given.is_empty() { given } else { rb_data::BUILTIN.iter().map(|s| s.to_string()).collect() };
    if args[1..].iter().filter(|a| a.starts_with('-')).count() > 1 || flag.as_deref().is_some_and(|f| !matches!(f, "--dump" | "--origins" | "--coverage")) {
        eprintln!("usage: rb check-pack [DIR|ID...] [--dump|--origins|--coverage] (a pack directory or a built-in pack id: {})", rb_data::BUILTIN.join(", ")); std::process::exit(2)
    }
    let coverage = flag.as_deref() == Some("--coverage");
    if let Some(f) = flag.as_ref().filter(|_| !coverage) { for t in &targets { if let Err(e) = listing(t, f) { eprintln!("rb check-pack {t}: {e}"); std::process::exit(1) } } return }
    if let [one] = &targets[..] { std::process::exit(check(one, coverage)) }
    let exe = std::env::current_exe().unwrap_or_else(|e| { eprintln!("rb: {e}"); std::process::exit(1) });
    let mut worst = 0;
    for t in &targets {
        let st = std::process::Command::new(&exe).args(["check-pack", t]).args(flag.iter()).status().unwrap_or_else(|e| { eprintln!("rb check-pack {t}: {e}"); std::process::exit(1) });
        worst = worst.max(st.code().unwrap_or(1));
    }
    std::process::exit(worst)
}

/// A pack directory or built-in id, parsed: (the pack, where from); `None`: neither.
fn parse(target: &str) -> Option<(rb_data::Result<rb_data::Pack>, String)> {
    let path = std::path::Path::new(target);
    if path.is_dir() { return Some((rb_data::from_dir(path), path.display().to_string())) }
    rb_data::parse_builtin(target).map(|p| (p, if rb_data::embedded() { "built-in".into() } else { "built-in, from the source tree".into() }))
}

/// `--dump` or `--origins` of one pack (parse only).
fn listing(target: &str, flag: &str) -> Result<(), String> {
    let (pack, _) = parse(target).ok_or_else(|| format!("neither a directory nor a built-in pack ({})", rb_data::BUILTIN.join(", ")))?;
    let pack = pack.map_err(|e| e.to_string())?;
    if flag == "--dump" { print!("{}", rb_data::inherit::dump(&pack)); return Ok(()) }
    for o in &pack.origins {
        let what = if o.from == pack.id { if o.replaces { "stated here, over the base's" } else { "stated here" } } else { "taken" };
        println!("{}\t{}\t{}\t{}\t{} numbers", o.kind, o.entry, o.from, what, o.numbers);
    }
    // fitted numbers (docs/06 §3.13): the record, the scenarios it was fitted on
    for f in rb_data::inherit::fits(&pack) { println!("fit_on\t{}\t{}\tfitted\t0 numbers", f.path, f.on.join(",")); }
    Ok(())
}

/// One line per pack on a base: what it states and what it takes, by kind.
pub fn base_summary(pack: &rb_data::Pack) -> Option<String> {
    let b = pack.base.as_deref()?;
    let chain: Vec<&str> = std::iter::successors(Some(b), |x| x.base.as_deref()).map(|x| x.id.as_str()).collect();
    let rows = rb_data::inherit::summary(pack);
    let (mut n_here, mut n_taken, mut e_here, mut e_taken) = (0, 0, 0, 0);
    let mut parts = vec![];
    for (kind, here, over, taken, nh, nt) in &rows {
        n_here += nh; n_taken += nt; e_here += here; e_taken += taken;
        if *taken > 0 || *over > 0 { parts.push(format!("{kind} {here}{}+{taken}", if *over > 0 { format!(" ({over} over the base's)") } else { String::new() })) }
    }
    Some(format!("  base {} ({}): states {e_here} entries with {n_here} numbers, takes {e_taken} entries with {n_taken} numbers; by kind (here+taken): {}",
        chain.join(" <- "), pack.base_from, if parts.is_empty() { "-".into() } else { parts.join(", ") }))
}

/// Check one pack; the exit status.
fn check(target: &str, coverage: bool) -> i32 {
    let start = std::time::Instant::now();
    let Some((pack, from)) = parse(target) else {
        eprintln!("rb check-pack: {target}: neither a directory nor a built-in pack ({})", rb_data::BUILTIN.join(", "));
        return 2
    };
    let pack: &'static rb_data::Pack = match pack {
        Ok(p) => Box::leak(Box::new(p)),
        Err(e) => { println!("check-pack {target} ({from})\n  FAIL parse: {e}\ncheck-pack {target}: 1 problem"); return 1 }
    };
    println!("check-pack {} ({from}) · hash {} · {} files", pack.id, pack.hash_hex(), pack.files.len());
    if let Some(s) = base_summary(pack) { println!("{s}"); }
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
                let sim = e.sim(&(sc.terrain)(), false);
                let w = &sim.w;
                if coverage {
                    use crate::export::json_str as js;
                    use std::collections::{BTreeMap, BTreeSet, HashSet};
                    let mut sides = BTreeMap::new();
                    let mut roles = HashSet::new();
                    let mut classes = BTreeSet::new();
                    for p in &w.persons {
                        *sides.entry(p.side.0).or_insert(0usize) += 1;
                        roles.insert(p.billet);
                        for item in p.kit.weapon.iter().chain(&p.kit.second) {
                            // Stable equality keys for category overlap across packs.
                            let mut key = crate::devtools::Fnv::new();
                            key.bytes(format!("{:?}", w.catalogue.weapon(item.ty).class).as_bytes());
                            classes.insert(js(&key.hex()));
                        }
                    }
                    println!(concat!("#coverage {{\"pack\":{},\"scenario\":{},\"section\":{},",
                        "\"wip\":{},\"people\":{},\"largest_side\":{},\"units\":{},\"roles\":{},",
                        "\"radio\":{},\"platforms\":{},\"classes\":[{}]}}"),
                        js(&pack.id), js(sc.name), js(sc.section.id()), sc.status == rb_sim::scenario::Status::Wip,
                        w.persons.len(), sides.values().max().copied().unwrap_or(0), w.units.len(),
                        roles.len(), w.persons.iter().any(|p| p.kit.radio.is_some()), w.platforms.len(),
                        classes.into_iter().collect::<Vec<_>>().join(","));
                }
                // Men placed off the map (drill-walls-village had nine of twelve: K5).
                // (a man still to arrive is counted at the place he enters: docs/11 §2.7)
                let off = w.persons.iter().enumerate().filter(|(i, p)| !w.arrivals.held(*i) && !w.terrain.contains(p.pos)).count()
                    + w.arrivals.list.iter().flat_map(|a| &a.persons).filter(|(_, at)| !w.terrain.contains(*at)).count();
                (w.persons.len(), off, w.terrain.width_m(), w.terrain.depth_m())
            }));
            match r {
                Ok((n, off, wm, dm)) => {
                    // A warning, not a failure: nine files had a man or two behind the map's edge
                    // when this was added (2026-12-13), and they run as measured.
                    if off > 0 { println!("  warn scenario {}: {off} of its {n} men start off the map (0..{wm} × 0..{dm} m): move the force or enlarge the map", sc.name); }
                    built.push(format!("{} {n}", sc.name))
                }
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
