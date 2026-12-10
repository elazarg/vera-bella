//! `rb memo`: a deterministic command through the result cache.
use super::{Command, Group};
use crate::devtools::{die, tool_opts, Bin, Cache};

pub const CMD: Command = Command { name: "memo", group: Group::Dev, run: main, help:
"  rb memo [--bin RB] -- COMMAND ARGS                a deterministic command through the result cache
" };

const MEMO_USAGE: &str = "rb memo [--bin RB] [--no-cache] -- COMMAND [ARGS...]
  run `RB COMMAND ARGS` (default RB: this binary) through the result cache and print its
  standard output: the same binary bytes and arguments give the stored output at once.
  For deterministic commands only (validate, batch, cqb, drill, lodcheck, run).";

fn main(args: &[String]) {
    let args = &args[1..];
    let Some(sep) = args.iter().position(|a| a == "--") else { println!("{MEMO_USAGE}"); return };
    let o = tool_opts(&args[..sep], 0, None);
    let bin = Bin::new(o.bins.get("--bin").map(String::as_str));
    let cache = Cache::new(o.cache);
    let cmd = &args[sep + 1..];
    if cmd.is_empty() { die(MEMO_USAGE) }
    if cache.get(&bin, "memo", cmd).is_some() { eprintln!("memo: stored result of {} {}", bin.path.display(), cmd.join(" ")); }
    match bin.cached(&cache, "memo", cmd, &|out| Ok(out.to_string())) {
        Ok(out) => { print!("{out}"); cache.prune(); }
        Err(e) => die(&e),
    }
}
