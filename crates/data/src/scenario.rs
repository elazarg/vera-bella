//! Scenario files of a pack (`scenarios/<name>.toml`, docs/09 D5 and WP 2.7; how to write one:
//! docs/11-scenario-authoring.md): presentation, map, forces, orders and named end conditions,
//! parsed and checked here into a [`ScenarioDef`] that rb-sim (`scenario_data`) builds.
//!
//! A scenario file is not merged into the pack's root table (each file is one scenario, its
//! keys at top level); it is part of the pack's hash. Every table is checked for unknown keys,
//! every organisation table or formed body against the pack, every point against the map.
use crate::expr::Expr;
use crate::read;
use crate::{err, Error, Pack, Result, Table, Value};
use rb_core::c2::Task;
use rb_core::org::Formation;
use rb_core::person::{Pace, Posture};
use rb_core::terrain::{Excavation, Material, Obstacle, Wall};
use rb_core::V2;
use std::f64::consts::{FRAC_PI_2, PI};

/// A scenario as written in its file, checked.
#[derive(Clone, Debug)]
pub struct ScenarioDef {
    /// Path in the pack (`scenarios/hedgerow.toml`).
    pub path: &'static str,
    pub name: &'static str,
    pub order: u32,
    /// `status = "ready"` (default) or `"wip"`.
    pub ready: bool,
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
    pub forces: Vec<ForceDef>,
    pub outcome: OutcomeDef,
}

pub const SECTIONS: &[&str] = &["history", "battle", "drill", "cqb", "other"];
pub const KINDS: &[&str] = &["attack", "meeting", "exercise", "raid"];
/// Results an end condition may give (rb-sim `stats::Outcome`).
pub const RESULTS: &[&str] = &["attacker_took_objective", "defender_held", "attacker_broken", "defender_broken", "time_limit", "withdrew"];

#[derive(Clone, Debug)]
pub struct MapDef {
    pub width_m: f64,
    pub depth_m: f64,
    pub cell_m: f64,
    pub relief: Relief,
    /// Ground height, m, at each grid node (`None`: level at 0).
    pub height: Option<Expr>,
    /// In file order: where several cover a cell, the last wins.
    pub vegetation: Vec<Vegetation>,
    pub walls: Vec<Wall>,
    pub excavations: Vec<Excavation>,
    pub obstacles: Vec<Obstacle>,
    /// Gaps cut through walls of a material after every wall is placed.
    pub gaps: Vec<Gap>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Relief { None, OpenField, M(f64) }

#[derive(Clone, Debug)]
pub struct Vegetation { pub area: Expr, pub height_m: f32, pub extinction: f32 }

#[derive(Clone, Debug)]
pub struct Gap { pub material: Material, pub at: Vec<V2>, pub width_m: f64 }

/// How a force's men are put on the ground.
#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    /// An organisation table's platoon: headquarters behind `at`, squads abreast (rb-sim
    /// `build_unit`); `frontage_m` for tables whose squads share one.
    Platoon { org: &'static str, frontage_m: Option<f64> },
    /// The table's first squad alone, in file at 10 m behind `at` (the training-field drills).
    SquadFile { org: &'static str },
    /// A formed body (`[formed.<id>]`) in close order: `companies` of them (default all),
    /// `per_row` abreast (default all: in line), front centre at `at`.
    Formed { id: &'static str, companies: Option<usize>, per_row: Option<usize> },
}

#[derive(Clone, Debug)]
pub struct ForceDef {
    pub body: Body,
    /// Side index (the army of its table, pack.toml `sides`).
    pub side: u8,
    pub at: V2,
    /// Facing, rad.
    pub facing: f64,
    /// A troop quality preset that replaces the run's for this force (rb-sim `Quality::PRESETS`).
    pub quality: Option<&'static str>,
    /// After building: every man's posture, his squads' formation, and limits on where he
    /// stands (`[x_min, x_max, y_min, y_max]`: keep men on their side of a wall).
    pub posture: Option<Posture>,
    pub squad_formation: Option<Formation>,
    pub limits: [Option<f64>; 4],
    /// The order it starts with (`order`), or its timetable (`[[force.timetable]]`, each order
    /// in force from its time).
    pub order: Option<OrderDef>,
    pub timetable: Vec<(f64, OrderDef)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OrderDef { pub task: TaskDef, pub fire_at_will: bool }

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SideRef { Attacker, Defender, Index(u8) }

#[derive(Clone, Debug)]
pub struct OutcomeDef {
    pub kind: &'static str,
    pub attacker: u8,
    pub objective: V2,
    /// Named end conditions, first that holds wins; empty: the built-in rules of `kind`.
    pub ends: Vec<End>,
}

#[derive(Clone, Debug)]
pub struct End {
    pub label: &'static str,
    pub result: &'static str,
    /// All must hold.
    pub when: Vec<Cond>,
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
    /// The latest order time of the attacker's timetable has come (a raid's withdrawal).
    WithdrawalDue,
    /// After `after_s`, no order of any timetable still to come and no able man of the side
    /// moving or speaking.
    AtRest { side: SideRef, after_s: f64 },
}

// ------------------------------------------------------------------ parsing

/// Facing from a compass word (`north` is +y) or degrees counter-clockwise from +x (east).
/// Multiples of 90° give exactly the constants a Rust builder writes (`FRAC_PI_2`, `-FRAC_PI_2`
/// for south or 270°, `PI` for west).
pub fn facing(v: &Value, ctx: &str) -> Result<f64> {
    if let Some(s) = v.as_str() {
        return Ok(match s { "north" => FRAC_PI_2, "south" => -FRAC_PI_2, "east" => 0.0, "west" => PI, _ => return err(format!("{ctx}: facing {s:?}: north, south, east, west or degrees")) })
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
fn posture(s: &str, ctx: &str) -> Result<Posture> {
    Ok(match s { "standing" => Posture::Standing, "kneeling" => Posture::Kneeling, "prone" => Posture::Prone, _ => return err(format!("{ctx}: posture {s:?}: standing, kneeling or prone")) })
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
}

impl Ctx<'_> {
    fn point(&self, v: &Value, ctx: &str) -> Result<V2> {
        let (x, y) = read::pair(v, ctx)?;
        if !(0.0..=self.width).contains(&x) || !(0.0..=self.depth).contains(&y) {
            return err(format!("{ctx}: [{x}, {y}] is outside the map (0..{} × 0..{} m)", self.width, self.depth))
        }
        Ok(V2::new(x, y))
    }
    fn point_at(&self, t: &Table, key: &str, ctx: &str) -> Result<V2> { self.point(read::get(t, key, ctx)?, &format!("{ctx}.{key}")) }
    fn opt_point(&self, t: &Table, key: &str, ctx: &str) -> Result<Option<V2>> { t.get(key).map(|_| self.point_at(t, key, ctx)).transpose() }
    fn points(&self, t: &Table, key: &str, ctx: &str) -> Result<Vec<V2>> {
        read::array(t, key, ctx)?.iter().enumerate().map(|(i, v)| self.point(v, &format!("{ctx}.{key}[{i}]"))).collect()
    }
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

fn map(c: &mut Ctx, t: &Table) -> Result<MapDef> {
    let ctx = "map";
    read::only(t, &["size_m", "cell_m", "relief", "height", "vegetation", "wall", "trench", "foxhole", "mg_pit", "gun_pit", "wire", "gap"], ctx)?;
    let (width_m, depth_m) = read::pair(read::get(t, "size_m", ctx)?, "map.size_m")?;
    if width_m <= 0.0 || depth_m <= 0.0 || width_m > 20_000.0 || depth_m > 20_000.0 { return err("map.size_m: each side must be in (0, 20000] m") }
    let cell_m = read::num(t, "cell_m", ctx)?;
    if !(0.5..=50.0).contains(&cell_m) { return err("map.cell_m: must be in [0.5, 50] m") }
    (c.width, c.depth) = (width_m, depth_m);
    let relief = match t.get("relief") {
        None => Relief::None,
        Some(Value::Str(s)) if s == "open_field" => Relief::OpenField,
        Some(v @ Value::Num(_)) => Relief::M(read::num_of(v, "map.relief")?),
        Some(_) => return err("map.relief: \"open_field\" or a number of metres"),
    };
    let height = t.get("height").map(|_| expr(t, "height", ctx)).transpose()?;
    let mut vegetation = vec![];
    for (vc, v) in tables(t, "vegetation", ctx)? {
        read::only(v, &["label", "where", "height_m", "extinction"], &vc)?;
        vegetation.push(Vegetation { area: expr(v, "where", &vc)?, height_m: num32(v, "height_m", &vc)?, extinction: num32(v, "extinction", &vc)? });
    }
    let mut walls = vec![];
    for (wc, w) in tables(t, "wall", ctx)? {
        read::only(w, &["label", "from", "to", "height_m", "thickness_m", "material"], &wc)?;
        walls.push(Wall { a: c.point_at(w, "from", &wc)?, b: c.point_at(w, "to", &wc)?, height_m: read::num(w, "height_m", &wc)?, thickness_m: read::num(w, "thickness_m", &wc)?, material: material(read::string(w, "material", &wc)?, &wc)? });
    }
    let mut excavations = vec![];
    for (ec, e) in tables(t, "trench", ctx)? {
        read::only(e, &["label", "trace"], &ec)?;
        let trace = c.points(e, "trace", &ec)?;
        if trace.len() < 2 { return err(format!("{ec}.trace: a trench needs two points or more")) }
        excavations.push(Excavation::trench(trace));
    }
    for (key, mk) in [("foxhole", 0), ("mg_pit", 1), ("gun_pit", 2)] {
        for (ec, e) in tables(t, key, ctx)? {
            read::only(e, &["label", "at", "overhead_cover_m"], &ec)?;
            let at = c.point_at(e, "at", &ec)?;
            let cover = opt_num(e, "overhead_cover_m", &ec)?;
            if mk != 0 && cover.is_some() { return err(format!("{ec}: overhead_cover_m is for foxholes")) }
            excavations.push(match mk { 0 => Excavation::foxhole(at, cover.unwrap_or(0.0)), 1 => Excavation::mg_pit(at), _ => Excavation::gun_pit(at) });
        }
    }
    let mut obstacles = vec![];
    for (oc, o) in tables(t, "wire", ctx)? {
        read::only(o, &["label", "from", "to", "depth_m", "pass_speed_mps", "gaps"], &oc)?;
        let gaps = match o.get("gaps") { None => vec![], Some(_) => read::array(o, "gaps", &oc)?.iter().map(|g| read::pair(g, &format!("{oc}.gaps"))).collect::<Result<_>>()? };
        obstacles.push(Obstacle { a: c.point_at(o, "from", &oc)?, b: c.point_at(o, "to", &oc)?, depth_m: read::num(o, "depth_m", &oc)?, pass_speed_mps: read::num(o, "pass_speed_mps", &oc)?, gaps });
    }
    let mut gaps = vec![];
    for (gc, g) in tables(t, "gap", ctx)? {
        read::only(g, &["label", "material", "at", "width_m"], &gc)?;
        gaps.push(Gap { material: material(read::string(g, "material", &gc)?, &gc)?, at: c.points(g, "at", &gc)?, width_m: read::num(g, "width_m", &gc)? });
    }
    Ok(MapDef { width_m, depth_m, cell_m, relief, height, vegetation, walls, excavations, obstacles, gaps })
}

fn order(c: &Ctx, t: &Table, ctx: &str, formed: bool, extra: &[&str]) -> Result<OrderDef> {
    let mut known = vec!["task", "to", "obj", "pos", "target", "at", "facing", "formation", "pace", "fire_at_will", "to_x", "to_y"];
    known.extend_from_slice(extra);
    read::only(t, &known, ctx)?;
    let task = read::string(t, "task", ctx)?;
    let allowed: &[&str] = match task {
        "move" => &["to", "formation", "pace"],
        "halt" => &[],
        "defend" => &["pos", "facing"],
        "assault" => &["obj", "to_x", "to_y"],
        "support_by_fire" => &["pos", "target"],
        "suppress" => &["target"],
        "withdraw" => &["to"],
        "rally" => &["at"],
        _ => return err(format!("{ctx}.task: {task:?}: move, halt, defend, assault, support_by_fire, suppress, withdraw or rally")),
    };
    if let Some(k) = t.keys().find(|k| !["task", "fire_at_will"].contains(k) && !extra.contains(k) && !allowed.contains(k)) {
        return err(format!("{ctx}: {k} is not a field of task {task} (its fields: {})", allowed.join(", ")))
    }
    let p = |k: &str| c.point_at(t, k, ctx);
    let td = match task {
        "move" => TaskDef::Fixed(Task::Move { to: p("to")?, formation: crate::org::formation(read::string(t, "formation", ctx)?, &format!("{ctx}.formation"))?, pace: match opt_str(t, "pace", ctx)? { Some(s) => pace(s, &format!("{ctx}.pace"))?, None => Pace::Walk } }),
        "halt" => TaskDef::Fixed(Task::Halt),
        "defend" => TaskDef::Defend { pos: c.opt_point(t, "pos", ctx)?, facing: t.get("facing").map(|v| facing(v, &format!("{ctx}.facing"))).transpose()? },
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
        _ => TaskDef::Fixed(Task::Rally { at: p("at")? }),
    };
    Ok(OrderDef { task: td, fire_at_will: if t.get("fire_at_will").is_some() { read::boolean(t, "fire_at_will", ctx)? } else { true } })
}

fn force(c: &Ctx, t: &'static Table, ctx: &str) -> Result<ForceDef> {
    read::only(t, &["label", "unit", "layout", "frontage_m", "formed", "companies", "per_row", "at", "facing", "quality", "posture", "squad_formation", "x_min", "x_max", "y_min", "y_max", "order", "timetable"], ctx)?;
    let (body, army) = match (opt_str(t, "unit", ctx)?, opt_str(t, "formed", ctx)?) {
        (Some(org), None) => {
            let u = crate::org::unit(c.pack, org).map_err(|e| Error(format!("{ctx}.unit: {e}")))?;
            let body = match opt_str(t, "layout", ctx)?.unwrap_or("platoon") {
                "platoon" => Body::Platoon { org: u.id, frontage_m: opt_num(t, "frontage_m", ctx)? },
                "squad_file" => Body::SquadFile { org: u.id },
                l => return err(format!("{ctx}.layout: {l:?}: platoon or squad_file")),
            };
            if matches!(body, Body::Platoon { frontage_m: None, .. }) && matches!(u.squads.spacing, crate::org::Spacing::FrontageShare(_)) {
                return err(format!("{ctx}: table {org} spreads its squads over a frontage: give frontage_m"))
            }
            for k in ["companies", "per_row"] { if t.get(k).is_some() { return err(format!("{ctx}.{k}: for formed bodies")) } }
            (body, u.army)
        }
        (None, Some(id)) => {
            let f = crate::formed::formed(c.pack, id).map_err(|e| Error(format!("{ctx}.formed: {e}")))?;
            for k in ["layout", "frontage_m", "squad_formation"] { if t.get(k).is_some() { return err(format!("{ctx}.{k}: not for formed bodies")) } }
            let companies = opt_u32(t, "companies", ctx)?.map(|n| n as usize);
            if companies.is_some_and(|n| n == 0 || n > f.companies.len()) { return err(format!("{ctx}.companies: 1 to {} ({id})", f.companies.len())) }
            let per_row = opt_u32(t, "per_row", ctx)?.map(|n| n as usize);
            if per_row == Some(0) { return err(format!("{ctx}.per_row: at least 1")) }
            (Body::Formed { id: f.id, companies, per_row }, f.army)
        }
        _ => return err(format!("{ctx}: give one of unit (an organisation table) and formed (a formed body)")),
    };
    let side = c.sides.iter().position(|a| *a == army).ok_or_else(|| Error(format!("{ctx}: army {army} fights on no side (pack.toml sides)")))? as u8;
    let formed = matches!(body, Body::Formed { .. });
    let order_v = match t.get("order") {
        None => None,
        Some(v) => Some(order(c, v.as_table().ok_or_else(|| Error(format!("{ctx}.order: expected a table {{ task = ... }}")))?, &format!("{ctx}.order"), formed, &[])?),
    };
    let mut timetable = vec![];
    for (oc, o) in tables(t, "timetable", ctx)? {
        let at = read::num(o, "at_s", &oc)?;
        if timetable.last().is_some_and(|(t0, _): &(f64, OrderDef)| at < *t0) { return err(format!("{oc}.at_s: timetable times must not decrease")) }
        timetable.push((at, order(c, o, &oc, formed, &["at_s"])?));
    }
    if order_v.is_some() && !timetable.is_empty() { return err(format!("{ctx}: give an order or a timetable, not both")) }
    if formed && !timetable.is_empty() { return err(format!("{ctx}.timetable: formed bodies take one order")) }
    if formed && order_v.is_none() { return err(format!("{ctx}: a formed body needs its order (order = {{ task = ... }})")) }
    let limits = [opt_num(t, "x_min", ctx)?, opt_num(t, "x_max", ctx)?, opt_num(t, "y_min", ctx)?, opt_num(t, "y_max", ctx)?];
    Ok(ForceDef {
        body, side,
        at: c.point_at(t, "at", ctx)?,
        facing: facing(read::get(t, "facing", ctx)?, &format!("{ctx}.facing"))?,
        quality: opt_str(t, "quality", ctx)?,
        posture: opt_str(t, "posture", ctx)?.map(|s| posture(s, &format!("{ctx}.posture"))).transpose()?,
        squad_formation: opt_str(t, "squad_formation", ctx)?.map(|s| crate::org::formation(s, &format!("{ctx}.squad_formation"))).transpose()?,
        limits, order: order_v, timetable,
    })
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
        "at_rest" => {
            let t = sub(v, &["side", "after_s"], &ctx)?;
            Cond::AtRest { side: side(t)?, after_s: opt_num(t, "after_s", &ctx)?.unwrap_or(0.0) }
        }
        _ => unreachable!(),
    })
}

const CONDS: &[&str] = &["time_up", "after_s", "able_below", "near", "clear", "withdrawal_due", "at_rest"];

fn outcome(c: &Ctx, t: &'static Table) -> Result<OutcomeDef> {
    let ctx = "outcome";
    read::only(t, &["kind", "attacker", "objective", "end"], ctx)?;
    let kind = read::string(t, "kind", ctx)?;
    let kind = KINDS.iter().find(|k| **k == kind).copied().ok_or_else(|| Error(format!("outcome.kind: {kind:?}: one of {}", KINDS.join(", "))))?;
    let mut ends = vec![];
    for (ec, e) in tables(t, "end", ctx)? {
        let mut known = vec!["label", "result"];
        known.extend_from_slice(CONDS);
        read::only(e, &known, &ec)?;
        let result = read::string(e, "result", &ec)?;
        let result = RESULTS.iter().find(|r| **r == result).copied().ok_or_else(|| Error(format!("{ec}.result: {result:?}: one of {}", RESULTS.join(", "))))?;
        let when = e.entries.iter().filter(|(k, _)| CONDS.contains(&k.as_str())).map(|(k, v)| cond(c, k, v, &ec)).collect::<Result<Vec<_>>>()?;
        ends.push(End { label: opt_str(e, "label", &ec)?.unwrap_or(""), result, when });
    }
    if !ends.is_empty() && !ends.iter().any(|e| e.when == [Cond::TimeUp]) {
        return err("outcome.end: no entry ends the run at the time limit; add one with only time_up = true (e.g. result = \"time_limit\")")
    }
    Ok(OutcomeDef { kind, attacker: c.side(read::get(t, "attacker", ctx)?, "outcome.attacker")?, objective: c.point_at(t, "objective", ctx)?, ends })
}

/// Parse and check the scenario file `path` of `pack` (its table `t`).
pub fn parse(pack: &'static Pack, path: &'static str, t: &'static Table) -> Result<ScenarioDef> {
    let ctx = "scenario";
    read::only(t, &["name", "order", "status", "title", "subtitle", "section", "group", "biome", "summary", "gallery", "wind", "blank_fire", "map", "force", "outcome"], ctx)?;
    let stem = path.rsplit('/').next().unwrap_or(path).trim_end_matches(".toml");
    let name = opt_str(t, "name", ctx)?.unwrap_or(stem);
    if name.is_empty() || !name.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') { return err(format!("name {name:?}: letters, digits, - and _ only")) }
    let sides: Vec<&'static str> = crate::org::sides(pack)?.iter().map(|a| a.id).collect();
    let mut c = Ctx { pack, width: 0.0, depth: 0.0, sides: &sides };
    let map = map(&mut c, read::table(t, "map", ctx)?)?;
    let section = read::string(t, "section", ctx)?;
    let section = SECTIONS.iter().find(|s| **s == section).copied().ok_or_else(|| Error(format!("section {section:?}: one of {}", SECTIONS.join(", "))))?;
    let ready = match opt_str(t, "status", ctx)?.unwrap_or("ready") { "ready" => true, "wip" => false, s => return err(format!("status {s:?}: ready or wip")) };
    let (mut gl, mut gh, mut gs) = (None, None, None);
    if let Some(g) = t.get("gallery") {
        let g = g.as_table().ok_or_else(|| Error("gallery: expected a table".into()))?;
        read::only(g, &["limit_s", "hz", "seeds"], "gallery")?;
        (gl, gh, gs) = (opt_num(g, "limit_s", "gallery")?, opt_u32(g, "hz", "gallery")?, opt_u32(g, "seeds", "gallery")?);
    }
    let forces = tables(t, "force", ctx)?.into_iter().map(|(fc, f)| force(&c, f, &fc.replacen("scenario.", "", 1))).collect::<Result<Vec<_>>>()?;
    if forces.is_empty() { return err("no [[force]]") }
    let order = u32::try_from(read::int(t, "order", ctx)?).map_err(|_| Error("order: too large".into()))?;
    Ok(ScenarioDef {
        path, name, order, ready,
        title: read::string(t, "title", ctx)?,
        subtitle: opt_str(t, "subtitle", ctx)?.unwrap_or(""),
        section,
        group: opt_str(t, "group", ctx)?.unwrap_or(""),
        biome: opt_str(t, "biome", ctx)?,
        summary: read::string(t, "summary", ctx)?,
        gallery_limit_s: gl, gallery_hz: gh, gallery_seeds: gs,
        map,
        wind: t.get("wind").map(|v| read::pair(v, "wind").map(|(x, y)| V2::new(x, y))).transpose()?,
        blank_fire: read::opt_bool(t, "blank_fire", ctx)?,
        forces,
        outcome: outcome(&c, read::table(t, "outcome", ctx)?)?,
    })
}

/// Every scenario file of a pack, parsed: the scenario or the error, prefixed with its path.
pub fn all(pack: &'static Pack) -> Vec<Result<ScenarioDef>> {
    pack.scenarios.iter().map(|(p, t)| parse(pack, p, t).map_err(|e| Error(format!("{p}: {e}")))).collect()
}
