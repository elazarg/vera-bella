//! Schema v3 order trace of a replay (render/SCHEMA.md `msgs`, `reasons`, `trace`), and the
//! channel and addressee names `rb trace` prints too.
use rb_core::events::Event;
use std::collections::BTreeMap;

pub fn channel_name(c: rb_core::c2::Channel) -> String {
    use rb_core::c2::Channel;
    match c { Channel::Voice { shout: false } => "voice".into(), Channel::Voice { shout: true } => "shout".into(), Channel::Whistle => "whistle".into(), Channel::HandSignal => "hand".into(), Channel::Runner { messenger } => format!("runner:{}", messenger.0), Channel::Radio { net } => format!("radio:{}", match net { rb_core::c2::Net::Tank => "tank", rb_core::c2::Net::Infantry => "infantry" }), Channel::Vehicle { platform, phone } => format!("{}:{}", if phone { "phone" } else { "hull" }, platform.0), Channel::Indicate => "tracer".into(), Channel::Flare => "flare".into() }
}

pub fn addressee_name(a: rb_core::c2::Addressee) -> String {
    use rb_core::c2::Addressee;
    match a { Addressee::Person(p) => format!("P{}", p.0), Addressee::Unit(u) => format!("U{}", u.0), Addressee::All => "All".into() }
}

/// Schema v3 order trace (render/SCHEMA.md): the messages sent, the reason texts, and
/// per-person trace rows (receipts, losses, interruptions, adoptions, changes of the order
/// acted on, reason changes, refusals). Orders given without a message use -1 as the message
/// id, at t = 0 for initial orders and at the time of issue for orders given on a cue.
/// To keep the file bounded the export leaves out: overheard receptions of anything but orders,
/// losses on receivers already incapacitated, subsecond reasons except on a message send, and a
/// refusal repeating the person's previous one within 5 s. `rb trace` prints everything.
pub fn trace_json(w: &rb_core::World, orders0: &[(usize, u64, String)]) -> (String, String, String) { trace_json_with(w, orders0, &BTreeMap::new()) }

/// `trace_json`, each message whose id is in `reports` with `"report":` that JSON (its content
/// when sent: render/SCHEMA.md `msgs[k].report`, from `super::belief`).
pub fn trace_json_with(w: &rb_core::World, orders0: &[(usize, u64, String)], reports: &BTreeMap<u64, String>) -> (String, String, String) {
    use std::fmt::Write as _;
    use rb_core::c2::Reception;
    let esc = super::json_esc;
    let ev = &w.log.events;
    let np = w.persons.len();
    let keep_reason = reason_mask(ev, np);
    let mut reasons: Vec<String> = Vec::new();
    let mut reason_ix: BTreeMap<String, usize> = BTreeMap::new();
    let mut is_order: BTreeMap<u64, bool> = BTreeMap::new();
    let mut last_refused: Vec<Option<(f64, String)>> = vec![None; np];
    let mut msgs = String::new();
    let mut tr = String::new();
    for (i, id, task) in orders0 { write!(tr, "[0.00,\"adopt\",{i},-1,{id},\"{}\"],", esc(task)).unwrap(); }
    for (k, e) in ev.iter().enumerate() {
        match e {
            Event::MsgSent { t, id, sender, channel, summary, to, order, re, dur_s } => {
                is_order.insert(id.0, order.is_some());
                write!(msgs, "{{\"id\":{},\"t\":{:.2},\"from\":{},\"ch\":\"{}\",\"to\":\"{}\",\"order\":{},\"re\":{},\"dur\":{:.2},\"text\":\"{}\"{}}},",
                    id.0, t, sender.0, channel_name(*channel), addressee_name(*to), order.map_or("null".into(), |o| o.to_string()), re.map_or("null".into(), |m| m.0.to_string()), dur_s, esc(summary), reports.get(&id.0).map_or(String::new(), |r| format!(",\"report\":{r}"))).unwrap();
            }
            Event::MsgReceived { t, id, receiver, quality, addressed, reply } => {
                if !addressed && !is_order.get(&id.0).copied().unwrap_or(false) { continue }
                let q = match quality { Reception::Clear => 0, Reception::Partial => 1, Reception::Garbled => 2 };
                // A reply's 7th element: its kind as the receiver understood it.
                let rk = reply.map_or(String::new(), |k| format!(",\"{}\"", k.name()));
                write!(tr, "[{:.2},\"recv\",{},{},{},\"{}\"{rk}],", t, receiver.0, id.0, q, if *addressed { "a" } else { "o" }).unwrap();
            }
            Event::MsgLost { why: "receiver incapacitated", .. } => {}
            Event::MsgLost { t, id, receiver, why } => { write!(tr, "[{:.2},\"lost\",{},{},0,\"{}\"],", t, receiver.map_or(-1, |r| r.0 as i64), id.0, esc(why)).unwrap(); }
            Event::MsgInterrupted { t, id, sender, said } => { write!(tr, "[{:.2},\"interrupt\",{},{},{:.2},\"\"],", t, sender.0, id.0, said).unwrap(); }
            Event::OrderAdopted { t, who, order, msg, task } => { write!(tr, "[{:.2},\"adopt\",{},{},{},\"{}\"],", t, who.0, msg.0, order, esc(task)).unwrap(); }
            Event::OrderGivenOnCue { t, who, order, task } => { write!(tr, "[{:.2},\"adopt\",{},-1,{},\"{}\"],", t, who.0, order, esc(task)).unwrap(); }
            Event::ActiveOrder { t, who, order } => { write!(tr, "[{:.2},\"active\",{},-1,{},\"\"],", t, who.0, order.map_or(-1, |o| o as i64)).unwrap(); }
            Event::Reason { t, who, why } if keep_reason[k] => {
                let ix = *reason_ix.entry(why.clone()).or_insert_with(|| { reasons.push(why.clone()); reasons.len() - 1 });
                write!(tr, "[{:.2},\"reason\",{},-1,{},\"\"],", t, who.0, ix).unwrap();
            }
            Event::ActRefused { t, who, act, why } => {
                let text = format!("{act}: {why}");
                let lr = &mut last_refused[who.0 as usize];
                if lr.as_ref().is_some_and(|(tl, x)| *x == text && t - tl < 5.0) { continue }
                write!(tr, "[{:.2},\"refused\",{},-1,0,\"{}\"],", t, who.0, esc(&text)).unwrap();
                *lr = Some((*t, text));
            }
            _ => {}
        }
    }
    msgs.pop(); tr.pop();
    let reasons = reasons.iter().map(|r| format!("\"{}\"", esc(r))).collect::<Vec<_>>().join(",");
    (msgs, reasons, tr)
}

/// Preserve the explanation for a message even when it only lasted one tick.
/// Reasons and sends can occur in either order within a tick. The log is time ordered.
fn reason_mask(events: &[Event], people: usize) -> Vec<bool> {
    let mut keep = vec![true; events.len()];
    let mut last: Vec<Option<(usize, f64)>> = vec![None; people];
    let sent: std::collections::BTreeSet<_> = events.iter().filter_map(|e| match e {
        Event::MsgSent { t, sender, .. } => Some((sender.0, t.to_bits())),
        _ => None,
    }).collect();
    for (k, e) in events.iter().enumerate() {
        if let Event::Reason { t, who, .. } = e {
            let i = who.0 as usize;
            if let Some((j, tj)) = last[i] {
                if t - tj < 1.0 && !sent.contains(&(who.0, tj.to_bits())) { keep[j] = false; }
            }
            last[i] = Some((k, *t));
        }
    }
    keep
}

#[test]
fn brief_reason_on_a_send_survives_trace_compaction() {
    use rb_core::{MsgId, PersonId, c2::{Addressee, Channel}};
    let reason = |t, i| Event::Reason { t, who: PersonId(i), why: "changed".into() };
    let send = |t| Event::MsgSent { t, id: MsgId(1), sender: PersonId(0),
        channel: Channel::Voice { shout: true }, to: Addressee::All, order: None,
        summary: String::new(), re: None, dur_s: 0.5 };
    let events = [reason(1.0, 0), reason(1.0, 1), send(1.0),
        reason(1.5, 0), reason(1.5, 1), send(2.0), reason(2.0, 0),
        send(2.5), reason(2.5, 0), reason(2.5, 1)];
    assert_eq!(reason_mask(&events, 2),
        [true, false, true, false, true, true, true, true, true, true]);
}
