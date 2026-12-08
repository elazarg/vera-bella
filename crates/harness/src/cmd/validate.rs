//! `rb validate`: engagement-level bands over all scenarios (docs/03); the metrics are in
//! `crate::validate`.
use super::{Command, Group};
use crate::{opts::sim_opts, runner::run_other_packs};

pub const CMD: Command = Command { name: "validate", group: Group::Sim, run: main, help:
"  rb validate [--runs N]                            engagement-level bands over all scenarios (docs/03)
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    crate::validate::run(&a);
    run_other_packs(&a, args, true);
}
