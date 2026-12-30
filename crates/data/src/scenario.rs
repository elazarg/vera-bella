//! Scenario files of a pack (`scenarios/<name>.toml`, docs/09 D5 and WP 2.7; how to write one:
//! docs/11-scenario-authoring.md): presentation, map, forces, orders, world settings and named
//! end conditions, parsed and checked here into a [`ScenarioDef`] that rb-sim (`scenario_data`)
//! builds.
//!
//! A scenario file is not merged into the pack's root table (each file is one scenario, its
//! keys at top level); it is part of the pack's hash. Every table is checked for unknown keys,
//! every organisation table or formed body against the pack, every point against the map. A
//! file with several problems reports every one of them (one line each), not only the first.
use crate::expr::Expr;
use crate::read;
use crate::{err, Error, Pack, Result, Table, Value};
use rb_core::belief::{EnemyExpectation, ExpectedEnemy};
use rb_core::c2::{Command, Task};
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::person::{Pace, Posture, Readiness};
use rb_core::terrain::{Excavation, Going, HedgeWood, Loophole, Material, Obstacle, Openings, Roof, RoofKind, Wall, Way};
use rb_core::world::{InitialPositions, SmokeKind};
use rb_core::V2;
use std::cell::RefCell;
use std::f64::consts::{FRAC_PI_2, PI};

#[path = "scenario_eng.rs"]
mod eng;
#[path = "scenario_site.rs"]
mod site;
pub use eng::{EngDef, MinefieldDef};
#[path = "scenario_relief.rs"]
mod relief;
pub use relief::ReliefDef;

/// A scenario as written in its file, checked.
#[derive(Clone, Debug)]
pub struct ScenarioDef {
    /// Path in the pack (`scenarios/hedgerow.toml`).
    pub path: &'static str,
    pub name: &'static str,
    pub order: u32,
    /// `status = "ready"` (default) or `"wip"`.
    pub ready: bool,
    pub initial_positions: InitialPositions,
    /// Pre-battle estimates, at most one per receiving side.
    pub enemy_estimates: Vec<EnemyEstimateDef>,
    /// Display names in the pack's side order. Army ids and equipment stay the same.
    pub side_names: Option<Vec<&'static str>>,
    pub title: &'static str,
    pub subtitle: &'static str,
    /// One of `SECTIONS`.
    pub section: &'static str,
    pub group: &'static str,
    pub biome: Option<&'static str>,
    pub summary: &'static str,
    pub gallery_limit_s: Option<f64>,
    pub gallery_hz: Option<u32>,
    pub gallery_seeds: Option<u32>,
    pub map: MapDef,
    /// Wind, m/s (`None`: the world's default).
    pub wind: Option<V2>,
    /// Blank fire (training-field drills: weapons fire, no round is resolved).
    pub blank_fire: bool,
    /// Ambient light at the start (`None`: daylight).
    pub light: Option<LightDef>,
    /// Ambient noise, dB (`None`: the world's default).
    pub ambient_db: Option<f64>,
    /// Dawn or dusk: the ambient light changes to `to` between `from_s` and `to_s`
    /// (`[light_change]`, docs/23). `None`: it stays.
    pub light_change: Option<LightChangeDef>,
    /// Rain and ground (`[weather]`, docs/23). `None`: dry, normal ground.
    pub weather: Option<WeatherDef>,
    /// The sun: place, date and local time at t = 0, map bearing of north (`sun`, docs/11).
    /// `None`: no sun is modelled.
    pub sun: Option<SunDef>,
    pub forces: Vec<ForceDef>,
    /// Named cues (`[[cue]]`, docs/11 §2.7): conditions on the field that bring units on
    /// (`arrive_on`) and give orders (`on_cue`). Empty in most files.
    pub cues: Vec<CueDef>,
    /// Area fire to a timetable (barrages, box barrages and their lifts).
    pub fires: Vec<FireDef>,
    /// Smoke clouds on the field from the start (or from their time).
    pub smoke: Vec<SmokeDef>,
    /// Illuminating flares to a timetable.
    pub flares: Vec<FlareDef>,
    /// Vehicles with their crews (`[[platform]]`, docs/14), built after the forces.
    pub platforms: Vec<PlatformDef>,
    /// Explicit participant assignments for a casualty-transfer drill.
    pub casualty_transfer: Option<CasualtyTransfer>,
    pub course: Option<Course>,
    pub battalion_relief: Option<ReliefDef>,
    pub outcome: OutcomeDef,
    /// Minefields and the measured crossing (docs/20 §6).
    pub eng: EngDef,
}

/// A `[[enemy_estimate]]` is a guess given once to a side's people or their leaders.
/// The bearing is already rounded to a broad sector. No contact is implied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnemyEstimateDef {
    pub side: u8,
    pub leaders_only: bool,
    pub expectation: EnemyExpectation,
}

/// Timed unarmed courses. Each lane is one written-out unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Course { Shuttle, Pack, Relay, Dispatch }
impl Course {
    pub fn runners(self) -> usize {
        match self { Self::Shuttle | Self::Pack => 1, Self::Relay => 3, Self::Dispatch => 2 }
    }
    pub fn length_m(self) -> f64 { if self.runners() == 1 { 20.0 } else { 16.0 } }
}

#[derive(Clone, Copy, Debug)]
pub struct CasualtyTransfer {
    pub bearer: Billet,
    pub assistant: Option<Billet>,
    pub litter_kg: f64,
    pub patient: Billet,
    pub pickup_at_s: f64,
    pub airlift: Option<AirliftDef>,
}

/// One fictional transport flight in a practice litter transfer. Times in seconds.
#[derive(Clone, Copy, Debug)]
pub struct AirliftDef {
    pub request_s: f64,
    pub travel_s: f64,
    pub load_s: f64,
    pub delay_s: f64,
    pub delay_probability: f64,
    pub cancel_probability: f64,
    pub turnaround_s: f64,
}

/// A vehicle of a scenario (`[[platform]]`, docs/14-platforms.md): its type (a `[[platform]]`
/// of the pack's platforms.toml), side, place and facing, its crew (a unit of its own, one man
/// per seat unless `crew` gives fewer) with their quality, the hatches open, and the crew's
/// orders or timetable (as a force's: `move` orders make its route).
#[derive(Clone, Debug)]
pub struct PlatformDef {
    pub label: &'static str,
    pub ty: &'static str,
    pub side: u8,
    pub at: V2,
    pub facing: f64,
    pub name: Option<&'static str>,
    pub quality: Option<QualityDef>,
    pub crew: Option<u32>,
    /// Hatches open from the start (commander's head out).
    pub hatch_open: bool,
    /// Personal weapon of the crew (default: the side's first submachine gun or carbine).
    pub crew_weapon: Option<&'static str>,
    /// A range target (training field): no crew.
    pub target: bool,
    /// Fitted with an infantry telephone on the hull (docs/15).
    pub phone: bool,
    /// A towed gun (docs/21): limbered (on the move) rather than in action; dug into a gun pit
    /// (a pit is dug at its place); camouflaged.
    pub limbered: bool,
    pub dug_in: bool,
    pub camouflaged: bool,
    pub orders: Vec<OrderDef>,
    pub timetable: Vec<(f64, OrderDef)>,
    /// Not on the field until then (`arrive_s`, `arrive_on`; docs/11 §2.7). None: from the start.
    pub arrive: Option<ArriveDef>,
}

/// A cue (`[[cue]]`, docs/11 §2.7): its name and its conditions, all of which must hold (the
/// end rules' `after_s`, `near`, `clear`, `able_below`, `knocked_out`; `near` and `clear` with
/// their `at`).
#[derive(Clone, Debug, PartialEq)]
pub struct CueDef { pub name: &'static str, pub when: Vec<Cond> }

/// When a force or a vehicle comes onto the field: at a time (`arrive_s`) or when a cue is met
/// (`arrive_on`, the cue's index in `ScenarioDef::cues`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArriveDef { At(f64), Cue(usize) }

pub const SECTIONS: &[&str] = &["history", "battle", "drill", "cqb", "other"];
pub const KINDS: &[&str] = &["attack", "meeting", "exercise", "raid"];
/// Results an end condition may give (rb-sim `stats::Outcome`).
pub const RESULTS: &[&str] = &["attacker_took_objective", "defender_held", "attacker_broken", "defender_broken", "time_limit", "withdrew"];
/// Named light levels (rb-senses `LIGHT_*`).
pub const LIGHTS: &[&str] = &["day", "moon", "dark_night"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LightDef { Named(&'static str), Level(f64) }

/// `[light_change]`: from the starting light (`light`) to `to` between `from_s` and `to_s`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightChangeDef { pub to: LightDef, pub from_s: f64, pub to_s: f64 }

/// Named states of the ground (`[weather] ground`; rb-core `Ground`).
pub const GROUNDS: &[&str] = &["normal", "dusty", "wet", "mud"];

/// What makes a reduced visibility (`[weather] obscurant`), in the order of rb-senses
/// `optics::Obscurant` codes.
pub const OBSCURANTS: &[&str] = &["haze", "fog", "dense_fog", "rain", "snow", "dust", "smoke"];
/// A visibility under this is fog, over it mist or haze (WMO, International Meteorological
/// Vocabulary; grade B): the default obscurant of a `visibility_m` given without one.
pub const FOG_BELOW_M: f64 = 1000.0;

/// `[weather]`: rain rate, mm/h, the ground (one of `GROUNDS`), and the visibility (Koschmieder,
/// m; 0: clear air), what makes it (an index of `OBSCURANTS`) and the sky-to-ground ratio (0:
/// the senses' default).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeatherDef { pub rain_mm_h: f64, pub ground: &'static str, pub visibility_m: f64, pub obscurant: u8, pub sgr: f64 }

/// `sun = { lat, lon, date = "YYYY-MM-DD", time = "HH:MM", utc_offset_h, north_deg }`: the
/// place (degrees, north and east positive), the date and the local clock time at t = 0, the
/// clock's offset from UT (hours), and the map bearing of true north (degrees clockwise from
/// map +y; default 0: +y north, +x east). rb-core `sun::Sun`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SunDef { pub lat_deg: f64, pub lon_deg: f64, pub year: i32, pub month: u32, pub day: u32, pub local_h: f64, pub utc_offset_h: f64, pub north_deg: f64 }

/// Parse the `sun` table (see `SunDef`).
fn sun_def(t: &Table) -> Result<SunDef> {
    let ctx = "sun";
    for k in t.entries.iter().map(|e| e.0.as_str()) {
        if !["lat", "lon", "date", "time", "utc_offset_h", "north_deg"].contains(&k) { return err(format!("sun.{k}: unknown key (lat, lon, date, time, utc_offset_h, north_deg)")) }
    }
    let lat_deg = read::num(t, "lat", ctx)?;
    let lon_deg = read::num(t, "lon", ctx)?;
    if !(-90.0..=90.0).contains(&lat_deg) { return err("sun.lat: degrees in [-90, 90] (north positive)") }
    if !(-180.0..=180.0).contains(&lon_deg) { return err("sun.lon: degrees in [-180, 180] (east positive)") }
    let date = read::string(t, "date", ctx)?;
    let dp: Vec<&str> = date.split('-').collect();
    let (year, month, day) = match dp.as_slice() {
        [y, m, d] if y.len() == 4 && m.len() == 2 && d.len() == 2 => match (y.parse::<i32>(), m.parse::<u32>(), d.parse::<u32>()) {
            (Ok(y), Ok(m), Ok(d)) if (1..=12).contains(&m) && (1..=31).contains(&d) => (y, m, d),
            _ => return err(format!("sun.date {date:?}: \"YYYY-MM-DD\"")),
        },
        _ => return err(format!("sun.date {date:?}: \"YYYY-MM-DD\"")),
    };
    let time = read::string(t, "time", ctx)?;
    let tp: Vec<Option<u32>> = time.split(':').map(|x| if x.len() == 2 { x.parse().ok() } else { None }).collect();
    let local_h = match tp.as_slice() {
        [Some(h), Some(m)] if *h < 24 && *m < 60 => *h as f64 + *m as f64 / 60.0,
        [Some(h), Some(m), Some(s)] if *h < 24 && *m < 60 && *s < 60 => *h as f64 + *m as f64 / 60.0 + *s as f64 / 3600.0,
        _ => return err(format!("sun.time {time:?}: local clock time \"HH:MM\" or \"HH:MM:SS\"")),
    };
    let utc_offset_h = opt_num(t, "utc_offset_h", ctx)?.unwrap_or(0.0);
    if !(-14.0..=14.0).contains(&utc_offset_h) { return err("sun.utc_offset_h: hours in [-14, 14]") }
    let north_deg = opt_num(t, "north_deg", ctx)?.unwrap_or(0.0);
    if !north_deg.is_finite() { return err("sun.north_deg: a number of degrees") }
    Ok(SunDef { lat_deg, lon_deg, year, month, day, local_h, utc_offset_h, north_deg })
}

#[derive(Clone, Debug)]
pub struct MapDef {
    pub width_m: f64,
    pub depth_m: f64,
    pub cell_m: f64,
    pub relief: Relief,
    /// Ground height, m, at each grid node (`None`: level at 0); with `height_file`, added to it.
    pub height: Option<Expr>,
    /// `height_file = "terrain/<name>.toml"`: real elevation, sampled bilinearly at each grid
    /// node (rb-data `heightmap`), checked to cover the map.
    pub height_file: Option<crate::heightmap::HeightGrid>,
    /// In file order: where several cover a cell, the last wins.
    pub vegetation: Vec<Vegetation>,
    pub walls: Vec<Wall>,
    /// Dug positions in file order (trenches, foxholes, MG and gun pits as they come).
    pub excavations: Vec<Excavation>,
    pub obstacles: Vec<Obstacle>,
    /// The `kind` of each wire belt (`[wire.<kind>]` of the pack; docs/20 §2), by belt.
    pub wire_kinds: Vec<Option<String>>,
    /// Controllers share the starting map and learn subsequent edits independently.
    pub believed_maps: bool,
    /// Gaps cut through walls of a material after every wall is placed.
    pub gaps: Vec<Gap>,
    /// Gaps cut after the forces' firing ports (`after_ports = true`).
    pub late_gaps: Vec<Gap>,
    /// Walls block movement (rb-core `TerrainRules::walls_block`, docs/09 WP 3.2, docs/36 §10);
    /// default on: `walls_block = false` needs `walls_block_reason`.
    pub walls_block: bool,
    /// Walls take damage (rb-core `TerrainRules::walls_damage`, docs/14 §12); default off.
    pub walls_damage: bool,
    /// The wood in the map's hedges (rb-core `HedgeWood`): `hedge = "kind"` or a table with a
    /// `kind` and any field overridden; default the `field` kind.
    pub hedge: HedgeWood,
    /// Fire ports through walls (`[[map.loophole]]`, a building's `loopholes`).
    pub loopholes: Vec<Loophole>,
    /// Roofs of the buildings (`[[map.building]] roof`).
    pub roofs: Vec<Roof>,
    /// Water (`[[map.water]]`), after the vegetation: its area and depth, m.
    pub water: Vec<(Area, f64)>,
    /// Bridges (`[[map.bridge]]`): the deck's centre line and its width, m; its cells are a road.
    pub bridges: Vec<(V2, V2, f64)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Relief { None, OpenField, M(f64) }

/// Where an area entry holds: a formula in x and y (`where`) or a polygon (`polygon = [[x, y],
/// ...]`, with `holes = [[[x, y], ...], ...]`; the even-odd rule, edges joined last to first).
#[derive(Clone, Debug)]
pub enum Area {
    Formula(Expr),
    Polygon { ring: Vec<V2>, holes: Vec<Vec<V2>>, lo: V2, hi: V2 },
}

impl Area {
    /// A box outside which the area cannot hold. The actual point test is
    /// still needed inside it, including on its boundary.
    pub fn bounds(&self) -> (V2, V2) {
        match self {
            Area::Formula(e) => e.bounds(),
            Area::Polygon { lo, hi, .. } => (*lo, *hi),
        }
    }

    pub fn polygon(ring: Vec<V2>, holes: Vec<Vec<V2>>) -> Area {
        let mut lo = V2::new(f64::INFINITY, f64::INFINITY);
        let mut hi = V2::new(f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &ring { lo = V2::new(lo.x.min(p.x), lo.y.min(p.y)); hi = V2::new(hi.x.max(p.x), hi.y.max(p.y)); }
        Area::Polygon { ring, holes, lo, hi }
    }
    pub fn holds(&self, x: f64, y: f64) -> bool {
        match self {
            Area::Formula(e) => e.holds(x, y),
            Area::Polygon { ring, holes, lo, hi } => {
                if x < lo.x || x > hi.x || y < lo.y || y > hi.y { return false }
                let inside = |r: &[V2]| {
                    let mut c = false;
                    for k in 0..r.len() {
                        let (a, b) = (r[k], r[(k + 1) % r.len()]);
                        if (a.y > y) != (b.y > y) && x < a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y) { c = !c }
                    }
                    c
                };
                inside(ring) && !holes.iter().any(|h| inside(h))
            }
        }
    }
}

/// An area entry's `where` formula or `polygon` (and `holes`): exactly one of the two.
fn area(c: &Ctx, v: &Table, vc: &str) -> Result<Area> {
    match (v.get("where").is_some(), v.get("polygon").is_some()) {
        (true, false) => { if v.get("holes").is_some() { return err(format!("{vc}.holes: only with polygon")) } Ok(Area::Formula(expr(v, "where", vc)?)) }
        (false, true) => {
            let ring = c.points(v, "polygon", vc)?;
            if ring.len() < 3 { return err(format!("{vc}.polygon: 3 or more points (the last joins the first)")) }
            let holes = match v.get("holes") {
                None => vec![],
                Some(h) => h.as_array().ok_or_else(|| Error(format!("{vc}.holes: a list of rings")))?.iter().enumerate().map(|(i, r)| {
                    let ctx = format!("{vc}.holes[{i}]");
                    let pts = r.as_array().ok_or_else(|| Error(format!("{ctx}: a ring of points")))?.iter().enumerate().map(|(j, p)| c.point(p, &format!("{ctx}[{j}]"))).collect::<Result<Vec<_>>>()?;
                    if pts.len() < 3 { return err(format!("{ctx}: 3 or more points")) }
                    Ok(pts)
                }).collect::<Result<Vec<_>>>()?,
            };
            Ok(Area::polygon(ring, holes))
        }
        (true, true) => err(format!("{vc}: where or polygon, not both")),
        (false, false) => err(format!("{vc}: where = \"formula in x, y\" or polygon = [[x, y], ...]")),
    }
}

#[derive(Clone, Debug)]
pub struct Vegetation {
    pub area: Area,
    /// Optics (None: the entry leaves what is there, e.g. a track through a wood).
    pub optics: Option<(f32, f32)>,
    /// Going (trafficability, rb-core terrain `Going`): None keeps the law read from the optics.
    pub going: Option<Going>,
}

#[derive(Clone, Debug)]
pub struct Gap { pub material: Material, pub at: Vec<V2>, pub width_m: f64 }

/// A labelled trench line men or pits can be put on (`on_trench`): its centre line, and the y
/// given past its ends (a zig-zag's nominal line, or the trace's last point).
#[derive(Clone, Debug)]
struct TrenchLine { label: String, trace: Vec<V2>, past_end_y: f64 }

impl TrenchLine {
    /// y of the centre line at x (the first leg reaching x; clamped within it).
    fn y_at(&self, x: f64) -> f64 {
        self.trace.windows(2).find(|s| x <= s[1].x).map_or(self.past_end_y, |s| s[0].y + (s[1].y - s[0].y) * ((x - s[0].x) / (s[1].x - s[0].x)).clamp(0.0, 1.0))
    }
}

/// How a force's men are put on the ground.
#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// An organisation table's platoon: headquarters behind `at`, squads abreast (rb-sim
    /// `build_unit`); `frontage_m` for tables whose squads share one.
    /// With the frontage layout each line squad also fits its own share.
    Platoon { org: &'static str, frontage_m: Option<f64>, fit: bool },
    /// The table's first squad alone, in file at 10 m behind `at` (the training-field drills).
    SquadFile { org: &'static str },
    /// A formed body (`[formed.<id>]`) in close order: `companies` of them (default all),
    /// `per_row` abreast (default all: in line), front centre at `at`.
    Formed { id: &'static str, companies: Option<usize>, per_row: Option<usize> },
    /// A unit written out man by man (`name`, `echelon`, `[[force.man]]`): a team, a squad,
    /// a headquarters without men of its own over `[[force.subunit]]`s.
    Custom { name: &'static str, echelon: Echelon, formation: Formation, interval_m: f64 },
}

/// Troop quality: a preset name (rb-sim `Quality::PRESETS`) or the four values.
#[derive(Clone, Debug, PartialEq)]
pub enum QualityDef {
    Named(&'static str),
    Custom { hold_mrad: f64, training_months: f64, proficiency: f64, cohesion: f64 },
}

/// One man, written out.
#[derive(Clone, Debug, PartialEq)]
pub struct ManDef {
    pub role: Billet,
    pub weapon: &'static str,
    pub spare: u32,
    pub grenades: u32,
    /// Where he stands (y already put on the trench for `on_trench`), and his facing.
    pub at: V2,
    pub facing: Option<f64>,
    pub posture: Option<Posture>,
    /// Variant flags: left out when `unless` is set, present only when `only` is set.
    pub unless: Option<&'static str>,
    pub only: Option<&'static str>,
    /// Placement jitter: sd per axis, m, and a factor applied to the drawn offset.
    pub jitter: Option<(f64, f64)>,
    /// His own foxhole at his place, with this overhead cover, m.
    pub foxhole: Option<f64>,
    /// Alert from the start (fire heard a few seconds ago from this point).
    pub alert_toward: Option<V2>,
    /// For a table force: into this squad of the table (1-based); default its headquarters.
    pub squad: Option<usize>,
    /// A second weapon slung (an anti-tank weapon besides his own; docs/15) with its spare
    /// rounds, and the radio net of a set he carries ("tank", "infantry").
    pub second: Option<(&'static str, u32)>,
    pub radio: Option<&'static str>,
    /// Engineer tools (pack `[[tool]]` names) and counts (docs/20).
    pub tools: Vec<(&'static str, u32)>,
    /// `readiness = "posts" | "rest" | "asleep"` (docs/37 §10): his own, over his unit's.
    pub readiness: Option<Readiness>,
}

/// A sub-unit of a force, built after the force's own men: written out man by man, or an
/// organisation table's platoon (a company of platoons).
#[derive(Clone, Debug, PartialEq)]
pub struct SubunitDef {
    pub body: Body,
    pub at: V2,
    pub facing: f64,
    /// Name, and a prefix for its squads' names (table platoons).
    pub name: Option<&'static str>,
    pub squad_prefix: Option<&'static str>,
    pub quality: Option<QualityDef>,
    pub men: Vec<ManDef>,
    pub subunits: Vec<SubunitDef>,
    pub orders: Vec<OrderDef>,
    pub briefed: bool,
    /// `readiness` (docs/37 §10): its men's, over the force's.
    pub readiness: Option<Readiness>,
}

/// Orders for one squad of a table force (`[[force.squad]]`).
#[derive(Clone, Debug, PartialEq)]
pub struct SquadOrders { pub squad: usize, pub orders: Vec<OrderDef>, pub briefed: bool }

/// Firing ports cut through walls of `material` at each man's place, on the line `x = ` or
/// `y = ` (a hedge bank the men lie behind).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ports { pub material: Material, pub x: Option<f64>, pub y: Option<f64>, pub width_m: f64 }

#[derive(Clone, Debug)]
pub struct ForceDef {
    pub label: &'static str,
    pub body: Body,
    /// Side index (the army of its table, pack.toml `sides`; `side` for a written-out unit).
    pub side: u8,
    pub at: V2,
    /// Facing, rad.
    pub facing: f64,
    /// Troop quality that replaces the run's for this force.
    pub quality: Option<QualityDef>,
    /// Renames: the force's unit, and a prefix for its squads' names.
    pub name: Option<&'static str>,
    pub squad_prefix: Option<&'static str>,
    /// After building: every man's posture, his squads' formation, and limits on where he
    /// stands (`[x_min, x_max, y_min, y_max]`: keep men on their side of a wall).
    pub posture: Option<Posture>,
    pub squad_formation: Option<Formation>,
    pub limits: [Option<f64>; 4],
    /// Men written out: a written-out unit's own, or men added to a table's units.
    pub men: Vec<ManDef>,
    pub subunits: Vec<SubunitDef>,
    /// Places (and postures) given to the force's men in build order, after building.
    pub place: Vec<V2>,
    pub place_postures: Vec<Posture>,
    /// The orders it holds from the start (`order`, `[[force.orders]]`), each with its trigger.
    pub orders: Vec<OrderDef>,
    /// Every man of the unit holds its orders from the start (briefed), not only its leader.
    pub briefed: bool,
    /// Orders of the table's squads.
    pub squad_orders: Vec<SquadOrders>,
    /// The timetable (`[[force.timetable]]`, each order in force from its time; drills).
    pub timetable: Vec<(f64, OrderDef)>,
    /// `commands = false`: the leader makes no plan for its sub-units (they keep it as their
    /// parent for its signals but take their orders from the file).
    pub commands: bool,
    pub ports: Option<Ports>,
    /// A commander's plan for the force's sub-units (`[force.plan]`, docs/16): replaces their
    /// own orders; None for every force without one.
    pub plan: Option<PlanDef>,
    /// A formed body under the leader of another force (`under = "<its label>"`): the staff of
    /// the battalion becomes a sub-unit of that force's unit, whose leader is then its
    /// commanding officer's superior (his words are relayed; docs/22 §6, the Prince of Orange).
    pub under: Option<&'static str>,
    /// `load = "approach"`: every man of the force carries the approach-march load (the pack's
    /// `load.approach_kg` on top of the fighting load's equipment; docs/19), a unit on the march
    /// rather than one stripped for the assault. Default `"fighting"`.
    pub approach_load: bool,
    /// `readiness = "posts" | "rest" | "asleep"` (docs/37 §10): every man's before the alarm;
    /// absent = "posts" (alert at his post from the start, as every file before it).
    pub readiness: Option<Readiness>,
    /// Not on the field until then (`arrive_s`, `arrive_on`; docs/11 §2.7): its men wait off
    /// the field and enter where the file builds them, holding their orders. None: from the start.
    pub arrive: Option<ArriveDef>,
}

/// A commander's plan for his sub-units (`[force.plan]`, docs/16-command.md): each sub-unit's
/// part (an assault, the base of fire, the reserve), the rally point, and whether the orders
/// were given before the start (at the orders group) or are still to go out by voice or runner.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanDef {
    pub tasks: Vec<PlanTaskDef>,
    /// Where the men of a failed attack are collected (default: the force's place).
    pub rally: Option<V2>,
    /// The sub-units' leaders hold their first tasks from the start.
    pub briefed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanRole { Assault, BaseOfFire, Reserve }

/// One sub-unit's part in a plan.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanTaskDef {
    /// The sub-unit: index among the force's `[[force.subunit]]` (0-based).
    pub sub: usize,
    pub role: PlanRole,
    /// The point of main effort (Schwerpunkt): one assault (default the first).
    pub main_effort: bool,
    /// Assault: its objective; reserve: the objective it is held for (default the main effort's).
    pub obj: Option<V2>,
    /// Base of fire, or a reserve's covering fire while held back: from `pos` on `target`.
    pub fire: Option<(V2, V2)>,
    /// Reserve: a covered approach it takes when committed (a flank), waypoints.
    pub via: Vec<V2>,
    /// Assault: a phase line on reaching which its leader signals the base of fire to lift
    /// (a flare for "shift fire", docs/16 §2.3).
    pub phase_line: Option<(V2, V2)>,
    /// Base of fire or reserve: where its fire goes when lifted (default: 100 m beyond its
    /// target, in depth), and a time at which it lifts in any case (a prearranged time), s.
    pub shift: Option<V2>,
    pub lift_s: Option<f64>,
}

/// When an order takes effect: at once, at a time, on a signal of the signal plan, or when
/// the unit reaches a phase line (`on_line = [[x, y], [x, y]]`; the line's far side is the one
/// away from the unit's start, docs/16 §2.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TriggerDef { Now, At(f64), Code(Command), Line(V2, V2),
    /// Given when the named cue is met (`on_cue`, docs/11 §2.7; the cue's index).
    Cue(usize) }

#[derive(Clone, Debug, PartialEq)]
pub struct OrderDef {
    pub task: TaskDef,
    pub fire_at_will: bool,
    pub trigger: TriggerDef,
    /// Order id and time of issue (default: 1000 × (k + 1) + the unit's index, and k, for the
    /// unit's k-th order).
    pub id: Option<u64>,
    pub issued_s: Option<f64>,
    /// `via = [[x, y], "name", ...]` on a move, an assault or a withdrawal (docs/11 §2.2, K6): the
    /// points passed in order before the order's own place. Empty for every order without it.
    pub via: Vec<V2>,
}

/// A task, with what it may leave to the force: a defence's place and facing (default: the
/// force's, or each company's own for a formed body), an assault straight on to a line.
#[derive(Clone, Debug, PartialEq)]
pub enum TaskDef {
    Fixed(Task),
    Defend { pos: Option<V2>, facing: Option<f64> },
    /// Assault onto `[to_x or own x, to_y or own y]` from the place of the body given it.
    AssaultTo { x: Option<f64>, y: Option<f64> },
}

impl TaskDef {
    /// The task for a body standing at `anchor`, facing `facing`.
    pub fn resolve(&self, anchor: V2, facing: f64) -> Task {
        match self {
            TaskDef::Fixed(t) => t.clone(),
            TaskDef::Defend { pos, facing: f } => Task::Defend { pos: pos.unwrap_or(anchor), facing: f.unwrap_or(facing) },
            TaskDef::AssaultTo { x, y } => Task::Assault { obj: V2::new(x.unwrap_or(anchor.x), y.unwrap_or(anchor.y)) },
        }
    }
}

/// Area fire (rb-core `AreaFire`), fired by the leader of force `by` (index).
#[derive(Clone, Debug, PartialEq)]
pub struct FireDef {
    pub by: usize,
    pub munition: &'static str,
    pub a: V2,
    pub b: V2,
    pub start_s: f64,
    pub end_s: f64,
    pub rounds_per_min: f64,
    pub sd_along_m: f64,
    pub sd_across_m: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SmokeDef { pub kind: SmokeKind, pub at: V2, pub sigma_m: f64, pub height_m: f64, pub centre_depth: f64, pub born_s: f64, pub emit_until_s: f64 }

#[derive(Clone, Debug, PartialEq)]
pub struct FlareDef { pub by: usize, pub at: V2, pub from_s: f64, pub until_s: f64, pub radius_m: f64, pub level: f64 }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SideRef { Attacker, Defender, Index(u8) }

#[derive(Clone, Debug)]
pub struct OutcomeDef {
    pub kind: &'static str,
    pub attacker: u8,
    pub objective: V2,
    /// Named end conditions, first that holds wins; empty: the built-in rules of `kind`.
    pub ends: Vec<End>,
    /// `[outcome] run_on_s`: how long the run goes on after an end rule is met, s (the default
    /// of every rule but the time limit's, and of the built-in rules; 0: it ends then).
    pub run_on_s: f64,
}

#[derive(Clone, Debug)]
pub struct End {
    pub label: &'static str,
    pub result: &'static str,
    /// All must hold.
    pub when: Vec<Cond>,
    /// The run goes on this long after the rule is first met, s, and then ends with its result
    /// (a pursuit, a withdrawal, a consolidation measured; docs/11 §4). The entry's own
    /// `run_on_s`, else `[outcome] run_on_s`; 0 for a rule with `time_up`.
    pub run_on_s: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Cond {
    /// The run's time limit is reached.
    TimeUp,
    /// At or after this time, s.
    After(f64),
    /// Fewer than `share` of the side's men are able (not hit, not broken).
    AbleBelow { side: SideRef, share: f64 },
    /// At least `at_least` able men of the side within `within_m` of `at` (default the objective).
    Near { side: SideRef, within_m: f64, at_least: usize, at: Option<V2> },
    /// No able man of the side within `within_m` of `at`.
    Clear { side: SideRef, within_m: f64, at: Option<V2> },
    /// Number of active, non-target platforms inside the objective area.
    VehiclesNear { side: SideRef, within_m: f64, at_least: usize, at_most: usize },
    /// The latest order time of the attacker's timetable has come (a raid's withdrawal).
    WithdrawalDue,
    /// After `after_s`, no order of any timetable still to come and no able man of the side
    /// moving or speaking.
    AtRest { side: SideRef, after_s: f64 },
    /// At least `at_least` of the side's platforms knocked out (its guns destroyed, its tanks
    /// out of action; range targets included).
    KnockedOut { side: SideRef, at_least: usize },
    /// A cue's only (K7): a shot of the side aimed within `within_m` of `at` (read from the event log).
    FiredOn { side: SideRef, at: V2, within_m: f64 },
    /// A cue's only (K7): a wall within `within_m` of `at` breached or brought down (the event log).
    Breached { at: V2, within_m: f64 },
}

// ------------------------------------------------------------------ parsing

/// A facing as written: a compass word (`north` is +y), degrees counter-clockwise from +x
/// (east), `{ rad = r }`, or `{ toward = [x, y] }` (from the place it belongs to).
#[derive(Clone, Copy, Debug)]
enum FacingDef { Rad(f64), Toward(V2) }
impl FacingDef {
    fn from(self, at: V2) -> f64 { match self { FacingDef::Rad(r) => r, FacingDef::Toward(p) => (p - at).angle() } }
}

/// Facing from a compass word or degrees. Multiples of 90° give exactly the constants a Rust
/// builder writes (`FRAC_PI_2`, `-FRAC_PI_2` for south or 270°, `PI` for west).
pub fn facing(v: &Value, ctx: &str) -> Result<f64> {
    if let Some(s) = v.as_str() {
        return Ok(match s { "north" => FRAC_PI_2, "south" => -FRAC_PI_2, "east" => 0.0, "west" => PI, _ => return err(format!("{ctx}: facing {s:?}: north, south, east, west, degrees, {{ rad = r }} or {{ toward = [x, y] }}")) })
    }
    let d = read::num_of(v, ctx)?;
    let r = d.rem_euclid(360.0);
    Ok(if r == 0.0 { 0.0 } else if r == 90.0 { FRAC_PI_2 } else if r == 180.0 { PI } else if r == 270.0 { -FRAC_PI_2 } else { d.to_radians() })
}

fn material(s: &str, ctx: &str) -> Result<Material> {
    Ok(match s { "stone" => Material::Stone, "brick" => Material::Brick, "earth" => Material::Earth, "timber" => Material::Timber, "hedge" => Material::Hedge, _ => return err(format!("{ctx}: material {s:?}: stone, brick, earth, timber or hedge")) })
}
fn pace(s: &str, ctx: &str) -> Result<Pace> {
    Ok(match s { "crawl" => Pace::Crawl, "walk" => Pace::Walk, "quick" => Pace::Quick, "rush" => Pace::Rush, _ => return err(format!("{ctx}: pace {s:?}: crawl, walk, quick or rush")) })
}
/// `readiness = "posts" | "rest" | "asleep"` (docs/37 §10), if given.
fn readiness(t: &Table, ctx: &str) -> Result<Option<Readiness>> {
    opt_str(t, "readiness", ctx)?.map(|s| Readiness::named(s).ok_or_else(|| Error(format!("{ctx}.readiness: {s:?}: one of posts, rest, asleep")))).transpose()
}

fn posture(s: &str, ctx: &str) -> Result<Posture> {
    Ok(match s { "standing" => Posture::Standing, "kneeling" => Posture::Kneeling, "prone" => Posture::Prone, _ => return err(format!("{ctx}: posture {s:?}: standing, kneeling or prone")) })
}
/// A command a whistle code can stand for (as the signal plans name them).
fn command(s: &str, ctx: &str) -> Result<Command> {
    Ok(match s {
        "GetDown" => Command::GetDown, "FollowMe" => Command::FollowMe, "OpenFire" => Command::OpenFire, "CeaseFire" => Command::CeaseFire,
        "Advance" => Command::Advance, "FallBack" => Command::FallBack, "Rally" => Command::Rally, "ShiftFire" => Command::ShiftFire,
        "OnMe" => Command::OnMe, "Halt" => Command::Halt, "Forward" => Command::Forward,
        _ => return err(format!("{ctx}: {s:?}: a command of the signal plan (GetDown, FollowMe, OpenFire, CeaseFire, Advance, FallBack, Rally, ShiftFire, OnMe, Halt, Forward)")),
    })
}

/// A number written for an `f32` field, rounded once from its text (as a Rust `f32` literal).
fn num32(t: &Table, key: &str, ctx: &str) -> Result<f32> {
    match t.get(key) {
        Some(Value::Num(s)) => s.parse::<f32>().map_err(|_| Error(format!("{ctx}.{key}: bad number"))),
        Some(v) => err(format!("{ctx}.{key}: expected a number, found {}", v.type_name())),
        None => err(format!("{ctx}: missing {key}")),
    }
}

struct Ctx<'p> {
    pack: &'static Pack,
    width: f64,
    depth: f64,
    sides: &'p [&'static str],
    /// Named points (`[points]`).
    points: Vec<(&'static str, V2)>,
    trenches: Vec<TrenchLine>,
    /// Force labels in file order (`by = "label"`).
    labels: Vec<&'static str>,
    /// Cue names (`[[cue]]`) in file order.
    cues: Vec<&'static str>,
    /// Every problem found so far, one line each.
    errs: RefCell<Vec<String>>,
}

impl Ctx<'_> {
    /// The index of the cue named `n` (`[[cue]]`).
    fn cue(&self, n: &str, ctx: &str) -> Result<usize> {
        self.cues.iter().position(|x| *x == n).ok_or_else(|| Error(format!("{ctx}: {n:?}: no [[cue]] with that name{}", if self.cues.is_empty() { "" } else { " (the file's cues: see [[cue]] name)" })))
    }
    /// Keep going past an error: record it, return `None`.
    fn ok<T>(&self, r: Result<T>) -> Option<T> {
        match r { Ok(v) => Some(v), Err(e) => { if !e.0.is_empty() { self.errs.borrow_mut().push(e.0) } None } }
    }
    /// Unknown keys are recorded, not fatal.
    fn only(&self, t: &Table, known: &[&str], ctx: &str) {
        for k in t.keys().filter(|k| !known.contains(k)) { self.errs.borrow_mut().push(format!("{ctx}: unknown key {k}")); }
    }
    fn check(&self, x: f64, y: f64, ctx: &str) -> Result<V2> {
        if !(0.0..=self.width).contains(&x) || !(0.0..=self.depth).contains(&y) {
            return err(format!("{ctx}: [{x}, {y}] is outside the map (0..{} × 0..{} m)", self.width, self.depth))
        }
        Ok(V2::new(x, y))
    }
    /// A point: `[x, y]`, or the name of a `[points]` entry.
    fn point(&self, v: &Value, ctx: &str) -> Result<V2> {
        if let Some(s) = v.as_str() {
            return self.points.iter().find(|p| p.0 == s).map(|p| p.1).ok_or_else(|| Error(format!("{ctx}: no point {s:?} in [points]{}", if self.points.is_empty() { String::new() } else { format!(" ({})", self.points.iter().map(|p| p.0).collect::<Vec<_>>().join(", ")) })))
        }
        let (x, y) = read::pair(v, ctx)?;
        self.check(x, y, ctx)
    }
    fn point_at(&self, t: &Table, key: &str, ctx: &str) -> Result<V2> { self.point(read::get(t, key, ctx)?, &format!("{ctx}.{key}")) }
    fn opt_point(&self, t: &Table, key: &str, ctx: &str) -> Result<Option<V2>> { t.get(key).map(|_| self.point_at(t, key, ctx)).transpose() }
    fn points(&self, t: &Table, key: &str, ctx: &str) -> Result<Vec<V2>> {
        read::array(t, key, ctx)?.iter().enumerate().map(|(i, v)| self.point(v, &format!("{ctx}.{key}[{i}]"))).collect()
    }
    fn trench(&self, label: &str, ctx: &str) -> Result<&TrenchLine> {
        self.trenches.iter().find(|t| t.label == label).ok_or_else(|| Error(format!("{ctx}: no trench labelled {label:?} before this entry (map.trench label)")))
    }
    /// A point at `key`, with its y put on the trench named by `on_trench` (if given).
    fn place(&self, t: &Table, key: &str, ctx: &str) -> Result<V2> {
        let p = self.point_at(t, key, ctx)?;
        match opt_str(t, "on_trench", ctx)? { None => Ok(p), Some(l) => self.check(p.x, self.trench(l, &format!("{ctx}.on_trench"))?.y_at(p.x), &format!("{ctx}.{key} on the trench")) }
    }
    fn facing_def(&self, v: &Value, ctx: &str) -> Result<FacingDef> {
        if let Some(t) = v.as_table() {
            read::only(t, &["rad", "toward"], ctx)?;
            return match (t.get("rad"), t.get("toward")) {
                (Some(_), None) => Ok(FacingDef::Rad(read::num(t, "rad", ctx)?)),
                (None, Some(_)) => Ok(FacingDef::Toward(self.point_at(t, "toward", ctx)?)),
                _ => err(format!("{ctx}: {{ rad = r }} or {{ toward = [x, y] }}")),
            }
        }
        facing(v, ctx).map(FacingDef::Rad)
    }
    fn facing_at(&self, t: &Table, key: &str, from: V2, ctx: &str) -> Result<f64> { Ok(self.facing_def(read::get(t, key, ctx)?, &format!("{ctx}.{key}"))?.from(from)) }
    /// A side: an army id of pack.toml `sides`, or its index.
    fn side(&self, v: &Value, ctx: &str) -> Result<u8> {
        if let Some(s) = v.as_str() {
            return self.sides.iter().position(|a| *a == s).map(|i| i as u8).ok_or_else(|| Error(format!("{ctx}: no side {s:?} (pack.toml sides: {})", self.sides.join(", "))))
        }
        let i = read::int_of(v, ctx)?;
        if (i as usize) < self.sides.len() { Ok(i as u8) } else { err(format!("{ctx}: side {i}: the pack has {} sides", self.sides.len())) }
    }
    fn side_ref(&self, v: &Value, ctx: &str) -> Result<SideRef> {
        match v.as_str() {
            Some("attacker") => Ok(SideRef::Attacker),
            Some("defender") => Ok(SideRef::Defender),
            _ => self.side(v, ctx).map(SideRef::Index),
        }
    }
    /// A force by its label (or 1-based index).
    fn force_ref(&self, v: &Value, ctx: &str) -> Result<usize> {
        if let Some(s) = v.as_str() {
            return self.labels.iter().position(|l| *l == s).ok_or_else(|| Error(format!("{ctx}: no force labelled {s:?}")))
        }
        let i = read::int_of(v, ctx)? as usize;
        if (1..=self.labels.len()).contains(&i) { Ok(i - 1) } else { err(format!("{ctx}: force {i}: there are {}", self.labels.len())) }
    }
}

fn opt_num(t: &Table, key: &str, ctx: &str) -> Result<Option<f64>> { t.get(key).map(|_| read::num(t, key, ctx)).transpose() }
fn opt_u32(t: &Table, key: &str, ctx: &str) -> Result<Option<u32>> {
    t.get(key).map(|_| read::int(t, key, ctx).and_then(|v| u32::try_from(v).map_err(|_| Error(format!("{ctx}.{key}: too large"))))).transpose()
}
fn opt_str<'t>(t: &'t Table, key: &str, ctx: &str) -> Result<Option<&'t str>> { t.get(key).map(|_| read::string(t, key, ctx)).transpose() }
fn expr(t: &Table, key: &str, ctx: &str) -> Result<Expr> {
    Expr::parse(read::string(t, key, ctx)?).map_err(|e| Error(format!("{ctx}.{key}: {e}")))
}
fn tables<'t>(t: &'t Table, key: &str, ctx: &str) -> Result<Vec<(String, &'t Table)>> {
    let Some(v) = t.get(key) else { return Ok(vec![]) };
    let a = v.as_array().ok_or_else(|| Error(format!("{ctx}.{key}: expected [[{key}]] tables")))?;
    a.iter().enumerate().map(|(i, v)| {
        let c = format!("{ctx}.{key}[{}]", i + 1);
        v.as_table().map(|x| (c.clone(), x)).ok_or_else(|| Error(format!("{c}: expected a table")))
    }).collect()
}
fn quality(v: &'static Value, ctx: &str) -> Result<QualityDef> {
    if let Some(s) = v.as_str() { return Ok(QualityDef::Named(s)) }
    let t = v.as_table().ok_or_else(|| Error(format!("{ctx}: a preset name or {{ hold_mrad, training_months, proficiency, cohesion }}")))?;
    read::only(t, &["hold_mrad", "training_months", "proficiency", "cohesion"], ctx)?;
    Ok(QualityDef::Custom { hold_mrad: read::num(t, "hold_mrad", ctx)?, training_months: read::num(t, "training_months", ctx)?, proficiency: read::num(t, "proficiency", ctx)?, cohesion: read::num(t, "cohesion", ctx)? })
}
fn opt_quality(t: &'static Table, ctx: &str) -> Result<Option<QualityDef>> { t.get("quality").map(|v| quality(v, &format!("{ctx}.quality"))).transpose() }

/// `[map] height_file`: a `terrain/*.toml` file of the pack, read and checked against the map.
fn height_file(pack: &Pack, t: &Table, width_m: f64, depth_m: f64) -> Result<crate::heightmap::HeightGrid> {
    let f = read::string(t, "height_file", "map")?;
    let Some((_, ft)) = pack.terrain.iter().find(|p| p.0 == f) else {
        let have: Vec<&str> = pack.terrain.iter().map(|p| p.0.as_str()).collect();
        return err(format!("map.height_file {f:?}: no such file in pack {} (a path relative to the pack directory, under terrain/; the pack has: {})", pack.id, if have.is_empty() { "none".to_string() } else { have.join(", ") }));
    };
    let g = crate::heightmap::HeightGrid::parse(ft, &format!("map.height_file {f}"))?;
    g.covers(width_m, depth_m, &format!("map.height_file {f}"))?;
    Ok(g)
}

fn map(c: &mut Ctx, t: &Table) -> Result<MapDef> {
    let ctx = "map";
    c.only(t, &["size_m", "cell_m", "relief", "height", "height_file", "vegetation", "wall", "trench", "foxhole", "mg_pit", "gun_pit", "wire", "gap", "walls_block", "walls_block_reason", "walls_damage", "hedge", "believed_maps", "openings", "building", "loophole", "water", "bridge"], ctx);
    let (width_m, depth_m) = read::pair(read::get(t, "size_m", ctx)?, "map.size_m")?;
    if width_m <= 0.0 || depth_m <= 0.0 || width_m > 20_000.0 || depth_m > 20_000.0 { return err("map.size_m: each side must be in (0, 20000] m") }
    (c.width, c.depth) = (width_m, depth_m);
    let cell_m = c.ok(read::num(t, "cell_m", ctx).and_then(|v| if (0.5..=50.0).contains(&v) { Ok(v) } else { err("map.cell_m: must be in [0.5, 50] m") })).unwrap_or(4.0);
    let relief = c.ok(match t.get("relief") {
        None => Ok(Relief::None),
        Some(Value::Str(s)) if s == "open_field" => Ok(Relief::OpenField),
        Some(v @ Value::Num(_)) => read::num_of(v, "map.relief").map(Relief::M),
        Some(_) => err("map.relief: \"open_field\" or a number of metres"),
    }).unwrap_or(Relief::None);
    let height = t.get("height").and_then(|_| c.ok(expr(t, "height", ctx)));
    let height_file = t.get("height_file").and_then(|_| c.ok(height_file(c.pack, t, width_m, depth_m)));
    let mut vegetation = vec![];
    for (vc, v) in c.ok(tables(t, "vegetation", ctx)).unwrap_or_default() {
        c.only(v, &["label", "where", "polygon", "holes", "height_m", "extinction", "kind", "stem_spacing_m", "stem_diam_m", "brush", "ground", "way"], &vc);
        if let Some(x) = c.ok(area(c, v, &vc).and_then(|a| vegetation_entry(v, a, &vc))) { vegetation.push(x) }
    }
    let mut walls = vec![];
    for (wc, w) in c.ok(tables(t, "wall", ctx)).unwrap_or_default() {
        c.only(w, &["label", "from", "to", "height_m", "thickness_m", "material"], &wc);
        if let Some(x) = c.ok((|| Ok(Wall { a: c.point_at(w, "from", &wc)?, b: c.point_at(w, "to", &wc)?, height_m: read::num(w, "height_m", &wc)?, thickness_m: read::num(w, "thickness_m", &wc)?, material: material(read::string(w, "material", &wc)?, &wc)? }))()) { walls.push(x) }
    }
    // Buildings (closed outlines with doors, windows, loopholes and a roof), after the walls.
    let (mut loopholes, mut roofs) = (vec![], vec![]);
    let openings = match t.get("openings") { None => OPENINGS_DEFAULT, Some(v) => c.ok(openings(v, OPENINGS_DEFAULT, "map.openings")).unwrap_or(OPENINGS_DEFAULT) };
    for (bc, b) in c.ok(tables(t, "building", ctx)).unwrap_or_default() {
        c.only(b, &["label", "outline", "height_m", "thickness_m", "material", "roof", "front", "doors", "openings", "loopholes", "loophole"], &bc);
        if let Some((ws, ls, r)) = c.ok(building(c, b, openings, &bc)) { walls.extend(ws); loopholes.extend(ls); roofs.extend(r); }
    }
    for (lc, l) in c.ok(tables(t, "loophole", ctx)).unwrap_or_default() {
        c.only(l, &["label", "at", "sill_m", "height_m", "width_m"], &lc);
        if let Some(x) = c.ok((|| { let shape = loophole_shape(l, &lc)?; c.points(l, "at", &lc).map(|at| at.into_iter().map(|p| Loophole { at: p, ..shape }).collect::<Vec<_>>()) })()) { loopholes.extend(x) }
    }
    // Water: an area with a depth (men wade: rb-core `wade_foot`), its banks steps of earth
    // along a polygon's edges, cut at the fords.
    let (mut water, mut edges) = (vec![], vec![]);
    for (wc, w) in c.ok(tables(t, "water", ctx)).unwrap_or_default() {
        c.only(w, &["label", "where", "polygon", "holes", "depth_m", "bank_m", "fords", "ford_w_m"], &wc);
        if let Some((a, d, banks)) = c.ok(water_entry(c, w, &wc)) { water.push((a, d)); edges.extend(banks); }
    }
    // Bridges (docs/11 §2.6, K6): a deck over the water, `width_m` wide along `from`-`to`: the
    // banks and the deep water's edges it crosses are cut its width, and its cells are a road.
    let mut bridges = vec![];
    for (bc, b) in c.ok(tables(t, "bridge", ctx)).unwrap_or_default() {
        c.only(b, &["label", "from", "to", "width_m"], &bc);
        let r = (|| {
            let (a, e) = (c.point_at(b, "from", &bc)?, c.point_at(b, "to", &bc)?);
            let wd = opt_num(b, "width_m", &bc)?.unwrap_or(BRIDGE_W_M);
            if !(0.5..=50.0).contains(&wd) { return err(format!("{bc}.width_m: {wd}: metres in [0.5, 50]")) }
            if a.dist(e) < 1.0 { return err(format!("{bc}: from and to are the deck's ends, at least 1 m apart")) }
            let (mut cut, mut over) = (0, (f64::INFINITY, f64::NEG_INFINITY));
            edges = std::mem::take(&mut edges).into_iter().flat_map(|x: Wall| {
                let Some((t, u)) = rb_core::geom::seg_intersect(a, e, x.a, x.b) else { return vec![x] };
                cut += 1;
                if x.material == Material::Water { over = (over.0.min(t), over.1.max(t)); }
                cut_at(x, u, wd)
            }).collect();
            // Over deep water the deck has sides: a man on it does not step off into the water
            // between the edges it crosses (from 0.5 m before the first to 0.5 m past the last).
            if over.0 <= over.1 {
                let (d, len) = ((e - a).norm(), a.dist(e));
                let (p, q) = (a + d * (over.0 * len - 0.5), a + d * (over.1 * len + 0.5));
                for side in [-0.5 * wd, 0.5 * wd] {
                    let o = d.perp() * side;
                    edges.push(Wall { a: p + o, b: q + o, height_m: 0.0, thickness_m: WATER_EDGE_M, material: Material::Water });
                }
            }
            if cut == 0 { return err(format!("{bc}: the deck from [{}, {}] to [{}, {}] crosses no bank or deep water's edge (a bridge is over a [[map.water]] with bank_m or deeper than {REFUSE_FOOT_M} m)", a.x, a.y, e.x, e.y)) }
            Ok((a, e, wd))
        })();
        if let Some(x) = c.ok(r) { bridges.push(x) }
    }
    walls.extend(edges);
    // Dug positions in the order their keys first appear in the file.
    let mut excavations = vec![];
    let keys: Vec<String> = t.keys().filter(|k| ["trench", "foxhole", "mg_pit", "gun_pit"].contains(k)).map(str::to_string).collect();
    for key in keys {
        for (ec, e) in c.ok(tables(t, &key, ctx)).unwrap_or_default() {
            if key == "trench" {
                c.only(e, &["label", "trace", "zigzag", "width_m", "depth_m", "parapet_m", "fire_step"], &ec);
                if let Some((trace, past)) = c.ok(trench(c, e, &ec)) {
                    if let Some(l) = opt_str(e, "label", &ec).ok().flatten() { c.trenches.push(TrenchLine { label: l.to_string(), trace: trace.clone(), past_end_y: past }) }
                    if let Some(x) = c.ok(trench_profile(e, trace, &ec)) { excavations.push(x) }
                }
                continue
            }
            c.only(e, &["label", "at", "on_trench", "overhead_cover_m"], &ec);
            let r = (|| {
                let at = c.place(e, "at", &ec)?;
                let cover = opt_num(e, "overhead_cover_m", &ec)?;
                if key != "foxhole" && cover.is_some() { return err(format!("{ec}: overhead_cover_m is for foxholes")) }
                Ok(match key.as_str() { "foxhole" => Excavation::foxhole(at, cover.unwrap_or(0.0)), "mg_pit" => Excavation::mg_pit(at), _ => Excavation::gun_pit(at) })
            })();
            if let Some(x) = c.ok(r) { excavations.push(x) }
        }
    }
    let (mut obstacles, mut wire_kinds) = (vec![], vec![]);
    for (oc, o) in c.ok(tables(t, "wire", ctx)).unwrap_or_default() {
        c.only(o, &["label", "from", "to", "depth_m", "pass_speed_mps", "gaps", "kind"], &oc);
        let r = (|| {
            let gaps = match o.get("gaps") { None => vec![], Some(_) => read::array(o, "gaps", &oc)?.iter().map(|g| read::pair(g, &format!("{oc}.gaps"))).collect::<Result<_>>()? };
            // A kind of the pack's `[wire.<kind>]` (docs/20 §2) gives the depth and pass speed
            // unless the entry does (NaN here: filled when the scenario is built).
            let kind = opt_str(o, "kind", &oc)?.map(str::to_string);
            let num = |k: &str| if kind.is_some() && o.get(k).is_none() { Ok(f64::NAN) } else { read::num(o, k, &oc) };
            Ok((Obstacle { a: c.point_at(o, "from", &oc)?, b: c.point_at(o, "to", &oc)?, depth_m: num("depth_m")?, pass_speed_mps: num("pass_speed_mps")?, gaps, wire: None }, kind))
        })();
        if let Some((x, k)) = c.ok(r) { obstacles.push(x); wire_kinds.push(k) }
    }
    let (mut gaps, mut late_gaps) = (vec![], vec![]);
    for (gc, g) in c.ok(tables(t, "gap", ctx)).unwrap_or_default() {
        c.only(g, &["label", "material", "at", "width_m", "after_ports"], &gc);
        let r = (|| Ok((Gap { material: material(read::string(g, "material", &gc)?, &gc)?, at: c.points(g, "at", &gc)?, width_m: read::num(g, "width_m", &gc)? }, read::opt_bool(g, "after_ports", &gc)?)))();
        if let Some((x, late)) = c.ok(r) { if late { late_gaps.push(x) } else { gaps.push(x) } }
    }
    // Walls block movement unless the file says otherwise, with its reason (docs/36 §10): a wall
    // a man cannot pass is physics, and what crosses it and how is the wall's own data
    // (`Wall::climb_s` by material, height and thickness; gaps; vehicles by their `WallPass`).
    let walls_block = if t.get("walls_block").is_none() { WALLS_BLOCK_DEFAULT } else { c.ok(read::boolean(t, "walls_block", ctx)).unwrap_or(true) };
    match (walls_block, c.ok(opt_str(t, "walls_block_reason", ctx)).flatten()) {
        (false, None) if t.get("walls_block").is_some() => { c.ok::<()>(err("map.walls_block = false: walls block movement by default (docs/36 §10); say why this map's walls do not, in map.walls_block_reason = \"...\"")); }
        (true, Some(_)) => { c.ok::<()>(err("map.walls_block_reason: only with walls_block = false (walls block by default)")); }
        (false, Some(r)) if r.trim().is_empty() => { c.ok::<()>(err("map.walls_block_reason: empty; say why the walls do not block")); }
        _ => {}
    }
    let walls_damage = c.ok(read::opt_bool(t, "walls_damage", ctx)).unwrap_or(false);
    let believed_maps = c.ok(read::opt_bool(t, "believed_maps", ctx)).unwrap_or(false);
    let hedge = match t.get("hedge") { None => HedgeWood::FIELD, Some(v) => c.ok(hedge_wood(v, "map.hedge")).unwrap_or(HedgeWood::FIELD) };
    Ok(MapDef { width_m, depth_m, cell_m, relief, height, height_file, vegetation, walls, excavations, obstacles, wire_kinds, believed_maps, gaps, late_gaps, walls_block, walls_damage, hedge, loopholes, roofs, water, bridges })
}

/// Openings of a building outline when neither `[map.openings]` nor the building says (rb-core
/// `Openings`, docs/36 §5): a door 1.0 m wide on the face toward `front` (else the longest
/// face) and one more per 40 m of outline, a window 1.0 m wide every 4 m of each face with a
/// 0.9 m sill. Grade D: the usual ground floor of a European farmhouse (W1's proposal); a
/// building the sources describe otherwise says so (`openings`, `doors`).
pub const OPENINGS_DEFAULT: Openings = Openings { door_w_m: 1.0, door_per_m: 40.0, window_w_m: 1.0, window_every_m: 4.0, sill_m: 0.9 };
/// A loophole when the file does not give its shape: the hole's bottom 1.3 m over the ground
/// (a man standing to fire), 0.3 m high, 0.2 m wide (under a man's shoulders, `MAN_HOLE_M`
/// 0.6 m). Grade D (K3's proposal, docs/11 §7; Hougoumont's and Rorke's Drift's loopholes were
/// knocked through with picks and bayonets "as high as a man's chest").
pub const LOOPHOLE_DEFAULT: Loophole = Loophole { at: V2 { x: 0.0, y: 0.0 }, sill_m: 1.3, height_m: 0.3, width_m: 0.2 };

/// Walls block movement in every map that does not say otherwise (docs/36 §10, K4).
pub const WALLS_BLOCK_DEFAULT: bool = true;

/// Thickness of a bank drawn as an earth wall along the water's edge, m (grade D: a cut bank
/// a man scrambles up in a stride or two; its height is the file's `bank_m`).
pub const BANK_THICKNESS_M: f64 = 1.0;
/// Width of a ford cut through a bank when the file gives none, m (grade D: a cattle or cart
/// crossing).
pub const FORD_W_M: f64 = 5.0;
/// Water deeper than this refuses a man on foot, m: past the end of rb-core `WADE_FOOT` he
/// would have to swim, and a man in fighting order does not (grade C: FM 21-75 (1944) and FM
/// 90-13: men ford to about chest depth, 1.2-1.5 m, with weapons held up; deeper water is
/// crossed by boat, bridge or swimming parties with flotation). Its edge is drawn as
/// `Material::Water` (a line no man or vehicle crosses; sight and fire pass), cut at `fords`
/// and bridges. A hull is refused there too (no platform states a fording depth yet).
pub const REFUSE_FOOT_M: f64 = 1.5;
/// Thickness of a deep water's edge line, m (numerical: the footprint men are kept out of).
pub const WATER_EDGE_M: f64 = 0.5;
/// Width of a bridge's deck when the file gives none, m (grade D: a single-lane road bridge).
pub const BRIDGE_W_M: f64 = 4.0;

/// Cut a gap `w` wide centred at `u` (0..1 along) in a wall: the pieces either side.
fn cut_at(x: Wall, u: f64, w: f64) -> Vec<Wall> {
    let len = x.a.dist(x.b);
    if len < 1e-6 { return vec![x] }
    let h = 0.5 * w / len;
    let mut v = vec![];
    if u - h > 0.0 { v.push(Wall { b: x.a.lerp(x.b, u - h), ..x.clone() }); }
    if u + h < 1.0 { v.push(Wall { a: x.a.lerp(x.b, u + h), ..x.clone() }); }
    v
}

/// A `[[map.water]]`: its area (`polygon` or `where`), `depth_m`, and with `bank_m` the bank as
/// earth walls along the polygon's edges (climbed as any earth wall, a vehicle against its
/// `step_m`), cut `ford_w_m` wide at each of `fords`.
fn water_entry(c: &Ctx, w: &Table, wc: &str) -> Result<(Area, f64, Vec<Wall>)> {
    let a = area(c, w, wc)?;
    let depth = read::num(w, "depth_m", wc)?;
    if !(0.0..=100.0).contains(&depth) { return err(format!("{wc}.depth_m: {depth}: metres in [0, 100]")) }
    let bank = opt_num(w, "bank_m", wc)?.unwrap_or(0.0);
    if !(0.0..=10.0).contains(&bank) { return err(format!("{wc}.bank_m: {bank}: metres in [0, 10]")) }
    let ford_w = opt_num(w, "ford_w_m", wc)?.unwrap_or(FORD_W_M);
    let fords = if w.get("fords").is_some() { c.points(w, "fords", wc)? } else { vec![] };
    let mut walls = vec![];
    let deep = depth > REFUSE_FOOT_M;
    if bank > 0.0 || deep {
        let what = if bank > 0.0 { "bank_m: banks" } else { "depth_m: water deeper than a man wades" };
        let Area::Polygon { ring, .. } = &a else { return err(format!("{wc}.{what} need a polygon (the edge they stand on)")) };
        // The bank (earth, climbed), and the edge of deep water (refused: `Material::Water`).
        if bank > 0.0 { for k in 0..ring.len() { walls.push(Wall { a: ring[k], b: ring[(k + 1) % ring.len()], height_m: bank, thickness_m: BANK_THICKNESS_M, material: Material::Earth }); } }
        if deep { for k in 0..ring.len() { walls.push(Wall { a: ring[k], b: ring[(k + 1) % ring.len()], height_m: 0.0, thickness_m: WATER_EDGE_M, material: Material::Water }); } }
        for f in &fords {
            if !walls.iter().any(|x| rb_core::geom::point_segment(*f, x.a, x.b).0 <= 1.0) { return err(format!("{wc}.fords: [{}, {}] is not on the bank (within 1 m of the polygon's edge)", f.x, f.y)) }
            walls = walls.into_iter().flat_map(|x| {
                let (dist, t) = rb_core::geom::point_segment(*f, x.a, x.b);
                if dist > 1.0 { return vec![x] }
                cut_at(x, t, ford_w)
            }).collect();
        }
    } else if !fords.is_empty() { return err(format!("{wc}.fords: only with bank_m or deep water (a ford is a gap in the bank or in the deep water's edge)")) }
    Ok((a, depth, walls))
}

/// `openings`: `"sealed"` (no door, no window: entered only through a breach) or a table of any
/// of `door_w_m`, `door_per_m`, `window_w_m`, `window_every_m`, `sill_m` over `base`.
fn openings(v: &Value, base: Openings, ctx: &str) -> Result<Openings> {
    if v.as_str() == Some("sealed") { return Ok(Openings::SEALED) }
    let t = v.as_table().ok_or_else(|| Error(format!("{ctx}: \"sealed\" or a table of door_w_m, door_per_m, window_w_m, window_every_m, sill_m")))?;
    read::only(t, &["door_w_m", "door_per_m", "window_w_m", "window_every_m", "sill_m"], ctx)?;
    let mut o = base;
    for (k, f, lo, hi) in [("door_w_m", &mut o.door_w_m, 0.0, 10.0), ("door_per_m", &mut o.door_per_m, 1.0, 1e6), ("window_w_m", &mut o.window_w_m, 0.0, 10.0), ("window_every_m", &mut o.window_every_m, 0.5, 1e6), ("sill_m", &mut o.sill_m, 0.0, 5.0)] {
        if let Some(x) = opt_num(t, k, ctx)? { if !(lo..=hi).contains(&x) { return err(format!("{ctx}.{k}: {x}: in [{lo}, {hi}] m")) } *f = x; }
    }
    Ok(o)
}

/// A loophole's shape: `sill_m`, `height_m`, `width_m` over `LOOPHOLE_DEFAULT`.
fn loophole_shape(t: &Table, ctx: &str) -> Result<Loophole> {
    let mut l = LOOPHOLE_DEFAULT;
    for (k, f, lo, hi) in [("sill_m", &mut l.sill_m, 0.0, 5.0), ("height_m", &mut l.height_m, 0.05, 2.0), ("width_m", &mut l.width_m, 0.02, 0.59)] {
        if let Some(x) = opt_num(t, k, ctx)? { if !(lo..=hi).contains(&x) { return err(format!("{ctx}.{k}: {x}: in [{lo}, {hi}] m (a hole a man can pass is a window or a door)")) } *f = x; }
    }
    Ok(l)
}

/// A `[[map.building]]`: the walls of its outline with its openings (rb-core `outline_walls`),
/// door gaps at `doors` (then the rule gives no door of its own), its loopholes, and its roof.
fn building(c: &Ctx, b: &Table, base: Openings, bc: &str) -> Result<(Vec<Wall>, Vec<Loophole>, Option<Roof>)> {
    let outline = c.points(b, "outline", bc)?;
    if outline.len() < 3 { return err(format!("{bc}.outline: a closed ring needs 3 or more points (the last joins the first)")) }
    let height_m = read::num(b, "height_m", bc)?;
    let thickness_m = read::num(b, "thickness_m", bc)?;
    if !(0.5..=60.0).contains(&height_m) || !(0.05..=5.0).contains(&thickness_m) { return err(format!("{bc}: height_m in [0.5, 60], thickness_m in [0.05, 5] m")) }
    let material = material(opt_str(b, "material", bc)?.unwrap_or("stone"), bc)?;
    if material == Material::Hedge { return err(format!("{bc}.material: a building of stone, brick, earth or timber")) }
    let mut o = match b.get("openings") { None => base, Some(v) => openings(v, base, &format!("{bc}.openings"))? };
    let doors = if b.get("doors").is_some() { c.points(b, "doors", bc)? } else { vec![] };
    let door_w = o.door_w_m;
    if !doors.is_empty() { if door_w <= 0.0 { return err(format!("{bc}.doors: the openings give doors no width (door_w_m)")) } o.door_w_m = 0.0; }
    let front = c.opt_point(b, "front", bc)?;
    let mut walls = rb_core::terrain::outline_walls(&outline, height_m, thickness_m, material, &o, front);
    for d in &doors {
        if !walls.iter().any(|w| rb_core::geom::point_segment(*d, w.a, w.b).0 <= 1.0) { return err(format!("{bc}.doors: [{}, {}] is not on the outline (within 1 m)", d.x, d.y)) }
        walls = walls.into_iter().flat_map(|w| {
            let (dist, t) = rb_core::geom::point_segment(*d, w.a, w.b);
            let len = w.a.dist(w.b);
            if dist > 1.0 || len < 1e-6 { return vec![w] }
            let h = 0.5 * door_w / len;
            let mut v = vec![];
            if t - h > 0.0 { v.push(Wall { b: w.a.lerp(w.b, t - h), ..w.clone() }); }
            if t + h < 1.0 { v.push(Wall { a: w.a.lerp(w.b, t + h), ..w.clone() }); }
            v
        }).collect();
    }
    let shape = match b.get("loophole") { None => LOOPHOLE_DEFAULT, Some(v) => loophole_shape(v.as_table().ok_or_else(|| Error(format!("{bc}.loophole: a table of sill_m, height_m, width_m")))?, &format!("{bc}.loophole"))? };
    let at = if b.get("loopholes").is_some() { c.points(b, "loopholes", bc)? } else { vec![] };
    let mut loopholes = vec![];
    for p in at {
        let Some(w) = walls.iter().filter(|w| w.height_m >= shape.sill_m + shape.height_m).min_by(|x, y| rb_core::geom::point_segment(p, x.a, x.b).0.total_cmp(&rb_core::geom::point_segment(p, y.a, y.b).0)) else { return err(format!("{bc}.loopholes: no wall high enough")) };
        let (d, t) = rb_core::geom::point_segment(p, w.a, w.b);
        if d > 1.0 { return err(format!("{bc}.loopholes: [{}, {}] is not on a full-height piece of the outline (within 1 m; not in a door or window)", p.x, p.y)) }
        loopholes.push(Loophole { at: w.a.lerp(w.b, t), ..shape });
    }
    let roof = match opt_str(b, "roof", bc)?.unwrap_or("tile") {
        "none" => None,
        r => Some(Roof::new(outline, height_m, RoofKind::named(r).ok_or_else(|| Error(format!("{bc}.roof {r:?}: none or one of {}", rb_core::terrain::ROOF_KINDS.join(", "))))?)),
    };
    Ok((walls, loopholes, roof))
}

/// `[map] hedge`: a kind's name (`HEDGE_KINDS`), or a table with an optional `kind` (default
/// `field`) and any of its fields.
fn hedge_wood(v: &Value, ctx: &str) -> Result<HedgeWood> {
    let kind = |k: &str| HedgeWood::kind(k).ok_or_else(|| Error(format!("{ctx}: kind {k:?}: one of {}", rb_core::terrain::HEDGE_KINDS.join(", "))));
    if let Some(k) = v.as_str() { return kind(k) }
    let t = v.as_table().ok_or_else(|| Error(format!("{ctx}: a kind's name or a table")))?;
    read::only(t, &["kind", "stems_per_m2", "stem_diam_m", "trunks_per_m2", "trunk_diam_m"], ctx)?;
    let mut h = match opt_str(t, "kind", ctx)? { Some(k) => kind(k)?, None => HedgeWood::FIELD };
    for (key, f) in [("stems_per_m2", &mut h.stems_per_m2), ("stem_diam_m", &mut h.stem_diam_m), ("trunks_per_m2", &mut h.trunks_per_m2), ("trunk_diam_m", &mut h.trunk_diam_m)] {
        if let Some(x) = opt_num(t, key, ctx)? {
            if x < 0.0 { return err(format!("{ctx}.{key}: must be >= 0")) }
            *f = x;
        }
    }
    Ok(h)
}

/// A `[[map.vegetation]]` entry: optics (`height_m`, `extinction`, both or neither) and going
/// (`kind` with its defaults, each field overridable; docs/14 §11). One of the two is needed.
fn vegetation_entry(v: &Table, area: Area, vc: &str) -> Result<Vegetation> {
    let optics = match (v.get("height_m").is_some(), v.get("extinction").is_some()) {
        (true, true) => {
            let (h, k) = (num32(v, "height_m", vc)?, num32(v, "extinction", vc)?);
            if h < 0.0 || k < 0.0 { return err(format!("{vc}: height_m and extinction must be >= 0")) }
            Some((h, k))
        }
        (false, false) => None,
        _ => return err(format!("{vc}: height_m and extinction go together")),
    };
    let fields = ["stem_spacing_m", "stem_diam_m", "brush", "ground", "way"];
    let kind = opt_str(v, "kind", vc)?;
    let going = if kind.is_none() && !fields.iter().any(|f| v.get(f).is_some()) { None } else {
        let mut g = match kind {
            Some(k) => Going::kind(k).ok_or_else(|| Error(format!("{vc}.kind: {k:?}: one of {}", rb_core::terrain::GOING_KINDS.join(", "))))?,
            None => Going::OPEN,
        };
        if let Some(x) = opt_num(v, "stem_spacing_m", vc)? { if !(x == 0.0 || (0.3..=100.0).contains(&x)) { return err(format!("{vc}.stem_spacing_m: 0 (none) or 0.3-100 m")) } g.stem_spacing_m = x; }
        if let Some(x) = opt_num(v, "stem_diam_m", vc)? { if !(0.0..=3.0).contains(&x) { return err(format!("{vc}.stem_diam_m: 0-3 m")) } g.stem_diam_m = x; }
        if let Some(x) = opt_num(v, "brush", vc)? { if !(0.0..=1.0).contains(&x) { return err(format!("{vc}.brush: 0-1")) } g.brush = x; }
        if let Some(x) = opt_num(v, "ground", vc)? { if !(0.05..=1.0).contains(&x) { return err(format!("{vc}.ground: 0.05-1")) } g.ground = x; }
        if let Some(w) = opt_str(v, "way", vc)? { g.way = match w { "none" => Way::None, "track" => Way::Track, "road" => Way::Road, _ => return err(format!("{vc}.way: none, track or road")) }; }
        if g.stem_spacing_m > 0.0 && g.stem_diam_m <= 0.0 { return err(format!("{vc}: stems need stem_diam_m > 0")) }
        if g.stem_spacing_m > 0.0 && g.stem_diam_m >= g.stem_spacing_m { return err(format!("{vc}: stem_diam_m must be under stem_spacing_m")) }
        Some(g)
    };
    if optics.is_none() && going.is_none() { return err(format!("{vc}: give height_m and extinction, or a kind (going), or both")) }
    Ok(Vegetation { area, optics, going })
}

/// A cut along a trace with its profile (docs/11 §2.3): `width_m` at the top, `depth_m` of the
/// floor, `parapet_m` of spoil, `fire_step`; each absent key the fire trench's (rb-core
/// `Excavation::trench`, FM 5-15: 1.2 m, 1.5 m, 0.3 m, a fire step). An anti-tank ditch or a
/// sunken road is a cut wider than a hull spans (platform `trench_m`: the hull stops at the
/// lip and its route goes round, docs/33 §8).
fn trench_profile(e: &Table, trace: Vec<V2>, ec: &str) -> Result<Excavation> {
    let d = Excavation::trench(trace.clone());
    let num = |k: &str, lo: f64, hi: f64, def: f64| -> Result<f64> {
        match opt_num(e, k, ec)? {
            None => Ok(def),
            Some(x) if (lo..=hi).contains(&x) => Ok(x),
            Some(x) => err(format!("{ec}.{k}: {x}: metres in [{lo}, {hi}]")),
        }
    };
    let (w, dp, pa) = (num("width_m", 0.3, 30.0, d.width_m)?, num("depth_m", 0.1, 10.0, d.depth_m)?, num("parapet_m", 0.0, 3.0, d.parapet_height_m)?);
    let step = if e.get("fire_step").is_some() { read::boolean(e, "fire_step", ec)? } else { d.has_fire_step };
    if [("width_m", w), ("depth_m", dp), ("parapet_m", pa)].iter().all(|(k, _)| e.get(k).is_none()) && e.get("fire_step").is_none() { return Ok(d) }
    Ok(Excavation::new(d.kind, trace, w, dp, pa, step, 0.0))
}

/// A trench's centre line: `trace = [[x, y], ...]`, or `zigzag = { from, to, legs, swing_m }`
/// (legs of equal length along the x axis, the points swinging `swing_m` either side of the
/// line, the first to the north), and the y given past its ends.
fn trench(c: &Ctx, e: &Table, ec: &str) -> Result<(Vec<V2>, f64)> {
    match (e.get("trace"), e.get("zigzag")) {
        (Some(_), None) => {
            let trace = c.points(e, "trace", ec)?;
            if trace.len() < 2 { return err(format!("{ec}.trace: a trench needs two points or more")) }
            let y = trace[trace.len() - 1].y;
            Ok((trace, y))
        }
        (None, Some(z)) => {
            let zc = format!("{ec}.zigzag");
            let z = z.as_table().ok_or_else(|| Error(format!("{zc}: expected {{ from, to, legs, swing_m }}")))?;
            read::only(z, &["from", "to", "legs", "swing_m"], &zc)?;
            let (a, b) = (c.point_at(z, "from", &zc)?, c.point_at(z, "to", &zc)?);
            if a.y != b.y || b.x <= a.x { return err(format!("{zc}: from and to on one line of y, from west to east")) }
            let legs = read::int(z, "legs", &zc)? as usize;
            if legs == 0 { return err(format!("{zc}.legs: at least 1")) }
            let swing = read::num(z, "swing_m", &zc)?;
            let trace = (0..=legs).map(|k| V2::new(a.x + (b.x - a.x) * k as f64 / legs as f64, a.y + if k % 2 == 0 { swing } else { -swing })).collect();
            Ok((trace, a.y))
        }
        _ => err(format!("{ec}: give trace = [[x, y], ...] or zigzag = {{ from, to, legs, swing_m }}")),
    }
}

const ORDER_KEYS: &[&str] = &["task", "to", "obj", "pos", "target", "at", "facing", "formation", "pace", "fire_at_will", "to_x", "to_y", "at_s", "on_code", "on_line", "on_cue", "via", "cmd", "word", "id", "issued_s"];

/// One order. `timetable`: inside `[[force.timetable]]` (its `at_s` is the step's time, not a
/// trigger of this order).
/// Words of command a superior's order may give the formed bodies under him (`task = "word"`;
/// the names of rb-doctrine `CloseOrder` words and its square drill's).
pub const CLOSE_ORDER_WORDS: &[&str] = &["halt", "forward", "form", "line", "square"];

fn order(c: &Ctx, t: &Table, ctx: &str, formed: bool, from: V2, timetable: bool) -> Result<OrderDef> {
    read::only(t, ORDER_KEYS, ctx)?;
    let task = read::string(t, "task", ctx)?;
    let allowed: &[&str] = match task {
        "move" => &["to", "formation", "pace", "via"],
        "halt" => &[],
        "defend" => &["pos", "facing"],
        "assault" => &["obj", "to_x", "to_y", "via"],
        "support_by_fire" => &["pos", "target"],
        "suppress" => &["target"],
        "withdraw" => &["to", "via"],
        "rally" => &["at"],
        "signal" => &["cmd"],
        "word" => &["word"],
        _ => return err(format!("{ctx}.task: {task:?}: move, halt, defend, assault, support_by_fire, suppress, withdraw, rally, signal or word")),
    };
    let common: &[&str] = if timetable { &["task", "fire_at_will", "at_s"] } else { &["task", "fire_at_will", "at_s", "on_code", "on_line", "on_cue", "id", "issued_s"] };
    if let Some(k) = t.keys().find(|k| !common.contains(k) && !allowed.contains(k)) {
        return err(format!("{ctx}: {k} is not a field of task {task} (its fields: {})", allowed.join(", ")))
    }
    let p = |k: &str| c.point_at(t, k, ctx);
    let td = match task {
        "move" => TaskDef::Fixed(Task::Move { to: p("to")?, formation: crate::org::formation(read::string(t, "formation", ctx)?, &format!("{ctx}.formation"))?, pace: match opt_str(t, "pace", ctx)? { Some(s) => pace(s, &format!("{ctx}.pace"))?, None => Pace::Walk } }),
        "halt" => TaskDef::Fixed(Task::Halt),
        "defend" => {
            let pos = c.opt_point(t, "pos", ctx)?;
            TaskDef::Defend { pos, facing: t.get("facing").map(|_| c.facing_at(t, "facing", pos.unwrap_or(from), ctx)).transpose()? }
        }
        "assault" => match (t.get("obj"), opt_num(t, "to_x", ctx)?, opt_num(t, "to_y", ctx)?) {
            (Some(_), None, None) => TaskDef::Fixed(Task::Assault { obj: p("obj")? }),
            (None, x, y) if x.is_some() || y.is_some() => {
                if !formed { return err(format!("{ctx}: to_x / to_y (each company straight on) are for formed bodies; give obj")) }
                if x.is_some_and(|x| !(0.0..=c.width).contains(&x)) || y.is_some_and(|y| !(0.0..=c.depth).contains(&y)) { return err(format!("{ctx}: to_x / to_y outside the map")) }
                TaskDef::AssaultTo { x, y }
            }
            _ => return err(format!("{ctx}: an assault needs obj = [x, y]{}", if formed { " or one of to_x, to_y" } else { "" })),
        },
        "support_by_fire" => TaskDef::Fixed(Task::SupportByFire { pos: p("pos")?, target: p("target")? }),
        "suppress" => TaskDef::Fixed(Task::Suppress { target: p("target")? }),
        "withdraw" => TaskDef::Fixed(Task::Withdraw { to: p("to")? }),
        "signal" => TaskDef::Fixed(Task::Signal { cmd: command(read::string(t, "cmd", ctx)?, &format!("{ctx}.cmd"))? }),
        "word" => {
            let w = read::string(t, "word", ctx)?;
            let Some(w) = CLOSE_ORDER_WORDS.iter().find(|x| **x == w) else { return err(format!("{ctx}.word: {w:?}: one of {}", CLOSE_ORDER_WORDS.join(", "))) };
            TaskDef::Fixed(Task::Word { word: w })
        }
        _ => TaskDef::Fixed(Task::Rally { at: p("at")? }),
    };
    let trigger = if timetable { TriggerDef::Now } else {
        let line = if t.get("on_line").is_some() { Some(line(c, t, "on_line", ctx)?) } else { None };
        let cue = opt_str(t, "on_cue", ctx)?.map(|n| c.cue(n, &format!("{ctx}.on_cue"))).transpose()?;
        match (opt_num(t, "at_s", ctx)?, opt_str(t, "on_code", ctx)?, line, cue) {
            (None, None, None, None) => TriggerDef::Now,
            (Some(at), None, None, None) => TriggerDef::At(at),
            (None, Some(s), None, None) => TriggerDef::Code(command(s, &format!("{ctx}.on_code"))?),
            (None, None, Some((a, b)), None) => TriggerDef::Line(a, b),
            (None, None, None, Some(k)) => TriggerDef::Cue(k),
            _ => return err(format!("{ctx}: give one of at_s, on_code, on_line, on_cue")),
        }
    };
    if matches!(td, TaskDef::Fixed(Task::Signal { .. })) && trigger == TriggerDef::Now { return err(format!("{ctx}: a signal is given on a trigger (at_s, on_code or on_line)")) }
    if formed && trigger != TriggerDef::Now { return err(format!("{ctx}: a formed body's order takes effect at once (no at_s, on_code)")) }
    let via = if t.get("via").is_some() { c.points(t, "via", ctx)? } else { vec![] };
    if !via.is_empty() && matches!(trigger, TriggerDef::Cue(_) | TriggerDef::Code(_)) { return err(format!("{ctx}.via: not with on_cue or on_code (give the route as a move on the signal, then the task on_line)")) }
    if !via.is_empty() && (formed || timetable) { return err(format!("{ctx}.via: not for {} (a route through named points is a unit's order)", if formed { "a formed body" } else { "a timetable" })) }
    Ok(OrderDef {
        via,
        task: td, fire_at_will: if t.get("fire_at_will").is_some() { read::boolean(t, "fire_at_will", ctx)? } else { true }, trigger,
        id: if timetable { None } else { t.get("id").map(|_| read::int(t, "id", ctx)).transpose()? },
        issued_s: if timetable { None } else { opt_num(t, "issued_s", ctx)? },
    })
}

/// A phase line: two distinct points on the map.
fn line(c: &Ctx, t: &Table, key: &str, ctx: &str) -> Result<(V2, V2)> {
    let pts = c.points(t, key, ctx)?;
    match pts[..] {
        [a, b] if a.dist(b) >= 1.0 => Ok((a, b)),
        _ => err(format!("{ctx}.{key}: a line is two distinct points [[x, y], [x, y]]")),
    }
}

/// When a force or a vehicle comes onto the field (docs/11 §2.7): `arrive_s = T` (seconds after
/// the start, > 0) or `arrive_on = "<cue name>"`; neither: on the field from the start.
fn arrive(c: &Ctx, t: &Table, ctx: &str) -> Result<Option<ArriveDef>> {
    match (opt_num(t, "arrive_s", ctx)?, opt_str(t, "arrive_on", ctx)?) {
        (None, None) => Ok(None),
        (Some(s), None) if s > 0.0 && s.is_finite() => Ok(Some(ArriveDef::At(s))),
        (Some(s), None) => err(format!("{ctx}.arrive_s: {s}: seconds after the start, more than 0 (leave it out for a unit on the field from the start)")),
        (None, Some(n)) => Ok(Some(ArriveDef::Cue(c.cue(n, &format!("{ctx}.arrive_on"))?))),
        (Some(_), Some(_)) => err(format!("{ctx}: give arrive_s or arrive_on, not both (a cue can hold after_s with the rest)")),
    }
}

/// The cues (`[[cue]]`, docs/11 §2.7): a name, unique, and at least one condition.
const CUE_CONDS: &[&str] = &["after_s", "near", "clear", "able_below", "knocked_out", "fired_on", "breached"];
fn cues(c: &Ctx, t: &'static Table) -> Vec<CueDef> {
    let mut v: Vec<CueDef> = vec![];
    for (qc, q) in c.ok(tables(t, "cue", "scenario")).unwrap_or_default() {
        let qc = qc.replacen("scenario.", "", 1);
        let mut known = vec!["name"];
        known.extend_from_slice(CUE_CONDS);
        c.only(q, &known, &qc);
        let r = (|| {
            let name = read::string(q, "name", &qc)?;
            if v.iter().any(|x| x.name == name) { return err(format!("{qc}.name: {name:?}: given to another cue")) }
            let when: Vec<Cond> = q.entries.iter().filter(|(k, _)| CUE_CONDS.contains(&k.as_str())).filter_map(|(k, x)| c.ok(cond(c, k, x, &qc))).collect();
            if when.is_empty() { return err(format!("{qc}: no condition: give one or more of {}", CUE_CONDS.join(", "))) }
            for w in &when {
                if let Cond::Near { at: None, .. } | Cond::Clear { at: None, .. } = w { return err(format!("{qc}: near and clear in a cue need their at (a point or a name of [points])")) }
            }
            Ok(CueDef { name, when })
        })();
        if let Some(x) = c.ok(r) { v.push(x) }
    }
    v
}

/// A unit's orders: `order = { ... }` or `[[orders]]`, and `briefed`.
fn orders(c: &Ctx, t: &Table, ctx: &str, formed: bool, from: V2) -> Result<(Vec<OrderDef>, bool)> {
    let mut v = vec![];
    if let Some(o) = t.get("order") {
        let oc = format!("{ctx}.order");
        let o = o.as_table().ok_or_else(|| Error(format!("{oc}: expected a table {{ task = ... }}")))?;
        if let Some(x) = c.ok(order(c, o, &oc, formed, from, false)) { v.push(x) }
    }
    let list = tables(t, "orders", ctx)?;
    if !v.is_empty() && !list.is_empty() { return err(format!("{ctx}: give order or [[orders]], not both")) }
    for (oc, o) in list { if let Some(x) = c.ok(order(c, o, &oc, formed, from, false)) { v.push(x) } }
    Ok((v, read::opt_bool(t, "briefed", ctx)?))
}

const MAN_KEYS: &[&str] = &["role", "weapon", "spare", "grenades", "at", "on_trench", "facing", "posture", "unless", "only", "jitter_m", "jitter_scale", "foxhole_cover_m", "alert_toward", "squad", "label", "second", "second_spare", "radio", "tools", "readiness"];

fn man(c: &Ctx, t: &'static Table, ctx: &str, facing0: f64) -> Result<ManDef> {
    c.only(t, MAN_KEYS, ctx);
    let at = c.place(t, "at", ctx)?;
    let jitter = match (opt_num(t, "jitter_m", ctx)?, opt_num(t, "jitter_scale", ctx)?) {
        (None, None) => None,
        (Some(sd), k) => Some((sd, k.unwrap_or(1.0))),
        (None, Some(_)) => return err(format!("{ctx}.jitter_scale: give jitter_m too")),
    };
    Ok(ManDef {
        role: crate::org::role(read::string(t, "role", ctx)?, &format!("{ctx}.role"))?,
        weapon: read::string(t, "weapon", ctx)?,
        spare: opt_u32(t, "spare", ctx)?.unwrap_or(0),
        grenades: opt_u32(t, "grenades", ctx)?.unwrap_or(0),
        at,
        facing: Some(match t.get("facing") { Some(_) => c.facing_at(t, "facing", at, ctx)?, None => facing0 }),
        posture: opt_str(t, "posture", ctx)?.map(|s| posture(s, &format!("{ctx}.posture"))).transpose()?,
        unless: opt_str(t, "unless", ctx)?,
        only: opt_str(t, "only", ctx)?,
        jitter,
        foxhole: opt_num(t, "foxhole_cover_m", ctx)?,
        alert_toward: c.opt_point(t, "alert_toward", ctx)?,
        squad: opt_u32(t, "squad", ctx)?.map(|n| n as usize),
        second: opt_str(t, "second", ctx)?.map(|w| Ok::<_, Error>((w, opt_u32(t, "second_spare", ctx)?.unwrap_or(0)))).transpose()?,
        radio: opt_str(t, "radio", ctx)?.map(|n| crate::org::net(n, &format!("{ctx}.radio")).map(|_| n)).transpose()?,
        tools: eng::tools(t, ctx)?,
        readiness: readiness(t, ctx)?,
    })
}

fn men(c: &Ctx, t: &'static Table, ctx: &str, facing0: f64) -> Vec<ManDef> {
    c.ok(tables(t, "man", ctx)).unwrap_or_default().into_iter().filter_map(|(mc, m)| c.ok(man(c, m, &mc, facing0))).collect()
}

/// A written-out unit's body (`name`, `echelon`, `formation`, `interval_m`).
fn custom_body(t: &'static Table, ctx: &str, default_echelon: &str) -> Result<Body> {
    Ok(Body::Custom {
        name: read::string(t, "name", ctx)?,
        echelon: crate::org::echelon(opt_str(t, "echelon", ctx)?.unwrap_or(default_echelon), &format!("{ctx}.echelon"))?,
        formation: crate::org::formation(opt_str(t, "formation", ctx)?.unwrap_or("wedge"), &format!("{ctx}.formation"))?,
        interval_m: opt_num(t, "interval_m", ctx)?.unwrap_or(10.0),
    })
}

fn platoon(t: &Table, ctx: &str, u: &crate::org::OrgUnit, layout: &str) -> Result<Body> {
    let frontage_m = opt_num(t, "frontage_m", ctx)?;
    let fit = layout == "frontage";
    if fit {
        if !matches!(u.squads.formation, Formation::Line | Formation::Skirmish) {
            return err(format!("{ctx}.layout: frontage needs squads in line or skirmish formation"))
        }
        if u.squads.names.is_empty() || !u.squads.place_interval_m.is_finite() || u.squads.place_interval_m <= 0.0 {
            return err(format!("{ctx}.layout: frontage needs one or more squads with positive place_interval_m"))
        }
        if !frontage_m.is_some_and(|x| x.is_finite() && x > 0.0) {
            return err(format!("{ctx}.layout: frontage needs a positive frontage_m"))
        }
    } else if frontage_m.is_none() && matches!(u.squads.spacing, crate::org::Spacing::FrontageShare(_)) {
        return err(format!("{ctx}: table {} spreads its squads over a frontage: give frontage_m", u.id))
    }
    Ok(Body::Platoon { org: u.id, frontage_m, fit })
}

const SUB_KEYS: &[&str] = &["label", "name", "unit", "layout", "frontage_m", "squad_prefix", "echelon", "formation", "interval_m", "at", "facing", "quality", "man", "subunit", "order", "orders", "briefed", "readiness"];

fn subunit(c: &Ctx, t: &'static Table, ctx: &str, at0: V2, facing0: f64) -> Result<SubunitDef> {
    c.only(t, SUB_KEYS, ctx);
    let at = c.opt_point(t, "at", ctx)?.unwrap_or(at0);
    let facing = match t.get("facing") { Some(_) => c.facing_at(t, "facing", at, ctx)?, None => facing0 };
    let body = match opt_str(t, "unit", ctx)? {
        Some(org) => {
            let u = crate::org::unit(c.pack, org).map_err(|e| Error(format!("{ctx}.unit: {e}")))?;
            if t.get("at").is_none() { return err(format!("{ctx}: a table sub-unit needs at")) }
            let layout = opt_str(t, "layout", ctx)?.unwrap_or("platoon");
            if !matches!(layout, "platoon" | "frontage") { return err(format!("{ctx}.layout: expected platoon or frontage")) }
            platoon(t, ctx, &u, layout)?
        }
        None if t.get("layout").is_some() => return err(format!("{ctx}.layout: for organisation tables")),
        None => custom_body(t, ctx, "squad")?,
    };
    let custom = matches!(body, Body::Custom { .. });
    let (orders, briefed) = orders(c, t, ctx, false, at)?;
    Ok(SubunitDef {
        name: if custom { None } else { opt_str(t, "name", ctx)? },
        squad_prefix: opt_str(t, "squad_prefix", ctx)?,
        quality: opt_quality(t, ctx)?,
        men: men(c, t, ctx, facing),
        subunits: c.ok(tables(t, "subunit", ctx)).unwrap_or_default().into_iter().filter_map(|(sc, s)| c.ok(subunit(c, s, &sc, at, facing))).collect(),
        body, at, facing, orders, briefed,
        readiness: readiness(t, ctx)?,
    })
}

const FORCE_KEYS: &[&str] = &["label", "unit", "layout", "frontage_m", "formed", "companies", "per_row", "side", "name", "echelon", "formation", "interval_m", "squad_prefix",
    "at", "facing", "quality", "posture", "squad_formation", "x_min", "x_max", "y_min", "y_max", "order", "orders", "briefed", "timetable", "man", "subunit", "squad",
    "place", "place_on_trench", "place_postures", "commands", "ports", "plan", "under", "load", "readiness", "arrive_s", "arrive_on"];

fn force(c: &Ctx, t: &'static Table, ctx: &str) -> Result<ForceDef> {
    c.only(t, FORCE_KEYS, ctx);
    let at = c.point_at(t, "at", ctx)?;
    let facing = c.facing_at(t, "facing", at, ctx)?;
    let (body, side) = match (opt_str(t, "unit", ctx)?, opt_str(t, "formed", ctx)?) {
        (Some(org), None) => {
            let u = crate::org::unit(c.pack, org).map_err(|e| Error(format!("{ctx}.unit: {e}")))?;
            let body = match opt_str(t, "layout", ctx)?.unwrap_or("platoon") {
                l @ ("platoon" | "frontage") => platoon(t, ctx, &u, l)?,
                "squad_file" => Body::SquadFile { org: u.id },
                l => return err(format!("{ctx}.layout: {l:?}: platoon, frontage or squad_file")),
            };
            for k in ["companies", "per_row", "side", "echelon", "formation", "interval_m"] { if t.get(k).is_some() { return err(format!("{ctx}.{k}: not for organisation tables")) } }
            (body, army_side(c, u.army, ctx)?)
        }
        (None, Some(id)) => {
            let f = crate::formed::formed(c.pack, id).map_err(|e| Error(format!("{ctx}.formed: {e}")))?;
            for k in ["layout", "frontage_m", "squad_formation", "side", "echelon", "formation", "interval_m", "squad_prefix", "man", "subunit", "squad", "place", "commands", "briefed", "orders"] { if t.get(k).is_some() { return err(format!("{ctx}.{k}: not for formed bodies")) } }
            let companies = opt_u32(t, "companies", ctx)?.map(|n| n as usize);
            if companies.is_some_and(|n| n == 0 || n > f.companies.len()) { return err(format!("{ctx}.companies: 1 to {} ({id})", f.companies.len())) }
            let per_row = opt_u32(t, "per_row", ctx)?.map(|n| n as usize);
            if per_row == Some(0) { return err(format!("{ctx}.per_row: at least 1")) }
            (Body::Formed { id: f.id, companies, per_row }, army_side(c, f.army, ctx)?)
        }
        (None, None) => {
            for k in ["layout", "frontage_m", "companies", "per_row", "squad_prefix", "squad", "place"] { if t.get(k).is_some() { return err(format!("{ctx}.{k}: for organisation tables")) } }
            let side = c.side(read::get(t, "side", ctx).map_err(|_| Error(format!("{ctx}: give unit (an organisation table), formed (a formed body), or side and name (a unit written out man by man)")))?, &format!("{ctx}.side"))?;
            (custom_body(t, ctx, "platoon")?, side)
        }
        _ => return err(format!("{ctx}: give one of unit (an organisation table) and formed (a formed body)")),
    };
    let formed = matches!(body, Body::Formed { .. });
    if !formed && t.get("under").is_some() { return err(format!("{ctx}.under: for formed bodies")) }
    let table = matches!(body, Body::Platoon { .. } | Body::SquadFile { .. });
    let (orders, briefed) = orders(c, t, ctx, formed, at)?;
    let mut timetable = vec![];
    for (oc, o) in tables(t, "timetable", ctx)? {
        let Some(at_s) = c.ok(read::num(o, "at_s", &oc)) else { continue };
        if timetable.last().is_some_and(|(t0, _): &(f64, OrderDef)| at_s < *t0) { c.ok::<()>(err(format!("{oc}.at_s: timetable times must not decrease"))); }
        if let Some(x) = c.ok(order(c, o, &oc, formed, at, true)) { timetable.push((at_s, x)) }
    }
    if !orders.is_empty() && !timetable.is_empty() { return err(format!("{ctx}: give orders or a timetable, not both")) }
    if formed && !timetable.is_empty() { return err(format!("{ctx}.timetable: formed bodies take one order")) }
    if formed && orders.len() != 1 { return err(format!("{ctx}: a formed body needs its order (order = {{ task = ... }})")) }
    let mut squad_orders = vec![];
    for (sc, s) in tables(t, "squad", ctx)? {
        c.only(s, &["squad", "order", "orders", "briefed"], &sc);
        if !table { c.ok::<()>(err(format!("{sc}: [[force.squad]] gives orders to a table's squads"))); continue }
        if let Some(x) = c.ok((|| { let (o, b) = self::orders(c, s, &sc, false, at)?; Ok(SquadOrders { squad: read::int(s, "squad", &sc)? as usize, orders: o, briefed: b }) })()) {
            if x.squad == 0 { c.ok::<()>(err(format!("{sc}.squad: squads count from 1"))); } else { squad_orders.push(x) }
        }
    }
    let men = men(c, t, ctx, facing);
    if !table && men.iter().any(|m| m.squad.is_some()) { c.ok::<()>(err(format!("{ctx}.man: squad is for men added to a table's squads"))); }
    let place = match t.get("place") {
        None => vec![],
        Some(_) => {
            let pts = c.points(t, "place", ctx)?;
            match opt_str(t, "place_on_trench", ctx)? {
                None => pts,
                Some(l) => { let tr = c.trench(l, &format!("{ctx}.place_on_trench"))?; pts.into_iter().map(|p| c.check(p.x, tr.y_at(p.x), &format!("{ctx}.place on the trench"))).collect::<Result<_>>()? }
            }
        }
    };
    let place_postures = match t.get("place_postures") { None => vec![], Some(_) => read::array(t, "place_postures", ctx)?.iter().map(|v| posture(v.as_str().unwrap_or("?"), &format!("{ctx}.place_postures"))).collect::<Result<_>>()? };
    let ports = match t.get("ports") {
        None => None,
        Some(v) => {
            let pc = format!("{ctx}.ports");
            let p = v.as_table().ok_or_else(|| Error(format!("{pc}: expected {{ material, y (or x), width_m }}")))?;
            read::only(p, &["material", "x", "y", "width_m"], &pc)?;
            let (x, y) = (opt_num(p, "x", &pc)?, opt_num(p, "y", &pc)?);
            if x.is_some() == y.is_some() { return err(format!("{pc}: give one of x and y (the line of the wall)")) }
            Some(Ports { material: material(read::string(p, "material", &pc)?, &pc)?, x, y, width_m: read::num(p, "width_m", &pc)? })
        }
    };
    let plan_def = match t.get("plan") {
        None => None,
        Some(_) => {
            if !orders.is_empty() || !timetable.is_empty() { return err(format!("{ctx}: a plan gives the force its order (the main effort's objective); give no order or timetable")) }
            Some(plan(c, read::table(t, "plan", ctx)?, &format!("{ctx}.plan"), t)?)
        }
    };
    Ok(ForceDef {
        label: opt_str(t, "label", ctx)?.unwrap_or(""),
        side, at, facing,
        quality: opt_quality(t, ctx)?,
        name: if matches!(body, Body::Custom { .. }) { None } else { opt_str(t, "name", ctx)? },
        squad_prefix: opt_str(t, "squad_prefix", ctx)?,
        posture: opt_str(t, "posture", ctx)?.map(|s| posture(s, &format!("{ctx}.posture"))).transpose()?,
        squad_formation: opt_str(t, "squad_formation", ctx)?.map(|s| crate::org::formation(s, &format!("{ctx}.squad_formation"))).transpose()?,
        limits: [opt_num(t, "x_min", ctx)?, opt_num(t, "x_max", ctx)?, opt_num(t, "y_min", ctx)?, opt_num(t, "y_max", ctx)?],
        men,
        subunits: c.ok(tables(t, "subunit", ctx)).unwrap_or_default().into_iter().filter_map(|(sc, s)| c.ok(subunit(c, s, &sc, at, facing))).collect(),
        place, place_postures, orders, briefed, squad_orders, timetable,
        commands: if t.get("commands").is_some() { read::boolean(t, "commands", ctx)? } else { true },
        plan: plan_def,
        under: opt_str(t, "under", ctx)?,
        approach_load: match opt_str(t, "load", ctx)?.unwrap_or("fighting") { "fighting" => false, "approach" => true, l => return err(format!("{ctx}.load: {l:?}: fighting (stripped for the fight, the default) or approach (the approach-march load on top)")) },
        ports, body,
        readiness: readiness(t, ctx)?,
        arrive: arrive(c, t, ctx)?,
    })
}

/// `[force.plan]` with its `[[force.plan.task]]`s (docs/16 §2); sub-units named by their
/// `name` (or 1-based index), each with at most one part and no orders of its own.
fn plan(c: &Ctx, p: &'static Table, ctx: &str, force: &'static Table) -> Result<PlanDef> {
    read::only(p, &["rally", "briefed", "task"], ctx)?;
    let subs = tables(force, "subunit", ctx)?;
    if subs.is_empty() { return err(format!("{ctx}: a plan is for a force with [[force.subunit]]s")) }
    let mut tasks: Vec<PlanTaskDef> = vec![];
    for (tc, x) in tables(p, "task", ctx)? {
        read::only(x, &["unit", "role", "main_effort", "obj", "pos", "target", "via", "phase_line", "shift", "lift_s"], &tc)?;
        let sub = match read::get(x, "unit", &tc)? {
            Value::Str(n) => subs.iter().position(|(_, s)| s.get("name").and_then(Value::as_str) == Some(n.as_str()))
                .ok_or_else(|| Error(format!("{tc}.unit: no sub-unit named {n:?}")))?,
            v => { let k = read::num_of(v, &format!("{tc}.unit"))?; if k < 1.0 || k.fract() != 0.0 || k as usize > subs.len() { return err(format!("{tc}.unit: 1 to {}", subs.len())) } k as usize - 1 }
        };
        if tasks.iter().any(|t| t.sub == sub) { return err(format!("{tc}.unit: that sub-unit has a part already")) }
        let (st, s) = &subs[sub];
        if s.get("order").is_some() || s.get("orders").is_some() { return err(format!("{st}: its part is in the plan ({tc}); give it no order")) }
        let role = match read::string(x, "role", &tc)? {
            "assault" => PlanRole::Assault,
            "base_of_fire" => PlanRole::BaseOfFire,
            "reserve" => PlanRole::Reserve,
            r => return err(format!("{tc}.role: {r:?}: assault, base_of_fire or reserve")),
        };
        let obj = c.opt_point(x, "obj", &tc)?;
        let fire = match (c.opt_point(x, "pos", &tc)?, c.opt_point(x, "target", &tc)?) {
            (Some(a), Some(b)) => Some((a, b)),
            (None, None) => None,
            _ => return err(format!("{tc}: pos and target go together")),
        };
        let via = if x.get("via").is_some() { c.points(x, "via", &tc)? } else { vec![] };
        let main_effort = read::opt_bool(x, "main_effort", &tc)?;
        let phase_line = if x.get("phase_line").is_some() { Some(line(c, x, "phase_line", &tc)?) } else { None };
        let shift = c.opt_point(x, "shift", &tc)?;
        let lift_s = opt_num(x, "lift_s", &tc)?;
        if phase_line.is_some() && role != PlanRole::Assault { return err(format!("{tc}: phase_line is an assault's")) }
        if (shift.is_some() || lift_s.is_some()) && fire.is_none() { return err(format!("{tc}: shift and lift_s are for a unit firing (pos, target)")) }
        match role {
            PlanRole::Assault if obj.is_none() => return err(format!("{tc}: an assault needs obj")),
            PlanRole::BaseOfFire if fire.is_none() => return err(format!("{tc}: a base of fire needs pos and target")),
            PlanRole::Assault => if fire.is_some() || !via.is_empty() { return err(format!("{tc}: an assault takes obj, main_effort and phase_line only")) },
            PlanRole::BaseOfFire => if obj.is_some() || !via.is_empty() || main_effort { return err(format!("{tc}: a base of fire takes pos, target, shift and lift_s only")) },
            PlanRole::Reserve => if main_effort { return err(format!("{tc}: main_effort is an assault's")) },
        }
        tasks.push(PlanTaskDef { sub, role, main_effort, obj, fire, via, phase_line, shift, lift_s });
    }
    if !tasks.iter().any(|t| t.role == PlanRole::Assault) { return err(format!("{ctx}: no assault ([[{ctx}.task]] role = \"assault\")")) }
    if tasks.iter().filter(|t| t.main_effort).count() > 1 { return err(format!("{ctx}: one main effort")) }
    Ok(PlanDef { tasks, rally: c.opt_point(p, "rally", ctx)?, briefed: read::opt_bool(p, "briefed", ctx)? })
}

impl PlanDef {
    /// The main effort's objective (the force's own order: the point of main effort).
    pub fn main_obj(&self) -> V2 {
        let me = self.tasks.iter().find(|t| t.main_effort).or_else(|| self.tasks.iter().find(|t| t.role == PlanRole::Assault));
        me.and_then(|t| t.obj).unwrap_or(V2::ZERO)
    }
}

fn army_side(c: &Ctx, army: &str, ctx: &str) -> Result<u8> {
    // (an allied army fights on the side of the army it names, `crate::org::Army::side`)
    let army = crate::org::side_army(c.pack, army).unwrap_or(army);
    c.sides.iter().position(|a| *a == army).map(|i| i as u8).ok_or_else(|| Error(format!("{ctx}: army {army} fights on no side (pack.toml sides)")))
}

fn cond(c: &Ctx, key: &str, v: &Value, ctx: &str) -> Result<Cond> {
    let ctx = format!("{ctx}.{key}");
    fn sub<'v>(v: &'v Value, known: &[&str], ctx: &str) -> Result<&'v Table> {
        let t = v.as_table().ok_or_else(|| Error(format!("{ctx}: expected {{ {} }}", known.join(", "))))?;
        read::only(t, known, ctx)?;
        Ok(t)
    }
    let side = |t: &Table| c.side_ref(read::get(t, "side", &ctx)?, &format!("{ctx}.side"));
    let flag = || -> Result<()> { if v.as_bool() == Some(true) { Ok(()) } else { err(format!("{ctx}: write {key} = true")) } };
    Ok(match key {
        "time_up" => { flag()?; Cond::TimeUp }
        "withdrawal_due" => { flag()?; Cond::WithdrawalDue }
        "after_s" => Cond::After(read::num_of(v, &ctx)?),
        "able_below" => {
            let t = sub(v, &["side", "share"], &ctx)?;
            let share = read::num(t, "share", &ctx)?;
            if !(0.0..=1.0).contains(&share) { return err(format!("{ctx}.share: a share in [0, 1]")) }
            Cond::AbleBelow { side: side(t)?, share }
        }
        "near" => {
            let t = sub(v, &["side", "within_m", "at_least", "at"], &ctx)?;
            let at_least = t.get("at_least").map(|_| read::int(t, "at_least", &ctx)).transpose()?.unwrap_or(1) as usize;
            Cond::Near { side: side(t)?, within_m: read::num(t, "within_m", &ctx)?, at_least, at: c.opt_point(t, "at", &ctx)? }
        }
        "clear" => {
            let t = sub(v, &["side", "within_m", "at"], &ctx)?;
            Cond::Clear { side: side(t)?, within_m: read::num(t, "within_m", &ctx)?, at: c.opt_point(t, "at", &ctx)? }
        }
        "vehicles_near" | "vehicles_clear" => {
            let (keys, default_min, at_most) = if key == "vehicles_clear" {
                (&["side", "within_m"][..], 0, 0)
            } else {
                (&["side", "within_m", "at_least"][..], 1, usize::MAX)
            };
            let t = sub(v, keys, &ctx)?;
            let within_m = read::num(t, "within_m", &ctx)?;
            if !(within_m.is_finite() && within_m > 0.0) {
                return err(format!("{ctx}.within_m: expected a positive radius"));
            }
            let at_least = match t.get("at_least") {
                Some(_) => usize::try_from(read::int(t, "at_least", &ctx)?).ok().filter(|&n| n > 0)
                    .ok_or_else(|| Error(format!("{ctx}.at_least: expected a positive count")))?,
                None => default_min,
            };
            Cond::VehiclesNear { side: side(t)?, within_m, at_least, at_most }
        }
        "knocked_out" => {
            let t = sub(v, &["side", "at_least"], &ctx)?;
            Cond::KnockedOut { side: side(t)?, at_least: read::int(t, "at_least", &ctx)? as usize }
        }
        "fired_on" | "breached" => {
            let t = sub(v, if key == "fired_on" { &["side", "at", "within_m"][..] } else { &["at", "within_m"][..] }, &ctx)?;
            let within_m = read::num(t, "within_m", &ctx)?;
            if !(within_m.is_finite() && within_m > 0.0) { return err(format!("{ctx}.within_m: expected a positive radius")) }
            let at = c.opt_point(t, "at", &ctx)?.ok_or_else(|| Error(format!("{ctx}.at: give the place (a point or a name of [points])")))?;
            if key == "fired_on" { Cond::FiredOn { side: side(t)?, at, within_m } } else { Cond::Breached { at, within_m } }
        }
        "at_rest" => {
            let t = sub(v, &["side", "after_s"], &ctx)?;
            Cond::AtRest { side: side(t)?, after_s: opt_num(t, "after_s", &ctx)?.unwrap_or(0.0) }
        }
        _ => unreachable!(),
    })
}

const CONDS: &[&str] = &["time_up", "after_s", "able_below", "near", "clear", "vehicles_near", "vehicles_clear", "withdrawal_due", "at_rest", "knocked_out"];

fn outcome(c: &Ctx, t: &'static Table) -> Result<OutcomeDef> {
    let ctx = "outcome";
    c.only(t, &["kind", "attacker", "objective", "end", "run_on_s"], ctx);
    let run_on = |e: &Table, ec: &str| -> Result<Option<f64>> {
        match opt_num(e, "run_on_s", ec)? {
            Some(x) if !(0.0..=86_400.0).contains(&x) => err(format!("{ec}.run_on_s: {x}: seconds the run goes on after the rule is met, in [0, 86400]")),
            x => Ok(x),
        }
    };
    let run_on_s = c.ok(run_on(t, ctx)).flatten().unwrap_or(0.0);
    let kind = read::string(t, "kind", ctx)?;
    let kind = KINDS.iter().find(|k| **k == kind).copied().ok_or_else(|| Error(format!("outcome.kind: {kind:?}: one of {}", KINDS.join(", "))));
    let kind = c.ok(kind);
    let mut ends = vec![];
    for (ec, e) in c.ok(tables(t, "end", ctx)).unwrap_or_default() {
        let mut known = vec!["label", "result", "run_on_s"];
        known.extend_from_slice(CONDS);
        c.only(e, &known, &ec);
        let r = (|| {
            let result = read::string(e, "result", &ec)?;
            let result = RESULTS.iter().find(|r| **r == result).copied().ok_or_else(|| Error(format!("{ec}.result: {result:?}: one of {}", RESULTS.join(", "))))?;
            let when = e.entries.iter().filter(|(k, _)| CONDS.contains(&k.as_str())).filter_map(|(k, v)| c.ok(cond(c, k, v, &ec))).collect::<Vec<_>>();
            let own = run_on(e, &ec)?;
            let timed = when.contains(&Cond::TimeUp);
            if timed && own.is_some_and(|x| x > 0.0) { return err(format!("{ec}.run_on_s: a rule with time_up cannot run on (the time limit ends the run)")) }
            let run_on_s = if timed { 0.0 } else { own.unwrap_or(run_on_s) };
            Ok(End { label: opt_str(e, "label", &ec)?.unwrap_or(""), result, when, run_on_s })
        })();
        if let Some(x) = c.ok(r) { ends.push(x) }
    }
    if !ends.is_empty() && !ends.iter().any(|e| e.when == [Cond::TimeUp]) {
        c.ok::<()>(err("outcome.end: no entry ends the run at the time limit; add one with only time_up = true (e.g. result = \"time_limit\")"));
    }
    let attacker = c.ok(c.side(read::get(t, "attacker", ctx)?, "outcome.attacker"));
    let objective = c.ok(c.point_at(t, "objective", ctx));
    match (kind, attacker, objective) {
        (Some(kind), Some(attacker), Some(objective)) => Ok(OutcomeDef { kind, attacker, objective, ends, run_on_s }),
        _ => err(""),
    }
}

fn enemy_estimates(c: &Ctx, t: &Table) -> Vec<EnemyEstimateDef> {
    let mut estimates = Vec::<EnemyEstimateDef>::new();
    for (path, row) in c.ok(tables(t, "enemy_estimate", "scenario")).unwrap_or_default() {
        let ctx = path.trim_start_matches("scenario.");
        c.only(row, &["side", "bearing_deg", "kind", "confidence", "audience"], ctx);
        let parse = || {
            let side = c.side(read::get(row, "side", ctx)?, &format!("{ctx}.side"))?;
            if estimates.iter().any(|e| e.side == side) {
                return err(format!("{ctx}.side: duplicate estimate for {}", c.sides[side as usize]))
            }
            // Same axes as facing, but only a fixed number of degrees. A point
            // or a "toward" expression would give each observer a different ray.
            let degrees = read::num(row, "bearing_deg", ctx)?;
            if !(-360.0..=360.0).contains(&degrees) {
                return err(format!("{ctx}.bearing_deg: expected degrees in [-360, 360], counter-clockwise from +x"))
            }
            let kind = match read::string(row, "kind", ctx)? {
                "resistance" => ExpectedEnemy::Resistance,
                "infantry" => ExpectedEnemy::Infantry,
                "armour" => ExpectedEnemy::Armour,
                _ => return err(format!("{ctx}.kind: expected resistance, infantry or armour")),
            };
            // Relative weights for attention, not measured probabilities.
            let confidence = match read::string(row, "confidence", ctx)? {
                "possible" => 0.38,
                "likely" => 0.62,
                _ => return err(format!("{ctx}.confidence: expected possible or likely")),
            };
            let leaders_only = match opt_str(row, "audience", ctx)?.unwrap_or("everyone") {
                "everyone" => false,
                "leadership" => true,
                _ => return err(format!("{ctx}.audience: expected everyone or leadership")),
            };
            let expectation = EnemyExpectation::briefing(degrees.to_radians(), kind, confidence);
            Ok(EnemyEstimateDef { side, leaders_only, expectation })
        };
        if let Some(estimate) = c.ok(parse()) { estimates.push(estimate); }
    }
    estimates
}

fn platforms(c: &Ctx, t: &'static Table) -> Vec<PlatformDef> {
    c.ok(tables(t, "platform", "scenario")).unwrap_or_default().into_iter().filter_map(|(pc, p)| {
        let pc = pc.replacen("scenario.", "", 1);
        c.only(p, &["label", "type", "side", "at", "facing", "name", "quality", "crew", "hatch_open", "crew_weapon", "target", "phone", "limbered", "dug_in", "camouflaged", "order", "orders", "timetable", "arrive_s", "arrive_on"], &pc);
        c.ok((|| {
            let at = c.point_at(p, "at", &pc)?;
            let facing = c.facing_at(p, "facing", at, &pc)?;
            let (orders, _) = orders(c, p, &pc, false, at)?;
            let mut timetable = vec![];
            for (oc, o) in tables(p, "timetable", &pc)? {
                let at_s = read::num(o, "at_s", &oc)?;
                if timetable.last().is_some_and(|(t0, _): &(f64, OrderDef)| at_s < *t0) { return err(format!("{oc}.at_s: timetable times must not decrease")) }
                timetable.push((at_s, order(c, o, &oc, false, at, true)?));
            }
            if !orders.is_empty() && !timetable.is_empty() { return err(format!("{pc}: give orders or a timetable, not both")) }
            Ok(PlatformDef {
                label: opt_str(p, "label", &pc)?.unwrap_or(""),
                ty: read::string(p, "type", &pc)?,
                side: c.side(read::get(p, "side", &pc)?, &format!("{pc}.side"))?,
                at, facing,
                name: opt_str(p, "name", &pc)?,
                quality: opt_quality(p, &pc)?,
                crew: opt_u32(p, "crew", &pc)?,
                hatch_open: read::opt_bool(p, "hatch_open", &pc)?,
                crew_weapon: opt_str(p, "crew_weapon", &pc)?,
                target: read::opt_bool(p, "target", &pc)?,
                phone: read::opt_bool(p, "phone", &pc)?,
                limbered: read::opt_bool(p, "limbered", &pc)?,
                dug_in: read::opt_bool(p, "dug_in", &pc)?,
                camouflaged: read::opt_bool(p, "camouflaged", &pc)?,
                orders, timetable,
                arrive: arrive(c, p, &pc)?,
            })
        })())
    }).collect()
}

fn fires(c: &Ctx, t: &'static Table) -> Vec<FireDef> {
    c.ok(tables(t, "fire", "scenario")).unwrap_or_default().into_iter().filter_map(|(fc, f)| {
        let fc = fc.replacen("scenario.", "", 1);
        c.only(f, &["label", "by", "munition", "from", "to", "start_s", "end_s", "rounds_per_min", "sd_along_m", "sd_across_m"], &fc);
        c.ok((|| Ok(FireDef {
            by: c.force_ref(read::get(f, "by", &fc)?, &format!("{fc}.by"))?,
            munition: read::string(f, "munition", &fc)?,
            a: c.point_at(f, "from", &fc)?, b: c.point_at(f, "to", &fc)?,
            start_s: read::num(f, "start_s", &fc)?, end_s: read::num(f, "end_s", &fc)?,
            rounds_per_min: read::num(f, "rounds_per_min", &fc)?,
            sd_along_m: read::num(f, "sd_along_m", &fc)?, sd_across_m: read::num(f, "sd_across_m", &fc)?,
        }))())
    }).collect()
}

fn smoke(c: &Ctx, t: &'static Table) -> Vec<SmokeDef> {
    c.ok(tables(t, "smoke", "scenario")).unwrap_or_default().into_iter().filter_map(|(sc, s)| {
        let sc = sc.replacen("scenario.", "", 1);
        c.only(s, &["label", "kind", "at", "sigma_m", "height_m", "centre_depth", "born_s", "emit_until_s"], &sc);
        c.ok((|| Ok(SmokeDef {
            kind: match read::string(s, "kind", &sc)? { "hc" => SmokeKind::Hc, "wp" => SmokeKind::Wp, "nb39" => SmokeKind::Nb39, k => return err(format!("{sc}.kind: {k:?}: hc, wp or nb39")) },
            at: c.point_at(s, "at", &sc)?, sigma_m: read::num(s, "sigma_m", &sc)?, height_m: read::num(s, "height_m", &sc)?, centre_depth: read::num(s, "centre_depth", &sc)?,
            born_s: opt_num(s, "born_s", &sc)?.unwrap_or(0.0), emit_until_s: read::num(s, "emit_until_s", &sc)?,
        }))())
    }).collect()
}

fn flares(c: &Ctx, t: &'static Table) -> Vec<FlareDef> {
    c.ok(tables(t, "flare", "scenario")).unwrap_or_default().into_iter().filter_map(|(fc, f)| {
        let fc = fc.replacen("scenario.", "", 1);
        c.only(f, &["label", "by", "at", "from_s", "until_s", "radius_m", "level"], &fc);
        c.ok((|| Ok(FlareDef {
            by: c.force_ref(read::get(f, "by", &fc)?, &format!("{fc}.by"))?, at: c.point_at(f, "at", &fc)?,
            from_s: read::num(f, "from_s", &fc)?, until_s: read::num(f, "until_s", &fc)?, radius_m: read::num(f, "radius_m", &fc)?, level: read::num(f, "level", &fc)?,
        }))())
    }).collect()
}

/// Parse and check the scenario file `path` of `pack` (its table `t`). An error holds every
/// problem found, one per line.
pub fn parse(pack: &'static Pack, path: &'static str, t: &'static Table) -> Result<ScenarioDef> {
    let ctx = "scenario";
    let sides: Vec<&'static str> = crate::org::sides(pack)?.iter().map(|a| a.id).collect();
    let mut c = Ctx { pack, width: 0.0, depth: 0.0, sides: &sides, points: vec![], trenches: vec![], labels: vec![], cues: vec![], errs: RefCell::new(vec![]) };
    c.only(t, &["name", "order", "status", "initial_positions", "enemy_estimate", "side_names", "title", "subtitle", "section", "group", "biome", "summary", "look_for", "gallery", "wind", "blank_fire", "light", "light_change", "weather", "sun", "ambient_db", "points", "map", "force", "fire", "smoke", "flare", "platform", "outcome", "minefield", "crossing", "casualty_transfer", "cue", "course", "site", "battalion_relief"], ctx);
    // The gallery reads this copy from the source table.
    let _ = c.ok(opt_str(t, "look_for", ctx));
    c.ok(site::validate(t));
    let r = parse_in(&mut c, path, t);
    let mut errs = c.errs.into_inner();
    match r {
        Ok(d) if errs.is_empty() => Ok(d),
        Ok(_) => Err(Error(errs.join("\n"))),
        Err(e) => { if !e.0.is_empty() { errs.push(e.0) } Err(Error(errs.join("\n"))) }
    }
}

/// The scenario name when its header does not specify one.
pub fn file_stem(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path).trim_end_matches(".toml")
}

fn parse_in(c: &mut Ctx, path: &'static str, t: &'static Table) -> Result<ScenarioDef> {
    let ctx = "scenario";
    let name = c.ok(opt_str(t, "name", ctx)).flatten().unwrap_or_else(|| file_stem(path));
    if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') { c.ok::<()>(err(format!("name {name:?}: letters, digits, - and _ only"))); }
    let mt = read::table(t, "map", ctx)?;
    (c.width, c.depth) = read::pair(read::get(mt, "size_m", "map")?, "map.size_m")?;
    if let Some(p) = t.get("points") {
        match p.as_table() {
            None => { c.ok::<()>(err("points: expected a table of name = [x, y]")); }
            Some(p) => for (k, v) in &p.entries { if let Some(x) = c.ok(c.point(v, &format!("points.{k}"))) { c.points.push((k.as_str(), x)) } },
        }
    }
    let map = map(c, mt)?;
    let section = c.ok(read::string(t, "section", ctx).and_then(|s| SECTIONS.iter().find(|x| **x == s).copied().ok_or_else(|| Error(format!("section {s:?}: one of {}", SECTIONS.join(", "))))));
    let side_names = t.get("side_names").map(|v| {
        let labels = v.as_array().filter(|v| v.len() == c.sides.len())
            .ok_or_else(|| Error(format!("side_names: expected one label for each side ({})", c.sides.join(", "))))?;
        labels.iter().map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty())
            .ok_or_else(|| Error("side_names: expected nonempty text".into()))).collect::<Result<Vec<_>>>()
    }).transpose()?;
    let initial_positions = c.ok(match opt_str(t, "initial_positions", ctx)?.unwrap_or("organization") {
        "organization" => Ok(InitialPositions::Organization),
        "unit" => Ok(InitialPositions::Unit),
        "none" => Ok(InitialPositions::None),
        s => err(format!("initial_positions {s:?}: expected organization, unit or none")),
    }).unwrap_or_default();
    let ready = c.ok(match opt_str(t, "status", ctx)?.unwrap_or("ready") { "ready" => Ok(true), "wip" => Ok(false), s => err(format!("status {s:?}: ready or wip")) }).unwrap_or(true);
    let (mut gl, mut gh, mut gs) = (None, None, None);
    if let Some(g) = t.get("gallery") {
        if let Some(g) = c.ok(g.as_table().ok_or_else(|| Error("gallery: expected a table".into()))) {
            c.only(g, &["limit_s", "hz", "seeds"], "gallery");
            (gl, gh, gs) = (c.ok(opt_num(g, "limit_s", "gallery")).flatten(), c.ok(opt_u32(g, "hz", "gallery")).flatten(), c.ok(opt_u32(g, "seeds", "gallery")).flatten());
        }
    }
    let enemy_estimates = enemy_estimates(c, t);
    let cues = cues(c, t);
    c.cues = cues.iter().map(|q| q.name).collect();
    let ftabs = tables(t, "force", ctx)?;
    c.labels = ftabs.iter().map(|(_, f)| f.get("label").and_then(Value::as_str).unwrap_or("")).collect();
    let n_forces = ftabs.len();
    let forces: Vec<ForceDef> = ftabs.into_iter().filter_map(|(fc, f)| c.ok(force(c, f, &fc.replacen("scenario.", "", 1)))).collect();
    // A battle of vehicles alone (docs/24: the Valley of Tears) has platforms and no force.
    if n_forces == 0 && t.get("platform").is_none() { c.ok::<()>(err("no [[force]] or [[platform]]")); }
    let light_of = |v: &Value, ctx: &str| -> Result<LightDef> { match v {
        Value::Str(s) => LIGHTS.iter().find(|l| **l == s.as_str()).map(|l| LightDef::Named(*l)).ok_or_else(|| Error(format!("{ctx} {s:?}: {} or a level (fraction of daylight)", LIGHTS.join(", ")))),
        v => read::num_of(v, ctx).and_then(|x| if (0.0..=1.0).contains(&x) { Ok(LightDef::Level(x)) } else { err(format!("{ctx}: a level in [0, 1]")) }),
    } };
    let light = t.get("light").and_then(|v| c.ok(light_of(v, "light")));
    let light_change = t.get("light_change").and_then(|v| c.ok(v.as_table().ok_or_else(|| Error("light_change: expected a table".into())))).and_then(|lc| {
        c.only(lc, &["to", "from_s", "to_s"], "light_change");
        let to = c.ok(read::get(lc, "to", "light_change").and_then(|v| light_of(v, "light_change.to")))?;
        let from_s = c.ok(read::num(lc, "from_s", "light_change"))?;
        let to_s = c.ok(read::num(lc, "to_s", "light_change").and_then(|x| if x >= from_s { Ok(x) } else { err("light_change.to_s: not before from_s") }))?;
        Some(LightChangeDef { to, from_s, to_s })
    });
    let weather = t.get("weather").and_then(|v| c.ok(v.as_table().ok_or_else(|| Error("weather: expected a table".into())))).and_then(|wt| {
        c.only(wt, &["rain_mm_h", "ground", "visibility_m", "obscurant", "sgr"], "weather");
        let vis = c.ok(opt_num(wt, "visibility_m", "weather").and_then(|x| match x { Some(v) if !(10.0..=100_000.0).contains(&v) => err(format!("weather.visibility_m: {v}: metres in [10, 100000] (Koschmieder: the range a black object on the horizon is just seen at; leave it out for clear air)")), x => Ok(x.unwrap_or(0.0)) }))?;
        let obscurant = c.ok(match opt_str(wt, "obscurant", "weather") {
            Ok(Some(_)) if vis <= 0.0 => err("weather.obscurant: only with visibility_m"),
            Ok(Some(o)) => OBSCURANTS.iter().position(|x| *x == o).map(|i| i as u8).ok_or_else(|| Error(format!("weather.obscurant {o:?}: one of {}", OBSCURANTS.join(", ")))),
            // Fog is a visibility under 1 km in suspended droplets, mist or haze above it (WMO,
            // International Meteorological Vocabulary; grade B).
            Ok(None) => Ok(if vis > 0.0 && vis < FOG_BELOW_M { 1 } else { 0 }),
            Err(e) => Err(e),
        })?;
        let sgr = c.ok(opt_num(wt, "sgr", "weather").and_then(|x| match x { Some(v) if !(0.5..=50.0).contains(&v) => err(format!("weather.sgr: {v}: the sky-to-ground ratio, 0.5-50 (V&J 2004 Table 8.1: desert 1.4 clear, 7 overcast; forest 5 / 25; typical 3)")), x => Ok(x.unwrap_or(0.0)) }))?;
        let rain_mm_h = c.ok(opt_num(wt, "rain_mm_h", "weather").and_then(|x| if x.unwrap_or(0.0) >= 0.0 { Ok(x.unwrap_or(0.0)) } else { err("weather.rain_mm_h: not negative") }))?;
        let ground = c.ok(opt_str(wt, "ground", "weather").and_then(|g| { let g = g.unwrap_or("normal"); GROUNDS.iter().find(|x| **x == g).copied().ok_or_else(|| Error(format!("weather.ground {g:?}: one of {}", GROUNDS.join(", ")))) }))?;
        Some(WeatherDef { rain_mm_h, ground, visibility_m: vis, obscurant, sgr })
    });
    let sun = t.get("sun").and_then(|v| c.ok(v.as_table().ok_or_else(|| Error("sun: expected a table".into())).and_then(sun_def)));
    let fires = fires(c, t);
    let smoke = smoke(c, t);
    let flares = flares(c, t);
    let platforms = platforms(c, t);
    let eng = eng::parse(c, t);
    let outcome = c.ok(read::table(t, "outcome", ctx).and_then(|o| outcome(c, o)));
    let order = c.ok(read::int(t, "order", ctx).and_then(|v| u32::try_from(v).map_err(|_| Error("order: too large".into()))));
    let title = c.ok(read::string(t, "title", ctx));
    let summary = c.ok(read::string(t, "summary", ctx));
    let wind = c.ok(t.get("wind").map(|v| read::pair(v, "wind").map(|(x, y)| V2::new(x, y))).transpose()).flatten();
    let blank_fire = c.ok(read::opt_bool(t, "blank_fire", ctx)).unwrap_or(false);
    let ambient_db = c.ok(opt_num(t, "ambient_db", ctx)).flatten();
    let (Some(section), Some(outcome), Some(order), Some(title), Some(summary)) = (section, outcome, order, title, summary) else { return err("") };
    if forces.len() != n_forces { return err("") }
    let casualty_transfer = if t.get("casualty_transfer").is_some() {
        let key = "casualty_transfer";
        let transfer = read::table(t, key, ctx)?;
        read::only(transfer, &["bearer", "assistant", "patient", "litter_kg", "pickup_at_s", "airlift"], key)?;
        let role = |field| crate::org::role(read::string(transfer, field, key)?, &format!("{key}.{field}"));
        let bearer = role("bearer")?;
        let patient = role("patient")?;
        let assistant = transfer.get("assistant").map(|_| role("assistant")).transpose()?;
        let litter_kg = opt_num(transfer, "litter_kg", key)?.unwrap_or(0.0);
        if !litter_kg.is_finite() || litter_kg < 0.0 || (litter_kg > 0.0 && assistant.is_none()) {
            return err("casualty_transfer.litter_kg: expected nonnegative mass and an assistant for a litter");
        }
        if section != "drill" || outcome.kind != "exercise" {
            return err("casualty_transfer: expected a drill with an exercise outcome");
        }
        if !outcome.ends.is_empty() && !outcome.ends.iter().any(|e|
            e.when == [Cond::TimeUp] && e.result != "attacker_took_objective")
        {
            return err("casualty_transfer: a time_up rule must end the drill even if delivery fails");
        }
        let roles = forces.iter().filter(|f| f.side == outcome.attacker && matches!(f.body, Body::Custom { .. }))
            .flat_map(|f| &f.men);
        let available = |role| {
            let mut matching = roles.clone().filter(|m| m.role == role);
            matching.next().is_some_and(|m| m.only.is_none() && m.unless.is_none()) && matching.next().is_none()
        };
        if bearer == patient || !available(bearer) || !available(patient) {
            return err("casualty_transfer: assign distinct billets to two unambiguous, unconditional exercise participants");
        }
        if assistant.is_some_and(|a| a == bearer || a == patient || !available(a)) {
            return err("casualty_transfer.assistant: expected one distinct unconditional participant");
        }
        let pickup_at_s = opt_num(transfer, "pickup_at_s", key)?.unwrap_or(0.0);
        if !pickup_at_s.is_finite() || pickup_at_s < 0.0 {
            return err("casualty_transfer.pickup_at_s: expected a nonnegative time in seconds");
        }
        let airlift = if transfer.get("airlift").is_some() {
            let ctx = "casualty_transfer.airlift";
            if litter_kg == 0.0 {
                return err("casualty_transfer.airlift: requires two bearers and a litter");
            }
            let a = read::table(transfer, "airlift", key)?;
            read::only(a, &["request_s", "travel_s", "load_s", "delay_s", "delay_probability", "cancel_probability", "turnaround_s"], ctx)?;
            let nonnegative = |name: &str| -> Result<f64> {
                let v = read::num(a, name, ctx)?;
                if v.is_finite() && v >= 0.0 { Ok(v) } else { err(format!("{ctx}.{name}: expected a finite nonnegative number")) }
            };
            let flight = AirliftDef {
                request_s: nonnegative("request_s")?, travel_s: nonnegative("travel_s")?,
                load_s: nonnegative("load_s")?, delay_s: nonnegative("delay_s")?,
                delay_probability: nonnegative("delay_probability")?, cancel_probability: nonnegative("cancel_probability")?,
                turnaround_s: nonnegative("turnaround_s")?,
            };
            if flight.travel_s == 0.0 || flight.load_s == 0.0 || flight.delay_s == 0.0 {
                return err("casualty_transfer.airlift: travel_s, load_s and delay_s must be positive");
            }
            if flight.delay_probability + flight.cancel_probability > 1.0 {
                return err("casualty_transfer.airlift: delay and cancellation probabilities must sum to at most one");
            }
            Some(flight)
        } else { None };
        Some(CasualtyTransfer { bearer, assistant, litter_kg, patient, pickup_at_s, airlift })
    } else { None };
    let course = opt_str(t, "course", ctx)?.map(|key| {
        let kind = match key {
            "shuttle" => Course::Shuttle, "pack" => Course::Pack,
            "relay" => Course::Relay, "dispatch" => Course::Dispatch,
            _ => return err("course: expected shuttle, pack, relay or dispatch"),
        };
        let joint = kind == Course::Dispatch;
        if section != "drill" || outcome.kind != "exercise" || !platforms.is_empty() || !fires.is_empty()
            || !cues.is_empty() || !eng.minefields.is_empty() || forces.len() != 2
            || !outcome.ends.iter().any(|e| e.result == "attacker_took_objective")
            || joint != casualty_transfer.is_some() || (joint && casualty_transfer.and_then(|x| x.airlift).is_none())
            || !outcome.ends.iter().any(|e| e.when == [Cond::TimeUp] && e.result == "time_limit")
        {
            return err("course: expected two drill teams, exercise end rules with a time limit and an airlift only for dispatch");
        }
        for (i, f) in forces.iter().enumerate() {
            let count = if joint && i == 0 { 3 } else { kind.runners() };
            if !matches!(f.body, Body::Custom { .. }) || f.side != outcome.attacker || f.arrive.is_some()
                || f.men.len() != count || !f.subunits.is_empty() || !f.place.is_empty()
                || f.men.iter().any(|m| m.only.is_some() || m.unless.is_some() || m.jitter.is_some()) {
                return err(format!("course: team {} requires {count} fixed, unconditional participants", i+1));
            }
            if joint && i == 0 {
                let c = casualty_transfer.unwrap();
                if c.litter_kg <= 0.0 || !f.men.iter().all(|m| m.role == c.patient || m.role == c.bearer || Some(m.role) == c.assistant) {
                    return err("course: the first dispatch team must carry the practice litter");
                }
                continue;
            }
            let step = kind.length_m();
            let start = f.men[0].at;
            if (start.y + step * count as f64 - outcome.objective.y).abs() > 0.001 ||
                f.men.iter().enumerate().any(|(j, m)| {
                    // Stand side by side to pass the card. Each runner keeps their own x.
                    let offset = V2::new(if j % 2 == 1 { 0.9 } else { 0.0 }, step * j as f64);
                    !m.at.dist_le(start + offset, 0.001)
                }) {
                return err(format!("course: team {} requires {step} m lengths north to the objective row and a 0.9 m offset east for the second runner", i+1));
            }
        }
        if !joint && forces[0].men[0].at.dist_le(forces[1].men[0].at, 3.0) {
            return err("course: provide separate lanes");
        }
        Ok(kind)
    }).transpose()?;
    let battalion_relief = if t.get("battalion_relief").is_some() {
        let tab = read::table(t, "battalion_relief", ctx)?;
        let exercise = section == "drill" && outcome.kind == "exercise" && blank_fire &&
            outcome.ends.iter().any(|e| e.when == [Cond::TimeUp] && e.result == "time_limit");
        let engagement = section == "battle" && outcome.kind == "attack" && !blank_fire;
        if course.is_some() || !(exercise || engagement) {
            return err("battalion_relief: expected a timed blank-fire drill or a battle with an ammunition relay");
        }
        Some(relief::parse(c, tab, &forces, &outcome, engagement, casualty_transfer)?)
    } else { None };
    Ok(ScenarioDef {
        course, battalion_relief, path, name, order, ready, initial_positions, enemy_estimates, side_names, title,
        subtitle: c.ok(opt_str(t, "subtitle", ctx)).flatten().unwrap_or(""),
        section,
        group: c.ok(opt_str(t, "group", ctx)).flatten().unwrap_or(""),
        biome: c.ok(opt_str(t, "biome", ctx)).flatten(),
        summary,
        gallery_limit_s: gl, gallery_hz: gh, gallery_seeds: gs,
        map, wind, blank_fire, light, ambient_db, light_change, weather, sun, forces, cues, fires, smoke, flares, platforms, casualty_transfer, outcome, eng,
    })
}

/// Every scenario file of a pack, parsed: the scenario or the error, each of its lines
/// prefixed with the file's path.
pub fn all(pack: &'static Pack) -> Vec<Result<ScenarioDef>> {
    pack.scenarios.iter().map(|(p, t)| parse(pack, p, t).map_err(|e| Error(e.0.lines().map(|l| format!("{p}: {l}")).collect::<Vec<_>>().join("\n")))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fitting_a_frontage_requires_a_width_and_line_squads() {
        let pack = crate::builtin("1944").unwrap();
        let src = include_str!("../../../data/eras/1944/scenarios/lanzerath.toml");
        for (old, new, problem) in [
            ("frontage_m = 140", "frontage_m = 0", "positive frontage_m"),
            ("frontage_m = 140", "", "positive frontage_m"),
            ("unit = \"german_platoon\"", "unit = \"us_platoon\"", "line or skirmish"),
            ("layout = \"frontage\"", "layout = \"squad_file\"", "expected platoon or frontage"),
        ] {
            let table = Box::leak(Box::new(crate::toml::parse(&src.replacen(old, new, 1)).unwrap()));
            let e = parse(pack, "scenarios/test.toml", table).unwrap_err().0;
            assert!(e.contains(problem), "{e}");
        }
    }

    #[test]
    fn course_requires_fixed_separate_lanes_and_an_end_rule() {
        let pack = crate::builtin("1944").unwrap();
        let src = include_str!("../../../data/eras/1944/scenarios/drill-ground-relay.toml");
        for (old, new) in [
            ("relay", "unknown"), ("[22.9, 28]", "[22, 28]"), ("[22", "[32"),
            ("role = \"Medic\"", "role = \"Medic\"\nunless = \"absent\""),
            ("attacker_took_objective", "time_limit"),
        ] {
            let table = Box::leak(Box::new(crate::toml::parse(&src.replace(old, new)).unwrap()));
            let e = parse(pack, "scenarios/test.toml", table).unwrap_err().0;
            assert!(e.contains("course"), "{e}");
        }
    }

    #[test]
    fn practice_airlift_input_is_checked() {
        let pack = crate::builtin("1944").unwrap();
        let src = include_str!("../../../data/eras/1944/scenarios/drill-airlift.toml");
        for (old, new) in [
            ("load_s = 6", "load_s = 0"),
            ("delay_probability = 0.35", "delay_probability = 0.9"),
            ("travel_s = 5", "travel_s = -1"),
            ("litter_kg = 6.8", "litter_kg = 0"),
            ("load_s = 6", "load_s = 6\nloads = 3"),
        ] {
            let table = Box::leak(Box::new(crate::toml::parse(&src.replace(old, new)).unwrap()));
            let e = parse(pack, "scenarios/test.toml", table).unwrap_err().0;
            assert!(e.contains("airlift"), "{e}");
        }
    }

    #[test]
    fn zigzag_and_trench_y() {
        let tr = TrenchLine { label: "t".into(), trace: (0..=30).map(|k| V2::new(122.0 + (420.0 - 122.0) * k as f64 / 30.0, 296.2 + if k % 2 == 0 { 1.0 } else { -1.0 })).collect(), past_end_y: 296.2 };
        assert_eq!(tr.y_at(122.0), 297.2);
        assert_eq!(tr.y_at(500.0), 296.2);
    }

    /// Every problem of a file is reported, one line each, not only the first.
    #[test]
    fn every_error_is_reported() {
        let pack = crate::builtin("1944").unwrap();
        let src = r#"
order = 1
title = "t"
summary = "s"
section = "battle"
sumary = "typo"
[map]
size_m = [100, 100]
cell_m = 4
[[map.wall]]
from = [0, 0]
to = [200, 0]
height_m = 1
thickness_m = 1
material = "stone"
[[force]]
unit = "us_platon"
at = [50, 10]
facing = "north"
[[force]]
side = "german"
name = "A team"
at = [50, 90]
facing = "south"
order = { task = "assault", formation = "line", obj = [50, 10] }
[[force.man]]
role = "Rifelman"
weapon = "Kar 98k"
at = [50, 90]
[outcome]
kind = "attack"
attacker = "us"
objective = [50, 300]
"#;
        let t: &'static Table = Box::leak(Box::new(crate::toml::parse(src).unwrap()));
        let e = parse(pack, "scenarios/x.toml", t).unwrap_err().0;
        for want in ["unknown key sumary", "map.wall[1].to: [200, 0] is outside the map", "force[1].unit", "formation is not a field of task assault", "unknown role \"Rifelman\"", "outcome.objective: [50, 300] is outside the map"] {
            assert!(e.contains(want), "missing {want:?} in:\n{e}");
        }
        assert!(e.lines().count() >= 6, "{e}");
    }

    fn parse_src(body: &str) -> std::result::Result<ScenarioDef, String> {
        let pack = crate::builtin("1944").unwrap();
        let src = format!("order = 1\ntitle = \"t\"\nsummary = \"s\"\nsection = \"drill\"\n{body}\n[[force]]\nunit = \"us_platoon\"\nlayout = \"squad_file\"\nat = [50, 150]\nfacing = \"north\"\n[outcome]\nkind = \"exercise\"\nattacker = \"us\"\nobjective = [50, 190]\n");
        let t: &'static Table = Box::leak(Box::new(crate::toml::parse(&src).unwrap()));
        parse(pack, "scenarios/x.toml", t).map_err(|e| e.0)
    }

    #[test]
    fn side_names_follow_the_pack_order() {
        let map = "[map]\nsize_m = [200, 200]\ncell_m = 4\n";
        let with = |value: &str| parse_src(&format!("side_names = {value}\n{map}"));
        assert_eq!(parse_src(map).unwrap().side_names, None);
        assert_eq!(with("['North', 'South']").unwrap().side_names.unwrap(), ["North", "South"]);
        for value in ["'North'", "['North']", "['North', ' ']", "['North', 1]", "['a', 'b', 'c']"] {
            assert!(with(value).unwrap_err().contains("side_names"));
        }
    }

    #[test]
    fn starting_position_briefing() {
        let map = "[map]\nsize_m = [200, 200]\ncell_m = 4\n";
        assert_eq!(parse_src(map).unwrap().initial_positions, InitialPositions::Organization);
        for (name, mode) in [("unit", InitialPositions::Unit), ("none", InitialPositions::None)] {
            let def = parse_src(&format!("initial_positions = \"{name}\"\n{map}")).unwrap();
            assert_eq!(def.initial_positions, mode);
        }
        assert!(parse_src(&format!("initial_positions = \"everyone\"\n{map}")).unwrap_err().contains("initial_positions"));
    }

    #[test]
    fn enemy_estimate_is_optional_and_uses_fixed_map_sectors() {
        let map = "[map]\nsize_m = [200, 200]\ncell_m = 4\n";
        assert!(parse_src(map).unwrap().enemy_estimates.is_empty());
        let row = "[[enemy_estimate]]\nside = 'us'\nbearing_deg = -88\nkind = 'infantry'\nconfidence = 'possible'\n";
        let def = parse_src(&format!("{map}{row}")).unwrap();
        assert_eq!(def.enemy_estimates, [EnemyEstimateDef {
            side: 0, leaders_only: false,
            expectation: EnemyExpectation::briefing(-FRAC_PI_2, ExpectedEnemy::Infantry, 0.38),
        }]);
        let leaders = parse_src(&format!("{map}{row}audience = 'leadership'")).unwrap();
        assert!(leaders.enemy_estimates[0].leaders_only);
        let duplicate = parse_src(&format!("{map}{row}{}", row.replace("'us'", "0"))).unwrap_err();
        assert!(duplicate.contains("enemy_estimate[2].side: duplicate"), "{duplicate}");
    }

    #[test]
    fn enemy_estimate_rejects_targets_timing_and_bad_categories() {
        let src = "[map]\nsize_m = [200, 200]\ncell_m = 4\n[[enemy_estimate]]\nside = 'us'\nbearing_deg = 180\nkind = 'resistance'\nconfidence = 'likely'\naudience = 'everyone'\n";
        parse_src(src).unwrap();
        for (key, value, bad) in [
            ("side", "'us'", "'absent'"), ("kind", "'resistance'", "'launcher'"),
            ("confidence", "'likely'", "0.93"), ("confidence", "'likely'", "'certain'"),
            ("audience", "'everyone'", "'gunner'"), ("bearing_deg", "180", "{toward = [20, 50]}"),
            ("bearing_deg", "180", "361"), ("bearing_deg", "180", "1e999"),
        ] {
            let error = parse_src(&src.replace(value, bad)).unwrap_err();
            assert!(error.contains(&format!("enemy_estimate[1].{key}")), "{error}");
        }
        let error = parse_src(&format!("{src}at = [10, 10]\ntarget = 3\non_cue = 'contact'\nat_s = 20")).unwrap_err();
        for key in ["at", "target", "on_cue", "at_s"] {
            assert!(error.contains(&format!("enemy_estimate[1]: unknown key {key}")), "{error}");
        }
    }

    #[test]
    fn transfer_requires_an_unconditional_deadline() {
        let src = include_str!("../../../data/eras/1944/scenarios/drill-team-patient-transfer.toml");
        let parse_drill = |text: &str| {
            let t = Box::leak(Box::new(crate::toml::parse(text).unwrap()));
            parse(crate::builtin("1944").unwrap(), "scenarios/transfer.toml", t)
        };
        parse_drill(src).unwrap();
        let bad = src.replace("time_limit", "attacker_took_objective");
        assert!(parse_drill(&bad).unwrap_err().0.contains("even if delivery fails"));
    }

    #[test]
    fn look_for_is_an_optional_header_string() {
        let map = "[map]\nsize_m = [100, 200]\ncell_m = 4\n";
        assert!(parse_src(map).is_ok());
        assert!(parse_src(&format!("look_for = \"Watch the changing light.\"\n{map}")).is_ok());
        let error = parse_src(&format!("look_for = true\n{map}")).unwrap_err();
        assert!(error.contains("scenario.look_for: expected a string"), "{error}");
    }

    /// Walls block unless the file says why not (docs/36 §10); the reason goes only with false.
    #[test]
    fn walls_block_default_and_its_exception() {
        let m = "[map]\nsize_m = [100, 200]\ncell_m = 4\n";
        assert_eq!(parse_src(m).unwrap().map.walls_block, WALLS_BLOCK_DEFAULT);
        let e = parse_src(&format!("{m}walls_block = false\n")).unwrap_err();
        assert!(e.contains("walls_block_reason"), "{e}");
        let d = parse_src(&format!("{m}walls_block = false\nwalls_block_reason = \"a test bed\"\n")).unwrap();
        assert!(!d.map.walls_block);
        let e = parse_src(&format!("{m}walls_block = true\nwalls_block_reason = \"x\"\n")).unwrap_err();
        assert!(e.contains("only with walls_block = false"), "{e}");
    }

    /// Arrivals and cues (docs/11 §2.7): `arrive_s`, `arrive_on`, `on_cue`; absent, nothing.
    #[test]
    fn arrivals_and_cues() {
        let m = "[map]\nsize_m = [100, 200]\ncell_m = 4\n";
        let d = parse_src(m).unwrap();
        assert!(d.cues.is_empty() && d.forces.iter().all(|f| f.arrive.is_none()));
        let cue = "[[cue]]\nname = \"on the hill\"\nnear = { side = \"german\", at = [50, 100], within_m = 30 }\nafter_s = 60\n";
        let ger = "[[force]]\nunit = \"german_platoon\"\nlayout = \"squad_file\"\nat = [50, 190]\nfacing = \"south\"\narrive_s = 120\n[[force.orders]]\ntask = \"assault\"\nobj = [50, 100]\n[[force.orders]]\ntask = \"halt\"\non_cue = \"on the hill\"\n";
        let d = parse_src(&format!("{m}{cue}{ger}")).unwrap();
        assert_eq!(d.cues.len(), 1);
        assert_eq!(d.cues[0].when.len(), 2);
        assert_eq!(d.forces[0].arrive, Some(ArriveDef::At(120.0)));
        assert_eq!(d.forces[0].orders[1].trigger, TriggerDef::Cue(0));
        let d = parse_src(&format!("{m}{cue}{}", ger.replace("arrive_s = 120", "arrive_on = \"on the hill\""))).unwrap();
        assert_eq!(d.forces[0].arrive, Some(ArriveDef::Cue(0)));
        let e = parse_src(&format!("{m}{cue}{}", ger.replace("arrive_s = 120", "arrive_s = 120\narrive_on = \"on the hill\""))).unwrap_err();
        assert!(e.contains("not both"), "{e}");
        let e = parse_src(&format!("{m}{cue}{}", ger.replace("arrive_s = 120", "arrive_s = 0"))).unwrap_err();
        assert!(e.contains("arrive_s: 0"), "{e}");
        let e = parse_src(&format!("{m}{ger}")).unwrap_err();
        assert!(e.contains("on_cue: \"on the hill\": no [[cue]]"), "{e}");
        let e = parse_src(&format!("{m}[[cue]]\nname = \"x\"\nnear = {{ side = \"german\", within_m = 30 }}\n")).unwrap_err();
        assert!(e.contains("need their at"), "{e}");
        let e = parse_src(&format!("{m}[[cue]]\nname = \"x\"\n")).unwrap_err();
        assert!(e.contains("no condition"), "{e}");
        let e = parse_src(&format!("{m}{cue}{cue}")).unwrap_err();
        assert!(e.contains("given to another cue"), "{e}");
        // via on an assault: the points in order
        let d = parse_src(&format!("{m}{cue}{}", ger.replace("obj = [50, 100]", "obj = [50, 100]\nvia = [[20, 170], [20, 130]]"))).unwrap();
        assert_eq!(d.forces[0].orders[0].via, vec![V2::new(20.0, 170.0), V2::new(20.0, 130.0)]);
        assert!(d.forces[0].orders[1].via.is_empty());
        let e = parse_src(&format!("{m}{cue}{}", ger.replace("task = \"halt\"", "task = \"defend\"\nvia = [[20, 170]]"))).unwrap_err();
        assert!(e.contains("not a field of task defend"), "{e}");
        // the log's conditions (K7): fired on, breached
        let d = parse_src(&format!("{m}[[cue]]\nname = \"x\"\nfired_on = {{ side = \"us\", at = [50, 100], within_m = 20 }}\nbreached = {{ at = [50, 120], within_m = 5 }}\n")).unwrap();
        assert_eq!(d.cues[0].when.len(), 2);
        assert!(d.cues[0].when.iter().any(|c| matches!(c, Cond::FiredOn { at, within_m, .. } if *at == V2::new(50.0, 100.0) && *within_m == 20.0)));
        assert!(d.cues[0].when.iter().any(|c| matches!(c, Cond::Breached { within_m, .. } if *within_m == 5.0)));
        let e = parse_src(&format!("{m}[[cue]]\nname = \"x\"\nbreached = {{ within_m = 5 }}\n")).unwrap_err();
        assert!(e.contains("give the place"), "{e}");
        let e = parse_src(&format!("{m}[[cue]]\nname = \"x\"\nfired_on = {{ side = \"us\", at = [5, 5], within_m = 0 }}\n")).unwrap_err();
        assert!(e.contains("positive radius"), "{e}");
    }

    /// Water deeper than a man wades refuses him: its edge is `Material::Water`, cut at a ford
    /// and under a bridge; shallow water has no edge (docs/11 §2.6).
    #[test]
    fn deep_water_fords_and_bridges() {
        let m = "[map]\nsize_m = [100, 200]\ncell_m = 4\n";
        let canal = "[[map.water]]\nlabel = \"canal\"\npolygon = [[0, 100], [100, 100], [100, 120], [0, 120]]\ndepth_m = 2.5\n";
        let d = parse_src(&format!("{m}{canal}")).unwrap();
        let edge: Vec<&Wall> = d.map.walls.iter().filter(|w| w.material == Material::Water).collect();
        assert_eq!(edge.len(), 4);
        assert!(edge.iter().all(|w| w.height_m == 0.0 && w.climb_s().is_none()));
        let d = parse_src(&format!("{m}{canal}[[map.bridge]]\nfrom = [50, 90]\nto = [50, 130]\nwidth_m = 5\n")).unwrap();
        // the two long edges cut by the deck: 6 pieces, and the deck's two sides over the water;
        // none within 2.5 m of x = 50
        let edge: Vec<&Wall> = d.map.walls.iter().filter(|w| w.material == Material::Water).collect();
        assert_eq!(edge.len(), 8, "{edge:?}");
        assert!(edge.iter().all(|w| rb_core::geom::point_segment(V2::new(50.0, w.a.y), w.a, w.b).0 >= 2.49));
        assert_eq!(d.map.bridges, vec![(V2::new(50.0, 90.0), V2::new(50.0, 130.0), 5.0)]);
        let d = parse_src(&format!("{m}{canal}fords = [[20, 100], [20, 120]]\n")).unwrap();
        assert_eq!(d.map.walls.iter().filter(|w| w.material == Material::Water).count(), 6);
        let shallow = canal.replace("2.5", "0.9");
        assert!(parse_src(&format!("{m}{shallow}")).unwrap().map.walls.is_empty());
        let e = parse_src(&format!("{m}{shallow}[[map.bridge]]\nfrom = [50, 90]\nto = [50, 130]\n")).unwrap_err();
        assert!(e.contains("crosses no bank or deep water's edge"), "{e}");
        let e = parse_src(&format!("{m}[[map.water]]\nwhere = \"y > 100 && y < 120\"\ndepth_m = 3\n")).unwrap_err();
        assert!(e.contains("need a polygon"), "{e}");
    }

    /// A building: walls of its outline with a door where the file puts it, windows by the
    /// rule, loopholes on full-height pieces, a roof; a polygon area; water with banks and a
    /// ford; a trench's profile; the weather's visibility and its default obscurant.
    #[test]
    fn buildings_water_trench_and_weather() {
        let d = parse_src(r#"[weather]
visibility_m = 400
[map]
size_m = [100, 200]
cell_m = 4
[[map.vegetation]]
label = "copse"
polygon = [[10, 10], [30, 10], [30, 30], [10, 30]]
holes = [[[15, 15], [20, 15], [20, 20]]]
height_m = 8
extinction = 0.12
[[map.building]]
label = "store"
outline = [[40, 60], [64, 60], [64, 72], [40, 72]]
height_m = 4
thickness_m = 0.5
material = "brick"
roof = "thatch"
doors = [[52, 60]]
openings = { window_w_m = 0 }
loopholes = [[46, 72], [58, 72]]
[[map.water]]
label = "stream"
polygon = [[0, 100], [100, 100], [100, 108], [0, 108]]
depth_m = 0.9
bank_m = 1.5
fords = [[50, 100], [50, 108]]
[[map.trench]]
label = "anti-tank ditch"
trace = [[0, 130], [100, 130]]
width_m = 4.5
depth_m = 2.5
fire_step = false
"#).unwrap();
        let m = &d.map;
        assert!(m.vegetation[0].area.holds(12.0, 12.0) && !m.vegetation[0].area.holds(19.0, 16.0) && !m.vegetation[0].area.holds(35.0, 12.0));
        // the store: a ring of 4 faces, the south face split by the door: 5 pieces, no window
        let store: Vec<&Wall> = m.walls.iter().filter(|w| w.material == Material::Brick).collect();
        assert_eq!(store.len(), 5, "{store:?}");
        assert!(store.iter().all(|w| w.height_m == 4.0));
        assert_eq!(m.loopholes.len(), 2);
        assert!((m.loopholes[0].at.y - 72.0).abs() < 1e-9 && m.loopholes[0].sill_m == 1.3 && m.loopholes[0].width_m == 0.2);
        assert_eq!(m.roofs.len(), 1);
        assert!(m.roofs[0].kind.burns() && m.roofs[0].covers(V2::new(50.0, 65.0)) && !m.roofs[0].covers(V2::new(30.0, 65.0)));
        // the stream: 4 bank pieces round it, the two long ones cut at the fords: 6
        let banks: Vec<&Wall> = m.walls.iter().filter(|w| w.material == Material::Earth).collect();
        assert_eq!(banks.len(), 6, "{banks:?}");
        assert_eq!(m.water.len(), 1);
        assert!(m.water[0].0.holds(50.0, 104.0) && m.water[0].1 == 0.9);
        let ditch = m.excavations.last().unwrap();
        assert!(ditch.width_m == 4.5 && ditch.depth_m == 2.5 && !ditch.has_fire_step);
        let w = d.weather.unwrap();
        assert!(w.visibility_m == 400.0 && OBSCURANTS[w.obscurant as usize] == "fog" && w.rain_mm_h == 0.0);
        // bad input, one line each
        let e = parse_src("[weather]\nobscurant = \"fog\"\n[map]\nsize_m = [100, 200]\n[[map.building]]\noutline = [[1, 1], [5, 1]]\nheight_m = 3\nthickness_m = 0.5\n[[map.water]]\nwhere = \"y < 5\"\ndepth_m = 1\nbank_m = 1\n[[map.trench]]\ntrace = [[0, 50], [10, 50]]\nwidth_m = 99\n").unwrap_err();
        for want in ["weather.obscurant: only with visibility_m", "outline: a closed ring needs 3", "banks need a polygon", "width_m: 99"] { assert!(e.contains(want), "missing {want:?} in:\n{e}"); }
    }

    /// `run_on_s`: per rule, else the outcome's; never on the time limit's rule.
    #[test]
    fn run_on_per_rule_and_default() {
        let m = "[map]\nsize_m = [100, 200]\ncell_m = 4\n";
        let pack = crate::builtin("1944").unwrap();
        let src = format!("order = 1\ntitle = \"t\"\nsummary = \"s\"\nsection = \"drill\"\n{m}[[force]]\nunit = \"us_platoon\"\nlayout = \"squad_file\"\nat = [50, 150]\nfacing = \"north\"\n[outcome]\nkind = \"attack\"\nattacker = \"us\"\nobjective = [50, 190]\nrun_on_s = 600\n[[outcome.end]]\nresult = \"defender_broken\"\nable_below = {{ side = \"defender\", share = 0.25 }}\n[[outcome.end]]\nresult = \"attacker_broken\"\nable_below = {{ side = \"attacker\", share = 0.25 }}\nrun_on_s = 120\n[[outcome.end]]\nresult = \"time_limit\"\ntime_up = true\n");
        let t: &'static Table = Box::leak(Box::new(crate::toml::parse(&src).unwrap()));
        let d = parse(pack, "scenarios/x.toml", t).unwrap();
        let r: Vec<f64> = d.outcome.ends.iter().map(|e| e.run_on_s).collect();
        assert_eq!(r, vec![600.0, 120.0, 0.0]);
        assert_eq!(d.outcome.run_on_s, 600.0);
        let bad = src.replace("time_up = true\n", "time_up = true\nrun_on_s = 5\n");
        let t: &'static Table = Box::leak(Box::new(crate::toml::parse(&bad).unwrap()));
        assert!(parse(pack, "scenarios/x.toml", t).unwrap_err().0.contains("cannot run on"));
    }
}
