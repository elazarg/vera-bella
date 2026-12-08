//! The text report of a set of runs (`rb run`, `rb batch`, `rb ab`): outcomes, losses, fire,
//! messages and speed, p10 / median / p90 over the runs.
use rb_sim::stats::{RunSummary, CLASS_NAMES};
use std::collections::BTreeMap;

/// Quantile p of the finite values (runs with no value for a metric, e.g. no shot fired, carry NaN).
pub fn q(v: &mut [f64], p: f64) -> f64 {
    let mut f: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if f.is_empty() { return f64::NAN }
    f.sort_by(f64::total_cmp);
    f[((f.len() - 1) as f64 * p).round() as usize]
}

pub fn report(name: &str, rs: &[RunSummary]) {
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
    let mut hr: Vec<f64> = rs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
    println!("  hit range (m)                      p10 {:9.1}  median {:9.1}  p90 {:9.1}", q(&mut hr, 0.1), q(&mut hr, 0.5), q(&mut hr, 0.9));
    line("messages sent", &|r| r.stats.msgs_sent as f64);
    line("messages lost (runner down)", &|r| r.stats.msgs_lost as f64);
    line("acts refused", &|r| r.stats.refused as f64);
    line(&format!("fratricide hits ({})", era.sides[0].name), &|r| r.stats.fratricide_hits[0] as f64);
    line(&format!("fratricide hits ({})", era.sides[1].name), &|r| r.stats.fratricide_hits[1] as f64);
    // Prisoners and area fire: printed only where there were any (raids), so other reports keep
    // their lines.
    for k in 0..2 {
        if rs.iter().any(|r| r.sides[k].surrendered > 0) { line(&format!("{} gave themselves up", era.sides[k].name), &|r| r.sides[k].surrendered as f64); }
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
    line("cpu per run (s)", &|r| r.cpu_s);
    let sim_s: f64 = rs.iter().map(|r| r.duration_s).sum(); let cpu: f64 = rs.iter().map(|r| r.cpu_s).sum();
    println!("  speed: {:.0}x real time per core", sim_s / cpu.max(1e-9));
}
