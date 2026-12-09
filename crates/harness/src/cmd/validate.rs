//! `rb validate`: engagement-level bands over all scenarios (docs/03); the metrics are in
//! `crate::validate`.
use super::{Command, Group};
use crate::{opts::sim_opts_with, runner::run_other_packs};

pub const CMD: Command = Command { name: "validate", group: Group::Sim, run: main, help:
"  rb validate [--runs N] [--stats]                  engagement-level bands over all scenarios (docs/03);
                                                    --stats: each band's sums too, full precision (validate-quick)
                                                    --only S[,S...]: only these scenarios of the selected pack
                                                    (--era ID) and their own bands; pack-wide bands are skipped
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts_with(args, &[("--stats", false), ("--only", true)]);
    crate::validate::run(&a);
    if crate::opts::own_flag(&a, "--only").is_none() { run_other_packs(&a, args, true) }
}
