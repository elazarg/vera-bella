//! lanzerath: Lanzerath ridge, 16 Dec 1944 (docs/03 V1).
use crate::scenario::prelude::*;
use super::sides::{GER, US};

pub fn scenario() -> Scenario {
    Scenario {
        name: "lanzerath", order: 40, status: Status::Ready,
        title: "Lanzerath ridge", subtitle: "16 Dec 1944 · Ardennes · I&R platoon holds a wood edge",
        section: Section::History, group: "", biome: Some("snow"),
        summary: "Lanzerath ridge, 16 Dec 1944 (docs/03 V1): a US I&R platoon in foxholes at a wood edge meets frontal assaults by German paratroop platoons across open pasture",
        terrain: Arc::new(lanzerath_terrain), build: Arc::new(lanzerath), kind: Kind::Attack, ends: None, attacker: GER, objective: LANZERATH_OBJ, pack: "1944",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: None,
    }
}

// ------------------------------------------------------------------ Lanzerath ridge (vignette V1)
//
// Source: docs/03-sources-and-vignettes.md V1 (Della-Giustina 1996; Finch & Mordica 1992; Wijers 2009).
// Modelled: the frontal phase. Two German platoons assault at once, two more after 20 minutes
// (compressed; historically the attacks were hours apart). Every US man is in his own
// log-covered foxhole (core `Excavation`). Not modelled: the opening barrage
// (no US casualties), the .50 on the jeep, the wire fence (no movement obstacles yet), snow (no
// surface layer yet), the dusk flank attack through the woods.
// Check: frontal assaults fail with attacker losses far above defender losses.

/// 520 × 560 m: road with a ditch at y ≈ 180, open pasture rising ~9 m to a pine forest whose
/// edge is at y ≈ 420; US foxholes just inside the edge on a ~275 m front.
pub fn lanzerath_terrain() -> Terrain {
    let mut t = Terrain::flat(520.0, 560.0, 4.0); // y from the assembly area (south) to the forest (north)
    t.relief_m = rb_core::terrain::RELIEF_OPEN_FIELD.v(); // farmland micro-relief (grade D)
    for j in 0..t.ny { for i in 0..t.nx {
        let (x, y) = (i as f64 * t.cell_m, j as f64 * t.cell_m);
        let k = j * t.nx + i;
        // A low fold south of the road (y ≈ 110) hides the assembly area from the ridge. 5 m: the
        // least height whose dead ground (seen from a kneeling man on the ridge 9 m up and ~320 m
        // away) covers a standing man to ~200 m behind the crest, so the platoons form up unseen
        // and are first seen coming over it at ~320 m. Historically the attackers formed up in and
        // behind Lanzerath village and its road ditches, out of sight of the ridge (docs/03 V1);
        // the fold stands in for that dead ground (grade T: terrain sketch, not survey).
        let fold = 5.0 * (-((y - 110.0) / 30.0).powi(2)).exp();
        t.height_m[k] = (9.0 * ((y - 180.0) / 240.0).clamp(0.0, 1.0) + fold + 0.6 * (x / 70.0).sin()) as f32;
        if y > 420.0 { t.veg_height_m[k] = 14.0; t.veg_extinction[k] = 0.10; } // pines
        if x > 420.0 && y < 200.0 { t.veg_height_m[k] = 6.0; t.veg_extinction[k] = 0.3; } // village edge (no building model yet)
    }}
    // Road ditch: a shallow cut that gives cover to prone men on its north side.
    t.walls.push(Wall { a: V2::new(0.0, 186.0), b: V2::new(520.0, 186.0), height_m: 0.45, thickness_m: 1.0, material: Material::Earth });
    t
}
pub const LANZERATH_OBJ: V2 = V2 { x: 260.0, y: 424.0 };
/// Overhead cover of the I&R platoon's foxholes: logs with earth and snow over them, m (docs/03
/// V1: "log-covered, snow-camouflaged"; the position had been occupied since 11 Dec; thickness
/// grade D: a layer of 6–8 in logs and a little spoil, FM 5-15, 1944, from memory).
pub const LANZERATH_LOG_COVER_M: f64 = 0.3;

pub fn lanzerath(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let q_us = Quality { hold_mrad: 0.8, training_months: 10.0, proficiency: 0.7, cohesion: 0.7 }; // I&R platoon: picked men (grade D)
    let q_fj = Quality { hold_mrad: 1.1, training_months: 3.0, proficiency: 0.35, cohesion: 0.4 }; // 9th FJ Regt: newly raised, ex-Luftwaffe personnel (grade D, docs/03 V1)
    let mut fj_platoons = vec![];
    let mut squad_sectors = vec![];
    let us;
    {
        let mut b = Builder::new(&mut w);
        let sig = pack::current().signals(US);
        us = b.unit("I&R Platoon", US, Echelon::Platoon, None, sig.clone(), q_us);
        let edge_y = 424.0;
        // 18 men + 4-man FO team = 22 (docs/03 V1): HQ of 4 and three squads of 6. Weapons: M1
        // rifles and carbines, 2 BAR, 1 light MG. The HQ starts where the platoon leader's drill
        // places him in a defence (40 m behind the line), so nobody has to move at the start.
        let hq = [(Billet::PlatoonLeader, "M1 carbine", 90), (Billet::PlatoonSergeant, "M1 rifle", 150), (Billet::Messenger, "M1 rifle", 120), (Billet::Rifleman, "M1 carbine", 90)];
        for (i, (bt, wp, sp)) in hq.into_iter().enumerate() {
            let pos = V2::new(252.0 + i as f64 * 5.0, edge_y + 40.0);
            b.person(us, bt, wp, sp, 3, pos, std::f64::consts::FRAC_PI_2, q_us);
            b.w.terrain.excavations.push(Excavation::foxhole(pos, LANZERATH_LOG_COVER_M));
        }
        let squads: [&[(Billet, &str, u32)]; 3] = [
            &[(Billet::SquadLeader, "M1 rifle", 150), (Billet::AutoRifleman, "M1918A2 BAR", 400), (Billet::AsstAutoRifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 carbine", 90)],
            &[(Billet::SquadLeader, "M1 rifle", 150), (Billet::MgGunner, "M1919A4", 1250), (Billet::MgAssistant, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 carbine", 90)],
            &[(Billet::SquadLeader, "M1 rifle", 150), (Billet::AutoRifleman, "M1918A2 BAR", 400), (Billet::AsstAutoRifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 rifle", 150), (Billet::Rifleman, "M1 carbine", 90)],
        ];
        for (s, roster) in squads.iter().enumerate() {
            let sq = b.unit(&format!("{} Squad", ["1st", "2nd", "3rd"][s]), US, Echelon::Squad, Some(us), sig.clone(), q_us);
            b.w.unit_mut(sq).formation = Formation::Line;
            let x0 = 130.0 + s as f64 * 92.0;
            squad_sectors.push((sq, V2::new(x0 + (roster.len() - 1) as f64 * 6.5, edge_y + 2.0)));
            for (i, (bt, wp, sp)) in roster.iter().enumerate() {
                let pos = V2::new(x0 + i as f64 * 13.0, edge_y + 2.0);
                b.person(sq, *bt, wp, *sp, 4, pos, std::f64::consts::FRAC_PI_2, q_us);
                // His foxhole, log-covered (docs/03 V1): standing on its floor he shows head and
                // shoulders over the parapet; crouched he is below ground (core `Excavation::foxhole`).
                b.w.terrain.excavations.push(Excavation::foxhole(pos, LANZERATH_LOG_COVER_M));
            }
        }
        // German paratroop platoons, formed up behind the road ditch.
        let mut fj_cfg = cfg.clone();
        fj_cfg.quality[GER.0 as usize] = q_fj;
        for k in 0..4 {
            let x = [170.0, 350.0, 120.0, 400.0][k];
            let y = if k < 2 { 70.0 } else { 40.0 };
            let u = build_unit(&mut b, "german_platoon", V2::new(x, y), std::f64::consts::FRAC_PI_2, Some(140.0), &fj_cfg);
            b.w.unit_mut(u).name = format!("FJ Zug {}", k + 1);
            for c in b.w.unit(u).children.clone() { let n = format!("FJ{} {}", k + 1, b.w.unit(c).name); b.w.unit_mut(c).name = n; }
            fj_platoons.push(u);
        }
    }
    // The US stand in their holes watching their sectors; the paratroopers lie in the assembly area.
    for p in w.persons.iter_mut() { p.posture = if p.side == US { Posture::Standing } else { Posture::Prone }; }
    // Bouck's platoon held fire until the attackers reached the wire ~100 m out (docs/03 V1).
    // The position had been occupied since 11 Dec: every man had been briefed on his squad's
    // sector and on the fire order before the attack, so the orders are in each man's belief
    // from the start (without them a man holds no order and fires at will).
    let south = -std::f64::consts::FRAC_PI_2;
    give_order(&mut w, us, Task::Defend { pos: V2::new(260.0, 426.0), facing: south }, false);
    let po = w.unit(us).orders[0].clone();
    for m in w.unit(us).members.clone() { if !w.person(m).belief.orders.iter().any(|x| x.id == po.id) { w.person_mut(m).belief.orders.push(po.clone()); } }
    for (sq, centre) in squad_sectors {
        give_order(&mut w, sq, Task::Defend { pos: centre, facing: south }, false);
        let o = w.unit(sq).orders[0].clone();
        for m in w.unit(sq).members.clone() { if !w.person(m).belief.orders.iter().any(|x| x.id == o.id) { w.person_mut(m).belief.orders.push(o.clone()); } }
    }
    for (k, u) in fj_platoons.into_iter().enumerate() {
        let obj = V2::new([200.0, 320.0, 160.0, 360.0][k], 424.0);
        give_order(&mut w, u, Task::Assault { obj }, true);
        if k >= 2 {
            // Second wave: 20 minutes later.
            let l = w.unit_leader(u).unwrap();
            for o in w.person_mut(l).belief.orders.iter_mut() { o.trigger = rb_core::c2::Trigger::AtTime(1200.0); }
            for o in w.unit_mut(u).orders.iter_mut() { o.trigger = rb_core::c2::Trigger::AtTime(1200.0); }
        }
    }
    w
}
