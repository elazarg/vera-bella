//! `rb trace`: per-person order trace (sent, received, adopted, reasons, refusals) and final
//! beliefs.
use super::{Command, Group};
use crate::export::trace::{addressee_name, channel_name};
use crate::opts::{experiment, scenario, sim_opts};
use crate::{build, export::options_json};
use rb_core::events::Event;
use std::collections::BTreeMap;

pub const CMD: Command = Command { name: "trace", group: Group::Sim, run: main, help:
"  rb trace  [--seed N] [variant flags]              per-person order trace (sent, received, adopted,
                                                    reasons, refusals) and final beliefs
" };

fn main(args: &[String]) {
    let (a, _) = sim_opts(args);
    println!("# build {}", build());
    let sc = &scenario(&a);
    let e = experiment(&a, sc, a.cfg.seed);
    println!("# options-json {}", options_json(&a, &e, false));
    let (sim, r) = e.run(&(sc.terrain)(), true, false);
    print_trace(&sim);
    println!("outcome: {:?} after {:.1} s", r.outcome, r.duration_s);
}

/// `rb trace`: for each person, what he sent, received, adopted, why he acted (reason changes)
/// and what was refused, in time order; for each order he sent, what he knows of its delivery
/// (an acknowledgement heard) next to the observer's record (receipt and adoption); his beliefs
/// at the end.
/// What a sender takes a reply to his order to mean, from its kind as he understood it.
fn heard_as(reply: Option<rb_core::c2::Reply>) -> &'static str {
    use rb_core::c2::Reply;
    match reply { Some(Reply::Ack) => "acknowledged", Some(Reply::Unable) => "reported unable", Some(Reply::SayAgain) => "asked again", None => "answered" }
}

fn print_trace(sim: &rb_sim::Sim) {
    use rb_core::c2::Reception;
    let w = &sim.w;
    let name = |p: rb_core::PersonId| { let x = w.person(p); format!("{} {}", w.unit(x.unit).name, x.name) };
    let mut sent: BTreeMap<u64, (f64, rb_core::PersonId, String, Option<u64>, Option<u64>, rb_core::c2::Addressee)> = BTreeMap::new();
    for e in &w.log.events {
        if let Event::MsgSent { t, id, sender, channel, summary, order, re, to, dur_s, .. } = e {
            sent.insert(id.0, (*t, *sender, format!("{} ({:.1} s): {}", channel_name(*channel), dur_s, summary), *order, re.map(|m| m.0), *to));
        }
    }
    let q = |r: &Reception| match r { Reception::Clear => "clear", Reception::Partial => "partial", Reception::Garbled => "garbled" };
    for p in &w.persons {
        let me = p.id;
        println!("\n#{} {}", me.0, name(me));
        let mut lines: Vec<(f64, String)> = Vec::new();
        for e in &w.log.events {
            let l = match e {
                Event::MsgSent { t, id, sender, .. } if *sender == me => Some((*t, format!("SENT     msg {} {}", id.0, sent[&id.0].2))),
                Event::MsgReceived { t, id, receiver, quality, addressed, reply } if *receiver == me => {
                    let what = sent.get(&id.0).map_or(String::new(), |m| format!(" from #{}: {}", m.1 .0, m.2));
                    let heard = reply.map_or(String::new(), |k| format!(" [heard as {}]", k.name()));
                    Some((*t, format!("RECEIVED msg {} {} ({}){}{heard}", id.0, q(quality), if *addressed { "addressed" } else { "overheard" }, what)))
                }
                Event::MsgLost { t, id, receiver: Some(r), why } if *r == me => Some((*t, format!("MISSED   msg {} ({why})", id.0))),
                Event::MsgInterrupted { t, id, sender, said } if *sender == me => Some((*t, format!("BROKE OFF msg {} after {:.0}%", id.0, said * 100.0))),
                Event::OrderAdopted { t, who, order, msg, task } if *who == me => Some((*t, format!("ADOPTED  order {} from msg {}: {}", order, msg.0, task))),
                Event::OrderGivenOnCue { t, who, order, task } if *who == me => Some((*t, format!("ADOPTED  order {order} on cue: {task}"))),
                Event::Reason { t, who, why } if *who == me => Some((*t, format!("REASON   {why}"))),
                Event::ActiveOrder { t, who, order } if *who == me => Some((*t, order.map_or("ACTIVE   no order".into(), |o| format!("ACTIVE   order {o}")))),
                Event::ActRefused { t, who, act, why } if *who == me => Some((*t, format!("REFUSED  {act}: {why}"))),
                Event::NerveChange { t, who, to, .. } if *who == me => Some((*t, format!("NERVE    {to:?}"))),
                _ => None,
            };
            if let Some(l) = l { lines.push(l); }
        }
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t, l) in &lines { println!("  {:>4}:{:04.1}  {l}", (t / 60.0) as u32, t % 60.0); }
        // His orders sent: what he knows (an acknowledgement or request to repeat heard) against the truth.
        for (id, (t, _, _, order, _, to)) in sent.iter().filter(|(_, m)| m.1 == me && m.3.is_some()) {
            let heard: Vec<String> = w.log.events.iter().filter_map(|e| match e {
                Event::MsgReceived { t: tr, id: rid, receiver, quality, reply, .. } if *receiver == me => sent.get(&rid.0).filter(|m| m.4 == Some(*id)).map(|_| format!("{} at {:.1} s ({})", heard_as(*reply), tr, q(quality))),
                _ => None,
            }).collect();
            let truth: Vec<String> = w.log.events.iter().filter_map(|e| match e {
                Event::MsgReceived { t: tr, id: rid, receiver, quality, addressed: true, .. } if rid.0 == *id => Some(format!("#{} received {} at {:.1} s", receiver.0, q(quality), tr)),
                Event::MsgLost { t: tr, id: rid, receiver, why } if rid.0 == *id => Some(format!("lost for {} at {:.1} s ({why})", receiver.map_or("all".into(), |r| format!("#{}", r.0)), tr)),
                Event::OrderAdopted { t: tr, who, msg, .. } if msg.0 == *id => Some(format!("#{} adopted it at {:.1} s", who.0, tr)),
                _ => None,
            }).collect();
            println!("  order {} (msg {id}, {:.1} s, to {}): HE KNOWS: {} | TRUTH: {}", order.unwrap(), t, addressee_name(*to),
                if heard.is_empty() { "no acknowledgement heard".into() } else { heard.join("; ") }, if truth.is_empty() { "not received".into() } else { truth.join("; ") });
        }
        println!("  end: at ({:.0}, {:.0}), {:?}, nerve {:?}, orders held: [{}]", p.pos.x, p.pos.y, p.posture, p.nerve.state, p.belief.orders.iter().map(|o| format!("{} {}", o.id, o.task.describe())).collect::<Vec<_>>().join("; "));
    }
}
