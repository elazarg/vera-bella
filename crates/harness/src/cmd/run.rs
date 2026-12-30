//! `rb run`: one engagement, its summary and timeline.
use super::{Command, Group};
use crate::opts::{experiment, scenario, sim_opts};
use crate::{build, export::options_json, mem, report::report, runner::run_one};
use rb_core::events::Event;

pub const CMD: Command = Command { name: "run", group: Group::Sim, run: main, help:
"  rb run    [--seed N] [variant flags] [--log]      one engagement, summary and timeline
            [--profile] [--quiet]                   per-stage timers; no verbose event log
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    let exp = experiment(&a, &scenario(&a), a.cfg.seed);
    println!("# build {}", build());
    println!("# options-json {}", options_json(&a, &exp, false));
    let (sim, r) = run_one(&a, a.cfg.seed, true);
    if a.log { timeline(&sim); }
    report(&format!("seed {}", r.seed), &[r.clone()]);
    if let Some(p) = &sim.prof { print!("{}", p.report(r.duration_s, sim.w.persons.len())); }
    println!("  outcome: {:?} after {:.0} s", r.outcome, r.duration_s);
    if let Some(m) = &sim.end_met {
        let how = if m.deadline_rule { "deadline result" }
            else if m.run_on_cut(sim.w.t) { "follow-up cut short" }
            else { "rule met" };
        println!("  {how} · {} at {} s · limit {} s · gallery {} s", m.label, m.t, m.limit_s, m.gallery_s);
    }
    println!("  memory: {} for {} men; {:.0} simulated s per wall s", mem::peak_rss(), sim.w.persons.len(), r.duration_s / r.cpu_s.max(1e-9));
}

fn timeline(sim: &rb_sim::Sim) {
    let w = &sim.w;
    let name = |p: rb_core::PersonId| { let x = w.person(p); format!("{} {}", w.unit(x.unit).name, x.name) };
    for (event_index, e) in w.log.events.iter().enumerate() {
        let line = match e {
            Event::Hit { t, shooter, victim, region, range_m, .. } => Some((*t, format!("HIT     {} hits {} ({:?}) at {:.0} m", name(*shooter), name(*victim), region, range_m))),
            Event::Wounded { t, who, region, ais } => Some((*t, format!("WOUND   {} {:?} AIS {}", name(*who), region, ais))),
            Event::Incapacitated { t, who } => Some((*t, format!("DOWN    {}", name(*who)))),
            Event::Died { t, who } => Some((*t, format!("DIED    {}", name(*who)))),
            Event::NerveChange { t, who, from, to } => Some((*t, format!("NERVE   {} {:?} -> {:?}", name(*who), from, to))),
            Event::MsgSent { t, sender, channel, summary, .. } => Some((*t, format!("SAY     {} via {:?}: {}", name(*sender), channel, summary))),
            Event::MsgLost { t, why, .. } => Some((*t, format!("LOST    message ({why})"))),
            Event::Succession { t, unit, new_leader } => Some((*t, format!("COMMAND {} now led by {}", w.unit(*unit).name, name(*new_leader)))),
            Event::Surrendered { t, who } => Some((*t, match crate::export::prisoners::captor(&w.log.events, event_index) {
                Some(by) => format!("CAPTURE {} taken prisoner by {}", name(*who), name(by)),
                None => format!("SURRENDER {} surrenders", name(*who)),
            })),
            Event::FidelityChange { t, unit, to } => Some((*t, format!("LOD     {} -> {:?}", w.unit(*unit).name, to))),
            Event::Grenade { t, thrower, .. } => Some((*t, format!("GRENADE {}", name(*thrower)))),
            Event::Note { t, text, .. } => Some((*t, format!("NOTE    {text}"))),
            // Vehicles (docs/14).
            Event::PlatformShot { t, platform, by, round, aim, from, .. } => Some((*t, format!("GUN     {} ({}) fires {} at {:.0} m", w.platforms[platform.0 as usize].name, name(*by), round, from.dist(*aim)))),
            Event::PlatformHit { t, platform, by, round, part, face, los_mm, pen_mm, perforated, range_m } => Some((*t, format!("STRIKE  {} hit by {} ({}) on {:?} {:?} at {:.0} m: armour {:.0} mm, pen {:.0} mm, {}",
                w.platforms[platform.0 as usize].name, name(*by), round, part, face, range_m, los_mm, pen_mm, if *perforated { "PERFORATED" } else { "stopped" }))),
            Event::PlatformState { t, platform, what } => Some((*t, format!("VEHICLE {} {what}", w.platforms[platform.0 as usize].name))),
            Event::Boarded { t, who, platform, .. } => Some((*t, format!("BOARD   {} into {}", name(*who), w.platforms[platform.0 as usize].name))),
            Event::Dismounted { t, who, platform } => Some((*t, format!("BAIL    {} out of {}", name(*who), w.platforms[platform.0 as usize].name))),
            Event::RunOver { t, platform, who } => Some((*t, format!("RUNOVER {} by {}", name(*who), w.platforms[platform.0 as usize].name))),
            Event::Missile { t, serial, platform, by, what, at } => Some((*t, format!("MISSILE #{serial} of {} ({}): {what} at ({:.0}, {:.0}, {:.1})", w.platforms[platform.0 as usize].name, name(*by), at.x, at.y, at.z))),
            Event::WallDamaged { t, at, state, open_m } => Some((*t, format!("WALL    {} at ({:.0}, {:.0}), {:.1} m open", rb_core::terrain::wall_state_name(*state), at.x, at.y, open_m))),
            _ => None,
        };
        if let Some((t, l)) = line { println!("{:>4}:{:04.1}  {l}", (t / 60.0) as u32, t % 60.0); }
    }
    for p in &w.platforms {
        let ty = w.catalogue.platform(p.ty);
        let (count, perf) = (p.impacts.count, p.impacts.perforations);
        let dead: Vec<&str> = ty.components.iter().zip(&p.components).filter(|(_, s)| **s != rb_core::platform::CompState::Ok).map(|(c, _)| c.name).collect();
        let crew = p.crew.iter().flatten().filter(|c| w.aboard_of(**c).is_some() && w.person(**c).can_act()).count();
        println!("  vehicle {}: at ({:.0}, {:.0}) heading {:.0} deg, {count} hits ({perf} perforated), crew able aboard {crew}, {}{}{}, parts out: {:?}", p.name, p.pos.x, p.pos.y, p.heading.to_degrees(),
            if p.destroyed { "destroyed" } else if p.knocked_out { "knocked out" } else { "running" }, if p.burning.is_some() { ", burning" } else { "" }, if p.coarse { ", coarse" } else { "" }, dead);
    }
}
