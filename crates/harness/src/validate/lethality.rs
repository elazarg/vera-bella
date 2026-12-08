//! Wound and fire-effect metrics over every run of every scenario of the pack: killed per man
//! hit (all, bullet-only, fragment-only), where survivors were wounded, hit ranges, rounds per
//! hit.
use super::{sa_hits, Ctx, Fin, Metric, Scope, Stat};
use rb_data::bands::Band;

/// Region names of `survivor_wound_share`, in `rb_core::body::Region::ALL` order.
const REGIONS: [&str; 9] = ["head", "neck", "thorax", "abdomen", "pelvis", "arm_l", "arm_r", "leg_l", "leg_r"];

pub const METRICS: &[Metric] = &[
    Metric { name: "killed_per_man_hit", scope: Scope::All, oro_ph: false, args: None, value: |c, _| per(c.sum(|r| r.men_hit_killed as f64), c.sum(|r| r.men_hit as f64)) },
    // killed / men hit by casualty agent: bullet wounds only, fragment wounds only
    Metric { name: "killed_per_man_hit_bullet", scope: Scope::All, oro_ph: false, args: None, value: |c, _| per(c.sum(|r| r.bullet_only_killed as f64), c.sum(|r| r.bullet_only_hit as f64)) },
    Metric { name: "killed_per_man_hit_fragment", scope: Scope::All, oro_ph: false, args: None, value: |c, _| per(c.sum(|r| r.frag_only_killed as f64), c.sum(|r| r.frag_only_hit as f64)) },
    // One share per surviving wounded man (stats::RunSummary), as Reister T45 counts the
    // wounded: the share of the regions `regions` names.
    Metric { name: "survivor_wound_share", scope: Scope::All, oro_ph: false, args: Some(regions_arg), value: survivor_wound_share },
    // The share of hits at ranges under `range_m`.
    Metric { name: "share_hits_under", scope: Scope::All, oro_ph: false, args: Some(|b| b.num("range_m").map(|_| ()).map_err(|e| e.to_string())), value: |c, b| {
        let hr: Vec<f64> = c.runs.iter().flat_map(|r| r.stats.hit_ranges.iter().copied()).collect();
        let m = b.num("range_m").unwrap_or_else(|e| super::fail(e.to_string()));
        per(hr.iter().filter(|&&x| x < m).count() as f64, hr.len() as f64)
    } },
    // Small-arms rounds per small-arms hit, both sides.
    Metric { name: "rounds_per_hit", scope: Scope::All, oro_ph: false, args: None, value: |c, _| per(c.sum(|r| (r.sides[0].rounds + r.sides[1].rounds) as f64), c.sum(sa_hits)) },
];

/// `a` per `b` (pooled counts over the runs; 0 per 0 is 0).
fn per(a: f64, b: f64) -> Stat { Stat::new(Fin::RatioMax1, vec![a, b]) }

/// The region indices of a band's `regions`.
fn regions(b: &Band) -> Result<Vec<usize>, String> {
    let ix = b.strings("regions").map_err(|e| e.to_string())?.iter()
        .map(|r| REGIONS.iter().position(|x| x == r).ok_or_else(|| format!("{:?}: unknown region {r}", b.label))).collect::<Result<Vec<_>, _>>()?;
    if ix.is_empty() { return Err(format!("{:?}: no regions", b.label)) }
    Ok(ix)
}

fn regions_arg(b: &Band) -> Result<(), String> { regions(b).map(|_| ()) }

fn survivor_wound_share(c: &Ctx, b: &Band) -> Stat {
    #[allow(clippy::unnecessary_cast)]
    let reg: Vec<f64> = (0..9).map(|i| c.runs.iter().map(|r| r.survivor_wound_regions[i] as f64).sum()).collect();
    let tot: f64 = reg.iter().sum::<f64>();
    let ix = regions(b).unwrap_or_else(|e| super::fail(e));
    let (first, rest) = ix.split_first().expect("regions checked");
    per(rest.iter().fold(reg[*first], |s, &i| s + reg[i]), tot)
}
