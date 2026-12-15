//! The original workload and a separate, fully logged shore watch comparison.
#[path = "embark/watch.rs"]
mod watch;
use super::{Command, Group};
use crate::devtools::die;
use rb_sim::embark::Shift;
use std::fmt::Write;

pub const CMD:Command=Command{name:"embark",group:Group::Sim,run:main,
help:"  rb embark [FILE.toml] [--out NEW.json]            passenger transfer, four paired variants, 64 seeds
  rb embark --watch [--out NEW.json]                two shore teams, relief and paired report histories\n"};

fn main(args: &[String]) {
    let mut watch = false;
    let mut args = args[1..].iter();
    let (mut input, mut output) = (None, None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--watch" if !watch => watch = true,
            "--out" if output.is_none() => {
                output = Some(args.next().unwrap_or_else(|| die(CMD.help)))
            }
            p if !p.starts_with('-') && input.is_none() => input = Some(p),
            _ => die(CMD.help),
        }
    }
    let text = match input {
        None => include_str!("../../../../data/support/malo-1940.toml").to_string(),
        Some(_) if watch => die(CMD.help),
        Some(p) => std::fs::read_to_string(p).unwrap_or_else(|e| die(&e.to_string())),
    };
    let s = Shift::parse(&text).unwrap_or_else(|e| die(&e.to_string()));
    let json = if watch {
        watch::compare(&s)
    } else {
        original(&s)
    };
    if let Some(p) = output {
        use std::io::Write;
        std::fs::File::create_new(p)
            .and_then(|mut f| f.write_all(json.as_bytes()))
            .unwrap_or_else(|e| die(&e.to_string()));
    } else {
        print!("{json}")
    }
}

fn original(s: &Shift) -> String {
    let mut json = String::from("{\"schema\":1,\"runs\":[");
    for seed in 1..=64 {
        for (shared, wait) in [(false, false), (false, true), (true, false), (true, true)] {
            let r = s.simulate(seed, shared, wait);
            write!(json,"{{\"seed\":{seed},\"shared\":{shared},\"wait\":{wait},\"end\":{},\"people\":{},\"counts\":{:?},\"shore_person_s\":{},\"berth_boat_s\":{}",r.end,r.people,r.counts,r.shore_person_s,r.berth_boat_s).unwrap();
            if seed == 1 {
                write!(json, ",\"offshore\":{:?},\"trips\":[", r.offshore).unwrap();
                for t in &r.trips {
                    write!(
                        json,
                        "[{}, {}, {}, {:?}, {}, {}, {}],",
                        t.boat, t.launch, t.beach, t.boarded, t.alongside, t.start, t.handoff
                    )
                    .unwrap();
                }
                json.pop();
                json.push(']');
            }
            json.push_str("},");
        }
    }
    json.pop();
    json.push_str("]}\n");
    json
}
