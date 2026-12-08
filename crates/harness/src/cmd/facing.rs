//! `rb facing`: where stationary men face, and why, next to the truth; and how good the
//! contact beliefs they act on are (believed position error against the error they claim).
//!
//! Observer-side analysis (it reads the truth, so it lives in the harness, never in doctrine).
//! For each scenario, seed and sample time it takes every able man standing still and compares
//! his facing with the bearing of the nearest able enemy (truth), with his believed threat, and
//! with the candidates his doctrine could have faced (a believed contact, the incoming-fire
//! bearing, the main threat sector, his order's direction, his watch sector), naming the closest
//! as the facing's source. An outlier faces more than 45 degrees from the nearest enemy.
//! Contact calibration: for every able man's hostile contacts, actual error / claimed `err_m`,
//! by kind (seen now, seen before, heard, reported) and age. `err_m` is read as the RMS radial
//! error, so a calibrated belief has ~63 % within 1 err_m and ~98 % within 2 (Rayleigh).
use rb_core::belief::{Contact, ContactSource};
use rb_core::c2::{Task, Trigger};
use rb_core::geom::angle_diff;
use rb_core::Side;
use rb_sim::scenario::{Scenario, ScenarioConfig};
use std::collections::BTreeMap;
use super::{Command, Group};
use crate::{build, opts::{scenarios, sim_opts}, runner::run_other_packs};

pub const CMD: Command = Command { name: "facing", group: Group::Sim, run: main, help:
"  rb facing [--scenario NAME|all] [--seed N | --runs N --seed0 N] [--at T1,T2,..] [--log]
                                                    stationary men: facing vs nearest enemy, believed threat,
                                                    its source and plan reason; contact error vs claimed err_m
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    // rb facing: one seed (--seed) unless --runs is given; default times 200..600 s.
    let at = parse_times(a.at.as_deref().unwrap_or("200,300,390,500,600"));
    let seeds = if args.iter().any(|x| x == "--runs") { a.seed0..a.seed0 + a.runs as u64 } else { a.cfg.seed..a.cfg.seed + 1 };
    let scs: Vec<Scenario> = scenarios(&a).into_iter().filter(|s| matches!(s.kind, rb_sim::scenario::Kind::Attack | rb_sim::scenario::Kind::Meeting)).collect();
    println!("# build {} · {} · seeds {}..{} · times {:?}", build(), scs.iter().map(|s| s.name).collect::<Vec<_>>().join(","), seeds.start, seeds.end - 1, at);
    let samples = batch(&scs, &a.cfg, seeds, !a.no_lod, &at);
    report(&samples, a.log);
    run_other_packs(&a, &args, a.scenario == "all");
}

/// A man faces "away" from the enemy beyond this, degrees.
pub const OUTLIER_DEG: f64 = 45.0;
/// A facing is attributed to a candidate within this, degrees.
const MATCH_DEG: f64 = 12.0;

#[derive(Clone, Debug)]
pub struct ManRow {
    pub scenario: &'static str,
    pub seed: u64,
    pub t: f64,
    pub id: u32,
    pub side: u8,
    pub unit: String,
    pub prone: bool,
    /// Facing off the bearing to the nearest able enemy, degrees.
    pub off_true: f64,
    /// Facing off the nearest bearing to any able enemy within 100 m beyond the nearest, degrees
    /// (a man facing a farther enemy he is engaging is not facing "away").
    pub off_any: f64,
    /// Facing off his believed incoming-fire bearing, degrees.
    pub off_threat: Option<f64>,
    /// Closest candidate source of the facing.
    pub src: String,
    /// Dominant plan reason.
    pub reason: String,
    /// If faced at a contact: (actual error m, claimed err_m, age s).
    pub contact: Option<(f64, f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct ContactRow {
    pub kind: &'static str,
    pub age: f64,
    pub err: f64,
    pub err_m: f64,
    /// The believed position is nearer one of his own side than any enemy (a friend taken for
    /// an enemy, e.g. a friendly shot heard as hostile).
    pub friendly: bool,
    /// For gross errors: who holds it, where, and the nearest friend to it and when he last fired.
    pub note: Option<String>,
    /// For a contact heard in the last 2 s: the man who fired in the last 2 s nearest its believed
    /// position (the likely source): (his side is mine, distance / claimed err_m).
    pub shooter: Option<(bool, f64)>,
}

#[derive(Default)]
pub struct Sample { pub men: Vec<ManRow>, pub contacts: Vec<ContactRow> }

fn deg(r: f64) -> f64 { r.to_degrees() }

fn kind(c: &Contact) -> &'static str {
    if c.visible { "seen now" } else {
        match c.source { ContactSource::Seen => "seen before", ContactSource::Heard => "heard", ContactSource::Reported(_) => "reported" }
    }
}

/// Actual error of a believed contact: distance to the person it is (seen keys are person ids),
/// else (heard or reported, a synthetic key) to the nearest able enemy (optimistic).
fn truth_err(w: &rb_core::World, me: Side, c: &Contact) -> Option<f64> {
    if (c.key.0 as usize) < w.persons.len() { return Some(w.persons[c.key.0 as usize].pos.dist(c.pos)) }
    w.persons.iter().filter(|q| q.side != me && q.can_act()).map(|q| q.pos.dist(c.pos)).min_by(f64::total_cmp)
}

/// Take a sample of the world at the current time.
pub fn sample(sim: &rb_sim::Sim, scenario: &'static str, seed: u64) -> Sample {
    let w = &sim.w;
    let mut out = Sample::default();
    for (i, p) in w.persons.iter().enumerate() {
        if !p.can_act() { continue }
        let b = &p.belief;
        let t = w.t;
        for c in b.hostiles(p.side) {
            if let Some(err) = truth_err(w, p.side, c) {
                let near_enemy = w.persons.iter().filter(|q| q.side != p.side && q.can_act()).map(|q| q.pos.dist(c.pos)).fold(f64::INFINITY, f64::min);
                let friendly = w.persons.iter().any(|q| q.side == p.side && q.id != p.id && q.can_act() && q.pos.dist(c.pos) < near_enemy);
                let note = (err > 100.0 && err > 2.0 * c.err_m).then(|| {
                    let f = w.persons.iter().filter(|q| q.side == p.side && q.id != p.id).min_by(|a, z| a.pos.dist(c.pos).total_cmp(&z.pos.dist(c.pos)));
                    format!("t {:.0} #{} at ({:.0},{:.0}) holds ({:.0},{:.0}) ±{:.0}, {:.0} m from him; nearest enemy {:.0} m; nearest friend {}", t, p.id.0, p.pos.x, p.pos.y, c.pos.x, c.pos.y, c.err_m, c.pos.dist(p.pos), near_enemy,
                        f.map_or("-".into(), |f| format!("#{} {:.0} m off, last fired {:.1} s ago", f.id.0, f.pos.dist(c.pos), t - f.last_shot_t)))
                });
                let shooter = (c.source == ContactSource::Heard && t - c.last_fired <= 2.0).then(|| {
                    w.persons.iter().filter(|q| q.id != p.id && t - q.last_shot_t <= 2.0).min_by(|a, z| a.pos.dist(c.pos).total_cmp(&z.pos.dist(c.pos)))
                        .map(|q| (q.side == p.side, q.pos.dist(c.pos) / c.err_m.max(1e-6)))
                }).flatten();
                out.contacts.push(ContactRow { kind: kind(c), age: if c.visible { 0.0 } else { t - c.last_seen }, err, err_m: c.err_m, friendly, note, shooter });
            }
        }
        if p.moving() || p.move_to.is_some() { continue }
        let Some(enemy) = w.persons.iter().filter(|q| q.side != p.side && q.can_act()).min_by(|a, c| a.pos.dist(p.pos).total_cmp(&c.pos.dist(p.pos))) else { continue };
        let f = p.facing;
        let off_true = deg(angle_diff(f, (enemy.pos - p.pos).angle()).abs());
        let near = enemy.pos.dist(p.pos) + 100.0;
        let off_any = w.persons.iter().filter(|q| q.side != p.side && q.can_act() && q.pos.dist(p.pos) <= near)
            .map(|q| deg(angle_diff(f, (q.pos - p.pos).angle()).abs())).fold(off_true, f64::min);
        let off_threat = b.threat_bearing.map(|tb| deg(angle_diff(f, tb).abs()));
        // candidates: (label, bearing, contact info)
        let mut cands: Vec<(String, f64, Option<(f64, f64, f64)>)> = vec![];
        for c in b.hostiles(p.side) {
            let err = truth_err(w, p.side, c).unwrap_or(f64::NAN);
            let age = if c.visible { 0.0 } else { t - c.last_seen };
            cands.push((format!("contact {}", kind(c)), (c.pos - p.pos).angle(), Some((err, c.err_m, age))));
        }
        if let Some(tb) = b.threat_bearing { cands.push(("incoming-fire bearing".into(), tb, None)); }
        if let Some((mb, _)) = b.situation.main_threat() { cands.push(("main threat sector".into(), mb, None)); }
        if let Some(o) = b.orders.iter().rev().find(|o| o.trigger == Trigger::Now) {
            let ob = match o.task {
                Task::Defend { facing, .. } => Some(("order: defend facing", facing)),
                Task::SupportByFire { pos, target } => Some(("order: support-by-fire target", (target - pos).angle())),
                Task::Assault { obj } => Some(("order: assault objective", (obj - p.pos).angle())),
                Task::Suppress { target } => Some(("order: suppress target", (target - p.pos).angle())),
                Task::Move { to, .. } => Some(("order: move point", (to - p.pos).angle())),
                _ => None,
            };
            if let Some((l, ob)) = ob { cands.push((l.into(), ob, None)); }
        }
        if let Some((wb, _)) = p.watch { cands.push(("watch sector".into(), wb, None)); }
        let best = cands.into_iter().map(|(l, bb, ci)| (deg(angle_diff(f, bb).abs()), l, ci)).min_by(|a, c| a.0.total_cmp(&c.0));
        let (src, contact) = match best { Some((d, l, ci)) if d <= MATCH_DEG => (l, ci), _ => ("none of these".into(), None) };
        out.men.push(ManRow {
            scenario, seed, t, id: p.id.0, side: p.side.0, unit: w.unit(p.unit).name.clone(), prone: p.posture == rb_core::person::Posture::Prone,
            off_true, off_any, off_threat, src, reason: sim.controllers[i].reason().to_string(), contact,
        });
    }
    out
}

/// Run one scenario and seed, sampling at each time in `at` (stops at the scenario's end).
pub fn run(sc: &Scenario, cfg: &ScenarioConfig, terrain: &rb_core::terrain::Terrain, lod: bool, at: &[f64]) -> Vec<(f64, Sample)> {
    let mut w = (sc.build)(cfg, terrain);
    w.log.verbose = false;
    let ctrls = rb_sim::default_controllers(&w);
    let mut sim = rb_sim::Sim::new(w, rb_sim::default_models(), ctrls);
    sim.policy.enabled = lod;
    let mut times: Vec<f64> = at.to_vec();
    times.sort_by(f64::total_cmp);
    let mut out = vec![];
    for &t in &times {
        while sim.w.t < t - 1e-9 {
            sim.step();
            if sim.w.tick % 10 == 0 && rb_sim::outcome(&sim, sc, cfg.time_limit_s).is_some() { return out }
        }
        out.push((t, sample(&sim, sc.name, cfg.seed)));
    }
    out
}

fn pct(n: usize, d: usize) -> String { if d == 0 { "-".into() } else { format!("{:.0}%", 100.0 * n as f64 / d as f64) } }
fn quant(v: &mut [f64], q: f64) -> f64 { if v.is_empty() { return f64::NAN } v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * q).round() as usize] }

/// Print the per-time outlier table, the facing sources of outliers, and contact calibration.
pub fn report(samples: &[(f64, Sample)], verbose: bool) {
    println!("time   stationary  prone  >45deg  (prone >45)  US/Ger >45  >45 from all near  med off-enemy  off-threat>45");
    let mut by_t: BTreeMap<i64, Vec<&ManRow>> = BTreeMap::new();
    for (t, s) in samples { by_t.entry(t.round() as i64).or_default().extend(s.men.iter()); }
    for (t, rows) in &by_t {
        let out = rows.iter().filter(|r| r.off_true > OUTLIER_DEG).count();
        let prone = rows.iter().filter(|r| r.prone).count();
        let prone_out = rows.iter().filter(|r| r.prone && r.off_true > OUTLIER_DEG).count();
        let mut offs: Vec<f64> = rows.iter().map(|r| r.off_true).collect();
        let thr = rows.iter().filter(|r| r.off_threat.is_some_and(|x| x > OUTLIER_DEG)).count();
        let us = rows.iter().filter(|r| r.side == 0 && r.off_true > OUTLIER_DEG).count();
        let any = rows.iter().filter(|r| r.off_any > OUTLIER_DEG).count();
        println!("{t:>4} s  {:>10}  {prone:>5}  {out:>6}  {prone_out:>11}  {:>10}  {any:>17}  {:>13.0}  {thr:>13}", rows.len(), format!("{us}/{}", out - us), quant(&mut offs, 0.5));
    }
    let all: Vec<&ManRow> = samples.iter().flat_map(|s| s.1.men.iter()).collect();
    let outl: Vec<&ManRow> = all.iter().copied().filter(|r| r.off_true > OUTLIER_DEG).collect();
    println!("\nfacing source (all stationary / outliers >{OUTLIER_DEG:.0} deg):");
    let mut src: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for r in &all { let e = src.entry(r.src.as_str()).or_default(); e.0 += 1; if r.off_true > OUTLIER_DEG { e.1 += 1; } }
    let mut v: Vec<_> = src.into_iter().collect(); v.sort_by_key(|x| std::cmp::Reverse(x.1 .1));
    for (s, (n, o)) in v { println!("  {s:<34} {n:>5} {o:>5}"); }
    println!("\noutliers by plan reason (side 0 = US, 1 = German):");
    let mut rs: BTreeMap<(u8, &str), usize> = BTreeMap::new();
    for r in &outl { *rs.entry((r.side, r.reason.as_str())).or_default() += 1; }
    let mut v: Vec<_> = rs.into_iter().collect(); v.sort_by_key(|x| std::cmp::Reverse(x.1));
    for ((side, why), n) in v.into_iter().take(14) { println!("  {n:>4}  side {side}  {why}"); }
    let faced: Vec<_> = outl.iter().filter_map(|r| r.contact).collect();
    if !faced.is_empty() {
        let mut errs: Vec<f64> = faced.iter().map(|c| c.0).collect();
        let mut ratio: Vec<f64> = faced.iter().map(|c| c.0 / c.1.max(1e-6)).collect();
        let mut ages: Vec<f64> = faced.iter().map(|c| c.2).collect();
        println!("  outliers facing a contact: {} (median actual error {:.0} m, error/claimed {:.1}, age {:.0} s)", faced.len(), quant(&mut errs, 0.5), quant(&mut ratio, 0.5), quant(&mut ages, 0.5));
    }
    if verbose {
        println!("\noutliers:");
        for r in &outl {
            println!("  {} seed {} t {:.0} #{} {} {} off {:.0} deg, off threat {} | {} | {}{}", r.scenario, r.seed, r.t, r.id, r.unit, if r.prone { "prone" } else { "up" }, r.off_true,
                r.off_threat.map_or("-".into(), |x| format!("{x:.0}")), r.src, r.reason,
                r.contact.map_or(String::new(), |c| format!(" (contact err {:.0} m vs ±{:.0}, age {:.0} s)", c.0, c.1, c.2)));
        }
    }
    println!("\ncontact calibration (hostile contacts of able men; actual error vs claimed err_m):");
    println!("  kind         age          n   within 1   within 2   med ratio  p90 ratio  gross(>100 m & >2x)  nearer a friend");
    let mut groups: BTreeMap<(&str, usize), Vec<&ContactRow>> = BTreeMap::new();
    let ages = [(0.0, "0"), (10.0, "<10 s"), (60.0, "10-60 s"), (180.0, "1-3 min"), (f64::INFINITY, ">3 min")];
    for (_, s) in samples {
        for c in &s.contacts {
            let a = ages.iter().position(|(lim, _)| c.age <= *lim).unwrap_or(ages.len() - 1);
            groups.entry((c.kind, a)).or_default().push(c);
        }
    }
    let mut tot = (0usize, 0usize, 0usize, 0usize);
    for ((k, a), cs) in &groups {
        let n = cs.len();
        let w1 = cs.iter().filter(|c| c.err <= c.err_m).count();
        let w2 = cs.iter().filter(|c| c.err <= 2.0 * c.err_m).count();
        let gross = cs.iter().filter(|c| c.err > 100.0 && c.err > 2.0 * c.err_m).count();
        let fr = cs.iter().filter(|c| c.friendly).count();
        let mut ratio: Vec<f64> = cs.iter().map(|c| c.err / c.err_m.max(1e-6)).collect();
        if *k != "seen now" { tot.0 += n; tot.1 += w1; tot.2 += w2; tot.3 += gross; }
        println!("  {k:<12} {:<9} {n:>6}  {:>9}  {:>9}  {:>9.2}  {:>9.2}  {gross:>6}  {:>20}", ages[*a].1, pct(w1, n), pct(w2, n), quant(&mut ratio.clone(), 0.5), quant(&mut ratio, 0.9), pct(fr, n));
    }
    if verbose {
        println!("  gross errors (first 3 of each kind and age):");
        for ((k, a), cs) in &groups {
            for c in cs.iter().filter_map(|c| c.note.as_ref()).take(3) { println!("    {k} {}: {c}", ages[*a].1); }
        }
    }
    let sh: Vec<(bool, f64)> = samples.iter().flat_map(|s| s.1.contacts.iter().filter_map(|c| c.shooter)).collect();
    if !sh.is_empty() {
        let fr = sh.iter().filter(|x| x.0).count();
        let mut z: Vec<f64> = sh.iter().map(|x| x.1).collect();
        let w1 = z.iter().filter(|x| **x <= 1.0).count();
        println!("  heard in the last 2 s: {} contacts; likely shooter (nearest man who fired) a friend {}; within 1 err_m of him {}, median dist/err_m {:.2}", sh.len(), pct(fr, sh.len()), pct(w1, sh.len()), quant(&mut z, 0.5));
    }
    println!("  all not in view       {:>6}  {:>9}  {:>9}                        {:>6}", tot.0, pct(tot.1, tot.0), pct(tot.2, tot.0), tot.3);
}

/// Parse "200,300,390" into times.
pub fn parse_times(s: &str) -> Vec<f64> { s.split(',').filter_map(|x| x.trim().parse().ok()).collect() }

/// Sample several scenarios and seeds in parallel.
pub fn batch(scs: &[Scenario], cfg: &ScenarioConfig, seeds: std::ops::Range<u64>, lod: bool, at: &[f64]) -> Vec<(f64, Sample)> {
    let jobs: Vec<(Scenario, u64)> = scs.iter().flat_map(|sc| seeds.clone().map(move |s| (sc.clone(), s))).collect();
    let terrains: Vec<(&'static str, std::sync::Arc<rb_core::terrain::Terrain>)> = scs.iter().map(|sc| (sc.name, std::sync::Arc::new((sc.terrain)()))).collect();
    let threads = crate::pool::threads().min(jobs.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((sc, seed)) = jobs.get(i) else { break };
                let terrain = &terrains.iter().find(|x| x.0 == sc.name).unwrap().1;
                let mut c = cfg.clone(); c.seed = *seed;
                let r = run(sc, &c, terrain, lod, at);
                results.lock().unwrap().push((i, r));
            });
        }
    });
    let mut r = results.into_inner().unwrap();
    r.sort_by_key(|x| x.0);
    r.into_iter().flat_map(|x| x.1).collect()
}
