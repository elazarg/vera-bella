//! rb: command-line harness. Single runs, Monte Carlo batches, A/B comparisons with common
//! random numbers, replay export for the observer viewer, validation and the development tools.
//!
//! Layout (docs/09 WP 0.4): `cmd/<command>.rs` one file per subcommand, listed in the binary's
//! dispatch table (`src/main.rs`); [`opts`] the shared flags; [`export`] the replay and trace
//! JSON the viewer reads (render/SCHEMA.md); [`validate`] the validation metrics; [`runner`] and
//! [`report`] the runs and text report the commands share; [`devtools`] what the development
//! tools share; [`pool`] the worker threads.
pub mod cmd;
pub mod devtools;
pub mod export;
pub mod mem;
mod observer;
pub mod opts;
pub mod pool;
pub mod report;
pub mod runner;
pub mod validate;
#[cfg(test)]
mod experiment_tests;

// (`pool` names these at the crate root)
pub(crate) use opts::{experiment, Opts};

/// Build identity: git commit plus `-dirty` (see build.rs), or `unknown`.
pub const BUILD_ID: &str = env!("RB_BUILD_ID");

/// Raw process overrides, in the order used by rb-doctrine.
pub(crate) fn doctrine_overrides() -> [String; 2] {
    ["RB_DOCTRINE_OFF", "RB_DOCTRINE_ON"].map(|key| std::env::var(key).unwrap_or_default())
}

/// The run header's identity: build id and the era pack in use, id and hash (docs/06 §3.1). A
/// canonical run is (build, pack, scenario, seed, acts).
pub fn build() -> String {
    let mut stamp = format!("{BUILD_ID} · pack {}", rb_sim::pack::current().pack.stamp());
    let [off, on] = doctrine_overrides();
    if !off.is_empty() || !on.is_empty() {
        stamp.push_str(&format!(" · RB_DOCTRINE_OFF={off:?} RB_DOCTRINE_ON={on:?}"));
    }
    stamp
}

/// Run the command `std::env::args()` names from `commands` (the binary's dispatch table);
/// the usage text when there is none or it is unknown.
pub fn dispatch(commands: &'static [&'static cmd::Command]) {
    let _ = opts::COMMANDS.set(commands);
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(name) = args.first() else { opts::usage() };
    match commands.iter().find(|c| c.name == name.as_str()) {
        Some(c) => (c.run)(&args),
        None => opts::usage(),
    }
}
