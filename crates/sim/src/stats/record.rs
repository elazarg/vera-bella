//! The record of a run that the general measures read (docs/38 §13): marks, a compact copy of
//! the events a band may ask about (with side, unit, place, range, weapon class and cause), and a
//! track, every man's place and state sampled through the run. Built after the run from the
//! event log (`record`) and by a read-only sampler (`Tracker`, `Experiment::run`); nothing in a
//! run reads it. `rb fingerprint-one` cuts it from its digest (`RunSummary::rec`).
use super::Stats;
use rb_core::body::Mechanism;
use rb_core::data::WeaponClass;
use rb_core::events::Event;
use rb_core::{PersonId, World, V2};

/// No person, platform or unit.
pub const NONE: u32 = u32::MAX;
/// No class or cause known.
pub const UNKNOWN: u8 = u8::MAX;

/// Weapon classes by code (`Mark::class`): the order of rb-core `WeaponClass`.
pub const CLASSES: [&str; 9] = ["rifle", "carbine", "smg", "lmg", "gpmg", "pistol", "grenade", "antitank", "cannon"];
pub fn class_code(c: WeaponClass) -> u8 {
    match c { WeaponClass::Rifle => 0, WeaponClass::Carbine => 1, WeaponClass::Smg => 2, WeaponClass::Lmg => 3, WeaponClass::Gpmg => 4, WeaponClass::Pistol => 5, WeaponClass::Grenade => 6, WeaponClass::AntiTank => 7, WeaponClass::Cannon => 8 }
}

/// Causes of a hit on a man by code (`Mark::cause`): a bullet or other missile (ball, arrow);
/// the fragments of area fire (shells, mortar bombs); of a vehicle gun's round; of anything
/// else that bursts (grenade, mine, demolition); a blade (bayonet, sword, spear); a blow (horse,
/// vehicle, club); fire.
pub const CAUSES: [&str; 7] = ["bullet", "shell", "gun", "explosive", "blade", "blunt", "burn"];

/// What a mark records. `side` is the side of the one who does it (shot, hit, detected, gun
/// shot, vehicle hit) or to whom it happens (wounded, casualty, killed, surrendered, nerve,
/// knocked out, boarded, dismounted); a burst's is the side of the area fire, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A man fired (`Event::Shot`): `v` the range to his aim point, `item` the rounds, `class`,
    /// `other` the range his sight was set to, m (NONE: none kept, `Stats::shot_sight`).
    Shot,
    /// A round, fragment or blow struck an enemy or friendly man who was not already down
    /// (`Event::Hit`): `who` the shooter, `other` the man hit, `v` the range, `cause`, `class`
    /// (the shooter's last shot's), `flag` 1: own side.
    Hit,
    /// A man's first wound (one per man): `cause` and `flag` of the hit that gave his worst wound.
    Wounded,
    /// A man first out of the fight, incapacitated or dead (one per man): `cause`, `class`,
    /// `flag` and `other` (the shooter) of the last hit on him before it.
    Casualty,
    /// A man died (one per man), cause as `Casualty`.
    Killed,
    Surrendered,
    /// A man's nerve changed: `item` the state's code (rb-core `NerveState::code`: 0 steady,
    /// 1 pinned, 2 shaken, 3 routed, 4 falling back), `v` the code he came from.
    Nerve,
    /// A side first saw an enemy man (one per side and man seen): `who` the observer, `other`
    /// the man seen, `v` the range.
    Detected,
    /// A vehicle or towed gun fired a gun round: `who` the firer, `other` the platform, `item`
    /// the round (`Record::rounds`), `v` the range to the aim point.
    GunShot,
    /// A gun or anti-tank round struck an enemy vehicle: `who` the firer, `other` the platform,
    /// `item` the round, `v` the range; `flag` 1 perforated, 2 the vehicle was knocked out then or
    /// later, 4 it is a range target or gun (`Platform::target`).
    VehicleHit,
    /// A vehicle or gun knocked out (first time): `who` the platform, `other` the firer of the
    /// last round through its armour, `item` that round, `v` its range, `flag` 4 a range target
    /// or gun, `at` the platform's place.
    KnockedOut,
    /// A burst (`Event::Detonation`): `cause` shell (area fire), gun (a vehicle gun's round) or
    /// explosive (a grenade, a mine, anything else); `item` the area fire's index, if any.
    Burst,
    Boarded,
    Dismounted,
    /// A casualty lifted by a carrier (`Event::CasualtyCarry` with `carrying`; the setting down
    /// is not a mark): `who` the man carried, `other` the carrier.
    Carried,
    /// A note in the log (`Event::Note`, and `Event::Reason` when the log is verbose): `item`
    /// the text (`Record::texts`), `who` the man (`NONE`: none).
    Note,
    /// A message sent (`Event::MsgSent`): `who` the sender, `item` its summary (`Record::texts`:
    /// channel, addressee, content, e.g. a word of command's code).
    Said,
    /// A gap opened in a wire belt (rb-core `EngLog::Gap`): `item` how (`Record::texts`: "cutters",
    /// "bangalore", "shell", "tracks"), `v` its width, m, `at` its place; no man and no side (`who`
    /// `NONE`, `side` `u8::MAX`): the engineers' log does not say who opened it.
    Gap,
}

/// One event as the measures read it (see `Kind` for what each field holds).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub t: f64,
    pub kind: Kind,
    pub side: u8,
    pub flag: u8,
    pub cause: u8,
    pub class: u8,
    pub item: u16,
    pub who: u32,
    pub other: u32,
    /// Place, m; NaN where the mark has none of its own (a man's: the track has it).
    pub at: [f32; 2],
    pub v: f32,
}

impl Mark {
    fn new(t: f64, kind: Kind, side: u8, who: u32) -> Mark {
        Mark { t, kind, side, flag: 0, cause: UNKNOWN, class: UNKNOWN, item: u16::MAX, who, other: NONE, at: [f32::NAN; 2], v: f32::NAN }
    }
    /// The mark's own place, if it has one.
    pub fn place(&self) -> Option<V2> { self.at[0].is_finite().then(|| V2::new(self.at[0] as f64, self.at[1] as f64)) }
}

/// A platform as the measures name it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlatformInfo { pub ty: String, pub side: u8, pub unit: u32, pub target: bool }

/// A round type as the measures name it: its name, and whether an infantry weapon fires it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RoundInfo { pub name: String, pub infantry: bool }

/// Every man's place and state, sampled (`Tracker`): sample `k` of man `i` at `k * n + i`; and
/// every platform's at the same times, sample `k` of platform `j` at `k * pn + j` (its index in
/// `Record::platforms`: a vehicle's place, so that a band can say where the vehicles went).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Track {
    pub n: usize,
    pub t: Vec<f64>,
    /// Place in quarter metres (`QUARTER_M`), clamped to 0..16,383 m.
    pub xy: Vec<[u16; 2]>,
    /// State bits (`ST_*`).
    pub st: Vec<u8>,
    /// Entry time by person, empty for a run without delayed people. A person
    /// who never entered has +infinity. Earlier samples hold their entry point
    /// as the displacement origin, with state ST_WAITING.
    pub entry_s: Vec<f64>,
    /// Platforms: their number, places (as `xy`) and states (`ST_ABLE` while not knocked out,
    /// `ST_CASUALTY` once knocked out or destroyed).
    pub pn: usize,
    pub pxy: Vec<[u16; 2]>,
    pub pst: Vec<u8>,
}

pub const QUARTER_M: f64 = 0.25;
/// Nerve code (bits 0-2), casualty, out of action (gave himself up), posture (bits 5-6: 0 standing,
/// 1 kneeling, 2 prone), able (can act, not a casualty, not routed).
pub const ST_NERVE: u8 = 7;
pub const ST_CASUALTY: u8 = 8;
pub const ST_OUT: u8 = 16;
pub const ST_POSTURE_SHIFT: u8 = 5;
pub const ST_ABLE: u8 = 128;
/// Off the field, neither active nor lost. The nerve codes use only 0..=4.
pub const ST_WAITING: u8 = 7;

fn quarter_m(pos: V2) -> [u16; 2] {
    let q = |x: f64| (x / QUARTER_M).round().clamp(0.0, u16::MAX as f64) as u16;
    [q(pos.x), q(pos.y)]
}

impl Track {
    pub fn samples(&self) -> usize { self.t.len() }
    pub fn pos(&self, k: usize, i: usize) -> V2 { let q = self.xy[k * self.n + i]; V2::new(q[0] as f64 * QUARTER_M, q[1] as f64 * QUARTER_M) }
    pub fn state(&self, k: usize, i: usize) -> u8 { self.st[k * self.n + i] }
    /// Platform `j`'s place and state at sample `k`.
    pub fn ppos(&self, k: usize, j: usize) -> V2 { let q = self.pxy[k * self.pn + j]; V2::new(q[0] as f64 * QUARTER_M, q[1] as f64 * QUARTER_M) }
    pub fn pstate(&self, k: usize, j: usize) -> u8 { self.pst[k * self.pn + j] }
    /// The last sample at or before `t` (the first if `t` is before it); None without samples.
    pub fn at_or_before(&self, t: f64) -> Option<usize> {
        if self.t.is_empty() { return None }
        Some(self.t.partition_point(|&x| x <= t + 1e-9).saturating_sub(1))
    }
    /// Man `i`'s place at `t`, between the samples either side.
    pub fn pos_at(&self, i: usize, t: f64) -> Option<V2> {
        if i >= self.n { return None }
        let k = self.at_or_before(t)?;
        let entry = self.entry_s.get(i).copied().unwrap_or(f64::NEG_INFINITY);
        if t < entry { return None }
        // An entry can fall between two track samples. Only the fraction
        // of the interval after entry represents movement on the map.
        let start = self.t[k].max(entry);
        if k + 1 >= self.samples() || t <= start { return Some(self.pos(k, i)) }
        let f = ((t - start) / (self.t[k + 1] - start)).clamp(0.0, 1.0);
        Some(self.pos(k, i).lerp(self.pos(k + 1, i), f))
    }
}

/// At most this many samples in a run, and this many man-samples (about 5 bytes each), and never
/// more often than `MIN_EVERY_S`.
pub const MAX_SAMPLES: f64 = 400.0;
pub const MAX_MAN_SAMPLES: f64 = 1.5e6;
pub const MIN_EVERY_S: f64 = 2.0;

/// Samples the track during a run (read only), at a fixed interval chosen from the run's limit
/// and the number of men.
pub struct Tracker { every: f64, next: f64, track: Track }

impl Tracker {
    pub fn new(w: &World, limit_s: f64) -> Tracker {
        let n = w.persons.len();
        let every = (limit_s / MAX_SAMPLES).max(MIN_EVERY_S).max(limit_s * n as f64 / MAX_MAN_SAMPLES);
        Tracker { every, next: w.t, track: Track { n, pn: w.platforms.len(), ..Default::default() } }
    }
    /// Take a sample if one is due.
    pub fn sample(&mut self, w: &World) {
        if w.t + 1e-6 < self.next { return }
        self.push(w);
        while self.next <= w.t + 1e-6 { self.next += self.every; }
    }
    fn push(&mut self, w: &World) {
        let tr = &mut self.track;
        tr.t.push(w.t);
        for i in 0..tr.n {
            let Some(p) = w.persons.get(i) else { tr.xy.push([0, 0]); tr.st.push(ST_CASUALTY); continue };
            tr.xy.push(quarter_m(p.pos));
            let cas = p.is_casualty();
            let posture = match p.posture { rb_core::person::Posture::Standing => 0, rb_core::person::Posture::Kneeling => 1, rb_core::person::Posture::Prone => 2 };
            let able = p.can_act() && !cas && !p.nerve.state.routed();
            tr.st.push(p.nerve.state.code() | if cas { ST_CASUALTY } else { 0 } | if p.out_of_action { ST_OUT } else { 0 } | posture << ST_POSTURE_SHIFT | if able { ST_ABLE } else { 0 });
        }
        for j in 0..tr.pn {
            let Some(v) = w.platforms.get(j) else { tr.pxy.push([0, 0]); tr.pst.push(ST_CASUALTY); continue };
            tr.pxy.push(quarter_m(v.pos));
            tr.pst.push(if v.knocked_out || v.destroyed { ST_CASUALTY } else { ST_ABLE });
        }
    }
    /// The track, with a last sample at the run's end.
    pub fn finish(mut self, w: &World) -> Track {
        if self.track.t.last() != Some(&w.t) { self.push(w); }
        // The waiting coordinates in World are an implementation detail. Use
        // the actual cue time and entry place, including on the boundary tick.
        let tr = &mut self.track;
        for a in &w.arrivals.list {
            let entry = a.arrived_at.unwrap_or(f64::INFINITY);
            let until = tr.t.partition_point(|&t| t <= entry);
            let mark = |i: usize, n: usize, at: V2, xy: &mut [[u16; 2]], state: &mut [u8]| {
                let origin = quarter_m(at);
                for k in 0..until {
                    xy[k * n + i] = origin;
                    if tr.t[k] < entry { state[k * n + i] = ST_WAITING; }
                }
            };
            for &(id, at) in &a.persons {
                let i = id.0 as usize;
                if tr.entry_s.is_empty() { tr.entry_s.resize(tr.n, f64::NEG_INFINITY); }
                tr.entry_s[i] = entry;
                mark(i, tr.n, at, &mut tr.xy, &mut tr.st);
            }
            for &(id, at) in &a.platforms {
                mark(id.0 as usize, tr.pn, at, &mut tr.pxy, &mut tr.pst);
            }
        }
        self.track
    }
}

/// The record of a run: the marks in time order, what their indices name, and the track
/// (empty unless the run went through `Experiment::run`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Record {
    pub marks: Vec<Mark>,
    pub person_side: Vec<u8>,
    pub person_unit: Vec<u32>,
    /// Each man's billet (rb-core `Billet as u8`: his role in the unit, e.g. a platoon leader).
    pub person_billet: Vec<u8>,
    /// Each unit's name and parent (`NONE`: a top unit).
    pub units: Vec<(String, u32)>,
    pub platforms: Vec<PlatformInfo>,
    pub rounds: Vec<RoundInfo>,
    /// The distinct texts of the notes (`Kind::Note`).
    pub texts: Vec<String>,
    pub track: Track,
    /// When the run's end rule was first met, s, and its label (the outcome's name for the
    /// built-in rules); the run ended then, or `run_on_s` later (docs/11 §4). None: the run
    /// stopped before any rule held (a probe), or was not run through `Experiment::run`.
    pub end_met_s: Option<f64>,
    pub end_rule: String,
    pub deadline_rule: bool,
    pub run_on_cut: bool,
}

impl Record {
    /// Whether unit `u` is `top` or under it.
    pub fn under(&self, mut u: u32, top: u32) -> bool {
        let mut guard = 0;
        while u != NONE && guard < 64 { if u == top { return true } u = self.units.get(u as usize).map_or(NONE, |x| x.1); guard += 1; }
        false
    }
}

fn cause_of(m: Mechanism, burst: u8) -> u8 {
    match m { Mechanism::Bullet => 0, Mechanism::Fragment => if burst == UNKNOWN { 3 } else { burst }, Mechanism::Blade => 4, Mechanism::Blunt => 5, Mechanism::Burn | Mechanism::Blast => 6, Mechanism::Shot => if burst == UNKNOWN { 3 } else { burst } }
}

/// The record of the run in `w` (marks only: the track comes from the run's `Tracker`).
/// `stats.shot_class` holds the class of each `Event::Shot`, in order.
pub fn record(w: &World, stats: &Stats) -> Record {
    let n = w.persons.len();
    let side = |p: PersonId| w.persons.get(p.0 as usize).map_or(u8::MAX, |x| x.side.0);
    let mut r = Record {
        person_side: w.persons.iter().map(|p| p.side.0).collect(),
        person_unit: w.persons.iter().map(|p| p.unit.0).collect(),
        person_billet: w.persons.iter().map(|p| p.billet as u8).collect(),
        units: w.units.iter().map(|u| (u.name.clone(), u.parent.map_or(NONE, |p| p.0))).collect(),
        platforms: w.platforms.iter().map(|pl| PlatformInfo { ty: w.catalogue.platform(pl.ty).name.to_string(), side: pl.side.0, unit: pl.unit.map_or(NONE, |u| u.0), target: pl.target }).collect(),
        rounds: w.catalogue.rounds.iter().map(|x| RoundInfo { name: x.name.to_string(), infantry: x.weapon.is_some() }).collect(),
        ..Default::default()
    };
    let round_ix = |name: &str| w.catalogue.rounds.iter().position(|x| x.name == name).map_or(u16::MAX, |i| i as u16);
    let mut shots = 0usize;
    let mut last_class = vec![UNKNOWN; n];
    // per man: down already, first wound mark, casualty mark, killed mark, hits on him (t, cause, own, class, shooter)
    let mut down = vec![false; n];
    let mut wound_mark: Vec<Option<usize>> = vec![None; n];
    let mut cas_mark: Vec<Option<usize>> = vec![None; n];
    let mut killed_mark: Vec<Option<usize>> = vec![None; n];
    let mut hits_on: Vec<Vec<(f64, u8, u8, u8, u32)>> = vec![vec![]; n];
    let mut seen = [vec![false; n], vec![false; n]];
    let mut ko = vec![false; w.platforms.len()];
    let mut last_perf: Vec<Option<(u32, u16, f32)>> = vec![None; w.platforms.len()];
    // the last burst: (t, cause); grenades thrown and not yet burst; the last gun round's time
    let mut burst = (f64::NAN, UNKNOWN);
    let mut grenades: Vec<V2> = vec![];
    let mut gun_t = f64::NAN;
    let mech_at = |victim: usize, t: f64| w.persons[victim].body.wounds.iter().find(|wd| wd.inflicted_at == t).map(|wd| wd.mechanism);
    for e in &w.log.events {
        match e {
            Event::Shot { t, shooter, rounds, from, aim } => {
                let class = stats.shot_class.get(shots).copied().unwrap_or(UNKNOWN);
                shots += 1;
                if let Some(c) = last_class.get_mut(shooter.0 as usize) { *c = class; }
                let mut m = Mark::new(*t, Kind::Shot, side(*shooter), shooter.0);
                m.class = class; m.item = (*rounds).min(u16::MAX as u32) as u16; m.at = [from.x as f32, from.y as f32]; m.v = from.dist(*aim) as f32;
                if let Some(sg) = stats.shot_sight.get(shots - 1).filter(|x| x.is_finite()) { m.other = sg.round().max(0.0) as u32; }
                r.marks.push(m);
            }
            Event::Grenade { at, .. } => grenades.push(*at),
            Event::PlatformShot { t, by, platform, round, from, aim, .. } => {
                let ix = round_ix(round);
                if ix == u16::MAX { continue }
                gun_t = *t;
                let mut m = Mark::new(*t, Kind::GunShot, side(*by), by.0);
                m.other = platform.0; m.item = ix; m.at = [from.x as f32, from.y as f32]; m.v = from.dist(*aim) as f32;
                r.marks.push(m);
            }
            Event::Detonation { t, at } => {
                let cause = if let Some(i) = grenades.iter().position(|g| g.dist(*at) < 1e-6) { grenades.swap_remove(i); 3 }
                    else if gun_t == *t { 2 }
                    else if w.fires.iter().any(|f| f.start <= *t && *t <= f.end + 1.0) { 1 } else { 3 };
                burst = (*t, cause);
                let mut m = Mark::new(*t, Kind::Burst, u8::MAX, NONE);
                m.cause = cause; m.at = [at.x as f32, at.y as f32];
                if cause == 1 {
                    // the area fire it most likely came from: the nearest of those firing now
                    let d = |f: &rb_core::world::AreaFire| { let ab = f.b - f.a; let s = if ab.len() > 1e-9 { ((*at - f.a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0) } else { 0.0 }; (f.a + ab * s).dist(*at) };
                    if let Some((k, f)) = w.fires.iter().enumerate().filter(|(_, f)| f.start <= *t && *t <= f.end + 1.0).min_by(|a, b| d(a.1).total_cmp(&d(b.1))) { m.item = k as u16; m.side = side(f.by); }
                }
                r.marks.push(m);
            }
            Event::Hit { t, shooter, victim, range_m, .. } => {
                let v = victim.0 as usize;
                if v >= n || down[v] { continue }
                let own = shooter != victim && side(*shooter) == side(*victim);
                let b = if burst.0 == *t { burst.1 } else { UNKNOWN };
                let cause = mech_at(v, *t).map_or(if b == UNKNOWN { 0 } else { b }, |mc| cause_of(mc, b));
                let class = last_class.get(shooter.0 as usize).copied().unwrap_or(UNKNOWN);
                hits_on[v].push((*t, cause, own as u8, class, shooter.0));
                let mut m = Mark::new(*t, Kind::Hit, side(*shooter), shooter.0);
                m.other = victim.0; m.v = *range_m as f32; m.cause = cause; m.class = class; m.flag = own as u8;
                r.marks.push(m);
            }
            Event::Wounded { t, who, .. } => {
                let i = who.0 as usize;
                if i < n && wound_mark[i].is_none() { wound_mark[i] = Some(r.marks.len()); r.marks.push(Mark::new(*t, Kind::Wounded, side(*who), who.0)); }
            }
            Event::Incapacitated { t, who } | Event::Died { t, who } => {
                let i = who.0 as usize;
                if i >= n { continue }
                if !down[i] { down[i] = true; cas_mark[i] = Some(r.marks.len()); r.marks.push(Mark::new(*t, Kind::Casualty, side(*who), who.0)); }
                if matches!(e, Event::Died { .. }) && killed_mark[i].is_none() { killed_mark[i] = Some(r.marks.len()); r.marks.push(Mark::new(*t, Kind::Killed, side(*who), who.0)); }
            }
            Event::Surrendered { t, who } => r.marks.push(Mark::new(*t, Kind::Surrendered, side(*who), who.0)),
            Event::NerveChange { t, who, from, to } => {
                let mut m = Mark::new(*t, Kind::Nerve, side(*who), who.0);
                m.item = to.code() as u16; m.v = from.code() as f32;
                r.marks.push(m);
            }
            Event::Detected { t, observer, target, range_m } => {
                let (so, st) = (side(*observer), side(*target));
                let k = target.0 as usize;
                if so == st || so > 1 || k >= n || seen[so as usize][k] { continue }
                seen[so as usize][k] = true;
                let mut m = Mark::new(*t, Kind::Detected, so, observer.0);
                m.other = target.0; m.v = *range_m as f32;
                r.marks.push(m);
            }
            Event::PlatformHit { t, platform, by, round, perforated, range_m, .. } => {
                let k = platform.0 as usize;
                let Some(pl) = w.platforms.get(k) else { continue };
                let ix = round_ix(round);
                if pl.side == w.person(*by).side || ix == u16::MAX { continue }
                let mut m = Mark::new(*t, Kind::VehicleHit, side(*by), by.0);
                m.other = platform.0; m.item = ix; m.v = *range_m as f32; m.flag = *perforated as u8 | if pl.target { 4 } else { 0 };
                if *perforated { last_perf[k] = Some((by.0, ix, *range_m as f32)); }
                r.marks.push(m);
            }
            Event::PlatformState { t, platform, what } if what.starts_with("knocked out") => {
                let k = platform.0 as usize;
                let Some(pl) = w.platforms.get(k) else { continue };
                if ko[k] { continue }
                ko[k] = true;
                let mut m = Mark::new(*t, Kind::KnockedOut, pl.side.0, platform.0);
                m.at = [pl.pos.x as f32, pl.pos.y as f32];
                m.flag = if pl.target { 4 } else { 0 };
                if let Some((by, ix, range)) = last_perf[k] { m.other = by; m.item = ix; m.v = range; }
                r.marks.push(m);
            }
            Event::Boarded { t, who, platform, .. } => { let mut m = Mark::new(*t, Kind::Boarded, side(*who), who.0); m.other = platform.0; r.marks.push(m); }
            Event::Note { t, text, .. } | Event::Reason { t, why: text, .. } if !text.is_empty() => {
                let who = match e { Event::Note { who, .. } => *who, Event::Reason { who, .. } => Some(*who), _ => None };
                let ix = match r.texts.iter().position(|x| x == text) { Some(i) => i, None => { r.texts.push(text.clone()); r.texts.len() - 1 } };
                if ix >= u16::MAX as usize { continue }
                let mut m = Mark::new(*t, Kind::Note, who.map_or(u8::MAX, side), who.map_or(NONE, |p| p.0));
                m.item = ix as u16;
                r.marks.push(m);
            }
            Event::MsgSent { t, sender, summary, .. } => {
                let ix = match r.texts.iter().position(|x| x == summary) { Some(i) => i, None => { r.texts.push(summary.clone()); r.texts.len() - 1 } };
                if ix >= u16::MAX as usize { continue }
                let mut m = Mark::new(*t, Kind::Said, side(*sender), sender.0);
                m.item = ix as u16;
                r.marks.push(m);
            }
            Event::Dismounted { t, who, platform } => { let mut m = Mark::new(*t, Kind::Dismounted, side(*who), who.0); m.other = platform.0; r.marks.push(m); }
            Event::CasualtyCarry { t, carrier, patient, carrying: true } => { let mut m = Mark::new(*t, Kind::Carried, side(*patient), patient.0); m.other = carrier.0; r.marks.push(m); }
            _ => {}
        }
    }
    // Causes: a man's first wound takes the hit of his worst wound; a casualty or a death the
    // last hit on him at or before it; a vehicle hit is flagged when the vehicle was lost.
    for i in 0..n {
        let worst = w.persons[i].body.wounds.iter().fold(None::<&rb_core::body::Wound>, |a, wd| match a { Some(x) if x.ais >= wd.ais => Some(x), _ => Some(wd) });
        if let (Some(k), Some(wd)) = (wound_mark[i], worst) {
            let h = hits_on[i].iter().find(|h| h.0 == wd.inflicted_at);
            let m = &mut r.marks[k];
            match h { Some(h) => { m.cause = h.1; m.flag = h.2; m.class = h.3; m.other = h.4; } None => m.cause = cause_of(wd.mechanism, UNKNOWN) }
        }
        for k in [cas_mark[i], killed_mark[i]].into_iter().flatten() {
            let t = r.marks[k].t;
            if let Some(h) = hits_on[i].iter().rev().find(|h| h.0 <= t) { let m = &mut r.marks[k]; m.cause = h.1; m.flag = h.2; m.class = h.3; m.other = h.4; }
        }
    }
    let mut ko_t: Vec<Option<f64>> = vec![None; w.platforms.len()];
    for m in r.marks.iter().filter(|m| m.kind == Kind::KnockedOut) { ko_t[m.who as usize] = Some(m.t); }
    for m in r.marks.iter_mut().filter(|m| m.kind == Kind::VehicleHit) {
        if ko_t.get(m.other as usize).copied().flatten().is_some_and(|t| t >= m.t) { m.flag |= 2; }
    }
    // Gaps in wire, from the engineers' log, merged in time order (a stable sort: marks of the
    // same time keep their order).
    let mut gaps = false;
    for e in &w.eng.log {
        if let rb_core::engineering::EngLog::Gap { t, width_m, how, at, .. } = e {
            if *width_m <= 0.0 { continue }  // (a charge too short for the belt: logged, no gap)
            let ix = match r.texts.iter().position(|x| x == how) { Some(i) => i, None => { r.texts.push(how.to_string()); r.texts.len() - 1 } };
            if ix >= u16::MAX as usize { continue }
            let mut m = Mark::new(*t, Kind::Gap, u8::MAX, NONE);
            m.item = ix as u16;
            m.v = *width_m as f32;
            m.at = [at.x as f32, at.y as f32];
            r.marks.push(m);
            gaps = true;
        }
    }
    if gaps { r.marks.sort_by(|a, b| a.t.total_cmp(&b.t)); }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::person::NerveState;

    /// Marks from a hand-made event list: one detection per side and man seen, the class of
    /// each shot from `Stats::shot_class`, a hit at a grenade's burst caused by it, the
    /// casualty and the death taking the last hit's cause and shooter, a nerve change's codes.
    #[test]
    fn marks_from_events() {
        let sc = crate::scenario::find("cqb-duel-open").unwrap();
        let ground = (sc.terrain)();
        let mut w = (sc.build)(&crate::scenario::ScenarioConfig::default(), &ground);
        let (a, b) = (PersonId(0), PersonId(1));
        let at = V2::new(10.0, 10.0);
        w.log.events = vec![
            Event::Detected { t: 0.5, observer: a, target: b, range_m: 40.0 },
            Event::Detected { t: 0.7, observer: a, target: b, range_m: 39.0 },
            Event::Shot { t: 1.0, shooter: a, rounds: 3, from: V2::new(0.0, 0.0), aim: V2::new(30.0, 40.0) },
            Event::Grenade { t: 2.0, thrower: a, at },
            Event::Detonation { t: 3.0, at },
            Event::Hit { t: 3.0, shooter: a, victim: b, region: rb_core::body::Region::ALL[0], energy_j: 100.0, range_m: 12.0 },
            Event::Incapacitated { t: 4.0, who: b },
            Event::Hit { t: 4.5, shooter: a, victim: b, region: rb_core::body::Region::ALL[0], energy_j: 100.0, range_m: 12.0 },
            Event::Died { t: 5.0, who: b },
            Event::NerveChange { t: 6.0, who: a, from: NerveState::Steady, to: NerveState::Broken },
            Event::CasualtyCarry { t: 7.0, carrier: a, patient: b, carrying: true },
            Event::CasualtyCarry { t: 8.0, carrier: a, patient: b, carrying: false },
        ];
        let stats = Stats { shot_class: vec![class_code(WeaponClass::Smg)], ..Default::default() };
        let r = record(&w, &stats);
        let kinds: Vec<Kind> = r.marks.iter().map(|m| m.kind).collect();
        assert_eq!(kinds, vec![Kind::Detected, Kind::Shot, Kind::Burst, Kind::Hit, Kind::Casualty, Kind::Killed, Kind::Nerve, Kind::Carried]);
        assert_eq!((r.marks[7].who, r.marks[7].other, r.marks[7].t), (b.0, a.0, 7.0));
        let shot = r.marks[1];
        assert_eq!((shot.class, shot.item, shot.v), (2, 3, 50.0));
        assert_eq!(r.marks[2].cause, 3);
        let hit = r.marks[3];
        assert_eq!((hit.cause, hit.other, hit.v, hit.flag), (3, 1, 12.0, (w.persons[0].side == w.persons[1].side) as u8));
        assert_eq!((r.marks[4].cause, r.marks[4].other, r.marks[5].cause), (3, 0, 3));
        assert_eq!((r.marks[6].item, r.marks[6].v), (3, 0.0));
        assert_eq!(r.person_side.len(), w.persons.len());
        assert_eq!(r.person_billet, w.persons.iter().map(|p| p.billet as u8).collect::<Vec<_>>());
    }

    #[test]
    fn staged_track_uses_entry_time_and_origin() {
        let sc = crate::scenario::find("drill-kit-arrival").unwrap();
        let mut w = (sc.build)(&Default::default(), &(sc.terrain)());
        let (id, at) = w.arrivals.list[0].persons[0];
        let i = id.0 as usize;
        for entry in [None, Some(2.0), Some(2.5)] {
            w.arrivals.list[0].arrived_at = entry;
            w.t = 0.;
            w.person_mut(id).pos = V2::new(50_000., 50_000.);
            let mut tk = Tracker::new(&w, 100.);
            tk.sample(&w);
            w.t = 2.;
            tk.sample(&w);
            w.t = 4.;
            if entry.is_some() { w.person_mut(id).pos = at + V2::new(3., 0.); }
            let tr = tk.finish(&w);
            assert_eq!(tr.state(0, i), ST_WAITING);
            assert_eq!(tr.pos_at(i, 1.99), None);
            assert!(tr.pos(0, i).dist(at) < 0.2);
            if let Some(t) = entry {
                assert_eq!(tr.state(1, i) == ST_WAITING, t > 2.);
                assert_eq!(tr.pos_at(i, t - 0.01), None);
                let origin = tr.pos_at(i, t).unwrap();
                assert!(origin.dist(at) < 0.2);
                let mid = tr.pos_at(i, (t + 4.) / 2.).unwrap();
                assert!((mid.x - origin.x - 1.5).abs() < 1e-9);
            } else {
                assert_eq!(tr.state(2, i), ST_WAITING);
                assert_eq!(tr.pos_at(i, 4.), None);
            }
        }
    }

    /// The track samples at its interval, interpolates between samples and keeps the last.
    #[test]
    fn track_samples_and_places() {
        let sc = crate::scenario::find("cqb-duel-open").unwrap();
        let ground = (sc.terrain)();
        let mut w = (sc.build)(&crate::scenario::ScenarioConfig::default(), &ground);
        let mut tk = Tracker::new(&w, 100.0);
        let x0 = w.persons[0].pos;
        for k in 0..=10 { w.t = k as f64; w.persons[0].pos = x0 + V2::new(k as f64, 0.0); tk.sample(&w); }
        let tr = tk.finish(&w);
        assert_eq!(tr.t, vec![0.0, 2.0, 4.0, 6.0, 8.0, 10.0]);
        let p = tr.pos_at(0, 3.0).unwrap();
        assert!((p.x - (x0.x + 3.0)).abs() <= 0.25, "{p:?}");
        assert_eq!(tr.at_or_before(5.0), Some(2));
        assert!(tr.state(0, 0) & ST_ABLE != 0);
    }
}
