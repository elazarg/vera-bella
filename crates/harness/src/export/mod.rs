//! The run exports the viewer reads (render/SCHEMA.md; co-owned with the viewer: change both
//! together, and never the format without a schema note): the replay JSON ([`replay`]), its
//! order trace ([`trace`]) and era/light meta ([`era_meta`]), and the effective options
//! ([`options_json`]) written in replay headers and in the `# options-json` line of text runs.
use crate::opts::{quality_name, Opts};
use rb_sim::experiment::Experiment;
use rb_sim::scenario::Quality;

pub mod era_meta;
pub mod replay;
pub mod trace;

/// The scheduled interventions as JSON (`null`: none).
pub fn umpire_json(u: &rb_sim::drills::Umpire) -> String {
    if !u.active() { return "null".into() }
    let calls: Vec<String> = u.calls.iter().map(|c| format!("{{\"at\":{},\"role\":{},\"kill\":{}}}", c.at, c.role.map_or("null".into(), |b| format!("\"{}\"", b.name())), c.kill)).collect();
    format!("{{\"rate_s\":{},\"calls\":[{}],\"side\":{}}}", u.rate_s.map_or("null".into(), |r| r.to_string()), calls.join(","), u.side.map_or("null".into(), |s| s.0.to_string()))
}

/// Every effective option of a run (defaults included), as JSON, from the resolved experiment
/// `e` (`lod` is the policy in effect, `umpire` the scheduled interventions). `batch`: the
/// header of a batch (then `seed0` and `runs` are given instead of the seed).
pub fn options_json(o: &Opts, e: &Experiment, batch: bool) -> String {
    let c = &e.cfg;
    let q = |q: &Quality| format!("{{\"name\":\"{}\",\"hold_mrad\":{},\"training_months\":{},\"proficiency\":{},\"cohesion\":{}}}", quality_name(q), q.hold_mrad, q.training_months, q.proficiency, q.cohesion);
    let seeds = if batch { format!("\"seed0\":{},\"runs\":{}", o.seed0, o.runs) } else { format!("\"seed\":{}", c.seed) };
    // (`us_quality`/`ger_quality`, `no_bar`/`no_mg`: the older keys, sides 0 and 1 and two of
    // the variants, kept for replay diffs and older readers; `quality` and `variants` are the
    // neutral form)
    let variants: Vec<String> = c.variants.iter().map(|v| format!("\"{v}\"")).collect();
    format!("{{\"scenario\":\"{}\",{seeds},\"time_limit_s\":{},\"us_quality\":{},\"ger_quality\":{},\"no_bar\":{},\"no_mg\":{},\"quality\":[{}],\"variants\":[{}],\"no_whistles\":{},\"lod\":{},\"umpire\":{},\"hz\":{},\"no_legacy\":{},\"thin_s\":{}}}",
        o.scenario, c.time_limit_s, q(&c.quality[0]), q(&c.quality[1]), c.variant("no_bar"), c.variant("no_mg"), c.quality.iter().map(q).collect::<Vec<_>>().join(","), variants.join(","), c.no_whistles, e.lod, umpire_json(&e.umpire), o.hz, o.no_legacy, o.thin)
}

#[cfg(test)]
mod tests;
