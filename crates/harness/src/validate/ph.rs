//! Rifle hit probability by range against ORO-T-160's Ph (docs/03 section 4 row 5), from the
//! pack's `[oro_ph]` reference table, and the per-range table printed before these bands.
use super::{Ctx, Fin, Metric, Scope, Stat};
use rb_sim::stats::{RunSummary, RANGE_BINS, RANGE_BIN_M};

pub const METRICS: &[Metric] = &[
    // The lowest and the highest ratio ORO Ph / simulated P(hit) over the range bins from 50 yd.
    Metric { name: "rifle_ph_ratio_lowest", scope: Scope::All, oro_ph: true, args: None, value: |c, _| ratios(c, Fin::PhMin) },
    Metric { name: "rifle_ph_ratio_highest", scope: Scope::All, oro_ph: true, args: None, value: |c, _| ratios(c, Fin::PhMax) },
];

/// Per-range sums over every run of the classes `cls`.
fn sum(c: &Ctx, cls: &[usize], f: &dyn Fn(&RunSummary, usize, usize) -> u64) -> [u64; RANGE_BINS] {
    let mut o = [0u64; RANGE_BINS];
    for r in c.runs { for &k in cls { for i in 0..RANGE_BINS { o[i] += f(r, k, i); } } }
    o
}

/// ORO Ph / P(sim) per range bin from the second (50 yd) on, lowest or highest (`fin`), as the
/// rifle hits and rounds per bin (`Fin::PhMin`); the per-range table is printed before the
/// first band of these metrics.
fn ratios(c: &Ctx, fin: Fin) -> Stat {
    // Rifle and carbine against ORO's Ph, MG, SMG and pistol shown separately (`range_table`).
    let (rif, oth) = ([0usize, 1], [2usize, 3, 4, 5]);
    let (rr, rh) = (sum(c, &rif, &|r, k, i| r.stats.range_rounds[k][i]), sum(c, &rif, &|r, k, i| r.stats.range_hits[k][i]));
    let oro = c.oro;
    c.once("range_table", || {
        let (or, oh) = (sum(c, &oth, &|r, k, i| r.stats.range_rounds[k][i]), sum(c, &oth, &|r, k, i| r.stats.range_hits[k][i]));
        range_table(oro, &rr, &rh, &or, &oh);
    });
    // The band applies from 50 yd out: inside 50 yd Ph is 1.00 by construction (Table 1 caps
    // it) and the few rounds are fired mostly in trench and hedge clearing.
    Stat { fin, sums: (1..oro.len()).flat_map(|i| [rh[i] as f64, rr[i] as f64]).collect(), consts: oro[1..].to_vec() }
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
