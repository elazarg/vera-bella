//! `rb gallery`: a curated set of replays for the browser in render/index.html, written into
//! one directory with a manifest `index.json` (format: render/SCHEMA.md, "Gallery manifest").
//!
//! Default set: every registry scenario (the battles and historical vignettes with `--runs-per`
//! seeds, default 2; the order-trace drills, the long approach and the march with one), every
//! close-combat exercise and every training-field drill (one seed each), and one drill under
//! umpire casualties. Replays are written without the v1 frames, at `--hz` (default 1; the
//! close-combat exercises, over in seconds, at 5) with quiet stretches thinned to one track
//! sample every `--thin` seconds (default 6).
use crate::{replay_run, Opts, BUILD_ID};
use rb_sim::scenario::{Kind, Scenario, ScenarioConfig};
use std::fmt::Write as _;

const GALLERY_HZ: u32 = 1;
/// Track rate of the close-combat exercises (a duel is decided in a few seconds; files stay small).
const CQB_HZ: u32 = 5;
const GALLERY_THIN_S: f64 = 6.0;
/// The drill also shown under umpire casualties, and the rate (one casualty per this many s).
const UMPIRE_DRILL: &str = "drill-platoon-us";
const UMPIRE_RATE_S: f64 = 120.0;

/// Kinds, in the order the manifest lists them.
const KINDS: [&str; 5] = ["battle", "historical vignette", "close-combat exercise", "training drill", "march"];

fn kind_of(sc: &Scenario) -> &'static str {
    if sc.name.starts_with("cqb-") { return "close-combat exercise" }
    if sc.name == "march" { return "march" }
    match sc.kind {
        Kind::Exercise => "training drill",
        // The registry marks its historical vignettes by their docs/03 reference ("docs/03 V1").
        _ if sc.summary.contains("docs/03 V") => "historical vignette",
        _ => "battle",
    }
}

/// Time limit for a scenario in the gallery, unless `--limit` was given.
fn limit_for(sc: &Scenario) -> f64 {
    match sc.name {
        n if n.starts_with("cqb-") => 180.0, // as `rb cqb`
        n if rb_sim::drills::is_drill(n) => 1200.0, // as `rb drill`
        "approach" => 3600.0, // its summary: run with --limit 3600
        "march" => 3000.0,
        _ => ScenarioConfig::default().time_limit_s,
    }
}

struct Job { file: String, sc: Scenario, kind: &'static str, variant: String, opts: Opts }

fn jobs(a: &Opts, runs_per: usize, hz: Option<u32>, thin: f64) -> Vec<Job> {
    let user_limit = (a.cfg.time_limit_s != ScenarioConfig::default().time_limit_s).then_some(a.cfg.time_limit_s);
    let mut v = vec![];
    let mut add = |sc: &Scenario, seed: u64, umpire: Option<f64>| {
        let mut o = a.clone();
        o.scenario = sc.name.to_string();
        o.cfg.seed = seed;
        o.cfg.time_limit_s = user_limit.unwrap_or_else(|| limit_for(sc));
        o.hz = hz.unwrap_or(if sc.name.starts_with("cqb-") { CQB_HZ } else { GALLERY_HZ });
        o.thin = thin; o.no_legacy = true;
        o.umpire = Default::default();
        let mut variant = String::new();
        if let Some(r) = umpire { o.umpire.rate_s = Some(r); variant = format!("umpire casualties 1/{r:.0}s"); }
        let file = format!("{}{}-s{seed}.json", sc.name, if umpire.is_some() { "-umpire" } else { "" });
        v.push(Job { file, sc: sc.clone(), kind: kind_of(sc), variant, opts: o });
    };
    for sc in rb_sim::scenario::registry() {
        let k = kind_of(&sc);
        let n = if (k == "battle" || k == "historical vignette") && sc.name != "approach" { runs_per } else { 1 };
        for s in 0..n as u64 { add(&sc, a.seed0 + s, None); }
    }
    for sc in rb_sim::exercises::registry() { add(&sc, a.seed0, None); }
    for sc in rb_sim::drills::registry() {
        add(&sc, a.seed0, None);
        if sc.name == UMPIRE_DRILL { add(&sc, a.seed0, Some(UMPIRE_RATE_S)); }
    }
    v
}

/// JSON string literal.
fn js(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => { write!(o, "\\u{:04x}", c as u32).unwrap(); }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

/// The variant flags of a run, as `rb replay` would take them (defaults left out).
fn flags(o: &Opts) -> Vec<String> {
    use rb_sim::scenario::Quality;
    let c = &o.cfg;
    let mut f = vec![];
    let same = |a: &Quality, b: &Quality| a.hold_mrad == b.hold_mrad && a.training_months == b.training_months && a.proficiency == b.proficiency && a.cohesion == b.cohesion;
    for (q, side) in [(&c.us_quality, "us"), (&c.ger_quality, "ger")] {
        if same(q, &Quality::GREEN) { f.push(format!("--{side}-green")) } else if same(q, &Quality::VETERAN) { f.push(format!("--{side}-veteran")) }
    }
    if c.us_no_bar { f.push("--no-bar".into()) }
    if c.ger_no_mg { f.push("--no-mg".into()) }
    if c.no_whistles { f.push("--no-whistles".into()) }
    if o.no_lod { f.push("--no-lod".into()) }
    if c.time_limit_s != ScenarioConfig::default().time_limit_s { f.push(format!("--limit {}", c.time_limit_s)) }
    if let Some(r) = o.umpire.rate_s { f.push(format!("--umpire-casualties 1/{r}s")) }
    if let Some(p) = &o.pack { f.push(format!("--pack {p}")) }
    f
}

/// `rb gallery --out DIR [--runs-per N] [--seed0 N] [--hz N] [--thin S] [variant flags]`.
pub fn run(a: &Opts, args: &[String]) {
    let dir = std::path::PathBuf::from(a.out.clone().unwrap_or_else(|| "render/gallery".into()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| { eprintln!("{}: {e}", dir.display()); std::process::exit(2) });
    let given = |f: &str| args.iter().any(|x| x == f);
    let runs_per = if given("--runs-per") || given("--runs") { a.runs.max(1) } else { 2 };
    let hz = given("--hz").then_some(a.hz);
    let thin = if given("--thin") { a.thin } else { GALLERY_THIN_S };
    let jobs = jobs(a, runs_per, hz, thin);
    eprintln!("rb gallery: {} replays into {} (hz {}, thin {thin} s)", jobs.len(), dir.display(), hz.map_or(format!("{GALLERY_HZ}, close combat {CQB_HZ}"), |h| h.to_string()));

    // Longest runs first (the long-limit ones and the battles), on all cores.
    let mut order: Vec<usize> = (0..jobs.len()).collect();
    order.sort_by(|&x, &y| jobs[y].opts.cfg.time_limit_s.total_cmp(&jobs[x].opts.cfg.time_limit_s).then(x.cmp(&y)));
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(jobs.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![None; jobs.len()]);
    std::thread::scope(|s| { for _ in 0..threads { s.spawn(|| loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if k >= order.len() { break }
        let j = &jobs[order[k]];
        let (json, sim, outcome) = replay_run(&j.opts);
        let path = dir.join(&j.file);
        std::fs::write(&path, json.as_bytes()).unwrap_or_else(|e| { eprintln!("{}: {e}", path.display()); std::process::exit(1) });
        let r = rb_sim::stats::summarise(&sim.w, &sim.stats, outcome, j.opts.cfg.seed, 0.0);
        let sides: Vec<String> = r.sides.iter().enumerate().map(|(i, x)| format!("{{\"name\":{},\"strength\":{},\"killed\":{},\"wounded\":{},\"incapacitated\":{},\"broken\":{}}}",
            js(sim.w.sides.get(i).map_or("", |s| s.name.as_str())), x.strength, x.killed, x.wounded, x.incapacitated, x.broken)).collect();
        eprintln!("  {:<34} {:>6.2} MB  {:?} after {:.0} s", j.file, json.len() as f64 / 1048576.0, outcome, r.duration_s);
        done.lock().unwrap()[order[k]] = Some((json.len(), format!("{:?}", outcome), r.duration_s, sides));
    }); } });
    let done = done.into_inner().unwrap();

    let era = rb_sim::pack::current();
    let mut idx: Vec<usize> = (0..jobs.len()).collect();
    idx.sort_by_key(|&i| (KINDS.iter().position(|k| *k == jobs[i].kind).unwrap_or(KINDS.len()), i));
    let mut total = 0;
    let entries: Vec<String> = idx.iter().map(|&i| {
        let (j, (bytes, outcome, dur, sides)) = (&jobs[i], done[i].as_ref().unwrap());
        total += bytes;
        let fl: Vec<String> = flags(&j.opts).iter().map(|f| js(f)).collect();
        format!("{{\"file\":{},\"scenario\":{},\"description\":{},\"kind\":{},\"variant\":{},\"seed\":{},\"flags\":[{}],\"outcome\":{},\"duration_s\":{:.1},\"sides\":[{}],\"bytes\":{},\"build\":{},\"pack\":{{\"id\":{},\"hash\":{}}},\"options\":{}}}",
            js(&j.file), js(j.sc.name), js(j.sc.summary), js(j.kind), js(&j.variant), j.opts.cfg.seed, fl.join(","), js(outcome), dur, sides.join(","), bytes,
            js(BUILD_ID), js(&era.pack.id), js(&era.pack.hash_hex()), crate::options_json(&j.opts, Some(j.opts.cfg.seed)))
    }).collect();
    let manifest = format!("{{\"format\":\"rb-gallery\",\"version\":1,\"build\":{},\"pack\":{{\"id\":{},\"hash\":{}}},\"hz\":{},\"thin_s\":{thin},\"kinds\":[{}],\"total_bytes\":{total},\"entries\":[\n{}\n]}}\n",
        js(BUILD_ID), js(&era.pack.id), js(&era.pack.hash_hex()), hz.unwrap_or(GALLERY_HZ), KINDS.iter().map(|k| js(k)).collect::<Vec<_>>().join(","), entries.join(",\n"));
    let path = dir.join("index.json");
    std::fs::write(&path, manifest).unwrap_or_else(|e| { eprintln!("{}: {e}", path.display()); std::process::exit(1) });
    eprintln!("wrote {} ({} replays, {:.1} MB)", path.display(), jobs.len(), total as f64 / 1048576.0);
}
