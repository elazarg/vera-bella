//! The Day Office. The same restricted snapshot feeds the Wasm and native hosts.
use super::{Command, Group};
use crate::{devtools::die, export::json_str};
use rb_sim::day::{self, Day, Input, Policy, DESK, DISTANCES, HAND_BACK};
use std::fmt::Write;

pub const CMD: Command=Command{
    name:"day",group:Group::Sim,run:main,
    help:"  rb day [--seed N] [--oldest] [--tape TICK:CODE,...]  run or replay the day office as JSON\n  rb day --compare | --bench                       paired shifts or walking reference checks\n",
};
fn main(args: &[String]) {
    let mut args = args[1..].iter();
    let (mut seed, mut tape, mut oldest, mut mode) = (None, None, false, None);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--compare" | "--bench" if mode.is_none() => mode = Some(a.as_str()),
            "--seed" if seed.is_none() => {
                seed = Some(
                    args.next()
                        .and_then(|v| v.parse::<u32>().ok())
                        .unwrap_or_else(|| die(CMD.help)),
                )
            }
            "--oldest" if !oldest => oldest = true,
            "--tape" if tape.is_none() => tape = Some(args.next().unwrap_or_else(|| die(CMD.help))),
            _ => die(CMD.help),
        }
    }
    if let Some(m) = mode {
        if seed.is_some() || tape.is_some() || oldest {
            die(CMD.help)
        }
        return if m == "--bench" { bench() } else { compare() };
    }
    let seed = seed.unwrap_or(1);
    let policy = if oldest {
        Policy::Oldest
    } else {
        Policy::Deadline
    };
    let inputs = match tape {
        None => vec![Input {
            seat: DESK,
            tick: 0,
            code: HAND_BACK,
        }],
        Some(t) => t
            .split(',')
            .map(|p| {
                let (tick, code) = p.split_once(':').unwrap_or_else(|| die(CMD.help));
                Input {
                    tick: tick.parse().unwrap_or_else(|_| die(CMD.help)),
                    seat: DESK,
                    code: code.parse().unwrap_or_else(|_| die(CMD.help)),
                }
            })
            .collect(),
    };
    let d = day::replay(seed.into(), policy, &inputs).unwrap_or_else(|e| die(e));
    println!("{}", snapshot(&d));
}

fn opt<T: std::fmt::Display>(n: Option<T>) -> String {
    n.map_or_else(|| "null".into(), |t| t.to_string())
}

/// There is deliberately no serializer for a live World here. A signed bag
/// can still be outstanding in the desk's account.
pub fn snapshot(d: &Day) -> String {
    let desk = d.desk();
    let mut s = format!(
        r#"{{"build":{},"pack":{},"seed":{},"policy":"{:?}","tick":{},"close":{},"human":{},"ready":{},"free":[{},{}],"distances":{:?},"jobs":["#,
        json_str(crate::BUILD_ID),
        json_str(&format!("{:016x}", rb_sim::pack::current().pack.hash)),
        d.seed(),
        d.policy(),
        desk.tick,
        day::CLOSE,
        desk.human,
        desk.ready(),
        desk.free(0),
        desk.free(1),
        DISTANCES
    );
    for t in &desk.tickets {
        if t.id > 0 {
            s.push(',')
        }
        write!(s,r#"{{"id":{},"site":{},"kg":{},"opened":{},"due":{},"bird":{},"courier":{},"issued":{},"ack":{},"reported":{}}}"#,
            t.id,t.site,t.kg,t.opened,t.due,opt(t.bird),opt(t.courier),opt(t.issued),opt(t.ack),opt(t.reported)).unwrap();
    }
    s.push(']');
    if let Some(r) = d.review() {
        write!(s,r#","review":{{"onTime":{},"late":{},"unsigned":{},"unconfirmed":{},"wait":{},"legs":["#,
            r.on_time,r.late,r.unsigned,r.unconfirmed,r.waiting_ticks).unwrap();
        for (i, l) in r.legs.iter().enumerate() {
            if i > 0 {
                s.push(',')
            }
            write!(
                s,
                r#"{{"called":{},"pickup":{},"reached":{},"started":{},"signed":{},"returned":{}}}"#,
                opt(l.called),
                opt(l.pickup),
                opt(l.reached),
                opt(l.started),
                opt(l.signed),
                opt(l.returned)
            )
            .unwrap();
        }
        s.push_str(r#"],"people":["#);
        for (i, p) in r.people.iter().enumerate() {
            if i > 0 {
                s.push(',')
            }
            write!(
                s,
                r#"{{"m":{:.3},"kJ":{:.3},"fatigue":{:.6},"endurance":{:.6},"bag":{}}}"#,
                p.metres,
                p.work_kj,
                p.fatigue,
                p.endurance,
                opt(p.bag)
            )
            .unwrap();
        }
        let tape = r
            .tape
            .iter()
            .map(|i| format!("{}:{}", i.tick, i.code))
            .collect::<Vec<_>>()
            .join(",");
        write!(s, r#"],"tape":"{tape}"}}"#).unwrap();
    }
    s.push('}');
    s
}

fn bench() {
    use rb_sim::physique::{gait_w, TERRAIN_ETA};
    println!(
        "# build {} · ordinary 5–25 m walking speed (m/s)",
        crate::BUILD_ID
    );
    let mut total = 0.;
    for seed in 1..=8 {
        let [a, b] = day::reference_walk(seed);
        println!("{seed}  {a:.5}  {b:.5}");
        total += a + b;
    }
    let m = total / 16.;
    println!(
        "mean {m:.5}, reference 1.434, difference {:+.5}, comparison interval 1.25–1.55",
        m - 1.434
    );
    for eta in [1., TERRAIN_ETA.v()] {
        let kg =
            [0., 15., 25., 35., 45.].map(|lb| if lb == 0. { 0. } else { 3.8 + lb * 0.45359237 });
        let w = kg.map(|l| gait_w(71.1, l, 1.25, 0., eta));
        let avg = kg.iter().sum::<f64>() / kg.len() as f64;
        let slope = kg.iter().zip(w).map(|(k, y)| (k - avg) * y).sum::<f64>()
            / kg.iter().map(|k| (k - avg).powi(2)).sum::<f64>();
        println!("eta {eta:.2}, kg {kg:.3?}, W {w:.2?}");
        println!(
            "slope {slope:.4} W/kg, reference 7.62, difference {:+.4}",
            slope - 7.62
        );
    }
}

fn compare() {
    println!(
        "# build {} · shift outcomes, queue wait in seconds",
        crate::BUILD_ID
    );
    println!("seed policy total on_time late unsigned signed_unconfirmed wait_s");
    let mut diff = Vec::new();
    for seed in 1..=8 {
        let scores = [Policy::Oldest, Policy::Deadline].map(|p| {
            let d = day::replay(
                seed,
                p,
                &[Input {
                    seat: DESK,
                    tick: 0,
                    code: HAND_BACK,
                }],
            )
            .unwrap();
            let r = d.review().unwrap();
            println!(
                "{seed} {p:?} {} {} {} {} {} {:.1}",
                r.legs.len(),
                r.on_time,
                r.late,
                r.unsigned,
                r.unconfirmed,
                r.waiting_ticks as f64 / 10.
            );
            r.on_time as f64
        });
        diff.push(scores[1] - scores[0]);
    }
    let n = diff.len() as f64;
    let mean = diff.iter().sum::<f64>() / n;
    let se = (diff.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n * (n - 1.))).sqrt();
    println!("# Deadline minus Oldest, on time per shift {mean:+.3}, paired SE {se:.3}");
}
