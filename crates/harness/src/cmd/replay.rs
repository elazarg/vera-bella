//! `rb replay`: export a replay (JSON, render/SCHEMA.md) for the viewer.
use super::{Command, Group};
use crate::export::replay::replay;
use crate::opts::sim_opts;
use std::io::Write;

pub const CMD: Command = Command { name: "replay", group: Group::Sim, run: main, help:
"  rb replay [--seed N] [variant flags] --out FILE   export a replay (JSON) for the viewer
            [--hz N] [--no-legacy] [--thin S]       schema v2 track rate (default 2); drop the v1 frames;
                                                    one track sample per S s in quiet stretches
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    let out = a.out.clone().unwrap_or_else(|| "out/replay.json".into());
    let json = replay(&a);
    if let Some(dir) = std::path::Path::new(&out).parent() { std::fs::create_dir_all(dir).ok(); }
    std::fs::File::create(&out).unwrap().write_all(json.as_bytes()).unwrap();
    eprintln!("wrote {out}");
}
