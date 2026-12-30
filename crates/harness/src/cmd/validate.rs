//! `rb validate`: measurements and reference ranges for review the metrics are in
//! `crate::validate`.
use super::{Command, Group};
use crate::{opts::sim_opts_with, runner::run_other_packs};

pub const CMD: Command = Command { name: "validate", group: Group::Sim, run: main, help:
"  rb validate [--runs N] [--seed0 N]               measurements and reference ranges for review
            [--stats]                              full precision statistics, experiment and per-seed evidence
            [--only S[,S...]]                      run only these scenarios and skip pack-wide bands
                                                    select the pack with --era ID or --pack DIR
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts_with(args, &[("--stats", false), ("--only", true)]);
    crate::validate::run(&a);
    if crate::opts::own_flag(&a, "--only").is_none() { run_other_packs(&a, args, true) }
}
