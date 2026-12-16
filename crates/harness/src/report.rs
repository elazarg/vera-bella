//! The text report of a set of runs (`rb run`, `rb batch`, `rb ab`): outcomes, losses, fire,
//! messages and speed, p10 / median / p90 over the runs.
use rb_sim::stats::{RunSummary, CLASS_NAMES};
use std::collections::BTreeMap;

/// Quantile p of the finite values (runs with no value for a metric, e.g. no shot fired, carry NaN).
pub fn q(v: &[f64], p: f64) -> f64 {
    let mut f: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if f.is_empty() { return f64::NAN }
    f.sort_by(f64::total_cmp);
    f[((f.len() - 1) as f64 * p).round() as usize]
}

/// A stop describes the observation window. Use the actual triggering rule even
/// at the bell, where time alone cannot distinguish a decision from a deadline.
pub(crate) fn observation(r: &RunSummary, reference: Option<f64>) -> &'static str {
    if r.rec.run_on_cut { "follow_up_cut" }
    else if r.rec.deadline_rule {
        if reference.is_some_and(|limit| r.duration_s < limit) { "short_deadline" } else { "deadline" }
    }
    else if r.outcome == rb_sim::stats::Outcome::Inactive { "inactive" }
    else { "rule" }
}

pub fn report(name: &str, rs: &[RunSummary]) {
    let n = rs.len() as f64;
    println!("== {name}: {} runs", rs.len());
    let mut outcomes: BTreeMap<String, usize> = BTreeMap::new();
    for r in rs { *outcomes.entry(format!("{:?}", r.outcome)).or_default() += 1; }
    for (k, v) in &outcomes { println!("  {k:<22} {:5.1}%", 100.0 * *v as f64 / n); }
    let mut stops = BTreeMap::<_, Vec<_>>::new();
    for r in rs {
        if let Some(t) = r.rec.end_met_s {
            stops.entry((r.rec.end_rule.as_str(), observation(r, None))).or_default().push((t, r.duration_s));
        }
    }
    for ((label, kind), times) in stops {
        let median = |f: fn(&(f64, f64)) -> f64| q(&times.iter().map(f).collect::<Vec<_>>(), 0.5);
        println!("  {label} · {kind} × {} · median event {} s · median stop {} s",
            times.len(), median(|x| x.0), median(|x| x.1));
    }
    let col = |f: &dyn Fn(&RunSummary) -> f64| -> (f64, f64, f64) { let v: Vec<f64> = rs.iter().map(f).collect(); (q(&v, 0.1), q(&v, 0.5), q(&v, 0.9)) };
    let line = |label: &str, f: &dyn Fn(&RunSummary) -> f64| { let (a, b, c) = col(f); println!("  {label:<34} p10 {a:9.1}  median {b:9.1}  p90 {c:9.1}"); };
    line("duration (s)", &|r| r.duration_s);
    // The first shot of anyone: a man's (`Stats`) or a vehicle or towed gun's (`VehicleSummary`).
    let first = |r: &RunSummary| -> (f64, f64) {
        let a = r.stats.first_shot_t.map(|t| (t, r.stats.opening_range_m.unwrap_or(f64::NAN)));
        let b = r.vehicles.first_gun_shot_t.map(|t| (t, r.vehicles.gun_opening_range_m.unwrap_or(f64::NAN)));
        match (a, b) { (Some(a), Some(b)) => if b.0 < a.0 { b } else { a }, (Some(x), None) | (None, Some(x)) => x, (None, None) => (f64::NAN, f64::NAN) }
    };
    line("first shot (s)", &|r| first(r).0);
    line("opening range (m)", &|r| first(r).1);
    let era = rb_sim::pack::current();
    for (s, nm) in [(0, era.sides[0].name), (1, era.sides[1].name)] {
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
        println!("  {} hits by weapon: {}", era.sides[s].name, shares.join(", "));
    }
    let hr: Vec<f64> = rs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
    println!("  hit range on men (m)               p10 {:9.1}  median {:9.1}  p90 {:9.1}", q(&hr, 0.1), q(&hr, 0.5), q(&hr, 0.9));
    // Nerve (docs/10): share of the side ever in each state, men who came back from falling
    // back or a rout, minutes per man in each state, pooled over the runs (the minutes a man
    // lived in it: they stop at his death or incapacitation; per man of the starting strength).
    for k in 0..2 {
        let men: f64 = rs.iter().map(|r| r.sides[k].strength as f64).sum::<f64>().max(1.0);
        let ever = |c: usize| 100.0 * rs.iter().map(|r| r.sides[k].nerve.ever[c] as f64).sum::<f64>() / men;
        let mins = |c: usize| rs.iter().map(|r| r.sides[k].nerve.lived_s[c]).sum::<f64>() / men / 60.0;
        let back = |f: &dyn Fn(&rb_sim::stats::NerveSummary) -> usize| 100.0 * rs.iter().map(|r| f(&r.sides[k].nerve) as f64).sum::<f64>() / men;
        let per = |c: usize| rs.iter().map(|r| r.sides[k].nerve.entries[c] as f64).sum::<f64>() / men;
        println!("  {} nerve: ever pinned {:.0}%, shaken {:.0}%, fell back {:.0}% ({:.2}/man), routed {:.0}%; rallied from falling back {:.0}%, from rout {:.0}%; min/man shaken {:.1}, falling back {:.1}, routed {:.1}",
            era.sides[k].name, ever(1), ever(2), ever(4), per(4), ever(3), back(&|x| x.rallied_fallback), back(&|x| x.rallied_rout), mins(2), mins(4), mins(3));
    }
    line("messages sent", &|r| r.stats.msgs_sent as f64);
    line("messages lost (runner down)", &|r| r.stats.msgs_lost as f64);
    line("acts refused", &|r| r.stats.refused as f64);
    line(&format!("fratricide hits ({})", era.sides[0].name), &|r| r.stats.fratricide_hits[0] as f64);
    line(&format!("fratricide hits ({})", era.sides[1].name), &|r| r.stats.fratricide_hits[1] as f64);
    // Prisoners and area fire: printed only where there were any (raids), so other reports keep
    // their lines.
    for k in 0..2 {
        if rs.iter().any(|r| r.sides[k].surrendered > 0) { line(&format!("{} gave themselves up", era.sides[k].name), &|r| r.sides[k].surrendered as f64); }
        if rs.iter().any(|r| r.vehicles.fielded[k] > 0) {
            let nm = era.sides[k].name;
            line(&format!("{nm} vehicles knocked out"), &|r| r.vehicles.knocked_out[k] as f64);
            line(&format!("{nm} vehicles by gun AP"), &|r| r.vehicles.ko_by[k][0] as f64);
            line(&format!("{nm} vehicles by infantry AT"), &|r| r.vehicles.ko_by[k][1] as f64);
            line(&format!("{nm} vehicle crew incapacitated"), &|r| r.vehicles.crew_incapacitated[k] as f64);
            // crewmen of the vehicles knocked out, killed or wounded, per vehicle (burnt, not burnt)
            // and killed per vehicle (docs/65 §65.18.2; pooled over the runs)
            let ko = |b: usize| rs.iter().map(|r| r.vehicles.ko_burnt[k][b] as f64).sum::<f64>();
            let hurt = |b: usize| rs.iter().map(|r| r.vehicles.ko_crew_hurt[k][b] as f64).sum::<f64>();
            let killed: f64 = rs.iter().map(|r| r.vehicles.ko_crew_killed[k] as f64).sum();
            println!("  {:<34} {:.2} a vehicle ({:.0} of {:.0}); burnt {:.2} ({:.0}), not burnt {:.2} ({:.0}); killed {:.2} a vehicle",
                format!("{nm} crew hurt, vehicles lost"), (hurt(0) + hurt(1)) / (ko(0) + ko(1)).max(1.0), hurt(0) + hurt(1), ko(0) + ko(1),
                hurt(1) / ko(1).max(1.0), ko(1), hurt(0) / ko(0).max(1.0), ko(0), killed / (ko(0) + ko(1)).max(1.0));
        }
        if rs.iter().any(|r| r.vehicles.gun_rounds[k] + r.vehicles.mount_mg_bursts[k] > 0) {
            let nm = era.sides[k].name;
            line(&format!("{nm} gun rounds fired"), &|r| r.vehicles.gun_rounds[k] as f64);
            line(&format!("{nm} vehicle MG bursts"), &|r| r.vehicles.mount_mg_bursts[k] as f64);
            line(&format!("{nm} gun hits on vehicles"), &|r| r.vehicles.gun_hit_ranges[k].len() as f64);
            line(&format!("{nm} gun rounds per vehicle hit"), &|r| r.vehicles.gun_rounds[k] as f64 / (r.vehicles.gun_hit_ranges[k].len() as f64).max(1.0));
            for (lbl, f) in [("gun hit range (m)", (|r: &RunSummary, k: usize| r.vehicles.gun_hit_ranges[k].clone()) as fn(&RunSummary, usize) -> Vec<f64>), ("gun perforation range (m)", |r, k| r.vehicles.gun_perforation_ranges[k].clone())] {
                let v: Vec<f64> = rs.iter().flat_map(|r| f(r, k)).collect();
                println!("  {:<34} p10 {:9.1}  median {:9.1}  p90 {:9.1}  ({} pooled)", format!("{nm} {lbl}"), q(&v, 0.1), q(&v, 0.5), q(&v, 0.9), v.len());
            }
        }
    }
    if rs.iter().any(|r| r.vehicles.fielded[0] > 0 && r.vehicles.fielded[1] > 0) {
        let lost = |k: usize| rs.iter().map(|r| r.vehicles.knocked_out[k] as f64).sum::<f64>();
        println!("  vehicle exchange ({} lost per {} lost)  {:.2}", era.sides[1].name, era.sides[0].name, lost(1) / lost(0).max(1.0));
    }
    for k in 0..2 {
        if rs.iter().any(|r| r.stats.area_rounds[k] > 0) {
            line(&format!("{} shells landed", era.sides[k].name), &|r| r.stats.area_rounds[k] as f64);
            line(&format!("men struck by {} shells", era.sides[k].name), &|r| r.stats.area_hits[k] as f64);
        }
    }
    println!("  fratricide by weapon per run: {}", (0..7).filter_map(|c| { let h: f64 = rs.iter().map(|r| r.stats.fratricide_by_class[c] as f64).sum::<f64>() / n; (h > 0.0).then(|| format!("{} {:.1}", CLASS_NAMES[c], h)) }).collect::<Vec<_>>().join(", "));
    let mut why: BTreeMap<&str, u64> = BTreeMap::new();
    for r in rs { for (k, v) in &r.stats.refused_by { *why.entry(k).or_default() += v; } }
    let mut why: Vec<_> = why.into_iter().collect(); why.sort_by(|a, b| b.1.cmp(&a.1));
    println!("  refusals per run: {}", why.iter().take(8).map(|(k, v)| format!("{k} {:.0}", *v as f64 / n)).collect::<Vec<_>>().join(", "));
    line("fidelity switches", &|r| r.stats.fidelity_switches as f64);
    line("wall time per run (s)", &|r| r.cpu_s);
    let sim_s: f64 = rs.iter().map(|r| r.duration_s).sum();
    let run_wall_s: f64 = rs.iter().map(|r| r.cpu_s).sum();
    println!("  speed: {:.2} simulated s per run wall s", sim_s / run_wall_s.max(1e-9));
}
