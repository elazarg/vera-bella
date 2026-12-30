//! The run exports the viewer reads (render/SCHEMA.md; co-owned with the viewer: change both
//! together, and never the format without a schema note): the replay JSON ([`replay`]), its
//! order trace ([`trace`]) and era/light meta ([`era_meta`]), and the effective options
//! ([`options_json`]) written in replay headers and in the `# options-json` line of text runs.
use crate::opts::{quality_name, Opts};
use rb_sim::experiment::Experiment;
use rb_sim::scenario::Quality;

mod belief;
pub mod era_meta;
mod engineering;
mod grounds;
pub(crate) mod horse_contacts;
pub mod look;
mod moments;
pub(crate) mod prisoners;
mod relief;
pub mod replay;
mod tracks;
pub mod trace;

/// The body of a JSON string literal (without the quotes): `"`, `\\` and control characters
/// escaped, everything else (non-ASCII included) as it is. The one writer of every text field of
/// the exports (replay, options, trace, gallery manifest): ordinary names come out unchanged.
pub fn json_esc(s: &str) -> String {
    use std::fmt::Write as _;
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => { write!(o, "\\u{:04x}", c as u32).unwrap(); }
            c => o.push(c),
        }
    }
    o
}

/// A JSON string literal (`json_esc` in quotes).
pub fn json_str(s: &str) -> String { format!("\"{}\"", json_esc(s)) }

/// Terminal observation shared by native, browser and gallery output.
/// An unfinished live stream must not disclose a result during run-on.
pub fn stop_json(sim: &rb_sim::Sim) -> String {
    let Some(m) = &sim.end_met else { return "null".into() };
    let t = sim.w.t;
    if t < m.t + m.run_on_s && t < m.limit_s { return "null".into() }
    format!(concat!(
        r#"{{"rule":{},"met_s":{},"end_s":{},"limit_s":{},"gallery_s":{},"#,
        r#""at_limit":{},"deadline_rule":{},"run_on_s":{},"run_on_cut":{}}}"#),
        json_str(&m.label), m.t, t, m.limit_s, m.gallery_s, t >= m.limit_s,
        m.deadline_rule, m.run_on_s, m.run_on_cut(t))
}

/// The scheduled interventions as JSON (`null`: none).
pub fn umpire_json(u: &rb_sim::drills::Umpire) -> String {
    if !u.active() { return "null".into() }
    let calls: Vec<String> = u.calls.iter().map(|c| format!("{{\"at\":{},\"role\":{},\"kill\":{}}}", c.at, c.role.map_or("null".into(), |b| json_str(b.name())), c.kill)).collect();
    format!("{{\"rate_s\":{},\"calls\":[{}],\"side\":{}}}", u.rate_s.map_or("null".into(), |r| r.to_string()), calls.join(","), u.side.map_or("null".into(), |s| s.0.to_string()))
}

/// Every effective option of a run (defaults included), as JSON, from the resolved experiment
/// `e` (`lod` is the policy in effect, `umpire` the scheduled interventions). `batch`: the
/// header of a batch (then `seed0` and `runs` are given instead of the seed).
pub fn options_json(o: &Opts, e: &Experiment, batch: bool) -> String {
    let c = &e.cfg;
    let q = |q: &Quality| format!("{{\"name\":{},\"hold_mrad\":{},\"training_months\":{},\"proficiency\":{},\"cohesion\":{}}}", json_str(quality_name(q)), q.hold_mrad, q.training_months, q.proficiency, q.cohesion);
    let seeds = if batch { format!("\"seed0\":{},\"runs\":{}", o.seed0, o.runs) } else { format!("\"seed\":{}", c.seed) };
    // (`us_quality`/`ger_quality`, `no_bar`/`no_mg`: the older keys, sides 0 and 1 and two of
    // the variants, kept for replay diffs and older readers; `quality` and `variants` are the
    // neutral form)
    let [off, on] = crate::doctrine_overrides();
    let overrides = if off.is_empty() && on.is_empty() { String::new() } else {
        format!(",\"doctrine_off\":{},\"doctrine_on\":{}", json_str(&off), json_str(&on))
    };
    let variants: Vec<String> = c.variants.iter().map(|v| json_str(v)).collect();
    format!("{{\"scenario\":{},{seeds},\"time_limit_s\":{},\"us_quality\":{},\"ger_quality\":{},\"no_bar\":{},\"no_mg\":{},\"quality\":[{}],\"variants\":[{}],\"no_whistles\":{},\"lod\":{},\"umpire\":{},\"hz\":{},\"no_legacy\":{},\"thin_s\":{}{overrides}}}",
        json_str(&o.scenario), c.time_limit_s, q(&c.quality[0]), q(&c.quality[1]), c.variant("no_bar"), c.variant("no_mg"), c.quality.iter().map(q).collect::<Vec<_>>().join(","), variants.join(","), c.no_whistles, e.lod, umpire_json(&e.umpire), o.hz, o.no_legacy, o.thin)
}

#[cfg(test)]
mod tests;
