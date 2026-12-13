//! Outcome and loss metrics over the runs of one scenario (the band's `scenario`): attacker
//! success, losses of each side and their ratio, and the raid measures (`Kind::Raid`).
use super::{Ctx, Fin, Metric, Scope, Stat};
use rb_sim::stats::Outcome;

pub const METRICS: &[Metric] = &[
    Metric { name: "attacker_wins", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![wins(c), n(c)]) },
    Metric { name: "attacker_fails", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::OneMinusRatio, vec![wins(c), n(c)]) },
    Metric { name: "defender_holds", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| {
        let holds = c.runs.iter().filter(|r| matches!(r.outcome, Outcome::DefenderHeld | Outcome::AttackerBroken)).count() as f64;
        Stat::new(Fin::Ratio, vec![holds, n(c)])
    } },
    Metric { name: "attacker_incapacitated", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![incap(c, c.att()), n(c)]) },
    Metric { name: "defender_incapacitated", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![incap(c, c.def()), n(c)]) },
    Metric { name: "attacker_defender_losses", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::MeansRatio, vec![incap(c, c.att()), incap(c, c.def()), n(c)]) },
    Metric { name: "defender_attacker_losses", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::MeansRatio, vec![incap(c, c.def()), incap(c, c.att()), n(c)]) },
    // raids (`Kind::Raid`): mean prisoners taken (defenders who gave themselves up), mean share
    // of the raiders incapacitated or taken, share of runs ending with the raiders back out
    Metric { name: "prisoners_taken", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.runs.iter().map(|r| r.sides[c.def()].surrendered as f64).sum::<f64>(), n(c)]) },
    Metric { name: "attacker_loss_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let ai = c.att(); Stat::new(Fin::Ratio, vec![c.runs.iter().map(|r| (r.sides[ai].incapacitated + r.sides[ai].surrendered) as f64 / r.sides[ai].strength.max(1) as f64).sum::<f64>(), n(c)]) } },
    // vehicles (docs/14): mean knocked out per run of the attacker's and the defender's, mean
    // share of all vehicles knocked out by infantry anti-tank weapons, mean crewmen incapacitated
    // per vehicle knocked out (both sides)
    Metric { name: "attacker_vehicles_lost", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let a = c.att(); Stat::new(Fin::Ratio, vec![c.sum(|r| r.vehicles.knocked_out[a] as f64), n(c)]) } },
    Metric { name: "defender_vehicles_lost", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let d = c.def(); Stat::new(Fin::Ratio, vec![c.sum(|r| r.vehicles.knocked_out[d] as f64), n(c)]) } },
    // the exchange: mean attacker vehicles lost over mean defender vehicles lost (ratio of means)
    Metric { name: "vehicle_exchange_ratio", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let (a, d) = (c.att(), c.def()); Stat::new(Fin::MeansRatio, vec![c.sum(|r| r.vehicles.knocked_out[a] as f64), c.sum(|r| r.vehicles.knocked_out[d] as f64), n(c)]) } },
    // range of the defender's gun rounds that went through an enemy vehicle's armour, pooled
    // over the runs: the median and the 10th / 90th percentiles, m (`VehicleSummary`)
    Metric { name: "defender_kill_range_p50", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| perforation_range(c, 0.5) },
    Metric { name: "defender_kill_range_p10", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| perforation_range(c, 0.1) },
    Metric { name: "defender_kill_range_p90", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| perforation_range(c, 0.9) },
    Metric { name: "vehicles_lost_to_infantry_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::RatioMax1, vec![c.sum(|r| (r.vehicles.ko_by[0][1] + r.vehicles.ko_by[1][1]) as f64), c.sum(|r| (r.vehicles.knocked_out[0] + r.vehicles.knocked_out[1]) as f64)]) },
    Metric { name: "crew_hit_per_vehicle_lost", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::RatioMax1, vec![c.sum(|r| (r.vehicles.crew_incapacitated[0] + r.vehicles.crew_incapacitated[1]) as f64), c.sum(|r| (r.vehicles.knocked_out[0] + r.vehicles.knocked_out[1]) as f64)]) },
    // field engineering (docs/20 §7): mean time of the first gap a man opened in wire (cutters
    // or Bangalore) and of the first lane cleared through mines, over the runs that had one; the
    // share of runs with such a gap; mean mines fired, men they incapacitated, men caught in
    // wire, lanes, vehicles stopped; the measured crossing (`crossing`): mean share of the side
    // past the line by the end, and mean time its `share` first was, over the runs it was
    Metric { name: "first_gap_s", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Mean, vec![c.sum(|r| r.eng.first_gap_s.unwrap_or(0.0)), c.sum(|r| r.eng.first_gap_s.is_some() as u8 as f64)]) },
    Metric { name: "first_lane_s", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Mean, vec![c.sum(|r| r.eng.first_lane_s.unwrap_or(0.0)), c.sum(|r| r.eng.first_lane_s.is_some() as u8 as f64)]) },
    Metric { name: "gaps_shelled", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.sum(|r| r.eng.gaps_shelled as f64), n(c)]) },
    Metric { name: "gap_opened", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.sum(|r| r.eng.first_gap_s.is_some() as u8 as f64), n(c)]) },
    Metric { name: "mines_fired", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.sum(|r| r.eng.mines_fired as f64), n(c)]) },
    // (`side` = "attacker" / "defender": the men of that side hit by mines; without it both sides,
    // as before. T5 2026-12-13, docs/38 §16: Merville's band counted the Germans falling back
    // through their own field. The three times above have no value (NaN) where no run had one,
    // not 0: a band could not be met by the absence of what it times.)
    Metric { name: "mine_casualties", scope: Scope::Scenario, oro_ph: false, args: Some(|b| match b.args.get("side").and_then(rb_data::Value::as_str) { None | Some("attacker") | Some("defender") => Ok(()), Some(x) => Err(format!("{:?}: side {x:?}: attacker or defender", b.label)) }), value: |c, b| {
        let s = match b.args.get("side").and_then(rb_data::Value::as_str) { Some("attacker") => Some(c.att()), Some("defender") => Some(c.def()), _ => None };
        Stat::new(Fin::Ratio, vec![c.sum(|r| s.map_or(r.eng.mine_casualties, |s| r.eng.mine_casualties_side[s]) as f64), n(c)])
    } },
    Metric { name: "caught_in_wire", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.sum(|r| r.eng.caught as f64), n(c)]) },
    Metric { name: "lanes_cleared", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.sum(|r| r.eng.lanes as f64), n(c)]) },
    Metric { name: "vehicles_mined", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.sum(|r| r.eng.vehicles_mined as f64), n(c)]) },
    Metric { name: "crossed_share", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| { let a = c.att(); Stat::new(Fin::Ratio, vec![c.sum(|r| r.eng.crossed as f64 / r.sides[a].strength.max(1) as f64), n(c)]) } },
    Metric { name: "crossed_s", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Mean, vec![c.sum(|r| r.eng.half_crossed_s.unwrap_or(0.0)), c.sum(|r| r.eng.half_crossed_s.is_some() as u8 as f64)]) },
    Metric { name: "attacker_withdrew", scope: Scope::Scenario, oro_ph: false, args: None, value: |c, _| Stat::new(Fin::Ratio, vec![c.runs.iter().filter(|r| r.outcome == Outcome::Withdrew).count() as f64, n(c)]) },
];

/// Quantile `p` of the ranges at which the defender's gun rounds went through enemy armour.
fn perforation_range(c: &Ctx, p: f64) -> Stat {
    let d = c.def();
    let ranges = c.runs.iter().flat_map(|r| r.vehicles.gun_perforation_ranges[d].iter().copied()).filter(|x| x.is_finite()).collect();
    Stat { fin: Fin::Quantile, sums: ranges, consts: vec![p] }
}

/// The number of runs.
fn n(c: &Ctx) -> f64 { c.runs.len() as f64 }

/// Runs the attacker took the objective or broke the defender.
fn wins(c: &Ctx) -> f64 { c.runs.iter().filter(|r| matches!(r.outcome, Outcome::AttackerTookObjective | Outcome::DefenderBroken)).count() as f64 }

/// Men incapacitated of side index `s`, over the runs.
fn incap(c: &Ctx, s: usize) -> f64 { c.runs.iter().map(|r| r.sides[s].incapacitated as f64).sum::<f64>() }

/// Share of runs the attacker took the objective or broke the defender.
pub(super) fn attacker_wins(c: &Ctx) -> f64 { wins(c) / n(c) }

/// Mean men incapacitated of side index `s`.
pub(super) fn incapacitated(c: &Ctx, s: usize) -> f64 { incap(c, s) / n(c) }
