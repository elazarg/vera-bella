//! Battalion-scale participation experiment with a replay for seed one.
use super::{Command, Group};
use crate::devtools::die;
use rb_sim::formation_day::{Day, STEP};
use std::fmt::Write;
pub const CMD:Command=Command{
    name:"formation-day",group:Group::Sim,run:main,
    help:"  rb formation-day [--staggered] [--size N] [--runs N] [--out NEW.json]  Gumbinnen, ten paired variants\n",
};

fn main(args: &[String]) {
    let mut args = args[1..].iter();
    let (mut size, mut runs, mut output) = (800usize, 16u64, None);
    let mut staggered = false;
    while let Some(k) = args.next() {
        if k == "--staggered" && !staggered {
            staggered = true;
            continue;
        }
        let v = args.next().unwrap_or_else(|| die(CMD.help));
        match k.as_str() {
            "--size" => size = v.parse().unwrap_or_else(|_| die(CMD.help)),
            "--runs" => runs = v.parse().unwrap_or_else(|_| die(CMD.help)),
            "--out" if output.is_none() => output = Some(v),
            _ => die(CMD.help),
        }
    }
    if !(1..=64).contains(&runs) {
        die(CMD.help)
    }
    let mut d = Day::parse(include_str!(
        "../../../../data/formation/gumbinnen-1914.toml"
    ))
    .unwrap_or_else(|e| die(&e.to_string()));
    d.staggered = staggered;
    let version = if staggered { 5 } else { 3 };
    let mut json=format!("{{\"schema\":{version},\"size\":{size},\"totals\":{:?},\"split\":{:?},\"alt\":{:?},\"start\":{},\"end\":{},\"open\":{:?},\"step\":{STEP},\"runs\":[",d.totals,d.split,d.alternative,d.start,d.end,d.open);
    for seed in 1..=runs {
        for alternative in [false, true] {
            for ch in rb_sim::formation_day::Channel::ALL {
                let r = d
                    .run(seed, size, ch, alternative)
                    .unwrap_or_else(|e| die(&e.to_string()));
                write!(json,"{{\"seed\":{seed},\"channel\":\"{ch:?}\",\"alternative\":{alternative},\"person_steps\":{},\"interruptions\":{},\"receipts\":{},\"confirmations\":{},\"excess\":{}",r.person_steps,r.interruptions,r.receipts,r.confirmations,r.excess).unwrap();
                write!(
                    json,
                    r#","eligible_pairs":{},"joint_starts":{},"expected_starts":{},"retained":{}"#,
                    r.eligible_pairs, r.joint_starts, r.expected_starts, r.retained
                )
                .unwrap();
                if staggered {
                    write!(
                        json,
                        r#","minute_pairs":{},"minute_starts":{},"minute_expected":{}"#,
                        r.minute_pairs, r.minute_starts, r.minute_expected
                    )
                    .unwrap();
                }
                if seed == 1 {
                    if staggered {
                        write!(json, r#","slots":{:?}"#, r.slots).unwrap();
                    }
                    write!(json, ",\"frames\":{:?},\"sample\":{:?}", r.frames, r.sample).unwrap();
                }
                json.push_str("},");
            }
        }
    }
    json.pop();
    json.push_str("]}\n");
    if let Some(path) = output {
        use std::io::Write;
        std::fs::File::create_new(path)
            .and_then(|mut f| f.write_all(json.as_bytes()))
            .unwrap_or_else(|e| die(&e.to_string()));
    } else {
        print!("{json}")
    }
}
