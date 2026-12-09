//! raid-1916: a British trench raid on a German front-line trench at night, 1916 (era pack 1916,
//! docs/06 "The 1916 pack"). An exercise on the pattern of the 7th Bn CEF's Petite Douve raid
//! of 16/17 Nov 1915 (data/eras/1916/validation.toml), not a reconstruction of it: the Douve
//! crossing, the ground and the German dispositions of that night are not modelled.
//!
//! The scheme, as raid orders of 1915-16 set it out (Petite Douve operation order as quoted
//! secondhand; SS 135, Dec 1916; the bombing drill of "The Training and Employment of Bombers",
//! Sept 1916):
//! - Night (dark: rb-senses LIGHT_DARK_NIGHT). The German wire has been cut in two lanes by the
//!   artillery in the days before (gaps 5 m wide, grade D).
//! - t = 0: the raiding party (a commander's party of 5 and four bombing squads of 9, pack table
//!   `raid_party`) is lying out in front of its own wire, ~190 m from the German trench; a
//!   covering party with a Lewis gun lies out on the right flank. The squads walk forward, in
//!   file, to their staging points 85 m short of the trench, in front of the two gaps; in the
//!   last minute before ZERO four 18-pounders fire on the raided stretch.
//! - ZERO (t = 240 s): the bombardment lifts onto a box round the raided stretch (both flanks of
//!   the front trench and the support line behind) and stays there until after the withdrawal;
//!   the squads go in through the gaps, two at each, enter the trench and bomb along it (the
//!   trench-clearing drill of rb-doctrine `clearing`); Germans with the raiders on them and their
//!   nerve gone give themselves up (rb-doctrine `Individual::give_up`): the prisoners.
//! - WITHDRAW (ZERO + 15 min; Petite Douve withdrew "exactly twenty minutes" after the breach):
//!   the raid commander, at the western gap, gives the withdrawal by whistle (three blasts; at
//!   Petite Douve one long and three short) and every squad, briefed on the code, goes back
//!   through the gaps to its own trench; a man who has not heard it (the barrage drowns
//!   whistles) goes back by his watch a minute later.
//! - The garrison: a Zug of 28 and an MG 08 crew in the raided stretch (pack table
//!   `trench_platoon`), sentries at the parapet and the rest crouched in the bays.
//!
//! Not modelled (docs/06 "The 1916 pack"): dugouts (most of a garrison sat in deep dugouts by
//! night and was bombed in them), escorting the prisoners and carrying back the wounded (they
//! are counted where they are), melee (clubs, bayonets, knives), German flares and their SOS
//! barrage on no man's land, the field telephone to the battalion, wire cutting by hand.
//!
//! Expectations stated before the first run (an exercise, docs/03 standards): the party gets into
//! the trench in most runs, takes a few prisoners (the band is 1-15 a raid, Petite Douve 12),
//! loses well under a quarter of its strength, and is back out in its own lines in most runs.
use crate::scenario::prelude::*;

/// The 1916 pack's sides (data/eras/1916/pack.toml `sides = ["british", "german"]`).
pub const BRITISH: Side = Side(0);
pub const GERMAN: Side = Side(1);

/// The scenario (registered by crates/sim/build.rs).
pub fn scenario() -> Scenario {
    Scenario {
        name: "raid-1916", order: 110, status: Status::Ready,
        title: "Trench raid by night", subtitle: "Western Front · wire gaps, box barrage, bombing along the trench",
        section: Section::Battle, group: "", biome: None,
        summary: "Trench raid, Western Front 1916 (exercise after the Petite Douve raid of Nov 1915): a British raiding party of 52 crosses no man's land at night through wire gaps under a box barrage, bombs along the German front trench, takes prisoners and withdraws on the whistle",
        terrain: Arc::new(raid_terrain), build: Arc::new(raid), kind: Kind::Raid, ends: None, attacker: BRITISH, objective: RAID_OBJ, pack: "1916",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: None,
    }
}

/// German front trench: centre line y, ends x; its zig-zag (legs and swing), m (grade D: a
/// traversed fire trench with bays ~10 m long).
const TRENCH_Y: f64 = 300.0;
const TRENCH_X0: f64 = 40.0;
const TRENCH_X1: f64 = 320.0;
const TRENCH_LEGS: usize = 28;
const TRENCH_ZIG_M: f64 = 1.5;
/// German wire: one belt 15 m deep centred 30 m in front of the trench (grade D: a quiet-sector
/// belt of 1915-16; on the Somme in 1916 two belts each ~30 yd deep, secondary), with two lanes
/// cut by the artillery, 5 m wide (grade D).
const WIRE_Y: f64 = 270.0;
const WIRE_DEPTH_M: f64 = 15.0;
const GAPS_X: [f64; 2] = [150.0, 210.0];
const GAP_W_M: f64 = 5.0;
/// A man caught in uncut wire picks and cuts his way through at this speed, m/s (grade D: some
/// minutes for a belt 15 m deep).
const WIRE_PASS_MPS: f64 = 0.05;
/// British front trench (home) and own wire in front of it, with lanes opposite the gaps.
const HOME_Y: f64 = 40.0;
const OWN_WIRE_Y: f64 = 60.0;
/// Where the squads lie out at the start and where they stage before ZERO, y.
const START_Y: f64 = 85.0;
const STAGE_Y: f64 = 245.0;
/// Timetable, s.
const ZERO_S: f64 = 240.0;
const WITHDRAW_S: f64 = ZERO_S + 900.0;
/// A short, intense bombardment of the raided stretch just before ZERO (a "hurricane"
/// bombardment, s; grade D: many raids had none, relying on surprise, and opened the box at ZERO).
const HURRICANE_S: f64 = 60.0;
/// Time after the signal at which a man who did not hear it goes back by his watch, s (grade D).
const WATCH_GRACE_S: f64 = 60.0;
/// The box stays on until the party should be back, s after the withdrawal (grade D).
const BOX_AFTER_S: f64 = 300.0;
/// The raided stretch of the front trench, x.
const RAID_X0: f64 = 100.0;
const RAID_X1: f64 = 265.0;

pub const RAID_OBJ: V2 = V2 { x: 180.0, y: TRENCH_Y };

fn trench_trace() -> Vec<V2> {
    (0..=TRENCH_LEGS).map(|k| {
        let x = TRENCH_X0 + (TRENCH_X1 - TRENCH_X0) * k as f64 / TRENCH_LEGS as f64;
        V2::new(x, TRENCH_Y + if k % 2 == 0 { TRENCH_ZIG_M } else { -TRENCH_ZIG_M })
    }).collect()
}

fn trench_y_at(x: f64) -> f64 {
    let tr = trench_trace();
    tr.windows(2).find(|s| x <= s[1].x).map_or(TRENCH_Y, |s| s[0].y + (s[1].y - s[0].y) * ((x - s[0].x) / (s[1].x - s[0].x)).clamp(0.0, 1.0))
}

/// 360 × 420 m of flat, shell-torn ground between the lines (micro-relief of open farmland
/// doubled for the shell holes: grade D).
pub fn raid_terrain() -> Terrain {
    let mut t = Terrain::flat(360.0, 420.0, 4.0);
    t.relief_m = 2.0 * rb_core::terrain::RELIEF_OPEN_FIELD.v();
    t.excavations.push(Excavation::trench(trench_trace()));
    t.excavations.push(Excavation::trench(vec![V2::new(20.0, HOME_Y), V2::new(340.0, HOME_Y)]));
    let wire = |y: f64, depth: f64, gaps: Vec<(f64, f64)>| Obstacle { a: V2::new(10.0, y), b: V2::new(350.0, y), depth_m: depth, pass_speed_mps: WIRE_PASS_MPS, gaps };
    t.obstacles.push(wire(WIRE_Y, WIRE_DEPTH_M, GAPS_X.iter().map(|x| (x - 10.0, GAP_W_M)).collect()));
    t.obstacles.push(wire(OWN_WIRE_Y, 8.0, GAPS_X.iter().map(|x| (x - 10.0, GAP_W_M)).chain([(280.0, GAP_W_M)]).collect()));
    t
}

/// An order held by every man of the unit from the start (briefed and rehearsed before the raid).
/// The raiders hold their fire on the way across (no man fires before the trench is entered
/// unless fired on: raid orders of 1915-16, grade C), the garrison fires on anything it sees.
fn brief(w: &mut World, unit: UnitId, id: u64, task: Task, trigger: Trigger, issued_at: f64) {
    let leader = w.unit_leader(unit).expect("unit has a leader");
    let fire_at_will = !matches!(task, Task::Move { .. }) && !(w.unit(unit).side == BRITISH && matches!(task, Task::Defend { .. }));
    let o = Order { id, issuer: leader, to: unit, task, trigger, fire_at_will, issued_at };
    w.unit_mut(unit).orders.push(o.clone());
    for m in w.unit(unit).members.clone() { w.person_mut(m).belief.orders.push(o.clone()); }
}

/// 18-pounder fire on a line, at `guns` × `rpm` rounds a minute. Dispersion of a field gun at
/// ~2-3 km: 1 sd ~20 m in range and ~5 m in line (grade D: 50 % zones of 25-35 m in range).
fn fire(by: rb_core::PersonId, a: V2, b: V2, start: f64, end: f64, guns: f64, rpm: f64, range_along: bool) -> AreaFire {
    let (range_sd, line_sd) = (20.0, 5.0);
    AreaFire { by, munition: pack::current().munition("18-pdr HE").clone(), a, b, start, end, rounds_per_min: guns * rpm, sd_along_m: if range_along { range_sd } else { line_sd }, sd_across_m: if range_along { line_sd } else { range_sd } }
}

pub fn raid(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let era = pack::current();
    w.sides = era.sides.iter().map(|a| SideInfo { name: a.name.into() }).collect();
    w.light.ambient = rb_senses::params::LIGHT_DARK_NIGHT.v();
    let (brit, ger) = (BRITISH, GERMAN);
    let north = FRAC_PI_2;
    let south = -FRAC_PI_2;
    let (party, squads, cover, zug);
    {
        let mut b = Builder::new(&mut w);
        party = build_unit(&mut b, "raid_party", V2::new(180.0, START_Y), north, None, cfg);
        squads = b.w.unit(party).children.clone();
        // Covering party (Petite Douve: 2 NCOs and 9 men): a Lewis team and riflemen.
        let q = cfg.quality(brit);
        cover = b.unit("Covering party", brit, Echelon::Squad, Some(party), era.signals(brit), q);
        b.w.unit_mut(cover).formation = Formation::Line;
        let roster = [(Billet::SquadLeader, "SMLE Mk III", 50, 2), (Billet::AsstSquadLeader, "SMLE Mk III", 50, 2), (Billet::AutoRifleman, "Lewis gun", 376, 0), (Billet::AsstAutoRifleman, "SMLE Mk III", 50, 2), (Billet::AmmoBearer, "SMLE Mk III", 50, 2)];
        for (i, (bt, wp, sp, g)) in roster.into_iter().chain(std::iter::repeat_n((Billet::Rifleman, "SMLE Mk III", 50, 2), 6)).enumerate() {
            let j = b.jitter(0.5);
            b.person(cover, bt, wp, sp, g, V2::new(262.0 + i as f64 * 3.0, START_Y + 5.0) + j, north, q);
        }
        // The garrison.
        zug = build_unit(&mut b, "trench_platoon", RAID_OBJ, south, None, cfg);
        let mg_sq = b.w.unit(zug).children[2];
        let qg = cfg.quality(ger);
        for (bt, wp, sp) in [(Billet::MgGunner, "MG 08", 750), (Billet::MgAssistant, "Gewehr 98", 60), (Billet::MgAmmo, "Gewehr 98", 60)] {
            b.person(mg_sq, bt, wp, sp, 2, RAID_OBJ, south, qg);
        }
    }
    // The bombing squads take their orders from the raid's timetable, not from the raid
    // commander's plan: he keeps them as his unit's subordinates for his signals (a code
    // addressed to his unit reaches its sub-units), but makes no plan for them.
    w.unit_mut(party).children.clear();
    // Garrison in the trench, a man every ~5.5 m from the west end of the raided stretch, the
    // MG 08 in the middle of the eastern half; every fourth man a sentry at the parapet, the rest
    // crouched in the bays.
    let gs: Vec<_> = w.persons.iter().filter(|p| p.side == ger).map(|p| p.id).collect();
    let n = gs.len() as f64;
    for (i, id) in gs.iter().enumerate() {
        let p = w.person_mut(*id);
        let x = if p.billet.crew_served() || p.billet.traits().assistant_to == Some(Billet::MgGunner) { 232.0 + 3.0 * (i % 3) as f64 } else { RAID_X0 + 5.0 + (RAID_X1 - RAID_X0 - 10.0) * i as f64 / n };
        p.pos = V2::new(x, trench_y_at(x));
        p.posture = if i % 4 == 0 { Posture::Standing } else { Posture::Kneeling };
    }
    for p in w.persons.iter_mut().filter(|p| p.side == brit) { p.posture = Posture::Prone; }

    // Orders. Raid commander: forward to the western gap (the point of entry), then the
    // withdrawal at its time (which he signals: rb-doctrine `platoon`, a timetabled Withdraw).
    let home = |x: f64| V2::new(x, HOME_Y);
    brief(&mut w, party, 3000, Task::Move { to: V2::new(GAPS_X[0] - 6.0, WIRE_Y - WIRE_DEPTH_M), formation: Formation::File, pace: Pace::Walk }, Trigger::Now, 0.0);
    brief(&mut w, party, 3001, Task::Withdraw { to: home(180.0) }, Trigger::AtTime(WITHDRAW_S), 1.0);
    let fall_back = era.signals(brit).whistle_code(rb_core::c2::Command::FallBack).expect("1916 signal plan has a withdrawal code");
    for (k, sq) in squads.iter().enumerate() {
        let gx = GAPS_X[k / 2];
        // the two squads at a gap enter a few metres apart and bomb outward from it
        let ex = gx + if k % 2 == 0 { -4.0 } else { 4.0 };
        let id = 3100 + 10 * k as u64;
        brief(&mut w, *sq, id, Task::Move { to: V2::new(ex, STAGE_Y), formation: Formation::File, pace: Pace::Walk }, Trigger::Now, 0.0);
        brief(&mut w, *sq, id + 1, Task::Assault { obj: V2::new(ex, trench_y_at(ex)) }, Trigger::AtTime(ZERO_S), 1.0);
        brief(&mut w, *sq, id + 2, Task::Withdraw { to: home(gx) }, Trigger::OnCode(fall_back), 2.0);
        // Watches were synchronised before the raid: a man who has not heard the whistle (the
        // barrage drowns it) goes back at the time set for the withdrawal, a minute later.
        brief(&mut w, *sq, id + 3, Task::Withdraw { to: home(gx) }, Trigger::AtTime(WITHDRAW_S + WATCH_GRACE_S), 3.0);
    }
    brief(&mut w, cover, 3200, Task::Defend { pos: V2::new(285.0, 225.0), facing: north }, Trigger::Now, 0.0);
    brief(&mut w, cover, 3201, Task::Withdraw { to: home(280.0) }, Trigger::OnCode(fall_back), 2.0);
    // The garrison holds its trench; every man knows his place and the standing order to fire on
    // anything seen in front of the wire.
    brief(&mut w, zug, 3300, Task::Defend { pos: RAID_OBJ, facing: south }, Trigger::Now, 0.0);
    for (i, sq) in w.unit(zug).children.clone().into_iter().enumerate() {
        let x = RAID_X0 + (RAID_X1 - RAID_X0) * (i as f64 + 0.5) / 3.0;
        brief(&mut w, sq, 3310 + i as u64, Task::Defend { pos: V2::new(x, TRENCH_Y), facing: south }, Trigger::Now, 0.0);
    }

    // Artillery (the raid commander's fire plan with the supporting batteries): four 18-pounders on
    // the raided stretch in the minute before ZERO, then the box: two guns on each flank of the front trench and
    // six on the support line, 4 rounds a gun a minute (the 18-pounder's sustained rate, Farndale
    // via Wikipedia, secondary; the box guns at half that after ZERO + 5 min: grade D).
    let by = w.unit_leader(party).expect("raid commander");
    let end = WITHDRAW_S + BOX_AFTER_S;
    let front = (V2::new(RAID_X0 + 10.0, TRENCH_Y), V2::new(RAID_X1 - 10.0, TRENCH_Y));
    let (wf, ef) = ((V2::new(RAID_X0 - 25.0, TRENCH_Y - 10.0), V2::new(RAID_X0 - 25.0, TRENCH_Y + 50.0)), (V2::new(RAID_X1 + 25.0, TRENCH_Y - 10.0), V2::new(RAID_X1 + 25.0, TRENCH_Y + 50.0)));
    let support = (V2::new(RAID_X0 - 25.0, TRENCH_Y + 70.0), V2::new(RAID_X1 + 25.0, TRENCH_Y + 70.0));
    w.fires.push(fire(by, front.0, front.1, ZERO_S - HURRICANE_S, ZERO_S, 4.0, 4.0, false));
    for (a, b, guns, along) in [(wf.0, wf.1, 2.0, true), (ef.0, ef.1, 2.0, true), (support.0, support.1, 6.0, false)] {
        w.fires.push(fire(by, a, b, ZERO_S, ZERO_S + 300.0, guns, 4.0, along));
        w.fires.push(fire(by, a, b, ZERO_S + 300.0, end, guns, 2.0, along));
    }
    w
}
