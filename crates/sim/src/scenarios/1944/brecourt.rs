//! brecourt: Brécourt Manor, 6 Jun 1944, a historical vignette (docs/03-sources-and-vignettes.md V2).
//
// ------------------------------------------------------------------ Brécourt Manor (vignette V2)
//
// Sources (docs/03 V2): Winters, *Beyond Band of Brothers* (2006); Ambrose, *Band of Brothers*
// (1992); S.L.A. Marshall's interview with Winters (reported in both); Wikipedia "Brécourt Manor
// assault" for the casualty infobox. No German record found. Grade: medium for the US side (one
// principal witness), D for German strength (Winters' estimate) and for every distance below
// (no source gives distances between the guns or from the base of fire to the trench).
//
// Modelled:
// - Terrain: bocage fields (Doubler 1988 field and bank dimensions, docs/03 section 3). The German
//   position is a trench along the south side of an E-W hedgerow: an improved drainage ditch
//   with logs and sandbags (docs/03 V2), modelled as a fire trench (core `Excavation::trench`:
//   1.5 m deep, fire step, 0.3 m parapet) whose trace zig-zags every ~10 m (traverses, the
//   standard trace that keeps fire and fragments within one bay; FM 5-15, 1944; zig-zag
//   amplitude grade D). Four gun pits (`Excavation::gun_pit`) on the field side of the trench,
//   60 m apart (unverified), and an MG pit for the MG 42 at the western end. A N-S hedgerow meets the gun
//   hedgerow 30 m west of the trench's western end: the covered approach used by the assault.
//   The US line of departure is the next E-W hedgerow ~215 m south (distance grade D, chosen so
//   that the base of fire falls within the doctrine's 200–600 m support band); opposite the gun
//   field it is a bare bank without hedge, so that the base of fire can see the trench over it
//   (the doctrine's support-position search does not use firing ports cut through a hedge).
// - US: Winters and 12 men of E Co., 506th PIR (13): two M1919A4 teams as a base of fire behind
//   the bank ~220 m from the trench, an assault team (three M1A1 Thompsons, M1 rifles) with
//   Winters at the attack position behind the N-S hedgerow ~70 m from the western end; 4 grenades
//   a man. The scenario opens after Winters' reconnaissance with both teams in place. Orders go
//   straight to the teams: SupportByFire on the trench at x = 145, just east of the entry point
//   (the MG 42 and the Gruppe there are what stops the assault; traversing fire sweeps ±25 m of
//   the trench and lifts ahead of the assault when it closes), the assault team moves to an
//   attack position at (104, 286) and assaults the entry (x = 125) at t = 60 s. The German
//   sections are briefed (Defend at their guns) from t = 0: the battery had been in position
//   before D-Day. Not the platoon
//   leader's own plan: with the teams 170 m apart and no runner it walks him across the open
//   field to brief the base of fire before the assault team (see doctrine requests below).
// - German: ~53 men: a battery HQ, four gun sections of artillerymen (rifles, leader with MP 40)
//   at the guns, and an infantry Gruppe with the MG 42 at the western end. Quality green
//   (gunners) to average (infantry); fire held until the enemy is within 150 m or fires (the
//   battery did not see the approach); the guns never fire at the attackers (as in the sources).
//
// Not modelled: TNT demolition of the guns (objective only), Lt Speirs' reinforcement (~5 men of
// D Co.) and gun 4, the MG fire from the manor buildings that ended the action, German movement
// between the trench and the manor, guarding and escorting prisoners, the approach march. Time
// is compressed: the action lasted ~2–3 h; here it runs to the configured time limit (30 min by
// default).
//
// Win condition (Kind::Attack, objective the western end of the trench at x = 150): 4 attackers
// within 60 m and no able German within 120 m, i.e. the MG 42 and the infantry Gruppe, gun 1's
// section and the western half of gun 2's, within 30 min. Reviewed 2026-12-08 against the
// sources: Winters' group took the MG 42 and then gun 1, gun 2 and gun 3 in turn, and the whole
// action, with a pause to send back for ammunition and Speirs' arrival for gun 4, took 2–3 h
// (docs/03 V2; no source times a single gun). The first phase, the MG 42 and gun 1, is what
// this condition asks for; 30 min for it is a grade-D allowance (2–3 h over four guns and a
// resupply is ~30–45 min a gun). Not changed: in no run does the assault get past the Gruppe
// (at the time limit 3–10 of its 10 men are still able and gun 1's section is untouched), so
// neither a looser radius nor a longer limit would change the result; the band (taken in at
// least half the runs, from one historical success) stays as it is.
// Check (harness `validate`): attacker success likely; US losses small (historically 4 killed,
// 2 wounded of ~13–18) against German losses several times larger (~20 killed, 12 captured;
// a man who surrenders counts as a loss, `Person::is_casualty`).
// Sensitivity (docs/03 V2 "validation use"): replacing the two M1919s with rifles should cut
// attacker success (`rb batch --scenario brecourt --no-bar`).
//
// State after the base-of-fire round of 2026-12-08 (48 runs, with M1919s / with rifles):
// taken 0 % / 0 %, AttackerBroken 58 % / 50 % (before 62 % / 40 %), German incapacitated
// median 2 / 3, p90 10 / 11 (before 1 / 2, p90 7 / 7), US 7 / 7. Diagnosis from replays and a
// per-seed tally (16 seeds, common random numbers):
// - The M1919s do suppress: 35 % of the Gruppe is pinned in the 30 s before the entry with them,
//   4–6 % without, and the team takes 1 hit from the Gruppe before the entry instead of 4. They
//   hurt in two ways: the crews draw fire from the gun sections' riflemen at 220–300 m (base of
//   fire incapacitated 2.1 against 1.4 with rifles before this round; 1.6 against 1.8 after), and the outcome counts
//   any 75 % of the 13 men out of action, so those losses tip runs into AttackerBroken. They do
//   not alert the Germans (the Gruppe sees the team through the hedge at ~70 m in the first
//   seconds either way) nor make the assault wait (the entry comes 45 s earlier with them).
// - Fixed this round: the traverse swept 50 m a burst step at a time, so the MG 42 and the
//   Gruppe leader at the western end were fired on every 30–60 s, against a 5 s decay of
//   suppression; each gun now traverses its own share of the target (FM 23-55). The beaten-zone
//   danger close ignored masking (fire lifted while the team was behind the N-S hedgerow). Range
//   estimates of fire heard at a few metres were x1.5 wrong (now sharp under ~15 m). In the
//   trench, a comrade lying on the floor or outside the cut blocked every shot, a pinned man
//   could not throw, the 8 m minimum throw and the 12 m friend rule kept grenades out of a
//   trench at grenade range, and `friend_in_line` kept a 5 m ring round every target, so men 2–3
//   m apart could not fire at each other. Men holding the trench now withdraw along it or give
//   themselves up when the enemy is on them and their nerve is gone (rb-doctrine
//   `Individual::give_up`; 0–6 a run, mean ~1.5); the lead pair grenades over a traverse before
//   rounding it.
// - Still lost in the trench: the team enters piecemeal (often 3 of 7 in the cut; the rest go to
//   ground in the open or stay in fire and movement 60 m back), and the Gruppe leader's MP 40 and
//   the MG 42 crew, firing from inside the cut, score ~4 hits for every US hit at 1–15 m. The
//   hedge in front of the trench lets the Gruppe see the approach (transmittance 0.0235, just
//   above the 0.02 sight threshold); historically the battery did not see it.
//
// Doctrine gaps this vignette exposes (not fixed here): no trench clearing (roll along a trench
// by bounds with grenades after the entry); consolidation sends the assault team beyond the
// objective (north of the hedgerow) instead of holding the trench; assault teams bunch at the
// objective (one grenade can hit 4–5 men); no shift of supporting fire without the platoon plan;
// the platoon leader issues orders in list order and blocks on an unreachable squad.
use crate::scenario::prelude::*;
use super::sides::{GER, US};

/// The scenario (registered by crates/sim/build.rs).
pub fn scenario() -> Scenario {
    Scenario {
        name: "brecourt", order: 50, status: Status::Ready,
        title: "Brécourt Manor", subtitle: "6 Jun 1944 · Normandy · 13 paratroopers v a gun battery",
        section: Section::History, group: "", biome: Some("summer"),
        summary: "Brécourt Manor, 6 Jun 1944 (docs/03 V2): 13 men of E Co. 506th PIR, two M1919s as a base of fire, assault along a trench held by ~53 Germans at a 105 mm battery",
        terrain: Arc::new(brecourt_terrain), build: Arc::new(brecourt), kind: Kind::Attack, ends: None, attacker: US, objective: BRECOURT_OBJ, pack: "1944",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: None,
    }
}

/// Trench centre line (y) and its western and eastern ends (x).
const TRENCH_Y: f64 = 296.2;
const TRENCH_X0: f64 = 122.0;
const TRENCH_X1: f64 = 420.0;
/// The assault team moves when the base of fire has been firing this long, s (grade D).
const ASSAULT_AT_S: f64 = 60.0;
/// Gun pits, west to east.
const GUNS_X: [f64; 4] = [215.0, 275.0, 335.0, 395.0];
/// The trench's zig-zag: legs of (TRENCH_X1 − TRENCH_X0)/TRENCH_LEGS ≈ 10 m, swinging this far
/// either side of TRENCH_Y, m (grade D: enough that a straight line along the trench leaves the
/// 1.2 m cut within about one leg).
const TRENCH_LEGS: usize = 30;
const TRENCH_ZIG_M: f64 = 1.0;
/// The MG 42 pit (the Infanteriegruppe's gunner's place, see `section`).
const MG_PIT_X: f64 = 135.75;
/// The assault team's assault position: behind the N-S hedgerow (x = 110), 8 m short of its
/// gate, ~20 m from the western end of the trench and ~28 m from the nearest men in it (grade D:
/// "within grenade range", Winters 2006).
const ASSAULT_POS: V2 = V2 { x: 104.0, y: 286.0 };
/// Where the assault enters the trench: its western end, by the hedgerow corner (docs/03 V2:
/// "assault teams enter at the western end and roll the trench eastward"). The assault's
/// objective; the clearing drill then rolls east along the trench toward BRECOURT_OBJ.
const ENTRY_X: f64 = 125.0;
/// The base of fire's target point (see the orders in `brecourt`).
const SUPPORT_TARGET_X: f64 = 145.0;

/// The trench's centre line.
fn trench_trace() -> Vec<V2> {
    (0..=TRENCH_LEGS).map(|k| {
        let x = TRENCH_X0 + (TRENCH_X1 - TRENCH_X0) * k as f64 / TRENCH_LEGS as f64;
        V2::new(x, TRENCH_Y + if k % 2 == 0 { TRENCH_ZIG_M } else { -TRENCH_ZIG_M })
    }).collect()
}
/// y of the trench's centre line at x.
fn trench_y_at(x: f64) -> f64 {
    let tr = trench_trace();
    tr.windows(2).find(|s| x <= s[1].x).map_or(TRENCH_Y, |s| s[0].y + (s[1].y - s[0].y) * ((x - s[0].x) / (s[1].x - s[0].x)).clamp(0.0, 1.0))
}
/// The scenario objective: the western end of the trench (MG 42 position), where the assault
/// entered.
pub const BRECOURT_OBJ: V2 = V2 { x: 150.0, y: TRENCH_Y };

/// 440 × 420 m of bocage. y runs north (towards the manor), x east.
pub fn brecourt_terrain() -> Terrain {
    let mut t = Terrain::flat(440.0, 420.0, 4.0);
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        t.height_m[k] = (0.003 * y + 0.5 * (x / 80.0).sin() * (y / 120.0).cos()) as f32;
        // Brécourt Manor grounds north of the gun field (no buildings in the terrain model yet).
        if (280.0..400.0).contains(&x) && y > 385.0 { t.veg_height_m[k] = 8.0; t.veg_extinction[k] = 0.3; }
    }}
    let bank = |t: &mut Terrain, a: V2, b: V2| {
        // Hedgerow bank (Doubler 1988: 3–15 ft high incl. vegetation; earth base 1–4 ft thick).
        t.walls.push(Wall { a, b, height_m: 1.0, thickness_m: 1.8, material: Material::Earth });
        t.walls.push(Wall { a, b, height_m: 2.8, thickness_m: 1.5, material: Material::Hedge });
    };
    bank(&mut t, V2::new(10.0, 300.0), V2::new(430.0, 300.0)); // gun hedgerow
    // US line of departure: a hedgerow, thinned to a bare bank opposite the gun field (where the
    // base of fire can see the trench over it).
    bank(&mut t, V2::new(10.0, 80.0), V2::new(150.0, 80.0));
    bank(&mut t, V2::new(330.0, 80.0), V2::new(430.0, 80.0));
    t.walls.push(Wall { a: V2::new(150.0, 80.0), b: V2::new(330.0, 80.0), height_m: 0.8, thickness_m: 1.5, material: Material::Earth });
    bank(&mut t, V2::new(110.0, 80.0), V2::new(110.0, 300.0)); // the covered approach
    bank(&mut t, V2::new(430.0, 10.0), V2::new(430.0, 410.0));
    bank(&mut t, V2::new(10.0, 10.0), V2::new(10.0, 410.0));
    // Trench: a zig-zag fire trench, legs ~10 m, swinging TRENCH_ZIG_M either side of TRENCH_Y.
    t.excavations.push(Excavation::trench(trench_trace()));
    // Gun pits: ~7 m across on the field side of each gun, reaching the trench.
    for gx in GUNS_X { t.excavations.push(Excavation::gun_pit(V2::new(gx, TRENCH_Y - 5.0))); }
    // The MG 42's pit at the western end, on the trench (where the Gruppe's gunner stands).
    t.excavations.push(Excavation::mg_pit(V2::new(MG_PIT_X, trench_y_at(MG_PIT_X))));
    // Gates: one in each hedgerow corner used by the approach, and the gun hedgerow's farm gate.
    t.cut_gaps(Material::Hedge, &[V2::new(90.0, 80.0), V2::new(110.0, 280.0), V2::new(60.0, 300.0)], 4.0);
    t
}

pub fn brecourt(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    // E Co. 506th: trained since 1942, first action but well above line average (grade D).
    let q_us = Quality { hold_mrad: 0.75, training_months: 20.0, proficiency: 0.75, cohesion: 0.8 };
    // Battery gunners: green as infantry; the infantry Gruppe average (grade D; unit uncertain, docs/03 V2).
    let q_arty = Quality { hold_mrad: 1.3, training_months: 4.0, proficiency: 0.35, cohesion: 0.45 };
    let q_inf = Quality { hold_mrad: 1.0, training_months: 6.0, proficiency: 0.5, cohesion: 0.5 };
    let north = FRAC_PI_2;
    let south = -FRAC_PI_2;
    let (mg, asl, ger);
    {
        let mut b = Builder::new(&mut w);
        let sig = if cfg.no_whistles { Default::default() } else { pack::current().signals(US) };
        let us = b.unit("E Co. (Winters)", US, Echelon::Platoon, None, sig.clone(), q_us);
        // The scenario opens after Winters' reconnaissance: the MG teams are behind the bank
        // facing the trench, Winters and the assault team at the attack position behind the
        // N-S hedgerow, ~70 m from the western end of the trench (docs/03 V2 timeline).
        b.person(us, Billet::PlatoonLeader, "M1 rifle", 150, 4, V2::new(92.0, 228.0), north, q_us);
        // Base of fire: two M1919A4 teams (gunner + assistant) and their section leader; ~3 belts a gun (D).
        mg = b.unit("MG section", US, Echelon::Squad, Some(us), sig.clone(), q_us);
        b.w.unit_mut(mg).formation = Formation::Line;
        let mg_roster = [(Billet::SquadLeader, "M1 rifle", 150), (Billet::MgGunner, "M1919A4", 750), (Billet::MgAssistant, "M1 rifle", 120), (Billet::MgGunner, "M1919A4", 750), (Billet::MgAssistant, "M1 rifle", 120)];
        // `--no-bar` (sensitivity test): the base of fire with M1 rifles in place of its machine guns.
        for (i, (bt, wp, sp)) in mg_roster.into_iter().map(|(bt, wp, sp)| if cfg.variant("no_bar") && wp == "M1919A4" { (Billet::Rifleman, "M1 rifle", 150) } else { (bt, wp, sp) }).enumerate() {
            let j = b.jitter(1.0);
            b.person(mg, bt, wp, sp, 4, V2::new(163.0 + i as f64 * 6.0, 77.5) + j * 0.3, north, q_us);
        }
        // Assault team: Thompsons and rifles (Lt Compton's group in Winters' account).
        asl = b.unit("Assault team", US, Echelon::Squad, Some(us), sig, q_us);
        b.w.unit_mut(asl).formation = Formation::Column;
        let asl_roster = [(Billet::SquadLeader, "M1A1 Thompson", 180), (Billet::AsstSquadLeader, "M1 rifle", 150), (Billet::Rifleman, "M1A1 Thompson", 180), (Billet::Rifleman, "M1A1 Thompson", 180), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150)];
        for (i, (bt, wp, sp)) in asl_roster.into_iter().enumerate() {
            let j = b.jitter(1.0);
            b.person(asl, bt, wp, sp, 4, V2::new(97.0 - (i % 2) as f64 * 4.0, 240.0 - i as f64 * 4.0) + j, north, q_us);
        }

        // German: battery HQ, infantry Gruppe at the western end, four gun sections.
        let gsig = if cfg.no_whistles { Default::default() } else { pack::current().signals(GER) };
        ger = b.unit("Batterie", GER, Echelon::Platoon, None, gsig.clone(), q_arty);
        for (i, (bt, wp, sp)) in [(Billet::PlatoonLeader, "MP 40", 160), (Billet::Messenger, "Kar 98k", 60), (Billet::Messenger, "Kar 98k", 60)].into_iter().enumerate() {
            let x = 270.0 + i as f64 * 4.0;
            b.person(ger, bt, wp, sp, 2, V2::new(x, trench_y_at(x)), south, q_arty);
        }
        let section = |b: &mut Builder, name: &str, x0: f64, roster: &[(Billet, &str, u32)], q: Quality| {
            let u = b.unit(name, GER, Echelon::Squad, Some(ger), gsig.clone(), q);
            b.w.unit_mut(u).formation = Formation::Line;
            for (i, (bt, wp, sp)) in roster.iter().enumerate() {
                let x = x0 + (i as f64 - (roster.len() as f64 - 1.0) / 2.0) * 5.5;
                // in the trench (its centre line zig-zags about TRENCH_Y)
                b.person(u, *bt, wp, *sp, 3, V2::new(x, trench_y_at(x)), south, q);
            }
        };
        let inf: Vec<(Billet, &str, u32)> = vec![(Billet::SquadLeader, "MP 40", 160), (Billet::MgGunner, "MG 42", 1200), (Billet::MgAssistant, "Kar 98k", 60), (Billet::MgAmmo, "Kar 98k", 60), (Billet::AsstSquadLeader, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60), (Billet::Rifleman, "Kar 98k", 60)];
        section(&mut b, "Infanteriegruppe", 155.0, &inf, q_inf);
        let gun: Vec<(Billet, &str, u32)> = std::iter::once((Billet::SquadLeader, "MP 40", 96)).chain(std::iter::once((Billet::AsstSquadLeader, "Kar 98k", 45))).chain(std::iter::repeat_n((Billet::Rifleman, "Kar 98k", 45), 8)).collect();
        for (k, gx) in GUNS_X.iter().enumerate() {
            section(&mut b, &format!("Geschütz {}", k + 1), *gx, &gun, q_arty);
        }
    }
    // The Germans stand in their trench (the battery had not seen the approach); the US kneel
    // behind their cover.
    for p in w.persons.iter_mut() { p.posture = if p.side == GER { Posture::Standing } else { Posture::Kneeling }; }
    // Orders as Winters gave them (docs/03 V2): the MG teams open on the trench; once they have
    // fire on it the assault team goes in at the western end. Given straight to the two teams,
    // because the platoon leader's own plan would walk him across the open field to brief the
    // base of fire first (see the doctrine notes in the module header).
    give_order(&mut w, mg, Task::SupportByFire { pos: V2::new(175.0, 78.6), target: V2::new(SUPPORT_TARGET_X, TRENCH_Y) }, true);
    // The assault team first moves up the covered approach, in file behind the N-S hedgerow, to
    // an assault position within grenade range of the western end (Winters 2006: the team worked
    // along the hedgerow to the MG 42 at the end of the trench and grenaded it; docs/03 V2), the
    // same staging the platoon leader's own plan uses for a covered route (doctrine
    // `Ground::assault_route`: move to the attack position, assault from there); then it
    // assaults at ASSAULT_AT_S. Without the move it bounded straight across the open gun field
    // from the attack position, in view of the whole Infanteriegruppe at 40-60 m.
    give_order(&mut w, asl, Task::Move { to: ASSAULT_POS, formation: Formation::Column, pace: rb_core::person::Pace::Quick }, true);
    {
        let l = w.unit_leader(asl).unwrap();
        let o = rb_core::c2::Order { id: 2000 + asl.0 as u64, issuer: l, to: asl, task: Task::Assault { obj: V2::new(ENTRY_X, trench_y_at(ENTRY_X)) }, trigger: Trigger::AtTime(ASSAULT_AT_S), fire_at_will: true, issued_at: 1.0 };
        w.unit_mut(asl).orders.push(o.clone());
        w.person_mut(l).belief.orders.push(o);
    }
    // Winters briefed both teams at the attack position before the assault (docs/03 V2: the
    // reconnaissance, then the base of fire placed and the assault team told off), so every man
    // holds his team's order from the start, as at Lanzerath. Without this the men of the assault
    // team held no order (the leader's shouted order at t = 0 was not adopted) and bounded toward
    // whatever threat bearing they had, often away from the trench.
    for u in [mg, asl] {
        for o in w.unit(u).orders.clone() {
            for m in w.unit(u).members.clone() { if !w.person(m).belief.orders.iter().any(|x| x.id == o.id) { w.person_mut(m).belief.orders.push(o.clone()); } }
        }
    }
    // The battery order: the platoon leader's defend_line puts the five sections 60 m apart along
    // the trench (doctrine frontage), centred on gun 2, i.e. at x = 155 (MG 42), 215, 275, 335, 395.
    // Fire held until the enemy is close or fires: the battery did not see the approach and the
    // US base of fire opened the action (docs/03 V2 timeline).
    give_order(&mut w, ger, Task::Defend { pos: V2::new(275.0, TRENCH_Y), facing: south }, false);
    // The battery had held this position since before 6 June (its guns were firing on Utah exit
    // 2, docs/03 V2): every man knew his section's place in the trench and the standing fire order
    // before the action began, so the orders are in each man's belief from the start, as at
    // Lanzerath. Without this only the battery commander held the fire order at t = 0 and the
    // MG 42, still "without orders", opened at once on the US base of fire 220 m off, the
    // reverse of the sources (the US MGs opened the action).
    let po = w.unit(ger).orders[0].clone();
    for m in w.unit(ger).members.clone() { if !w.person(m).belief.orders.iter().any(|x| x.id == po.id) { w.person_mut(m).belief.orders.push(po.clone()); } }
    let secs = w.unit(ger).children.clone();
    let n = secs.len() as f64;
    for (i, sq) in secs.into_iter().enumerate() {
        // the platoon leader's own defend_line: sections a frontage apart along the trench
        let s = i as f64 - (n - 1.0) / 2.0;
        let x = 275.0 + 60.0 * s;
        give_order(&mut w, sq, Task::Defend { pos: V2::new(x, TRENCH_Y), facing: south - 0.2 * s.signum() }, false);
        let o = w.unit(sq).orders[0].clone();
        for m in w.unit(sq).members.clone() { if !w.person(m).belief.orders.iter().any(|x| x.id == o.id) { w.person_mut(m).belief.orders.push(o.clone()); } }
    }
    w
}
