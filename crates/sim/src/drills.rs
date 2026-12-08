//! Training field: drills without live fire, and the measures of "order" they are judged by.
//!
//! Each drill is a [`Kind::Exercise`] with no enemy on the field. It isolates basic technique
//! (movement in formation, formation changes on signal, halts, fire and movement, the platoon
//! attack) from battle: whatever disorder shows here is missing technique or tuning, not the
//! effect of fire. The same measures run on the combat scenarios (`rb drill --combat`) give the
//! decomposition "disorder already present in training" against "added by battle".
//!
//! **Blank fire.** A drill with fire sets `World::blank_fire`: weapons fire (report, muzzle
//! signature, rounds and grenades used, the shot heard by everyone in earshot) but the kernel
//! resolves no round, so there are no hits, near misses or fragments. It is a rule of the
//! resolution step, invisible to every controller (P3, P8): the men fire exactly as they would.
//!
//! **Notional enemy.** The enemy of a fire drill is a marked position the unit is briefed on (the
//! objective of its assault order, the target of its support-by-fire order), with no bodies on it:
//! nothing to see or hear, nothing that fires back. An OPFOR firing blanks would add detection and
//! react-to-contact, but also its own disorder; umpire-free and enemy-free comes first.
//!
//! **Timetables.** Formation changes, halts and resumptions are orders held by the unit's
//! leader from the start, each triggered at its time (an exercise briefed in advance: "at the
//! second phase line, wedge"). How the leader passes each change to his men (signal or
//! briefing) is his drill's business (doctrine `squad`, `platoon`).
//!
//! **Umpire.** The exercise controller may declare men casualties ([`Umpire`]): it sees truth
//! (it is not in the units), but acts only on bodies (a wound from the body model, or death). The
//! units learn of it as they would of a real casualty, by seeing him fall or hearing him call.
use crate::era1944;
use crate::scenario::*;
use crate::stats::{Outcome, RunSummary};
use crate::Sim;
use rb_core::body::{Consciousness, Mechanism, Region};
use rb_core::c2::{Order, Task, Trigger};
use rb_core::events::Event;
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::person::Pace;
use rb_core::ports::Hit;
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::world::World;
use rb_core::{PersonId, Rng, Side, UnitId, V2};
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

/// Start line and direction of every drill: the units start near y = 100 facing north.
const START_Y: f64 = 100.0;
/// Destination of the movement drills, m north of the start (~11 min at the walk).
const MOVE_M: f64 = 1000.0;
/// Marked objective of the fire drills: a squad's 300 m and a platoon's 450 m north.
const FM_OBJ: V2 = V2 { x: 300.0, y: 400.0 };
const ATTACK_OBJ: V2 = V2 { x: 300.0, y: 550.0 };
const MOVE_TO: V2 = V2 { x: 300.0, y: START_Y + MOVE_M };

pub fn is_drill(name: &str) -> bool { name.starts_with("drill-") }

/// The training field, 600 × 1300 m, open: farmland micro-relief and a long gentle rise.
pub fn field_open() -> Terrain {
    let mut t = Terrain::flat(600.0, 1300.0, 4.0);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v();
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        t.height_m[j * t.nx + i] = (0.004 * y + 0.6 * (x / 110.0).sin() * (y / 190.0).cos()) as f32;
    }}
    t
}

/// The training field with mixed ground on the line of march: a copse astride it, a field of
/// standing wheat, a stone wall and a hedgerow bank across it (walls do not stop movement in the
/// model), and a fold of ground.
pub fn field_mixed() -> Terrain {
    let mut t = field_open();
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        t.height_m[k] += (4.0 * (-((y - 820.0) / 60.0).powi(2)).exp()) as f32;
        if (x - 330.0).hypot(y - 330.0) < 45.0 { t.veg_height_m[k] = 8.0; t.veg_extinction[k] = 0.14; } // copse
        if (520.0..640.0).contains(&y) { t.veg_height_m[k] = 0.9; t.veg_extinction[k] = 0.04; } // wheat
    }}
    t.walls.push(Wall { a: V2::new(150.0, 450.0), b: V2::new(450.0, 452.0), height_m: 1.0, thickness_m: 0.5, material: Material::Stone });
    t.walls.push(Wall { a: V2::new(80.0, 900.0), b: V2::new(520.0, 900.0), height_m: 1.0, thickness_m: 1.8, material: Material::Earth });
    t.walls.push(Wall { a: V2::new(80.0, 900.0), b: V2::new(520.0, 900.0), height_m: 2.8, thickness_m: 1.5, material: Material::Hedge });
    t.cut_gaps(Material::Hedge, &[V2::new(300.0, 900.0)], 4.0);
    t
}

fn drill_world(cfg: &ScenarioConfig, terrain: &Terrain, blank: bool) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), era1944::catalogue());
    w.blank_fire = blank;
    w
}

/// A lone US rifle squad (12, FM 7-10 1944 roster, as in `us_platoon`) in file at its interval.
fn us_squad(b: &mut Builder, base: V2, cfg: &ScenarioConfig) -> UnitId {
    let q = cfg.us_quality;
    let sig = era1944::us_signals();
    let sq = b.unit("1st Squad", US, Echelon::Squad, None, sig, q);
    b.w.unit_mut(sq).formation = Formation::File;
    let roster: [(Billet, &str, u32); 12] = [(Billet::SquadLeader, "M1 rifle", 88), (Billet::AsstSquadLeader, "M1 rifle", 88), (Billet::Scout, "M1 rifle", 88), (Billet::Scout, "M1 rifle", 88),
        (Billet::AutoRifleman, "M1918A2 BAR", 220), (Billet::AsstAutoRifleman, "M1 rifle", 88), (Billet::AmmoBearer, "M1 rifle", 88),
        (Billet::Rifleman, "M1 rifle", 88), (Billet::Rifleman, "M1 rifle", 88), (Billet::Rifleman, "M1 rifle", 88), (Billet::Rifleman, "M1 rifle", 88), (Billet::Grenadier, "M1 rifle", 88)];
    for (i, (bt, wp, sp)) in roster.into_iter().enumerate() {
        let j = b.jitter(0.5);
        b.person(sq, bt, wp, sp, 2, base - V2::new(0.0, i as f64 * 10.0) + j, FRAC_PI_2, q);
    }
    sq
}

/// A lone German Gruppe (10, as in `german_platoon`) in Reihe at its interval.
fn ger_gruppe(b: &mut Builder, base: V2, cfg: &ScenarioConfig) -> UnitId {
    let q = cfg.ger_quality;
    let sig = era1944::german_signals();
    let sq = b.unit("1. Gruppe", GER, Echelon::Squad, None, sig, q);
    b.w.unit_mut(sq).formation = Formation::File;
    let roster: [(Billet, &str, u32); 10] = [(Billet::SquadLeader, "MP 40", 160), (Billet::AsstSquadLeader, "Kar 98k", 60), (Billet::MgGunner, "MG 42", 900), (Billet::MgAssistant, "Kar 98k", 60), (Billet::MgAmmo, "Kar 98k", 60),
        (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60)];
    for (i, (bt, wp, sp)) in roster.into_iter().enumerate() {
        let j = b.jitter(0.5);
        b.person(sq, bt, wp, sp, 3, base - V2::new(0.0, i as f64 * 10.0) + j, FRAC_PI_2, q);
    }
    sq
}

/// Orders held by `unit`'s leader from the start, each in force from its time (the exercise
/// briefing). `issued_at` is the trigger time, so the latest triggered is the one in force.
fn timetable(w: &mut World, unit: UnitId, steps: &[(f64, Task)]) {
    let leader = w.unit_leader(unit).expect("unit has a leader");
    for (k, (at, task)) in steps.iter().enumerate() {
        let trigger = if *at <= 0.0 { Trigger::Now } else { Trigger::AtTime(*at) };
        let o = Order { id: 5000 + 100 * unit.0 as u64 + k as u64, issuer: leader, to: unit, task: task.clone(), trigger, fire_at_will: true, issued_at: *at };
        w.unit_mut(unit).orders.push(o.clone());
        w.person_mut(leader).belief.orders.push(o);
    }
}

fn mv(f: Formation) -> Task { Task::Move { to: MOVE_TO, formation: f, pace: Pace::Walk } }

/// US squad timetable (FM 21-100, 1941; FM 22-5; FM 7-10, 1944): squad column, wedge, halt,
/// resume, as skirmishers, column. German (H.Dv. 130/2a): Reihe, Schützenkette, halt, resume,
/// Reihe. Both squad drills use the same times.
fn squad_steps(side: Side) -> Vec<(f64, Task)> {
    let open = if side == US { Formation::Wedge } else { Formation::Skirmish };
    vec![(0.0, mv(Formation::File)), (120.0, mv(open)), (240.0, Task::Halt), (270.0, mv(open)), (330.0, mv(Formation::Skirmish)), (450.0, mv(Formation::File))]
}

fn squad_drill(cfg: &ScenarioConfig, terrain: &Terrain, side: Side) -> World {
    let mut w = drill_world(cfg, terrain, false);
    let sq = { let mut b = Builder::new(&mut w); if side == US { us_squad(&mut b, V2::new(300.0, START_Y), cfg) } else { ger_gruppe(&mut b, V2::new(300.0, START_Y), cfg) } };
    timetable(&mut w, sq, &squad_steps(side));
    w
}
pub fn drill_squad_us(cfg: &ScenarioConfig, t: &Terrain) -> World { squad_drill(cfg, t, US) }
pub fn drill_squad_ger(cfg: &ScenarioConfig, t: &Terrain) -> World { squad_drill(cfg, t, GER) }

/// Platoon movement: the platoon leader holds the timetable; squads follow in the formation it
/// names (platoon column, wedge, halt, resume, line).
fn platoon_drill(cfg: &ScenarioConfig, terrain: &Terrain, side: Side) -> World {
    let mut w = drill_world(cfg, terrain, false);
    let plt = { let mut b = Builder::new(&mut w); if side == US { us_platoon(&mut b, V2::new(300.0, START_Y), FRAC_PI_2, cfg) } else { german_platoon(&mut b, V2::new(300.0, START_Y), FRAC_PI_2, 120.0, cfg) } };
    timetable(&mut w, plt, &squad_steps(side));
    w
}
pub fn drill_platoon_us(cfg: &ScenarioConfig, t: &Terrain) -> World { platoon_drill(cfg, t, US) }
pub fn drill_platoon_ger(cfg: &ScenarioConfig, t: &Terrain) -> World { platoon_drill(cfg, t, GER) }

/// Squad fire and movement on a marked position 300 m ahead, blank fire: the base of fire (BAR
/// team / MG-Trupp) fires on the position, the rest bound, assault, consolidate.
fn fm_drill(cfg: &ScenarioConfig, terrain: &Terrain, side: Side) -> World {
    let mut w = drill_world(cfg, terrain, true);
    let sq = { let mut b = Builder::new(&mut w); if side == US { us_squad(&mut b, V2::new(300.0, START_Y), cfg) } else { ger_gruppe(&mut b, V2::new(300.0, START_Y), cfg) } };
    timetable(&mut w, sq, &[(0.0, Task::Assault { obj: FM_OBJ })]);
    w
}
pub fn drill_fm_us(cfg: &ScenarioConfig, t: &Terrain) -> World { fm_drill(cfg, t, US) }
pub fn drill_fm_ger(cfg: &ScenarioConfig, t: &Terrain) -> World { fm_drill(cfg, t, GER) }

/// Platoon attack on a marked objective 450 m ahead, blank fire: the platoon leader's own plan
/// (base of fire + manoeuvre, assault, consolidation).
fn attack_drill(cfg: &ScenarioConfig, terrain: &Terrain, side: Side) -> World {
    let mut w = drill_world(cfg, terrain, true);
    let plt = { let mut b = Builder::new(&mut w); if side == US { us_platoon(&mut b, V2::new(300.0, START_Y), FRAC_PI_2, cfg) } else { german_platoon(&mut b, V2::new(300.0, START_Y), FRAC_PI_2, 120.0, cfg) } };
    timetable(&mut w, plt, &[(0.0, Task::Assault { obj: ATTACK_OBJ })]);
    w
}
pub fn drill_attack_us(cfg: &ScenarioConfig, t: &Terrain) -> World { attack_drill(cfg, t, US) }
pub fn drill_attack_ger(cfg: &ScenarioConfig, t: &Terrain) -> World { attack_drill(cfg, t, GER) }

pub fn registry() -> Vec<Scenario> {
    let ex = |name, summary, terrain: fn() -> Terrain, build, attacker, objective| Scenario { name, summary, terrain, build, kind: Kind::Exercise, attacker, objective };
    vec![
        ex("drill-squad-us", "Training field, open: US rifle squad moves 1 km; column, wedge, halt, resume, skirmishers, column on signal", field_open, drill_squad_us, US, MOVE_TO),
        ex("drill-squad-us-mixed", "Training field, mixed ground (copse, wheat, wall, hedgerow, fold): the US squad movement drill", field_mixed, drill_squad_us, US, MOVE_TO),
        ex("drill-squad-ger", "Training field, open: German Gruppe moves 1 km; Reihe, Schützenkette, halt, resume, Kette, Reihe on signal", field_open, drill_squad_ger, GER, MOVE_TO),
        ex("drill-squad-ger-mixed", "Training field, mixed ground: the Gruppe movement drill", field_mixed, drill_squad_ger, GER, MOVE_TO),
        ex("drill-platoon-us", "Training field, open: US rifle platoon moves 1 km with the squad drill's formation changes, given by the platoon leader", field_open, drill_platoon_us, US, MOVE_TO),
        ex("drill-platoon-ger", "Training field, open: German Zug moves 1 km with the Gruppe drill's formation changes, given by the Zugführer", field_open, drill_platoon_ger, GER, MOVE_TO),
        ex("drill-fm-us", "Training field, blank fire: US squad fire and movement on a marked position 300 m ahead (no enemy bodies)", field_open, drill_fm_us, US, FM_OBJ),
        ex("drill-fm-ger", "Training field, blank fire: Gruppe fire and movement on a marked position 300 m ahead", field_open, drill_fm_ger, GER, FM_OBJ),
        ex("drill-attack-us", "Training field, blank fire: US platoon attack on a marked objective 450 m ahead (base of fire, manoeuvre, assault, consolidation)", field_mixed, drill_attack_us, US, ATTACK_OBJ),
        ex("drill-attack-ger", "Training field, blank fire: Zug attack on a marked objective 450 m ahead", field_mixed, drill_attack_ger, GER, ATTACK_OBJ),
    ]
}

// ------------------------------------------------------------------ umpire

/// A casualty the umpire declares at a given time: a man of the given billet (the first able
/// one in roster order), or any able man (None), killed or wounded.
#[derive(Clone, Debug)]
pub struct UmpireCall { pub at: f64, pub role: Option<Billet>, pub kill: bool }

/// The exercise umpire (outside the units; sees truth, acts only on bodies). `rate_s`: one
/// casualty on average every `rate_s` s among the able men of the exercising side, killed with
/// probability `KILLED_SHARE`, else wounded by a rifle bullet drawn from the body model.
#[derive(Clone, Debug, Default)]
pub struct Umpire { pub rate_s: Option<f64>, pub calls: Vec<UmpireCall>, pub side: Option<Side> }

/// Share of battle casualties killed outright: ~1 in 4 of US Army battle casualties in the ETO
/// were killed in action (Reister 1973, killed : wounded ≈ 1 : 3; grade C).
pub const KILLED_SHARE: f64 = 0.25;
/// Kinetic energy of the umpire's wound: a rifle bullet at ~300 m, J (M2 ball 853 m/s, 9.8 g,
/// ~2,100 J at 300 m; grade A/D).
const UMPIRE_WOUND_J: f64 = 2100.0;
const TAG_UMPIRE: u64 = 0x0B1E;
/// A squad counts as at rest once its leader has stood still this long, s (longer than a
/// leader's pause to let his men close up).
const REST_S: f64 = 20.0;

impl Umpire {
    pub fn active(&self) -> bool { self.rate_s.is_some() || !self.calls.is_empty() }

    /// Parse `rate=1/120s` (or `120`) and `ROLE@T` (`SquadLeader@120`, `any@60`).
    pub fn parse_rate(s: &str) -> Option<f64> {
        let v = s.trim_start_matches("rate=").trim_end_matches('s');
        let v = v.strip_prefix("1/").unwrap_or(v);
        v.parse().ok()
    }
    pub fn parse_call(s: &str, kill: bool) -> Option<UmpireCall> {
        let (role, at) = s.split_once('@')?;
        let at = at.trim_end_matches('s').parse().ok()?;
        let role = if role.eq_ignore_ascii_case("any") { None } else { Some(billet_by_name(role)?) };
        Some(UmpireCall { at, role, kill })
    }

    /// Called once per tick after `Sim::step`.
    pub fn step(&self, sim: &mut Sim) {
        if !self.active() { return }
        let w = &sim.w;
        let side = self.side.unwrap_or(w.persons.first().map_or(US, |p| p.side));
        let able: Vec<PersonId> = w.persons.iter().filter(|p| p.side == side && p.can_act() && !p.is_casualty()).map(|p| p.id).collect();
        if able.is_empty() { return }
        let tick = w.tick;
        let per_s = (1.0 / w.dt).round().max(1.0) as u64;
        let mut picks: Vec<(PersonId, bool)> = Vec::new();
        for (k, c) in self.calls.iter().enumerate() {
            if (c.at / w.dt).round() as u64 != tick { continue }
            let mut r = Rng::stream(w.seed, &[TAG_UMPIRE, 1, k as u64]);
            let who = match c.role { Some(b) => able.iter().copied().find(|&p| w.person(p).billet == b), None => Some(able[r.below(able.len())]) };
            if let Some(p) = who { picks.push((p, c.kill)); }
        }
        if let Some(rate) = self.rate_s {
            if tick % per_s == 0 {
                let mut r = Rng::stream(w.seed, &[TAG_UMPIRE, 2, tick / per_s]);
                if r.chance(1.0 / rate.max(1.0)) {
                    let p = able[r.below(able.len())];
                    picks.push((p, r.chance(KILLED_SHARE)));
                }
            }
        }
        for (who, kill) in picks { declare(sim, who, kill); }
    }
}

fn billet_by_name(s: &str) -> Option<Billet> {
    use Billet::*;
    [PlatoonLeader, PlatoonSergeant, Guide, Messenger, Medic, SquadLeader, AsstSquadLeader, Scout, Rifleman, Grenadier, AutoRifleman, AsstAutoRifleman, AmmoBearer, MgGunner, MgAssistant, MgAmmo]
        .into_iter().find(|b| format!("{b:?}").eq_ignore_ascii_case(s))
}

/// Make `who` a casualty: killed (as the body model does for an unsurvivable wound), or wounded
/// by a rifle bullet in a region drawn by presented area (body model severity and bleeding).
fn declare(sim: &mut Sim, who: PersonId, kill: bool) {
    let t = sim.w.t;
    sim.w.log.push(Event::UmpireCasualty { t, who, killed: kill });
    let mut r = Rng::stream(sim.w.seed, &[TAG_UMPIRE, 3, who.0 as u64, sim.w.tick]);
    if kill {
        let p = sim.w.person_mut(who);
        let b = &mut p.body;
        b.dead = true;
        b.died_at = Some(t);
        b.consciousness = Consciousness::Unconscious;
        b.capacities.mobility = 0.0; b.capacities.arm_left = 0.0; b.capacities.arm_right = 0.0;
        p.move_to = None;
        sim.w.log.push(Event::Died { t, who });
        return;
    }
    // Presented area of a standing man by region (grade D, rough shares of frontal area).
    const AREA: [(Region, f64); 9] = [(Region::Head, 0.08), (Region::Neck, 0.02), (Region::Thorax, 0.20), (Region::Abdomen, 0.12), (Region::Pelvis, 0.08), (Region::ArmL, 0.09), (Region::ArmR, 0.09), (Region::LegL, 0.16), (Region::LegR, 0.16)];
    let mut u = r.f64();
    let region = AREA.iter().find(|(_, a)| { u -= a; u < 0.0 }).map_or(Region::LegR, |x| x.0);
    let hit = Hit { shooter: who, victim: who, region, mechanism: Mechanism::Bullet, energy_j: UMPIRE_WOUND_J, velocity: 650.0, range_m: 300.0 };
    sim.models.body.apply_hit(&mut sim.w, &hit, &mut r);
}

// ------------------------------------------------------------------ measures of order

/// Movement state of a squad in one sample.
#[derive(Clone, Copy, PartialEq)]
enum SqState { Moving, Halted }

#[derive(Default, Clone)]
struct SquadTrack {
    centroids: std::collections::VecDeque<V2>,
    leader_still_since: Option<f64>,
    /// Timetable events not yet answered: (time, expected).
    pending: Vec<(f64, Expect)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Expect { Shape(Formation), Halt, Resume }

/// Per-run measures (sums and samples; see `DrillReport` for the summary).
#[derive(Clone, Default, Debug)]
pub struct DrillMetrics {
    pub nn: Vec<f64>,
    pub nn_ratio: Vec<f64>,
    /// Shape conformity samples per formation: (formation name, conforming).
    pub shape: Vec<(&'static str, bool)>,
    pub aspect: Vec<f64>,
    pub straggle_max: Vec<f64>,
    pub lost_frac: Vec<f64>,
    /// Response times to timetable events, s (None: not within 120 s): (kind, time).
    pub response: Vec<(&'static str, Option<f64>)>,
    pub rush_s: Vec<f64>,
    pub rush_m: Vec<f64>,
    /// Squad leader along-offset from his squad's centroid while moving, m (+ ahead).
    pub sl_ahead: Vec<f64>,
    /// Platoon leader along-offset from the platoon centroid, and distance to the nearest
    /// squad leader, m.
    pub pl_ahead: Vec<f64>,
    pub pl_to_sl: Vec<f64>,
    /// Man-seconds while his squad was at rest (leader still ≥ REST_S), and of those moving.
    pub rest_man_s: f64,
    pub rest_moving_s: f64,
    pub reversals: u64,
    pub man_min: f64,
    pub idle_s: f64,
    pub man_s: f64,
    pub refused: u64,
    pub rounds: u64,
    pub end_t: f64,
    pub outcome: Option<Outcome>,
    pub umpire: Vec<UmpireOutcome>,
}

/// What became of one umpire casualty, from the observer's record (truth and the event log).
#[derive(Clone, Debug, Default)]
pub struct UmpireOutcome {
    pub role: &'static str,
    pub killed: bool,
    pub leader: bool,
    /// First time a man of his unit believed him down or wounded, s after the call.
    pub noticed_s: Option<f64>,
    /// First casualty report or "wounded" call from his unit after the call, s.
    pub reported_s: Option<f64>,
    /// Succession logged for his unit, s after the call; and who took over.
    pub succession_s: Option<f64>,
    pub successor: Option<&'static str>,
    /// Men who gave him aid (buddy aid or medic), and man-seconds spent on it.
    pub aiders: usize,
    pub aid_man_s: f64,
    /// His automatic weapon taken up by another man (BAR / MG), if he carried one.
    pub weapon_taken: Option<bool>,
    /// His squad moving again (or still moving) within 60 s of the call.
    pub unit_moving_after_60s: bool,
}

/// Samples a run every tick (bounds) and every second (everything else). Truth is read
/// here as the observer's: these are measures, never inputs to a controller.
pub struct Sampler {
    side: Side,
    squads: Vec<UnitId>,
    tracks: Vec<SquadTrack>,
    rush: Vec<(f64, f64)>,
    last_vel: Vec<V2>,
    pub m: DrillMetrics,
    calls: Vec<(f64, PersonId, bool)>,
    aiding: BTreeMap<(usize, PersonId), f64>,
    squad_moving: Vec<Vec<(f64, bool)>>,
    ev_seen: usize,
}

fn fname(f: Formation) -> &'static str { match f { Formation::Column => "column", Formation::File => "file", Formation::Wedge => "wedge", Formation::Line => "line", Formation::Skirmish => "skirmish" } }

/// Expected aspect (frontage / (frontage + depth)) of a formation: file 0, line 1, wedge ~0.6.
fn expected_aspect(f: Formation) -> f64 { match f { Formation::File => 0.0, Formation::Column => 0.15, Formation::Wedge => 0.6, Formation::Line | Formation::Skirmish => 1.0 } }

fn root_of(w: &World, mut u: UnitId) -> UnitId { while let Some(p) = w.unit(u).parent { u = p; } u }

/// The order in force for the root unit at time t (truth: the timetable), and its formation.
fn root_expect(w: &World, root: UnitId) -> Option<Expect> {
    let o = w.unit(root).orders.iter().filter(|o| match o.trigger { Trigger::AtTime(at) => w.t >= at, _ => true }).max_by(|a, b| a.issued_at.total_cmp(&b.issued_at).then(a.id.cmp(&b.id)))?;
    match o.task { Task::Move { formation, .. } => Some(Expect::Shape(formation)), Task::Halt => Some(Expect::Halt), _ => None }
}

impl Sampler {
    pub fn new(w: &World, side: Side) -> Sampler {
        let squads: Vec<UnitId> = w.units.iter().filter(|u| u.side == side && u.echelon == Echelon::Squad).map(|u| u.id).collect();
        let n = w.persons.len();
        let mut tracks = vec![SquadTrack::default(); squads.len()];
        for (k, &u) in squads.iter().enumerate() {
            let root = root_of(w, u);
            let mut prev: Option<Expect> = None;
            let mut ts: Vec<&Order> = w.unit(root).orders.iter().collect();
            ts.sort_by(|a, b| a.issued_at.total_cmp(&b.issued_at));
            for o in ts {
                let e = match o.task { Task::Move { formation, .. } => Expect::Shape(formation), Task::Halt => Expect::Halt, _ => continue };
                if let Trigger::AtTime(at) = o.trigger {
                    let ev = match (prev, e) { (Some(Expect::Halt), Expect::Shape(_)) => Expect::Resume, _ => e };
                    tracks[k].pending.push((at, ev));
                }
                prev = Some(e);
            }
        }
        Sampler { side, squads: squads.clone(), tracks, rush: vec![(0.0, 0.0); n], last_vel: vec![V2::ZERO; n], m: DrillMetrics::default(), calls: vec![], aiding: BTreeMap::new(), squad_moving: vec![vec![]; squads.len()], ev_seen: 0 }
    }

    fn able(p: &rb_core::person::Person) -> bool { p.can_act() && !p.is_casualty() && p.nerve.state != rb_core::person::NerveState::Broken }

    /// Every tick: rushes (runs at ≥ 3 m/s, the rush pace) per man.
    pub fn tick(&mut self, sim: &Sim) {
        let w = &sim.w;
        let dt = w.dt;
        for (i, p) in w.persons.iter().enumerate() {
            if p.side != self.side { continue }
            let v = p.vel.len();
            if v >= 3.0 { self.rush[i].0 += dt; self.rush[i].1 += v * dt; } else if self.rush[i].0 > 0.0 {
                if self.rush[i].0 >= 0.5 { self.m.rush_s.push(self.rush[i].0); self.m.rush_m.push(self.rush[i].1); }
                self.rush[i] = (0.0, 0.0);
            }
        }
        // umpire calls and the events that answer them
        let evs = &w.log.events;
        for e in &evs[self.ev_seen..] {
            if let Event::UmpireCasualty { t, who, killed } = e { self.calls.push((*t, *who, *killed)); }
        }
        self.ev_seen = evs.len();
    }

    /// Every second.
    pub fn second(&mut self, sim: &Sim) {
        let w = &sim.w;
        let t = w.t;
        for (k, &u) in self.squads.iter().enumerate() {
            let unit = w.unit(u);
            let men: Vec<&rb_core::person::Person> = unit.members.iter().map(|&m| w.person(m)).filter(|p| Self::able(p)).collect();
            if men.len() < 2 { continue }
            let leader = w.unit_leader(u).map(|l| w.person(l));
            let c = men.iter().fold(V2::ZERO, |a, p| a + p.pos) * (1.0 / men.len() as f64);
            let tr = &mut self.tracks[k];
            tr.centroids.push_back(c);
            if tr.centroids.len() > 6 { tr.centroids.pop_front(); }
            let disp = c - *tr.centroids.front().unwrap();
            let span = (tr.centroids.len() - 1).max(1) as f64;
            let speed = disp.len() / span;
            let state = if speed > 0.3 { SqState::Moving } else { SqState::Halted };
            let moving_now = men.iter().filter(|p| p.vel.len() > 0.5).count() as f64 / men.len() as f64;
            self.squad_moving[k].push((t, moving_now >= 0.5));
            let d = unit.interval_m.max(2.0);
            // spacing
            for p in &men {
                let nn = men.iter().filter(|q| q.id != p.id).map(|q| q.pos.dist(p.pos)).fold(f64::INFINITY, f64::min);
                self.m.nn.push(nn);
                self.m.nn_ratio.push(nn / d);
            }
            // cohesion
            if let Some(l) = leader.filter(|l| Self::able(l)) {
                let far = men.iter().map(|p| p.pos.dist(l.pos)).fold(0.0, f64::max);
                self.m.straggle_max.push(far);
                // lost: farther than any place in any formation puts him (the last man of a file) + 20 m
                let reach = (unit.members.len() as f64 - 1.0) * d + 20.0;
                self.m.lost_frac.push(men.iter().filter(|p| p.pos.dist(l.pos) > reach).count() as f64 / men.len() as f64);
                if l.vel.len() < 0.2 { tr.leader_still_since.get_or_insert(t); } else { tr.leader_still_since = None; }
                if tr.leader_still_since.is_some_and(|s| t - s >= REST_S) {
                    for p in men.iter().filter(|p| p.id != l.id) {
                        self.m.rest_man_s += 1.0;
                        if p.vel.len() > 0.3 { self.m.rest_moving_s += 1.0; }
                    }
                }
            }
            let root = root_of(w, u);
            let expect = root_expect(w, root);
            if state == SqState::Moving {
                let h = disp.norm();
                let (mut amin, mut amax, mut cmin, mut cmax) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
                // the shape of the body of the squad: US scouts work ahead of it (FM 7-10, 1944)
                for p in men.iter().filter(|p| p.billet != Billet::Scout) {
                    let r = p.pos - c;
                    let (a, x) = (r.dot(h), r.cross(h));
                    amin = amin.min(a); amax = amax.max(a); cmin = cmin.min(x); cmax = cmax.max(x);
                }
                let (depth, front) = (amax - amin, cmax - cmin);
                let aspect = front / (front + depth).max(1e-6);
                self.m.aspect.push(aspect);
                if let Some(Expect::Shape(f)) = expect {
                    self.m.shape.push((fname(f), (aspect - expected_aspect(f)).abs() <= 0.25));
                }
                if let Some(l) = leader.filter(|l| Self::able(l)) { self.m.sl_ahead.push((l.pos - c).dot(h)); }
            }
            // responses to timetable events
            let tr = &mut self.tracks[k];
            let mut done = vec![];
            for (j, &(at, ev)) in tr.pending.iter().enumerate() {
                if t < at { continue }
                let el = t - at;
                let ok = match ev {
                    Expect::Halt => men.iter().filter(|p| p.vel.len() < 0.2).count() as f64 >= 0.9 * men.len() as f64,
                    Expect::Resume => moving_now >= 0.75,
                    Expect::Shape(f) => state == SqState::Moving && self.m.aspect.last().is_some_and(|a| (a - expected_aspect(f)).abs() <= 0.25),
                };
                let name = match ev { Expect::Halt => "halt", Expect::Resume => "resume", Expect::Shape(f) => fname(f) };
                if ok { self.m.response.push((name, Some(el))); done.push(j); } else if el > 120.0 { self.m.response.push((name, None)); done.push(j); }
            }
            for j in done.into_iter().rev() { tr.pending.remove(j); }
        }
        // platoon leader
        for u in w.units.iter().filter(|u| u.side == self.side && u.echelon == Echelon::Platoon && !u.children.is_empty()) {
            let Some(pl) = w.unit_leader(u.id).map(|l| w.person(l)) else { continue };
            let mut all: Vec<V2> = vec![];
            let mut sls: Vec<V2> = vec![];
            for &c in &u.children {
                all.extend(w.unit(c).members.iter().map(|&m| w.person(m)).filter(|p| Self::able(p)).map(|p| p.pos));
                if let Some(l) = w.unit_leader(c) { sls.push(w.person(l).pos); }
            }
            if all.is_empty() { continue }
            let c = all.iter().fold(V2::ZERO, |a, p| a + *p) * (1.0 / all.len() as f64);
            let h = self.tracks.first().and_then(|tr| { let d = *tr.centroids.back()? - *tr.centroids.front()?; (d.len() > 1.0).then(|| d.norm()) });
            if let Some(h) = h { self.m.pl_ahead.push((pl.pos - c).dot(h)); }
            if let Some(d) = sls.iter().map(|s| s.dist(pl.pos)).min_by(|a, b| a.total_cmp(b)) { self.m.pl_to_sl.push(d); }
        }
        // per man: reversals, idle, aid
        for (i, p) in w.persons.iter().enumerate() {
            if p.side != self.side || !Self::able(p) { continue }
            self.m.man_s += 1.0;
            let (v0, v1) = (self.last_vel[i], p.vel);
            if v0.len() > 0.3 && v1.len() > 0.3 && v0.dot(v1) < 0.0 { self.m.reversals += 1; }
            self.last_vel[i] = v1;
            let why = sim.controllers[i].reason();
            if why == "idle" || why.starts_with("no leader known") || why.starts_with("no orders") { self.m.idle_s += 1.0; }
            if why.contains("buddy aid") || why.starts_with("medic") {
                for (k, &(ct, who, _)) in self.calls.iter().enumerate() {
                    if t >= ct && w.person(who).pos.dist(p.pos) <= 3.0 { *self.aiding.entry((k, p.id)).or_default() += 1.0; }
                }
            }
        }
    }

    pub fn finish(&mut self, sim: &Sim, outcome: Outcome) {
        let w = &sim.w;
        self.m.man_min = self.m.man_s / 60.0;
        self.m.refused = sim.stats.refused;
        self.m.rounds = sim.stats.rounds[self.side.0 as usize].iter().sum();
        self.m.end_t = w.t;
        self.m.outcome = Some(outcome);
        for (k, &(ct, who, killed)) in self.calls.iter().enumerate() {
            let p = w.person(who);
            let unit = p.unit;
            let mates: Vec<PersonId> = w.unit(unit).members.iter().copied().filter(|&m| m != who).collect();
            let mut o = UmpireOutcome { role: billet_name(p.billet), killed, leader: p.billet.is_leader(), ..Default::default() };
            // noticed: approximate from the event log of percept-driven reports and the final beliefs
            for e in &w.log.events {
                match e {
                    Event::MsgSent { t, sender, summary, .. } if *t >= ct && (mates.contains(sender) || *sender == who) && (summary.contains("Casualties") || summary.contains("Wounded")) => { if o.reported_s.is_none() { o.reported_s = Some(t - ct); } }
                    Event::Succession { t, unit: u, new_leader } if *t >= ct && *u == unit && o.succession_s.is_none() => { o.succession_s = Some(t - ct); o.successor = Some(billet_name(w.person(*new_leader).billet)); }
                    _ => {}
                }
            }
            o.noticed_s = mates.iter().filter_map(|&m| w.person(m).belief.friend(who).filter(|f| !matches!(f.status, rb_core::belief::FriendStatus::Ok | rb_core::belief::FriendStatus::Pinned)).map(|f| (f.at - ct).max(0.0))).min_by(|a, b| a.total_cmp(b));
            let aid: Vec<f64> = self.aiding.iter().filter(|((kk, _), _)| *kk == k).map(|(_, v)| *v).collect();
            o.aiders = aid.len();
            o.aid_man_s = aid.iter().sum();
            if let Some(ws) = &p.kit.weapon {
                let class = w.catalogue.weapon(ws.ty).class;
                if matches!(class, rb_core::data::WeaponClass::Lmg | rb_core::data::WeaponClass::Gpmg) {
                    let ty = ws.ty;
                    o.weapon_taken = Some(w.persons.iter().any(|q| q.id != who && q.kit.weapon.as_ref().is_some_and(|x| x.ty == ty) && q.unit == unit && !matches!(q.billet, Billet::AutoRifleman | Billet::MgGunner)));
                }
            }
            if let Some(sk) = self.squads.iter().position(|&u| u == unit) {
                o.unit_moving_after_60s = self.squad_moving[sk].iter().any(|&(t, mv)| t >= ct + 5.0 && t <= ct + 60.0 && mv);
            }
            self.m.umpire.push(o);
        }
    }
}

fn billet_name(b: Billet) -> &'static str {
    use Billet::*;
    match b { PlatoonLeader => "PlatoonLeader", PlatoonSergeant => "PlatoonSergeant", Guide => "Guide", Messenger => "Messenger", Medic => "Medic", SquadLeader => "SquadLeader", AsstSquadLeader => "AsstSquadLeader", Scout => "Scout", Rifleman => "Rifleman", Grenadier => "Grenadier", AutoRifleman => "AutoRifleman", AsstAutoRifleman => "AsstAutoRifleman", AmmoBearer => "AmmoBearer", MgGunner => "MgGunner", MgAssistant => "MgAssistant", MgAmmo => "MgAmmo" }
}

/// Which phase of a combat run a sample belongs to: before the first shot, or after.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase { All, PreContact, InContact }

/// Run one drill (or any scenario) with the measures; LOD off (every man individually, as the
/// measures need). `phases`: split the samples at the first shot (combat scenarios).
pub fn run_measured(sc: &Scenario, cfg: &ScenarioConfig, terrain: &Terrain, side: Side, umpire: &Umpire, phases: bool) -> (RunSummary, Vec<(Phase, DrillMetrics)>) {
    let start = std::time::Instant::now();
    let w = (sc.build)(cfg, terrain);
    let ctrls = crate::default_controllers(&w);
    let mut sim = Sim::new(w, crate::default_models(), ctrls);
    sim.policy.enabled = false;
    let mut pre = Sampler::new(&sim.w, side);
    let mut post = Sampler::new(&sim.w, side);
    let per_s = (1.0 / sim.w.dt).round().max(1.0) as u64;
    let o = loop {
        sim.step();
        umpire.step(&mut sim);
        let contact = phases && sim.stats.first_shot_t.is_some();
        let s = if contact { &mut post } else { &mut pre };
        s.tick(&sim);
        if sim.w.tick % per_s == 0 { s.second(&sim); }
        if sim.w.tick % 10 == 0 { if let Some(o) = crate::outcome(&sim, sc, cfg.time_limit_s) { break o } }
    };
    pre.finish(&sim, o);
    post.finish(&sim, o);
    let r = crate::stats::summarise(&sim.w, &sim.stats, o, cfg.seed, start.elapsed().as_secs_f64());
    let out = if phases { vec![(Phase::PreContact, pre.m), (Phase::InContact, post.m)] } else { vec![(Phase::All, pre.m)] };
    (r, out)
}

/// One run with the umpire and the full event log, for `rb trace` (no metrics).
pub fn run_traced(sc: &Scenario, cfg: &ScenarioConfig, terrain: &Terrain, umpire: &Umpire, lod: bool) -> (Sim, RunSummary) {
    let start = std::time::Instant::now();
    let mut w = (sc.build)(cfg, terrain);
    w.log.verbose = true;
    let ctrls = crate::default_controllers(&w);
    let mut sim = Sim::new(w, crate::default_models(), ctrls);
    sim.policy.enabled = lod;
    let o = loop {
        sim.step();
        umpire.step(&mut sim);
        if sim.w.tick % 10 == 0 { if let Some(o) = crate::outcome(&sim, sc, cfg.time_limit_s) { break o } }
    };
    let r = crate::stats::summarise(&sim.w, &sim.stats, o, cfg.seed, start.elapsed().as_secs_f64());
    (sim, r)
}

// ------------------------------------------------------------------ report

fn quant(v: &[f64], p: f64) -> f64 {
    if v.is_empty() { return f64::NAN }
    let mut v = v.to_vec(); v.sort_by(|a, b| a.total_cmp(b));
    v[((v.len() - 1) as f64 * p).round() as usize]
}

/// Summary of many runs' measures, one line per measure (the `rb drill` table).
pub fn summary_rows(ms: &[&DrillMetrics]) -> Vec<(String, String)> {
    let cat = |f: &dyn Fn(&DrillMetrics) -> Vec<f64>| -> Vec<f64> { ms.iter().flat_map(|m| f(m)).collect() };
    let sum = |f: &dyn Fn(&DrillMetrics) -> f64| -> f64 { ms.iter().map(|m| f(m)).sum() };
    let p3 = |v: &[f64]| format!("{:6.1} {:6.1} {:6.1}", quant(v, 0.1), quant(v, 0.5), quant(v, 0.9));
    let mut rows = vec![];
    let nn = cat(&|m| m.nn.clone());
    let nr = cat(&|m| m.nn_ratio.clone());
    rows.push(("nearest comrade, m (p10 p50 p90)".into(), p3(&nn)));
    rows.push(("  share < 3 m (bunched)".into(), format!("{:6.2}", nn.iter().filter(|&&x| x < 3.0).count() as f64 / nn.len().max(1) as f64)));
    rows.push(("  share in 0.5-1.5x interval".into(), format!("{:6.2}", nr.iter().filter(|&&x| (0.5..=1.5).contains(&x)).count() as f64 / nr.len().max(1) as f64)));
    let shapes: Vec<(&str, bool)> = ms.iter().flat_map(|m| m.shape.clone()).collect();
    for f in ["file", "column", "wedge", "line", "skirmish"] {
        let s: Vec<bool> = shapes.iter().filter(|x| x.0 == f).map(|x| x.1).collect();
        if !s.is_empty() { rows.push((format!("shape conforms: {f}"), format!("{:6.2}  ({} samples)", s.iter().filter(|&&b| b).count() as f64 / s.len() as f64, s.len()))); }
    }
    rows.push(("max dist from squad leader, m".into(), p3(&cat(&|m| m.straggle_max.clone()))));
    let lf = cat(&|m| m.lost_frac.clone());
    rows.push(("men lost (beyond file length+20 m) share".into(), format!("{:6.3}", lf.iter().sum::<f64>() / lf.len().max(1) as f64)));
    let resp: Vec<(&str, Option<f64>)> = ms.iter().flat_map(|m| m.response.clone()).collect();
    for kind in ["file", "wedge", "line", "skirmish", "halt", "resume"] {
        let r: Vec<&Option<f64>> = resp.iter().filter(|x| x.0 == kind).map(|x| &x.1).collect();
        if r.is_empty() { continue }
        let ok: Vec<f64> = r.iter().filter_map(|x| **x).collect();
        rows.push((format!("response to signal: {kind}, s"), format!("{}  done {:.0}%", p3(&ok), 100.0 * ok.len() as f64 / r.len() as f64)));
    }
    let rs = cat(&|m| m.rush_s.clone());
    if !rs.is_empty() {
        rows.push(("rush duration, s".into(), p3(&rs)));
        rows.push(("rush length, m".into(), p3(&cat(&|m| m.rush_m.clone()))));
    }
    rows.push(("squad leader ahead of centroid, m".into(), p3(&cat(&|m| m.sl_ahead.clone()))));
    let pa = cat(&|m| m.pl_ahead.clone());
    if !pa.is_empty() {
        rows.push(("platoon leader ahead of centroid, m".into(), p3(&pa)));
        rows.push(("platoon leader to nearest SL, m".into(), p3(&cat(&|m| m.pl_to_sl.clone()))));
    }
    let rest = sum(&|m| m.rest_man_s);
    rows.push(("moving while squad at rest (share)".into(), format!("{:6.3}  ({:.0} man-s at rest)", sum(&|m| m.rest_moving_s) / rest.max(1.0), rest)));
    rows.push(("reversals per man-minute".into(), format!("{:6.2}", sum(&|m| m.reversals as f64) / sum(&|m| m.man_min).max(1e-9))));
    rows.push(("idle man-seconds (share)".into(), format!("{:6.3}", sum(&|m| m.idle_s) / sum(&|m| m.man_s).max(1.0))));
    rows.push(("refused acts per man-minute".into(), format!("{:6.2}", sum(&|m| m.refused as f64) / sum(&|m| m.man_min).max(1e-9))));
    rows.push(("rounds fired per run".into(), format!("{:6.0}", sum(&|m| m.rounds as f64) / ms.len().max(1) as f64)));
    let ends = cat(&|m| vec![m.end_t]);
    rows.push(("end time, s".into(), p3(&ends)));
    let reached = ms.iter().filter(|m| m.outcome == Some(Outcome::AttackerTookObjective)).count();
    rows.push(("reached objective (share of runs)".into(), format!("{:6.2}", reached as f64 / ms.len().max(1) as f64)));
    let ump: Vec<&UmpireOutcome> = ms.iter().flat_map(|m| m.umpire.iter()).collect();
    if !ump.is_empty() {
        let n = ump.len() as f64;
        let opt = |f: &dyn Fn(&UmpireOutcome) -> Option<f64>| { let v: Vec<f64> = ump.iter().filter_map(|u| f(u)).collect(); format!("{}  ({:.0}%)", p3(&v), 100.0 * v.len() as f64 / n) };
        rows.push(("umpire casualties (killed)".into(), format!("{:6} ({})", ump.len(), ump.iter().filter(|u| u.killed).count())));
        rows.push(("  noticed by a comrade, s".into(), opt(&|u| u.noticed_s)));
        rows.push(("  reported (casualty report / call), s".into(), opt(&|u| u.reported_s)));
        let lead: Vec<&&UmpireOutcome> = ump.iter().filter(|u| u.leader && u.killed).collect();
        if !lead.is_empty() {
            let v: Vec<f64> = lead.iter().filter_map(|u| u.succession_s).collect();
            let mut who: BTreeMap<&str, usize> = BTreeMap::new();
            for u in &lead { *who.entry(u.successor.unwrap_or("none")).or_default() += 1; }
            rows.push(("  leader killed: succession, s".into(), format!("{}  ({}/{}) by {:?}", p3(&v), v.len(), lead.len(), who)));
        }
        rows.push(("  men giving aid per casualty".into(), format!("{:6.2}  ({:.0} man-s each)", ump.iter().map(|u| u.aiders as f64).sum::<f64>() / n, ump.iter().map(|u| u.aid_man_s).sum::<f64>() / n)));
        let wt: Vec<bool> = ump.iter().filter_map(|u| u.weapon_taken).collect();
        if !wt.is_empty() { rows.push(("  automatic weapon taken up".into(), format!("{}/{}", wt.iter().filter(|&&b| b).count(), wt.len()))); }
        rows.push(("  squad moving within 60 s".into(), format!("{:6.2}", ump.iter().filter(|u| u.unit_moving_after_60s).count() as f64 / n)));
    }
    rows
}
