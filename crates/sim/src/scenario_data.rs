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
use rb_core::person::Posture;
use rb_core::terrain::Excavation;
use rb_core::world::{AreaFire, Flare, SmokeCloud};
use rb_core::PersonId;
use rb_core::org::Formation;
use rb_core::person::Busy;
use rb_core::terrain::Terrain;
use rb_core::world::{SideInfo, World};
use rb_core::{Side, UnitId, V2};
use rb_core::org::{Billet, Echelon};
use rb_data::scenario::{ArriveDef, Body, Cond, End, ForceDef, LightDef, ManDef, MapDef, OrderDef, PlanDef, PlanRole, PlatformDef, QualityDef, Relief, ScenarioDef, SideRef, SubunitDef, TriggerDef};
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
/// A file that does not load is an error (on stderr, then exit status 2), never a shorter list:
/// a scenario quietly left out would vanish from every comparison (`rb fingerprint`). `rb
/// check-pack` (`quiet`) lists such files itself.
pub fn scenarios() -> Vec<Scenario> {
    let mut out = vec![];
    for p in packs() {
        let key = p as *const Pack as usize;
        let mut loaded = LOADED.lock().unwrap();
        if !loaded.iter().any(|l| l.0 == key) {
            let (scs, errs) = load(p);
            if !errs.is_empty() && !QUIET.load(std::sync::atomic::Ordering::Relaxed) {
                for e in &errs { eprintln!("error: pack {}: {e} (rb check-pack)", p.id); }
                std::process::exit(2)
            }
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
        casualty_transfer: def.casualty_transfer, course: def.course,
        battalion_relief: def.battalion_relief,
        ends: (!o.ends.is_empty()).then(|| Arc::new(o.ends.clone())), run_on_s: o.run_on_s,
        gallery_limit_s: def.gallery_limit_s.unwrap_or(DEFAULT_LIMIT_S), gallery_hz: def.gallery_hz, gallery_seeds: def.gallery_seeds,
    }
}

/// The ground of a `[map]`: level ground of its size, the height file plus the height formula and the vegetation at
/// every grid node (later entries over earlier), then walls, dug positions, wire, and gaps.
pub fn terrain(m: &MapDef) -> Terrain {
    let mut t = Terrain::flat(m.width_m, m.depth_m, m.cell_m);
    match m.relief { Relief::None => {} Relief::OpenField => t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(), Relief::M(v) => t.relief_m = v }
    t.rules.walls_block = m.walls_block;
    t.rules.walls_damage = m.walls_damage;
    t.hedge = m.hedge;
    if m.height.is_some() || m.height_file.is_some() || !m.vegetation.is_empty() || !m.water.is_empty() || !m.bridges.is_empty() {
        // Keep the authored layer order and the exact same node coordinates.
        // Most imported land cover lies outside any one raster row.
        let layers: Vec<_> = m.vegetation.iter().map(|v| (v, v.area.bounds())).collect();
        let mut row = Vec::with_capacity(layers.len());
        for j in 0..t.ny {
            let y = j as f64 * t.cell_m;
            row.clear();
            for &(v, (lo, hi)) in &layers {
                if y >= lo.y && y <= hi.y { row.push((v, lo.x, hi.x)); }
            }
            for i in 0..t.nx {
                let x = i as f64 * t.cell_m;
                let k = j * t.nx + i;
                match (&m.height_file, &m.height) {
                    (None, Some(h)) => t.height_m[k] = h.eval(x, y) as f32,
                    // Real elevation, the formula (berms, ditches) added on top.
                    (Some(g), h) => t.height_m[k] = (g.at(x, y) + h.as_ref().map_or(0.0, |h| h.eval(x, y))) as f32,
                    (None, None) => {}
                }
                for &(v, lo, hi) in &row {
                    if x < lo || x > hi || !v.area.holds(x, y) { continue }
                    if let Some((h, e)) = v.optics { t.veg_height_m[k] = h; t.veg_extinction[k] = e; }
                    // Going given: set; optics alone: the law read from them (as before going).
                    match v.going { Some(g) => t.set_going(k, g), None => if let Some(x) = t.going.get_mut(k) { *x = 0 } }
                }
                // Water over whatever grows there: men wade at its depth (rb-core `wade_foot`).
                for (a, d) in &m.water {
                    if a.holds(x, y) {
                        t.set_going(k, rb_core::terrain::Going { ground: rb_core::terrain::wade_foot(*d).max(0.05), ..rb_core::terrain::Going::OPEN });
                        if t.water_m.is_empty() { t.water_m = vec![0.0; t.nx * t.ny]; }
                        t.water_m[k] = *d as f32;
                    }
                }
                // A bridge's deck over it: a road (docs/11 §2.6).
                for (a, b, wd) in &m.bridges {
                    if rb_core::geom::point_segment(V2::new(x, y), *a, *b).0 <= 0.5 * wd { t.set_going(k, rb_core::terrain::Going::kind("road").unwrap()); }
                }
            }
        }
    }
    t.walls.extend(m.walls.iter().cloned());
    t.bridges.extend(m.bridges.iter().copied());
    t.loopholes.extend(m.loopholes.iter().copied());
    t.roofs.extend(m.roofs.iter().cloned());
    t.excavations.extend(m.excavations.iter().cloned());
    t.obstacles.extend(m.obstacles.iter().cloned());
    for g in &m.gaps { t.cut_gaps(g.material, &g.at, g.width_m); }
    // Map authoring is complete. Only subsequent changes require evidence.
    crate::scenario_eng::wire(&mut t, m);
    t.rules.believed_maps = m.believed_maps;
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

/// A quality as written: a preset or the four values.
fn quality_of(q: &QualityDef) -> Quality {
    match q {
        QualityDef::Named(n) => Quality::named(n).unwrap_or_else(|| panic!("quality {n:?}: one of trained, green, veteran")),
        QualityDef::Custom { hold_mrad, training_months, proficiency, cohesion } => Quality { hold_mrad: *hold_mrad, training_months: *training_months, proficiency: *proficiency, cohesion: *cohesion },
    }
}

/// The run's configuration for one force: its own troop quality, if it names one.
fn force_cfg(q: Option<&QualityDef>, side: u8, cfg: &ScenarioConfig) -> ScenarioConfig {
    let mut c = cfg.clone();
    if let Some(q) = q {
        let i = side as usize;
        if i < c.quality.len() { c.quality[i] = quality_of(q); }
    }
    c
}

/// What building leaves for after every force is built: each written-out man's own posture
/// and alert.
#[derive(Default)]
struct Later { postures: Vec<(PersonId, Posture)>, alerts: Vec<(PersonId, V2)>, ready: Vec<(std::ops::Range<usize>, rb_core::person::Readiness)> }

/// A written-out unit: the unit, then its men in file order (jitter drawn before each man,
/// his foxhole dug at his place), then its sub-units.
fn custom(b: &mut Builder, body: &Body, side: Side, parent: Option<UnitId>, q: Quality, cfg: &ScenarioConfig) -> UnitId {
    let Body::Custom { name, echelon, formation, interval_m } = body else { unreachable!() };
    let sig = if cfg.no_whistles { Default::default() } else { pack::current().signals(side) };
    let u = b.unit(name, side, *echelon, parent, sig, q);
    b.w.unit_mut(u).formation = *formation;
    b.w.unit_mut(u).interval_m = *interval_m;
    u
}

fn man(b: &mut Builder, unit: UnitId, m: &ManDef, q: Quality, cfg: &ScenarioConfig, later: &mut Later) {
    if !(m.unless.is_none_or(|f| !cfg.variant(f)) && m.only.is_none_or(|f| cfg.variant(f))) { return }
    let pos = match m.jitter { Some((sd, k)) => { let j = b.jitter(sd); m.at + j * k } None => m.at };
    let id = b.person(unit, m.role, m.weapon, m.spare, m.grenades, pos, m.facing.unwrap_or(0.0), q);
    b.issue(id, m.second, m.radio);
    crate::scenario_eng::issue(b.w, id, &m.tools);
    if let Some(c) = m.foxhole { b.w.terrain.excavations.push(Excavation::foxhole(pos, c)); }
    if let Some(p) = m.posture { later.postures.push((id, p)); }
    if let Some(t) = m.alert_toward { later.alerts.push((id, t)); }
    if let Some(r) = m.readiness { later.ready.push((id.0 as usize..id.0 as usize + 1, r)); }
}

/// Rename a table's unit and its squads.
fn rename(w: &mut World, u: UnitId, name: Option<&str>, prefix: Option<&str>) {
    if let Some(n) = name { w.unit_mut(u).name = n.to_string(); }
    if let Some(p) = prefix { for c in w.unit(u).children.clone() { let n = format!("{p}{}", w.unit(c).name); w.unit_mut(c).name = n; } }
}

/// A sub-unit under `parent`: written out, or a table's platoon attached to it.
fn subunit(b: &mut Builder, s: &SubunitDef, side: Side, parent: UnitId, q: Quality, cfg: &ScenarioConfig, later: &mut Later) -> UnitId {
    let q = s.quality.as_ref().map(quality_of).unwrap_or(q);
    let (p0, k0) = (b.w.persons.len(), later.ready.len());
    if let Some(r) = s.readiness { later.ready.push((p0..p0, r)); }
    let u = match &s.body {
        Body::Platoon { org, frontage_m, fit } => {
            let mut c = cfg.clone();
            if let Some(i) = c.quality.get_mut(side.0 as usize) { *i = q; }
            let u = build_platoon(b, org, s.at, s.facing, *frontage_m, *fit, &c);
            b.w.unit_mut(u).parent = Some(parent);
            b.w.unit_mut(parent).children.push(u);
            rename(b.w, u, s.name, s.squad_prefix);
            u
        }
        body => custom(b, body, side, Some(parent), q, cfg),
    };
    for m in &s.men { man(b, u, m, q, cfg, later); }
    for x in &s.subunits { subunit(b, x, side, u, q, cfg, later); }
    if s.readiness.is_some() { later.ready[k0].0 = p0..b.w.persons.len(); }
    u
}

/// Give a unit its orders (the k-th: id 1000 × (k + 1) + unit, issued at k s, unless the file
/// gives them), held by its leader or, briefed, by every man of it.
fn give(w: &mut World, unit: UnitId, orders: &[OrderDef], briefed: bool, anchor: V2, facing: f64) {
    if orders.is_empty() { return }
    let leader = w.unit_leader(unit).expect("unit has a leader");
    let side = w.unit(unit).side;
    for (k, o) in orders.iter().enumerate() {
        let trigger = match o.trigger {
            // Given when its cue is met (rb-core `arrival`, docs/11 §2.7): held aside until then.
            TriggerDef::Cue(q) => {
                let order = Order { id: o.id.unwrap_or(1000 * (k as u64 + 1) + unit.0 as u64), issuer: leader, to: unit, task: o.task.resolve(anchor, facing), trigger: Trigger::Now, fire_at_will: o.fire_at_will, issued_at: o.issued_s.unwrap_or(k as f64) };
                let holders = if briefed { w.unit(unit).members.clone() } else { vec![leader] };
                w.arrivals.orders.push(rb_core::arrival::CuedOrder { cue: q, order, holders, given_at: None });
                continue;
            }
            TriggerDef::Now => Trigger::Now,
            TriggerDef::At(t) => Trigger::AtTime(t),
            TriggerDef::Code(c) => Trigger::OnCode(pack::current().signals(side).whistle_code(c).unwrap_or_else(|| panic!("no whistle code for {c:?} in the signal plan of side {}", side.0))),
            TriggerDef::Line(a, b) => phase_line(unit, a, b, anchor),
        };
        let ord = Order { id: o.id.unwrap_or(1000 * (k as u64 + 1) + unit.0 as u64), issuer: leader, to: unit, task: o.task.resolve(anchor, facing), trigger, fire_at_will: o.fire_at_will, issued_at: o.issued_s.unwrap_or(k as f64) };
        for ord in via_legs(ord, &o.via, anchor) {
            w.unit_mut(unit).orders.push(ord.clone());
            if briefed { for m in w.unit(unit).members.clone() { w.person_mut(m).belief.orders.push(ord.clone()); } } else { w.person_mut(leader).belief.orders.push(ord); }
        }
    }
}

/// An order with `via` points (docs/11 §2.2, K6) as legs: a move to the first point on the
/// order's own trigger, then a move to each next point, and last the order's own task, each in
/// force once a man of the unit is on or past the line across the leg through the point just
/// reached, across the leg that led to it (rb-core `Trigger::OnLine`, its far side ahead; the
/// first leg from `from`, the unit's place). The legs are issued in order a
/// millisecond apart (from the order's `at_s` if later), so each is the latest in force once its
/// line is reached. A move's legs
/// keep its formation and pace; an assault's or a withdrawal's go in column at the quick.
/// No `via`: the order itself.
fn via_legs(ord: Order, via: &[V2], from: V2) -> Vec<Order> {
    if via.is_empty() { return vec![ord] }
    let (formation, pace) = match ord.task { Task::Move { formation, pace, .. } => (formation, pace), _ => (Formation::Column, rb_core::person::Pace::Quick) };
    let end = match ord.task { Task::Move { to, .. } | Task::Withdraw { to } => to, Task::Assault { obj } => obj, _ => unreachable!("via only on move, assault, withdraw (rb-data)") };
    // A leg on a line is in force from its issue: after the first leg's own time (at_s), so it wins.
    let base = match ord.trigger { Trigger::AtTime(at) => ord.issued_at.max(at), _ => ord.issued_at };
    let mut pts = via.to_vec();
    pts.push(end);
    let mut v = vec![];
    for (i, &p) in pts.iter().enumerate() {
        let last = i + 1 == pts.len();
        let task = if last { ord.task.clone() } else { Task::Move { to: p, formation, pace } };
        let trigger = if i == 0 { ord.trigger.clone() } else {
            // The line through the point reached, across the leg that came to it: its left (far)
            // side ahead. (K7: across the leg on, as before, the next leg was given as soon as the
            // file's head passed the point's latitude on its way, far short of it at a turn:
            // drill-kit-via, the leader 17 m and 34 m from the two points, the wood's corner cut.)
            let q = pts[i - 1];
            let prev = if i >= 2 { pts[i - 2] } else { from };
            let d = if q.dist(prev) > 1e-6 { (q - prev).norm() } else { (p - q).norm() };
            let e = V2::new(d.y, -d.x) * 50.0;
            Trigger::OnLine { unit: ord.to, a: q - e, b: q + e }
        };
        v.push(Order { id: ord.id * 100 + i as u64, task, trigger, issued_at: if i == 0 { ord.issued_at } else { base + 0.001 * i as f64 }, ..ord.clone() });
    }
    v
}

/// The trigger of a phase line `a`-`b` for `unit`, oriented so that `from` (where the unit
/// starts) is on its near side (rb-core `Trigger::OnLine`: the far side is left of a→b).
fn phase_line(unit: UnitId, a: V2, b: V2, from: V2) -> Trigger {
    let (a, b) = if (b - a).cross(from - a) > 0.0 { (b, a) } else { (a, b) };
    Trigger::OnLine { unit, a, b }
}

/// A commander's plan (`[force.plan]`, docs/16): in his belief, his own order (an assault on
/// the main effort's objective), the rally point and the reserve's tasks held on order
/// (`Trigger::OnCode(rb_doctrine::company::ON_ORDER)`), and each sub-unit's first task;
/// briefed, the sub-units' leaders hold their first tasks too (given at the orders group a
/// minute before the start), else he gives them when the run starts. `briefed` on the force:
/// every man of its headquarters holds the plan (any of them may succeed him).
fn plan(w: &mut World, u: UnitId, f: &ForceDef, p: &PlanDef) {
    let Some(cmdr) = w.unit_leader(u) else { return };
    let subs = sub_units(w, u, f);
    let at = if p.briefed { -60.0 } else { 0.0 };
    let on_order = Trigger::OnCode(rb_doctrine::company::ON_ORDER);
    let main = p.main_obj();
    let shift_flare = pack::current().signals(w.unit(u).side).flare_code(rb_core::c2::Command::ShiftFire);
    let mut k = 0u64;
    let mut mk = |to: UnitId, task: Task, trigger: Trigger| {
        k += 1;
        Order { id: 7_000_000_000 + 1000 * u.0 as u64 + k, issuer: cmdr, to, task, trigger, fire_at_will: true, issued_at: at }
    };
    let mission = mk(u, Task::Assault { obj: main }, Trigger::Now);
    w.unit_mut(u).orders.push(mission.clone());
    let mut held = vec![mission, mk(u, Task::Rally { at: p.rally.unwrap_or(f.at) }, on_order.clone())];
    for t in &p.tasks {
        let su = subs[t.sub];
        let first = match t.role {
            PlanRole::Assault => t.obj.map(|obj| Task::Assault { obj }),
            PlanRole::BaseOfFire | PlanRole::Reserve => t.fire.map(|(pos, target)| Task::SupportByFire { pos, target }),
        };
        // (the lift and the phase line's signal: docs/16 §2.3)
        let mut sub_orders = vec![];
        if let Some(task) = first {
            sub_orders.push(mk(su, task, Trigger::Now));
        }
        if let Some((pos, target)) = t.fire {
            let to = t.shift.unwrap_or_else(|| target + (target - pos).norm() * 100.0);
            let lift = Task::SupportByFire { pos, target: to };
            if let Some(c) = shift_flare { sub_orders.push(mk(su, lift.clone(), Trigger::OnCode(c))); }
            if let Some(at) = t.lift_s { sub_orders.push(mk(su, lift, Trigger::AtTime(at))); }
        }
        if let Some((a, b)) = t.phase_line {
            let from = w.unit_leader(su).map_or(f.at, |l| w.person(l).pos);
            sub_orders.push(mk(su, Task::Signal { cmd: rb_core::c2::Command::ShiftFire }, phase_line(su, a, b, from)));
        }
        for o in sub_orders {
            held.push(o.clone());
            if p.briefed {
                if let Some(l) = w.unit_leader(su) {
                    w.unit_mut(su).orders.push(o.clone());
                    w.person_mut(l).belief.orders.push(o);
                }
            }
        }
        if t.role == PlanRole::Reserve {
            for v in &t.via { held.push(mk(su, Task::Move { to: *v, formation: Formation::Column, pace: rb_core::person::Pace::Quick }, on_order.clone())); }
            held.push(mk(su, Task::Assault { obj: t.obj.unwrap_or(main) }, on_order.clone()));
        }
    }
    let to = if f.briefed { w.unit(u).members.clone() } else { vec![cmdr] };
    for m in to { w.person_mut(m).belief.orders.extend(held.iter().cloned()); }
}

fn give_sub(w: &mut World, u: UnitId, s: &SubunitDef) {
    give(w, u, &s.orders, s.briefed, s.at, s.facing);
    // (a table platoon's squads come first among the units under it, then written-out sub-units)
    let kids: Vec<UnitId> = w.units.iter().filter(|x| x.parent == Some(u)).map(|x| x.id).collect();
    let skip = kids.len() - s.subunits.len();
    for (x, c) in s.subunits.iter().zip(&kids[skip..]) { give_sub(w, *c, x); }
}

/// The world of a scenario file: forces in file order (one setup stream for all: each force's
/// body, the men added to it, its sub-units), then each force's formation, posture, limits and
/// places, firing ports and the gaps cut after them, orders, alerts, then the area fire, smoke
/// and flares.
pub fn world(def: &ScenarioDef, cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let era = pack::current();
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    // Some authored features depend on where the roster starts. They too
    // belong to the common starting map, even when far from the reader.
    w.terrain.rules.believed_maps = false;
    w.initial_positions = def.initial_positions;
    w.sides = era.sides.iter().enumerate().map(|(i, a)| SideInfo {
        name: def.side_names.as_ref().map_or(a.name, |names| names[i]).into(),
    }).collect();
    if let Some(v) = def.wind { w.wind = v; }
    w.blank_fire = def.blank_fire;
    if let Some(l) = def.light {
        w.light.ambient = match l {
            LightDef::Level(x) => x,
            LightDef::Named("dark_night") => rb_senses::params::LIGHT_DARK_NIGHT.v(),
            LightDef::Named("moon") => rb_senses::params::LIGHT_MOON.v(),
            LightDef::Named(_) => rb_senses::params::LIGHT_DAY.v(),
        };
    }
    if let Some(db) = def.ambient_db { w.noise.ambient_db = db; }
    if let Some(lc) = def.light_change {
        let to = match lc.to {
            LightDef::Level(x) => x,
            LightDef::Named("dark_night") => rb_senses::params::LIGHT_DARK_NIGHT.v(),
            LightDef::Named("moon") => rb_senses::params::LIGHT_MOON.v(),
            LightDef::Named(_) => rb_senses::params::LIGHT_DAY.v(),
        };
        w.light.change = Some(rb_core::world::LightChange { from: w.light.ambient, to, from_s: lc.from_s, to_s: lc.to_s });
    }
    // The sun (docs/11 `sun`): its direction at any time, for glare (rb-senses `sun_factor`).
    // The light level stays as `light` sets it.
    if let Some(s) = def.sun {
        w.light.sun = Some(rb_core::sun::Sun::new(s.lat_deg, s.lon_deg, s.year, s.month, s.day, s.local_h, s.utc_offset_h, s.north_deg));
    }
    if let Some(wd) = def.weather {
        use rb_core::world::Ground;
        let ground = match wd.ground { "dusty" => Ground::Dusty, "wet" => Ground::Wet, "mud" => Ground::Mud, _ => Ground::Normal };
        w.weather = rb_core::world::Weather { rain_mm_h: wd.rain_mm_h, ground, visibility_m: wd.visibility_m, obscurant: wd.obscurant, sgr: wd.sgr };
        // Rain on the ground and the leaves masks sound (docs/23): its noise is added (as power)
        // to the ambient level.
        w.noise.ambient_db = crate::kernel::weather::with_rain_noise(w.noise.ambient_db, wd.rain_mm_h);
    }
    // Cues (docs/11 §2.7): the file's, then one for each `arrive_s`.
    let (att, def_side) = (Side(def.outcome.attacker), if def.outcome.attacker == 0 { Side(1) } else { Side(0) });
    for q in &def.cues { w.arrivals.cues.push(rb_core::arrival::CueState { label: q.name.to_string(), when: q.when.iter().map(|c| cue(c, att, def_side)).collect(), met_at: None, seen: vec![] }); }
    let cue_of = |w: &mut World, a: ArriveDef, label: &str| match a {
        ArriveDef::Cue(k) => k,
        ArriveDef::At(s) => { w.arrivals.cues.push(rb_core::arrival::CueState { label: format!("{label}: arrive_s"), when: vec![rb_core::arrival::Cue::After(s)], met_at: None, seen: vec![] }); w.arrivals.cues.len() - 1 }
    };
    let mut built = vec![];
    let mut later = Later::default();
    {
        let mut b = Builder::new(&mut w);
        for f in &def.forces {
            let c = force_cfg(f.quality.as_ref(), f.side, cfg);
            let side = Side(f.side);
            let q = c.quality(side);
            let (p0, k0) = (b.w.persons.len(), later.ready.len());
            b.approach_load = f.approach_load;
            let u = match &f.body {
                Body::Platoon { org, frontage_m, fit } => build_platoon(&mut b, org, f.at, f.facing, *frontage_m, *fit, &c),
                Body::SquadFile { org } => squad_file(&mut b, org, f.at, f.facing, &c),
                Body::Formed { id, companies, per_row } => {
                    let mut body = rb_data::formed::formed(era.pack, id).unwrap_or_else(|e| panic!("pack {}: {e}", era.pack.id));
                    // A reusable organisation can stand for several wings at
                    // once. Prefix each subordinate with its own parent's name.
                    if let Some(name) = f.name { body.name = name; }
                    let n = companies.unwrap_or(body.companies.len());
                    let task = f.orders[0].task.clone();
                    let facing = f.facing;
                    match rb_data::mounted::mounted(era.pack, id).unwrap_or_else(|e| panic!("pack {}: {e}", era.pack.id)) {
                        Some(m) => crate::scenario_mounted::squadrons(&mut b, &body, &m, n, side, f.at, facing, per_row.unwrap_or(n), q, &move |a: V2| task.resolve(a, facing)),
                        None => scenario_formed::battalion(&mut b, &body, n, side, f.at, facing, per_row.unwrap_or(n), q, &move |a: V2| task.resolve(a, facing)),
                    }
                }
                body @ Body::Custom { .. } => custom(&mut b, body, side, None, q, &c),
            };
            rename(b.w, u, f.name, f.squad_prefix);
            for m in &f.men {
                let into = match m.squad { Some(k) => b.w.unit(u).children.get(k - 1).copied().unwrap_or_else(|| panic!("force {}: no squad {k}", f.label)), None => u };
                man(&mut b, into, m, q, &c, &mut later);
            }
            for s in &f.subunits { subunit(&mut b, s, side, u, q, &c, &mut later); }
            if let Some(r) = f.readiness { later.ready.insert(k0, (p0..b.w.persons.len(), r)); }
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
    for (id, s) in &later.postures { w.person_mut(*id).posture = *s; }
    for (f, (_, men)) in def.forces.iter().zip(&built) {
        for (p, at) in w.persons[men.clone()].iter_mut().zip(&f.place) { p.pos = *at; }
        for (p, s) in w.persons[men.clone()].iter_mut().zip(&f.place_postures) { p.posture = *s; }
    }
    // Firing ports at each man's place (all forces, in build order), then the gaps cut after them.
    for (f, (_, men)) in def.forces.iter().zip(&built) {
        if let Some(pt) = f.ports {
            let at: Vec<V2> = w.persons[men.clone()].iter().map(|p| V2::new(pt.x.unwrap_or(p.pos.x), pt.y.unwrap_or(p.pos.y))).collect();
            w.terrain.cut_gaps(pt.material, &at, pt.width_m);
        }
    }
    for g in &def.map.late_gaps { w.terrain.cut_gaps(g.material, &g.at, g.width_m); }
    for (f, (u, _)) in def.forces.iter().zip(&built) {
        if !f.commands { w.unit_mut(*u).children.clear(); }
    }
    // A formed body under another force's leader (`under`): its staff becomes a sub-unit of
    // that force's unit (docs/22 §6).
    for (f, (u, _)) in def.forces.iter().zip(&built) {
        let Some(l) = f.under else { continue };
        let k = def.forces.iter().position(|g| g.label == l).unwrap_or_else(|| panic!("force {}: under {l:?}: no force with that label", f.label));
        let sup = built[k].0;
        w.unit_mut(*u).parent = Some(sup);
        if !w.unit(sup).children.contains(u) { w.unit_mut(sup).children.push(*u); }
    }
    for (f, (u, _)) in def.forces.iter().zip(&built) {
        if matches!(f.body, Body::Formed { .. }) { continue } // (briefed when built)
        give(&mut w, *u, &f.orders, f.briefed, f.at, f.facing);
        for so in &f.squad_orders {
            let sq = *built_squads(&w, *u, f).get(so.squad - 1).unwrap_or_else(|| panic!("force {}: no squad {}", f.label, so.squad));
            give(&mut w, sq, &so.orders, so.briefed, f.at, f.facing);
        }
        let subs = sub_units(&w, *u, f);
        for (s, su) in f.subunits.iter().zip(subs) { give_sub(&mut w, su, s); }
        if let Some(p) = &f.plan { plan(&mut w, *u, f, p); }
        if !f.timetable.is_empty() {
            let steps: Vec<(f64, Task, bool)> = f.timetable.iter().map(|(at, o)| (*at, o.task.resolve(f.at, f.facing), o.fire_at_will)).collect();
            timetable(&mut w, *u, &steps);
        }
    }
    // Readiness (docs/37 §10), only while rb-senses' READINESS switch is on: the force's, then
    // its sub-units', then each man's own (in that order, outer first: the inner one wins).
    if rb_senses::params::READINESS.v() != 0.0 {
        for (r, x) in std::mem::take(&mut later.ready) { for p in &mut w.persons[r] { p.nerve.readiness = x; } }
    }
    for (id, t) in &later.alerts {
        let p = w.person_mut(*id);
        p.belief.under_fire_at = Some(-5.0);
        p.belief.threat_bearing = Some((*t - p.pos).angle());
    }
    let leader = |w: &World, i: usize| w.unit_leader(built[i].0).unwrap_or_else(|| panic!("force {}: no leader to fire or light", def.forces[i].label));
    for f in &def.fires {
        let by = leader(&w, f.by);
        w.fires.push(AreaFire { by, munition: era.munition(f.munition).clone(), a: f.a, b: f.b, start: f.start_s, end: f.end_s, rounds_per_min: f.rounds_per_min, sd_along_m: f.sd_along_m, sd_across_m: f.sd_across_m });
    }
    for s in &def.smoke {
        w.smoke.push(SmokeCloud { kind: s.kind, source: None, pos: s.at, sigma_m: s.sigma_m, height_m: s.height_m, centre_depth: s.centre_depth, born: s.born_s, emit_until: s.emit_until_s });
    }
    for f in &def.flares {
        let by = leader(&w, f.by);
        w.light.flares.push(Flare { at: f.at, from: f.from_s, until: f.until_s, radius_m: f.radius_m, level: f.level, by });
    }
    // Arrivals (docs/11 §2.7): the men and vehicles of each wait off the field until its cue
    // (held last, after everything placed at their places is built).
    let mut arriving: Vec<(ArriveDef, &str, Vec<PersonId>, Vec<rb_core::platform::PlatformId>)> = vec![];
    for (f, (_, men)) in def.forces.iter().zip(&built) {
        if let Some(a) = f.arrive { arriving.push((a, f.label, men.clone().map(|i| PersonId(i as u32)).collect(), vec![])); }
    }
    for pd in &def.platforms {
        let (k0, p0) = (w.platforms.len(), w.persons.len());
        platform(&mut w, pd, cfg);
        if let Some(a) = pd.arrive { arriving.push((a, pd.label, (p0..w.persons.len()).map(|i| PersonId(i as u32)).collect::<Vec<_>>(), (k0..w.platforms.len()).map(|k| rb_core::platform::PlatformId(k as u32)).collect::<Vec<_>>())); }
    }
    crate::scenario_eng::finish(&mut w, def);
    for (a, label, men, pls) in arriving {
        let k = cue_of(&mut w, a, label);
        rb_core::arrival::Arrivals::hold(&mut w, label, k, &men, &pls);
    }
    // Brief the starting roster once, including vehicle crews. As with the
    // position briefing, later arrivals miss it. The same fixed sector goes
    // to every recipient, independent of either side's location.
    for estimate in &def.enemy_estimates {
        for i in 0..w.persons.len() {
            let p = &w.persons[i];
            if p.side != Side(estimate.side) || w.arrivals.held(i) { continue }
            if estimate.leaders_only && w.unit_leader(p.unit) != Some(p.id) { continue }
            w.persons[i].belief.expectation = Some(estimate.expectation);
        }
    }
    w.terrain.rules.believed_maps = terrain.rules.believed_maps;
    w
}

/// A cue's condition on the field (rb-core `arrival::Cue`), its side resolved.
fn cue(c: &Cond, att: Side, def: Side) -> rb_core::arrival::Cue {
    use rb_core::arrival::Cue;
    let side = |r: SideRef| match r { SideRef::Attacker => att, SideRef::Defender => def, SideRef::Index(i) => Side(i) };
    match *c {
        Cond::After(t) => Cue::After(t),
        Cond::Near { side: s, within_m, at_least, at } => Cue::Near { side: side(s), at: at.expect("a cue's near has its at (rb-data)"), within_m, at_least },
        Cond::Clear { side: s, within_m, at } => Cue::Clear { side: side(s), at: at.expect("a cue's clear has its at (rb-data)"), within_m },
        Cond::AbleBelow { side: s, share } => Cue::AbleBelow { side: side(s), share },
        Cond::KnockedOut { side: s, at_least } => Cue::KnockedOut { side: side(s), at_least },
        Cond::FiredOn { side: s, at, within_m } => Cue::FiredOn { side: side(s), at, within_m },
        Cond::Breached { at, within_m } => Cue::Breached { at, within_m },
        ref c => panic!("{c:?} is not a cue's condition (rb-data CUE_CONDS)"),
    }
}

/// A vehicle and its crew (docs/14): the crew a unit of its own (commander first: its leader),
/// each man in his seat, aboard; the unit's orders or timetable.
fn platform(w: &mut World, pd: &PlatformDef, cfg: &ScenarioConfig) {
    use rb_core::platform::*;
    let tyid = w.catalogue.find_platform(pd.ty).unwrap_or_else(|| panic!("platform {}: no vehicle type {:?} in the pack", pd.label, pd.ty));
    let ty = w.catalogue.platform(tyid).clone();
    let side = Side(pd.side);
    let c = force_cfg(pd.quality.as_ref(), pd.side, cfg);
    let q = c.quality(side);
    let pid = PlatformId(w.platforms.len() as u32);
    let name = pd.name.or((!pd.label.is_empty()).then_some(pd.label)).map(str::to_string).unwrap_or_else(|| format!("{} {}", ty.name, pid.0 + 1));
    // A towed gun's detachment carry rifles and carbines (docs/21), a vehicle crew machine pistols.
    let weapon = pd.crew_weapon.unwrap_or(match (ty.gun.is_some(), pd.side == 0) { (true, true) => "M1 carbine", (true, false) => "Kar 98k", (false, true) => "M1A1 Thompson", (false, false) => "MP 40" });
    let n = if pd.target { 0 } else { pd.crew.map_or(ty.slots.len(), |k| (k as usize).min(ty.slots.len())) };
    // Seats filled in order of importance: commander, driver, gunner, loader, the rest.
    let rank = |r: SlotRole| match r { SlotRole::Commander => 0, SlotRole::Driver => 1, SlotRole::Gunner => 2, SlotRole::Loader => 3, _ => 4 };
    let mut seats: Vec<usize> = (0..ty.slots.len()).collect();
    seats.sort_by_key(|&s| rank(ty.slots[s].role));
    seats.truncate(n);
    seats.sort_by_key(|&s| (ty.slots[s].role != SlotRole::Commander, s));
    let mut pl = Platform::new(pid, tyid, &ty, name.clone(), side, pd.at, pd.facing);
    pl.target = pd.target;
    if n == 0 { w.platforms.push(pl); return }
    let u;
    {
        let mut b = Builder::new(w);
        let sig = if cfg.no_whistles { Default::default() } else { pack::current().signals(side) };
        u = b.unit(&name, side, Echelon::Squad, None, sig, q);
        for &s in &seats {
            let billet = match ty.slots[s].role { SlotRole::Commander => Billet::Commander, SlotRole::Gunner => Billet::Gunner, SlotRole::Loader => Billet::Loader, SlotRole::Driver => Billet::Driver, SlotRole::BowGunner => Billet::BowGunner, SlotRole::Passenger => Billet::Rifleman };
            let id = b.person(u, billet, weapon, 2, 0, pd.at, pd.facing, q);
            pl.crew[s] = Some(id);
        }
    }
    pl.unit = Some(u);
    // A towed gun (docs/21): its detachment stand at their posts on foot, kneeling, not aboard; the
    // gun limbered or in action, dug into a gun pit, camouflaged.
    if let (Some(spec), true) = (ty.gun, pl.gun.is_some()) {
        let dug = pd.dug_in && !pd.limbered;
        if let Some(gs) = pl.gun.as_mut() {
            if pd.limbered { gs.mode = GunMode::Limbered; }
            gs.camouflaged = pd.camouflaged;
            gs.dug_in = dug;
        }
        if dug {
            pl.sink_m = spec.dug_sink_m.v();
            // An anti-tank gun's pit is shallow, its spoil spread low in front so the barrel
            // clears it over the whole traverse (FM 5-15, 1944: the gun "just clear of the
            // ground"; grade D): ~6 m across, `dug_sink_m` deep, a 0.25 m parapet.
            // A guided missile's launcher is no gun with its detachment about it: its operator
            // guides from his own post away from the rails (the Malyutka's control box up to 15 m
            // off, TRADOC Bulletin 2 pp. 8-10) and sights over the launcher's place, so its
            // scrape is the launcher's size, 0.5 m about it, the spoil (its volume) a low ring of
            // the parapet's width (geometry; the 0.5 m D). Before, the gun pit's 0.25 m parapet
            // 6 m across hid the field from a kneeling operator behind it (El Firdan: two missiles
            // flown blind, short by 5 cm; docs/65 §65.18.4).
            let guided = ty.mounts.iter().any(|m| match &m.armament { rb_core::platform::Armament::Gun { rounds, .. } => rounds.iter().any(|r| w.catalogue.round(r.0).guidance.is_some()), _ => false });
            let (width, parapet) = if guided {
                let width = ty.hull.length_m.max(ty.hull.width_m) + 2.0 * 0.5;
                let (r, pw) = (0.5 * width, rb_core::terrain::PARAPET_WIDTH_M);
                (width, spec.dug_sink_m.v() * r * r / ((r + pw) * (r + pw) - r * r))
            } else { (6.0, 0.25) };
            w.terrain.excavations.push(rb_core::terrain::Excavation::new(rb_core::terrain::ExcavationKind::GunPit, vec![pd.at], width, spec.dug_sink_m.v(), parapet, false, 0.0));
        }
        let men: Vec<(usize, rb_core::PersonId)> = pl.crew.iter_mut().enumerate().filter_map(|(s, c)| c.take().map(|id| (s, id))).collect();
        for (s, id) in men {
            let at = pl.to_world(&ty, Part::Hull, ty.slots[s].seat).xy();
            let pm = w.person_mut(id);
            pm.pos = at; pm.posture = Posture::Kneeling; pm.facing = pd.facing;
        }
        w.platforms.push(pl);
        give(w, u, &pd.orders, true, pd.at, pd.facing);
        return;
    }
    if pd.hatch_open { for (s, sl) in ty.slots.iter().enumerate() { if sl.hatch && sl.role == SlotRole::Commander { pl.hatch_open[s] = true; } } }
    w.aboard.resize(w.persons.len(), None);
    for (s, c) in pl.crew.iter().enumerate() {
        if let Some(c) = c { w.aboard[c.0 as usize] = Some(Aboard { platform: pid, slot: s as u8 }); w.person_mut(*c).posture = Posture::Kneeling; }
    }
    if pd.phone { w.phones.push(pid); }
    w.platforms.push(pl);
    // Every crewman holds the orders (any of them may have to command the vehicle).
    give(w, u, &pd.orders, true, pd.at, pd.facing);
    if !pd.timetable.is_empty() {
        let steps: Vec<(f64, Task, bool)> = pd.timetable.iter().map(|(at, o)| (*at, o.task.resolve(pd.at, pd.facing), o.fire_at_will)).collect();
        timetable(w, u, &steps);
        let held = w.unit(u).orders.clone();
        let leader = w.unit_leader(u);
        for m in w.unit(u).members.clone() { if Some(m) != leader { w.person_mut(m).belief.orders.extend(held.iter().cloned()); } }
    }
}

/// The squads a table built for a force (its first children, before written-out sub-units),
/// read from the units' parents (`commands = false` clears the list of children).
fn built_squads(w: &World, u: UnitId, f: &ForceDef) -> Vec<UnitId> {
    let kids: Vec<UnitId> = w.units.iter().filter(|x| x.parent == Some(u)).map(|x| x.id).collect();
    kids[..kids.len() - f.subunits.len()].to_vec()
}
/// The written-out sub-units of a force, in file order.
fn sub_units(w: &World, u: UnitId, f: &ForceDef) -> Vec<UnitId> {
    let kids: Vec<UnitId> = w.units.iter().filter(|x| x.parent == Some(u)).map(|x| x.id).collect();
    kids[kids.len() - f.subunits.len()..].to_vec()
}

/// The first of a scenario's named end conditions that holds (`crate::outcome` for a scenario
/// with `ends`). The counts are those of the built-in rules: able = can act and not a casualty;
/// `able_below` also leaves out the broken (`Sim::side_able`).
pub fn outcome(sim: &Sim, sc: &Scenario, ends: &[End], limit: f64) -> Option<Outcome> {
    end_rule(sim, sc, ends, limit).map(|i| result(&ends[i]))
}

/// The outcome an end rule gives.
pub fn result(e: &End) -> Outcome {
    match e.result {
        "attacker_took_objective" => Outcome::AttackerTookObjective,
        "defender_held" => Outcome::DefenderHeld,
        "attacker_broken" => Outcome::AttackerBroken,
        "defender_broken" => Outcome::DefenderBroken,
        "withdrew" => Outcome::Withdrew,
        _ => Outcome::TimeLimit,
    }
}

/// The index of the first of a scenario's named end conditions that holds (see `outcome`).
pub fn end_rule(sim: &Sim, sc: &Scenario, ends: &[End], limit: f64) -> Option<usize> {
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
        Cond::VehiclesNear { side: s, within_m, at_least, at_most } => {
            let count = w.platforms.iter().filter(|pl| {
                pl.side == side(s) && !pl.target && !pl.knocked_out && pl.pos.dist(sc.objective) < within_m
            }).count();
            (at_least..=at_most).contains(&count)
        }
        Cond::WithdrawalDue => {
            let due = w.units.iter().filter(|u| u.side == att).flat_map(|u| u.orders.iter()).filter_map(|o| match o.trigger { Trigger::AtTime(at) => Some(at), _ => None }).fold(0.0, f64::max);
            w.t >= due
        }
        Cond::KnockedOut { side: s, at_least } => w.platforms.iter().filter(|pl| pl.side == side(s) && pl.knocked_out).count() >= at_least,
        // (a cue's only: rb-data CUE_CONDS; never an end rule's)
        Cond::FiredOn { .. } | Cond::Breached { .. } => false,
        Cond::AtRest { side: s, after_s } => {
            let s = side(s);
            let scheduled = w.units.iter().any(|u| u.orders.iter().any(|o| matches!(o.trigger, Trigger::AtTime(at) if at > w.t))) || w.arrivals.pending();
            w.t >= after_s && !scheduled && !w.persons.iter().any(|p| p.side == s && p.can_act() && (p.moving() || p.move_to.is_some() || matches!(p.busy, Busy::Speaking { .. })))
        }
    };
    ends.iter().position(|e| {
        if sc.course.is_some() && e.result == "attacker_took_objective" && !sim.grounds.as_ref().is_some_and(|g| g.finished()) {
            return false;
        }
        if sc.casualty_transfer.is_some() && e.result == "attacker_took_objective" && !sim.casualty_transfer_delivered() {
            return false;
        }
        e.when.iter().all(&holds)
    })
}

/// Checks of a pack's scenario files that need the pack loaded (`rb check-pack`): parse errors,
/// troop quality names, names shared with another scenario. Each problem as one line.
pub fn check(pack: &'static Pack) -> (usize, Vec<String>) {
    let mut errs: Vec<String> = vec![];
    let defs: Vec<ScenarioDef> = rb_data::scenario::all(pack).into_iter().filter_map(|r| r.map_err(|e| errs.extend(e.0.lines().map(str::to_string))).ok()).collect();
    let rust: Vec<&'static str> = crate::scenarios::collect().iter().map(|s| s.name).collect();
    for (i, d) in defs.iter().enumerate() {
        let era = (crate::pack::current().pack.id == pack.id).then(crate::pack::current);
        for (k, f) in d.forces.iter().enumerate() {
            let fc = format!("{}: force[{}]", d.path, k + 1);
            let mut quals: Vec<&QualityDef> = f.quality.iter().collect();
            let mut men: Vec<&ManDef> = f.men.iter().collect();
            let mut stack: Vec<&SubunitDef> = f.subunits.iter().collect();
            while let Some(s) = stack.pop() { quals.extend(s.quality.iter()); men.extend(s.men.iter()); stack.extend(s.subunits.iter()); }
            for q in quals { if let QualityDef::Named(q) = q { if Quality::named(q).is_none() { errs.push(format!("{fc}.quality: {q:?}: one of trained, green, veteran")) } } }
            let Some(era) = era else { continue };
            for m in men { if era.catalogue.find(m.weapon).is_none() { errs.push(format!("{fc}.man: weapon {:?} is not in the pack's catalogue", m.weapon)) } }
            let sig = era.signals(Side(f.side));
            for o in f.orders.iter().chain(f.squad_orders.iter().flat_map(|s| &s.orders)) {
                if let TriggerDef::Code(c) = o.trigger { if sig.whistle_code(c).is_none() { errs.push(format!("{fc}: on_code {c:?}: the side's signal plan has no whistle code for it")) } }
            }
        }
        if let Some(era) = (crate::pack::current().pack.id == pack.id).then(crate::pack::current) {
            for (k, fd) in d.fires.iter().enumerate() { if !era.munitions.iter().any(|m| m.name == fd.munition) { errs.push(format!("{}: fire[{}].munition: {:?} is not a munition of the pack", d.path, k + 1, fd.munition)) } }
        }
        if rust.contains(&d.name) { errs.push(format!("{}: name {}: also a Rust scenario (src/scenarios); rename one", d.path, d.name)) }
        if defs[..i].iter().any(|e| e.name == d.name) { errs.push(format!("{}: name {}: given twice in this pack", d.path, d.name)) }
    }
    (defs.len(), errs)
}

#[test]
fn row_filter_preserves_overlapping_layers_holes_and_exact_edges() {
    use rb_core::terrain::Going;
    use rb_data::expr::Expr;
    use rb_data::scenario::{Area, Vegetation};

    let pack = rb_data::builtin("1944").unwrap();
    let (path, table) = pack.scenarios.iter().find(|(s, _)| s.ends_with("/drill-ground-relay.toml")).unwrap();
    let mut m = rb_data::scenario::parse(pack, path, table).unwrap().map;
    let formula = |s: &str| Area::Formula(Expr::parse(s).unwrap());
    let rect = |x, y, h| vec![V2::new(x,y), V2::new(x+h,y), V2::new(x+h,y+h), V2::new(x,y+h)];
    m.vegetation = vec![
        Vegetation { area: formula("8 <= y && x < 39 && y <= 60"), optics: Some((12., 0.4)), going: Going::kind("forest") },
        Vegetation { area: Area::polygon(rect(10.,14.,32.), vec![rect(18.,22.,6.)]), optics: None, going: Going::kind("track") },
        Vegetation { area: formula("(x == 12 || x == 20) && 32 >= y && y >= 12"), optics: Some((1.5, 0.1)), going: None },
        Vegetation { area: formula("y > 62 || x + y <= 15"), optics: Some((0.7, 0.03)), going: Going::kind("crops") },
    ];
    m.water = vec![(formula("y == 26"), 0.7)];
    m.bridges = vec![(V2::new(28.,24.), V2::new(28.,28.), 2.)];
    let t = terrain(&m);
    // Independent scan of all layers, with no row or column filtering.
    for j in 0..t.ny { for i in 0..t.nx {
        let k = j * t.nx + i;
        let (x, y) = (i as f64 * m.cell_m, j as f64 * m.cell_m);
        let mut optics = (0., 0.);
        let mut going = None;
        for v in &m.vegetation {
            if v.area.holds(x, y) { optics = v.optics.unwrap_or(optics); going = v.going; }
        }
        if y == 26. { going = Some(Going { ground: rb_core::terrain::wade_foot(0.7), ..Going::OPEN }); }
        if x == 28. && (24.0..=28.0).contains(&y) { going = Going::kind("road"); }
        assert_eq!((t.veg_height_m[k], t.veg_extinction[k]), optics, "at ({x},{y})");
        assert_eq!(t.water_m[k], if y == 26. { 0.7 } else { 0. });
        let actual = t.going.get(k).copied().filter(|&v| v != 0).map(|v| t.goings[v as usize - 1]);
        assert_eq!(actual, going, "at ({x},{y})");
    }}
}
