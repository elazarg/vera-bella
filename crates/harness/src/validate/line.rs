//! Fights of formed bodies (rb-sim `linefight`, docs/07 §7 N1), over the runs of one scenario:
//! share of runs the attacker breaks, share with a sustained melee, mean volleys of the
//! defender before the break, mean range of the first volley, mean gap at the break (runs that
//! break), killed-and-wounded share of each side, their ratio (attacker : defender, over all
//! runs); share of runs the defender breaks and the mean time he does (runs that break: an
//! attack through a defended wood, Hougoumont). The breaks have no value (NaN) where no run kept a
//! line log (no black powder in the pack: `side_broke` reads a side's break in any era).
use super::{Ctx, Fin, Metric, Scope, Stat};
use rb_sim::linefight::LineMeasures;

pub const METRICS: &[Metric] = &[
    Metric { name: "attacker_breaks", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { if unseen(c) { return none() } let ms = measures(c); share(ms.iter().filter(|x| x.break_m.is_some()).count(), &ms) } },
    Metric { name: "defender_breaks", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { if unseen(c) { return none() } let ms = def_breaks(c); Stat::new(Fin::RatioMax1, vec![ms.iter().filter(|x| x.is_some()).count() as f64, ms.len() as f64]) } },
    Metric { name: "defender_break_s", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| mean(def_breaks(c).into_iter().flatten().collect()) },
    Metric { name: "melee_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let ms = measures(c); share(ms.iter().filter(|x| x.melee).count(), &ms) } },
    Metric { name: "volleys_before_break", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| mean(measures(c).iter().map(|x| x.volleys as f64).collect()) },
    Metric { name: "first_volley_m", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| mean(measures(c).iter().filter_map(|x| x.first_volley_m).collect()) },
    Metric { name: "break_gap_m", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| mean(measures(c).iter().filter_map(|x| x.break_m).collect()) },
    Metric { name: "defender_kw_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let d = c.def(); mean(measures(c).iter().map(|x| x.kw[d]).collect()) } },
    Metric { name: "attacker_kw_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let a = c.att(); mean(measures(c).iter().map(|x| x.kw[a]).collect()) } },
    Metric { name: "kw_loss_ratio", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let kw = |s: usize| c.runs.iter().map(|r| (r.sides[s].killed + r.sides[s].wounded) as f64).sum::<f64>();
        Stat::new(Fin::RatioMax1, vec![kw(c.att()), kw(c.def())])
    } },
];

/// No run of the scenario has a line log: the kernel keeps one only where formed bodies fire
/// black powder (rb-sim `kernel::musket::line_probe`), so the breaks of open-order or modern
/// sides are never in it and would read 0 by construction. Such a band has no value (NaN, docs/38
/// §15.4): use `side_broke` (any era, from the run's record).
fn unseen(c: &Ctx) -> bool { c.runs.iter().all(|r| r.stats.line.samples.is_empty()) }
fn none() -> Stat { Stat::new(Fin::Mean, vec![0.0, 0.0]) }

fn measures(c: &Ctx) -> Vec<LineMeasures> { c.runs.iter().map(|r| rb_sim::linefight::measures(r, c.attacker)).collect() }
/// When the defender broke in each run (`LineLog::break_at`), s.
fn def_breaks(c: &Ctx) -> Vec<Option<f64>> {
    let d = c.def();
    c.runs.iter().map(|r| r.stats.line.break_at(rb_core::Side(d as u8), r.sides[d].strength, |_| 0).map(|b| b.0)).collect()
}
/// `k` of the runs `ms` (0 of none).
fn share(k: usize, ms: &[LineMeasures]) -> Stat { Stat::new(Fin::RatioMax1, vec![k as f64, ms.len() as f64]) }
/// The mean of `v` (NaN when empty), as its sum and count.
fn mean(v: Vec<f64>) -> Stat { Stat::new(Fin::Mean, vec![v.iter().sum::<f64>(), v.len() as f64]) }
