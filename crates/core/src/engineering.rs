//! Field engineering (docs/20-obstacles-engineers.md): what wire is made of, mines and
//! minefields, engineers' tools, cleared lanes, and the believed marks men keep of mines and
//! lanes. Era-free: the kinds of wire, the mine types and the tools are data of each pack
//! (`engineering.toml`), every number a `Param` with a grade and a source.
//!
//! Truth and belief (docs/01 P3): the mines themselves are in `World::eng` (truth, read only by
//! the kernel); a man knows of mines through `Belief::mines` (a sign seen, a blast seen or heard,
//! a mine found, a warning told) and of lanes through `Belief::lanes` (tape seen, a lane he
//! cleared, a report). Wire belts are terrain (`Terrain::obstacles`): in plain sight, and their
//! gaps are known through the believed map (`crate::believed`) and reports.
use crate::data::Param;
use crate::geom::{point_segment, V2};
use crate::{PersonId, Side, Time};

// ------------------------------------------------------------------ wire

/// A kind of wire obstacle (pack `[wire.<kind>]`): its build, how it holds a man crossing it and
/// how fast it is cut by hand.
#[derive(Clone, Debug)]
pub struct WireKind {
    pub name: &'static str,
    /// Depth of one belt across the line, m (default of a `[[map.wire]]` of this kind).
    pub depth_m: Param,
    /// Height of the wire, m (low wire ~0.3; a double apron ~0.9-1.0; concertina ~0.9).
    pub height_m: Param,
    /// Time to pick and push through one metre of uncut belt, s (its pass speed is 1 / this).
    pub cross_s_per_m: Param,
    /// Chance per metre of uncut belt crossed that a man is caught (snagged, held).
    pub catch_per_m: Param,
    /// Mean time to get free once caught, s (exponential).
    pub free_s: Param,
    /// Time for one man with wire cutters to cut a lane one metre deeper, s.
    pub cut_s_per_m: Param,
    /// Width of a lane cut by hand, m.
    pub lane_m: Param,
}

/// The wire of a belt as the kernel reads it (values of its `WireKind`, or the scenario's own).
/// A belt without one (`Obstacle::wire == None`) is the plain obstacle of the 1916 raid: a pass
/// speed and nothing else.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WireSpec {
    pub kind: &'static str,
    pub height_m: f64,
    pub catch_per_m: f64,
    pub free_s: f64,
    pub cut_s_per_m: f64,
    pub lane_m: f64,
}

// ------------------------------------------------------------------ mines

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MineClass { AntiPersonnel, AntiTank }

/// What a mine does when it fires.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MineEffect {
    /// A small blast mine (Schu-mine): the foot and lower leg of the man on it (`foot_ais`),
    /// fragments of its `munition` around.
    Blast,
    /// A bounding mine (S-mine): after `delay_s` it jumps and bursts at the munition's burst
    /// height with its fragments.
    Bounding,
    /// An anti-tank blast mine (Teller): the track and running gear over it.
    Track,
}

/// A mine type (pack `[[mine]]`).
#[derive(Clone, Debug)]
pub struct MineType {
    pub name: &'static str,
    pub class: MineClass,
    pub effect: MineEffect,
    /// Effective width of the trigger for a man walking over it, m: a mine whose centre lies
    /// within half of it of his path is under his feet (pressure plate and prongs, foot width,
    /// the share of the path his soles tread), or a tripwire's length. For an anti-tank mine,
    /// the plate's width added to a track's.
    pub trigger_w_m: Param,
    /// Chance it fires when stepped on (or driven over) in that band: reliability of the fuze.
    pub fire_p: Param,
    /// Least load that fires it, kg (a Teller mine needs a vehicle).
    pub fire_kg: Param,
    /// Bounding mines: time from the trigger to the burst, s.
    pub delay_s: Param,
    /// The burst (fragments, sound) as an area-fire munition of the pack (`[[munition]]`), if any.
    pub munition: Option<&'static str>,
    /// Blast mines: severity (AIS) of the wound to the leg of the man on it.
    pub foot_ais: u8,
    /// A metal case or fuze (found by a detector); a wooden or glass mine is not.
    pub metal: bool,
    /// Something of it above the ground that a hand feeling ahead finds (the S-mine's three
    /// prongs, a trip wire), as against a mine buried flush that only a probe finds (pack
    /// `cue`, default false; docs/20 §15).
    pub cue: bool,
    pub mass_kg: Param,
}

/// A minefield laid in the scenario (`[[minefield]]`): a strip from `a` to `b`, `depth_m` deep
/// across the line (centred on it), laid by `side`, with or without warning signs and a fence
/// along its edges (`marked`). `surface`: laid on top of the ground, not buried (a road
/// necklace laid in haste): the mines themselves are seen (docs/20 §1). `at_only`: every mine in
/// it is an anti-tank mine (men on foot walk over it unharmed, and know it).
#[derive(Clone, Debug)]
pub struct Minefield {
    pub label: String,
    pub a: V2,
    pub b: V2,
    pub depth_m: f64,
    pub side: Side,
    pub marked: bool,
    pub surface: bool,
    pub at_only: bool,
}
impl Minefield {
    pub fn covers(&self, p: V2) -> bool { strip_covers(self.a, self.b, 0.5 * self.depth_m, p) }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MineState { Live, Fired, Lifted }

#[derive(Clone, Copy, Debug)]
pub struct Mine {
    pub pos: V2,
    pub ty: u16,
    pub field: u16,
    pub state: MineState,
}

/// A cleared lane: from `a` to `b`, `width_m` wide, cleared by `side` at `t`, taped (`marked`)
/// or not.
#[derive(Clone, Copy, Debug)]
pub struct Lane {
    pub a: V2,
    pub b: V2,
    pub width_m: f64,
    pub side: Side,
    pub t: Time,
    pub marked: bool,
    pub by: PersonId,
}
impl Lane {
    pub fn covers(&self, p: V2) -> bool { strip_covers(self.a, self.b, 0.5 * self.width_m, p) }
}

// ------------------------------------------------------------------ tools

/// An engineer's tool (pack `[[tool]]`) and what it does.
#[derive(Clone, Copy, Debug)]
pub enum ToolKind {
    /// Hand wire cutters: cut a lane at the wire kind's `cut_s_per_m` divided by `rate`.
    Cutters { rate: Param },
    /// A Bangalore torpedo of `sections` joined lengths of `section_m`: pushed into a belt from
    /// its edge (`place_s`), fired (`fuse_s` after he pulls the igniter), it blows a gap `gap_m`
    /// wide along its length and sets off the mines within `mine_clear_m` of it. Its blast and
    /// fragments are the pack munition `munition`. It fails to fire with chance `misfire_p` (a
    /// dud igniter or a fuse gone out); then a man crawls back to it and fits a new igniter
    /// (`reprime_s`), and it fires `fuse_s` after that.
    Bangalore { section_m: Param, sections: u32, gap_m: Param, place_s: Param, fuse_s: Param, mine_clear_m: Param, munition: &'static str, misfire_p: Param, reprime_s: Param },
    /// A mine detector: sweeps a lane `lane_m` wide, finding a metal mine with chance `p_metal`
    /// (`p_other` a wooden or glass one); `lift_s` to mark or lift each find. The lane goes
    /// forward as a task (docs/20 §10): `work.m2_per_man_h` of lane per man-hour of the party
    /// at it (up to `work.party_max` men), times `work.night_factor` in the dark.
    Detector { lane_m: Param, work: TaskRate, p_metal: Param, p_other: Param, lift_s: Param },
    /// A probe (prodder, bayonet), or any method of clearing by hand (docs/20 §15: each row of
    /// kind `probe` is a method: prodding every few inches, feeling ahead on hands and knees):
    /// a lane `lane_m` wide, prone, at the task rate `work`, finding a mine with chance `p_find`,
    /// a mine with a cue a hand finds (`MineType::cue`: prongs, a trip wire) with chance `p_cue`
    /// (pack key absent: `p_find`), `lift_s` for each.
    Probe { lane_m: Param, work: TaskRate, p_find: Param, p_cue: Param, lift_s: Param },
    /// Marking tape (white tape on pickets): a cleared lane is marked, seen by others.
    Tape,
}

/// The rate of a piece of work done by a party (docs/20 §10, docs/42 §26.4): so much of the
/// task (m² of lane here) per man-hour of the whole party (its prodders, markers, lifters and
/// leader together, as the manuals count it), with at most `party_max` men at it at once (the
/// task's front), and `night_factor` of the day's output in the dark.
#[derive(Clone, Copy, Debug)]
pub struct TaskRate { pub m2_per_man_h: Param, pub party_max: u32, pub night_factor: Param }
impl TaskRate {
    /// Speed along a lane `lane_m` wide for `men` at it (clamped to 1..=party_max) at ambient
    /// light `light` (fraction of daylight): night below `dark`, day from `day`, linear between.
    pub fn lane_mps(&self, lane_m: f64, men: u32, light: f64, dark: f64, day: f64) -> f64 {
        let n = men.clamp(1, self.party_max.max(1)) as f64;
        let k = ((light - dark) / (day - dark).max(1e-9)).clamp(0.0, 1.0);
        let f = self.night_factor.v() + (1.0 - self.night_factor.v()) * k;
        self.m2_per_man_h.v() * n * f / 3600.0 / lane_m.max(0.1)
    }
}

#[derive(Clone, Debug)]
pub struct Tool {
    pub name: &'static str,
    pub kind: ToolKind,
    pub mass_kg: Param,
}

/// The engineer kit a man carries: tool index and count (Bangalores and charges are used up).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kit {
    pub tools: Vec<(u16, u32)>,
}

/// What a man knows of his own engineer kit and work (`SelfView::eng`). All zero / false for a
/// man without any.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EngView {
    pub cutters: bool,
    pub bangalores: u32,
    /// Length of his Bangalore torpedo, m (sections joined).
    pub bangalore_m: f64,
    pub detector: bool,
    pub probe: bool,
    pub tape: bool,
    /// An engineer by role (trained to breach: billet trait `engineer`).
    pub engineer: bool,
    /// What he is doing (None: no engineer work).
    pub work: Option<WorkView>,
    /// Caught in the wire.
    pub caught: bool,
    /// A Bangalore of his is placed and lit, firing at this time.
    pub charge_fires_at: Option<Time>,
    /// A Bangalore that did not go off: his own, or a mate's beside him who is down (its near
    /// end; he knows: no blast came when it was due).
    pub failed_charge: Option<V2>,
    /// A lane of his party left unfinished (its man down or gone) that he is the one to take up
    /// (the nearest able engineer of the party, `take_up_s` after it stopped): the head of the
    /// lane as cleared (where he goes, along it) and where it was going (docs/20 §15).
    pub take_up: Option<(V2, V2)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WorkView {
    Cutting { to: V2 },
    Placing { until: Time },
    Probing { to: V2 },
    Sweeping { to: V2 },
    Lifting { until: Time },
}

/// Engineer work in progress (kernel state).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Work {
    /// Cutting through belt `belt` toward `to` (the far side), at `along` m from its `a`.
    Cut { belt: u16, to: V2, along: f64 },
    /// Pushing Bangalore tool `tool` into belt `belt` toward `to`, until `until`.
    Place { belt: u16, to: V2, tool: u16, until: Time },
    /// Clearing a lane from `start` to `to` with tool `tool` (a detector, or a probe/bayonet:
    /// `tool` None), held at a find until `lift_until`.
    Clear { start: V2, to: V2, tool: Option<u16>, detector: bool, lift_until: Time },
    /// Fitting a new igniter to the failed Bangalore lying from `at`, until `until`.
    Reprime { at: V2, until: Time },
}
impl Work {
    pub fn view(&self) -> WorkView {
        match *self {
            Work::Cut { to, .. } => WorkView::Cutting { to },
            Work::Place { until, .. } | Work::Reprime { until, .. } => WorkView::Placing { until },
            Work::Clear { to, detector: true, .. } => WorkView::Sweeping { to },
            Work::Clear { to, .. } => WorkView::Probing { to },
        }
    }
}

/// A lane a party was clearing, left unfinished when the man at it fell, broke or went (docs/20
/// §15): cleared from `a` to `b` (its head) toward `to`, by `by` of `unit` with tool `tool`
/// (None: his bayonet) at `t`; `taken` once another man of the party has taken it up. The task is
/// the party's (FM 5-31, 1943, para 43.12: eight prodders), so the next man goes on with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeftLane { pub a: V2, pub b: V2, pub to: V2, pub tool: Option<u16>, pub detector: bool, pub by: PersonId, pub side: Side, pub unit: crate::UnitId, pub t: Time, pub taken: bool }

/// A Bangalore lit: lying from `at` (the belt's edge) toward `to`, `length_m` long, firing at
/// `fires`; placed by `by` with tool `tool`, into belt `belt`. `failed`: it did not go off when
/// due (a misfire), and lies there until a man re-primes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charge { pub at: V2, pub to: V2, pub length_m: f64, pub fires: Time, pub by: PersonId, pub tool: u16, pub belt: u16, pub failed: bool }

/// Engineer acts (`Act::Engineer`). Each is a request the kernel checks (P2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EngAct {
    /// Cut a lane through the wire belt he is at, toward `to` (the far side). Kneeling, at the
    /// cutting rate; the lane opens when he is through.
    Cut { to: V2 },
    /// Push his Bangalore into the belt he is at, toward `to`, and light it (busy `place_s`; it
    /// fires `fuse_s` later).
    PlaceBangalore { to: V2 },
    /// Clear a lane by probing to `to` (prone), or by sweeping with his detector (upright).
    Probe { to: V2 },
    Sweep { to: V2 },
    /// Fit a new igniter to the failed Bangalore he is at (busy the tool's `reprime_s`; it fires
    /// `fuse_s` later).
    Reprime,
    /// Stop engineer work.
    Stop,
}

// ------------------------------------------------------------------ belief

/// How a man came to believe in mines somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// `Seen`: the mines themselves, laid on the surface (docs/20 §1).
pub enum MineCue { Sign, Blast, Found, Told, Seen }

/// A stretch of ground a man believes mined: within `half_w` of the segment `a`-`b`.
/// `at_only`: he knows them for anti-tank mines (a man on foot does not set them off, so only a
/// vehicle keeps off them).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MineMark { pub a: V2, pub b: V2, pub half_w: f64, pub at: Time, pub cue: MineCue, pub at_only: bool }
impl MineMark {
    /// A disc round a point (a blast, a find, a report) or the rectangle of a signed field.
    pub fn covers(&self, p: V2) -> bool { if self.a == self.b { p.dist(self.a) <= self.half_w } else { strip_covers(self.a, self.b, self.half_w, p) } }
}

/// A lane he believes clear: within `half_w` of `a`-`b`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaneMark { pub a: V2, pub b: V2, pub half_w: f64, pub at: Time }
impl LaneMark {
    pub fn covers(&self, p: V2) -> bool { strip_covers(self.a, self.b, self.half_w + 0.25, p) }
}

/// Strip from `a` to `b` (flat ends), half width `h`.
pub fn strip_covers(a: V2, b: V2, h: f64, p: V2) -> bool {
    let d = b - a;
    let l = d.len();
    if l < 1e-9 { return p.dist(a) <= h }
    let u = d * (1.0 / l);
    let r = p - a;
    let s = r.dot(u);
    s >= 0.0 && s <= l && u.cross(r).abs() <= h
}
/// Within `h` of the segment `a`-`b` (round ends).
pub fn strip_covers_round(a: V2, b: V2, h: f64, p: V2) -> bool { point_segment(p, a, b).0 <= h }

/// Is `p` in a believed mined area and in no believed lane (for a man on foot: anti-tank mines
/// he knows for what they are do not count)?
pub fn believed_mined(mines: &[MineMark], lanes: &[LaneMark], p: V2) -> bool { believed_mined_by(mines, lanes, p, false) }

/// The same for a man on foot (`vehicle` false) or a vehicle (every mark counts).
pub fn believed_mined_by(mines: &[MineMark], lanes: &[LaneMark], p: V2, vehicle: bool) -> bool {
    mines.iter().any(|m| (vehicle || !m.at_only) && m.covers(p)) && !lanes.iter().any(|l| l.covers(p))
}

/// The first point of the straight way `from`-`to` (sampled each metre) that he believes mined
/// (outside his believed lanes), with the distance to it.
pub fn first_mined(mines: &[MineMark], lanes: &[LaneMark], from: V2, to: V2) -> Option<(V2, f64)> { first_mined_by(mines, lanes, from, to, false) }

/// A way is planned inside a lane's tape, `LANE_KEEP_M` within its cleared width (where he
/// stands, `LaneMark::covers` is more lenient: he does not freeze for a step off the axis).
pub fn first_mined_by(mines: &[MineMark], lanes: &[LaneMark], from: V2, to: V2, vehicle: bool) -> Option<(V2, f64)> {
    if mines.is_empty() { return None }
    let l = from.dist(to);
    let n = (l.ceil() as usize).max(1);
    let mined = |p: V2| mines.iter().any(|m| (vehicle || !m.at_only) && m.covers(p)) && !lanes.iter().any(|l| strip_covers(l.a, l.b, l.half_w - LANE_KEEP_M, p));
    (0..=n).map(|i| from.lerp(to, i as f64 / n as f64)).find(|&p| mined(p)).map(|p| (p, p.dist(from)))
}

/// See `first_mined_by`, m (grade D; drill-mine-lane seed 8: a man bound for a point beyond a
/// 1.5 m lane walked its last 15 m 0.8 m off its axis, outside the swept band, and set off an
/// S-mine the detector's sweep had not reached).
pub const LANE_KEEP_M: f64 = 0.15;

// ------------------------------------------------------------------ the record

/// Things that happened, for the replay and the run summary (docs/20 §8).
#[derive(Clone, Debug, PartialEq)]
pub enum EngLog {
    /// A gap opened in belt `belt` at `along` m from its `a`, `width_m` wide: `how` "cutters",
    /// "bangalore", "shell".
    Gap { t: Time, belt: u16, along: f64, width_m: f64, how: &'static str, at: V2 },
    /// A man caught in the wire from `t` until `until`.
    Caught { t: Time, who: PersonId, at: V2, until: Time },
    /// A mine fired: type, place, the man (or vehicle) that set it off.
    MineFired { t: Time, ty: u16, at: V2, who: Option<PersonId>, vehicle: Option<u32> },
    /// A mine found (and marked or lifted) by `who`.
    MineFound { t: Time, at: V2, who: PersonId },
    /// Side `side` first believes in field `field` (a man of it does).
    FieldKnown { t: Time, field: u16, side: Side },
    /// A lane cleared and (if `marked`) taped.
    Lane { t: Time, a: V2, b: V2, width_m: f64, side: Side, marked: bool },
    /// A Bangalore placed (or re-primed) at `at` toward `to` by `who`, firing at `fires`.
    Charge { t: Time, at: V2, to: V2, who: PersonId, fires: Time },
    /// A Bangalore placed by `who` at `at` that did not fire when due.
    Misfire { t: Time, at: V2, who: PersonId },
    /// Engineer work started or ended by `who` ("cut", "probe", "sweep", "place").
    Work { t: Time, who: PersonId, what: &'static str, start: bool, at: V2 },
}

/// Counts for the run summary and validation bands (docs/20 §7). Default: none happened.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EngSummary {
    /// First gap opened in a belt by a man (cutters or Bangalore) and first lane cleared through
    /// a minefield, s (None: none).
    pub first_gap_s: Option<Time>,
    pub first_lane_s: Option<Time>,
    pub gaps_cut: u32,
    pub gaps_blown: u32,
    pub gaps_shelled: u32,
    pub lanes: u32,
    pub caught: u32,
    /// Mines fired under men, of them by the side who did not lay them; men hit by mines
    /// (the man on it and those struck by its fragments); vehicles stopped by mines.
    pub mines_fired: u32,
    pub mine_casualties: u32,
    /// The same by the side of the man hit (index: side 0, 1; T5, docs/38 §16).
    pub mine_casualties_side: [u32; 2],
    pub vehicles_mined: u32,
    pub mines_found: u32,
    /// Men of the attacker (side 0 by default: `crossed_side`) past the far edge of the first
    /// obstacle (`crossed_line`) and when the share `crossed_share` of them first was, s.
    pub crossed: u32,
    pub half_crossed_s: Option<Time>,
}

/// Field engineering in a world (`World::eng`). Empty (the default) in a scenario without wire
/// kinds, mines or engineer kit: then nothing in the kernel looks at it.
#[derive(Clone, Debug, Default)]
pub struct Engineering {
    pub wire_kinds: Vec<WireKind>,
    pub mine_types: Vec<MineType>,
    pub tools: Vec<Tool>,
    /// Area-fire munitions that cut wire by chance (pack `[[shell_cut]]`): name, the ground of
    /// wire one round bursting in a belt cuts, m² (a lane `Munition::wire_gap_m` wide through a
    /// belt of a kind opens with the chance area / (gap × depth)). A munition not listed cuts
    /// with every round in the belt (as before, docs/06 "The 1916 pack").
    pub shell_cut: Vec<(&'static str, Param)>,
    pub fields: Vec<Minefield>,
    pub mines: Vec<Mine>,
    pub lanes: Vec<Lane>,
    /// Per person (index = PersonId): his engineer kit (empty when nobody has any).
    pub kit: Vec<Kit>,
    pub log: Vec<EngLog>,
    pub summary: EngSummary,
    /// Per person (index = PersonId): the engineer work he is at, and until when he is caught
    /// in wire (kernel state, docs/20 §2, §5; empty until someone works or is caught).
    pub work: Vec<Option<Work>>,
    pub caught_until: Vec<Time>,
    /// Bangalores lit and not yet fired.
    pub charges: Vec<Charge>,
    /// Lanes left unfinished by the man at them (docs/20 §15).
    pub left: Vec<LeftLane>,
    /// Delay before a man of the party takes up a lane left unfinished, s (pack `[clearing]
    /// take_up_s`; absent: `TAKE_UP_S`).
    pub take_up_s: f64,
    /// The side that laid a field knows it from the start (pack `[clearing] own_fields_known`,
    /// absent: off): its men are briefed on it as on a charted field of the enemy's (docs/20 §15).
    pub own_fields_known: bool,
    /// The line men cross for `EngSummary::crossed` (`a`, `b`, far side the left of a→b), the
    /// side counted and the share that counts as "the force through".
    pub cross_line: Option<(V2, V2, Side, f64)>,
}
impl Engineering {
    /// Anything for the kernel to do?
    pub fn active(&self) -> bool { !self.mines.is_empty() || self.kit.iter().any(|k| !k.tools.is_empty()) || self.cross_line.is_some() }
    pub fn tool(&self, name: &str) -> Option<u16> { self.tools.iter().position(|t| t.name == name).map(|i| i as u16) }
    pub fn mine_type(&self, name: &str) -> Option<u16> { self.mine_types.iter().position(|t| t.name == name).map(|i| i as u16) }
    pub fn wire_kind(&self, name: &str) -> Option<&WireKind> { self.wire_kinds.iter().find(|k| k.name == name) }
    /// Count of tools of `f`'s kind man `i` carries.
    pub fn count(&self, i: usize, f: impl Fn(&ToolKind) -> bool) -> u32 {
        self.kit.get(i).map_or(0, |k| k.tools.iter().filter(|(t, _)| f(&self.tools[*t as usize].kind)).map(|(_, n)| *n).sum())
    }
    /// The first tool of `f`'s kind man `i` carries.
    pub fn first(&self, i: usize, f: impl Fn(&ToolKind) -> bool) -> Option<(u16, &Tool)> {
        self.kit.get(i)?.tools.iter().filter(|(_, n)| *n > 0).map(|(t, _)| (*t, &self.tools[*t as usize])).find(|(_, t)| f(&t.kind))
    }
    /// Use one of tool `t` of man `i`.
    pub fn use_one(&mut self, i: usize, t: u16) {
        if let Some(k) = self.kit.get_mut(i) { if let Some(e) = k.tools.iter_mut().find(|e| e.0 == t) { e.1 = e.1.saturating_sub(1); } }
    }
    /// Mass of a kit, kg.
    pub fn kit_kg(&self, k: &Kit) -> f64 { k.tools.iter().map(|(t, n)| self.tools[*t as usize].mass_kg.v() * *n as f64).sum() }
}

/// A lane left unfinished is taken up this long after it stopped, s (grade D: the next man sees
/// the prodder down, waits for the fire to show itself, crawls up; no figure found).
pub const TAKE_UP_S: f64 = 30.0;

/// Is the believed mine area on the way: where to go instead (docs/20 §4). `Through(p)`: the
/// way is clear in his belief (p the original goal or a lane end on the way); `Halt(p)`: stop
/// at `p`, short of the mined ground; `Around(p)`: go round one end of it by `p`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MineRoute { Through(V2), Halt(V2), Around(V2) }

/// How far short of believed mined ground a man halts, m (grade D: he stops when he sees the
/// sign or the casualty, a pace or two off).
pub const HALT_SHORT_M: f64 = 3.0;
/// Room left round the end of a believed mined strip, m (grade D).
pub const ROUND_END_M: f64 = 8.0;
/// In a lane, a man further than this off its axis steers back onto it, m (grade D: the tape
/// either side of a 1.5 m lane; a file walks its middle).
pub const LANE_AXIS_M: f64 = 0.3;
/// A way round is taken when no longer than this times the straight way (grade D).
pub const ROUND_MAX_F: f64 = 1.6;
/// Room left at a strip's corner when going round it by the near corner alone, m (grade D: a
/// pace or two clear of the marked edge both ways).
pub const CORNER_M: f64 = 2.0;

/// The way from `from` to `to` given his believed mines and lanes: through a lane that crosses
/// the believed mined ground (the near end, then the far end), round its end if that is short,
/// else halt short of it.
pub fn mine_route(mines: &[MineMark], lanes: &[LaneMark], from: V2, to: V2) -> MineRoute { mine_route_by(mines, lanes, from, to, false) }

/// `mine_route` for a man on foot (`vehicle` false) or a vehicle's driver (every mark counts).
pub fn mine_route_by(mines: &[MineMark], lanes: &[LaneMark], from: V2, to: V2, vehicle: bool) -> MineRoute {
    let first_mined = |m: &[MineMark], l: &[LaneMark], a: V2, b: V2| first_mined_by(m, l, a, b, vehicle);
    let Some((hit, d)) = first_mined(mines, lanes, from, to) else { return MineRoute::Through(to) };
    // already in it: no route (the caller probes or freezes); but in a lane he goes on by it
    if d < 0.5 && !lanes.iter().any(|l| l.covers(from)) { return MineRoute::Halt(from) }
    let direct = from.dist(to);
    // a lane: the one whose near end is nearest, if going through it is not much longer
    let mut best: Option<(f64, V2)> = None;
    for l in lanes {
        // in the lane: its way out is the end nearer the goal; outside it: its mouth is the end
        // nearer him (a man past the middle of a lane chose the end behind him before, and walked
        // off the lane's side toward his goal)
        let inside = l.covers(from);
        let (near, far) = if inside { if l.a.dist(to) >= l.b.dist(to) { (l.a, l.b) } else { (l.b, l.a) } }
            else if from.dist(l.a) <= from.dist(l.b) { (l.a, l.b) } else { (l.b, l.a) };
        let len = if inside { from.dist(far) + far.dist(to) } else { from.dist(near) + near.dist(far) + far.dist(to) };
        if len > 2.5 * direct + 50.0 { continue }
        // the lane must lead toward the goal, and nothing believed mined on the way to its mouth
        if far.dist(to) >= near.dist(to) { continue }
        // a lane that ends in ground he believes mined (a lane left unfinished, docs/20 §15) is a
        // way only to a place in it, not through
        let ax = (far - near).norm();
        let ends_in_mines = mines.iter().any(|m| (vehicle || !m.at_only) && m.covers(far + ax * 1.0));
        if ends_in_mines && !l.covers(to) { continue }
        if !inside && first_mined(mines, lanes, from, near).is_some_and(|(_, dd)| dd > 0.5) { continue }
        if best.is_none_or(|b| len < b.0) {
            // into its mouth first, close; in it, along its axis: a lane is a metre or two wide,
            // and a man a metre off its axis walks beside it, on ground nobody swept. Off the
            // axis he steers back onto it a couple of metres on (grade D).
            let at = if inside || from.dist(near) <= 0.6 {
                let ax = (far - near).norm();
                let s = (from - near).dot(ax);
                let off = (from - (near + ax * s)).len();
                if off > LANE_AXIS_M && s + 2.0 < near.dist(far) { near + ax * (s.max(0.0) + 2.0) } else if ends_in_mines { to } else { far + ax * 1.0 }
            } else { near };
            best = Some((len, at));
        }
    }
    if let Some((_, at)) = best { return MineRoute::Through(at) }
    // round the end of the mark that blocks the way
    if let Some(m) = mines.iter().find(|m| (vehicle || !m.at_only) && m.covers(hit)) {
        let dir = (m.b - m.a).norm();
        let ends = if dir.len2() > 0.0 { [m.a - dir * ROUND_END_M, m.b + dir * ROUND_END_M] } else {
            let side = (to - from).norm().perp();
            [m.a + side * (m.half_w + ROUND_END_M), m.a - side * (m.half_w + ROUND_END_M)]
        };
        // each end: straight to it, or (a strip whose near corner the straight leg would clip)
        // by the corner on his side, then the far corner (Omaha: men beside the 44 m fold between
        // two signed fields halted short of them for good, every way to an end clipping a corner)
        let n = { let n = dir.perp(); if (from - m.a).dot(n) < 0.0 { n * -1.0 } else { n } };
        // ... or by the near corner alone: just past the strip's end on his side, then straight
        // on (a man beside the end of a field whose goal lies just past its far side goes up
        // beside it and round its corner, not out to the end and back; Omaha seed 1, docs/31
        // §6.1: a bound's end 0.7 m past the field's corner, every other way too long)
        let mut way: Option<(f64, V2)> = None;
        for (i, e) in ends.into_iter().enumerate() {
            let mut cands: Vec<Vec<V2>> = vec![vec![e]];
            if dir.len2() > 0.0 {
                let (nc, fc) = (e + n * (m.half_w + 2.0), e - n * (m.half_w + 2.0));
                let out = if i == 0 { dir * -1.0 } else { dir };
                let corner = if i == 0 { m.a } else { m.b } + out * CORNER_M + n * (m.half_w + CORNER_M);
                cands.push(vec![corner]);
                cands.push(vec![nc, e]);
                cands.push(vec![nc, fc]);
            }
            for c in cands {
                let mut pts = vec![from];
                pts.extend(c.iter().copied());
                pts.push(to);
                let len: f64 = pts.windows(2).map(|w| w[0].dist(w[1])).sum();
                if len > ROUND_MAX_F * direct { continue }
                if pts.windows(2).any(|w| first_mined(mines, lanes, w[0], w[1]).is_some()) { continue }
                // the first waypoint not under his feet (he does not re-pick a corner he is at)
                let next = c.iter().copied().find(|p| p.dist(from) > 2.0).unwrap_or(to);
                if way.is_none_or(|w| len < w.0) { way = Some((len, next)); }
            }
        }
        if let Some((_, e)) = way { return MineRoute::Around(e) }
    }
    let back = (from - hit).norm();
    MineRoute::Halt(hit + back * HALT_SHORT_M)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_halts_short_goes_round_or_through_a_lane() {
        let m = MineMark { a: V2::new(0.0, 50.0), b: V2::new(200.0, 50.0), half_w: 10.0, at: 0.0, cue: MineCue::Sign, at_only: false };
        // halt short: the strip is too long to go round
        match mine_route(&[m], &[], V2::new(100.0, 0.0), V2::new(100.0, 100.0)) {
            MineRoute::Halt(p) => assert!((p.y - 37.0).abs() < 1.1, "{p:?}"),
            r => panic!("{r:?}"),
        }
        // round the end: near the end of a short strip
        let short = MineMark { a: V2::new(90.0, 50.0), b: V2::new(110.0, 50.0), ..m };
        assert!(matches!(mine_route(&[short], &[], V2::new(100.0, 0.0), V2::new(100.0, 100.0)), MineRoute::Around(_)));
        // through a lane
        let lane = LaneMark { a: V2::new(110.0, 38.0), b: V2::new(110.0, 62.0), half_w: 0.5, at: 0.0 };
        match mine_route(&[m], &[lane], V2::new(100.0, 0.0), V2::new(100.0, 100.0)) {
            MineRoute::Through(p) => assert!(p.dist(V2::new(110.0, 38.0)) < 0.01, "{p:?}"),
            r => panic!("{r:?}"),
        }
        match mine_route(&[m], &[lane], V2::new(110.0, 39.0), V2::new(100.0, 100.0)) {
            MineRoute::Through(p) => assert!(p.y > 62.0, "{p:?}"),
            r => panic!("{r:?}"),
        }
        // in the lane past its middle: still out by the end toward the goal, on its axis
        match mine_route(&[m], &[lane], V2::new(110.0, 55.0), V2::new(100.0, 100.0)) {
            MineRoute::Through(p) => assert!(p.y > 62.0 && (p.x - 110.0).abs() < 0.01, "{p:?}"),
            r => panic!("{r:?}"),
        }
        // off its axis: back onto it a little further on
        match mine_route(&[m], &[lane], V2::new(110.6, 45.0), V2::new(100.0, 100.0)) {
            MineRoute::Through(p) => assert!((p.x - 110.0).abs() < 0.01 && (p.y - 47.0).abs() < 0.01, "{p:?}"),
            r => panic!("{r:?}"),
        }
        // beside a gap between two fields (Omaha's fold): round the near field's end by its corners
        let west = MineMark { a: V2::new(40.0, 280.0), b: V2::new(178.0, 280.0), half_w: 30.0, ..m };
        let east = MineMark { a: V2::new(222.0, 280.0), b: V2::new(380.0, 280.0), half_w: 30.0, ..m };
        match mine_route(&[west, east], &[], V2::new(226.0, 247.0), V2::new(235.0, 350.0)) {
            MineRoute::Around(p) => assert!(p.x < 222.0, "{p:?}"),
            r => panic!("{r:?}"),
        }
        // beside a field's end, the goal just past its corner: round the near corner alone
        // (Omaha seed 1, docs/31 §6.1: (179, 291) by the west field's NE corner to (176.5, 310.6))
        match mine_route(&[west], &[], V2::new(179.0, 291.0), V2::new(176.5, 310.6)) {
            MineRoute::Around(p) => assert!(p.x > 178.0 && p.y > 310.0 && p.dist(V2::new(180.0, 312.0)) < 0.01, "{p:?}"),
            r => panic!("{r:?}"),
        }
        // anti-tank mines: a man walks on, a vehicle halts
        let at = MineMark { at_only: true, ..m };
        assert_eq!(mine_route(&[at], &[], V2::new(100.0, 0.0), V2::new(100.0, 100.0)), MineRoute::Through(V2::new(100.0, 100.0)));
        assert!(matches!(mine_route_by(&[at], &[], V2::new(100.0, 0.0), V2::new(100.0, 100.0), true), MineRoute::Halt(_)));
    }
}
