//! `rb validate`: engagement-level checks against docs/03-sources-and-vignettes.md section 4.
//! The bands (limits, labels, sources, metric arguments) are the era pack's
//! (`validation.toml`, docs/06 §3.7 and step 6); the metrics are computed here, a registry of
//! named functions over run summaries.
use rb_data::bands::Band;
use rb_sim::stats::{Outcome, RunSummary, RANGE_BINS, RANGE_BIN_M};

/// Region names of `survivor_wound_share`, in `rb_core::body::Region::ALL` order.
const REGIONS: [&str; 9] = ["head", "neck", "thorax", "abdomen", "pelvis", "arm_l", "arm_r", "leg_l", "leg_r"];

/// Metrics over every run of every scenario.
const GLOBAL: [&str; 6] = ["killed_per_man_hit", "survivor_wound_share", "share_hits_under", "rifle_ph_ratio_lowest", "rifle_ph_ratio_highest", "rounds_per_hit"];
/// Metrics over the runs of one scenario.
const PER_SCENARIO: [&str; 6] = ["attacker_wins", "attacker_fails", "attacker_incapacitated", "defender_incapacitated", "attacker_defender_losses", "defender_attacker_losses"];

fn fail(msg: String) -> ! {
    eprintln!("validation bands: {msg}");
    std::process::exit(2)
}

fn band(b: &Band, v: f64) {
    println!("  {:<46} {:8.2}   band {:>6.2}–{:<6.2} {}  [{}]", b.label, v, b.lo, b.hi, if (b.lo..=b.hi).contains(&v) { "ok  " } else { "MISS" }, b.source);
}

/// Small-arms hits only: grenade fragments are not rounds (Stats::rounds has no grenade
/// count), so a man hit by a grenade would lower rounds per hit without a round fired.
fn sa_hits(r: &RunSummary) -> f64 { (0..2).map(|s| r.stats.hits[s][..6].iter().sum::<u64>()).sum::<u64>() as f64 }

pub(crate) fn run(a: &super::Opts) {
    let pack = rb_sim::pack::current().pack;
    let bands = rb_data::bands::bands(pack).unwrap_or_else(|e| fail(e.to_string()));
    let registry = rb_sim::scenario::registry();
    for b in &bands {
        let known = if b.scenario.is_some() { &PER_SCENARIO } else { &GLOBAL };
        if !known.contains(&b.metric) { fail(format!("{:?}: unknown metric {} for a band {}", b.label, b.metric, if b.scenario.is_some() { "of one scenario" } else { "over all scenarios" })) }
        if let Some(s) = b.scenario { if !registry.iter().any(|sc| sc.name == s) { fail(format!("{:?}: no scenario {s} in the registry", b.label)) } }
    }
    let (oro, oro_t) = rb_data::bands::reference(pack, "oro_ph").unwrap_or_else(|e| fail(e.to_string()));
    let bin_yd = rb_data::read::num(oro_t, "bin_yd", "oro_ph").unwrap_or_else(|e| fail(e.to_string()));
    if (bin_yd * 0.9144 - RANGE_BIN_M).abs() > 1e-9 { fail(format!("oro_ph.bin_yd {bin_yd} is not the statistics' range bin ({RANGE_BIN_M} m)")) }

    let mut all: Vec<(&'static str, Vec<RunSummary>)> = vec![];
    for sc in &registry { let rs = super::batch_sc(a, sc); all.push((sc.name, rs)); }
    let every: Vec<&RunSummary> = all.iter().flat_map(|x| x.1.iter()).collect();
    println!("== validation over {} scenarios × {} runs", all.len(), a.runs);

    let hit: f64 = every.iter().map(|r| r.men_hit as f64).sum();
    let killed: f64 = every.iter().map(|r| r.men_hit_killed as f64).sum();
    // One share per surviving wounded man (stats::RunSummary), as Reister T45 counts the wounded.
    #[allow(clippy::unnecessary_cast)]
    let reg: Vec<f64> = (0..9).map(|i| every.iter().map(|r| r.survivor_wound_regions[i] as f64).sum()).collect();
    let tot: f64 = reg.iter().sum::<f64>().max(1.0);
    let hr: Vec<f64> = every.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
    let n = hr.len().max(1) as f64;
    let rounds: f64 = every.iter().map(|r| (r.sides[0].rounds + r.sides[1].rounds) as f64).sum();
    let hits: f64 = every.iter().map(|r| sa_hits(r)).sum();
    // Per-range sums for the table and the Ph/P(hit) bands: rifle and carbine against ORO's Ph,
    // MG, SMG and pistol shown separately (see `range_table`).
    let sum = |cls: &[usize], f: &dyn Fn(&RunSummary, usize, usize) -> u64| -> [u64; RANGE_BINS] {
        let mut o = [0u64; RANGE_BINS];
        for r in &every { for &c in cls { for i in 0..RANGE_BINS { o[i] += f(r, c, i); } } }
        o
    };
    let (rif, oth) = ([0usize, 1], [2usize, 3, 4, 5]);
    let (rr, rh) = (sum(&rif, &|r, c, i| r.stats.range_rounds[c][i]), sum(&rif, &|r, c, i| r.stats.range_hits[c][i]));
    let (or, oh) = (sum(&oth, &|r, c, i| r.stats.range_rounds[c][i]), sum(&oth, &|r, c, i| r.stats.range_hits[c][i]));
    // The band applies from 50 yd out: inside 50 yd Ph is 1.00 by construction (Table 1 caps
    // it) and the few rounds are fired mostly in trench and hedge clearing.
    let ratios: Vec<f64> = (1..oro.len()).map(|i| oro[i] / (rh[i] as f64 / rr[i].max(1) as f64).max(1e-9)).collect();

    let mut table_shown = false;
    for b in bands.iter().filter(|b| b.scenario.is_none()) {
        let arg = |r: rb_data::Result<f64>| r.unwrap_or_else(|e| fail(e.to_string()));
        let v = match b.metric {
            "killed_per_man_hit" => killed / hit.max(1.0),
            "survivor_wound_share" => {
                let ix: Vec<usize> = b.strings("regions").unwrap_or_else(|e| fail(e.to_string())).iter()
                    .map(|r| REGIONS.iter().position(|x| x == r).unwrap_or_else(|| fail(format!("{:?}: unknown region {r}", b.label)))).collect();
                let Some((first, rest)) = ix.split_first() else { fail(format!("{:?}: no regions", b.label)) };
                rest.iter().fold(reg[*first], |s, &i| s + reg[i]) / tot
            }
            "share_hits_under" => { let m = arg(b.num("range_m")); hr.iter().filter(|&&x| x < m).count() as f64 / n }
            "rifle_ph_ratio_lowest" | "rifle_ph_ratio_highest" => {
                if !table_shown { range_table(&oro, &rr, &rh, &or, &oh); table_shown = true; }
                if b.metric.ends_with("lowest") { ratios.iter().copied().fold(f64::INFINITY, f64::min) } else { ratios.iter().copied().fold(0.0, f64::max) }
            }
            "rounds_per_hit" => rounds / hits.max(1.0),
            m => unreachable!("metric {m} checked above"),
        };
        band(b, v);
    }
    // The grenades' part of the first band (no band of its own: Reister's grenade figure is a
    // share of all hits, not a kill rate of the men a grenade hits).
    let (fh, fk): (f64, f64) = (every.iter().map(|r| r.frag_hit as f64).sum(), every.iter().map(|r| r.frag_hit_killed as f64).sum());
    println!("  killed / men hit, any fragment wound              {:4.2}   ({} of {} men)", fk / fh.max(1.0), fk, fh);
    println!("  killed / men hit, no fragment wound               {:4.2}   ({} of {} men)", (killed - fk) / (hit - fh).max(1.0), killed - fk, hit - fh);

    for (name, rs) in &all {
        let att_win = rs.iter().filter(|r| matches!(r.outcome, Outcome::AttackerTookObjective | Outcome::DefenderBroken)).count() as f64 / rs.len() as f64;
        let sc = rb_sim::scenario::find(name).unwrap();
        let (ai, di) = if sc.attacker == rb_sim::scenario::US { (0, 1) } else { (1, 0) };
        let att_loss: f64 = rs.iter().map(|r| r.sides[ai].incapacitated as f64).sum::<f64>() / rs.len() as f64;
        let def_loss: f64 = rs.iter().map(|r| r.sides[di].incapacitated as f64).sum::<f64>() / rs.len() as f64;
        let hr: Vec<f64> = rs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
        let near = hr.iter().filter(|&&x| x < 183.0).count() as f64 / hr.len().max(1) as f64;
        let rph = rs.iter().map(|r| (r.sides[0].rounds + r.sides[1].rounds) as f64).sum::<f64>() / rs.iter().map(sa_hits).sum::<f64>().max(1.0);
        println!("  {:<14} attacker success {:5.1}%  attacker incap {:5.1}  defender incap {:5.1}  ratio {:5.1}   hits<183m {:4.2} ({} hits)  rounds/hit {:5.0}", name, 100.0 * att_win, att_loss, def_loss, att_loss / def_loss.max(0.1), near, hr.len(), rph);
        for b in bands.iter().filter(|b| b.scenario == Some(name)) {
            let v = match b.metric {
                "attacker_wins" => att_win,
                "attacker_fails" => 1.0 - att_win,
                "attacker_incapacitated" => att_loss,
                "defender_incapacitated" => def_loss,
                "attacker_defender_losses" => att_loss / def_loss.max(0.1),
                "defender_attacker_losses" => def_loss / att_loss.max(0.1),
                m => unreachable!("metric {m} checked above"),
            };
            band(b, v);
        }
    }
}

/// Per-range table, ORO-T-160 Table 1 next to the simulation (docs/03 section 4 row 5).
/// What ORO's column counts: Table 1 ("Computed distribution of hits as function of range")
/// multiplies Ps, the share of map readings where a man can be seen continuously in each 50 yd
/// interval, by Ph, "probability of hit" read off Fig. 6, a smooth curve through the Fort
/// Belvoir range trials (trained riflemen, M1, prone, Type E silhouette, 3 s exposures, known
/// target in the open; Appendix tables A1-A2). Ph is therefore the single-round hit
/// probability of the range, on a target that is seen. Hitchman: in a fire fight marksmanship
/// "will be less effective than shown by the curves".
///
/// Normalisation applied here so the comparison is like with like:
/// - only aimed individual weapons (rifle and carbine) are set against Ph; MG, SMG and pistol
///   fire is shown separately, grenade fragments are excluded (no rounds);
/// - rounds are binned by the range from the shooter to his aim point, hits by the range to the
///   man hit; a man is counted once, and not once he is already down;
/// - the expected ratio Ph / P(sim) is the combat degradation, not 1: Rowland (RUSI Journal
///   1986, via Dupuy; docs/03 row 6, grade C, primary unread) finds combat 7-10x below
///   instrumented field exercises, and exercises themselves a "similar" factor below the range.
///   Taking that second factor as 2-10 gives a band of 15-100 for the ratio at every range; a
///   flat ratio means the fall-off with range is right.
fn range_table(oro: &[f64], rr: &[u64; RANGE_BINS], rh: &[u64; RANGE_BINS], or: &[u64; RANGE_BINS], oh: &[u64; RANGE_BINS]) {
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
}
