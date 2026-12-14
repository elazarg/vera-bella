//! General measures read from a run's record (rb-sim `stats::record`, docs/38 §13): the events
//! a band selects by arguments, and the men's places and states through the run. A new
//! encounter's author writes a band from these in TOML; none of them names a battle.
//!
//! A *selection* (the band's own keys, or an inline table under `since`, `after`, `before`, `at`
//! or `per`) picks marks: `event` (shot, hit, wounded, casualty, killed, surrendered, pinned,
//! shaken, routed, falling_back, steady, detected, gun_shot, vehicle_hit, perforated,
//! knocked_out, burst, boarded, dismounted, note (with `text`: any of these strings in a log
//! note), said (a message sent; `text` against its summary, e.g. a word of command's code),
//! gap (a gap opened in wire; `text` how: "cutters", "bangalore", "shell", "tracks"; no side or man),
//! contact: the first shot, gun round or hit of either
//! side), and optionally `side` (attacker, defender, any: the side that does it, or to whom it
//! happens), `class` (weapon class of the shot or of the shooter's last shot: rifle, carbine,
//! smg, lmg, gpmg, pistol, grenade, antitank, cannon), `cause` (bullet, shell, gun, explosive,
//! blade, blunt, burn), `own` (true: own side's fire only; false: the enemy's), `round` (round
//! names), `platform` (platform type names), `target` (true: range targets and guns only;
//! false: vehicles only), `lost` (a vehicle hit on a vehicle knocked out then or later),
//! `infantry` (a round fired by an infantry weapon), `unit` (a unit's name and everything
//! under it; a trailing `*` matches a prefix), `billet` (e.g. ["PlatoonLeader",
//! "PlatoonSergeant"]: the man the mark names as its doer or the one it happens to; `role` is the
//! band's own key), a place (`near` = a point and `within_m`, or
//! `area` = [x0, y0, x1, y1]), a range (`range_min_m` <= the mark's own range < `range_max_m`:
//! a shot's to its aim point, a hit's, a sight's; marks without one are left out when either is
//! given), a shot's sight (`sight_min_m` <= the range the shooter's sight was set to <
//! `sight_max_m`: shots with no sight kept are left out when either is given; rb-sim
//! `Stats::shot_sight`, docs/31 §13), and a window (`after`, `before`: times). A *point* is [x, y] in
//! map metres, the name of a `[points]` entry of the scenario, or "objective". A *time* is a
//! number of seconds, "start", "end", "end_met" (when the run's end rule was first met: the
//! run went on `run_on_s` after it, docs/11 §4; none if no rule was met), or a selection with
//! `n` (the n-th mark, default 1) or `which = "last"`, or one of the derived times below.
//!
//! Derived times: `event = "condition"` (the first sample at which a side's or unit's men in a
//! `state`, in a place, or moved more than `moved_m` from where they began, are at least or at
//! most a count or share: `count_at_least`, `count_at_most`, `share_at_least`, `share_at_most`);
//! `event = "stall_start"` / `"stall_end"` (a stall: an interval of at least `min_s` (120 s)
//! after `after` (default: contact) in which the side's front got no more than `advance_m`
//! (25 m) nearer `to` (a point, or "enemy", the default); `stall = "first"` or "longest"
//! (default); its end is the sample at which the front got nearer than that).
//! A condition (and `share_at`) with `platform = true` (or platform type names) counts the side's
//! platforms instead of its men (range targets and guns left out), in `state` "able" (not knocked
//! out), "out" or "any": e.g. the vehicles that came within 100 m of a bridge after the first was
//! knocked out (the record's track samples each platform's place, rb-sim `stats::record::Track`).
//!
//! The metrics:
//! - `event_time` (selection, `n` or `which = "last"` or `share_of_side` (the time the distinct
//!   men selected reach that share of the side), `since` (a time: the value is the difference),
//!   `missing` = "drop" (default: runs without it are left out) or "end"): seconds, mean over runs.
//! - `event_share` (as `event_time`): share of runs in which the time exists; `given` (a time):
//!   of the runs in which that one exists (a share conditioned on another event of the run).
//! - `event_count` (selection, `distinct` (count men, not marks), `weight = "rounds"`, `per` =
//!   "run" (default), "man" (per man of the side's strength) or a selection (the ratio of the
//!   two counts, pooled), `peak_window_s` (the highest count in any window that long, per run)):
//!   mean; `missing = "drop"`: runs in which a time of the window (`after`, `before`) does not
//!   exist are left out (default: they count nothing), e.g. the losses of a side after the end
//!   rule was met, the pursuit (`event = "casualty"`, `side`, `after = "end_met"`,
//!   `missing = "drop"`, docs/38 §15.4). Also over every scenario of a pack (a band without `scenario`: the pack's battles and
//!   vignettes pooled, drills left out), with no `side` (the attacker differs between
//!   scenarios) and no named point: e.g. the share of rifle and LMG rounds fired under 183 m.
//! - `event_value` (selection, `value` = "range" (default: the mark's own range), "gap_enemy" or
//!   "gap_own" (from the mark's place to the nearest able man of the other or the same side at
//!   that time), "time"; `stat` = "q" with `q` (pooled), "first" (the run's first), "mean"
//!   (pooled), "min", "max" (the run's, mean over runs)).
//! - `distance_m` (`side`, `unit`, `to` (a point or "enemy"), `front_q` (0.1: the side's front is
//!   that quantile of its able men's distances; 0 the nearest man), and `at` (a time) or `over` =
//!   "min" | "max" | "mean" between `after` and `before`): metres, mean over runs.
//! - `displacement_m` (`side`, `unit`, `after` (a time, required), `window_s` (60), `toward`
//!   (a point or "enemy"), `direction` = "back" (default) or "forward", `front_q` (0.1)): the
//!   most the side's front moved back (or forward) along the line toward the enemy within the
//!   window, by the men able at `after`, m, mean over runs.
//! - `share_at` (`side`, `unit`, `state` = able (default), present, standing, kneeling, prone,
//!   pinned, shaken, routed, falling_back, casualty, surrendered, any; a place; `moved_m`; `at` (a
//!   time, default "end"); `out` is not able: a casualty, taken or routed): share of the side's (unit's) men, mean over runs.
//! - `units_lost` (`side`, `under` (a unit), `at` (default "end"), `share`): units of the side
//!   with men and no sub-units whose men are all casualties, taken or routed; count (or share
//!   with `share = true`), mean over runs.
//! - `outcome_share` (`outcome`: one or a list of attacker_took_objective, defender_held,
//!   attacker_broken, defender_broken, time_limit, withdrew): share of runs ending so.
//! - `side_broke` (`side`, `share` (0.5)): share of runs in which the side broke: the run's
//!   outcome says so, or at some sample at least `share` of its men were routed or taken (close
//!   or open order: the general form of `attacker_breaks` and `defender_breaks`).
//! - `stall_s` (the stall's keys: `side`, `unit`, `to`, `front_q`, `advance_m`, `min_s`,
//!   `stall`, `after`, `before`): the stall's length, s (to the end of the run if the front never
//!   got nearer), mean over the runs with one.
use super::{Ctx, Fin, Metric, Scope, Stat};
use rb_core::V2;
use rb_data::bands::Band;
use rb_data::{Table, Value};
use rb_sim::stats::record::{Kind, Mark, Record, Track, CAUSES, CLASSES, NONE, ST_ABLE, ST_CASUALTY, ST_NERVE, ST_OUT, ST_POSTURE_SHIFT, ST_WAITING};
use rb_sim::stats::RunSummary;

pub const METRICS: &[Metric] = &[
    Metric { name: "event_time", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, time_spec(&b.args, true).map(|_| ()))), value: |c, b| {
        let (ts, since, missing) = time_spec(b.args, true).unwrap_or_else(|e| super::fail(e));
        let v: Vec<f64> = c.runs.iter().filter_map(|r| {
            let e = Env::new(c, b, r);
            let t = e.time(&ts).or_else(|| missing.then_some(r.duration_s))?;
            match &since { None => Some(t), Some(s) => Some(t - e.time(s)?) }
        }).collect();
        mean(v)
    } },
    Metric { name: "event_share", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, time_spec(&b.args, true).and_then(|_| given(b.args)).map(|_| ()))), value: |c, b| {
        let (ts, since, _) = time_spec(b.args, true).unwrap_or_else(|e| super::fail(e));
        // (`given`: only the runs in which that time exists count, docs/38 §15.4)
        let given = given(b.args).unwrap_or_else(|e| super::fail(e));
        let runs: Vec<_> = c.runs.iter().filter(|r| given.as_ref().is_none_or(|g| Env::new(c, b, r).time(g).is_some())).collect();
        let k = runs.iter().filter(|r| { let e = Env::new(c, b, r); e.time(&ts).is_some() && since.as_ref().is_none_or(|s| e.time(s).is_some()) }).count();
        Stat::new(Fin::Mean, vec![k as f64, runs.len() as f64])
    } },
    Metric { name: "event_count", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, count_args(b.args))), value: event_count },
    // (the same over every scenario of the pack: no side, no named point, docs/38 §14)
    Metric { name: "event_count", scope: Scope::All, oro_ph: false, args: Some(|b| check(b, count_args(b.args).and_then(|_| pack_wide(b.args)))), value: event_count },
    Metric { name: "event_value", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, value_args(b.args))), value: |c, b| {
        let sel = Sel::parse(b.args).unwrap_or_else(|e| super::fail(e));
        let what = b.args.get("value").and_then(Value::as_str).unwrap_or("range");
        let stat = b.args.get("stat").and_then(Value::as_str).unwrap_or("q");
        let per_run: Vec<Vec<f64>> = c.runs.iter().map(|r| { let e = Env::new(c, b, r); e.select(&sel).iter().filter_map(|m| e.value(m, what)).collect() }).collect();
        match stat {
            "q" => Stat { fin: Fin::Quantile, sums: per_run.into_iter().flatten().filter(|x| x.is_finite()).collect(), consts: vec![num(b.args, "q").unwrap_or(0.5)] },
            "first" => mean(per_run.iter().filter_map(|v| v.first().copied()).collect()),
            "mean" => mean(per_run.into_iter().flatten().collect()),
            "min" => mean(per_run.iter().filter(|v| !v.is_empty()).map(|v| v.iter().copied().fold(f64::INFINITY, f64::min)).collect()),
            _ => mean(per_run.iter().filter(|v| !v.is_empty()).map(|v| v.iter().copied().fold(f64::NEG_INFINITY, f64::max)).collect()),
        }
    } },
    Metric { name: "distance_m", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, distance_args(b.args))), value: |c, b| {
        let a = b.args;
        let (side, unit) = (side_of(a).unwrap_or(SideSel::Any), a.get("unit").and_then(Value::as_str));
        let to = target(a, "to").unwrap_or(Target::Enemy);
        let q = num(a, "front_q").unwrap_or(0.1);
        mean(c.runs.iter().filter_map(|r| {
            let e = Env::new(c, b, r);
            let s = e.side_ix(&side)?;
            if let Some(at) = a.get("at") { let t = e.time(&TimeRef::parse(at).ok()?)?; let k = e.r.rec.track.at_or_before(t)?; return e.front(k, s, unit, &to, q) }
            let (t0, t1) = e.window(a);
            let ds: Vec<f64> = e.samples(t0, t1).filter_map(|k| e.front(k, s, unit, &to, q)).collect();
            if ds.is_empty() { return None }
            Some(match a.get("over").and_then(Value::as_str).unwrap_or("min") { "max" => ds.iter().copied().fold(f64::NEG_INFINITY, f64::max), "mean" => ds.iter().sum::<f64>() / ds.len() as f64, _ => ds.iter().copied().fold(f64::INFINITY, f64::min) })
        }).collect())
    } },
    Metric { name: "displacement_m", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, displacement_args(b.args))), value: |c, b| {
        let a = b.args;
        let (side, unit) = (side_of(a).unwrap_or(SideSel::Any), a.get("unit").and_then(Value::as_str));
        let after = TimeRef::parse(a.get("after").unwrap_or(&Value::Str("start".into()))).unwrap_or_else(|e| super::fail(e));
        let toward = target(a, "toward").unwrap_or(Target::Enemy);
        let (q, win) = (num(a, "front_q").unwrap_or(0.1), num(a, "window_s").unwrap_or(60.0));
        let forward = a.get("direction").and_then(Value::as_str) == Some("forward");
        mean(c.runs.iter().filter_map(|r| { let e = Env::new(c, b, r); let s = e.side_ix(&side)?; let t = e.time(&after)?; e.displacement(s, unit, t, win, &toward, q, forward) }).collect())
    } },
    Metric { name: "share_at", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, share_args(b.args))), value: |c, b| {
        let a = b.args;
        let cond = Cond::parse(a).unwrap_or_else(|e| super::fail(e));
        let at = TimeRef::parse(a.get("at").unwrap_or(&Value::Str("end".into()))).unwrap_or_else(|e| super::fail(e));
        mean(c.runs.iter().filter_map(|r| { let e = Env::new(c, b, r); let t = e.time(&at)?; let k = e.r.rec.track.at_or_before(t)?; let (n, of) = e.cond_count(&cond, k)?; Some(n as f64 / of.max(1) as f64) }).collect())
    } },
    Metric { name: "units_lost", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, units_args(b.args))), value: |c, b| {
        let a = b.args;
        let side = side_of(a).unwrap_or(SideSel::Any);
        let at = TimeRef::parse(a.get("at").unwrap_or(&Value::Str("end".into()))).unwrap_or_else(|e| super::fail(e));
        let share = flag(a, "share");
        mean(c.runs.iter().filter_map(|r| { let e = Env::new(c, b, r); let s = e.side_ix(&side)?; let k = e.r.rec.track.at_or_before(e.time(&at)?)?; let (lost, of) = e.units_lost(s, a.get("under").and_then(Value::as_str), k); Some(if share { lost as f64 / of.max(1) as f64 } else { lost as f64 }) }).collect())
    } },
    Metric { name: "outcome_share", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, outcomes(b.args).map(|_| ()))), value: |c, b| {
        let want = outcomes(b.args).unwrap_or_else(|e| super::fail(e));
        let k = c.runs.iter().filter(|r| want.iter().any(|w| OUTCOMES.iter().any(|o| o.0 == w && o.1 == r.outcome))).count();
        Stat::new(Fin::Mean, vec![k as f64, c.runs.len() as f64])
    } },
    Metric { name: "side_broke", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, side_of(b.args).and_then(|s| if s == SideSel::Any { Err("side: attacker or defender".into()) } else { Ok(()) }))), value: |c, b| {
        let side = side_of(b.args).unwrap_or(SideSel::Def);
        let x = num(b.args, "share").unwrap_or(0.5);
        let k = c.runs.iter().filter(|r| {
            let e = Env::new(c, b, r);
            let Some(s) = e.side_ix(&side) else { return false };
            let by_outcome = matches!((r.outcome, s == c.att()), (rb_sim::stats::Outcome::AttackerBroken, true) | (rb_sim::stats::Outcome::DefenderBroken, false));
            let tr = &r.rec.track;
            let of = r.rec.person_side.iter().filter(|&&x| x as usize == s).count().max(1) as f64;
            let by_men = (0..tr.samples()).any(|k| (0..tr.n).filter(|&i| r.rec.person_side.get(i).is_some_and(|&x| x as usize == s) && { let st = tr.state(k, i); st & ST_NERVE == 3 || st & ST_OUT != 0 }).count() as f64 >= x * of);
            by_outcome || by_men
        }).count();
        Stat::new(Fin::Mean, vec![k as f64, c.runs.len() as f64])
    } },
    Metric { name: "stall_s", scope: Scope::Scenario, oro_ph: false, args: Some(|b| check(b, Stall::parse(b.args).map(|_| ()))), value: |c, b| {
        let st = Stall::parse(b.args).unwrap_or_else(|e| super::fail(e));
        mean(c.runs.iter().filter_map(|r| { let e = Env::new(c, b, r); let (t0, t1) = e.stall(&st)?; Some(t1.unwrap_or(r.duration_s) - t0) }).collect())
    } },
];

/// The run outcomes `outcome_share` names (rb-sim `stats::Outcome`).
const OUTCOMES: &[(&str, rb_sim::stats::Outcome)] = &[("attacker_took_objective", rb_sim::stats::Outcome::AttackerTookObjective), ("defender_held", rb_sim::stats::Outcome::DefenderHeld),
    ("attacker_broken", rb_sim::stats::Outcome::AttackerBroken), ("defender_broken", rb_sim::stats::Outcome::DefenderBroken), ("time_limit", rb_sim::stats::Outcome::TimeLimit), ("withdrew", rb_sim::stats::Outcome::Withdrew), ("inactive", rb_sim::stats::Outcome::Inactive)];

/// `event_count` (see the module's doc): over one scenario's runs, or every scenario's.
fn event_count(c: &Ctx, b: &Band) -> Stat {
    let sel = Sel::parse(b.args).unwrap_or_else(|e| super::fail(e));
    let distinct = flag(b.args, "distinct");
    let rounds = b.args.get("weight").and_then(Value::as_str) == Some("rounds");
    let window = num(b.args, "peak_window_s");
    let drop = b.args.get("missing").and_then(Value::as_str) == Some("drop");
    let (mut num, mut den) = (0.0, 0.0);
    for r in c.runs {
        let e = Env::new(c, b, r);
        if drop && [&sel.after, &sel.before].into_iter().flatten().any(|t| e.time(t).is_none()) { continue }
        if let Some(w) = window {
            num += peak(&e.select(&sel), w);
            den += 1.0;
            continue
        }
        num += count(&e.select(&sel), distinct, rounds);
        den += match b.args.get("per") {
            Some(Value::Table(t)) => { let s2 = Sel::parse(t).unwrap_or_else(|e| super::fail(e)); count(&e.select(&s2), flag(t, "distinct"), t.get("weight").and_then(Value::as_str) == Some("rounds")) }
            Some(Value::Str(s)) if s == "man" => e.strength(&sel.side, sel.unit.as_deref()) as f64,
            _ => 1.0,
        };
    }
    Stat::new(Fin::Mean, vec![num, den])
}

/// One seed of a track-based band. Ratios carry both counts even when the
/// individual ratio is undefined. Quantile samples stay in the pooled #stat.
pub(super) fn evidence(c: &Ctx, b: &Band, scenario: &str, r: &RunSummary, st: &Stat) -> String {
    use crate::export::json_str;
    let value = st.value();
    let status = match b.metric {
        "event_time" => {
            let (ts, since, _) = time_spec(b.args, true).expect("checked time");
            let e = Env::new(c, b, r);
            if since.is_some_and(|s| e.time(&s).is_none()) { "missing_reference" }
            else if e.time(&ts).is_some() { "observed" }
            else if value.is_finite() { "used_end" }
            else { "event_absent" }
        }
        "event_share" if !value.is_finite() => "ineligible",
        "event_count" if !value.is_finite() => {
            let sel = Sel::parse(b.args).expect("checked selection");
            let e = Env::new(c, b, r);
            if b.args.get("missing").is_some() && [&sel.after, &sel.before].into_iter().flatten().any(|t| e.time(t).is_none()) {
                "missing_window"
            } else { "zero_denominator" }
        }
        _ if !value.is_finite() => "no_observation",
        _ => "observed",
    };
    let counts = match st.fin {
        Fin::Mean => format!("\"numerator\":{},\"denominator\":{}", st.sums[0], st.sums[1]),
        Fin::Quantile => format!("\"observations\":{}", st.sums.len()),
        _ => unreachable!("event metric"),
    };
    let value = if value.is_finite() { value.to_string() } else { "null".into() };
    format!("{{\"scenario\":{},\"seed\":{},\"value\":{value},\"status\":\"{status}\",{counts}}}", json_str(scenario), r.seed)
}

/// A pack-wide band's selection: no side (each scenario has its own attacker) and no point by
/// name (each scenario has its own `[points]`), in the band and in its `per`.
fn pack_wide(t: &Table) -> Result<(), String> {
    let one = |t: &Table| -> Result<(), String> {
        if side_of(t)? != SideSel::Any { return Err("over every scenario a band cannot name a side (the attacker differs between scenarios): give a scenario".into()) }
        if matches!(t.get("near"), Some(Value::Str(_))) { return Err("over every scenario a point must be [x, y], not a name".into()) }
        Ok(())
    };
    one(t)?;
    if let Some(Value::Table(p)) = t.get("per") { one(p)?; }
    Ok(())
}

fn outcomes(t: &Table) -> Result<Vec<String>, String> {
    let v = strings(t, "outcome")?;
    if v.is_empty() { return Err(format!("outcome: one or more of {}", OUTCOMES.iter().map(|o| o.0).collect::<Vec<_>>().join(", "))) }
    for w in &v { if !OUTCOMES.iter().any(|o| o.0 == w) { return Err(format!("outcome {w:?} is not one of {}", OUTCOMES.iter().map(|o| o.0).collect::<Vec<_>>().join(", "))) } }
    Ok(v)
}

fn check(b: &Band, r: Result<(), String>) -> Result<(), String> { r.map_err(|e| format!("{:?}: {e}", b.label)) }

fn mean(v: Vec<f64>) -> Stat { let v: Vec<f64> = v.into_iter().filter(|x| x.is_finite()).collect(); Stat::new(Fin::Mean, vec![v.iter().sum::<f64>(), v.len() as f64]) }

fn num(t: &Table, k: &str) -> Option<f64> { t.get(k).and_then(Value::f64) }
fn flag(t: &Table, k: &str) -> bool { t.get(k).and_then(Value::as_bool).unwrap_or(false) }

/// The strings of a key given as one string or a list of them.
fn strings(t: &Table, k: &str) -> Result<Vec<String>, String> {
    match t.get(k) {
        None => Ok(vec![]),
        Some(Value::Str(s)) => Ok(vec![s.clone()]),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_str().map(str::to_string).ok_or_else(|| format!("{k}: expected strings"))).collect(),
        Some(_) => Err(format!("{k}: expected a string or a list of strings")),
    }
}

fn codes(t: &Table, k: &str, names: &[&str]) -> Result<Vec<u8>, String> {
    strings(t, k)?.iter().map(|s| names.iter().position(|n| n == s).map(|i| i as u8).ok_or_else(|| format!("{k}: {s:?} is not one of {}", names.join(", ")))).collect()
}

#[derive(Clone, Debug, PartialEq)]
enum SideSel { Any, Att, Def }

fn side_of(t: &Table) -> Result<SideSel, String> {
    match t.get("side").map(|v| v.as_str()) {
        None | Some(Some("any")) => Ok(SideSel::Any),
        Some(Some("attacker")) => Ok(SideSel::Att),
        Some(Some("defender")) => Ok(SideSel::Def),
        _ => Err("side must be \"attacker\", \"defender\" or \"any\"".into()),
    }
}

/// A point of the scenario, or the nearest able enemy.
#[derive(Clone, Debug)]
enum Target { Point(Pt), Enemy }
#[derive(Clone, Debug)]
enum Pt { Xy(V2), Named(String) }

fn point(v: &Value) -> Result<Pt, String> {
    match v {
        Value::Str(s) => Ok(Pt::Named(s.clone())),
        Value::Array(a) if a.len() == 2 => {
            let f = |x: &Value| x.f64().ok_or_else(|| "a point is [x, y] in metres or a name".to_string());
            Ok(Pt::Xy(V2::new(f(&a[0])?, f(&a[1])?)))
        }
        _ => Err("a point is [x, y] in metres or a name".into()),
    }
}

fn target(t: &Table, k: &str) -> Option<Target> {
    match t.get(k)? { Value::Str(s) if s == "enemy" => Some(Target::Enemy), v => point(v).ok().map(Target::Point) }
}

#[derive(Clone, Debug)]
enum Place { Near(Pt, f64), Area([f64; 4]) }

fn place(t: &Table) -> Result<Option<Place>, String> {
    if let Some(v) = t.get("near") {
        let r = num(t, "within_m").ok_or("near needs within_m")?;
        return Ok(Some(Place::Near(point(v)?, r)))
    }
    if let Some(v) = t.get("area") {
        let a: Vec<f64> = v.as_array().ok_or("area is [x0, y0, x1, y1]")?.iter().filter_map(Value::f64).collect();
        if a.len() != 4 { return Err("area is [x0, y0, x1, y1]".into()) }
        return Ok(Some(Place::Area([a[0].min(a[2]), a[1].min(a[3]), a[0].max(a[2]), a[1].max(a[3])])))
    }
    Ok(None)
}

/// A time (see the module's doc).
#[derive(Clone, Debug)]
enum TimeRef { At(f64), Start, End, EndMet, Marks(Box<Sel>, Pick), Cond(Box<Cond>), StallStart(Box<Stall>), StallEnd(Box<Stall>) }
#[derive(Clone, Debug)]
enum Pick { Nth(usize), Last, ShareOfSide(f64) }

impl TimeRef {
    fn parse(v: &Value) -> Result<TimeRef, String> {
        match v {
            Value::Num(_) => v.f64().map(TimeRef::At).ok_or_else(|| "a time in seconds must be a number".to_string()),
            Value::Str(s) if s == "start" => Ok(TimeRef::Start),
            Value::Str(s) if s == "end" => Ok(TimeRef::End),
            Value::Str(s) if s == "end_met" => Ok(TimeRef::EndMet),
            Value::Table(t) => TimeRef::of_table(t),
            _ => Err("a time is seconds, \"start\", \"end\", \"end_met\" or an inline table naming an event".into()),
        }
    }
    fn of_table(t: &Table) -> Result<TimeRef, String> {
        match t.get("event").and_then(Value::as_str) {
            Some("condition") => Ok(TimeRef::Cond(Box::new(Cond::parse(t)?))),
            Some("stall_start") => Ok(TimeRef::StallStart(Box::new(Stall::parse(t)?))),
            Some("stall_end") => Ok(TimeRef::StallEnd(Box::new(Stall::parse(t)?))),
            _ => {
                let pick = if let Some(s) = num(t, "share_of_side") { Pick::ShareOfSide(s) }
                    else if t.get("which").and_then(Value::as_str) == Some("last") { Pick::Last }
                    else { let n = num(t, "n").unwrap_or(1.0); if n < 1.0 { return Err("n counts from 1".into()) } Pick::Nth(n as usize) };
                Ok(TimeRef::Marks(Box::new(Sel::parse(t)?), pick))
            }
        }
    }
}

/// `event_time`'s time, its `since` and whether a missing time is the run's end.
/// `event_share`'s `given`: a time; runs without it are left out of the share.
fn given(t: &Table) -> Result<Option<TimeRef>, String> { t.get("given").map(TimeRef::parse).transpose() }

fn time_spec(t: &Table, _top: bool) -> Result<(TimeRef, Option<TimeRef>, bool), String> {
    let ts = TimeRef::of_table(t)?;
    let since = t.get("since").map(TimeRef::parse).transpose()?;
    let missing = match t.get("missing").and_then(Value::as_str) { None | Some("drop") => false, Some("end") => true, Some(m) => return Err(format!("missing {m:?}: \"drop\" or \"end\"")) };
    Ok((ts, since, missing))
}

/// A selection of marks.
#[derive(Clone, Debug)]
struct Sel {
    kinds: Vec<Kind>,
    /// Nerve states (codes) for `Kind::Nerve`; perforated only for `perforated`.
    nerve: Vec<u16>,
    perforated: bool,
    side: SideSel,
    classes: Vec<u8>,
    causes: Vec<u8>,
    own: Option<bool>,
    rounds: Vec<String>,
    platforms: Vec<String>,
    target: Option<bool>,
    lost: Option<bool>,
    infantry: Option<bool>,
    unit: Option<String>,
    /// Billets (rb-core `Billet as u8`) of the man the mark names (`who`).
    roles: Vec<u8>,
    /// For notes: any of these texts as a part of the note.
    text: Vec<String>,
    place: Option<Place>,
    /// The mark's own range, m: at least the first, under the second.
    range: Option<(f64, f64)>,
    /// A shot's sight setting, m: at least the first, under the second.
    sight: Option<(f64, f64)>,
    after: Option<Box<TimeRef>>,
    before: Option<Box<TimeRef>>,
}

const EVENTS: &[&str] = &["shot", "hit", "wounded", "casualty", "killed", "surrendered", "pinned", "shaken", "routed", "falling_back", "steady", "detected", "gun_shot", "vehicle_hit", "perforated", "knocked_out", "burst", "boarded", "dismounted", "carried", "note", "said", "gap", "contact", "condition", "stall_start", "stall_end"];

impl Sel {
    fn parse(t: &Table) -> Result<Sel, String> {
        let ev = t.get("event").and_then(Value::as_str).ok_or_else(|| format!("event must be one of {}", EVENTS.join(", ")))?;
        let (kinds, nerve): (Vec<Kind>, Vec<u16>) = match ev {
            "shot" => (vec![Kind::Shot], vec![]), "hit" => (vec![Kind::Hit], vec![]), "wounded" => (vec![Kind::Wounded], vec![]),
            "casualty" => (vec![Kind::Casualty], vec![]), "killed" => (vec![Kind::Killed], vec![]), "surrendered" => (vec![Kind::Surrendered], vec![]),
            "steady" => (vec![Kind::Nerve], vec![0]), "pinned" => (vec![Kind::Nerve], vec![1]), "shaken" => (vec![Kind::Nerve], vec![2]),
            "routed" => (vec![Kind::Nerve], vec![3]), "falling_back" => (vec![Kind::Nerve], vec![4]),
            "detected" => (vec![Kind::Detected], vec![]), "gun_shot" => (vec![Kind::GunShot], vec![]),
            "vehicle_hit" | "perforated" => (vec![Kind::VehicleHit], vec![]), "knocked_out" => (vec![Kind::KnockedOut], vec![]),
            "burst" => (vec![Kind::Burst], vec![]), "boarded" => (vec![Kind::Boarded], vec![]), "dismounted" => (vec![Kind::Dismounted], vec![]), "carried" => (vec![Kind::Carried], vec![]),
            "note" => (vec![Kind::Note], vec![]), "said" => (vec![Kind::Said], vec![]), "gap" => (vec![Kind::Gap], vec![]),
            "contact" => (vec![Kind::Shot, Kind::GunShot, Kind::Hit], vec![]),
            e => return Err(format!("event {e:?} here must be one of {}", EVENTS[..23].join(", "))),
        };
        let opt_bool = |k: &str| -> Result<Option<bool>, String> { t.get(k).map(|v| v.as_bool().ok_or(format!("{k}: true or false"))).transpose() };
        let own = opt_bool("own")?.or(if ev == "contact" { Some(false) } else { None });
        Ok(Sel {
            kinds, nerve, perforated: ev == "perforated", side: side_of(t)?,
            classes: codes(t, "class", &CLASSES)?, causes: codes(t, "cause", &CAUSES)?, own,
            rounds: strings(t, "round")?, platforms: strings(t, "platform")?,
            target: opt_bool("target")?, lost: opt_bool("lost")?, infantry: opt_bool("infantry")?,
            unit: t.get("unit").map(|v| v.as_str().map(str::to_string).ok_or("unit: a unit's name")).transpose()?,
            roles: strings(t, "billet")?.iter().map(|r| rb_core::org::Billet::from_name(r).map(|b| b as u8).ok_or(format!("billet {r:?}: one of PlatoonLeader, SquadLeader, Rifleman, ... (rb-core Billet)"))).collect::<Result<_, _>>()?,
            text: strings(t, "text")?,
            place: place(t)?,
            range: match (t.get("range_min_m"), t.get("range_max_m")) {
                (None, None) => None,
                (lo, hi) => {
                    let f = |v: Option<&Value>, k: &str, d: f64| v.map_or(Ok(d), |v| v.f64().ok_or(format!("{k}: metres")));
                    Some((f(lo, "range_min_m", f64::NEG_INFINITY)?, f(hi, "range_max_m", f64::INFINITY)?))
                }
            },
            sight: match (t.get("sight_min_m"), t.get("sight_max_m")) {
                (None, None) => None,
                (lo, hi) => {
                    let f = |v: Option<&Value>, k: &str, d: f64| v.map_or(Ok(d), |v| v.f64().ok_or(format!("{k}: metres")));
                    Some((f(lo, "sight_min_m", f64::NEG_INFINITY)?, f(hi, "sight_max_m", f64::INFINITY)?))
                }
            },
            after: t.get("after").map(TimeRef::parse).transpose()?.map(Box::new),
            before: t.get("before").map(TimeRef::parse).transpose()?.map(Box::new),
        })
    }
}

/// Men in a state, in a place: the condition of a derived time and of `share_at`.
#[derive(Clone, Debug)]
struct Cond { side: SideSel, unit: Option<String>, state: String, place: Option<Place>, moved_m: Option<f64>, test: Option<(bool, bool, f64)>, after: Option<Box<TimeRef>>, before: Option<Box<TimeRef>>,
    /// Count platforms, not men: None (men), Some(empty) (every platform), Some(type names).
    platforms: Option<Vec<String>> }

const STATES: &[&str] = &["able", "out", "present", "standing", "kneeling", "prone", "steady", "pinned", "shaken", "routed", "falling_back", "casualty", "surrendered", "any"];

impl Cond {
    fn parse(t: &Table) -> Result<Cond, String> {
        let state = t.get("state").and_then(Value::as_str).unwrap_or("able").to_string();
        if !STATES.contains(&state.as_str()) { return Err(format!("state {state:?} is not one of {}", STATES.join(", "))) }
        // (at least / at most; a count or a share of the side's men)
        let mut test = None;
        for (k, least, share) in [("count_at_least", true, false), ("count_at_most", false, false), ("share_at_least", true, true), ("share_at_most", false, true)] {
            if let Some(x) = num(t, k) { test = Some((least, share, x)); }
        }
        let platforms = match t.get("platform") { None => None, Some(v) => match v.as_bool() { Some(on) => on.then(Vec::new), None => Some(strings(t, "platform")?) } };
        if platforms.is_some() && !["able", "out", "any"].contains(&state.as_str()) { return Err(format!("state {state:?}: a platform is able, out or any")) }
        Ok(Cond { side: side_of(t)?, unit: t.get("unit").and_then(Value::as_str).map(str::to_string), state, place: place(t)?, moved_m: num(t, "moved_m"), test,
            after: t.get("after").map(TimeRef::parse).transpose()?.map(Box::new), before: t.get("before").map(TimeRef::parse).transpose()?.map(Box::new), platforms })
    }
}

/// A stall of a side's front (see the module's doc).
#[derive(Clone, Debug)]
struct Stall { side: SideSel, unit: Option<String>, to: Target, q: f64, advance_m: f64, min_s: f64, first: bool, after: Option<Box<TimeRef>>, before: Option<Box<TimeRef>> }

impl Stall {
    fn parse(t: &Table) -> Result<Stall, String> {
        let side = side_of(t)?;
        if side == SideSel::Any { return Err("a stall needs side = \"attacker\" or \"defender\"".into()) }
        let to = match t.get("to") { None => Target::Enemy, Some(Value::Str(s)) if s == "enemy" => Target::Enemy, Some(v) => Target::Point(point(v)?) };
        let first = match t.get("stall").and_then(Value::as_str) { None | Some("longest") => false, Some("first") => true, Some(s) => return Err(format!("stall {s:?}: \"first\" or \"longest\"")) };
        Ok(Stall { side, unit: t.get("unit").and_then(Value::as_str).map(str::to_string), to, q: num(t, "front_q").unwrap_or(0.1), advance_m: num(t, "advance_m").unwrap_or(25.0), min_s: num(t, "min_s").unwrap_or(120.0), first,
            after: t.get("after").map(TimeRef::parse).transpose()?.map(Box::new), before: t.get("before").map(TimeRef::parse).transpose()?.map(Box::new) })
    }
}

fn count_args(t: &Table) -> Result<(), String> {
    Sel::parse(t)?;
    match t.get("per") { None => {}, Some(Value::Str(s)) if s == "run" || s == "man" => {}, Some(Value::Table(p)) => { Sel::parse(p)?; }, Some(_) => return Err("per: \"run\", \"man\" or an inline table naming an event".into()) }
    if let Some(w) = t.get("weight") { if w.as_str() != Some("rounds") { return Err("weight: \"rounds\"".into()) } }
    if let Some(m) = t.get("missing") { if m.as_str() != Some("drop") { return Err("missing: \"drop\" (runs without the window's times are left out)".into()) } }
    Ok(())
}
fn value_args(t: &Table) -> Result<(), String> {
    Sel::parse(t)?;
    if let Some(v) = t.get("value").map(|v| v.as_str()) { if !matches!(v, Some("range" | "gap_enemy" | "gap_own" | "time")) { return Err("value: range, gap_enemy, gap_own or time".into()) } }
    match t.get("stat").map(|v| v.as_str()) {
        None | Some(Some("q")) => match num(t, "q") { Some(q) if (0.0..=1.0).contains(&q) => Ok(()), None => Ok(()), Some(q) => Err(format!("q {q} is not in 0-1")) },
        Some(Some("first" | "mean" | "min" | "max")) => Ok(()),
        _ => Err("stat: q, first, mean, min or max".into()),
    }
}
fn distance_args(t: &Table) -> Result<(), String> {
    side_of(t)?;
    if let Some(v) = t.get("to") { if v.as_str() != Some("enemy") { point(v)?; } }
    if let Some(v) = t.get("at") { TimeRef::parse(v)?; }
    if let Some(v) = t.get("after") { TimeRef::parse(v)?; }
    if let Some(v) = t.get("before") { TimeRef::parse(v)?; }
    if let Some(o) = t.get("over") { if !matches!(o.as_str(), Some("min" | "max" | "mean")) { return Err("over: min, max or mean".into()) } }
    Ok(())
}
fn displacement_args(t: &Table) -> Result<(), String> {
    side_of(t)?;
    TimeRef::parse(t.get("after").ok_or("after: the time the displacement is measured from")?)?;
    if let Some(v) = t.get("toward") { if v.as_str() != Some("enemy") { point(v)?; } }
    if let Some(d) = t.get("direction") { if !matches!(d.as_str(), Some("back" | "forward")) { return Err("direction: back or forward".into()) } }
    Ok(())
}
fn share_args(t: &Table) -> Result<(), String> { Cond::parse(t)?; if let Some(v) = t.get("at") { TimeRef::parse(v)?; } Ok(()) }
fn units_args(t: &Table) -> Result<(), String> { side_of(t)?; if let Some(v) = t.get("at") { TimeRef::parse(v)?; } Ok(()) }

/// What a band's measure reads in one run.
struct Env<'a> {
    r: &'a RunSummary,
    att: usize,
    scenario: Option<&'static str>,
    /// The scenario's `[points]` and its objective, read when a band first names one.
    points: std::cell::OnceCell<Vec<(String, V2)>>,
}

impl<'a> Env<'a> {
    fn new(c: &Ctx, b: &Band, r: &'a RunSummary) -> Env<'a> { Env { r, att: c.att(), scenario: b.scenario, points: Default::default() } }

    fn side_ix(&self, s: &SideSel) -> Option<usize> { match s { SideSel::Att => Some(self.att), SideSel::Def => Some(1 - self.att), SideSel::Any => None } }
    fn side_ok(&self, s: &SideSel, side: u8) -> bool { self.side_ix(s).is_none_or(|i| i as u8 == side) }

    fn point(&self, p: &Pt) -> V2 {
        let points = || self.points.get_or_init(|| scenario_points(self.scenario));
        match p { Pt::Xy(v) => *v, Pt::Named(n) => points().iter().find(|x| &x.0 == n).map(|x| x.1).unwrap_or_else(|| super::fail(format!("no point {n:?} in the scenario's [points] ({})", points().iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", ")))) }
    }
    fn inside(&self, pl: &Place, p: V2) -> bool {
        match pl { Place::Near(c, r) => self.point(c).dist(p) <= *r, Place::Area(a) => (a[0]..=a[2]).contains(&p.x) && (a[1]..=a[3]).contains(&p.y) }
    }

    /// The units a `unit` argument names (exact, or a prefix with a trailing `*`).
    fn units(&self, name: &str) -> Vec<u32> {
        let rec = &self.r.rec;
        let hit = |n: &str| match name.strip_suffix('*') { Some(p) => n.starts_with(p), None => n == name };
        (0..rec.units.len() as u32).filter(|&u| hit(&rec.units[u as usize].0)).collect()
    }
    fn man_in(&self, i: usize, units: &Option<Vec<u32>>) -> bool {
        match units { None => true, Some(us) => self.r.rec.person_unit.get(i).is_some_and(|&u| us.iter().any(|&top| self.r.rec.under(u, top))) }
    }

    /// The place of a mark: its own, else its man's at the time (the track).
    fn place_of(&self, m: &Mark) -> Option<V2> { m.place().or_else(|| self.r.rec.track.pos_at(m.who as usize, m.t)) }

    fn select(&self, s: &Sel) -> Vec<Mark> {
        let rec: &Record = &self.r.rec;
        let units = s.unit.as_deref().map(|u| self.units(u));
        let t0 = s.after.as_ref().map(|t| self.time(t)).unwrap_or(Some(f64::NEG_INFINITY));
        let t1 = s.before.as_ref().map(|t| self.time(t)).unwrap_or(Some(f64::INFINITY));
        let (Some(t0), Some(t1)) = (t0, t1) else { return vec![] };
        rec.marks.iter().filter(|m| {
            if !s.kinds.contains(&m.kind) || m.t < t0 || m.t > t1 || !self.side_ok(&s.side, m.side) { return false }
            if m.kind == Kind::Nerve && !s.nerve.contains(&m.item) { return false }
            if s.perforated && m.flag & 1 == 0 { return false }
            if !s.classes.is_empty() && !s.classes.contains(&m.class) { return false }
            if !s.text.is_empty() && (!matches!(m.kind, Kind::Note | Kind::Said | Kind::Gap) || !rec.texts.get(m.item as usize).is_some_and(|x| s.text.iter().any(|w| x.contains(w.as_str()))) ) { return false }
            if !s.causes.is_empty() && !s.causes.contains(&m.cause) { return false }
            if let Some(o) = s.own { if matches!(m.kind, Kind::Hit | Kind::Wounded | Kind::Casualty | Kind::Killed) && (m.flag & 1 == 1) != o { return false } }
            let vehicle = matches!(m.kind, Kind::GunShot | Kind::VehicleHit | Kind::KnockedOut);
            if !s.rounds.is_empty() && !rec.rounds.get(m.item as usize).is_some_and(|x| s.rounds.contains(&x.name)) { return false }
            if let Some(inf) = s.infantry { if !rec.rounds.get(m.item as usize).is_some_and(|x| x.infantry == inf) { return false } }
            let pl = if m.kind == Kind::KnockedOut { m.who } else { m.other };
            if vehicle && !s.platforms.is_empty() && !rec.platforms.get(pl as usize).is_some_and(|p| s.platforms.contains(&p.ty)) { return false }
            if let Some(tg) = s.target { if !vehicle || rec.platforms.get(pl as usize).is_none_or(|p| p.target != tg) { return false } }
            if let Some(l) = s.lost { if m.kind != Kind::VehicleHit || (m.flag & 2 == 2) != l { return false } }
            if let Some(us) = &units {
                let u = if m.kind == Kind::KnockedOut { rec.platforms.get(m.who as usize).map_or(NONE, |p| p.unit) } else { rec.person_unit.get(m.who as usize).copied().unwrap_or(NONE) };
                if !us.iter().any(|&top| rec.under(u, top)) { return false }
            }
            if !s.roles.is_empty() && (vehicle || m.kind == Kind::Burst || !rec.person_billet.get(m.who as usize).is_some_and(|b| s.roles.contains(b))) { return false }
            if let Some(p) = &s.place { if !self.place_of(m).is_some_and(|x| self.inside(p, x)) { return false } }
            if let Some((lo, hi)) = s.range { let v = m.v as f64; if !(v.is_finite() && v >= lo && v < hi) { return false } }
            if let Some((lo, hi)) = s.sight { let v = m.other as f64; if m.kind != Kind::Shot || m.other == NONE || !(v >= lo && v < hi) { return false } }
            true
        }).copied().collect()
    }

    fn strength(&self, s: &SideSel, unit: Option<&str>) -> usize {
        let units = unit.map(|u| self.units(u));
        self.r.rec.person_side.iter().enumerate().filter(|(i, &sd)| self.side_ok(s, sd) && self.man_in(*i, &units)).count()
    }

    fn time(&self, t: &TimeRef) -> Option<f64> {
        match t {
            TimeRef::At(x) => Some(*x),
            TimeRef::Start => Some(0.0),
            TimeRef::End => Some(self.r.duration_s),
            TimeRef::EndMet => self.r.rec.end_met_s,
            TimeRef::Marks(s, pick) => {
                let ms = self.select(s);
                match pick {
                    Pick::Nth(n) => ms.get(n - 1).map(|m| m.t),
                    Pick::Last => ms.last().map(|m| m.t),
                    Pick::ShareOfSide(x) => {
                        let need = (x * self.strength(&s.side, s.unit.as_deref()) as f64).ceil().max(1.0) as usize;
                        let mut seen = std::collections::BTreeSet::new();
                        ms.iter().find(|m| { seen.insert(m.who); seen.len() >= need }).map(|m| m.t)
                    }
                }
            }
            TimeRef::Cond(c) => {
                let (lo, hi) = self.cond_window(c)?;
                let (least, share, x) = c.test?;
                let tr = &self.r.rec.track;
                self.samples(lo, hi).find(|&k| self.cond_count(c, k).is_some_and(|(n, of)| { let v = if share { n as f64 / of.max(1) as f64 } else { n as f64 }; if least { v >= x } else { v <= x } })).map(|k| tr.t[k])
            }
            TimeRef::StallStart(s) => self.stall(s).map(|x| x.0),
            TimeRef::StallEnd(s) => self.stall(s).and_then(|x| x.1),
        }
    }

    fn cond_window(&self, c: &Cond) -> Option<(f64, f64)> {
        Some((c.after.as_ref().map_or(Some(f64::NEG_INFINITY), |t| self.time(t))?, c.before.as_ref().map_or(Some(f64::INFINITY), |t| self.time(t))?))
    }

    /// The window of a band's `after` and `before` (the whole run when absent or not reached).
    fn window(&self, a: &Table) -> (f64, f64) {
        let get = |k: &str, d: f64| a.get(k).and_then(|v| TimeRef::parse(v).ok()).and_then(|t| self.time(&t)).unwrap_or(d);
        (get("after", f64::NEG_INFINITY), get("before", f64::INFINITY))
    }
    fn samples(&self, t0: f64, t1: f64) -> impl Iterator<Item = usize> + '_ {
        let tr = &self.r.rec.track;
        (0..tr.samples()).filter(move |&k| tr.t[k] >= t0 - 1e-9 && tr.t[k] <= t1 + 1e-9)
    }

    /// Men matching `c` at sample `k`, and the men of its side (and unit).
    fn cond_count(&self, c: &Cond, k: usize) -> Option<(usize, usize)> {
        let tr: &Track = &self.r.rec.track;
        if k >= tr.samples() { return None }
        let units = c.unit.as_deref().map(|u| self.units(u));
        let (mut n, mut of) = (0, 0);
        if let Some(types) = &c.platforms {
            let rec = &self.r.rec;
            for j in 0..tr.pn.min(rec.platforms.len()) {
                let p = &rec.platforms[j];
                if p.target || !self.side_ok(&c.side, p.side) || (!types.is_empty() && !types.contains(&p.ty)) { continue }
                if let Some(us) = &units { if !us.iter().any(|&top| rec.under(p.unit, top)) { continue } }
                of += 1;
                let st = tr.pstate(k, j);
                if st == ST_WAITING { continue }
                let ok = match c.state.as_str() { "able" => st & ST_ABLE != 0, "out" => st & ST_ABLE == 0, _ => true };
                if !ok { continue }
                if let Some(pl) = &c.place { if !self.inside(pl, tr.ppos(k, j)) { continue } }
                if let Some(m) = c.moved_m { if tr.ppos(0, j).dist(tr.ppos(k, j)) <= m { continue } }
                n += 1;
            }
            return Some((n, of));
        }
        for i in 0..tr.n.min(self.r.rec.person_side.len()) {
            if !self.side_ok(&c.side, self.r.rec.person_side[i]) || !self.man_in(i, &units) { continue }
            of += 1;
            let st = tr.state(k, i);
            if st == ST_WAITING { continue }
            let ok = match c.state.as_str() {
                "able" => st & ST_ABLE != 0, "out" => st & ST_ABLE == 0, "present" => st & (ST_CASUALTY | ST_OUT) == 0, "any" => true,
                "standing" => st & ST_ABLE != 0 && (st >> ST_POSTURE_SHIFT) & 3 == 0, "kneeling" => st & ST_ABLE != 0 && (st >> ST_POSTURE_SHIFT) & 3 == 1, "prone" => st & ST_ABLE != 0 && (st >> ST_POSTURE_SHIFT) & 3 == 2,
                "steady" => st & ST_NERVE == 0 && st & ST_ABLE != 0, "pinned" => st & ST_NERVE == 1, "shaken" => st & ST_NERVE == 2, "routed" => st & ST_NERVE == 3, "falling_back" => st & ST_NERVE == 4,
                "casualty" => st & ST_CASUALTY != 0 && st & ST_OUT == 0, "surrendered" => st & ST_OUT != 0,
                _ => false,
            };
            if !ok { continue }
            if let Some(p) = &c.place { if !self.inside(p, tr.pos(k, i)) { continue } }
            if let Some(m) = c.moved_m { if tr.pos(0, i).dist(tr.pos(k, i)) <= m { continue } }
            n += 1;
        }
        Some((n, of))
    }

    /// The front of side `s` (its able men, of `unit`) at sample `k`: quantile `q` of their
    /// distances to the target, m.
    fn front(&self, k: usize, s: usize, unit: Option<&str>, to: &Target, q: f64) -> Option<f64> {
        let tr = &self.r.rec.track;
        let units = unit.map(|u| self.units(u));
        let able = |i: usize, side: usize| self.r.rec.person_side.get(i).is_some_and(|&x| x as usize == side) && tr.state(k, i) & ST_ABLE != 0;
        let mine: Vec<usize> = (0..tr.n).filter(|&i| able(i, s) && self.man_in(i, &units)).collect();
        if mine.is_empty() { return None }
        let mut d: Vec<f64> = match to {
            Target::Point(p) => { let c = self.point(p); mine.iter().map(|&i| tr.pos(k, i).dist(c)).collect() }
            Target::Enemy => {
                // (at most 400 men of each side, evenly taken: the front of a big battle)
                let foe: Vec<V2> = thin((0..tr.n).filter(|&i| able(i, 1 - s)).collect(), 400).into_iter().map(|i| tr.pos(k, i)).collect();
                if foe.is_empty() { return None }
                thin(mine, 400).into_iter().map(|i| { let p = tr.pos(k, i); foe.iter().map(|f| f.dist(p)).fold(f64::INFINITY, f64::min) }).collect()
            }
        };
        d.sort_by(f64::total_cmp);
        Some(crate::report::q(&d, q))
    }

    /// The most the front of side `s` moved back (or forward) along the line toward the target
    /// within `win` s after `t`, by the men able at `t`, m.
    fn displacement(&self, s: usize, unit: Option<&str>, t: f64, win: f64, toward: &Target, q: f64, forward: bool) -> Option<f64> {
        let tr = &self.r.rec.track;
        let k0 = tr.at_or_before(t)?;
        let units = unit.map(|u| self.units(u));
        let side = |i: usize| self.r.rec.person_side.get(i).map(|&x| x as usize);
        let men: Vec<usize> = (0..tr.n).filter(|&i| side(i) == Some(s) && tr.state(k0, i) & ST_ABLE != 0 && self.man_in(i, &units)).collect();
        if men.is_empty() { return None }
        let centre = |ix: &[usize], k: usize| { let v = ix.iter().fold(V2::new(0.0, 0.0), |a, &i| a + tr.pos(k, i)); v * (1.0 / ix.len() as f64) };
        let c0 = centre(&men, k0);
        let aim = match toward {
            Target::Point(p) => self.point(p),
            Target::Enemy => { let foe: Vec<usize> = (0..tr.n).filter(|&i| side(i) == Some(1 - s) && tr.state(k0, i) & ST_ABLE != 0).collect(); if foe.is_empty() { return None } centre(&foe, k0) }
        };
        let u = (aim - c0).norm();
        let front = |k: usize| { let mut v: Vec<f64> = men.iter().map(|&i| (tr.pos(k, i) - c0).dot(u)).collect(); v.sort_by(f64::total_cmp); crate::report::q(&v, 1.0 - q) };
        let f0 = front(k0);
        let ks: Vec<usize> = self.samples(tr.t[k0], t + win).collect();
        Some(ks.iter().map(|&k| if forward { front(k) - f0 } else { f0 - front(k) }).fold(0.0, f64::max))
    }

    /// The stall of `st`: its start and its end (None: the front never got nearer again).
    fn stall(&self, st: &Stall) -> Option<(f64, Option<f64>)> {
        let s = self.side_ix(&st.side)?;
        let tr = &self.r.rec.track;
        let contact = TimeRef::Marks(Box::new(Sel::parse(&{ let mut t = Table::default(); t.entries.push(("event".into(), Value::Str("contact".into()))); t }).ok()?), Pick::Nth(1));
        let t0 = match &st.after { Some(t) => self.time(t)?, None => self.time(&contact)? };
        let t1 = st.before.as_ref().map_or(Some(f64::INFINITY), |t| self.time(t))?;
        let ks: Vec<usize> = self.samples(t0, t1).collect();
        let d: Vec<Option<f64>> = ks.iter().map(|&k| self.front(k, s, st.unit.as_deref(), &st.to, st.q)).collect();
        let mut best: Option<(f64, Option<f64>)> = None;
        let mut a = 0;
        while a < ks.len() {
            let Some(da) = d[a] else { a += 1; continue };
            let mut b = a + 1;
            while b < ks.len() && d[b].is_none_or(|x| x >= da - st.advance_m) { b += 1; }
            let start = tr.t[ks[a]];
            let end = (b < ks.len()).then(|| tr.t[ks[b]]);
            let len = end.unwrap_or(tr.t[*ks.last().unwrap()]) - start;
            if len >= st.min_s {
                if st.first { return Some((start, end)) }
                if best.is_none_or(|x| len > x.1.unwrap_or(self.r.duration_s) - x.0) { best = Some((start, end)); }
                a = b;
            } else { a += 1; }
        }
        best
    }

    /// Units of side `s` (under `under`) with men and no sub-units, and of them those whose men
    /// are all casualties, taken or routed at sample `k`.
    fn units_lost(&self, s: usize, under: Option<&str>, k: usize) -> (usize, usize) {
        let rec = &self.r.rec;
        let tops = under.map(|u| self.units(u));
        let parents: std::collections::BTreeSet<u32> = rec.units.iter().map(|u| u.1).collect();
        let (mut lost, mut of) = (0, 0);
        for u in 0..rec.units.len() as u32 {
            if parents.contains(&u) { continue }
            if let Some(ts) = &tops { if !ts.iter().any(|&t| rec.under(u, t)) { continue } }
            let men: Vec<usize> = (0..rec.person_unit.len()).filter(|&i| rec.person_unit[i] == u && rec.person_side[i] as usize == s).collect();
            if men.is_empty() { continue }
            of += 1;
            // A unit still due to arrive is part of the roster and has not been lost.
            if men.iter().all(|&i| i >= rec.track.n || {
                let st = rec.track.state(k, i);
                st != ST_WAITING && st & ST_ABLE == 0
            }) { lost += 1; }
        }
        (lost, of)
    }

    /// A mark's value (see `event_value`).
    fn value(&self, m: &Mark, what: &str) -> Option<f64> {
        match what {
            "time" => Some(m.t),
            "gap_enemy" | "gap_own" => {
                let p = self.place_of(m)?;
                let tr = &self.r.rec.track;
                let k = tr.at_or_before(m.t)?;
                let side = if m.side > 1 { return None } else { m.side as usize };
                let want = if what == "gap_own" { side } else { 1 - side };
                (0..tr.n).filter(|&i| i as u32 != m.who && self.r.rec.person_side.get(i).is_some_and(|&x| x as usize == want) && tr.state(k, i) & ST_ABLE != 0)
                    .map(|i| tr.pos_at(i, m.t).unwrap_or(tr.pos(k, i)).dist(p)).reduce(f64::min)
            }
            _ => m.v.is_finite().then_some(m.v as f64),
        }
    }
}

/// At most `max` of `v`, evenly taken.
fn thin(v: Vec<usize>, max: usize) -> Vec<usize> {
    if v.len() <= max { return v }
    (0..max).map(|j| v[j * v.len() / max]).collect()
}

/// The count of marks (men with `distinct`; rounds with `rounds`).
fn count(ms: &[Mark], distinct: bool, rounds: bool) -> f64 {
    if distinct { return ms.iter().map(|m| m.who).collect::<std::collections::BTreeSet<_>>().len() as f64 }
    if rounds { return ms.iter().map(|m| if m.item == u16::MAX { 1.0 } else { m.item as f64 }).sum() }
    ms.len() as f64
}

/// The highest number of marks in any window of `w` s.
fn peak(ms: &[Mark], w: f64) -> f64 {
    let mut best = 0;
    let mut a = 0;
    for b in 0..ms.len() { while ms[b].t - ms[a].t > w { a += 1; } best = best.max(b - a + 1); }
    best as f64
}

/// The `[points]` of a scenario of the current pack, and its objective as "objective".
fn scenario_points(name: Option<&str>) -> Vec<(String, V2)> {
    let Some(name) = name else { return vec![] };
    let mut out = vec![];
    if let Some(sc) = rb_sim::scenario::find(name) { out.push(("objective".to_string(), sc.objective)); }
    if let Some(t) = scenario_table(&rb_sim::pack::current().pack.scenarios, name) {
        if let Some(ps) = t.get("points").and_then(Value::as_table) {
            for (k, v) in &ps.entries { if let Ok(Pt::Xy(p)) = point(v) { out.insert(0, (k.clone(), p)); } }
        }
    }
    out
}

/// The pack's table of scenario `name`: its `name` key, or, when it has none, its file's stem
/// (as the scenario reader names it: rb-data `scenario::file_stem`, 64fc9e9).
fn scenario_table<'a>(scenarios: &'a [(String, Table)], name: &str) -> Option<&'a Table> {
    scenarios.iter().find(|(path, t)| match t.get("name") {
        Some(v) => v.as_str() == Some(name),
        None => rb_data::scenario::file_stem(path) == name,
    }).map(|(_, t)| t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_sim::stats::record::{Mark, Record, Track, QUARTER_M};
    use rb_sim::stats::{Outcome, RunSummary, SideSummary, Stats};
    use std::cell::RefCell;

    /// Two attackers (men 0, 1) come down x = 100 from y = 0 to y = 100 by t = 30, lie
    /// there to t = 80 and go on to y = 180 by t = 90; man 1 is hit and down at t = 40. Two
    /// defenders (2, 3; units Def/1, Def/2) hold y = 200; man 3 routs at t = 60 and runs to y = 260
    /// by t = 70; man 2 gives himself up at t = 95. The end rule was first met at t = 30 (the run
    /// went on to 100); the defenders' leader gives a word of command (code 5) at t = 50.
    /// Samples every 10 s.
    fn run() -> RunSummary {
        let ts: Vec<f64> = (0..=10).map(|k| 10.0 * k as f64).collect();
        let ya = |t: f64| if t <= 30.0 { t * 100.0 / 30.0 } else if t <= 80.0 { 100.0 } else { 100.0 + 80.0 * ((t - 80.0) / 10.0).min(1.0) };
        let mut tr = Track { n: 4, t: ts.clone(), ..Default::default() };
        let q = |x: f64| (x / QUARTER_M).round() as u16;
        for &t in &ts {
            let p = [(0.0, ya(t)), (0.0, ya(t.min(40.0))), (0.0, 200.0), (0.0, if t < 60.0 { 200.0 } else { 200.0 + 60.0 * ((t - 60.0) / 10.0).min(1.0) })];
            let st = [ST_ABLE, if t >= 40.0 { ST_CASUALTY } else { ST_ABLE }, if t >= 95.0 { ST_OUT | ST_CASUALTY } else { ST_ABLE }, if t >= 60.0 { 3 } else { ST_ABLE }];
            for i in 0..4 { tr.xy.push([q(p[i].0 + 100.0), q(p[i].1)]); tr.st.push(st[i]); }
        }
        let mk = |t: f64, kind: Kind, side: u8, who: u32, v: f32| Mark { t, kind, side, flag: 0, cause: 255, class: 255, item: u16::MAX, who, other: NONE, at: [f32::NAN; 2], v };
        let mut shot = mk(5.0, Kind::Shot, 0, 0, 150.0); shot.class = 0; shot.item = 1; shot.at = [100.0, 16.7];
        let mut shot2 = mk(8.0, Kind::Shot, 1, 2, 200.0); shot2.class = 4; shot2.item = 5;
        let mut hit = mk(40.0, Kind::Hit, 1, 2, 100.0); hit.cause = 0; hit.other = 1; hit.class = 4;
        let mut cas = mk(40.0, Kind::Casualty, 0, 1, f32::NAN); cas.cause = 0; cas.other = 2;
        let mut rout = mk(60.0, Kind::Nerve, 1, 3, 0.0); rout.item = 3;
        let mut word = mk(50.0, Kind::Said, 1, 2, f32::NAN); word.item = 0;
        let rec = Record {
            marks: vec![shot, shot2, hit, cas, word, rout, mk(95.0, Kind::Surrendered, 1, 2, f32::NAN)],
            person_billet: vec![rb_core::org::Billet::Rifleman as u8, rb_core::org::Billet::PlatoonLeader as u8, rb_core::org::Billet::PlatoonLeader as u8, rb_core::org::Billet::Rifleman as u8],
            texts: vec!["Voice → Unit(2): Code 5".into()],
            end_met_s: Some(30.0), end_rule: "test rule".into(),
            person_side: vec![0, 0, 1, 1], person_unit: vec![0, 0, 2, 3],
            units: vec![("Att".into(), NONE), ("Def".into(), NONE), ("Def/1".into(), 1), ("Def/2".into(), 1)],
            track: tr, ..Default::default()
        };
        let side = SideSummary { strength: 2, ..Default::default() };
        RunSummary { seed: 1, outcome: Outcome::TimeLimit, duration_s: 100.0, sides: [side.clone(), side], stats: Stats::default(), cpu_s: 0.0, ticks: 0, men_hit: 0, men_hit_killed: 0, frag_hit: 0, frag_hit_killed: 0,
            bullet_only_hit: 0, bullet_only_killed: 0, frag_only_hit: 0, frag_only_killed: 0, survivor_wound_regions: [0; 9], arrival_t: None, element_man_s: 0.0, refined: Default::default(), vehicles: Default::default(), eng: Default::default(), rec }
    }

    /// The value of a band written as TOML (its metric and arguments) over the run above.
    fn value(band: &str) -> f64 { value_on(band, run()) }

    /// The same over a given run.
    fn value_on(band: &str, r: RunSummary) -> f64 {
        let src = format!("[[band]]\nlabel = \"x\"\nlo = 0.0\nhi = 1.0\nsource = \"test\"\ngrade = \"T\"\n{band}\n");
        let pack: &'static rb_data::Pack = Box::leak(Box::new(rb_data::Pack::from_files(&[("pack.toml", "id = \"t\"\ntitle = \"t\"\n"), ("validation.toml", Box::leak(src.into_boxed_str()))]).unwrap()));
        let b = rb_data::bands::bands(pack).unwrap().remove(0);
        let m = super::super::find(b.metric).unwrap();
        if let Some(Err(e)) = m.args.map(|f| f(&b)) { panic!("{e}") }
        let runs = vec![&r];
        let shown = RefCell::new(vec![]);
        (m.value)(&Ctx { runs: &runs, attacker: rb_core::Side(0), oro: &[], shown: &shown }, &b).value()
    }

    fn close(band: &str, want: f64) { let v = value(band); assert!((v - want).abs() < 1e-6, "{band}: {v} (want {want})"); }

    #[test]
    fn times() {
        close("metric = \"event_time\"\nevent = \"shot\"\nside = \"defender\"", 8.0);
        close("metric = \"event_time\"\nevent = \"surrendered\"\nside = \"defender\"\nsince = { event = \"contact\" }", 90.0);
        close("metric = \"event_time\"\nevent = \"routed\"\nside = \"defender\"\nshare_of_side = 0.5", 60.0);
        close("metric = \"event_time\"\nevent = \"condition\"\nside = \"defender\"\nstate = \"able\"\ncount_at_most = 0", 100.0);
        close("metric = \"event_time\"\nevent = \"stall_end\"\nside = \"attacker\"\nto = [100, 200]\nfront_q = 0.0\nmin_s = 40\nsince = { event = \"stall_start\", side = \"attacker\", to = [100, 200], front_q = 0.0, min_s = 40 }", 60.0);
        assert!(value("metric = \"event_time\"\nevent = \"knocked_out\"").is_nan());
        close("metric = \"event_time\"\nevent = \"knocked_out\"\nmissing = \"end\"", 100.0);
        close("metric = \"event_share\"\nevent = \"casualty\"\nside = \"attacker\"\ncause = \"bullet\"", 1.0);
        close("metric = \"event_share\"\nevent = \"casualty\"\nside = \"attacker\"\ncause = \"blade\"", 0.0);
    }

    #[test]
    fn counts_and_values() {
        close("metric = \"event_count\"\nevent = \"shot\"\nside = \"attacker\"\nper = \"man\"", 0.5);
        close("metric = \"event_count\"\nevent = \"shot\"\nweight = \"rounds\"", 6.0);
        close("metric = \"event_count\"\nevent = \"shot\"\nclass = [\"gpmg\", \"lmg\"]", 1.0);
        close("metric = \"event_count\"\nevent = \"casualty\"\nside = \"attacker\"\ncause = \"bullet\"\nper = { event = \"casualty\", side = \"attacker\" }", 1.0);
        close("metric = \"event_count\"\nevent = \"shot\"\npeak_window_s = 5", 2.0);
        close("metric = \"event_count\"\nevent = \"shot\"\nnear = [100, 0]\nwithin_m = 30", 1.0);
        close("metric = \"event_value\"\nevent = \"shot\"\nside = \"defender\"\nstat = \"first\"", 200.0);
        close("metric = \"event_value\"\nevent = \"shot\"\nq = 0.0", 150.0);
        close("metric = \"event_value\"\nevent = \"hit\"\nvalue = \"gap_enemy\"\nstat = \"first\"", 100.0);
        // a range: the shots at 150 and 200 m; under 183 m, and from 183 m
        close("metric = \"event_count\"\nevent = \"shot\"\nrange_max_m = 183\nweight = \"rounds\"\nper = { event = \"shot\", weight = \"rounds\" }", 1.0 / 6.0);
        close("metric = \"event_count\"\nevent = \"shot\"\nrange_min_m = 183", 1.0);
        close("metric = \"event_count\"\nevent = \"shot\"\nrange_min_m = 150\nrange_max_m = 200", 1.0);
    }

    /// The end rule's time (`end_met`) as a window: the losses after it (a pursuit), the time
    /// since it; a run in which no rule was met counts nothing, or is left out with
    /// `missing = "drop"`. Words of command and orders are read as messages (`said`).
    #[test]
    fn after_the_end_rule_and_messages() {
        close("metric = \"event_count\"\nevent = \"casualty\"\nside = \"attacker\"\nafter = \"end_met\"", 1.0);
        close("metric = \"event_count\"\nevent = \"casualty\"\nside = \"attacker\"\nbefore = \"end_met\"", 0.0);
        close("metric = \"event_count\"\nevent = \"casualty\"\nside = \"attacker\"\nafter = \"end_met\"\nper = \"man\"\nmissing = \"drop\"", 0.5);
        close("metric = \"event_time\"\nevent = \"surrendered\"\nsince = \"end_met\"", 65.0);
        let mut unmet = run();
        unmet.rec.end_met_s = None;
        let band = "metric = \"event_count\"\nevent = \"casualty\"\nside = \"attacker\"\nafter = \"end_met\"";
        assert_eq!(value_on(band, unmet.clone()), 0.0);
        assert!(value_on(&format!("{band}\nmissing = \"drop\""), unmet.clone()).is_nan());
        assert!(value_on(&format!("{band}\npeak_window_s = 5\nmissing = \"drop\""), unmet).is_nan());
        close("metric = \"event_count\"\nevent = \"said\"\ntext = \"Code 5\"\nside = \"defender\"", 1.0);
        close("metric = \"event_time\"\nevent = \"said\"\ntext = \"Code 5\"", 50.0);
        close("metric = \"event_count\"\nevent = \"said\"\ntext = \"Order Assault\"", 0.0);
        // a billet: the attackers' platoon leader (man 1) is the attacker's casualty; the
        // defenders' (man 2) gave himself up
        close("metric = \"event_count\"\nevent = \"casualty\"\nbillet = [\"PlatoonLeader\", \"PlatoonSergeant\"]\nrole = \"held_out\"", 1.0);
        close("metric = \"event_count\"\nevent = \"surrendered\"\nbillet = \"PlatoonLeader\"\nbefore = 90", 0.0);
        close("metric = \"event_count\"\nevent = \"shot\"\nbillet = \"Rifleman\"", 1.0);
        // a casualty lifted (rb-sim `Kind::Carried`): none in this run
        close("metric = \"event_count\"\nevent = \"carried\"", 0.0);
        // a share given another event: of the runs whose attackers' leader fell (this one), the
        // share in which an attacker reached y >= 150 after it (man 0 at t = 90: 1 of 1); given a
        // fall that never happened, no run counts (NaN)
        let share = |extra: &str| value_on(&format!("metric = \"event_share\"\nevent = \"condition\"\nside = \"attacker\"\narea = [0, 150, 300, 300]\ncount_at_least = 1\n{extra}"), run());
        assert_eq!(share("given = { event = \"casualty\", billet = \"PlatoonLeader\", side = \"attacker\" }\nafter = { event = \"casualty\", billet = \"PlatoonLeader\", side = \"attacker\" }"), 1.0);
        assert!(share("given = { event = \"surrendered\", side = \"attacker\" }").is_nan());
        // a break read from the line log has no value where the run kept none (docs/38 §15.4)
        assert!(value_on("metric = \"attacker_breaks\"", run()).is_nan());
        assert!(value_on("metric = \"defender_breaks\"", run()).is_nan());
        // the attacker's horses killed by fire, a count per run (none here)
        assert_eq!(value_on("metric = \"horses_killed\"", run()), 0.0);
    }

    /// A scenario's points are found by its `name`, or by its file's stem when it has no `name`
    /// (E13's Bénouville file, docs/51 §7).
    #[test]
    fn scenario_found_by_file_stem() {
        let scenarios = [
            ("scenarios/from-file.toml".to_string(), rb_data::toml::parse("[points]\nbridge_c = [1, 2]\n").unwrap()),
            ("scenarios/other.toml".to_string(), rb_data::toml::parse("name = 'named'\n").unwrap()),
        ];
        assert!(scenario_table(&scenarios, "from-file").is_some_and(|t| t.get("points").is_some()));
        assert!(scenario_table(&scenarios, "named").is_some());
        assert!(scenario_table(&scenarios, "other").is_none());
    }

    /// The pack-wide form of `event_count` takes no side and no named point.
    #[test]
    fn pack_wide_count() {
        let m = super::super::metrics().find(|m| m.name == "event_count" && m.scope == Scope::All).unwrap();
        let band = |extra: &str| {
            let src = format!("[[band]]\nlabel = \"x\"\nlo = 0.0\nhi = 1.0\nsource = \"test\"\ngrade = \"T\"\nmetric = \"event_count\"\nevent = \"shot\"\n{extra}\n");
            let pack: &'static rb_data::Pack = Box::leak(Box::new(rb_data::Pack::from_files(&[("pack.toml", "id = \"t\"\ntitle = \"t\"\n"), ("validation.toml", Box::leak(src.into_boxed_str()))]).unwrap()));
            rb_data::bands::bands(pack).unwrap().remove(0)
        };
        assert!(m.args.unwrap()(&band("class = [\"rifle\", \"lmg\"]\nrange_max_m = 183\nper = { event = \"shot\", class = [\"rifle\", \"lmg\"] }")).is_ok());
        assert!(m.args.unwrap()(&band("side = \"attacker\"")).is_err());
        assert!(m.args.unwrap()(&band("per = { event = \"shot\", side = \"defender\" }")).is_err());
        assert!(m.args.unwrap()(&band("near = \"objective\"\nwithin_m = 10")).is_err());
    }

    #[test]
    fn waiting_members_are_in_the_roster_but_neither_present_nor_lost() {
        let mut r = run();
        r.rec.track.st[2..4].fill(ST_WAITING);
        for state in ["able", "any", "present", "out"] {
            let b = format!("metric = \"share_at\"\nside = \"defender\"\nat = 0\nstate = \"{state}\"");
            assert_eq!(value_on(&b, r.clone()), 0.0, "{state}");
        }
        assert_eq!(value_on("metric = \"units_lost\"\nside = \"defender\"\nat = 0", r.clone()), 0.);
        assert!(value_on("metric = \"distance_m\"\nside = \"attacker\"\nat = 0", r.clone()).is_nan());
        r.rec.track.st[2] = ST_ABLE;
        assert_eq!(value_on("metric = \"share_at\"\nside = \"defender\"\nat = 0", r), 0.5);
    }

    #[test]
    fn places_and_states() {
        close("metric = \"distance_m\"\nside = \"attacker\"\nfront_q = 0.0", 20.0);
        close("metric = \"distance_m\"\nside = \"attacker\"\nto = [100, 200]\nfront_q = 0.0\nat = 50", 100.0);
        close("metric = \"stall_s\"\nside = \"attacker\"\nto = [100, 200]\nfront_q = 0.0\nmin_s = 40", 60.0);
        close("metric = \"displacement_m\"\nside = \"defender\"\nafter = 50\nwindow_s = 30\nfront_q = 1.0", 60.0);
        close("metric = \"displacement_m\"\nside = \"attacker\"\nafter = 0\nwindow_s = 30\ndirection = \"forward\"\nfront_q = 0.0", 100.0);
        close("metric = \"share_at\"\nside = \"defender\"\nstate = \"routed\"\nat = 70", 0.5);
        close("metric = \"share_at\"\nside = \"attacker\"\nstate = \"able\"\nnear = [100, 100]\nwithin_m = 10\nat = 50", 0.5);
        close("metric = \"units_lost\"\nside = \"defender\"", 2.0);
        close("metric = \"side_broke\"\nside = \"defender\"", 1.0);
        close("metric = \"side_broke\"\nside = \"attacker\"", 0.0);
        close("metric = \"outcome_share\"\noutcome = [\"time_limit\", \"defender_held\"]", 1.0);
        close("metric = \"share_at\"\nside = \"defender\"\nstate = \"out\"", 1.0);
        close("metric = \"units_lost\"\nside = \"defender\"\nat = 70", 1.0);
        close("metric = \"units_lost\"\nside = \"defender\"\nunder = \"Def\"\nshare = true\nat = 70", 0.5);
    }

    /// Platforms in the track (T5, docs/38 §16): two defender vehicles and a gun (left out). The
    /// first drives from y 400 to 100 by 50 s and is knocked out at 60 s; the second comes to y
    /// 300 by 40 s and goes back, to 900 by the end: "the vehicles withdrew" is readable.
    #[test]
    fn platforms_in_the_track() {
        use rb_sim::stats::record::PlatformInfo;
        let mut r = run();
        let pl = |ty: &str, target: bool| PlatformInfo { ty: ty.into(), side: 1, unit: 2, target };
        r.rec.platforms = vec![pl("Pz IV", false), pl("Pz IV", false), pl("gun", true)];
        let tr = &mut r.rec.track;
        tr.pn = 3;
        let q = |x: f64| (x / QUARTER_M).round() as u16;
        for k in 0..tr.t.len() {
            let t = tr.t[k];
            let ys = [400.0 - 6.0 * t.min(50.0), if t <= 40.0 { 400.0 - 2.5 * t } else { 300.0 + 10.0 * (t - 40.0) }, 120.0];
            for (j, y) in ys.iter().enumerate() {
                tr.pxy.push([q(100.0), q(*y)]);
                tr.pst.push(if j == 0 && t >= 60.0 { ST_CASUALTY } else { ST_ABLE });
            }
        }
        let on = |band: &str, want: f64| { let v = value_on(band, r.clone()); assert!((v - want).abs() < 1e-6, "{band}: {v} (want {want})"); };
        // the first vehicle within 50 m of [100, 100]: sampled at 50 s (y 100); the gun at y 120 is not counted
        on("metric = \"event_time\"\nevent = \"condition\"\nplatform = true\nside = \"defender\"\nnear = [100, 100]\nwithin_m = 50\ncount_at_least = 1", 50.0);
        // knocked out by 60 s: 1 of the 2 vehicles
        on("metric = \"share_at\"\nplatform = true\nside = \"defender\"\nstate = \"out\"\nat = 60", 0.5);
        // at the end, the able vehicles gone back past y 450: 1 of 2 (by type name too)
        on("metric = \"share_at\"\nplatform = \"Pz IV\"\nside = \"defender\"\nstate = \"able\"\narea = [0, 450, 1000, 2000]", 0.5);
        // no attacker platform: the share of none is 0
        on("metric = \"share_at\"\nplatform = true\nside = \"attacker\"\nstate = \"any\"", 0.0);
        r.rec.track.pst[0] = ST_WAITING;
        for (state, want) in [("any", 0.5), ("able", 0.5), ("out", 0.0)] {
            let band = format!("metric = \"share_at\"\nplatform = true\nside = \"defender\"\nstate = \"{state}\"\nat = 0");
            assert_eq!(value_on(&band, r.clone()), want);
        }
    }

    /// Gaps in wire as marks (T5, docs/38 §16; Merville's bands): two Bangalore gaps at 20 s and
    /// 70 s and a cut one at 30 s: the count, by how, the second Bangalore gap's time.
    #[test]
    fn gaps_as_marks() {
        let mut r = run();
        r.rec.texts.extend(["bangalore".to_string(), "cut".to_string()]);
        let (b, c) = ((r.rec.texts.len() - 2) as u16, (r.rec.texts.len() - 1) as u16);
        for (t, it) in [(20.0, b), (30.0, c), (70.0, b)] {
            r.rec.marks.push(Mark { t, kind: Kind::Gap, side: u8::MAX, flag: 0, cause: 255, class: 255, item: it, who: NONE, other: NONE, at: [f32::NAN; 2], v: f32::NAN });
        }
        r.rec.marks.sort_by(|a, b| a.t.total_cmp(&b.t));
        let on = |band: &str, want: f64| { let v = value_on(band, r.clone()); assert!((v - want).abs() < 1e-6, "{band}: {v} (want {want})"); };
        on("metric = \"event_count\"\nevent = \"gap\"", 3.0);
        on("metric = \"event_count\"\nevent = \"gap\"\ntext = \"bangalore\"", 2.0);
        on("metric = \"event_time\"\nevent = \"gap\"\ntext = \"bangalore\"\nn = 2", 70.0);
        on("metric = \"event_time\"\nevent = \"gap\"\nsince = \"start\"", 20.0);
    }
}
