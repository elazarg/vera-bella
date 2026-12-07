//! rb: command-line harness. Single runs, Monte Carlo batches, A/B comparisons with
//! common random numbers, and replay export for the observer viewer.
use rb_core::events::Event;
use rb_sim::scenario::{Quality, Scenario, ScenarioConfig};
use rb_sim::stats::{Outcome, RunSummary, CLASS_NAMES};
use std::collections::BTreeMap;
use std::io::Write;

fn usage() -> ! {
    eprintln!("usage:
  rb run    [--seed N] [variant flags] [--log]      one engagement, summary and timeline
  rb batch  [--runs N] [--seed0 N] [variant flags]  Monte Carlo, aggregate statistics
  rb ab     [--runs N] --b <variant flags>          A vs B on common random numbers
  rb replay [--seed N] [variant flags] --out FILE   export a replay (JSON) for the viewer
  rb validate [--runs N]                            engagement-level bands over all scenarios (docs/03)
  rb lodcheck [--runs N]                            fidelity-switch consistency test (P9)
  rb probe  [--seed N] --out ID@T                   a person's beliefs next to the truth at time T
variant flags: --scenario NAME|all --us-green --us-veteran --ger-green --ger-veteran --no-bar --no-mg --no-whistles --no-lod --limit SECONDS");
    std::process::exit(2)
}

#[derive(Clone)]
struct Opts { cfg: ScenarioConfig, runs: usize, seed0: u64, log: bool, out: Option<String>, no_lod: bool, scenario: String }

fn parse(args: &[String]) -> (Opts, Option<Opts>) {
    let mut a = Opts { cfg: ScenarioConfig::default(), runs: 200, seed0: 1, log: false, out: None, no_lod: false, scenario: "hedgerow".into() };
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
            "--us-green" => cur.cfg.us_quality = Quality::GREEN,
            "--us-veteran" => cur.cfg.us_quality = Quality::VETERAN,
            "--ger-green" => cur.cfg.ger_quality = Quality::GREEN,
            "--ger-veteran" => cur.cfg.ger_quality = Quality::VETERAN,
            "--no-bar" => cur.cfg.us_no_bar = true,
            "--no-mg" => cur.cfg.ger_no_mg = true,
            "--no-whistles" => cur.cfg.no_whistles = true,
            "--no-lod" => cur.no_lod = true,
            "--b" => { let mut nb = a.clone(); nb.cfg = ScenarioConfig { seed: a.cfg.seed, time_limit_s: a.cfg.time_limit_s, ..ScenarioConfig::default() }; b = Some(nb); }
            _ => usage(),
        }
        i += 1;
    }
    (a, b)
}

fn scenarios(o: &Opts) -> Vec<Scenario> {
    if o.scenario == "all" { return rb_sim::scenario::registry() }
    vec![rb_sim::scenario::find(&o.scenario).unwrap_or_else(|| { eprintln!("unknown scenario {}; known: {}", o.scenario, rb_sim::scenario::registry().iter().map(|s| s.name).collect::<Vec<_>>().join(", ")); std::process::exit(2) })]
}

fn run_one(o: &Opts, seed: u64, verbose: bool) -> (rb_sim::Sim, RunSummary) {
    let sc = &scenarios(o)[0];
    let terrain = (sc.terrain)();
    let mut cfg = o.cfg.clone(); cfg.seed = seed;
    rb_sim::run(sc, &cfg, &terrain, verbose, !o.no_lod)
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

fn q(v: &mut [f64], p: f64) -> f64 { if v.is_empty() { return f64::NAN } v.sort_by(|a, b| a.partial_cmp(b).unwrap()); v[((v.len() - 1) as f64 * p).round() as usize] }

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
            let (sim, r) = run_one(&a, a.cfg.seed, true);
            if a.log { timeline(&sim); }
            report(&format!("seed {}", r.seed), &[r.clone()]);
            println!("  outcome: {:?} after {:.0} s", r.outcome, r.duration_s);
        }
        "batch" => { for sc in scenarios(&a) { let rs = batch_sc(&a, &sc); report(&format!("{} — {}", sc.name, sc.summary), &rs); } }
        "ab" => {
            let b = b.unwrap_or_else(|| usage());
            let mut b = b; b.runs = a.runs; b.seed0 = a.seed0;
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
            for c in &p.belief.contacts {
                let truth = w.person(rb_core::PersonId(c.key.0));
                println!("  contact {:>3} believed ({:.0},{:.0}) ±{:.0} side {:?} visible {} heard_only {} down {} | truth: {} side {} at ({:.0},{:.0}) err {:.0} m",
                    c.key.0, c.pos.x, c.pos.y, c.err_m, c.side, c.visible, c.heard_only, c.down, truth.name, truth.side.0, truth.pos.x, truth.pos.y, truth.pos.dist(c.pos));
            }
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
            // Region::ALL = Head, Neck, Thorax, Abdomen, Pelvis, ArmL, ArmR, LegL, LegR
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
            let rounds: f64 = every.iter().map(|r| (r.sides[0].rounds + r.sides[1].rounds) as f64).sum();
            let hits: f64 = every.iter().map(|r| (r.sides[0].hits + r.sides[1].hits) as f64).sum();
            band("rounds per hit, all scenarios", rounds / hits.max(1.0), 75.0, 300.0, "Rowland via secondary, unverified (D)");
            for (name, rs) in &all {
                let att_win = rs.iter().filter(|r| matches!(r.outcome, Outcome::AttackerTookObjective | Outcome::DefenderBroken)).count() as f64 / rs.len() as f64;
                let sc = rb_sim::scenario::find(name).unwrap();
                let (ai, di) = if sc.attacker == rb_sim::scenario::US { (0, 1) } else { (1, 0) };
                let att_loss: f64 = rs.iter().map(|r| r.sides[ai].incapacitated as f64).sum::<f64>() / rs.len() as f64;
                let def_loss: f64 = rs.iter().map(|r| r.sides[di].incapacitated as f64).sum::<f64>() / rs.len() as f64;
                println!("  {:<14} attacker success {:5.1}%  attacker incap {:5.1}  defender incap {:5.1}  ratio {:5.1}", name, 100.0 * att_win, att_loss, def_loss, att_loss / def_loss.max(0.1));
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
        "lodcheck" => {
            // P9 consistency test: the same seeds with and without the fidelity policy must agree.
            let mut fine = a.clone(); fine.no_lod = true;
            let (ra, rb) = (batch(&a), batch(&fine));
            println!("== fidelity consistency, {} paired seeds (coarse-enabled minus all-fine)", ra.len());
            let mut ok = true;
            let metrics: [(&str, fn(&RunSummary) -> f64); 6] = [
                ("first shot (s)", |r| r.stats.first_shot_t.unwrap_or(f64::NAN)),
                ("US incapacitated", |r| r.sides[0].incapacitated as f64),
                ("German incapacitated", |r| r.sides[1].incapacitated as f64),
                ("US rounds fired", |r| r.sides[0].rounds as f64),
                ("German rounds fired", |r| r.sides[1].rounds as f64),
                ("attacker success", |r| (r.outcome == Outcome::AttackerTookObjective) as u8 as f64),
            ];
            for (name, f) in metrics {
                let d: Vec<f64> = ra.iter().zip(&rb).map(|(x, y)| f(x) - f(y)).filter(|v| v.is_finite()).collect();
                let n = d.len() as f64; let m = d.iter().sum::<f64>() / n;
                let sd = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0)).sqrt();
                let ci = 1.96 * sd / n.sqrt();
                let pass = m.abs() <= ci.max(1e-9);
                ok &= pass;
                println!("  {name:<22} diff {m:+9.2} ± {ci:7.2}  {}", if pass { "consistent" } else { "DIFFERENT" });
            }
            let (ca, cb): (f64, f64) = (ra.iter().map(|r| r.cpu_s).sum(), rb.iter().map(|r| r.cpu_s).sum());
            println!("  cpu: coarse-enabled {ca:.1} s, all-fine {cb:.1} s");
            if !ok { std::process::exit(1) }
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

/// Re-simulate a run and record frames once per second for the observer viewer.
fn replay(o: &Opts) -> String {
    use std::fmt::Write as _;
    let sc = &scenarios(o)[0];
    let terrain = (sc.terrain)();
    let mut w = (sc.build)(&o.cfg, &terrain);
    w.log.verbose = true;
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = !o.no_lod;
    let mut s = String::new();
    let t = &sim.w.terrain;
    write!(s, "{{\"terrain\":{{\"w\":{},\"h\":{},\"cell\":{},\"nx\":{},\"ny\":{},", t.width_m(), t.depth_m(), t.cell_m, t.nx, t.ny).unwrap();
    // Downsample rasters ×2 for size.
    let (sx, sy) = ((t.nx + 1) / 2, (t.ny + 1) / 2);
    write!(s, "\"sx\":{sx},\"sy\":{sy},\"height\":[").unwrap();
    for j in 0..sy { for i in 0..sx { let k = (j * 2).min(t.ny - 1) * t.nx + (i * 2).min(t.nx - 1); write!(s, "{:.1},", t.height_m[k]).unwrap(); } }
    s.pop(); s.push_str("],\"veg\":[");
    for j in 0..sy { for i in 0..sx { let k = (j * 2).min(t.ny - 1) * t.nx + (i * 2).min(t.nx - 1); write!(s, "{:.2},", t.veg_extinction[k] * (t.veg_height_m[k] > 0.0) as i32 as f32).unwrap(); } }
    s.pop(); s.push_str("],\"walls\":[");
    for wl in &t.walls { write!(s, "[{:.1},{:.1},{:.1},{:.1},\"{:?}\"],", wl.a.x, wl.a.y, wl.b.x, wl.b.y, wl.material).unwrap(); }
    if !t.walls.is_empty() { s.pop(); }
    s.push_str("]},\"units\":[");
    for u in &sim.w.units { write!(s, "{{\"name\":\"{}\",\"side\":{}}},", u.name, u.side.0).unwrap(); }
    s.pop(); s.push_str("],\"persons\":[");
    for p in &sim.w.persons { write!(s, "{{\"name\":\"{}\",\"side\":{},\"unit\":{},\"billet\":\"{:?}\"}},", p.name, p.side.0, p.unit.0, p.billet).unwrap(); }
    s.pop(); s.push_str("],\"frames\":[");
    let mut shots: Vec<String> = vec![];
    let mut booms: Vec<String> = vec![];
    let mut last_ev = 0;
    let outcome = loop {
        sim.step();
        // Collect shot lines and hits every tick from the event log.
        let evs = &sim.w.log.events;
        for e in &evs[last_ev..] {
            match e {
                Event::Shot { t, shooter, from, aim, rounds } => shots.push(format!("[{:.1},{},{:.1},{:.1},{:.1},{:.1},{}]", t, shooter.0, from.x, from.y, aim.x, aim.y, rounds)),
                Event::Detonation { at, .. } => booms.push(format!("[{:.1},{:.1}]", at.x, at.y)),
                _ => {}
            }
        }
        last_ev = evs.len();
        if sim.w.tick % 10 == 0 {
            write!(s, "{{\"t\":{:.1},\"p\":[", sim.w.t).unwrap();
            for p in &sim.w.persons {
                let st = if p.body.dead { 3 } else if p.is_casualty() { 2 } else if p.body.is_wounded() { 1 } else { 0 };
                let nv = match p.nerve.state { rb_core::person::NerveState::Steady => 0, rb_core::person::NerveState::Pinned => 1, rb_core::person::NerveState::Shaken => 2, rb_core::person::NerveState::Broken => 3 };
                let po = match p.posture { rb_core::person::Posture::Standing => 0, rb_core::person::Posture::Kneeling => 1, rb_core::person::Posture::Prone => 2 };
                let lod = (sim.w.unit(p.unit).fidelity == rb_core::org::Fidelity::Element) as u8;
                write!(s, "[{:.1},{:.1},{},{},{},{:.2},{}],", p.pos.x, p.pos.y, st, nv, po, p.nerve.suppression, lod).unwrap();
            }
            s.pop();
            let smoke: Vec<String> = sim.w.smoke.iter().map(|c| format!("[{:.1},{:.1},{:.1},{:.2}]", c.pos.x, c.pos.y, c.sigma_m, c.centre_depth)).collect();
            write!(s, "],\"shots\":[{}],\"booms\":[{}],\"smoke\":[{}]}},", shots.join(","), booms.join(","), smoke.join(",")).unwrap();
            shots.clear(); booms.clear();
            if let Some(oc) = rb_sim::outcome(&sim, sc, o.cfg.time_limit_s) { break oc }
        }
    };
    s.pop();
    s.push_str("],\"events\":[");
    let w = &sim.w;
    let name = |p: rb_core::PersonId| { let x = w.person(p); format!("{} {}", w.unit(x.unit).name, x.name).replace('"', "'") };
    for e in &w.log.events {
        let l = match e {
            Event::Hit { t, shooter, victim, region, range_m, .. } => Some((*t, format!("{} hits {} ({:?}) at {:.0} m", name(*shooter), name(*victim), region, range_m))),
            Event::Died { t, who } => Some((*t, format!("{} died", name(*who)))),
            Event::NerveChange { t, who, to, .. } => Some((*t, format!("{} is {:?}", name(*who), to))),
            Event::MsgSent { t, sender, channel, summary, .. } => Some((*t, format!("{} ({:?}): {}", name(*sender), channel, summary).replace('"', "'"))),
            Event::Succession { t, unit, new_leader } => Some((*t, format!("{} now led by {}", w.unit(*unit).name, name(*new_leader)))),
            Event::FidelityChange { t, unit, to } => Some((*t, format!("{} simulated as {:?}", w.unit(*unit).name, to))),
            Event::Grenade { t, thrower, .. } => Some((*t, format!("{} throws a grenade", name(*thrower)))),
            Event::Smoke { t, thrower, .. } => Some((*t, format!("{} throws smoke", name(*thrower)))),
            _ => None,
        };
        if let Some((t, l)) = l { write!(s, "[{:.1},\"{}\"],", t, l).unwrap(); }
    }
    if s.ends_with(',') { s.pop(); }
    write!(s, "],\"outcome\":\"{:?}\",\"scenario\":\"{}\",\"summary\":\"{}\"}}", outcome, sc.name, sc.summary).unwrap();
    s
}
