//! `rb cqb`: the close-combat test beds (rb-sim `exercises`).
use super::{Command, Group};
use crate::{build, opts::sim_opts};
use rb_sim::scenario::ScenarioConfig;

pub const CMD: Command = Command { name: "cqb", group: Group::Sim, run: main, help:
"  rb cqb    [--runs N] [--seed0 N] [--scenario cqb-NAME] close-combat exercises: expectation, outcome, who saw
            [--limit S]                             and fired first, P(hit) per round by weapon, state and
                                                    range, grenades, entry (default all cqb-*, 180 s limit)
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    // Close-combat test beds (rb-sim `exercises`): each exercise with the result next to
    // what was expected of it before it was first run.
    println!("# build {}", build());
    let limit = if a.cfg.time_limit_s == ScenarioConfig::default().time_limit_s { 180.0 } else { a.cfg.time_limit_s };
    let runs = if a.runs == 200 { 48 } else { a.runs };
    let names: Vec<&str> = rb_sim::exercises::EXPECT.iter().map(|x| x.0).filter(|n| a.scenario == "hedgerow" || a.scenario == "all" || *n == a.scenario).collect();
    for n in names { print!("{}", rb_sim::exercises::batch(n, runs, a.seed0, limit).report(n)); }
}
