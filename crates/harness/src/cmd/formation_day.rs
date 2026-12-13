//! Battalion-scale participation experiment with a replay for seed one.
use super::{Command, Group};
use crate::devtools::die;
use rb_sim::formation_day::{Day, STEP};
use std::fmt::Write;
pub const CMD:Command=Command{
    name:"formation-day",group:Group::Sim,run:main,
    help:"  rb formation-day [--size N] [--runs N] [--out NEW.json]  Gumbinnen, four paired variants\n",
};

fn main(args: &[String]) {
    let mut args = args[1..].iter();
    let (mut size, mut runs, mut output) = (800usize, 16u64, None);
    while let Some(k) = args.next() {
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
    let d = Day::parse(include_str!(
        "../../../../data/formation/gumbinnen-1914.toml"
    ))
    .unwrap_or_else(|e| die(&e.to_string()));
    let mut json=format!("{{\"schema\":1,\"size\":{size},\"totals\":{:?},\"split\":{:?},\"alt\":{:?},\"start\":{},\"end\":{},\"open\":{:?},\"step\":{STEP},\"runs\":[",d.totals,d.split,d.alternative,d.start,d.end,d.open);
    for seed in 1..=runs {
        for (sharing, alternative) in [(true, false), (false, false), (true, true), (false, true)] {
            let r = d
                .run(seed, size, sharing, alternative)
                .unwrap_or_else(|e| die(&e.to_string()));
            let first = r
                .first
                .map(|x| x.map_or("null".to_string(), |n| n.to_string()));
            write!(json,"{{\"seed\":{seed},\"sharing\":{sharing},\"alternative\":{alternative},\"first\":[{},{}],\"peak\":{:?},\"minutes\":{:?},\"person_steps\":{}",first[0],first[1],r.peak,r.minutes,r.person_steps).unwrap();
            if seed == 1 {
                write!(json, ",\"frames\":{:?}", r.frames).unwrap();
            }
            json.push_str("},");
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
