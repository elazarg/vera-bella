//! Scenarios as data (docs/09 D5, WP 2.7; authoring guide docs/11-scenario-authoring.md): the
//! scenario files of the era packs (`data/eras/<pack>/scenarios/<name>.toml`, parsed and
//! checked by rb-data `scenario`) turned into [`Scenario`]s: their terrain, their world (forces
//! from the pack's organisation tables or formed bodies, postures, orders and timetables) and
//! their named end conditions ([`outcome`]). They are listed by `scenario::all` beside the Rust
//! scenarios (`src/scenarios/**`), which remain for what needs code (scripted events, generated
//! ground).
//!
//! Every step is the same arithmetic in the same order as the Rust builders it replaces, so a
//! scenario moved from Rust to a file runs bit for bit the same (`rb fingerprint --vs`).
use crate::pack;
use crate::scenario::*;
use crate::scenario_formed;
use crate::stats::Outcome;
use crate::Sim;
use rb_core::c2::{Order, Task, Trigger};
use rb_core::org::Formation;
use rb_core::person::Busy;
use rb_core::terrain::Terrain;
use rb_core::world::{SideInfo, World};
use rb_core::{Side, UnitId, V2};
use rb_data::scenario::{Body, Cond, End, ForceDef, MapDef, OrderDef, Relief, ScenarioDef, SideRef};
use rb_data::Pack;
use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::{Arc, Mutex};

/// Packs read from a directory (`rb run --pack DIR`, `rb check-pack DIR`): their scenario files
/// replace those of the built-in pack with the same id, so an edited file runs without a rebuild.
static DIR_PACKS: Mutex<Vec<&'static Pack>> = Mutex::new(Vec::new());
/// No warnings for files that do not load (`rb check-pack` reports them itself).
static QUIET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn quiet() { QUIET.store(true, std::sync::atomic::Ordering::Relaxed) }
/// The scenarios of each pack loaded so far, by the pack's address.
static LOADED: Mutex<Vec<(usize, Vec<Scenario>)>> = Mutex::new(Vec::new());

/// List the scenario files of `pack` (read from a directory) instead of those of the built-in
/// pack with its id.
pub fn use_pack(pack: &'static Pack) {
    let mut v = DIR_PACKS.lock().unwrap();
    v.retain(|p| p.id != pack.id);
    v.push(pack);
}

/// The packs whose scenario files are listed: each built-in pack, or the pack read from a
/// directory in its place, then directory packs of other ids.
fn packs() -> Vec<&'static Pack> {
    let dir = DIR_PACKS.lock().unwrap().clone();
    let mut v: Vec<&'static Pack> = rb_data::BUILTIN.iter().map(|id| dir.iter().find(|p| p.id == *id).copied().unwrap_or_else(|| rb_data::builtin(id).expect("a built-in id"))).collect();
    v.extend(dir.iter().filter(|p| !rb_data::BUILTIN.contains(&p.id.as_str())));
    v
}

/// The scenarios of every pack's scenario files (`scenario::all` adds them to the Rust ones).
/// A file that does not load is left out with a warning on stderr (`rb check-pack` reports it).
pub fn scenarios() -> Vec<Scenario> {
    let mut out = vec![];
    for p in packs() {
        let key = p as *const Pack as usize;
        let mut loaded = LOADED.lock().unwrap();
        if !loaded.iter().any(|l| l.0 == key) {
            let (scs, errs) = load(p);
            if !QUIET.load(std::sync::atomic::Ordering::Relaxed) { for e in errs { eprintln!("warning: pack {}: {e} (rb check-pack)", p.id); } }
            loaded.push((key, scs));
        }
        out.extend(loaded.iter().find(|l| l.0 == key).unwrap().1.iter().cloned());
    }
    out
}

/// The scenarios of a pack's scenario files, and the errors of those that do not parse.
pub fn load(pack: &'static Pack) -> (Vec<Scenario>, Vec<rb_data::Error>) {
    let (mut scs, mut errs) = (vec![], vec![]);
    for r in rb_data::scenario::all(pack) {
        match r {
            Ok(def) => scs.push(scenario(Box::leak(Box::new(def)), pack)),
            Err(e) => errs.push(e),
        }
    }
    (scs, errs)
}

fn section(s: &str) -> Section {
    match s { "history" => Section::History, "battle" => Section::Battle, "drill" => Section::Drill, "cqb" => Section::Cqb, _ => Section::Other }
}
fn kind(s: &str) -> Kind {
    match s { "meeting" => Kind::Meeting, "exercise" => Kind::Exercise, "raid" => Kind::Raid, _ => Kind::Attack }
}

/// The scenario of a parsed file.
pub fn scenario(def: &'static ScenarioDef, pack: &'static Pack) -> Scenario {
    let o = &def.outcome;
    Scenario {
        name: def.name, order: def.order, status: if def.ready { Status::Ready } else { Status::Wip },
        title: def.title, subtitle: def.subtitle, section: section(def.section), group: def.group, biome: def.biome, summary: def.summary,
        terrain: Arc::new(move || terrain(&def.map)),
        build: Arc::new(move |cfg: &ScenarioConfig, t: &Terrain| world(def, cfg, t)),
        kind: kind(o.kind), attacker: Side(o.attacker), objective: o.objective, pack: pack.id.as_str(),
        ends: (!o.ends.is_empty()).then(|| Arc::new(o.ends.clone())),
        gallery_limit_s: def.gallery_limit_s.unwrap_or(DEFAULT_LIMIT_S), gallery_hz: def.gallery_hz, gallery_seeds: def.gallery_seeds,
    }
}

/// The ground of a `[map]`: level ground of its size, the height formula and the vegetation at
/// every grid node (later entries over earlier), then walls, dug positions, wire, and gaps.
pub fn terrain(m: &MapDef) -> Terrain {
    let mut t = Terrain::flat(m.width_m, m.depth_m, m.cell_m);
    match m.relief { Relief::None => {} Relief::OpenField => t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(), Relief::M(v) => t.relief_m = v }
    if m.height.is_some() || !m.vegetation.is_empty() {
        for j in 0..t.ny { for i in 0..t.nx {
            let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
            let k = j * t.nx + i;
            if let Some(h) = &m.height { t.height_m[k] = h.eval(x, y) as f32; }
            for v in &m.vegetation { if v.area.holds(x, y) { t.veg_height_m[k] = v.height_m; t.veg_extinction[k] = v.extinction; } }
        }}
    }
    t.walls.extend(m.walls.iter().cloned());
    t.excavations.extend(m.excavations.iter().cloned());
    t.obstacles.extend(m.obstacles.iter().cloned());
    for g in &m.gaps { t.cut_gaps(g.material, &g.at, g.width_m); }
    t
}

/// The unit vector behind a body facing `facing`, exact for the four compass directions.
fn back(facing: f64) -> V2 {
    if facing == FRAC_PI_2 { V2::new(0.0, 1.0) } else if facing == -FRAC_PI_2 { V2::new(0.0, -1.0) } else if facing == 0.0 { V2::new(1.0, 0.0) } else if facing == PI { V2::new(-1.0, 0.0) } else { V2::from_angle(facing) }
}

/// The first squad of organisation table `org` alone, in file at 10 m behind `base` (the
/// training-field drills' squad, rb-sim `drills`).
fn squad_file(b: &mut Builder, org: &str, base: V2, facing: f64, cfg: &ScenarioConfig) -> UnitId {
    let era = pack::current();
    let t = era.unit(org);
    let side = era.side_of(t.army);
    let q = cfg.quality(side);
    let sqs = &t.squads;
    let sig = if cfg.no_whistles { Default::default() } else { era.signals(side) };
    let sq = b.unit(sqs.names[0], side, sqs.echelon, None, sig, q);
    b.w.unit_mut(sq).formation = Formation::File;
    let fwd = back(facing);
    for (i, m) in sqs.group.roster(&|f| cfg.variant(f)).into_iter().enumerate() {
        let j = b.jitter(0.5);
        b.person(sq, m.role, m.weapon, m.spare, sqs.group.grenades, base - fwd * (i as f64 * 10.0) + j, facing, q);
    }
    sq
}

/// Orders held by `unit`'s leader from the start, each in force from its time (as rb-sim
/// `drills` timetables).
fn timetable(w: &mut World, unit: UnitId, steps: &[(f64, Task, bool)]) {
    let leader = w.unit_leader(unit).expect("unit has a leader");
    for (k, (at, task, fire)) in steps.iter().enumerate() {
        let trigger = if *at <= 0.0 { Trigger::Now } else { Trigger::AtTime(*at) };
        let o = Order { id: 5000 + 100 * unit.0 as u64 + k as u64, issuer: leader, to: unit, task: task.clone(), trigger, fire_at_will: *fire, issued_at: *at };
        w.unit_mut(unit).orders.push(o.clone());
        w.person_mut(leader).belief.orders.push(o);
    }
}

/// The run's configuration for one force: its own troop quality, if it names one.
fn force_cfg(f: &ForceDef, cfg: &ScenarioConfig) -> ScenarioConfig {
    let mut c = cfg.clone();
    if let Some(q) = f.quality {
        let q = Quality::named(q).unwrap_or_else(|| panic!("quality {q:?}: one of trained, green, veteran"));
        let i = f.side as usize;
        if i < c.quality.len() { c.quality[i] = q; }
    }
    c
}

/// The world of a scenario file: forces in file order (one setup stream for all), then each
/// force's formation, posture and limits, then its orders.
pub fn world(def: &ScenarioDef, cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let era = pack::current();
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    w.sides = era.sides.iter().map(|a| SideInfo { name: a.name.into() }).collect();
    if let Some(v) = def.wind { w.wind = v; }
    w.blank_fire = def.blank_fire;
    let mut built = vec![];
    {
        let mut b = Builder::new(&mut w);
        for f in &def.forces {
            let c = force_cfg(f, cfg);
            let p0 = b.w.persons.len();
            let u = match &f.body {
                Body::Platoon { org, frontage_m } => build_unit(&mut b, org, f.at, f.facing, *frontage_m, &c),
                Body::SquadFile { org } => squad_file(&mut b, org, f.at, f.facing, &c),
                Body::Formed { id, companies, per_row } => {
                    let body = rb_data::formed::formed(era.pack, id).unwrap_or_else(|e| panic!("pack {}: {e}", era.pack.id));
                    let n = companies.unwrap_or(body.companies.len());
                    let task = f.order.as_ref().map(|o| o.task.clone()).expect("a formed body has an order (rb-data checks)");
                    let facing = f.facing;
                    scenario_formed::battalion(&mut b, &body, n, Side(f.side), f.at, facing, per_row.unwrap_or(n), c.quality(Side(f.side)), &move |a: V2| task.resolve(a, facing))
                }
            };
            built.push((u, p0..b.w.persons.len()));
        }
    }
    for (f, (u, men)) in def.forces.iter().zip(&built) {
        if let Some(fm) = f.squad_formation { for c in w.unit(*u).children.clone() { w.unit_mut(c).formation = fm; } }
        let [x0, x1, y0, y1] = f.limits;
        for p in &mut w.persons[men.clone()] {
            if let Some(s) = f.posture { p.posture = s; }
            if let Some(v) = x0 { p.pos.x = p.pos.x.max(v); }
            if let Some(v) = x1 { p.pos.x = p.pos.x.min(v); }
            if let Some(v) = y0 { p.pos.y = p.pos.y.max(v); }
            if let Some(v) = y1 { p.pos.y = p.pos.y.min(v); }
        }
    }
    for (f, (u, _)) in def.forces.iter().zip(&built) {
        if matches!(f.body, Body::Formed { .. }) { continue } // (briefed when built)
        if let Some(OrderDef { task, fire_at_will }) = &f.order { give_order(&mut w, *u, task.resolve(f.at, f.facing), *fire_at_will); }
        if !f.timetable.is_empty() {
            let steps: Vec<(f64, Task, bool)> = f.timetable.iter().map(|(at, o)| (*at, o.task.resolve(f.at, f.facing), o.fire_at_will)).collect();
            timetable(&mut w, *u, &steps);
        }
    }
    w
}

/// The first of a scenario's named end conditions that holds (`crate::outcome` for a scenario
/// with `ends`). The counts are those of the built-in rules: able = can act and not a casualty;
/// `able_below` also leaves out the broken (`Sim::side_able`).
pub fn outcome(sim: &Sim, sc: &Scenario, ends: &[End], limit: f64) -> Option<Outcome> {
    let w = &sim.w;
    let att = sc.attacker;
    let def = if att == Side(0) { Side(1) } else { Side(0) };
    let side = |r: SideRef| match r { SideRef::Attacker => att, SideRef::Defender => def, SideRef::Index(i) => Side(i) };
    let total = |s: Side| w.persons.iter().filter(|p| p.side == s).count();
    let near = |s: Side, at: V2, r: f64| w.persons.iter().filter(|p| p.side == s && p.can_act() && !p.is_casualty() && p.pos.dist(at) < r).count();
    let holds = |c: &Cond| match *c {
        Cond::TimeUp => w.t >= limit,
        Cond::After(t) => w.t >= t,
        Cond::AbleBelow { side: s, share } => (sim.side_able(side(s)) as f64) < share * total(side(s)) as f64,
        Cond::Near { side: s, within_m, at_least, at } => near(side(s), at.unwrap_or(sc.objective), within_m) >= at_least,
        Cond::Clear { side: s, within_m, at } => near(side(s), at.unwrap_or(sc.objective), within_m) == 0,
        Cond::WithdrawalDue => {
            let due = w.units.iter().filter(|u| u.side == att).flat_map(|u| u.orders.iter()).filter_map(|o| match o.trigger { Trigger::AtTime(at) => Some(at), _ => None }).fold(0.0, f64::max);
            w.t >= due
        }
        Cond::AtRest { side: s, after_s } => {
            let s = side(s);
            let scheduled = w.units.iter().any(|u| u.orders.iter().any(|o| matches!(o.trigger, Trigger::AtTime(at) if at > w.t)));
            w.t >= after_s && !scheduled && !w.persons.iter().any(|p| p.side == s && p.can_act() && (p.moving() || p.move_to.is_some() || matches!(p.busy, Busy::Speaking { .. })))
        }
    };
    ends.iter().find(|e| e.when.iter().all(&holds)).map(|e| match e.result {
        "attacker_took_objective" => Outcome::AttackerTookObjective,
        "defender_held" => Outcome::DefenderHeld,
        "attacker_broken" => Outcome::AttackerBroken,
        "defender_broken" => Outcome::DefenderBroken,
        "withdrew" => Outcome::Withdrew,
        _ => Outcome::TimeLimit,
    })
}

/// Checks of a pack's scenario files that need the pack loaded (`rb check-pack`): parse errors,
/// troop quality names, names shared with another scenario. Each problem as one line.
pub fn check(pack: &'static Pack) -> (usize, Vec<String>) {
    let mut errs: Vec<String> = vec![];
    let defs: Vec<ScenarioDef> = rb_data::scenario::all(pack).into_iter().filter_map(|r| r.map_err(|e| errs.push(e.0)).ok()).collect();
    let rust: Vec<&'static str> = crate::scenarios::collect().iter().map(|s| s.name).collect();
    for (i, d) in defs.iter().enumerate() {
        for (k, f) in d.forces.iter().enumerate() {
            if let Some(q) = f.quality { if Quality::named(q).is_none() { errs.push(format!("{}: force[{}].quality: {q:?}: one of trained, green, veteran", d.path, k + 1)) } }
        }
        if rust.contains(&d.name) { errs.push(format!("{}: name {}: also a Rust scenario (src/scenarios); rename one", d.path, d.name)) }
        if defs[..i].iter().any(|e| e.name == d.name) { errs.push(format!("{}: name {}: given twice in this pack", d.path, d.name)) }
    }
    (defs.len(), errs)
}
