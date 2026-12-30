//! The flags every simulation command shares (`rb run`, `batch`, `replay`, …): parsing, the
//! usage text, the era pack selection and the scenarios a command runs. A command that needs a
//! flag of its own declares it in its file (`cmd/*.rs`) and reads it with [`own_flag`]; the
//! flags here are the common ones (and, for compatibility, the older command flags such as
//! `--platoons` or `--at`, which every command has always accepted).
use crate::cmd::{Command, Group};
use rb_sim::experiment::Experiment;
use rb_sim::scenario::{Quality, Scenario, ScenarioConfig};
use std::sync::OnceLock;

/// Era pack and variant flags, the tail of `rb --help`.
const FLAGS_HELP: &str = "era pack: every scenario names its pack (data/eras/<id>); it is selected before the scenario is built.
          --era ID   use the built-in pack ID (with --scenario all: only that pack's scenarios)
          --pack DIR read the pack from a directory (it stands in for the built-in pack of its id)
          With --scenario all (batch, facing), and always for validate and gallery, with no --era/--pack,
          the scenarios of each further pack run in a child process (rb ... --era ID), one pack per process.
variant flags: --scenario NAME --quality SIDE=trained|green|veteran --variant NAME --no-whistles --no-lod --limit SECONDS
          SIDE: 0, 1 or an army id (us, german, british, french); --variant: a flag the organisation
          tables test (1944: no_bar, no_mg). 1944 aliases: --us-green --us-veteran --ger-green
          --ger-veteran (--quality 0=/1=), --no-bar --no-mg (--variant no_bar / no_mg).
          --variant formation_perception enables experimental formation observations.
          --variant auditory_habituation experiments with recurring distant gunfire.
          --variant shared_attention shares attention between search, hearing, messages and tasks.
          Training grounds accept --variant emergency and --variant paint independently.
          Battalion watches accept one of --variant relief_left, relief_right or relief_wait.
          With a reserve escort, add --variant relief_keep_scout to leave the scout with the squad.
          Work-in-progress scenarios (Status::Wip) run by name; RB_WIP=1 lists them in `all`.";

/// The command table of this process (the binary's, `crate::dispatch`), for the usage text.
pub(crate) static COMMANDS: OnceLock<&'static [&'static Command]> = OnceLock::new();

/// The usage text: every listed command's lines, the development tools after the others, then
/// the shared flags.
pub fn usage_text() -> String {
    let cmds = COMMANDS.get().copied().unwrap_or(&[]);
    let mut s = String::from("usage:\n");
    for c in cmds.iter().filter(|c| c.group == Group::Sim) { s.push_str(c.help); }
    s.push_str("development (docs/08-dev-loop.md; --help on each):\n");
    for c in cmds.iter().filter(|c| c.group == Group::Dev) { s.push_str(c.help); }
    s.push_str(FLAGS_HELP);
    s
}

pub fn usage() -> ! {
    eprintln!("{}", usage_text());
    std::process::exit(2)
}

#[derive(Clone)]
pub struct Opts { pub pack: Option<String>, pub era: Option<String>, pub child: bool, pub umpire: rb_sim::drills::Umpire, pub combat: bool, pub cfg: ScenarioConfig, pub runs: usize, pub seed0: u64, pub log: bool, pub out: Option<String>, pub no_lod: bool, pub scenario: String, pub hz: u32, pub no_legacy: bool, pub thin: f64, pub profile: bool, pub quiet: bool, pub platoons: usize, pub minutes: f64, pub at: Option<String>,
    /// Whether the caller supplied --limit, even when it equals the global default.
    pub explicit_limit: bool,
    /// Flags a command declared itself (`parse_with`), with their values (`None`: a switch).
    pub own: Vec<(&'static str, Option<String>)> }

/// A command's own flag: its name, and whether it takes a value.
pub type OwnFlag = (&'static str, bool);

/// The value of a command's own flag (`Some("")` for a switch given), if given.
pub fn own_flag<'a>(o: &'a Opts, name: &str) -> Option<&'a str> { o.own.iter().rev().find(|f| f.0 == name).map(|f| f.1.as_deref().unwrap_or("")) }

/// Options A and, after `--b`, B (`rb ab`).
pub fn parse(args: &[String]) -> (Opts, Option<Opts>) { parse_with(args, &[]) }

/// `parse`, also accepting the command's own flags `own`.
pub fn parse_with(args: &[String], own: &[OwnFlag]) -> (Opts, Option<Opts>) {
    let mut a = Opts { pack: None, era: None, child: false, umpire: Default::default(), combat: false, cfg: ScenarioConfig::default(), runs: 200, seed0: 1, log: false, out: None, no_lod: false, scenario: "hedgerow".into(), hz: 2, no_legacy: false, thin: 0.0, profile: false, quiet: false, platoons: 9, minutes: 10.0, at: None, explicit_limit: false, own: vec![] };
    let mut b: Option<Opts> = None;
    let mut i = 0;
    while i < args.len() {
        let cur = if b.is_some() { b.as_mut().unwrap() } else { &mut a };
        let num = |i: &mut usize| -> String { *i += 1; args.get(*i).cloned().unwrap_or_else(|| usage()) };
        match args[i].as_str() {
            "--seed" => { cur.cfg.seed = num(&mut i).parse().unwrap(); }
            "--runs" | "--runs-per" => { cur.runs = num(&mut i).parse().unwrap(); }
            "--seed0" => { cur.seed0 = num(&mut i).parse().unwrap(); }
            "--limit" => {
                let limit = num(&mut i).parse::<f64>().unwrap_or_else(|_| usage());
                if !limit.is_finite() || limit < 0.0 { usage() }
                cur.cfg.time_limit_s = limit;
                cur.explicit_limit = true;
            }
            "--out" => { cur.out = Some(num(&mut i)); }
            "--scenario" => { cur.scenario = num(&mut i); }
            "--pack" => { cur.pack = Some(num(&mut i)); }
            "--era" => { cur.era = Some(num(&mut i)); }
            "--child" => cur.child = true,
            "--log" => cur.log = true,
            "--profile" => cur.profile = true,
            "--quiet" => cur.quiet = true,
            "--hz" => { cur.hz = num(&mut i).parse::<u32>().unwrap().clamp(1, 10); }
            "--no-legacy" => cur.no_legacy = true,
            "--thin" => { cur.thin = num(&mut i).parse::<f64>().unwrap().max(0.0); }
            // (1944 aliases: side 0 is the US army, side 1 the German; no_bar, no_mg are flags of
            // the 1944 organisation tables)
            "--us-green" => cur.cfg.quality[0] = Quality::GREEN,
            "--us-veteran" => cur.cfg.quality[0] = Quality::VETERAN,
            "--ger-green" => cur.cfg.quality[1] = Quality::GREEN,
            "--ger-veteran" => cur.cfg.quality[1] = Quality::VETERAN,
            "--no-bar" => cur.cfg.set_variant("no_bar"),
            "--no-mg" => cur.cfg.set_variant("no_mg"),
            "--quality" => { let (s, q) = parse_quality(&num(&mut i)); cur.cfg.quality[s] = q; }
            "--variant" => { let v = num(&mut i); cur.cfg.set_variant(&v); }
            "--no-whistles" => cur.cfg.no_whistles = true,
            "--no-lod" => cur.no_lod = true,
            "--combat" => cur.combat = true,
            "--umpire-casualties" => { cur.umpire.rate_s = Some(rb_sim::drills::Umpire::parse_rate(&num(&mut i)).unwrap_or_else(|| usage())); }
            "--umpire-kill" | "--umpire-wound" => { let kill = args[i] == "--umpire-kill"; let c = rb_sim::drills::Umpire::parse_call(&num(&mut i), kill).unwrap_or_else(|| usage()); cur.umpire.calls.push(c); }
            "--platoons" => { cur.platoons = num(&mut i).parse::<usize>().unwrap().max(1); }
            "--at" => { cur.at = Some(num(&mut i)); }
            "--minutes" => { cur.minutes = num(&mut i).parse().unwrap(); }
            "--b" => { let mut nb = a.clone(); nb.cfg = ScenarioConfig { seed: a.cfg.seed, time_limit_s: a.cfg.time_limit_s, ..ScenarioConfig::default() }; b = Some(nb); }
            f => match own.iter().find(|o| o.0 == f) {
                Some(&(name, true)) => { let v = num(&mut i); cur.own.push((name, Some(v))); }
                Some(&(name, false)) => cur.own.push((name, None)),
                None => usage(),
            },
        }
        i += 1;
    }
    (a, b)
}

/// The options of a simulation command (`args[0]` is the command), its era pack selected.
pub fn sim_opts(args: &[String]) -> (Opts, Option<Opts>) { sim_opts_with(args, &[]) }

/// `sim_opts` with the command's own flags.
pub fn sim_opts_with(args: &[String], own: &[OwnFlag]) -> (Opts, Option<Opts>) {
    let (a, b) = parse_with(&args[1..], own);
    select_pack(&a);
    (a, b)
}

/// `--quality SIDE=NAME`: SIDE is a side index (0, 1) or the id or name of the army a built-in
/// pack puts on that side (`us`, `german`, `british`, `french`; it must be the same index in
/// every pack that has it); NAME a preset (`Quality::PRESETS`: trained, green, veteran).
fn parse_quality(arg: &str) -> (usize, Quality) {
    let bad = |m: String| -> ! { eprintln!("--quality {arg}: {m}"); std::process::exit(2) };
    let Some((side, name)) = arg.split_once('=') else { bad("expected SIDE=NAME".into()) };
    let q = Quality::named(name).unwrap_or_else(|| bad(format!("no quality {name:?} (known: {})", Quality::PRESETS.map(|p| p.0).join(", "))));
    let n = ScenarioConfig::default().quality.len();
    if let Ok(i) = side.parse::<usize>() { return if i < n { (i, q) } else { bad(format!("side {i}: there are {n} sides")) } }
    let mut found: Vec<usize> = vec![];
    for id in rb_data::BUILTIN {
        let Some(armies) = rb_data::builtin(id).and_then(|p| rb_data::org::sides(p).ok()) else { continue };
        for (i, a) in armies.iter().enumerate() { if (a.id.eq_ignore_ascii_case(side) || a.name.eq_ignore_ascii_case(side)) && !found.contains(&i) { found.push(i); } }
    }
    match found[..] {
        [i] if i < n => (i, q),
        [] => bad(format!("no side or army {side:?} (give 0 or 1, or an army id of a built-in pack)")),
        _ => bad(format!("army {side:?} is on different sides in different packs; give the index")),
    }
}

pub(crate) fn quality_name(q: &Quality) -> &'static str { q.name().unwrap_or("custom") }

/// The experiment a seed of these options is (scenario, configuration, effective fidelity
/// policy, scheduled interventions), resolved once: every command runs it and writes its
/// header from it.
pub fn experiment(o: &Opts, sc: &Scenario, seed: u64) -> Experiment {
    let mut cfg = o.cfg.clone(); cfg.seed = seed;
    Experiment::resolve(sc, &cfg, !o.no_lod, &o.umpire)
}

/// One-line summary of the effective options for text output.
pub fn options_line(o: &Opts, exp: &Experiment) -> String {
    let c = &o.cfg;
    // (the older text for sides 0 and 1 and the 1944 flags; other variants appended)
    let others: Vec<&str> = c.variants.iter().map(String::as_str).filter(|v| *v != "no_bar" && *v != "no_mg").collect();
    format!("scenario {} · runs {} from seed {} · limit {} s · US {} · German {} · no-bar {} · no-mg {} · no-whistles {} · lod {}{}",
        o.scenario, o.runs, o.seed0, c.time_limit_s, quality_name(&c.quality[0]), quality_name(&c.quality[1]), c.variant("no_bar"), c.variant("no_mg"), c.no_whistles, exp.lod,
        if others.is_empty() { String::new() } else { format!(" · variants {}", others.join(",")) })
}

/// The scenarios of a command: one by name, or with `--scenario all` every registry scenario of
/// the pack in use (the others run in child processes, `run_other_packs`).
pub fn scenarios(o: &Opts) -> Vec<Scenario> {
    if o.scenario != "all" { return vec![scenario(o)] }
    let list: Vec<_> = rb_sim::scenario::registry().into_iter().filter(rb_sim::pack::in_use).collect();
    if list.is_empty() {
        eprintln!("no registry scenarios in pack {} for --scenario all (name a scenario explicitly)", rb_sim::pack::current().pack.id);
        std::process::exit(2)
    }
    list
}

/// Commands producing a single record must resolve exactly the scenario they advertise.
pub fn scenario(o: &Opts) -> Scenario {
    if o.scenario == "all" {
        eprintln!("this command needs one named scenario, got --scenario all");
        std::process::exit(2)
    }
    let sc = rb_sim::scenario::find(&o.scenario).unwrap_or_else(|| {
        let scoped = o.era.is_some() || o.pack.is_some();
        let listed = |s: &Scenario| !scoped || rb_sim::pack::in_use(s);
        let ready = rb_sim::scenario::ready().into_iter().filter(listed).map(|s| s.name).collect::<Vec<_>>();
        eprintln!("unknown scenario {}; known: {}", o.scenario, ready.join(", "));
        // (on a line of its own: `rb fingerprint` reads the line above as the list to run)
        let wip: Vec<&str> = rb_sim::scenario::all().into_iter().filter(listed).filter(|s| s.status == rb_sim::scenario::Status::Wip).map(|s| s.name).collect();
        if !wip.is_empty() { eprintln!("work in progress (by name only): {}", wip.join(", ")); }
        std::process::exit(2) });
    if !rb_sim::pack::in_use(&sc) {
        eprintln!("scenario {} belongs to pack {}, select a scenario in pack {} with --scenario NAME", sc.name, sc.pack, rb_sim::pack::current().pack.id);
        std::process::exit(2)
    }
    sc
}

/// Select the era pack before anything is built (docs/06 §3.1): `--pack DIR`, else `--era ID`,
/// else the pack of the named scenario; with `--scenario all` the default 1944 pack (the
/// scenarios of other packs then run in child processes, `run_other_packs`).
pub fn select_pack(a: &Opts) {
    let fail = |what: &str, e: rb_data::Error| -> ! { eprintln!("{what}: {e}"); std::process::exit(2) };
    if let Some(dir) = &a.pack {
        // (its scenario files are listed in place of the built-in pack's: edits run without a rebuild)
        match rb_data::load_dir(std::path::Path::new(dir)) {
            Ok(p) => { rb_sim::scenario_data::use_pack(p); if let Err(e) = rb_sim::pack::select(p) { fail(&format!("pack {dir}"), e) } }
            Err(e) => fail(&format!("pack {dir}"), e),
        }
    } else if let Some(id) = &a.era {
        let p = rb_data::builtin(id).unwrap_or_else(|| { eprintln!("--era {id}: no built-in pack {id} (built-in: {})", rb_data::BUILTIN.join(", ")); std::process::exit(2) });
        if let Err(e) = rb_sim::pack::select(p) { fail(&format!("pack {id}"), e) }
    }
    // The scenario's own pack, unless a pack was chosen and the scenario is only the default.
    let default_scenario = a.scenario == "hedgerow" && (a.era.is_some() || a.pack.is_some());
    if a.scenario != "all" && !default_scenario {
        if let Some(sc) = rb_sim::scenario::find(&a.scenario) {
            if let Err(e) = rb_sim::pack::select_for(&sc) { fail("pack", e) }
        }
    }
    // Variant flags no organisation table of the pack names: a scenario builder may still read
    // one, so this only warns (`ScenarioConfig::variant` is false for a flag not given).
    if !a.cfg.variants.is_empty() {
        let era = rb_sim::pack::current();
        let known = era.variant_flags();
        let sc = rb_sim::scenario::find(&a.scenario);
        let ground = sc.as_ref().is_some_and(|sc| sc.course.is_some());
        use rb_sim::battalion::relief;
        let watch = sc.as_ref().and_then(|sc| sc.battalion_relief.as_ref());
        if let Err(why) = relief::validate_choices(watch, &a.cfg) {
            eprintln!("{why}");
            std::process::exit(2);
        }
        for v in a.cfg.variants.iter().filter(|v| {
            !matches!(v.as_str(), rb_sim::experiment::FORMATION_PERCEPTION_VARIANT | rb_sim::experiment::AUDITORY_HABITUATION_VARIANT | rb_sim::experiment::SHARED_ATTENTION_VARIANT)
                && !known.contains(&v.as_str())
                && !(ground && matches!(v.as_str(), rb_sim::drills::grounds::WARNING | rb_sim::drills::grounds::PAINT))
                && !(watch.is_some() && (relief::VARIANTS.contains(&v.as_str()) || v.as_str() == relief::KEEP_SCOUT))
        }) {
            eprintln!("note: variant {v:?} is named by no organisation table of pack {} (known: {})", era.pack.id, known.join(", "));
        }
    }
}
