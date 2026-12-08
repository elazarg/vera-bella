//! rb: the command-line harness (crate `rb_harness`). This file is the dispatch table: one line
//! per subcommand (`cmd/<name>.rs`), in `rb --help` order within each group.
use rb_harness::cmd::{self, Command};

const COMMANDS: &[&Command] = &[
    &cmd::run::CMD,
    &cmd::batch::CMD,
    &cmd::ab::CMD,
    &cmd::replay::CMD,
    &cmd::gallery::CMD,
    &cmd::validate::CMD,
    &cmd::lodcheck::CMD,
    &cmd::scale::CMD,
    &cmd::probe::CMD,
    &cmd::facing::CMD,
    &cmd::cqb::CMD,
    &cmd::drill::CMD,
    &cmd::trace::CMD,
    &cmd::fingerprint::CMD,
    &cmd::xab::CMD,
    &cmd::memo::CMD,
    &cmd::validate_quick::CMD,
    &cmd::fingerprint::ONE,
];

fn main() { rb_harness::dispatch(COMMANDS) }
