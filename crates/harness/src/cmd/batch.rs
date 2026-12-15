//! `rb batch`: Monte Carlo, aggregate statistics per scenario.
use super::{Command, Group};
use crate::opts::{experiment, options_line, scenarios, sim_opts};
use crate::{build, export::options_json, mem, pool, report::report, runner::{batch_sc, run_other_packs}};

pub const CMD: Command = Command { name: "batch", group: Group::Sim, run: main, help:
"  rb batch  [--runs N] [--seed0 N] [variant flags]  Monte Carlo, aggregate statistics
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    let selected = scenarios(&a);
    let exp = experiment(&a, &selected[0], a.seed0);
    println!("# build {}", build());
    println!("# options {}", options_line(&a, &exp));
    println!("# options-json {}", options_json(&a, &exp, true));
    for sc in selected {
        let start = std::time::Instant::now();
        let rs = batch_sc(&a, &sc);
        let wall = start.elapsed().as_secs_f64();
        report(&format!("{} — {}", sc.name, sc.summary), &rs);
        let workers = pool::threads().min(rs.len());
        println!("  memory: {} (process, {workers} workers); {:.0} simulated s per wall s", mem::peak_rss(), rs.iter().map(|r| r.duration_s).sum::<f64>() / wall.max(1e-9));
    }
    run_other_packs(&a, &args, a.scenario == "all");
}
