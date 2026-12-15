//! Run the four field day exercises on matched seeds. Keep unfinished lanes
//! and failed transfers in both reports.
use super::{Command, Group};
use crate::devtools::die;
use crate::export::{json_str, replay::write_exercise};
use rb_sim::drills::grounds::{Mark, PAINT, START, WARNING};
use rb_sim::experiment::Experiment;
use rb_sim::scenario::{find, ScenarioConfig};

pub const CMD: Command = Command {
    name: "grounds",
    group: Group::Sim,
    help: "  rb grounds [--seed N] [--runs N] [--json]         field day, four courses × four conditions per seed\n",
    run: main,
};

fn main(args: &[String]) {
    let mut args = args[1..].iter();
    let (mut seed, mut runs, mut json) = (None, None, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--json" if !json => json = true,
            "--seed" | "--runs" => {
                let dest = if a == "--seed" { &mut seed } else { &mut runs };
                if dest.is_some() {
                    die(CMD.help);
                }
                *dest = Some(
                    args.next()
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or_else(|| die(CMD.help)),
                );
            }
            _ => die(CMD.help),
        }
    }
    let first = seed.unwrap_or(1);
    let n = runs.unwrap_or(1);
    if n == 0 || first.checked_add(n - 1).is_none() {
        die(CMD.help);
    }
    if json {
        print!(r#"{{"build":{},"runs":["#, json_str(crate::BUILD_ID));
    } else {
        println!(
            "# build {}   elapsed seconds from the start signal, including penalties",
            crate::BUILD_ID
        );
        println!("seed  course    briefing  paint  lane  seconds  work_kJ  amber  tags  result");
    }
    let mut comma = false;
    for course in ["shuttle", "pack", "relay", "dispatch"] {
        let name = format!("drill-ground-{course}");
        let sc = find(&name).unwrap_or_else(|| die(&format!("missing course {name}")));
        if let Err(e) = rb_sim::pack::select_for(&sc) {
            die(&e.to_string());
        }
        let terrain = (sc.terrain)();
        for seed in first..=first + (n - 1) {
            for briefing in ["practice", WARNING] {
                for paint in [false, true] {
                    let mut cfg = ScenarioConfig {
                        seed,
                        time_limit_s: sc.gallery_limit_s,
                        ..Default::default()
                    };
                    if briefing == WARNING {
                        cfg.set_variant(WARNING);
                    }
                    if paint {
                        cfg.set_variant(PAINT);
                    }
                    let ex = Experiment::resolve(&sc, &cfg, false, &Default::default());
                    let (sim, summary) = ex.run(&terrain, false, false);
                    let result = &summary.rec.end_rule;
                    if json {
                        if comma {
                            print!(",");
                        }
                        comma = true;
                        let mut s = format!(
                            r#"{{"seed":{seed},"scenario":{},"result":{},"duration":{:.1}"#,
                            json_str(&name),
                            json_str(result),
                            sim.w.t
                        );
                        write_exercise(&mut s, &sim);
                        print!("{s}}}");
                    } else {
                        let mode = if paint { "on" } else { "off" };
                        for (i, lane) in sim.grounds.as_ref().unwrap().lanes.iter().enumerate() {
                            let count = |m| lane.records.iter().filter(|r| r.mark == m).count();
                            let time = lane
                                .finish()
                                .map_or("DNF".into(), |t| format!("{:.1}", t - START));
                            println!("{seed:4}  {course:8}  {briefing:9} {mode:5}  {:4}  {time:>7}  {:7.2}  {:5}  {:4}  {result}",
                                i+1, lane.work_kj, count(Mark::Colour), count(Mark::Tag));
                        }
                    }
                }
            }
        }
    }
    if json {
        println!("]}}");
    }
}
