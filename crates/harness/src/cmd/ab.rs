//! `rb ab`: A vs B on common random numbers (the same seeds), within one build.
use super::{Command, Group};
use crate::opts::{experiment, options_line, scenario, sim_opts, usage};
use crate::{build, report::report, runner::batch};
use rb_sim::stats::RunSummary;

pub const CMD: Command = Command { name: "ab", group: Group::Sim, run: main, help:
"  rb ab     [--runs N] --b <variant flags>          A vs B on common random numbers
" };

fn main(args: &[String]) {
    let (a, b) = sim_opts(args);
    let b = b.unwrap_or_else(|| usage());
    // One era pack per process (it is loaded once, before any scenario is built): a
    // different pack for B would silently run with A's.
    if b.pack != a.pack || b.era != a.era { eprintln!("rb ab: B cannot use another era pack than A ({} vs {}); compare packs in two processes", b.pack.as_deref().or(b.era.as_deref()).unwrap_or("default"), a.pack.as_deref().or(a.era.as_deref()).unwrap_or("default")); std::process::exit(2) }
    // B's own pack choice (--era, --pack, or its scenario's pack) must resolve to A's, checked
    // before any seed runs: `select_pack` exits if B would need another pack in this process.
    crate::opts::select_pack(&b);
    let mut b = b; b.runs = a.runs; b.seed0 = a.seed0;
    let header = |o| options_line(o, &experiment(o, &scenario(o), o.seed0));
    let (ha, hb) = (header(&a), header(&b));
    println!("# build {}", build());
    println!("# A options {}", ha);
    println!("# B options {}", hb);
    let ra = batch(&a); let rb = batch(&b);
    report("A", &ra); report("B", &rb);
    // Paired differences on common random numbers.
    let d: Vec<f64> = ra.iter().zip(&rb).map(|(x, y)| y.sides[0].incapacitated as f64 - x.sides[0].incapacitated as f64).collect();
    let m = d.iter().sum::<f64>() / d.len() as f64;
    let sd = (d.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (d.len() as f64 - 1.0).max(1.0)).sqrt();
    println!("== paired B-A, US incapacitated: mean {m:+.2} ± {:.2} (95% CI)", 1.96 * sd / (d.len() as f64).sqrt());
    let win = |rs: &[RunSummary]| rs.iter().filter(|r| r.outcome.attacker_won()).count() as f64 / rs.len() as f64;
    println!("== attacker success: A {:.1}%  B {:.1}%", 100.0 * win(&ra), 100.0 * win(&rb));
}
