//! `rb gallery`: a curated set of replays for the browser in render/index.html, written into
//! one directory with a manifest `index.json` (format: render/SCHEMA.md, "Gallery manifest").
//!
//! Default set: every finished scenario (`scenario::ready`, in registry order), each with the
//! number of seeds, time limit and track rate its file gives (`Scenario::gallery_seeds`, `None`:
//! `--runs-per`, default 2; `gallery_limit_s`; `gallery_hz`, `None`: `--hz`, default 1), and one
//! drill under umpire casualties. Replays are written without the v1 frames, with quiet
//! stretches thinned to one track sample every `--thin` seconds (default 6). Each manifest entry
//! carries the scenario's presentation (`title`, `subtitle`, `section`, `group`, `biome`) and,
//! for older viewers, `kind` (`Section::legacy_kind`).
//!
//! Scenarios of other era packs (`Scenario::pack`) are run by a child process per pack (`rb
//! gallery ... --era ID --child`), which writes its replays into the same directory and passes
//! its manifest entries back on standard output; the manifest lists every pack used (`packs`),
//! each entry its own (`pack`).
//!
//! Generations: a refresh writes its replays under new names (`<name>-s1.<generation>.json`, in
//! the same flat directory; the children of other packs use the parent's generation), then
//! replaces `index.json` in one rename once every replay of every pack is written. Until then a
//! reader sees the previous index and its files, unchanged; a refresh that fails removes its own
//! files and leaves the previous index in place. The files of the generation before the
//! previous one are removed when an index is replaced (the previous one stays readable for
//! viewers that loaded its index just before), and so are orphans of failed generations.
use super::{Command, Group};
use crate::{export::replay::replay_run, opts::{own_flag, sim_opts_with, Opts}, BUILD_ID};
use rb_sim::scenario::{Scenario, ScenarioConfig};
use std::fmt::Write as _;

const GALLERY_HZ: u32 = 1;
const GALLERY_THIN_S: f64 = 6.0;
/// The drill also shown under umpire casualties, and the rate (one casualty per this many s).
const UMPIRE_DRILL: &str = "drill-platoon-us";
const UMPIRE_RATE_S: f64 = 120.0;

/// The manifest's older `kind` labels (`Section::legacy_kind`), in the order it lists them.
const KINDS: [&str; 5] = ["battle", "historical vignette", "close-combat exercise", "training drill", "other"];

struct Job { file: String, sc: Scenario, kind: &'static str, variant: String, opts: Opts }

fn jobs(a: &Opts, runs_per: usize, hz: Option<u32>, thin: f64, generation: &Generation) -> Vec<Job> {
    // Every finished scenario (`Wip` ones only with RB_WIP=1), in registry order; only those of
    // the pack in use: the others run in a child process each.
    let scs: Vec<Scenario> = rb_sim::scenario::ready().into_iter().filter(rb_sim::pack::in_use).collect();
    jobs_of(a, &scs, runs_per, hz, thin, &|stem| generation.file(stem))
}

/// The gallery's runs of `scs`, in their order; `file` names a run's replay from its stem.
fn jobs_of(a: &Opts, scs: &[Scenario], runs_per: usize, hz: Option<u32>, thin: f64, file: &dyn Fn(&str) -> String) -> Vec<Job> {
    let user_limit = a.explicit_limit.then_some(a.cfg.time_limit_s);
    let mut v = vec![];
    let mut add = |sc: &Scenario, seed: u64, umpire: Option<f64>| {
        let mut o = a.clone();
        o.scenario = sc.name.to_string();
        o.cfg.seed = seed;
        o.cfg.time_limit_s = user_limit.unwrap_or(sc.gallery_limit_s);
        o.hz = hz.or(sc.gallery_hz).unwrap_or(GALLERY_HZ);
        o.thin = thin; o.no_legacy = true;
        o.umpire = Default::default();
        let mut variant = String::new();
        if let Some(r) = umpire { o.umpire.rate_s = Some(r); variant = format!("umpire casualties 1/{r:.0}s"); }
        let file = file(&format!("{}{}-s{seed}", sc.name, if umpire.is_some() { "-umpire" } else { "" }));
        v.push(Job { file, sc: sc.clone(), kind: sc.section.legacy_kind(), variant, opts: o });
    };
    for sc in scs {
        let n = sc.gallery_seeds.map_or(runs_per, |n| n as usize);
        for s in 0..n as u64 { add(sc, a.seed0 + s, None); }
        if sc.name == UMPIRE_DRILL { add(sc, a.seed0, Some(UMPIRE_RATE_S)); }
    }
    v
}

/// The gallery's runs of `scs` for a host that makes them itself (the browser build,
/// `examples/browser.rs`, which has no process environment and no files): one JSON object per
/// run, `entry` its manifest entry before the run is made (file `<stem>.live`; outcome,
/// duration, sides and bytes empty: `result_json` gives the first three once it has run), `kind`
/// the index of its kind (the manifest's order), `args` what `rb replay` takes for it and
/// `limit_s` its time limit. `Wip` scenarios are listed too; their entries say so.
pub fn shelf_json(scs: &[Scenario]) -> String {
    let (a, _) = crate::opts::parse(&[]);
    let rows: Vec<String> = jobs_of(&a, scs, 2, None, 0.0, &|stem| format!("{stem}.live")).iter().map(|j| {
        let mut args = vec!["--scenario".to_string(), j.sc.name.to_string(), "--seed".into(), j.opts.cfg.seed.to_string(), "--hz".into(), j.opts.hz.to_string()];
        for f in flags(&j.opts) { args.extend(f.splitn(2, ' ').map(String::from)); }
        let (kind, entry) = entry(j, &(0, String::new(), 0.0, vec![], "null".into()));
        format!("{{\"entry\":{entry},\"kind\":{kind},\"args\":[{}],\"limit_s\":{}}}", args.iter().map(|x| js(x)).collect::<Vec<_>>().join(","), j.opts.cfg.time_limit_s)
    }).collect();
    format!("[{}]", rows.join(","))
}

/// What a run adds to its manifest entry once made (`shelf_json`): outcome, duration, sides.
pub fn result_json(sim: &rb_sim::Sim, outcome: rb_sim::stats::Outcome, seed: u64) -> String {
    let (_, outcome, dur, sides, stop) = done(0, sim, outcome, seed);
    format!("{{\"outcome\":{},\"duration_s\":{dur:.1},\"sides\":[{}],\"stop\":{stop}}}", js(&outcome), sides.join(","))
}

/// JSON string literal (the exports' writer, `export::json_str`).
use crate::export::json_str as js;

/// The variant flags of a run, as `rb replay` would take them (defaults left out).
fn flags(o: &Opts) -> Vec<String> {
    let c = &o.cfg;
    let mut f = vec![];
    for (i, q) in c.quality.iter().enumerate() {
        match q.name() { Some("trained") => {}, Some(n) => f.push(format!("--quality {i}={n}")), None => {} }
    }
    for v in &c.variants { f.push(format!("--variant {v}")) }
    if c.no_whistles { f.push("--no-whistles".into()) }
    if o.no_lod { f.push("--no-lod".into()) }
    if c.time_limit_s != ScenarioConfig::default().time_limit_s { f.push(format!("--limit {}", c.time_limit_s)) }
    if let Some(r) = o.umpire.rate_s { f.push(format!("--umpire-casualties 1/{r}s")) }
    for c in &o.umpire.calls { f.push(format!("--umpire-{} {}@{}", if c.kill { "kill" } else { "wound" }, c.role.map_or("any", |b| b.name()), c.at)) }
    if let Some(p) = &o.pack { f.push(format!("--pack {p}")) }
    f
}

pub const CMD: Command = Command { name: "gallery", group: Group::Sim, run: main, help:
"  rb gallery --out DIR [--runs-per N] [--seed0 N]   curated replays of every scenario, exercise and drill
            [--hz N] [--thin S]                     plus DIR/index.json for the viewer's browser
            --plan | --one STEM --out FILE | --entries FILE --out DIR
                                                    the same, one job per replay (tools/gallery)
" };

/// The flags of the split gallery (`tools/gallery`): `--plan` lists the replays, `PLAN <era>
/// <stem> <limit s>` a line, of every pack; `--one STEM --out FILE` writes one (with the
/// generation `RB_GALLERY_GEN`) and prints its manifest line, `ENTRY <kind> <bytes> <json>`;
/// `--entries FILE --out DIR` publishes the manifest of those lines (`publish`) once every file
/// it lists is in DIR.
const OWN: &[crate::opts::OwnFlag] = &[("--plan", false), ("--one", true), ("--entries", true)];

fn main(args: &[String]) {
    let (a, _) = sim_opts_with(args, OWN);
    if own_flag(&a, "--plan").is_some() { return plan(&a, args) }
    if let Some(stem) = own_flag(&a, "--one") { return one(&a, args, stem) }
    if let Some(f) = own_flag(&a, "--entries") { return assemble(&a, args, f) }
    run(&a, args);
}

/// The settings `run` takes from the command line: runs per scenario, track rate, thinning.
fn settings(a: &Opts, args: &[String]) -> (usize, Option<u32>, f64) {
    let given = |f: &str| args.iter().any(|x| x == f);
    let runs_per = if given("--runs-per") || given("--runs") { a.runs.max(1) } else { 2 };
    (runs_per, given("--hz").then_some(a.hz), if given("--thin") { a.thin } else { GALLERY_THIN_S })
}

fn plan(a: &Opts, args: &[String]) {
    let g = Generation::new(std::path::Path::new("."), Some("g0-0".into()));
    let (runs_per, hz, thin) = settings(a, args);
    let era = rb_sim::pack::current();
    for j in jobs(a, runs_per, hz, thin, &g) {
        println!("PLAN {} {} {}", era.pack.id, j.file.strip_suffix(".g0-0.json").unwrap_or(&j.file), j.opts.cfg.time_limit_s);
    }
    for id in gallery_packs(a) {
        println!("# era pack {id}: scenarios run by `rb ... --era {id}`");
        let _ = std::io::Write::flush(&mut std::io::stdout());
        let st = crate::runner::child(args, id).status().unwrap_or_else(|e| { eprintln!("rb --era {id}: {e}"); std::process::exit(1) });
        if !st.success() { std::process::exit(st.code().unwrap_or(1)) }
    }
}

/// The other packs with a scenario in the gallery, in registry order: `runner::other_packs`
/// counts only the scenarios of `registry()` (no drills, no exercises), so a pack of drills alone
/// (classical, 1943-pacific) never had its replays made.
fn gallery_packs(a: &Opts) -> Vec<&'static str> {
    if a.era.is_some() || a.pack.is_some() || a.child { return vec![] }
    let mut v: Vec<&'static str> = vec![];
    for sc in rb_sim::scenario::ready() { if !rb_sim::pack::in_use(&sc) && !v.contains(&sc.pack) { v.push(sc.pack); } }
    v
}

fn one(a: &Opts, args: &[String], stem: &str) {
    let bad = |m: String| -> ! { eprintln!("rb gallery --one {stem}: {m}"); std::process::exit(2) };
    let Some(out) = a.out.clone() else { bad("--out FILE is required".into()) };
    let Some(tag) = std::env::var("RB_GALLERY_GEN").ok().filter(|t| is_tag(t)) else { bad("RB_GALLERY_GEN must name the generation".into()) };
    let g = Generation::new(std::path::Path::new("."), Some(tag));
    let (runs_per, hz, thin) = settings(a, args);
    let file = g.file(stem);
    let Some(j) = jobs(a, runs_per, hz, thin, &g).into_iter().find(|j| j.file == file) else { bad("no such replay in the gallery of this pack".into()) };
    let path = std::path::PathBuf::from(&out);
    let d = replay_one(&j, &path).unwrap_or_else(|e| bad(e));
    let (k, e) = entry(&j, &d);
    println!("ENTRY {k} {} {e}", d.0);
}

fn assemble(a: &Opts, args: &[String], file: &str) {
    let dir = std::path::PathBuf::from(a.out.clone().unwrap_or_else(|| "render/gallery".into()));
    let Some(tag) = std::env::var("RB_GALLERY_GEN").ok().filter(|t| is_tag(t)) else { eprintln!("rb gallery --entries: RB_GALLERY_GEN must name the generation"); std::process::exit(2) };
    let generation = Generation::new(&dir, Some(tag));
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("{file}: {e}"); std::process::exit(2) });
    let (mut entries, mut total) = (vec![], 0);
    for l in text.lines() {
        let Some((k, b, json)) = parse_entry(l) else { continue };
        total += b;
        entries.push((k, json.to_string()));
    }
    // Every file listed must be there, of this generation: else nothing is published.
    let listed: Vec<String> = entries.iter().filter_map(|e| e.1.strip_prefix("{\"file\":\"").and_then(|r| r.split('"').next()).map(String::from)).collect();
    if let Some(f) = listed.iter().find(|f| Generation::tag_of(f) != Some(generation.tag.as_str()) || !dir.join(f).is_file()) {
        eprintln!("rb gallery --entries: {f} is missing or of another generation; the index is not replaced");
        std::process::exit(1)
    }
    let (_, hz, thin) = settings(a, args);
    // Entries arrive in plan order. Read the pack that actually produced each replay,
    // including directory packs whose contents can differ from their built-in namesake.
    let era = rb_sim::pack::current();
    let mut packs = vec![format!("{{\"id\":{},\"hash\":{}}}", js(&era.pack.id), js(&era.pack.hash_hex()))];
    for (_, json) in &entries {
        // These adjacent fields are emitted by entry(). Looking for the following field
        // preserves braces within a quoted pack ID.
        let pack = json.split_once(",\"pack\":").and_then(|(_, tail)| tail.split_once(",\"options\":"));
        let Some((pack, _)) = pack else {
            eprintln!("rb gallery --entries: missing pack metadata; the index is not replaced");
            std::process::exit(1);
        };
        if !packs.iter().any(|p| p == pack) { packs.push(pack.to_owned()); }
    }
    write_manifest(&dir, &generation, entries, packs, total, hz, thin);
}

/// `ENTRY <kind> <bytes> <json>`.
fn parse_entry(l: &str) -> Option<(usize, usize, &str)> {
    let mut f = l.strip_prefix("ENTRY ")?.splitn(3, ' ');
    Some((f.next()?.parse().unwrap_or(KINDS.len()), f.next()?.parse().unwrap_or(0), f.next()?))
}

/// What a finished replay contributes to its manifest entry: bytes, outcome, duration, sides.
type Done = (usize, String, f64, Vec<String>, String);

/// Run one replay and write it to `path`.
fn replay_one(j: &Job, path: &std::path::Path) -> Result<Done, String> {
    let (json, sim, outcome) = replay_run(&j.opts);
    std::fs::write(path, json.as_bytes()).map_err(|e| format!("{}: {e}", path.display()))?;
    let d = done(json.len(), &sim, outcome, j.opts.cfg.seed);
    eprintln!("  {:<34} {:>6.2} MB  {} after {:.0} s", j.file, json.len() as f64 / 1048576.0, d.1, d.2);
    Ok(d)
}

/// What a finished run of `bytes` of replay contributes to its manifest entry.
fn done(bytes: usize, sim: &rb_sim::Sim, outcome: rb_sim::stats::Outcome, seed: u64) -> Done {
    let r = rb_sim::stats::summarise(&sim.w, &sim.stats, outcome, seed, 0.0);
    let sides: Vec<String> = r.sides.iter().enumerate().map(|(i, x)| {
        let vehicles = if r.vehicles.fielded[i] == 0 { String::new() } else {
            format!(",\"vehicles_fielded\":{},\"vehicles_knocked_out\":{}", r.vehicles.fielded[i], r.vehicles.knocked_out[i])
        };
        format!("{{\"name\":{},\"strength\":{},\"killed\":{},\"wounded\":{},\"incapacitated\":{},\"broken\":{}{vehicles}}}",
            js(sim.w.sides.get(i).map_or("", |s| s.name.as_str())), x.strength, x.killed, x.wounded, x.incapacitated, x.broken)
    }).collect();
    (bytes, format!("{:?}", outcome), r.duration_s, sides, crate::export::stop_json(sim))
}

/// A replay's manifest entry and the index of its kind (`KINDS`).
fn entry(j: &Job, d: &Done) -> (usize, String) {
    let era = rb_sim::pack::current();
    let (bytes, outcome, dur, sides, stop) = d;
    let fl: Vec<String> = flags(&j.opts).iter().map(|f| js(f)).collect();
    let sc = &j.sc;
    let status = if sc.status == rb_sim::scenario::Status::Wip { ",\"status\":\"wip\"" } else { "" };
    let status = format!("{status}{}", shelf_extras(sc.name));
    (KINDS.iter().position(|k| *k == j.kind).unwrap_or(KINDS.len()),
     format!("{{\"file\":{},\"scenario\":{},\"title\":{},\"subtitle\":{},\"section\":{},\"group\":{},\"biome\":{},\"description\":{},\"kind\":{},\"variant\":{},\"seed\":{},\"flags\":[{}],\"outcome\":{},\"duration_s\":{:.1},\"sides\":[{}],\"bytes\":{},\"stop\":{stop},\"build\":{},\"pack\":{{\"id\":{},\"hash\":{}}},\"options\":{}{status}}}",
        js(&j.file), js(sc.name), js(sc.title), js(sc.subtitle), js(sc.section.id()), js(sc.group), sc.biome.map_or("null".into(), js), js(sc.summary), js(j.kind), js(&j.variant), j.opts.cfg.seed, fl.join(","), js(outcome), dur, sides.join(","), bytes,
        js(BUILD_ID), js(&era.pack.id), js(&era.pack.hash_hex()), crate::export::options_json(&j.opts, &crate::opts::experiment(&j.opts, &j.sc, j.opts.cfg.seed), false)))
}

/// What the browser shows beside a scenario (V5, additive): `held_out`, the number of its bands
/// kept back to test the model (validation `role = "held_out"`: the scenario is a test);
/// `look_for`, the scenario file's "what to look for" line when it has one; `era_info`, the pack's
/// `[look.era]` (label, long name, year) for a pack the viewer's catalogue does not know.
fn shelf_extras(name: &str) -> String {
    use rb_data::Value;
    let era = rb_sim::pack::current();
    let held = era.pack.root.get("band").and_then(Value::as_array).map_or(0, |b| b.iter().filter_map(Value::as_table)
        .filter(|t| t.get("scenario").and_then(Value::as_str) == Some(name) && t.get("role").and_then(Value::as_str) == Some("held_out")).count());
    let mut o = if held > 0 { format!(",\"held_out\":{held}") } else { String::new() };
    if let Some(t) = crate::export::look::scenario_table(name) {
        if let Some(l) = t.get("look_for").and_then(Value::as_str) { write!(o, ",\"look_for\":{}", js(l)).unwrap(); }
        if let Some(s) = t.get("site").and_then(Value::as_table) { write!(o, ",\"site\":{}", crate::export::look::table_json(s)).unwrap(); }
    }
    let look = crate::export::look::look_table(era.pack);
    if let Some(e) = look.get("era").and_then(Value::as_table) { write!(o, ",\"era_info\":{}", crate::export::look::table_json(e)).unwrap(); }
    o
}

/// Sort the entries (by kind, then as given: a stable sort) and publish their manifest.
fn write_manifest(dir: &std::path::Path, generation: &Generation, mut entries: Vec<(usize, String)>, packs: Vec<String>, total: usize, hz: Option<u32>, thin: f64) {
    let era = rb_sim::pack::current();
    entries.sort_by_key(|e| e.0);
    let n_entries = entries.len();
    let entries: Vec<String> = entries.into_iter().map(|e| e.1).collect();
    let manifest = format!("{{\"format\":\"rb-gallery\",\"version\":1,\"build\":{},\"pack\":{{\"id\":{},\"hash\":{}}},\"packs\":[{}],\"hz\":{},\"thin_s\":{thin},\"kinds\":[{}],\"total_bytes\":{total},\"entries\":[\n{}\n]}}\n",
        js(BUILD_ID), js(&era.pack.id), js(&era.pack.hash_hex()), packs.join(","), hz.unwrap_or(GALLERY_HZ), KINDS.iter().map(|k| js(k)).collect::<Vec<_>>().join(","), entries.join(",\n"));
    let path = dir.join(INDEX);
    generation.publish(&manifest).unwrap_or_else(|e| { eprintln!("{}: {e}; the previous index is kept", path.display()); generation.abandon(); std::process::exit(1) });
    eprintln!("wrote {} ({} replays, {:.1} MB, generation {})", path.display(), n_entries, total as f64 / 1048576.0, generation.tag);
}

/// `rb gallery --out DIR [--runs-per N] [--seed0 N] [--hz N] [--thin S] [variant flags]`.
pub fn run(a: &Opts, args: &[String]) {
    let dir = std::path::PathBuf::from(a.out.clone().unwrap_or_else(|| "render/gallery".into()));
    std::fs::create_dir_all(&dir).unwrap_or_else(|e| { eprintln!("{}: {e}", dir.display()); std::process::exit(2) });
    let (runs_per, hz, thin) = settings(a, args);
    let generation = Generation::new(&dir, std::env::var("RB_GALLERY_GEN").ok());
    let jobs = jobs(a, runs_per, hz, thin, &generation);
    eprintln!("rb gallery: {} replays into {} (hz {}, thin {thin} s)", jobs.len(), dir.display(), hz.map_or(format!("{GALLERY_HZ}, or the scenario's own"), |h| h.to_string()));

    // Longest runs first (the long-limit ones and the battles), on all cores.
    let mut order: Vec<usize> = (0..jobs.len()).collect();
    order.sort_by(|&x, &y| jobs[y].opts.cfg.time_limit_s.total_cmp(&jobs[x].opts.cfg.time_limit_s).then(x.cmp(&y)));
    let threads = crate::pool::threads().min(jobs.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![None; jobs.len()]);
    let failed = std::sync::atomic::AtomicBool::new(false);
    std::thread::scope(|s| { for _ in 0..threads { s.spawn(|| loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if k >= order.len() || failed.load(std::sync::atomic::Ordering::Relaxed) { break }
        let j = &jobs[order[k]];
        match replay_one(j, &dir.join(&j.file)) {
            Ok(d) => done.lock().unwrap()[order[k]] = Some(d),
            Err(e) => { eprintln!("{e}"); failed.store(true, std::sync::atomic::Ordering::Relaxed); break }
        }
    }); } });
    let done = done.into_inner().unwrap();
    if failed.into_inner() { if !a.child { generation.abandon(); } std::process::exit(1) }

    let era = rb_sim::pack::current();
    let mut total = 0;
    let mut entries: Vec<(usize, String)> = (0..jobs.len()).map(|i| { let d = done[i].as_ref().unwrap(); total += d.0; entry(&jobs[i], d) }).collect();
    // A child process (one pack of a gallery over several): the entries go back to the parent,
    // one per line, `ENTRY <kind index> <bytes> <json>`; the parent writes the manifest.
    if a.child {
        for (e, d) in entries.iter().zip(&done) { println!("ENTRY {} {} {}", e.0, d.as_ref().unwrap().0, e.1); }
        return;
    }
    let mut packs = vec![format!("{{\"id\":{},\"hash\":{}}}", js(&era.pack.id), js(&era.pack.hash_hex()))];
    for id in gallery_packs(a) {
        let out = crate::runner::child(args, id).env("RB_GALLERY_GEN", &generation.tag).stderr(std::process::Stdio::inherit()).output()
            .unwrap_or_else(|e| { eprintln!("rb gallery --era {id}: {e}"); generation.abandon(); std::process::exit(1) });
        if !out.status.success() { eprintln!("rb gallery --era {id} failed: the index is not replaced"); generation.abandon(); std::process::exit(out.status.code().unwrap_or(1)) }
        let p = rb_data::builtin(id).expect("built-in pack");
        packs.push(format!("{{\"id\":{},\"hash\":{}}}", js(&p.id), js(&p.hash_hex())));
        for l in String::from_utf8_lossy(&out.stdout).lines() {
            let Some((k, b, json)) = parse_entry(l) else { continue };
            total += b;
            entries.push((k, json.to_string()));
        }
    }
    write_manifest(&dir, &generation, entries, packs, total, hz, thin);
}

/// The index of a gallery directory.
const INDEX: &str = "index.json";

/// One refresh of a gallery directory: its replays are `<stem>.<tag>.json`, published together
/// by replacing `index.json` (module doc).
struct Generation { dir: std::path::PathBuf, tag: String }

impl Generation {
    /// `tag`: the parent's (a child process), else a new one (`g<unix seconds>-<pid>`).
    fn new(dir: &std::path::Path, tag: Option<String>) -> Generation {
        let tag = tag.filter(|t| is_tag(t)).unwrap_or_else(|| {
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            format!("g{secs}-{}", std::process::id())
        });
        Generation { dir: dir.to_path_buf(), tag }
    }

    /// The file name of a replay of this generation.
    fn file(&self, stem: &str) -> String { format!("{stem}.{}.json", self.tag) }

    /// The generation of a file name (`<stem>.<tag>.json`), if it has one.
    fn tag_of(name: &str) -> Option<&str> { name.strip_suffix(".json")?.rsplit_once('.').map(|x| x.1).filter(|t| is_tag(t)) }

    /// The files an index lists (`"file":"..."` of its entries; none if it cannot be read).
    fn listed(&self) -> Vec<String> {
        let Ok(s) = std::fs::read_to_string(self.dir.join(INDEX)) else { return vec![] };
        s.split("{\"file\":\"").skip(1).filter_map(|r| r.find('"').map(|e| r[..e].to_string())).collect()
    }

    /// Replace the index with `manifest` in one rename, then remove the replays of older
    /// generations that neither it nor the index it replaced lists.
    fn publish(&self, manifest: &str) -> std::io::Result<()> {
        let prev = self.listed();
        let tmp = self.dir.join(format!(".{INDEX}.{}.tmp", self.tag));
        std::fs::write(&tmp, manifest).and_then(|_| std::fs::rename(&tmp, self.dir.join(INDEX))).inspect_err(|_| { std::fs::remove_file(&tmp).ok(); })?;
        let keep: std::collections::BTreeSet<String> = prev.into_iter().chain(self.listed()).collect();
        for e in std::fs::read_dir(&self.dir)?.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if Self::tag_of(&name).is_some_and(|t| t != self.tag) && !keep.contains(&name) { std::fs::remove_file(e.path()).ok(); }
        }
        Ok(())
    }

    /// Remove this generation's replays (a failed refresh; the index is not touched).
    fn abandon(&self) {
        let Ok(rd) = std::fs::read_dir(&self.dir) else { return };
        for e in rd.flatten() {
            if Self::tag_of(&e.file_name().to_string_lossy()) == Some(self.tag.as_str()) { std::fs::remove_file(e.path()).ok(); }
        }
    }
}

/// A generation tag: `g<digits>-<digits>`.
fn is_tag(t: &str) -> bool {
    t.strip_prefix('g').and_then(|r| r.split_once('-')).is_some_and(|(a, b)| !a.is_empty() && !b.is_empty() && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(files: &[&str]) -> String {
        format!("{{\"format\":\"rb-gallery\",\"entries\":[\n{}\n]}}\n", files.iter().map(|f| format!("{{\"file\":{},\"scenario\":\"x\"}}", js(f))).collect::<Vec<_>>().join(",\n"))
    }

    /// Review 938cc52, finding 7: a refresh that fails (here after its last pack's replays are
    /// written) leaves the previous index and every file it lists readable and unchanged; one
    /// that succeeds replaces the index at once, keeps the generation before it for readers that
    /// loaded the old index, and removes older ones and orphans (never untagged files).
    #[test]
    fn generations_publish_atomically() {
        let dir = std::env::temp_dir().join(format!("rb-gallery-gen-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        std::fs::create_dir_all(&dir).unwrap();
        let rd = |f: &str| std::fs::read_to_string(dir.join(f)).ok();
        let write = |f: &str, s: &str| std::fs::write(dir.join(f), s).unwrap();
        // the previous generation, and an untagged file of the old layout
        let g1 = Generation::new(&dir, Some("g1-1".into()));
        let (a1, b1) = (g1.file("bocage-s1"), g1.file("drill-s1"));
        assert_eq!(a1, "bocage-s1.g1-1.json");
        write(&a1, "A1"); write(&b1, "B1"); write("legacy-s1.json", "L");
        g1.publish(&index(&[&a1, &b1])).unwrap();
        let idx1 = rd(INDEX).unwrap();
        // a refresh that fails in its last child: its files go, the previous index stays
        let g2 = Generation::new(&dir, Some("g2-2".into()));
        write(&g2.file("bocage-s1"), "A2"); write(&g2.file("napoleonic-s1"), "N2");
        g2.abandon();
        assert_eq!(rd(INDEX).as_deref(), Some(idx1.as_str()));
        assert_eq!((rd(&a1).as_deref(), rd(&b1).as_deref()), (Some("A1"), Some("B1")));
        assert!(rd(&g2.file("bocage-s1")).is_none() && rd(&g2.file("napoleonic-s1")).is_none());
        // a refresh that succeeds: new index, the previous generation still readable
        let g3 = Generation::new(&dir, Some("g3-3".into()));
        let a3 = g3.file("bocage-s1");
        write(&a3, "A3"); write("orphan-s1.g0-9.json", "O");
        g3.publish(&index(&[&a3])).unwrap();
        assert_eq!(g3.listed(), vec![a3.clone()]);
        assert_eq!((rd(&a1).as_deref(), rd(&b1).as_deref(), rd(&a3).as_deref()), (Some("A1"), Some("B1"), Some("A3")));
        assert!(rd("orphan-s1.g0-9.json").is_none(), "an orphan of a failed generation is removed");
        // the next one removes the generation before the previous
        let g4 = Generation::new(&dir, Some("g4-4".into()));
        let a4 = g4.file("bocage-s1");
        write(&a4, "A4");
        g4.publish(&index(&[&a4])).unwrap();
        assert!(rd(&a1).is_none() && rd(&b1).is_none());
        assert_eq!((rd(&a3).as_deref(), rd(&a4).as_deref(), rd("legacy-s1.json").as_deref()), (Some("A3"), Some("A4"), Some("L")));
        assert!(std::fs::read_dir(&dir).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".tmp")));
        assert!(is_tag("g1765400000-1234") && !is_tag("s1") && !is_tag("g-1") && Generation::tag_of("bocage-s1.json").is_none());
        std::fs::remove_dir_all(&dir).ok();
    }
}

#[test]
fn explicit_limit_overrides_gallery_even_at_default() {
    let mut sc = rb_sim::scenario::find("hedgerow").unwrap();
    sc.gallery_limit_s = 720.0;
    for limit in [None, Some(1799), Some(1800), Some(1801)] {
        let args = limit.map_or_else(Vec::new, |l| vec!["--limit".into(), l.to_string()]);
        let a = crate::opts::parse(&args).0;
        let jobs = jobs_of(&a, &[sc.clone()], 1, None, 0.0, &str::to_string);
        assert_eq!(jobs[0].opts.cfg.time_limit_s, limit.unwrap_or(720) as f64);
    }
}
