//! The subcommands, one file each. A file here is a module of this tree by itself (build.rs
//! writes the `mod` lines from the directory); a file that is a command exports
//! `pub const CMD: Command`, which the binary's dispatch table (`src/main.rs`) lists, one line
//! per command. Adding a command is therefore one new file plus one line in that table.
//!
//! A command receives every argument, the command name first. Simulation commands read the
//! shared flags with `crate::opts::sim_opts` (or `sim_opts_with` for flags of their own); the
//! development tools parse their own.

/// A subcommand of `rb`.
pub struct Command {
    /// The name on the command line.
    pub name: &'static str,
    /// Where `rb --help` lists it.
    pub group: Group,
    /// Its lines in `rb --help`, each ending in a newline (two spaces, `rb NAME`, the flags,
    /// the description from column 53).
    pub help: &'static str,
    /// Run it: every argument, the command name first. Exits the process on errors.
    pub run: fn(&[String]),
}

/// The part of `rb --help` a command is listed in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    /// The simulation commands.
    Sim,
    /// Development tools (docs/08-dev-loop.md).
    Dev,
    /// Not listed (a child process's command).
    Hidden,
}

include!(concat!(env!("OUT_DIR"), "/cmd_mods.rs"));
