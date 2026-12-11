//! `rb belief-track [--seed N] [--every S]`: what each person believes of the enemy bodies reported
//! to him (rb-core `Sighting`: count, arm, heading, when seen, when received) at fixed clock times,
//! next to the truth, and what his side still has in sight; then every scout's report sent and
//! received, with what it carried (docs/30: the information side of the model, results that say
//! how a fact got there, docs/18 §7).
use super::{Command, Group};
use crate::opts::{experiment, own_flag, scenarios, sim_opts_with};
use rb_core::events::Event;

pub const CMD: Command = Command { name: "belief-track", group: Group::Sim, run: main, help:
"  rb belief-track [--seed N] [--every S]           enemy bodies believed (count, arm, heading, seen
                                                    and received times) at clock times, the truth,
                                                    the scouts' reports sent and received
" };

const OWN: &[crate::opts::OwnFlag] = &[("--every", true)];

fn clock(t: f64) -> String { format!("{:>2}:{:04.1}", (t / 60.0).floor() as u32, t % 60.0) }
fn deg(h: Option<f64>) -> String { h.map_or("-".into(), |h| format!("{:.0}", (90.0 - h.to_degrees()).rem_euclid(360.0))) }

fn main(args: &[String]) {
    let (a, _) = sim_opts_with(args, OWN);
    let every: f64 = own_flag(&a, "--every").map_or(120.0, |s| s.parse().unwrap_or_else(|_| crate::opts::usage()));
    let sc = &scenarios(&a)[0];
    let e = experiment(&a, sc, a.cfg.seed);
    let mut sim = e.sim(&(sc.terrain)(), true);
    println!("# belief-track {} seed {} every {every} s (bearings: compass degrees the body goes toward; times m:ss)", sc.name, a.cfg.seed);
    let mut next = 0.0;
    let mut seen_by_side: Vec<std::collections::BTreeSet<u32>> = vec![Default::default(); 2];
    loop {
        let end = e.advance(&mut sim);
        let w = &sim.w;
        if rb_sim::experiment::Experiment::end_check_due(&sim) {
            for p in &w.persons {
                if !p.can_act() { continue }
                for c in p.belief.contacts.iter().filter(|c| c.visible && c.side.is_none_or(|s| s != p.side) && (c.key.0 as usize) < w.persons.len()) {
                    if w.person(rb_core::PersonId(c.key.0)).side != p.side { seen_by_side[p.side.0 as usize & 1].insert(c.key.0); }
                }
            }
        }
        if w.t + 1e-9 >= next || end.is_some() {
            next += every;
            // the truth: each side's men up, their middle and mean heading of those moving
            for side in 0..2u8 {
                let men: Vec<&rb_core::person::Person> = w.persons.iter().filter(|p| p.side.0 == side && p.can_act()).collect();
                if men.is_empty() { continue }
                let mid = men.iter().fold(rb_core::V2::ZERO, |s, p| s + p.pos) * (1.0 / men.len() as f64);
                let v = men.iter().fold(rb_core::V2::ZERO, |s, p| s + p.vel);
                let head = (v.len() > 0.1 * men.len() as f64).then(|| v.angle());
                let mounted = men.iter().filter(|p| w.mounted(p.id).is_some()).count();
                println!("{} TRUTH side {side}: {} up ({} mounted), middle ({:.0}, {:.0}), going {}", clock(w.t), men.len(), mounted, mid.x, mid.y, deg(head));
            }
            for side in 0..2usize {
                let now: std::collections::BTreeSet<u32> = w.persons.iter().filter(|p| p.side.0 as usize == side && p.can_act())
                    .flat_map(|p| p.belief.contacts.iter().filter(|c| c.visible && (c.key.0 as usize) < w.persons.len() && w.person(rb_core::PersonId(c.key.0)).side.0 as usize != side).map(|c| c.key.0)).collect();
                let eyes = w.persons.iter().filter(|p| p.side.0 as usize == side && p.can_act() && p.belief.contacts.iter().any(|c| c.visible && (c.key.0 as usize) < w.persons.len() && w.person(rb_core::PersonId(c.key.0)).side.0 as usize != side)).count();
                if !now.is_empty() || !seen_by_side[side].is_empty() { println!("{} SIGHT side {side}: {} men with an enemy in sight, {} enemy in sight now, {} seen so far", clock(w.t), eyes, now.len(), seen_by_side[side].len()); }
            }
            for p in &w.persons {
                for s in &p.belief.sightings {
                    println!("{} BELIEF #{} {}: from #{} (witness #{}): {} men ({} mounted) at ({:.0}, {:.0}) ±{:.0}, head ({:.0}, {:.0}), going {}, seen {}-{}{}, received {} (age when received {:.0} s, now {:.0} s)",
                        clock(w.t), p.id.0, p.name, s.sender.0, s.witness.0, s.count, s.mounted, s.at.x, s.at.y, s.err_m, s.head.x, s.head.y, deg(s.heading), clock(s.first_seen), clock(s.observed_at),
                        if s.complete { ", count complete" } else { "" }, clock(s.received_at), s.received_at - s.observed_at, w.t - s.observed_at);
                }
            }
        }
        if end.is_some() { break }
    }
    let w = &sim.w;
    println!("# reports");
    let mut carried = std::collections::BTreeMap::new();
    for ev in &w.log.events {
        if let Event::MsgSent { t, id, sender, channel, .. } = ev {
            carried.insert(id.0, (*t, *sender, *channel));
        }
    }
    // What each report carried: from the receiver's record (the content is not in the event log).
    for ev in &w.log.events {
        match ev {
            Event::MsgSent { t, id, sender, channel: rb_core::c2::Channel::Runner { messenger }, summary, .. } =>
                println!("{} SENT msg {} by #{} {}: runner #{} ({}), {summary}", clock(*t), id.0, sender.0, w.person(*sender).name, messenger.0, w.person(*messenger).name),
            Event::MsgReceived { t, id, receiver, quality, .. } if carried.get(&id.0).is_some_and(|c| matches!(c.2, rb_core::c2::Channel::Runner { .. })) =>
                println!("{} RECEIVED msg {} by #{} {} ({:?}), sent {} ({:.0} s on the way)", clock(*t), id.0, receiver.0, w.person(*receiver).name, quality, clock(carried[&id.0].0), t - carried[&id.0].0),
            Event::MsgLost { t, id, why, .. } if carried.get(&id.0).is_some_and(|c| matches!(c.2, rb_core::c2::Channel::Runner { .. })) =>
                println!("{} LOST msg {} ({why})", clock(*t), id.0),
            _ => {}
        }
    }
    println!("# end {}", clock(w.t));
}
