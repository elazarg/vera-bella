//! Fights of formed bodies (rb-sim `linefight`, docs/07 §7 N1), over the runs of one scenario:
//! share of runs the attacker breaks, share with a sustained melee, mean volleys of the
//! defender before the break, mean range of the first volley, mean gap at the break (runs that
//! break), killed-and-wounded share of each side, their ratio (attacker : defender, over all
//! runs).
use super::{Ctx, Metric, Scope};
use rb_sim::linefight::LineMeasures;

pub const METRICS: &[Metric] = &[
    Metric { name: "attacker_breaks", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let ms = measures(c); ms.iter().filter(|x| x.break_m.is_some()).count() as f64 / n(&ms) } },
    Metric { name: "melee_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let ms = measures(c); ms.iter().filter(|x| x.melee).count() as f64 / n(&ms) } },
    Metric { name: "volleys_before_break", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| mean(measures(c).iter().map(|x| x.volleys as f64).collect()) },
    Metric { name: "first_volley_m", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| mean(measures(c).iter().filter_map(|x| x.first_volley_m).collect()) },
    Metric { name: "break_gap_m", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| mean(measures(c).iter().filter_map(|x| x.break_m).collect()) },
    Metric { name: "defender_kw_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let d = c.def(); mean(measures(c).iter().map(|x| x.kw[d]).collect()) } },
    Metric { name: "attacker_kw_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let a = c.att(); mean(measures(c).iter().map(|x| x.kw[a]).collect()) } },
    Metric { name: "kw_loss_ratio", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let kw = |s: usize| c.runs.iter().map(|r| (r.sides[s].killed + r.sides[s].wounded) as f64).sum::<f64>();
        kw(c.att()) / kw(c.def()).max(1.0)
    } },
];

fn measures(c: &Ctx) -> Vec<LineMeasures> { c.runs.iter().map(|r| rb_sim::linefight::measures(r, c.attacker)).collect() }
fn n(ms: &[LineMeasures]) -> f64 { ms.len().max(1) as f64 }
fn mean(v: Vec<f64>) -> f64 { if v.is_empty() { f64::NAN } else { v.iter().sum::<f64>() / v.len() as f64 } }
