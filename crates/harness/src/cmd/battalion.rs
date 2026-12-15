//! Observer ledgers for the paired medical battalion exercise.
//! Cargo manifests, rosters and undelivered slips never feed the desk.
use super::{Command, Group};
use crate::{build, devtools::die, export::json_str};
use rb_sim::battalion::{self, Link, Run, Variant, CLOSE, INITIAL, LOAD, RELIEF, STEP};
use std::fmt::{Display, Write};

pub const CMD: Command=Command{
    name:"battalion",group:Group::Sim,run:main,
    help:"  rb battalion [--seed N] [--variant NAME]          two-hour medical battalion, JSON ledger\n                                                    normal, messengers, no-dispatch, half-fleet, detailed\n  rb battalion --compare                             paired seeds 1–32, one JSON ledger per line\n"
};

fn main(args: &[String]) {
    let mut args = args[1..].iter();
    let (mut seed, mut variant, mut compare) = (None, None, false);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--seed" if seed.is_none() => {
                seed = Some(
                    args.next()
                        .and_then(|s| s.parse::<u64>().ok())
                        .unwrap_or_else(|| die(CMD.help)),
                )
            }
            "--variant" if variant.is_none() => {
                let name = args.next().unwrap_or_else(|| die(CMD.help));
                variant = Some(
                    Variant::ALL
                        .into_iter()
                        .find(|v| v.name() == name)
                        .unwrap_or_else(|| die(CMD.help)),
                );
            }
            "--compare" if !compare => compare = true,
            _ => die(CMD.help),
        }
    }
    if compare {
        if seed.is_some() || variant.is_some() {
            die(CMD.help)
        }
        for i in 1..=32 {
            for v in Variant::ALL {
                println!("{}", ledger(&battalion::run(i, v)));
            }
        }
    } else {
        println!(
            "{}",
            ledger(&battalion::run(
                seed.unwrap_or(1),
                variant.unwrap_or(Variant::Normal)
            ))
        );
    }
}

fn opt(n: Option<impl Display>) -> String {
    n.map_or_else(|| "null".into(), |k| k.to_string())
}

fn array<T>(items: &[T], mut row: impl FnMut(&T) -> String) -> String {
    let mut s = String::from("[");
    for (i, x) in items.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        s.push_str(&row(x));
    }
    s.push(']');
    s
}

fn ledger(r: &Run) -> String {
    let mut s = String::new();
    write!(s,r#"{{"build":{},"seed":{},"variant":"{}","step":{STEP},"close":{CLOSE},"relief":{RELIEF},"load":{LOAD},"initial":{INITIAL:?}"#,json_str(&build()),r.world.seed,r.variant.name()).unwrap();
    let units = array(&r.world.units, |u| {
        format!(
            r#"{{"name":{},"parent":{},"level":"{:?}"}}"#,
            json_str(&u.name),
            opt(u.parent.map(|p| p.0)),
            u.echelon
        )
    });
    let people = array(&r.world.persons, |p| {
        format!(
            r#"{{"name":{},"unit":{},"kj":{:.2}}}"#,
            json_str(&p.name),
            p.unit.0,
            p.physio.energy_kj
        )
    });
    let crews = array(&r.crews, |c| {
        format!(
            r#"{{"role":"{:?}","home":{},"members":{:?}}}"#,
            c.role,
            c.home,
            c.members.iter().map(|p| p.0).collect::<Vec<_>>()
        )
    });
    write!(s, r#","units":{units},"people":{people},"crews":{crews}"#).unwrap();
    let reports = array(&r.reports, |p| {
        let a = p.reading;
        let (channel, runner) = match p.link {
            Link::Radio => ("radio", None),
            Link::Runner(c) => ("runner", Some(c)),
            Link::NoCourier => ("unavailable", None),
        };
        format!(
            r#"{{"company":{},"author":{},"at":{},"stock":{},"waiting":{},"received":{},"channel":"{channel}","runner":{},"arrived":{},"accepted":{}}}"#,
            a.company,
            p.author.0,
            a.at,
            a.stock,
            a.waiting,
            a.received,
            opt(runner),
            opt(p.arrived),
            p.accepted
        )
    });
    let duties = array(&r.duties, |d| {
        format!(
            r#"{{"crew":{},"start":{},"turn":{},"end":{},"cases":{:?},"paper":{}}}"#,
            d.crew,
            d.start,
            opt(d.turn),
            opt(d.end),
            d.cases,
            opt(d.paper)
        )
    });
    let cases = array(&r.cases, |c| {
        format!(r#"{{"company":{},"times":{:?}}}"#, c.company, c.times)
    });
    let frames = array(&r.frames, |f| {
        format!(
            r#"{{"at":{},"stock":{:?},"road":{},"stages":{:?},"papers":{},"onDuty":{},"officer":{}}}"#,
            f.at,
            f.stock,
            f.in_transit,
            f.stages,
            array(&f.papers, |&id| opt(id)),
            f.on_duty,
            f.officer.0
        )
    });
    write!(
        s,
        r#","reports":{reports},"duties":{duties},"cases":{cases},"frames":{frames}}}"#
    )
    .unwrap();
    s
}
