//! What the men believe, for the viewer's "as he believes" view (render/SCHEMA.md "Beliefs"):
//! `fbel` (each man's marks of his comrades, rb-core `FriendMark`), `ebel` (his contacts, the
//! enemy as he believes him, rb-core `Contact`), `sightings` (enemy bodies reported to him,
//! rb-core `Sighting`, docs/30) and `msgs[k].report` (what a report said when it was sent).
//! Reads the world only. Rows are written on change: a mark followed live (refreshed within
//! `LIVE_S` and where the man is) is one row when it becomes live, not one per second.
use rb_core::belief::{ContactSource, FriendStatus};
use rb_core::c2::{Content, Report};
use rb_core::events::Event;
use rb_core::World;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// A mark refreshed within this is followed live (he sees or hears the man now), s (men of a
/// coarse unit are perceived every 2 s).
const LIVE_S: f64 = 4.0;
/// A live mark stays live until this old (a man glimpsed through a hedge every few seconds is
/// followed, not lost and found again each time: the rows would be most of the file), s.
const LIVE_HOLD_S: f64 = 10.0;
/// ... and is live only within this of where the man is, m, plus the way the man has gone since
/// the mark was made (his speed times its age, half again for a change of pace).
const LIVE_ERR_M: f64 = 2.0;
/// A mark not live is written again when it moves this far (or half its error circle, if more), m,
/// or its time moves this much, s.
const MOVE_M: f64 = 2.0;
const RETIME_S: f64 = 10.0;

#[derive(Clone, Copy)]
struct Row { t: f64, h: u32, w: u32, k: i8, x: f64, y: f64, at: f64, err: f64 }

/// Drop the rows of a live mark that lapsed for less than `blink_s` and came back live with
/// the same state (a man glimpsed again within seconds): the two rows go, the reader keeps him
/// live through the gap. `bit`: the live bit of `k`.
fn collapse(rows: &mut Vec<Row>, bit: i8, blink_s: f64) {
    if blink_s <= 0.0 { return }
    let mut kept: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    let mut drop = vec![false; rows.len()];
    for i in 0..rows.len() {
        let r = rows[i];
        let st = kept.entry((r.h, r.w)).or_default();
        if let [.., a, b] = st[..] {
            let (ra, rb) = (rows[a], rows[b]);
            if r.k >= 0 && r.k & bit != 0 && ra.k == r.k && rb.k == r.k & !bit && r.t - rb.t < blink_s { drop[b] = true; drop[i] = true; st.pop(); continue }
        }
        st.push(i);
    }
    let mut j = 0;
    rows.retain(|_| { j += 1; !drop[j - 1] });
}

fn write_rows(s: &mut String, key: &str, rows: &[Row], err: bool) {
    if rows.is_empty() { return }
    write!(s, ",\"{key}\":[").unwrap();
    for (i, r) in rows.iter().enumerate() {
        if i > 0 { s.push(','); }
        if r.k < 0 { write!(s, "{:.0},{},{},-1,0,0,0", r.t, r.h, r.w).unwrap(); } else { write!(s, "{:.0},{},{},{},{:.0},{:.0},{:.0}", r.t, r.h, r.w, r.k, r.x, r.y, r.at).unwrap(); }
        if err { write!(s, ",{:.0}", if r.k < 0 { 0.0 } else { r.err }).unwrap(); }
    }
    s.push(']');
}

#[derive(Default, Clone)]
pub(crate) struct Beliefs {
    /// msg id -> the report's JSON object, from the carrier (taken when he is briefed).
    pub reports: BTreeMap<u64, String>,
    /// Rows as written: [t, holder, who or key, k, x, y, at or seen, err] (`fbel` has no err).
    fbel: Vec<Row>,
    ebel: Vec<Row>,
    /// Live gaps shorter than this are not written (`--thin`: 2 x its seconds; 0 keeps all).
    blink_s: f64,
    sightings: Vec<String>,
    /// (holder, sender, received_at, the report's JSON) for every sighting taken.
    taken: Vec<(u32, u32, f64, String)>,
    f_last: Vec<BTreeMap<u32, (i8, f64, f64, f64)>>,
    e_last: Vec<BTreeMap<u32, (i8, f64, f64, f64)>>,
    s_last: Vec<Vec<(u32, f64, u32)>>,
    north_deg: f64,
    /// Every man's place and time at the last sample: his speed is the more of his velocity and
    /// the way he went since (a man led in a column or carried on a horse may carry no velocity).
    prev: Vec<(f64, f64, f64)>,
}

/// A true bearing, degrees clockwise from north, of a map-frame direction `h` (radians, 0 east,
/// counter-clockwise); `north_deg` the map bearing of true north (rb-core `Sun`).
fn true_bearing(h: f64, north_deg: f64) -> f64 { (90.0 - h.to_degrees() - north_deg).rem_euclid(360.0) }

fn sighting_json(s: &rb_core::belief::Sighting, north_deg: f64) -> String {
    format!("{{\"kind\":\"sighting\",\"witness\":{},\"count\":{},\"mounted\":{},\"heading_deg\":{},\"first_seen\":{:.1},\"observed_at\":{:.1},\"complete\":{},\"at\":[{:.1},{:.1}],\"head\":[{:.1},{:.1}],\"err_m\":{:.1}}}",
        s.witness.0, s.count, s.mounted, s.heading.map_or("null".into(), |h| format!("{:.0}", true_bearing(h, north_deg))), s.first_seen, s.observed_at, s.complete, s.at.x, s.at.y, s.head.x, s.head.y, s.err_m)
}

/// A report's content as JSON (`kind` and its fields), or None for what is not a report.
fn report_json(c: &Content, north_deg: f64) -> Option<String> {
    let Content::Report(r) = c else { return None };
    Some(match r {
        Report::Sighting(s) => sighting_json(s, north_deg),
        Report::Contact { at, err_m, count, side, observed_at } => format!("{{\"kind\":\"contact\",\"count\":{count},\"side\":{},\"observed_at\":{observed_at:.1},\"at\":[{:.1},{:.1}],\"err_m\":{err_m:.1}}}", side.map_or(-1, |s| s.0 as i64), at.x, at.y),
        Report::Formation(f) => format!("{{\"kind\":\"formation\",\"size\":\"{:?}\",\"observed_at\":{:.1},\"at\":[{:.1},{:.1}],\"err_m\":{:.1},\"extent_m\":{:.1}}}", f.size, f.observed_at, f.pos.x, f.pos.y, f.err_m, f.extent_m),
        Report::Armour { at, observed_at, .. } => format!("{{\"kind\":\"armour\",\"observed_at\":{observed_at:.1},\"at\":[{:.1},{:.1}]}}", at.x, at.y),
        Report::Position { at } => format!("{{\"kind\":\"position\",\"at\":[{:.1},{:.1}]}}", at.x, at.y),
        Report::Casualties { wounded, killed } => format!("{{\"kind\":\"casualties\",\"wounded\":{wounded},\"killed\":{killed}}}"),
        Report::Ammo { fraction } => format!("{{\"kind\":\"ammo\",\"fraction\":{fraction:.2}}}"),
        Report::Mines { at, r_m } => format!("{{\"kind\":\"mines\",\"at\":[{:.1},{:.1}],\"r_m\":{r_m:.1}}}", at.x, at.y),
        Report::Lane { a, b, .. } => format!("{{\"kind\":\"lane\",\"a\":[{:.1},{:.1}],\"b\":[{:.1},{:.1}]}}", a.x, a.y, b.x, b.y),
        Report::Command { unit } => format!("{{\"kind\":\"command\",\"unit\":{}}}", unit.0),
        _ => return None,
    })
}

impl Beliefs {
    /// `thin`: the replay's `--thin` seconds (0: every lapse of a live mark is written).
    pub fn new(w: &World, thin: f64) -> Self {
        let n = w.persons.len();
        Beliefs { blink_s: 2.0 * thin, f_last: vec![BTreeMap::new(); n], e_last: vec![BTreeMap::new(); n], s_last: vec![vec![]; n], prev: w.persons.iter().map(|q| (q.pos.x, q.pos.y, w.t)).collect(), north_deg: w.light.sun.map_or(0.0, |s| s.north_deg), ..Default::default() }
    }

    /// Every tick: a runner's message as he is briefed (the carrier holds it from that tick).
    pub fn tick(&mut self, w: &World) {
        for p in &w.persons {
            let Some((m, _)) = &p.carrying else { continue };
            if self.reports.contains_key(&m.id.0) { continue }
            if let Some(j) = report_json(&m.content, self.north_deg) { self.reports.insert(m.id.0, j); }
        }
    }

    /// Every second: the rows of marks that changed. A man down writes nothing more.
    pub fn sample(&mut self, w: &World) {
        let t = w.t;
        let np = w.persons.len();
        let speed: Vec<f64> = w.persons.iter().zip(&self.prev).map(|(q, &(x, y, t0))| { let moved = if t > t0 { (q.pos.x - x).hypot(q.pos.y - y) / (t - t0) } else { 0.0 }; q.vel.len().max(moved) }).collect();
        self.prev = w.persons.iter().map(|q| (q.pos.x, q.pos.y, t)).collect();
        for (h, p) in w.persons.iter().enumerate() {
            // sightings first: a holder keeps them while down (the HQ's record)
            for s in &p.belief.sightings {
                let last = &mut self.s_last[h];
                let key = (s.witness.0, s.observed_at, s.count);
                match last.iter_mut().find(|x| x.0 == key.0) { Some(x) if *x == key => continue, Some(x) => *x = key, None => last.push(key) }
                let j = sighting_json(s, self.north_deg);
                self.sightings.push(format!("{{\"t\":{:.1},\"h\":{h},\"sender\":{},\"received_at\":{:.1},\"report\":{j}}}", t, s.sender.0, s.received_at));
                if s.sender != p.id { self.taken.push((h as u32, s.sender.0, s.received_at, j)); }
            }
            if !p.can_act() { continue }
            // comrades (thinned: a leader's only; a private's marks of his own section are most of
            // a column's file and say little the truth does not)
            let fl = &mut self.f_last[h];
            let friends = if self.blink_s > 0.0 && !p.billet.is_leader() { &[][..] } else { &p.belief.friends[..] };
            for f in friends {
                if f.who == p.id || f.who.0 as usize >= np { continue }
                let age = t - f.at;
                let q = &w.persons[f.who.0 as usize];
                let was = fl.get(&f.who.0).is_some_and(|x| x.0 & 4 != 0);
                let live = age <= if was { LIVE_HOLD_S } else { LIVE_S } && f.pos.dist(q.pos) <= LIVE_ERR_M + 1.5 * speed[f.who.0 as usize] * age.max(0.0);
                let st = match f.status { FriendStatus::Ok => 0, FriendStatus::Pinned => 1, FriendStatus::Wounded => 2, FriendStatus::Down => 3 };
                let k = st | if live { 4 } else { 0 };
                let due = match fl.get(&f.who.0) { None => true, Some(&(k0, x0, y0, at0)) => k0 != k || (!live && ((f.pos.x - x0).hypot(f.pos.y - y0) > MOVE_M || (f.at - at0).abs() >= RETIME_S)) };
                if due {
                    self.fbel.push(Row { t, h: h as u32, w: f.who.0, k, x: f.pos.x, y: f.pos.y, at: f.at, err: 0.0 });
                    fl.insert(f.who.0, (k, f.pos.x, f.pos.y, f.at));
                }
            }
            if fl.len() > friends.len() {
                let gone: Vec<u32> = fl.keys().copied().filter(|k| !friends.iter().any(|f| f.who.0 == *k)).collect();
                for g in gone { fl.remove(&g); self.fbel.push(Row { t, h: h as u32, w: g, k: -1, x: 0.0, y: 0.0, at: 0.0, err: 0.0 }); }
            }
            // the enemy (contacts not believed his own side's)
            let el = &mut self.e_last[h];
            let mut seen = 0usize;
            for c in &p.belief.contacts {
                if c.side == Some(p.side) { continue }
                seen += 1;
                let person = (c.key.0 as usize) < np;
                let was = el.get(&c.key.0).is_some_and(|x| x.0 & 1 != 0);
                let live = person && (c.visible || (was && t - c.last_seen <= LIVE_HOLD_S));
                let k = live as i8 | (c.heard_only as i8) << 1 | (c.down as i8) << 2 | (matches!(c.source, ContactSource::Reported(_)) as i8) << 3 | (c.mounted as i8) << 4 | ((c.side.is_some()) as i8) << 5;
                let due = match el.get(&c.key.0) { None => true, Some(&(k0, x0, y0, s0)) => k0 != k || (!live && ((c.pos.x - x0).hypot(c.pos.y - y0) > MOVE_M.max(0.5 * c.err_m) || (c.last_seen - s0).abs() >= RETIME_S)) };
                if due {
                    self.ebel.push(Row { t, h: h as u32, w: c.key.0, k, x: c.pos.x, y: c.pos.y, at: c.last_seen, err: c.err_m });
                    el.insert(c.key.0, (k, c.pos.x, c.pos.y, c.last_seen));
                }
            }
            if el.len() > seen {
                let gone: Vec<u32> = el.keys().copied().filter(|k| !p.belief.contacts.iter().any(|c| c.key.0 == *k && c.side != Some(p.side))).collect();
                for g in gone { el.remove(&g); self.ebel.push(Row { t, h: h as u32, w: g, k: -1, x: 0.0, y: 0.0, at: 0.0, err: 0.0 }); }
            }
        }
    }

    /// After the run: the content of a spoken report found in what its receiver took (a sighting
    /// told by voice is not carried, so the carrier never shows it).
    pub fn finish(&mut self, w: &World) {
        collapse(&mut self.fbel, 4, self.blink_s);
        collapse(&mut self.ebel, 1, self.blink_s);
        let mut sender = BTreeMap::new();
        for e in &w.log.events {
            match e {
                Event::MsgSent { id, sender: s, .. } => { sender.insert(id.0, s.0); }
                Event::MsgReceived { t, id, receiver, .. } if !self.reports.contains_key(&id.0) => {
                    let Some(&s) = sender.get(&id.0) else { continue };
                    if let Some(x) = self.taken.iter().find(|x| x.0 == receiver.0 && x.1 == s && (x.2 - t).abs() < 1e-6) { self.reports.insert(id.0, x.3.clone()); }
                }
                _ => {}
            }
        }
    }

    /// The sections, each `,"key":[...]`, only those with rows.
    pub fn write(&self, s: &mut String) {
        if self.blink_s > 0.0 && !self.fbel.is_empty() { s.push_str(",\"fbel_of\":\"leaders\""); }
        write_rows(s, "fbel", &self.fbel, false);
        write_rows(s, "ebel", &self.ebel, true);
        if !self.sightings.is_empty() { write!(s, ",\"sightings\":[{}]", self.sightings.join(",")).unwrap(); }
    }
}
