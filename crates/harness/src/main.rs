//! rb: command-line harness. Single runs, Monte Carlo batches, A/B comparisons with
//! common random numbers, and replay export for the observer viewer.
use rb_core::events::Event;
use rb_sim::scenario::{Quality, Scenario, ScenarioConfig};
use rb_sim::stats::{Outcome, RunSummary, CLASS_NAMES};
use std::collections::BTreeMap;
use std::io::Write;

mod facing;

fn usage() -> ! {
    eprintln!("usage:
  rb run    [--seed N] [variant flags] [--log]      one engagement, summary and timeline
            [--profile] [--quiet]                   per-stage timers; no verbose event log
  rb batch  [--runs N] [--seed0 N] [variant flags]  Monte Carlo, aggregate statistics
  rb ab     [--runs N] --b <variant flags>          A vs B on common random numbers
  rb replay [--seed N] [variant flags] --out FILE   export a replay (JSON) for the viewer
            [--hz N] [--no-legacy]                  schema v2 track rate (default 2); drop the v1 frames
  rb validate [--runs N]                            engagement-level bands over all scenarios (docs/03)
  rb lodcheck [--runs N]                            fidelity-switch consistency test (P9)
  rb scale  [--platoons N] [--minutes M] [--no-lod] synthetic march out of contact: N US rifle platoons
                                                    (9 = battalion, 27 = regiment), real-time factor
  rb probe  [--seed N] --out ID@T                   a person's beliefs next to the truth at time T
  rb facing [--scenario NAME|all] [--seed N | --runs N --seed0 N] [--at T1,T2,..] [--log]
                                                    stationary men: facing vs nearest enemy, believed threat,
                                                    its source and plan reason; contact error vs claimed err_m
  rb cqb    [--runs N] [--seed0 N] [--scenario cqb-NAME] close-combat exercises: expectation, outcome, who saw
            [--limit S]                             and fired first, P(hit) per round by weapon, state and
                                                    range, grenades, entry (default all cqb-*, 180 s limit)
  rb drill  [--runs N] [--scenario drill-NAME]      training field: measures of order (spacing, shape, cohesion,
            [--combat]                              signal response, rushes, leader place, jitter, idle, refusals)
            [--umpire-casualties rate=1/120s]       by training level (green, trained, veteran); --combat: the
            [--umpire-kill ROLE@T] [--umpire-wound ROLE@T]  same on bocage, hedgerow, meeting before/after first shot
  rb trace  [--seed N] [variant flags]              per-person order trace (sent, received, adopted,
                                                    reasons, refusals) and final beliefs
variant flags: --scenario NAME|all --us-green --us-veteran --ger-green --ger-veteran --no-bar --no-mg --no-whistles --no-lod --limit SECONDS");
    std::process::exit(2)
}

#[derive(Clone)]
struct Opts { umpire: rb_sim::drills::Umpire, combat: bool, cfg: ScenarioConfig, runs: usize, seed0: u64, log: bool, out: Option<String>, no_lod: bool, scenario: String, hz: u32, no_legacy: bool, profile: bool, quiet: bool, platoons: usize, minutes: f64, at: Option<String> }

fn parse(args: &[String]) -> (Opts, Option<Opts>) {
    let mut a = Opts { umpire: Default::default(), combat: false, cfg: ScenarioConfig::default(), runs: 200, seed0: 1, log: false, out: None, no_lod: false, scenario: "hedgerow".into(), hz: 2, no_legacy: false, profile: false, quiet: false, platoons: 9, minutes: 10.0, at: None };
    let mut b: Option<Opts> = None;
    let mut i = 0;
    while i < args.len() {
        let cur = if b.is_some() { b.as_mut().unwrap() } else { &mut a };
        let num = |i: &mut usize| -> String { *i += 1; args.get(*i).cloned().unwrap_or_else(|| usage()) };
        match args[i].as_str() {
            "--seed" => { cur.cfg.seed = num(&mut i).parse().unwrap(); }
            "--runs" => { cur.runs = num(&mut i).parse().unwrap(); }
            "--seed0" => { cur.seed0 = num(&mut i).parse().unwrap(); }
            "--limit" => { cur.cfg.time_limit_s = num(&mut i).parse().unwrap(); }
            "--out" => { cur.out = Some(num(&mut i)); }
            "--scenario" => { cur.scenario = num(&mut i); }
            "--log" => cur.log = true,
            "--profile" => cur.profile = true,
            "--quiet" => cur.quiet = true,
            "--hz" => { cur.hz = num(&mut i).parse::<u32>().unwrap().clamp(1, 10); }
            "--no-legacy" => cur.no_legacy = true,
            "--us-green" => cur.cfg.us_quality = Quality::GREEN,
            "--us-veteran" => cur.cfg.us_quality = Quality::VETERAN,
            "--ger-green" => cur.cfg.ger_quality = Quality::GREEN,
            "--ger-veteran" => cur.cfg.ger_quality = Quality::VETERAN,
            "--no-bar" => cur.cfg.us_no_bar = true,
            "--no-mg" => cur.cfg.ger_no_mg = true,
            "--no-whistles" => cur.cfg.no_whistles = true,
            "--no-lod" => cur.no_lod = true,
            "--combat" => cur.combat = true,
            "--umpire-casualties" => { cur.umpire.rate_s = Some(rb_sim::drills::Umpire::parse_rate(&num(&mut i)).unwrap_or_else(|| usage())); }
            "--umpire-kill" | "--umpire-wound" => { let kill = args[i] == "--umpire-kill"; let c = rb_sim::drills::Umpire::parse_call(&num(&mut i), kill).unwrap_or_else(|| usage()); cur.umpire.calls.push(c); }
            "--platoons" => { cur.platoons = num(&mut i).parse::<usize>().unwrap().max(1); }
            "--at" => { cur.at = Some(num(&mut i)); }
            "--minutes" => { cur.minutes = num(&mut i).parse().unwrap(); }
            "--b" => { let mut nb = a.clone(); nb.cfg = ScenarioConfig { seed: a.cfg.seed, time_limit_s: a.cfg.time_limit_s, ..ScenarioConfig::default() }; b = Some(nb); }
            _ => usage(),
        }
        i += 1;
    }
    (a, b)
}

/// Build identity: git commit plus `-dirty` (see build.rs), or `unknown`.
const BUILD_ID: &str = env!("RB_BUILD_ID");

fn quality_name(q: &Quality) -> &'static str {
    let same = |a: &Quality| a.hold_mrad == q.hold_mrad && a.training_months == q.training_months && a.proficiency == q.proficiency && a.cohesion == q.cohesion;
    if same(&Quality::TRAINED) { "trained" } else if same(&Quality::GREEN) { "green" } else if same(&Quality::VETERAN) { "veteran" } else { "custom" }
}

/// Every effective option of a run (defaults included), as JSON. `seed` is the run's seed,
/// or None for a batch (then `seed0` and `runs` are given).
fn options_json(o: &Opts, seed: Option<u64>) -> String {
    let c = &o.cfg;
    let q = |q: &Quality| format!("{{\"name\":\"{}\",\"hold_mrad\":{},\"training_months\":{},\"proficiency\":{},\"cohesion\":{}}}", quality_name(q), q.hold_mrad, q.training_months, q.proficiency, q.cohesion);
    let seeds = match seed { Some(s) => format!("\"seed\":{s}"), None => format!("\"seed0\":{},\"runs\":{}", o.seed0, o.runs) };
    format!("{{\"scenario\":\"{}\",{seeds},\"time_limit_s\":{},\"us_quality\":{},\"ger_quality\":{},\"no_bar\":{},\"no_mg\":{},\"no_whistles\":{},\"lod\":{},\"hz\":{},\"no_legacy\":{}}}",
        o.scenario, c.time_limit_s, q(&c.us_quality), q(&c.ger_quality), c.us_no_bar, c.ger_no_mg, c.no_whistles, !o.no_lod, o.hz, o.no_legacy)
}

/// One-line summary of the effective options for text output.
fn options_line(o: &Opts) -> String {
    let c = &o.cfg;
    format!("scenario {} · runs {} from seed {} · limit {} s · US {} · German {} · no-bar {} · no-mg {} · no-whistles {} · lod {}",
        o.scenario, o.runs, o.seed0, c.time_limit_s, quality_name(&c.us_quality), quality_name(&c.ger_quality), c.us_no_bar, c.ger_no_mg, c.no_whistles, !o.no_lod)
}

fn scenarios(o: &Opts) -> Vec<Scenario> {
    if o.scenario == "all" { return rb_sim::scenario::registry() }
    vec![rb_sim::scenario::find(&o.scenario).unwrap_or_else(|| { eprintln!("unknown scenario {}; known: {}", o.scenario, rb_sim::scenario::all().iter().map(|s| s.name).collect::<Vec<_>>().join(", ")); std::process::exit(2) })]
}

fn run_one(o: &Opts, seed: u64, verbose: bool) -> (rb_sim::Sim, RunSummary) {
    let sc = &scenarios(o)[0];
    let terrain = (sc.terrain)();
    let mut cfg = o.cfg.clone(); cfg.seed = seed;
    rb_sim::run_with(sc, &cfg, &terrain, verbose && !o.quiet, !o.no_lod && !rb_sim::drills::is_drill(sc.name), o.profile)
}

/// Run seeds in parallel on all cores; results in seed order.
fn batch(o: &Opts) -> Vec<RunSummary> { batch_sc(o, &scenarios(o)[0]) }

fn batch_sc(o: &Opts, sc: &Scenario) -> Vec<RunSummary> {
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
    let terrain = std::sync::Arc::new((sc.terrain)());
    let next = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let results = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            let (terrain, next, results, o, sc) = (terrain.clone(), next.clone(), results.clone(), o.clone(), sc.clone());
            s.spawn(move || loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= o.runs { break }
                let mut cfg = o.cfg.clone(); cfg.seed = o.seed0 + i as u64;
                let (_, r) = rb_sim::run(&sc, &cfg, &terrain, false, !o.no_lod);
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

/// Quantile p of the finite values (runs with no value for a metric, e.g. no shot fired, carry NaN).
fn q(v: &mut [f64], p: f64) -> f64 {
    let mut f: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if f.is_empty() { return f64::NAN }
    f.sort_by(f64::total_cmp);
    f[((f.len() - 1) as f64 * p).round() as usize]
}

fn report(name: &str, rs: &[RunSummary]) {
    let n = rs.len() as f64;
    println!("== {name}: {} runs", rs.len());
    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    for r in rs { *outcomes.entry(format!("{:?}", r.outcome)).or_default() += 1; }
    for (k, v) in &outcomes { println!("  {k:<22} {:5.1}%", 100.0 * *v as f64 / n); }
    let col = |f: &dyn Fn(&RunSummary) -> f64| -> (f64, f64, f64) { let mut v: Vec<f64> = rs.iter().map(f).collect(); (q(&mut v, 0.1), q(&mut v, 0.5), q(&mut v, 0.9)) };
    let line = |label: &str, f: &dyn Fn(&RunSummary) -> f64| { let (a, b, c) = col(f); println!("  {label:<34} p10 {a:9.1}  median {b:9.1}  p90 {c:9.1}"); };
    line("duration (s)", &|r| r.duration_s);
    line("first shot (s)", &|r| r.stats.first_shot_t.unwrap_or(f64::NAN));
    line("opening range (m)", &|r| r.stats.opening_range_m.unwrap_or(f64::NAN));
    for (s, nm) in [(0, "US"), (1, "German")] {
        line(&format!("{nm} killed"), &|r| r.sides[s].killed as f64);
        line(&format!("{nm} wounded (alive)"), &|r| r.sides[s].wounded as f64);
        line(&format!("{nm} incapacitated"), &|r| r.sides[s].incapacitated as f64);
        line(&format!("{nm} rounds fired"), &|r| r.sides[s].rounds as f64);
        line(&format!("{nm} rounds per enemy hit"), &|r| r.sides[s].rounds as f64 / (r.sides[s].hits as f64).max(1.0));
    }
    // Share of enemy hits by weapon class.
    for s in 0..2 {
        let tot: f64 = rs.iter().map(|r| r.stats.hits[s].iter().sum::<u64>() as f64).sum::<f64>().max(1.0);
        let shares: Vec<String> = (0..7).filter_map(|c| { let h: f64 = rs.iter().map(|r| r.stats.hits[s][c] as f64).sum(); (h > 0.0).then(|| format!("{} {:.0}%", CLASS_NAMES[c], 100.0 * h / tot)) }).collect();
        println!("  {} hits by weapon: {}", ["US", "German"][s], shares.join(", "));
    }
    let mut hr: Vec<f64> = rs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
    println!("  hit range (m)                      p10 {:9.1}  median {:9.1}  p90 {:9.1}", q(&mut hr, 0.1), q(&mut hr, 0.5), q(&mut hr, 0.9));
    line("messages sent", &|r| r.stats.msgs_sent as f64);
    line("messages lost (runner down)", &|r| r.stats.msgs_lost as f64);
    line("acts refused", &|r| r.stats.refused as f64);
    line("fratricide hits (US)", &|r| r.stats.fratricide_hits[0] as f64);
    line("fratricide hits (German)", &|r| r.stats.fratricide_hits[1] as f64);
    println!("  fratricide by weapon per run: {}", (0..7).filter_map(|c| { let h: f64 = rs.iter().map(|r| r.stats.fratricide_by_class[c] as f64).sum::<f64>() / n; (h > 0.0).then(|| format!("{} {:.1}", CLASS_NAMES[c], h)) }).collect::<Vec<_>>().join(", "));
    let mut why: BTreeMap<&str, u64> = BTreeMap::new();
    for r in rs { for (k, v) in &r.stats.refused_by { *why.entry(k).or_default() += v; } }
    let mut why: Vec<_> = why.into_iter().collect(); why.sort_by(|a, b| b.1.cmp(&a.1));
    println!("  refusals per run: {}", why.iter().take(8).map(|(k, v)| format!("{k} {:.0}", *v as f64 / n)).collect::<Vec<_>>().join(", "));
    line("fidelity switches", &|r| r.stats.fidelity_switches as f64);
    line("cpu per run (s)", &|r| r.cpu_s);
    let sim_s: f64 = rs.iter().map(|r| r.duration_s).sum(); let cpu: f64 = rs.iter().map(|r| r.cpu_s).sum();
    println!("  speed: {:.0}x real time per core", sim_s / cpu.max(1e-9));
}

fn timeline(sim: &rb_sim::Sim) {
    let w = &sim.w;
    let name = |p: rb_core::PersonId| { let x = w.person(p); format!("{} {}", w.unit(x.unit).name, x.name) };
    for e in &w.log.events {
        let line = match e {
            Event::Hit { t, shooter, victim, region, range_m, .. } => Some((*t, format!("HIT     {} hits {} ({:?}) at {:.0} m", name(*shooter), name(*victim), region, range_m))),
            Event::Wounded { t, who, region, ais } => Some((*t, format!("WOUND   {} {:?} AIS {}", name(*who), region, ais))),
            Event::Incapacitated { t, who } => Some((*t, format!("DOWN    {}", name(*who)))),
            Event::Died { t, who } => Some((*t, format!("DIED    {}", name(*who)))),
            Event::NerveChange { t, who, from, to } => Some((*t, format!("NERVE   {} {:?} -> {:?}", name(*who), from, to))),
            Event::MsgSent { t, sender, channel, summary, .. } => Some((*t, format!("SAY     {} via {:?}: {}", name(*sender), channel, summary))),
            Event::MsgLost { t, why, .. } => Some((*t, format!("LOST    message ({why})"))),
            Event::Succession { t, unit, new_leader } => Some((*t, format!("COMMAND {} now led by {}", w.unit(*unit).name, name(*new_leader)))),
            Event::Surrendered { t, who } => Some((*t, format!("SURRENDER {} gives himself up", name(*who)))),
            Event::FidelityChange { t, unit, to } => Some((*t, format!("LOD     {} -> {:?}", w.unit(*unit).name, to))),
            Event::Grenade { t, thrower, .. } => Some((*t, format!("GRENADE {}", name(*thrower)))),
            Event::Note { t, text, .. } => Some((*t, format!("NOTE    {text}"))),
            _ => None,
        };
        if let Some((t, l)) = line { println!("{:>4}:{:04.1}  {l}", (t / 60.0) as u32, t % 60.0); }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else { usage() };
    let (a, b) = parse(&args[1..]);
    match cmd.as_str() {
        "run" => {
            println!("# build {BUILD_ID}");
            println!("# options-json {}", options_json(&a, Some(a.cfg.seed)));
            let (sim, r) = run_one(&a, a.cfg.seed, true);
            if a.log { timeline(&sim); }
            report(&format!("seed {}", r.seed), &[r.clone()]);
            if let Some(p) = &sim.prof { print!("{}", p.report(r.duration_s, sim.w.persons.len())); }
            println!("  outcome: {:?} after {:.0} s", r.outcome, r.duration_s);
        }
        "batch" => {
            println!("# build {BUILD_ID}");
            println!("# options {}", options_line(&a));
            println!("# options-json {}", options_json(&a, None));
            for sc in scenarios(&a) { let rs = batch_sc(&a, &sc); report(&format!("{} — {}", sc.name, sc.summary), &rs); }
        }
        "ab" => {
            let b = b.unwrap_or_else(|| usage());
            let mut b = b; b.runs = a.runs; b.seed0 = a.seed0;
            println!("# build {BUILD_ID}");
            println!("# A options {}", options_line(&a));
            println!("# B options {}", options_line(&b));
            let ra = batch(&a); let rb = batch(&b);
            report("A", &ra); report("B", &rb);
            // Paired differences on common random numbers.
            let d: Vec<f64> = ra.iter().zip(&rb).map(|(x, y)| y.sides[0].incapacitated as f64 - x.sides[0].incapacitated as f64).collect();
            let m = d.iter().sum::<f64>() / d.len() as f64;
            let sd = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (d.len() as f64 - 1.0).max(1.0)).sqrt();
            println!("== paired B-A, US incapacitated: mean {m:+.2} ± {:.2} (95% CI)", 1.96 * sd / (d.len() as f64).sqrt());
            let win = |rs: &[RunSummary]| rs.iter().filter(|r| r.outcome == Outcome::AttackerTookObjective).count() as f64 / rs.len() as f64;
            println!("== attacker success: A {:.1}%  B {:.1}%", 100.0 * win(&ra), 100.0 * win(&rb));
        }
        "trace" => {
            println!("# build {BUILD_ID}");
            println!("# options-json {}", options_json(&a, Some(a.cfg.seed)));
            let (sim, r) = if a.umpire.active() {
                let sc = &scenarios(&a)[0];
                rb_sim::drills::run_traced(sc, &a.cfg, &(sc.terrain)(), &a.umpire, !a.no_lod && !rb_sim::drills::is_drill(sc.name))
            } else { run_one(&a, a.cfg.seed, true) };
            print_trace(&sim);
            println!("outcome: {:?} after {:.1} s", r.outcome, r.duration_s);
        }
        "probe" => {
            // rb probe --seed N --out "<person>@<t>": a person's beliefs next to the truth at time t.
            let spec = a.out.clone().unwrap_or_else(|| usage());
            let (who, at) = spec.split_once('@').unwrap_or_else(|| usage());
            let (who, at): (u32, f64) = (who.parse().unwrap(), at.parse().unwrap());
            let sc = &scenarios(&a)[0];
            let terrain = (sc.terrain)();
            let mut w = (sc.build)(&a.cfg, &terrain);
            w.log.verbose = true;
            let ctrls = rb_sim::default_controllers(&w);
            let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
            sim.policy.enabled = !a.no_lod;
            while sim.w.t < at { sim.step(); }
            let w = &sim.w; let p = w.person(rb_core::PersonId(who));
            println!("t={:.1} {} ({}) at ({:.0},{:.0}) {:?} nerve {:?} supp {:.2} stress {:.2}", w.t, p.name, w.unit(p.unit).name, p.pos.x, p.pos.y, p.posture, p.nerve.state, p.nerve.suppression, p.nerve.stress);
            println!("orders: {:?}", p.belief.orders.iter().map(|o| &o.task).collect::<Vec<_>>());
            println!("threat bearing {:?}, under fire at {:?}", p.belief.threat_bearing, p.belief.under_fire_at);
            for f in &p.belief.friends {
                println!("  friend {:>3} believed ({:.0},{:.0}) {:?} age {:.0} s | truth at ({:.0},{:.0})", f.who.0, f.pos.x, f.pos.y, f.status, w.t - f.at, w.person(f.who).pos.x, w.person(f.who).pos.y);
            }
            for c in &p.belief.contacts {
                if c.key.0 as usize >= w.persons.len() { println!("  contact synth believed ({:.0},{:.0}) ±{:.0} side {:?} visible {} heard_only {}", c.pos.x, c.pos.y, c.err_m, c.side, c.visible, c.heard_only); continue }
                let truth = w.person(rb_core::PersonId(c.key.0));
                println!("  contact {:>3} believed ({:.0},{:.0}) ±{:.0} side {:?} visible {} heard_only {} down {} | truth: {} side {} at ({:.0},{:.0}) err {:.0} m",
                    c.key.0, c.pos.x, c.pos.y, c.err_m, c.side, c.visible, c.heard_only, c.down, truth.name, truth.side.0, truth.pos.x, truth.pos.y, truth.pos.dist(c.pos));
            }
        }
        "facing" => {
            // rb facing: one seed (--seed) unless --runs is given; default times 200..600 s.
            let at = facing::parse_times(a.at.as_deref().unwrap_or("200,300,390,500,600"));
            let seeds = if args.iter().any(|x| x == "--runs") { a.seed0..a.seed0 + a.runs as u64 } else { a.cfg.seed..a.cfg.seed + 1 };
            let scs: Vec<Scenario> = scenarios(&a).into_iter().filter(|s| matches!(s.kind, rb_sim::scenario::Kind::Attack | rb_sim::scenario::Kind::Meeting)).collect();
            println!("# build {BUILD_ID} · {} · seeds {}..{} · times {:?}", scs.iter().map(|s| s.name).collect::<Vec<_>>().join(","), seeds.start, seeds.end - 1, at);
            let samples = facing::batch(&scs, &a.cfg, seeds, !a.no_lod, &at);
            facing::report(&samples, a.log);
        }
        "validate" => {
            // Engagement-level checks against docs/03-sources-and-vignettes.md section 4.
            let mut all: Vec<(String, Vec<RunSummary>)> = vec![];
            for sc in rb_sim::scenario::registry() { let rs = batch_sc(&a, &sc); all.push((sc.name.to_string(), rs)); }
            let every: Vec<&RunSummary> = all.iter().flat_map(|x| x.1.iter()).collect();
            let band = |name: &str, v: f64, lo: f64, hi: f64, src: &str| println!("  {:<46} {:8.2}   band {:>6.2}–{:<6.2} {}  [{}]", name, v, lo, hi, if (lo..=hi).contains(&v) { "ok  " } else { "MISS" }, src);
            println!("== validation over {} scenarios × {} runs", all.len(), a.runs);
            let hit: f64 = every.iter().map(|r| r.men_hit as f64).sum(); let killed: f64 = every.iter().map(|r| r.men_hit_killed as f64).sum();
            band("killed / men hit (small arms, grenades)", killed / hit.max(1.0), 0.18, 0.40, "Reister 1973 T38: 0.22 ETO all causes; ORO-T-160: >0.3 of rifle hits kill");
            let reg: Vec<f64> = (0..9).map(|i| every.iter().map(|r| r.survivor_wound_regions[i] as f64).sum()).collect();
            let tot: f64 = reg.iter().sum::<f64>().max(1.0);
            // One region per surviving wounded man, his principal wound (stats::RunSummary), as
            // Reister T45 counts the wounded. Region::ALL = Head, Neck, Thorax, Abdomen, Pelvis, ArmL, ArmR, LegL, LegR
            band("survivor wounds: lower limbs (legs, pelvis)", (reg[7] + reg[8] + reg[4]) / tot, 0.35, 0.50, "Reister T45 nonfatal: 41.5% lower extremities");
            band("survivor wounds: upper limbs", (reg[5] + reg[6]) / tot, 0.20, 0.33, "Reister T45: 26.6%");
            band("survivor wounds: head, face, neck", (reg[0] + reg[1]) / tot, 0.08, 0.22, "Reister T45: head 7.4% + face 7.6% (+ neck)");
            band("survivor wounds: thorax", reg[2] / tot, 0.05, 0.13, "Reister T45: 8.3%");
            band("survivor wounds: abdomen", reg[3] / tot, 0.04, 0.11, "Reister T45: 6.9%");
            let mut hr: Vec<f64> = every.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
            let n = hr.len().max(1) as f64;
            band("share of hits under 183 m (200 yd)", hr.iter().filter(|&&x| x < 183.0).count() as f64 / n, 0.65, 0.95, "ORO-T-160 p.8: ~80% of effective fire < 200 yd (C)");
            band("share of hits under 274 m (300 yd)", hr.iter().filter(|&&x| x < 274.0).count() as f64 / n, 0.80, 1.00, "ORO-T-160 p.8: ~90% < 300 yd (C)");
            let _ = q(&mut hr, 0.5);
            // Per-range table, ORO-T-160 Table 1 next to the simulation (docs/03 section 4 row 5).
            // What ORO's column counts: Table 1 ("Computed distribution of hits as function of
            // range") multiplies Ps, the share of map readings where a man can be seen continuously
            // in each 50 yd interval, by Ph, "probability of hit" read off Fig. 6, a smooth curve
            // through the Fort Belvoir range trials (trained riflemen, M1, prone, Type E silhouette,
            // 3 s exposures, known target in the open; Appendix tables A1-A2). Ph is therefore the
            // single-round hit probability of the range, on a target that is seen. Hitchman: in a
            // fire fight marksmanship "will be less effective than shown by the curves".
            // Normalisation applied here so the comparison is like with like:
            // - only aimed individual weapons (rifle and carbine) are set against Ph; MG, SMG and
            //   pistol fire is shown separately, grenade fragments are excluded (no rounds);
            // - rounds are binned by the range from the shooter to his aim point, hits by the range
            //   to the man hit; a man is counted once, and not once he is already down;
            // - the expected ratio Ph / P(sim) is the combat degradation, not 1: Rowland (RUSI
            //   Journal 1986, via Dupuy; docs/03 row 6, grade C, primary unread) finds combat 7-10x
            //   below instrumented field exercises, and exercises themselves a "similar" factor
            //   below the range. Taking that second factor as 2-10 gives a band of 15-100 for the
            //   ratio at every range; a flat ratio means the fall-off with range is right.
            {
                use rb_sim::stats::{RANGE_BINS, RANGE_BIN_M};
                let oro = [1.00, 0.93, 0.76, 0.54, 0.38, 0.28, 0.22, 0.17];
                let sum = |cls: &[usize], f: &dyn Fn(&RunSummary, usize, usize) -> u64| -> [u64; RANGE_BINS] {
                    let mut o = [0u64; RANGE_BINS];
                    for r in &every { for &c in cls { for i in 0..RANGE_BINS { o[i] += f(r, c, i); } } }
                    o
                };
                let (rif, oth) = ([0usize, 1], [2usize, 3, 4, 5]);
                let (rr, rh) = (sum(&rif, &|r, c, i| r.stats.range_rounds[c][i]), sum(&rif, &|r, c, i| r.stats.range_hits[c][i]));
                let (or, oh) = (sum(&oth, &|r, c, i| r.stats.range_rounds[c][i]), sum(&oth, &|r, c, i| r.stats.range_hits[c][i]));
                let th = (rh.iter().sum::<u64>() + oh.iter().sum::<u64>()).max(1) as f64;
                let tr = (rr.iter().sum::<u64>() + or.iter().sum::<u64>()).max(1) as f64;
                println!("  per-range (yd)  | rifle+carbine: rounds   hits  P(hit)  ORO Ph  Ph/P | MG/SMG/pistol: rounds   hits  P(hit) | all: %rounds  %hits");
                for i in 0..RANGE_BINS {
                    let (a, b) = ((i as f64 * RANGE_BIN_M / 0.9144).round(), ((i + 1) as f64 * RANGE_BIN_M / 0.9144).round());
                    let lbl = if i + 1 == RANGE_BINS { format!("{a:>4}+    ") } else { format!("{a:>4}-{b:<4}") };
                    let p = rh[i] as f64 / rr[i].max(1) as f64;
                    let po = oh[i] as f64 / or[i].max(1) as f64;
                    let (o, ratio) = oro.get(i).map_or(("    –".to_string(), "    –".to_string()), |o| (format!("{o:5.2}"), if rh[i] > 0 { format!("{:5.0}", o / p) } else { "  inf".to_string() }));
                    println!("  {lbl}       |               {:7} {:6}  {:6.4}  {}  {} |               {:7} {:6}  {:6.4} |     {:6.1}% {:6.1}%", rr[i], rh[i], p, o, ratio, or[i], oh[i], po, 100.0 * (rr[i] + or[i]) as f64 / tr, 100.0 * (rh[i] + oh[i]) as f64 / th);
                }
                // The band applies from 50 yd out: inside 50 yd Ph is 1.00 by construction (Table 1
                // caps it) and the few rounds are fired mostly in trench and hedge clearing.
                let ratios: Vec<f64> = (1..oro.len()).map(|i| oro[i] / (rh[i] as f64 / rr[i].max(1) as f64).max(1e-9)).collect();
                band("rifle Ph/P(hit), 50-400 yd, lowest", ratios.iter().copied().fold(f64::INFINITY, f64::min), 15.0, 100.0, "Rowland 1986 via Dupuy: combat 7-10x below exercises, exercises below range (C)");
                band("rifle Ph/P(hit), 50-400 yd, highest", ratios.iter().copied().fold(0.0, f64::max), 15.0, 100.0, "same");
            }
            let rounds: f64 = every.iter().map(|r| (r.sides[0].rounds + r.sides[1].rounds) as f64).sum();
            // Small-arms hits only: grenade fragments are not rounds (Stats::rounds has no grenade
            // count), so a man hit by a grenade would lower rounds per hit without a round fired.
            let sa_hits = |r: &RunSummary| (0..2).map(|s| r.stats.hits[s][..6].iter().sum::<u64>()).sum::<u64>() as f64;
            let hits: f64 = every.iter().map(|r| sa_hits(r)).sum();
            band("small-arms rounds per small-arms hit", rounds / hits.max(1.0), 75.0, 300.0, "Rowland via secondary, unverified (D)");
            for (name, rs) in &all {
                let att_win = rs.iter().filter(|r| matches!(r.outcome, Outcome::AttackerTookObjective | Outcome::DefenderBroken)).count() as f64 / rs.len() as f64;
                let sc = rb_sim::scenario::find(name).unwrap();
                let (ai, di) = if sc.attacker == rb_sim::scenario::US { (0, 1) } else { (1, 0) };
                let att_loss: f64 = rs.iter().map(|r| r.sides[ai].incapacitated as f64).sum::<f64>() / rs.len() as f64;
                let def_loss: f64 = rs.iter().map(|r| r.sides[di].incapacitated as f64).sum::<f64>() / rs.len() as f64;
                let hr: Vec<f64> = rs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
                let near = hr.iter().filter(|&&x| x < 183.0).count() as f64 / hr.len().max(1) as f64;
                let rph = rs.iter().map(|r| (r.sides[0].rounds + r.sides[1].rounds) as f64).sum::<f64>() / rs.iter().map(|r| sa_hits(r)).sum::<f64>().max(1.0);
                println!("  {:<14} attacker success {:5.1}%  attacker incap {:5.1}  defender incap {:5.1}  ratio {:5.1}   hits<183m {:4.2} ({} hits)  rounds/hit {:5.0}", name, 100.0 * att_win, att_loss, def_loss, att_loss / def_loss.max(0.1), near, hr.len(), rph);
                if name == "lanzerath" {
                    band("lanzerath: frontal assaults fail", 1.0 - att_win, 0.8, 1.0, "docs/03 V1: three frontal attacks failed");
                    band("lanzerath: attacker/defender losses", att_loss / def_loss.max(0.1), 4.0, 100.0, "docs/03 V1: Wijers 92 German vs ~15 US over the whole day");
                }
                if name == "brecourt" {
                    // Time compressed: the action took ~2–3 h; the scenario runs to the time limit
                    // (30 min default), so only the outcome and loss levels are compared.
                    band("brecourt: attacker takes the position", att_win, 0.5, 1.0, "docs/03 V2: guns 1-3 taken by Winters' group (one witness, medium)");
                    band("brecourt: US incapacitated (of 13)", att_loss, 2.0, 8.0, "docs/03 V2: 4 killed, 2 wounded of 13-18");
                    band("brecourt: German incapacitated (of 53)", def_loss, 15.0, 40.0, "docs/03 V2: ~20 killed, 12 captured (Wikipedia infobox, D)");
                    band("brecourt: defender/attacker losses", def_loss / att_loss.max(0.1), 2.0, 15.0, "docs/03 V2: ~32 German vs 6 US");
                }
            }
        }
        "cqb" => {
            // Close-combat test beds (rb-sim `exercises`): each exercise with the result next to
            // what was expected of it before it was first run.
            println!("# build {BUILD_ID}");
            let limit = if a.cfg.time_limit_s == ScenarioConfig::default().time_limit_s { 180.0 } else { a.cfg.time_limit_s };
            let runs = if a.runs == 200 { 48 } else { a.runs };
            let names: Vec<&str> = rb_sim::exercises::EXPECT.iter().map(|x| x.0).filter(|n| a.scenario == "hedgerow" || a.scenario == "all" || *n == a.scenario).collect();
            for n in names { print!("{}", rb_sim::exercises::batch(n, runs, a.seed0, limit).report(n)); }
        }
        "drill" => drill_cmd(&a),
        "lodcheck" => {
            // P9 consistency test: the same seeds with and without the fidelity policy must agree.
            let mut fine = a.clone(); fine.no_lod = true;
            let (ra, rb) = (batch(&a), batch(&fine));
            println!("== fidelity consistency, {} paired seeds (coarse-enabled minus all-fine)", ra.len());
            let mut ok = true;
            let metrics: [(&str, fn(&RunSummary) -> f64); 8] = [
                ("first shot (s)", |r| r.stats.first_shot_t.unwrap_or(f64::NAN)),
                ("arrival 1.5 km out (s)", |r| r.arrival_t.unwrap_or(f64::NAN)),
                ("duration (s)", |r| r.duration_s),
                ("US incapacitated", |r| r.sides[0].incapacitated as f64),
                ("German incapacitated", |r| r.sides[1].incapacitated as f64),
                ("US rounds fired", |r| r.sides[0].rounds as f64),
                ("German rounds fired", |r| r.sides[1].rounds as f64),
                ("attacker success", |r| (r.outcome == Outcome::AttackerTookObjective) as u8 as f64),
            ];
            // An exercise ends when every man is at rest; fine men keep adjusting their places
            // after arrival (an auto-rifleman between two slots), so its duration is not a port output.
            let exercise = scenarios(&a)[0].kind == rb_sim::scenario::Kind::Exercise;
            for (name, f) in metrics {
                if exercise && name == "duration (s)" { println!("  {name:<24} not compared (exercise)"); continue }
                let d: Vec<f64> = ra.iter().zip(&rb).map(|(x, y)| f(x) - f(y)).filter(|v| v.is_finite()).collect();
                if d.is_empty() { println!("  {name:<24} no data"); continue }
                let n = d.len() as f64; let m = d.iter().sum::<f64>() / n;
                let sd = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
                let ci = 1.96 * sd / n.sqrt();
                // Times carry a declared tolerance (framework §13a: agreement within tolerance):
                // 0.2 % of the all-fine mean, at least the 1 s step of the element model. Paired
                // marches diverge so little that a bias of a second over half an hour is
                // significant; counts have no tolerance.
                let tol = if name.ends_with("(s)") {
                    let fine: Vec<f64> = rb.iter().map(|r| f(r)).filter(|v| v.is_finite()).collect();
                    (0.002 * fine.iter().sum::<f64>() / fine.len().max(1) as f64).max(1.0)
                } else { 0.0 };
                let (pass, within) = (m.abs() <= ci.max(1e-9), m.abs() <= tol);
                ok &= pass || within;
                println!("  {name:<24} diff {m:+9.2} ± {ci:7.2}  {}", if pass { "consistent".to_string() } else if within { format!("within tolerance ({tol:.1})") } else { "DIFFERENT".to_string() });
            }
            let (ca, cb): (f64, f64) = (ra.iter().map(|r| r.cpu_s).sum(), rb.iter().map(|r| r.cpu_s).sum());
            println!("  cpu: coarse-enabled {ca:.1} s, all-fine {cb:.1} s");
            let man_s: f64 = ra.iter().map(|r| r.duration_s * r.sides.iter().map(|s| s.strength).sum::<usize>() as f64).sum();
            let mut why: BTreeMap<&str, u64> = BTreeMap::new();
            for r in &ra { for (k, v) in &r.refined { *why.entry(k).or_default() += v; } }
            println!("  element share {:.1} % of man-seconds; refinements per run: {}", 100.0 * ra.iter().map(|r| r.element_man_s).sum::<f64>() / man_s.max(1e-9),
                why.iter().map(|(k, v)| format!("{k} {:.1}", *v as f64 / ra.len() as f64)).collect::<Vec<_>>().join(", "));
            if !ok { std::process::exit(1) }
        }
        "scale" => {
            // P9 scale test: a battalion or regiment marching out of contact (no enemy). Every
            // platoon walks straight ahead in wedges; the map is long enough to keep marching.
            println!("# build {BUILD_ID}");
            let sim_s = a.minutes * 60.0;
            let (wm, dm) = rb_sim::scenario::march_extent(a.platoons, sim_s * 1.6 + 600.0);
            let terrain = rb_sim::scenario::march_terrain_sized(wm, dm, 8.0);
            let w = rb_sim::scenario::march_world(&a.cfg, &terrain, a.platoons);
            let ctrls = rb_sim::default_controllers(&w);
            let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
            sim.policy.enabled = !a.no_lod;
            if a.profile { sim.prof = Some(Box::default()); }
            let (men, units) = (sim.w.persons.len(), sim.w.units.len());
            let start = std::time::Instant::now();
            let mut lap = (start, 0.0);
            while sim.w.t < sim_s - 1e-9 {
                sim.step();
                if sim.w.tick % 3000 == 0 && !a.quiet {
                    let now = std::time::Instant::now();
                    let coarse = sim.w.units.iter().filter(|u| u.fidelity == rb_core::org::Fidelity::Element).count();
                    println!("  t {:5.0} s  elements {coarse:3}/{units}  last 5 min {:7.0}x real time", sim.w.t, (sim.w.t - lap.1) / (now - lap.0).as_secs_f64().max(1e-9));
                    lap = (now, sim.w.t);
                }
            }
            let wall = start.elapsed().as_secs_f64();
            println!("== scale: {} platoons, {men} men in {units} units, map {:.1} × {:.1} km, lod {}", a.platoons, wm / 1000.0, dm / 1000.0, !a.no_lod);
            println!("  simulated {:.0} s in {wall:.2} s wall: {:.0}x real time on one core ({:.2} µs per man-second)", sim.w.t, sim.w.t / wall, 1e6 * wall / (sim.w.t * men as f64));
            println!("  element share {:.1} % of man-seconds; coarsenings {}; refinements: {}", 100.0 * sim.lod.element_man_s / (sim.w.t * men as f64), sim.lod.coarsened,
                sim.lod.refined.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", "));
            if let Some(p) = &sim.prof { print!("{}", p.report(sim.w.t, men)); }
        }
        "replay" => {
            let out = a.out.clone().unwrap_or_else(|| "out/replay.json".into());
            let json = replay(&a);
            if let Some(dir) = std::path::Path::new(&out).parent() { std::fs::create_dir_all(dir).ok(); }
            std::fs::File::create(&out).unwrap().write_all(json.as_bytes()).unwrap();
            eprintln!("wrote {out}");
        }
        _ => usage(),
    }
}

/// `rb drill`: the training-field measures for each drill (or, with --combat, for the combat
/// scenarios split at the first shot), by training level of the exercising side.
fn drill_cmd(a: &Opts) {
    use rb_sim::drills::{run_measured, summary_rows, DrillMetrics, Phase};
    println!("# build {BUILD_ID}");
    let runs = if a.runs == 200 { 12 } else { a.runs };
    let names: Vec<String> = if a.combat { ["bocage", "hedgerow", "meeting"].iter().map(|s| s.to_string()).collect() }
        else if rb_sim::drills::is_drill(&a.scenario) { vec![a.scenario.clone()] }
        else { rb_sim::drills::registry().iter().map(|s| s.name.to_string()).collect() };
    let levels = [("green", Quality::GREEN), ("trained", Quality::TRAINED), ("veteran", Quality::VETERAN)];
    for name in names {
        let sc = rb_sim::scenario::find(&name).unwrap();
        println!("== {} — {}", sc.name, sc.summary);
        let side = sc.attacker;
        let terrain = std::sync::Arc::new((sc.terrain)());
        let mut cols: Vec<(String, Vec<DrillMetrics>)> = vec![];
        for (ln, q) in levels {
            let mut cfg = a.cfg.clone();
            if side == rb_sim::scenario::US { cfg.us_quality = q } else { cfg.ger_quality = q }
            if cfg.time_limit_s == ScenarioConfig::default().time_limit_s && !a.combat { cfg.time_limit_s = 1200.0; }
            let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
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

/// `rb trace`: for each person, what he sent, received, adopted, why he acted (reason changes)
/// and what was refused, in time order; for each order he sent, what he knows of its delivery
/// (an acknowledgement heard) next to the observer's record (receipt and adoption); his beliefs
/// at the end.
fn print_trace(sim: &rb_sim::Sim) {
    use rb_core::c2::Reception;
    let w = &sim.w;
    let name = |p: rb_core::PersonId| { let x = w.person(p); format!("{} {}", w.unit(x.unit).name, x.name) };
    let mut sent: BTreeMap<u64, (f64, rb_core::PersonId, String, Option<u64>, Option<u64>, rb_core::c2::Addressee)> = BTreeMap::new();
    for e in &w.log.events {
        if let Event::MsgSent { t, id, sender, channel, summary, order, re, to, dur_s, .. } = e {
            sent.insert(id.0, (*t, *sender, format!("{} ({:.1} s): {}", channel_name(*channel), dur_s, summary), *order, re.map(|m| m.0), *to));
        }
    }
    let q = |r: &Reception| match r { Reception::Clear => "clear", Reception::Partial => "partial", Reception::Garbled => "garbled" };
    for p in &w.persons {
        let me = p.id;
        println!("\n#{} {}", me.0, name(me));
        let mut lines: Vec<(f64, String)> = Vec::new();
        for e in &w.log.events {
            let l = match e {
                Event::MsgSent { t, id, sender, .. } if *sender == me => Some((*t, format!("SENT     msg {} {}", id.0, sent[&id.0].2))),
                Event::MsgReceived { t, id, receiver, quality, addressed } if *receiver == me => {
                    let what = sent.get(&id.0).map_or(String::new(), |m| format!(" from #{}: {}", m.1 .0, m.2));
                    Some((*t, format!("RECEIVED msg {} {} ({}){}", id.0, q(quality), if *addressed { "addressed" } else { "overheard" }, what)))
                }
                Event::MsgLost { t, id, receiver: Some(r), why } if *r == me => Some((*t, format!("MISSED   msg {} ({why})", id.0))),
                Event::MsgInterrupted { t, id, sender, said } if *sender == me => Some((*t, format!("BROKE OFF msg {} after {:.0}%", id.0, said * 100.0))),
                Event::OrderAdopted { t, who, order, msg, task } if *who == me => Some((*t, format!("ADOPTED  order {} from msg {}: {}", order, msg.0, task))),
                Event::Reason { t, who, why } if *who == me => Some((*t, format!("REASON   {why}"))),
                Event::ActRefused { t, who, act, why } if *who == me => Some((*t, format!("REFUSED  {act}: {why}"))),
                Event::NerveChange { t, who, to, .. } if *who == me => Some((*t, format!("NERVE    {to:?}"))),
                _ => None,
            };
            if let Some(l) = l { lines.push(l); }
        }
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t, l) in &lines { println!("  {:>4}:{:04.1}  {l}", (t / 60.0) as u32, t % 60.0); }
        // His orders sent: what he knows (an acknowledgement or request to repeat heard) against the truth.
        for (id, (t, _, _, order, _, to)) in sent.iter().filter(|(_, m)| m.1 == me && m.3.is_some()) {
            let heard: Vec<String> = w.log.events.iter().filter_map(|e| match e {
                Event::MsgReceived { t: tr, id: rid, receiver, quality, .. } if *receiver == me => sent.get(&rid.0).filter(|m| m.4 == Some(*id)).map(|m| format!("{} at {:.1} s ({})", if m.2.contains("Ack") { "acknowledged" } else { "asked again" }, tr, q(quality))),
                _ => None,
            }).collect();
            let truth: Vec<String> = w.log.events.iter().filter_map(|e| match e {
                Event::MsgReceived { t: tr, id: rid, receiver, quality, addressed: true } if rid.0 == *id => Some(format!("#{} received {} at {:.1} s", receiver.0, q(quality), tr)),
                Event::MsgLost { t: tr, id: rid, receiver, why } if rid.0 == *id => Some(format!("lost for {} at {:.1} s ({why})", receiver.map_or("all".into(), |r| format!("#{}", r.0)), tr)),
                Event::OrderAdopted { t: tr, who, msg, .. } if msg.0 == *id => Some(format!("#{} adopted it at {:.1} s", who.0, tr)),
                _ => None,
            }).collect();
            println!("  order {} (msg {id}, {:.1} s, to {}): HE KNOWS: {} | TRUTH: {}", order.unwrap(), t, addressee_name(*to),
                if heard.is_empty() { "no acknowledgement heard".into() } else { heard.join("; ") }, if truth.is_empty() { "not received".into() } else { truth.join("; ") });
        }
        println!("  end: at ({:.0}, {:.0}), {:?}, nerve {:?}, orders held: [{}]", p.pos.x, p.pos.y, p.posture, p.nerve.state, p.belief.orders.iter().map(|o| format!("{} {}", o.id, o.task.describe())).collect::<Vec<_>>().join("; "));
    }
}

fn channel_name(c: rb_core::c2::Channel) -> String {
    use rb_core::c2::Channel;
    match c { Channel::Voice { shout: false } => "voice".into(), Channel::Voice { shout: true } => "shout".into(), Channel::Whistle => "whistle".into(), Channel::HandSignal => "hand".into(), Channel::Runner { messenger } => format!("runner:{}", messenger.0) }
}

fn addressee_name(a: rb_core::c2::Addressee) -> String {
    use rb_core::c2::Addressee;
    match a { Addressee::Person(p) => format!("P{}", p.0), Addressee::Unit(u) => format!("U{}", u.0), Addressee::All => "All".into() }
}

/// Schema v3 order trace (render/SCHEMA.md): the messages sent, the reason texts, and
/// per-person trace rows (receipts, losses, interruptions, adoptions, reason changes,
/// refusals). Initial orders (held before the run) appear as adoptions at t = 0 with message -1.
/// To keep the file bounded the export leaves out: overheard receptions of anything but orders,
/// losses on receivers already incapacitated, reasons that held for less than 1 s, and a
/// refusal repeating the person's previous one within 5 s. `rb trace` prints everything.
fn trace_json(w: &rb_core::World, orders0: &[(usize, u64, String)]) -> (String, String, String) {
    use std::fmt::Write as _;
    use rb_core::c2::Reception;
    let esc = |x: &str| x.replace('\\', "\\\\").replace('"', "'");
    let ev = &w.log.events;
    let np = w.persons.len();
    // Reasons that held at least 1 s (the next change for that person came 1 s or more later).
    let mut keep_reason = vec![true; ev.len()];
    let mut last: Vec<Option<(usize, f64)>> = vec![None; np];
    for (k, e) in ev.iter().enumerate() {
        if let Event::Reason { t, who, .. } = e {
            if let Some((j, tj)) = last[who.0 as usize] { if t - tj < 1.0 { keep_reason[j] = false; } }
            last[who.0 as usize] = Some((k, *t));
        }
    }
    let mut reasons: Vec<String> = Vec::new();
    let mut reason_ix: BTreeMap<String, usize> = BTreeMap::new();
    let mut is_order: BTreeMap<u64, bool> = BTreeMap::new();
    let mut last_refused: Vec<Option<(f64, String)>> = vec![None; np];
    let mut msgs = String::new();
    let mut tr = String::new();
    for (i, id, task) in orders0 { write!(tr, "[0.00,\"adopt\",{i},-1,{id},\"{}\"],", esc(task)).unwrap(); }
    for (k, e) in ev.iter().enumerate() {
        match e {
            Event::MsgSent { t, id, sender, channel, summary, to, order, re, dur_s } => {
                is_order.insert(id.0, order.is_some());
                write!(msgs, "{{\"id\":{},\"t\":{:.2},\"from\":{},\"ch\":\"{}\",\"to\":\"{}\",\"order\":{},\"re\":{},\"dur\":{:.2},\"text\":\"{}\"}},",
                    id.0, t, sender.0, channel_name(*channel), addressee_name(*to), order.map_or("null".into(), |o| o.to_string()), re.map_or("null".into(), |m| m.0.to_string()), dur_s, esc(summary)).unwrap();
            }
            Event::MsgReceived { t, id, receiver, quality, addressed } => {
                if !addressed && !is_order.get(&id.0).copied().unwrap_or(false) { continue }
                let q = match quality { Reception::Clear => 0, Reception::Partial => 1, Reception::Garbled => 2 };
                write!(tr, "[{:.2},\"recv\",{},{},{},\"{}\"],", t, receiver.0, id.0, q, if *addressed { "a" } else { "o" }).unwrap();
            }
            Event::MsgLost { why: "receiver incapacitated", .. } => {}
            Event::MsgLost { t, id, receiver, why } => { write!(tr, "[{:.2},\"lost\",{},{},0,\"{}\"],", t, receiver.map_or(-1, |r| r.0 as i64), id.0, esc(why)).unwrap(); }
            Event::MsgInterrupted { t, id, sender, said } => { write!(tr, "[{:.2},\"interrupt\",{},{},{:.2},\"\"],", t, sender.0, id.0, said).unwrap(); }
            Event::OrderAdopted { t, who, order, msg, task } => { write!(tr, "[{:.2},\"adopt\",{},{},{},\"{}\"],", t, who.0, msg.0, order, esc(task)).unwrap(); }
            Event::Reason { t, who, why } if keep_reason[k] => {
                let ix = *reason_ix.entry(why.clone()).or_insert_with(|| { reasons.push(why.clone()); reasons.len() - 1 });
                write!(tr, "[{:.2},\"reason\",{},-1,{},\"\"],", t, who.0, ix).unwrap();
            }
            Event::ActRefused { t, who, act, why } => {
                let text = format!("{act}: {why}");
                let lr = &mut last_refused[who.0 as usize];
                if lr.as_ref().is_some_and(|(tl, x)| *x == text && t - tl < 5.0) { continue }
                write!(tr, "[{:.2},\"refused\",{},-1,0,\"{}\"],", t, who.0, esc(&text)).unwrap();
                *lr = Some((*t, text));
            }
            _ => {}
        }
    }
    msgs.pop(); tr.pop();
    let reasons = reasons.iter().map(|r| format!("\"{}\"", esc(r))).collect::<Vec<_>>().join(",");
    (msgs, reasons, tr)
}

/// Re-simulate a run and record frames for the viewers.
///
/// Schema v1 (`frames`, `events`, `terrain.height/veg/walls`) is kept for viewer/index.html.
/// Schema v2 adds `schema_version`, `meta`, `terrain2`, extra trailing fields on walls and
/// persons, `frames2` (quantised change-only person tracks at `--hz`, exact-time effects) and
/// `events2`. render/SCHEMA.md documents both. The export only reads the World.
fn replay(o: &Opts) -> String {
    use std::fmt::Write as _;
    use rb_core::person::{Busy, NerveState, Pace, Posture};
    let sc = &scenarios(o)[0];
    let terrain = (sc.terrain)();
    let mut w = (sc.build)(&o.cfg, &terrain);
    w.log.verbose = true;
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    // a drill is watched man by man: no Element tier (nothing would refine it, there is no enemy)
    sim.policy.enabled = !o.no_lod && !rb_sim::drills::is_drill(sc.name);
    let esc = |x: &str| x.replace('\\', "\\\\").replace('"', "'");
    let mut s = String::new();
    write!(s, "{{\"schema_version\":3,").unwrap();
    // v3: orders each person holds at the start (briefed before the run).
    let orders0: Vec<(usize, u64, String)> = sim.w.persons.iter().enumerate().flat_map(|(i, p)| p.belief.orders.iter().map(move |o| (i, o.id, o.task.describe()))).collect();
    let t = &sim.w.terrain;
    write!(s, "\"terrain\":{{\"w\":{},\"h\":{},\"cell\":{},\"nx\":{},\"ny\":{},", t.width_m(), t.depth_m(), t.cell_m, t.nx, t.ny).unwrap();
    // Downsample rasters ×2 for size.
    let (sx, sy) = ((t.nx + 1) / 2, (t.ny + 1) / 2);
    write!(s, "\"sx\":{sx},\"sy\":{sy},\"height\":[").unwrap();
    for j in 0..sy { for i in 0..sx { let k = (j * 2).min(t.ny - 1) * t.nx + (i * 2).min(t.nx - 1); write!(s, "{:.1},", t.height_m[k]).unwrap(); } }
    s.pop(); s.push_str("],\"veg\":[");
    for j in 0..sy { for i in 0..sx { let k = (j * 2).min(t.ny - 1) * t.nx + (i * 2).min(t.nx - 1); write!(s, "{:.2},", t.veg_extinction[k] * (t.veg_height_m[k] > 0.0) as i32 as f32).unwrap(); } }
    // v2: walls carry height and thickness after the v1 fields.
    s.pop(); s.push_str("],\"walls\":[");
    for wl in &t.walls { write!(s, "[{:.1},{:.1},{:.1},{:.1},\"{:?}\",{:.2},{:.2}],", wl.a.x, wl.a.y, wl.b.x, wl.b.y, wl.material, wl.height_m, wl.thickness_m).unwrap(); }
    if !t.walls.is_empty() { s.pop(); }
    s.push_str("]},");
    // v2: full-resolution rasters. Heights in cm, delta-coded in row-major order; vegetation
    // height (dm) and extinction (1/1000 m) run-length coded as [value, run, ...].
    {
        write!(s, "\"terrain2\":{{\"cell\":{},\"nx\":{},\"ny\":{},\"h_cm\":[", t.cell_m, t.nx, t.ny).unwrap();
        let mut prev = 0i64;
        for &h in &t.height_m { let v = (h as f64 * 100.0).round() as i64; write!(s, "{},", v - prev).unwrap(); prev = v; }
        s.pop();
        let rle = |s: &mut String, vals: Vec<i64>| {
            let mut k = 0;
            while k < vals.len() { let v = vals[k]; let mut n = 1; while k + n < vals.len() && vals[k + n] == v { n += 1; } write!(s, "{v},{n},").unwrap(); k += n; }
            s.pop();
        };
        s.push_str("],\"veg_h_dm\":[");
        rle(&mut s, t.veg_height_m.iter().map(|&v| (v as f64 * 10.0).round() as i64).collect());
        s.push_str("],\"veg_k_milli\":[");
        rle(&mut s, t.veg_extinction.iter().zip(&t.veg_height_m).map(|(&k, &h)| if h > 0.0 { (k as f64 * 1000.0).round() as i64 } else { 0 }).collect());
        s.push_str("]},");
    }
    // v2 (additive): dug positions (core `Excavation`), see render/SCHEMA.md.
    {
        s.push_str("\"excavations\":[");
        for e in &t.excavations {
            let tr: Vec<String> = e.trace().iter().map(|p| format!("[{:.2},{:.2}]", p.x, p.y)).collect();
            write!(s, "{{\"kind\":\"{:?}\",\"trace\":[{}],\"width_m\":{:.2},\"depth_m\":{:.2},\"stand_depth_m\":{:.2},\"parapet_height_m\":{:.2},\"parapet_width_m\":{:.2},\"fire_step\":{},\"overhead_cover_m\":{:.2}}},",
                e.kind, tr.join(","), e.width_m, e.depth_m, e.stand_depth_m(), e.parapet_height_m, rb_core::terrain::PARAPET_WIDTH_M, e.has_fire_step, e.overhead_cover_m).unwrap();
        }
        if !t.excavations.is_empty() { s.pop(); }
        s.push_str("],");
    }
    {
        let w = &sim.w;
        let sides: Vec<String> = w.sides.iter().map(|x| format!("\"{}\"", esc(&x.name))).collect();
        write!(s, "\"meta\":{{\"scenario\":\"{}\",\"seed\":{},\"dt\":{},\"hz\":{},\"attacker\":{},\"objective\":[{:.1},{:.1}],\"wind\":[{:.2},{:.2}],\"sides\":[{}],\"lod\":{},\"build\":\"{}\",\"options\":{}}},",
            sc.name, o.cfg.seed, w.dt, o.hz, sc.attacker.0, sc.objective.x, sc.objective.y, w.wind.x, w.wind.y, sides.join(","), !o.no_lod, BUILD_ID, options_json(o, Some(o.cfg.seed))).unwrap();
    }
    s.push_str("\"units\":[");
    for u in &sim.w.units {
        let parent = u.parent.map(|p| p.0 as i64).unwrap_or(-1);
        write!(s, "{{\"name\":\"{}\",\"side\":{},\"echelon\":\"{:?}\",\"parent\":{},\"members\":[{}]}},", esc(&u.name), u.side.0, u.echelon, parent,
            u.members.iter().map(|m| m.0.to_string()).collect::<Vec<_>>().join(",")).unwrap();
    }
    s.pop(); s.push_str("],\"persons\":[");
    for p in &sim.w.persons {
        let (wn, wc) = match &p.kit.weapon { Some(ws) => { let ty = sim.w.catalogue.weapon(ws.ty); (ty.name, format!("{:?}", ty.class)) } None => ("", "None".into()) };
        write!(s, "{{\"name\":\"{}\",\"side\":{},\"unit\":{},\"billet\":\"{:?}\",\"weapon\":\"{}\",\"wclass\":\"{}\",\"leader\":{}}},",
            esc(&p.name), p.side.0, p.unit.0, p.billet, wn, wc, p.billet.is_leader()).unwrap();
    }
    s.pop(); s.push_str("],\"frames\":[");
    let mut shots: Vec<String> = vec![];
    let mut booms: Vec<String> = vec![];
    // v2 accumulators (flushed every v2 sample).
    let (mut s2, mut h2, mut n2, mut g2, mut b2, mut w2): (Vec<String>, Vec<String>, Vec<String>, Vec<String>, Vec<String>, Vec<String>) = Default::default();
    let mut frames2 = String::new();
    let np = sim.w.persons.len();
    let mut last_rec: Vec<Option<[i64; 5]>> = vec![None; np];
    let mut smoke_last: BTreeMap<i64, (f64, String)> = BTreeMap::new();
    let mut last_leader: Vec<i64> = vec![-2; sim.w.units.len()];
    let ticks_per_s = (1.0 / sim.w.dt).round().max(1.0) as u64;
    let v2_every = (ticks_per_s / o.hz as u64).max(1);
    let mut last_ev = 0;
    let mut first = true;
    let outcome = loop {
        sim.step();
        o.umpire.step(&mut sim);
        // Collect shot lines and hits every tick from the event log.
        let evs = &sim.w.log.events;
        for e in &evs[last_ev..] {
            match e {
                Event::Shot { t, shooter, from, aim, rounds } => {
                    shots.push(format!("[{:.1},{},{:.1},{:.1},{:.1},{:.1},{}]", t, shooter.0, from.x, from.y, aim.x, aim.y, rounds));
                    s2.push(format!("{:.2},{},{:.1},{:.1},{:.1},{:.1},{}", t, shooter.0, from.x, from.y, aim.x, aim.y, rounds));
                }
                Event::Detonation { t, at } => { booms.push(format!("[{:.1},{:.1}]", at.x, at.y)); b2.push(format!("{:.2},{:.1},{:.1}", t, at.x, at.y)); }
                Event::Hit { t, shooter, victim, region, range_m, .. } => h2.push(format!("{:.2},{},{},{},{:.0}", t, shooter.0, victim.0, *region as u8, range_m)),
                Event::NearMiss { t, victim, miss_m, .. } => n2.push(format!("{:.2},{},{:.1}", t, victim.0, miss_m)),
                Event::Grenade { t, thrower, at } => g2.push(format!("{:.2},{},{:.1},{:.1},0", t, thrower.0, at.x, at.y)),
                Event::Smoke { t, thrower, at } => g2.push(format!("{:.2},{},{:.1},{:.1},1", t, thrower.0, at.x, at.y)),
                Event::Wounded { t, who, region, ais } => w2.push(format!("{:.2},{},{},{}", t, who.0, *region as u8, ais)),
                _ => {}
            }
        }
        last_ev = evs.len();
        if sim.w.tick % v2_every == 0 {
            let w = &sim.w;
            write!(frames2, "{{\"t\":{:.2},\"p\":[", w.t).unwrap();
            let mut any = false;
            for (i, p) in w.persons.iter().enumerate() {
                let st = if p.body.dead { 3 } else if p.is_casualty() { 2 } else if p.body.is_wounded() { 1 } else { 0 };
                let nv = match p.nerve.state { NerveState::Steady => 0, NerveState::Pinned => 1, NerveState::Shaken => 2, NerveState::Broken => 3 };
                let po = match p.posture { Posture::Standing => 0, Posture::Kneeling => 1, Posture::Prone => 2 };
                let mv = if !p.moving() { 0 } else { match p.pace { Pace::Crawl => 1, Pace::Walk => 2, Pace::Quick => 3, Pace::Rush => 4 } };
                let lod = (w.unit(p.unit).fidelity == rb_core::org::Fidelity::Element) as i64;
                let busy = match p.busy { Busy::Free => 0, Busy::Reloading { .. } => 1, Busy::ClearingStoppage { .. } => 2, Busy::Speaking { .. } => 3, Busy::Throwing { .. } => 4, Busy::Treating { .. } => 5, Busy::ChangingPosture { .. } => 6 };
                let sup = (p.nerve.suppression * 4.0).round().clamp(0.0, 15.0) as i64;
                let packed = po | st << 2 | nv << 4 | mv << 6 | lod << 9 | busy << 10 | sup << 13 | (p.out_of_action as i64) << 17 | (p.kit.grenades.min(15) as i64) << 18;
                let fq = ((p.facing / std::f64::consts::TAU * 64.0).round() as i64).rem_euclid(64);
                let ammo = p.kit.weapon.as_ref().map(|ws| (ws.loaded + ws.spare) as i64).unwrap_or(0);
                let rec = [(p.pos.x * 10.0).round() as i64, (p.pos.y * 10.0).round() as i64, fq, packed, ammo];
                if last_rec[i] != Some(rec) {
                    // x, y are deltas from this person's previous record (absolute on the first).
                    let (px, py) = last_rec[i].map(|r| (r[0], r[1])).unwrap_or((0, 0));
                    write!(frames2, "{},{},{},{},{},{},", i, rec[0] - px, rec[1] - py, rec[2], rec[3], rec[4]).unwrap();
                    last_rec[i] = Some(rec); any = true;
                }
            }
            if any { frames2.pop(); }
            frames2.push(']');
            let mut lead = vec![];
            for (ui, u) in w.units.iter().enumerate() {
                let l = u.members.iter().find(|m| w.person(**m).can_act() && !w.person(**m).is_casualty()).map(|m| m.0 as i64).unwrap_or(-1);
                if l != last_leader[ui] { lead.push(format!("{ui},{l}")); last_leader[ui] = l; }
            }
            // Smoke clouds: a keyed sample when the quantised state changed and at least
            // SMOKE_KEY_S since that cloud's previous key; "kx" lists clouds that are gone.
            const SMOKE_KEY_S: f64 = 2.0;
            let mut smoke: Vec<String> = vec![];
            let mut alive = std::collections::BTreeSet::new();
            for c in &w.smoke {
                let id = (c.born * 10.0).round() as i64 * 1000 + c.source.map(|x| x.0 as i64).unwrap_or(999);
                alive.insert(id);
                let rec = format!("{},{:.1},{:.1},{:.1},{:.1},{:.1},{}", id, c.pos.x, c.pos.y, c.sigma_m, c.height_m, c.centre_depth, c.kind as u8);
                let due = match smoke_last.get(&id) { None => true, Some((tl, r)) => w.t - tl >= SMOKE_KEY_S - 1e-6 && *r != rec };
                if due { smoke_last.insert(id, (w.t, rec.clone())); smoke.push(rec); }
            }
            let gone: Vec<i64> = smoke_last.keys().filter(|k| !alive.contains(k)).copied().collect();
            for k in &gone { smoke_last.remove(k); }
            for (key, v) in [("s", &mut s2), ("h", &mut h2), ("n", &mut n2), ("g", &mut g2), ("b", &mut b2), ("w", &mut w2)] {
                if !v.is_empty() { write!(frames2, ",\"{key}\":[{}]", v.join(",")).unwrap(); v.clear(); }
            }
            if !lead.is_empty() { write!(frames2, ",\"L\":[{}]", lead.join(",")).unwrap(); }
            if !smoke.is_empty() { write!(frames2, ",\"k\":[{}]", smoke.join(",")).unwrap(); }
            if !gone.is_empty() { write!(frames2, ",\"kx\":[{}]", gone.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")).unwrap(); }
            frames2.push_str("},");
        }
        if sim.w.tick % ticks_per_s == 0 {
            if !o.no_legacy {
                write!(s, "{{\"t\":{:.1},\"p\":[", sim.w.t).unwrap();
                for p in &sim.w.persons {
                    let st = if p.body.dead { 3 } else if p.is_casualty() { 2 } else if p.body.is_wounded() { 1 } else { 0 };
                    let nv = match p.nerve.state { NerveState::Steady => 0, NerveState::Pinned => 1, NerveState::Shaken => 2, NerveState::Broken => 3 };
                    let po = match p.posture { Posture::Standing => 0, Posture::Kneeling => 1, Posture::Prone => 2 };
                    let lod = (sim.w.unit(p.unit).fidelity == rb_core::org::Fidelity::Element) as u8;
                    write!(s, "[{:.1},{:.1},{},{},{},{:.2},{}],", p.pos.x, p.pos.y, st, nv, po, p.nerve.suppression, lod).unwrap();
                }
                s.pop();
                let smoke: Vec<String> = sim.w.smoke.iter().map(|c| format!("[{:.1},{:.1},{:.1},{:.2}]", c.pos.x, c.pos.y, c.sigma_m, c.centre_depth)).collect();
                write!(s, "],\"shots\":[{}],\"booms\":[{}],\"smoke\":[{}]}},", shots.join(","), booms.join(","), smoke.join(",")).unwrap();
                first = false;
            }
            shots.clear(); booms.clear();
            if let Some(oc) = rb_sim::outcome(&sim, sc, o.cfg.time_limit_s) { break oc }
        }
    };
    if !first { s.pop(); }
    frames2.pop();
    write!(s, "],\"frames2\":[{frames2}],\"events\":[").unwrap();
    let w = &sim.w;
    let name = |p: rb_core::PersonId| { let x = w.person(p); format!("{} {}", w.unit(x.unit).name, x.name).replace('"', "'") };
    let mut ev2 = String::new();
    for e in &w.log.events {
        let l = match e {
            Event::Hit { t, shooter, victim, region, range_m, .. } => Some((*t, format!("{} hits {} ({:?}) at {:.0} m", name(*shooter), name(*victim), region, range_m), "hit", Some(*shooter), Some(*victim))),
            Event::Died { t, who } => Some((*t, format!("{} died", name(*who)), "died", Some(*who), None)),
            Event::Incapacitated { t, who } => Some((*t, format!("{} is down", name(*who)), "down", Some(*who), None)),
            Event::NerveChange { t, who, to, .. } => Some((*t, format!("{} is {:?}", name(*who), to), "nerve", Some(*who), None)),
            Event::MsgSent { t, sender, channel, summary, .. } => Some((*t, format!("{} ({:?}): {}", name(*sender), channel, summary).replace('"', "'"), "say", Some(*sender), None)),
            Event::Succession { t, unit, new_leader } => Some((*t, format!("{} now led by {}", w.unit(*unit).name, name(*new_leader)), "command", Some(*new_leader), None)),
            Event::Surrendered { t, who } => Some((*t, format!("{} gives himself up", name(*who)), "surrender", Some(*who), None)),
            Event::FidelityChange { t, unit, to } => Some((*t, format!("{} simulated as {:?}", w.unit(*unit).name, to), "lod", None, None)),
            Event::Grenade { t, thrower, .. } => Some((*t, format!("{} throws a grenade", name(*thrower)), "grenade", Some(*thrower), None)),
            Event::Smoke { t, thrower, .. } => Some((*t, format!("{} throws smoke", name(*thrower)), "smoke", Some(*thrower), None)),
            _ => None,
        };
        if let Some((t, l, kind, a, b)) = l {
            // v1 event list: only the kinds it always had.
            if kind != "down" { write!(s, "[{:.1},\"{}\"],", t, esc(&l)).unwrap(); }
            let id = |x: Option<rb_core::PersonId>| x.map(|p| p.0 as i64).unwrap_or(-1);
            write!(ev2, "[{:.2},\"{}\",{},{},\"{}\"],", t, kind, id(a), id(b), esc(&l)).unwrap();
        }
    }
    if s.ends_with(',') { s.pop(); }
    ev2.pop();
    let (msgs, reasons, trace) = trace_json(w, &orders0);
    write!(s, "],\"msgs\":[{msgs}],\"reasons\":[{reasons}],\"trace\":[{trace}]").unwrap();
    write!(s, ",\"events2\":[{ev2}],\"outcome\":\"{:?}\",\"scenario\":\"{}\",\"summary\":\"{}\",\"duration\":{:.1}}}", outcome, sc.name, esc(sc.summary), sim.w.t).unwrap();
    s
}
