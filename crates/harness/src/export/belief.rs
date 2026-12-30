//! What the men believe, for the viewer's "as he believes" view (render/SCHEMA.md "Beliefs"):
//! `fbel` tracks friends, `ebel` tracks other people and `vbel` tracks vehicles.
//! `gbel` covers formations the observer could only make out as groups. Each row
//! contains the observer's own estimate. The renderer can draw these marks without consulting
//! the positions, affiliation or condition of other people or vehicles. `sightings` gives
//! reports the holder received, `msgs[k].report` the content at dispatch.
use rb_core::belief::{ApparentSize, ContactSource, ExpectedEnemy, FriendStatus, SituationEstimate};
use rb_core::c2::{Content, Report};
use rb_core::events::Event;
use rb_core::World;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Never bridge a gap in sight. Repeated samples within the uncertainty
/// of the same mark can share a position until its timestamp needs refreshing.
const MOVE_M: f64 = 2.0;
const RETIME_S: f64 = 5.0;

#[derive(Clone, Copy)]
struct Row { t: f64, h: u32, w: u32, k: i16, x: f64, y: f64, at: f64, err: f64 }

// A large live run can have millions of changes in a single window.
// Keep them in display precision from the start, grouped by observer.
// Each string uses base64 VLQ, five low bits first, bit 5 continues.
// Unpacked files retain the existing chronological numeric arrays.
#[derive(Clone)]
struct Streams {
    holders: Vec<String>,
    err: bool,
    bytes: usize,
}

impl Streams {
    fn new(n: usize, err: bool) -> Self { Self { holders: vec![String::new(); n], err, bytes: 0 } }

    fn push(&mut self, r: Row) {
        const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        fn put(s: &mut String, mut u: u64) {
            while u >= 32 {
                s.push(ABC[32 + (u as usize & 31)] as char);
                u >>= 5;
            }
            s.push(ABC[u as usize] as char);
        }
        fn signed(v: i64) -> u64 { ((v << 1) ^ (v >> 63)) as u64 }

        let s = &mut self.holders[r.h as usize];
        let before = s.len();
        // Match write_rows' "{:.0}" including exact half metres. Dates
        // are rounded independently before taking the signed age.
        let t = r.t.round_ties_even() as u64;
        put(s, t);
        put(s, r.w as u64);
        put(s, (i32::from(r.k) + 1) as u64);
        if r.k >= 0 {
            put(s, signed(r.x.round_ties_even() as i64));
            put(s, signed(r.y.round_ties_even() as i64));
            put(s, signed(t as i64 - r.at.round_ties_even() as i64));
            if self.err { put(s, r.err.round_ties_even() as u64); }
        }
        self.bytes += s.len() - before;
    }

    fn write(&self, s: &mut String, key: &str) {
        if self.bytes == 0 { return; }
        s.reserve(self.bytes + self.holders.len() * 3 + 24);
        write!(s, ",\"{key}_vlq\":[").unwrap();
        for h in &self.holders {
            s.push('"');
            s.push_str(h);
            s.push_str("\",");
        }
        s.pop();
        s.push(']');
    }
}

#[derive(Default, Clone)]
struct Marks {
    rows: Vec<Row>,
    streams: Option<Streams>,
    // Last row emitted and last sample in which this key was present.
    last: Vec<BTreeMap<u32, (Row, f64)>>,
}

impl Marks {
    fn new(n: usize) -> Self { Self { rows: Vec::new(), streams: None, last: vec![BTreeMap::new(); n] } }

    fn append(rows: &mut Vec<Row>, streams: &mut Option<Streams>, r: Row) {
        if let Some(s) = streams { s.push(r); } else { rows.push(r); }
    }

    fn held(&self) -> usize {
        self.streams.as_ref().map_or(self.rows.len() * std::mem::size_of::<Row>(), |s| s.bytes)
    }

    fn write(&self, s: &mut String, key: &str, err: bool) {
        if let Some(streams) = &self.streams { streams.write(s, key); }
        else { write_rows(s, key, &self.rows, err); }
    }

    // Seed the next display window with the most recent change for
    // each surviving mark. Keep the original timestamp even if the
    // observer has since gone down and stopped producing samples.
    fn restart(&mut self) {
        if let Some(streams) = &mut self.streams {
            streams.bytes = 0;
            for s in &mut streams.holders { s.clear(); }
            let mut active = Vec::new();
            for marks in &self.last {
                active.clear();
                active.extend(marks.values().map(|&(r, _)| r));
                active.sort_by(|a, b| a.t.total_cmp(&b.t));
                for &r in &active { streams.push(r); }
            }
            return;
        }
        self.rows = self.last.iter().flat_map(|marks| marks.values().map(|&(r, _)| r)).collect();
        self.rows.sort_by(|a, b| a.t.total_cmp(&b.t));
    }

    fn note(&mut self, r: Row, current: bool) {
        let last = &mut self.last[r.h as usize];
        if let Some((prev, checked)) = last.get_mut(&r.w) {
            *checked = r.t;
            // Repeated "in view" does not need a heartbeat. Losing
            // sight writes the actual last observation time immediately.
            if prev.k == r.k && (current || (r.at - prev.at).abs() < RETIME_S)
                && (r.err - prev.err).abs() < MOVE_M.max(0.25 * prev.err)
                && (r.x - prev.x).hypot(r.y - prev.y) < MOVE_M.max(0.5 * r.err) {
                return;
            }
            *prev = r;
        } else {
            last.insert(r.w, (r, r.t));
        }
        Self::append(&mut self.rows, &mut self.streams, r);
    }

    fn forget_absent(&mut self, h: usize, t: f64) {
        self.last[h].retain(|_, (prev, checked)| {
            if *checked == t { return true; }
            Self::append(&mut self.rows, &mut self.streams, Row { t, k: -1, ..*prev });
            false
        });
    }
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

// A direction of concern is not a located contact. Keep the observer's
// own impression, with no range, incoming trajectory or target identity.
// As in the individual controller, skip weak and old sectors. The source
// bands summarize the share of evidence from the observer's own senses.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Alert { sector: i8, direct: i8, at: i32, fire: i32 }

impl Alert {
    const QUIET: Self = Self { sector: -1, direct: 0, at: -1, fire: -1 };

    fn of(b: &rb_core::belief::Belief, t: f64) -> Self {
        let mut a = Self::QUIET;
        if let Some(at) = b.under_fire_at.filter(|at| t - at <= 30.0) {
            a.fire = at.round() as i32;
        }
        if let Some((angle, s)) = b.situation.main_threat()
            .filter(|(_, s)| s.intensity >= 0.2 && t - s.at <= 30.0)
        {
            a.sector = rb_core::belief::SituationEstimate::sector(angle) as i8;
            a.direct = if s.direct < 0.25 { 0 } else if s.direct < 0.75 { 1 } else { 2 };
            a.at = s.at.round() as i32;
        }
        a
    }
}

// No ground coordinate, target key, intensity of incoming fire or side
// is part of an expectation. Use the same angular convention as alerts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Prior { sector: i8, briefing: u8, kind: u8, strength: u8 }

impl Prior {
    const NONE: Self = Self { sector: -1, briefing: 0, kind: 0, strength: 0 };

    fn of(b: &rb_core::belief::Belief, t: f64) -> Self {
        let Some(e) = b.expected_enemy(t) else { return Self::NONE };
        Self {
            sector: SituationEstimate::sector(e.bearing) as i8,
            briefing: u8::from(e.order.is_none()),
            kind: match e.kind { ExpectedEnemy::Resistance => 0, ExpectedEnemy::Infantry => 1, ExpectedEnemy::Armour => 2 },
            strength: if e.weight(t) >= 0.5 { 2 } else { 1 },
        }
    }
}

// One change per observer decision at most. Preserve the original
// listening time independently of later changes of focus.
#[derive(Clone, Copy, Debug, PartialEq)]
struct AttentionRow { start: f64, end: f64, kind: u8, sector: i8, at: f64, during: u8 }

impl AttentionRow {
    const NONE: Self = Self { start: -1., end: -1., kind: 0, sector: -1, at: -1., during: 0 };
    fn of(a: Option<&rb_core::belief::Attention>) -> Self {
        use rb_core::belief::AttentionKind::*;
        use rb_core::belief::{AttendedMessage as M, AttendedSound as S};
        // The same codes date both the focus and the older unplaced
        // sound. Preserve only what the holder heard or understood.
        let code = |k| match k {
            Visual => 1, Task => 4,
            Sound(S::Movement) => 5, Sound(S::Engine) => 6,
            Message(M::Order) => 7, Message(M::Contact) => 8, Message(M::Armour) => 9,
            Message(M::Formation) => 10, Message(M::Place) => 11,
            Sound(S::Gunfire) => 12, Message(M::Several) => 13,
        };
        let mut row = Self::NONE;
        if let Some(a) = a {
            if let Some(f) = a.focus {
                row.start = f.since;
                row.end = f.until;
                row.kind = code(f.kind);
                row.sector = f.sector.map_or(-1, |s| s as i8);
            }
            if let Some((at, during)) = a.unplaced {
                row.at = at;
                row.during = code(during);
            }
        }
        row
    }
}

#[derive(Default, Clone)]
pub(crate) struct Beliefs {
    // Opening a subsequent window immediately after a complete sample
    // carries these rows forward without scanning every observer again.
    pub(super) sampled_tick: Option<u64>,
    /// msg id -> the report's JSON object, from the carrier (taken when he is briefed).
    reports: BTreeMap<u64, String>,
    friends: Marks,
    contacts: Marks,
    vehicles: Marks,
    groups: Marks,
    leaders_only: bool,
    sightings: Vec<String>,
    /// (holder, sender, received_at, the report's JSON) for every sighting taken.
    taken: Vec<(u32, u32, f64, String)>,
    s_last: Vec<Vec<(u32, f64, u32)>>,
    north_deg: f64,
    stopped: BTreeMap<u32, (rb_core::V2, f64)>,
    alerts: Vec<(f64, usize, Alert)>,
    last_alert: Vec<(f64, Alert)>,
    priors: Vec<(f64, usize, Prior)>,
    last_prior: Vec<(f64, Prior)>,
    attention: Vec<(f64, usize, AttentionRow)>,
    last_attention: Vec<(f64, AttentionRow)>,
    // Sample time, observer and most recent heard time. A general
    // impression of fire has no source, location or target key.
    background: Vec<(f64, usize, f64)>,
    last_background: BTreeMap<usize, (f64, f64)>,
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
    pub fn new(w: &World, thin: f64) -> Self {
        let n = w.persons.len();
        Self {
            leaders_only: thin > 0.0,
            last_alert: vec![(0.0, Alert::QUIET); n],
            last_prior: vec![(0.0, Prior::NONE); n],
            last_attention: if w.persons.iter().any(|p| p.belief.attention.is_some()) {
                vec![(0.0, AttentionRow::NONE); n]
            } else { Vec::new() },
            friends: Marks::new(n), contacts: Marks::new(n), vehicles: Marks::new(n), groups: Marks::new(n),
            s_last: vec![vec![]; n],
            north_deg: w.light.sun.map_or(0.0, |s| s.north_deg),
            ..Self::default()
        }
    }

    pub(super) fn index_people(&mut self) {
        let n = self.last_alert.len();
        self.friends.streams = Some(Streams::new(n, false));
        self.contacts.streams = Some(Streams::new(n, true));
    }

    pub(super) fn restart(&mut self) {
        self.friends.restart();
        self.contacts.restart();
        self.vehicles.restart();
        self.groups.restart();
        // Keep the same sighting reports and messages with their original receipt times.
        self.background = self.last_background.iter().map(|(&h, &(t, at))| (t, h, at)).collect();
        self.background.sort_by(|a,b| a.0.total_cmp(&b.0));
        self.alerts = self.last_alert.iter().enumerate().filter_map(|(h, &(t, a))|
            (a != Alert::QUIET).then_some((t,h,a))).collect();
        self.alerts.sort_by(|a,b| a.0.total_cmp(&b.0));
        self.priors = self.last_prior.iter().enumerate().filter_map(|(h, &(t, a))|
            (a != Prior::NONE).then_some((t,h,a))).collect();
        self.priors.sort_by(|a,b| a.0.total_cmp(&b.0));
        self.attention = self.last_attention.iter().enumerate().filter_map(|(h, &(t, a))|
            (a != AttentionRow::NONE).then_some((t,h,a))).collect();
        self.attention.sort_by(|a,b| a.0.total_cmp(&b.0));
    }

    /// A vehicle or casualty can keep moving after this observer goes
    /// down. A later window must still show the observer's last location.
    pub(super) fn stop(&mut self, w: &World, id: rb_core::PersonId, at: f64) {
        // Incapacitation can limit mobility while leaving a person
        // conscious. The observer then continues to receive observations.
        if w.person(id).can_act() { return; }
        self.stopped.entry(id.0).or_insert_with(|| {
            let pos = match w.aboard_of(id) {
                Some(a) => w.platform(a.platform).pos,
                None => w.person(id).pos,
            };
            (pos, at)
        });
    }

    /// Count changes as well as body tracks against the browser's display
    /// window budget. The cache of current observations is bounded per holder.
    pub fn held(&self) -> usize {
        self.friends.held() + self.contacts.held() + self.vehicles.held() + self.groups.held()
            + self.alerts.len() * std::mem::size_of::<(f64, usize, Alert)>()
            + self.background.len() * std::mem::size_of::<(f64, usize, f64)>()
            + self.priors.len() * std::mem::size_of::<(f64, usize, Prior)>()
            + self.attention.len() * std::mem::size_of::<(f64, usize, AttentionRow)>()
    }

    /// A brief focus can begin and end between one-second samples.
    /// Capture changes immediately after a completed decision step.
    pub fn attention(&mut self, w: &World) {
        for (h, (last, p)) in self.last_attention.iter_mut().zip(&w.persons).enumerate() {
            if !p.can_act() { continue }
            let a = AttentionRow::of(p.belief.attention.as_deref());
            if last.1 != a {
                *last = (w.t, a);
                self.attention.push((w.t,h,a));
            }
        }
    }

    /// Every tick: a runner's message as he is briefed (the carrier holds it from that tick).
    pub fn tick(&mut self, w: &World) {
        for p in &w.persons {
            // Also catch an inactive observer at setup or loss of
            // consciousness after a previously recorded wound.
            if !p.can_act() && !self.stopped.contains_key(&p.id.0) { self.stop(w, p.id, w.t); }
            let Some((m, _)) = &p.carrying else { continue };
            if self.reports.contains_key(&m.id.0) { continue }
            if let Some(j) = report_json(&m.content, self.north_deg) { self.reports.insert(m.id.0, j); }
        }
    }

    /// Every second: changes to marks held by observers still able to act.
    pub fn sample(&mut self, w: &World) {
        self.sampled_tick = Some(w.tick);
        let t = w.t;
        let np = w.persons.len();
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
            if let Some(at) = p.belief.background_fire_at {
                if self.last_background.get(&h).is_none_or(|&(_, prev)| prev != at) {
                    self.last_background.insert(h,(t,at));
                    self.background.push((t,h,at));
                }
            }
            let prior = Prior::of(&p.belief,t);
            if self.last_prior[h].1 != prior {
                self.last_prior[h] = (t,prior);
                self.priors.push((t,h,prior));
            }
            let alert = Alert::of(&p.belief, t);
            if self.last_alert[h].1 != alert {
                self.last_alert[h] = (t, alert);
                self.alerts.push((t, h, alert));
            }
            let observe = |w, k, pos: rb_core::V2, at, err| Row {
                t, h: h as u32, w, k, x: pos.x, y: pos.y, at, err,
            };
            if !self.leaders_only || p.billet.is_leader() {
                for f in &p.belief.friends {
                    if f.who == p.id || f.who.0 as usize >= np { continue }
                    let status = match f.status { FriendStatus::Ok => 0, FriendStatus::Pinned => 1, FriendStatus::Wounded => 2, FriendStatus::Down => 3 };
                    // The coarser perception schedule can take two seconds.
                    let current = t - f.at <= 2.1;
                    let k = status | (i16::from(current) << 2) | (i16::from(f.aboard) << 3);
                    self.friends.note(observe(f.who.0, k, f.pos, f.at, 0.0), current);
                }
                self.friends.forget_absent(h, t);
            }
            for c in &p.belief.contacts {
                if c.side == Some(p.side) { continue }
                let k = i16::from(c.visible) | (i16::from(c.heard_only) << 1)
                    | (i16::from(c.down) << 2) | (i16::from(matches!(c.source, ContactSource::Reported(_))) << 3)
                    | (i16::from(c.mounted) << 4) | (i16::from(c.side.is_some()) << 5)
                    | (i16::from(c.source == ContactSource::Heard) << 6);
                let at = if c.source == ContactSource::Heard { c.last_seen.max(c.last_fired) } else { c.last_seen };
                self.contacts.note(observe(c.key.0, k, c.pos, at, c.err_m), c.visible);
            }
            self.contacts.forget_absent(h, t);
            for v in &p.belief.vehicles {
                let Some(id) = rb_core::platform::key_platform(v.key) else { continue };
                let heard = v.source == ContactSource::Heard;
                let crew = match v.source {
                    ContactSource::Reported(from) => w.aboard_of(from).zip(w.aboard_of(p.id))
                        .is_some_and(|(a,b)| a.platform == b.platform),
                    _ => false,
                };
                let k = i16::from(v.visible) | (i16::from(heard) << 1)
                    | (i16::from(v.knocked_out) << 2) | (i16::from(matches!(v.source, ContactSource::Reported(_))) << 3)
                    | (i16::from(v.side == Some(p.side)) << 4)
                    | (i16::from(v.side.is_some_and(|s| s != p.side)) << 5)
                    | (i16::from(v.class.is_some_and(|c| c.armoured())) << 6)
                    | (i16::from(v.class == Some(rb_core::platform::PlatformClass::Gun)) << 7)
                    | (i16::from(v.side.is_some() && !v.visually_identified) << 8)
                    | (i16::from(crew) << 9);
                let at = if heard { v.last_heard } else { v.last_seen };
                self.vehicles.note(observe(id.0, k, v.pos, at, v.err_m), v.visible);
            }
            self.vehicles.forget_absent(h, t);
            // Friendly elements have unit keys. Indistinct formations are
            // local impressions with no identity behind the mark.
            for e in &p.belief.elements {
                let current = t - e.at <= 2.1;
                let k = 16 | i16::from(current) | ((e.strength.min(511) as i16) << 6);
                self.groups.note(observe(2 * e.unit.0, k, e.pos, e.at, e.extent_m), current);
            }
            for (i, m) in p.belief.formations.iter().enumerate() {
                let size = match m.size {
                    ApparentSize::Unclear => 0, ApparentSize::Several => 1,
                    ApparentSize::Dozens => 2, ApparentSize::Many => 3,
                };
                let current = m.reported_by.is_none() && t - m.observed_at <= 2.1;
                let k = i16::from(current) | (i16::from(m.reported_by.is_some()) << 3)
                    | (i16::from(m.side == Some(p.side)) << 4)
                    | (i16::from(m.side.is_some_and(|side| side != p.side)) << 5)
                    | (size << 6);
                self.groups.note(observe(2 * i as u32 + 1, k, m.pos, m.observed_at, m.err_m.max(m.extent_m)), current);
            }
            self.groups.forget_absent(h, t);
        }
    }

    /// After the run: the content of a spoken report found in what its receiver took (a sighting
    /// told by voice is not carried, so the carrier never shows it).
    pub fn reports(&self, w: &World) -> BTreeMap<u64, String> {
        let mut reports = self.reports.clone();
        let mut sender = BTreeMap::new();
        for e in &w.log.events {
            match e {
                Event::MsgSent { id, sender: s, .. } => { sender.insert(id.0, s.0); }
                Event::MsgReceived { t, id, receiver, .. } if !reports.contains_key(&id.0) => {
                    let Some(&s) = sender.get(&id.0) else { continue };
                    if let Some(x) = self.taken.iter().find(|x| x.0 == receiver.0 && x.1 == s && (x.2 - t).abs() < 1e-6) { reports.insert(id.0, x.3.clone()); }
                }
                _ => {}
            }
        }
        reports
    }

    /// The sections, each `,"key":[...]`, only those with rows.
    pub fn write(&self, s: &mut String) {
        // Signal availability even before the first sighting.
        s.push_str(r#","beliefs":3"#);
        if self.leaders_only { s.push_str(r#","fbel_of":"leaders""#); }
        if !self.background.is_empty() {
            s.push_str(",\"bgfire\":[");
            for (t, h, at) in &self.background {
                write!(s, "{t:.0},{h},{at:.1},").unwrap();
            }
            s.pop();
            s.push(']');
        }
        if !self.attention.is_empty() {
            s.push_str(",\"attn\":[");
            for (t, h, a) in &self.attention {
                write!(s, "{t:.1},{h},{:.1},{:.2},{},{},{:.1},{},", a.start, a.end, a.kind, a.sector, a.at, a.during).unwrap();
            }
            s.pop();
            s.push(']');
        }
        if !self.priors.is_empty() {
            s.push_str(",\"prior\":[");
            for (t, h, a) in &self.priors {
                write!(s, "{t:.0},{h},{},{},{},{},", a.sector, a.briefing, a.kind, a.strength).unwrap();
            }
            s.pop();
            s.push(']');
        }
        if !self.alerts.is_empty() {
            s.push_str(",\"sbel\":[");
            for (t, h, a) in &self.alerts {
                write!(s, "{t:.0},{h},{},{},{},{},", a.sector, a.direct, a.at, a.fire).unwrap();
            }
            s.pop();
            s.push(']');
        }
        if !self.stopped.is_empty() {
            s.push_str(",\"belstop\":[");
            for (h, (p, at)) in &self.stopped {
                write!(s, "[{h},{:.1},{:.1},{at:.2}],", p.x, p.y).unwrap();
            }
            s.pop();
            s.push(']');
        }
        self.friends.write(s, "fbel", false);
        self.contacts.write(s, "ebel", true);
        write_rows(s, "vbel", &self.vehicles.rows, true);
        write_rows(s, "gbel", &self.groups.rows, true);
        if !self.sightings.is_empty() { write!(s, ",\"sightings\":[{}]", self.sightings.join(",")).unwrap(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_direction_can_be_inferred_even_without_a_located_threat() {
        use rb_core::belief::{Belief, ThreatSector, THREAT_SECTORS};
        let mut b = Belief::default();
        assert_eq!(Alert::of(&b, 0.0), Alert::QUIET);
        b.situation.threat = vec![ThreatSector::default(); THREAT_SECTORS];
        b.situation.threat[4] = ThreatSector { intensity: 0.3, at: 20.0, ..Default::default() };
        assert_eq!(Alert::of(&b, 21.0), Alert { sector: 4, direct: 0, at: 20, fire: -1 });
        b.under_fire_at = Some(40.0);
        assert_eq!(Alert::of(&b, 52.0), Alert { fire: 40, ..Alert::QUIET });
        assert_eq!(Alert::of(&b, 71.0), Alert::QUIET);
    }

    // The same streams are decoded against ordinary rows by
    // tools/test-observations.mjs, including the largest contact key.
    #[test]
    fn observer_streams_match_display_rounding_and_survive_a_window_cut() {
        let mut tracks = Marks::new(2);
        tracks.streams = Some(Streams::new(2, true));
        let seen = Row { t:37.0, h:1, w:u32::MAX, k:33, x:-4.5, y:6.9, at:32.5, err:33.0 };
        tracks.note(seen,true);
        tracks.note(Row { t:38.0, ..seen },true);
        tracks.restart();
        assert_eq!(tracks.held(), "lB//////DiBHOKhB".len());
        tracks.forget_absent(1,42.0);
        let mut out = String::new();
        tracks.write(&mut out,"ebel",true);
        assert_eq!(out, r#","ebel_vlq":["","lB//////DiBHOKhBqB//////DA"]"#);
        tracks.restart();
        assert_eq!(tracks.held(),0);
    }

    #[test]
    fn observation_changes_are_local_and_loss_of_sight_is_immediate() {
        let mut tracks = Marks::new(2);
        let seen = Row { t: 1.0, h: 0, w: 2, k: 1, x: 4.0, y: 5.0, at: 1.0, err: 0.0 };
        tracks.note(seen, true);
        tracks.note(Row { h: 1, ..seen }, true);
        tracks.note(Row { t: 2.0, at: 2.0, ..seen }, true);
        tracks.forget_absent(0, 2.0);
        tracks.forget_absent(1, 2.0);
        tracks.note(Row { t: 3.0, x: 7.0, at: 3.0, ..seen }, true);
        tracks.note(Row { t: 4.0, x: 7.0, at: 3.0, k: 0, ..seen }, false);
        tracks.note(Row { t: 5.0, x: 7.0, at: 5.0, ..seen }, true);
        let changes: Vec<_> = tracks.rows.iter().map(|r| (r.t as u32, r.h, r.k)).collect();
        assert_eq!(changes, [(1,0,1), (1,1,1), (2,1,-1), (3,0,1), (4,0,0), (5,0,1)]);
        let mut resumed = tracks;
        resumed.restart();
        assert_eq!(resumed.rows.len(), 1);
        assert_eq!((resumed.rows[0].h, resumed.rows[0].t), (0, 5.0));
        resumed.forget_absent(0, 7.0);
        assert_eq!(resumed.rows[1].k, -1);
    }
}
