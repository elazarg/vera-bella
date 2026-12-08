//! Maida, 4 July 1806 (docs/07 §7 N1): Kempt's light battalion, in line two deep, receives the
//! 1er Léger coming on in two battalion columns across the level plain. The first scenario of the
//! napoleonic pack, and the first fight of formed bodies: every man is a close-order controller
//! (rb-doctrine `close_order`), the bodies and the drill are the pack's (`[formed.*]`, doctrine
//! `close_order` tables).
//!
//! Ground: a level, open sandy plain (Oman pp. 50-53), no cover; light wind from the west (the
//! sea breeze of the morning, grade D). The columns start 250 m from the line (the French came
//! down from the heights of Maida over ~3 km; the last 250 m are modelled, a scenario convention
//! that leaves the approach out). No artillery, no skirmishers: in the decisive phase the
//! skirmishers had run in (Oman p. 53).
use crate::scenario::prelude::*;
use rb_data::formed::Formed;

/// Side indices of the napoleonic pack (pack.toml `sides`).
pub const BRITISH: Side = Side(0);
pub const FRENCH: Side = Side(1);

/// The scenario (registered by crates/sim/build.rs).
pub fn scenario() -> Scenario {
    Scenario {
        name: "maida-1806", order: 120, status: Status::Ready,
        title: "Maida", subtitle: "4 July 1806 · Calabria · British line v French column",
        section: Section::History, group: "", biome: None,
        summary: "Maida, 4 Jul 1806 (docs/07 N1): Kempt's light battalion, 2 deep, receives the 1er Léger's two battalion columns on the open plain",
        terrain: maida_terrain, build: maida, kind: Kind::Attack, attacker: FRENCH, objective: MAIDA_LINE, pack: "napoleonic",
        gallery_limit_s: DEFAULT_LIMIT_S, gallery_hz: None, gallery_seeds: None,
    }
}

/// The centre of Kempt's line, m.
pub const MAIDA_LINE: V2 = V2 { x: 400.0, y: 150.0 };
/// Distance from the line to the heads of the columns at the start, m (scenario convention).
pub const START_GAP_M: f64 = 250.0;
/// Distance between the centres of the two battalion columns, m (deploying interval of a
/// battalion, estimate: they came on side by side, Oman p. 53).
pub const COLUMN_SPACING_M: f64 = 90.0;
/// Scale (P9 cost, scenario convention): the fight is modelled at half strength on both sides,
/// keeping the ratio of ~694 to ~1,600: four of Kempt's seven companies (~395) against one of
/// the two battalions of the 1er Léger (~800). Every man perceives every man in this open
/// fight, so the full 2,300 cost ~4x as much (~3 CPU s per simulated s); the bands are shares
/// and ratios, which half scale keeps.
pub const BRITISH_COMPANIES: usize = 4;
pub const FRENCH_BATTALIONS: usize = 1;

pub fn maida_terrain() -> Terrain { Terrain::flat(800.0, 700.0, 4.0) }

/// Roles of one company in succession order, and of the staff.
fn company_roles(f: &Formed) -> Vec<Billet> {
    let mut v = f.officers.clone();
    v.extend(std::iter::repeat_n(Billet::SquadLeader, f.sergeants as usize));
    v.extend(std::iter::repeat_n(Billet::Messenger, f.drummers as usize));
    v.extend(std::iter::repeat_n(Billet::Rifleman, f.rank_and_file as usize));
    v
}

/// Give an order to a unit and brief every man of it (formed bodies are told the movement before
/// it begins; the words of command during it come by voice).
fn brief(w: &mut World, unit: UnitId, task: Task) {
    let leader = w.unit_leader(unit).expect("unit has a leader");
    let o = Order { id: 1000 + unit.0 as u64, issuer: leader, to: unit, task, trigger: Trigger::Now, fire_at_will: false, issued_at: 0.0 };
    w.unit_mut(unit).orders.push(o.clone());
    for m in w.unit(unit).members.clone() { w.person_mut(m).belief.orders.push(o.clone()); }
}

/// Dress a battalion: its companies `per_row` abreast, rows one behind the other (in line:
/// all abreast), front centre at `front`, facing `facing`; each company's order from `task` of
/// its anchor. Returns the battalion's staff unit.
fn battalion(b: &mut Builder, f: &Formed, companies: usize, side: Side, front: V2, facing: f64, per_row: usize, q: Quality, task: &dyn Fn(V2) -> Task) -> UnitId {
    let era = pack::current();
    let co = era.doctrine(side).close_order.clone().expect("close-order doctrine");
    let sig = era.signals(side);
    let fwd = V2::from_angle(facing);
    let left = fwd.perp();
    let roles = company_roles(f);
    let ranks = co.line_ranks;
    let places = co.places(&roles, ranks);
    let files = (f.rank_and_file as usize).div_ceil(ranks) as f64;
    let width = (files + 1.0) * co.file_m;
    let depth = (ranks as f64 - 1.0) * co.rank_m + co.closer_m + 1.0;
    let rows = companies.min(f.companies.len()).div_ceil(per_row);
    let staff = b.unit(f.name, side, Echelon::Company, None, sig.clone(), q);
    b.w.unit_mut(staff).formation = Formation::Line;
    b.w.unit_mut(staff).close_order = true;
    let mut anchors = vec![];
    for (i, name) in f.companies.iter().take(companies).enumerate() {
        let (row, col) = (i / per_row, i % per_row);
        // Companies from the right: the right of the line (or of a row) is -left.
        let lat = (col as f64 - (per_row as f64 - 1.0) / 2.0) * (width + co.company_gap_m);
        let anchor = front - left * lat - fwd * row as f64 * (depth + co.column_gap_m);
        let u = b.unit(&format!("{} {}", f.name, name), side, Echelon::Platoon, Some(staff), sig.clone(), q);
        b.w.unit_mut(u).formation = Formation::Line;
        b.w.unit_mut(u).close_order = true;
        for (r, off) in roles.iter().zip(&places) {
            let id = b.person(u, *r, f.weapon, f.spare, 0, anchor + fwd * off.x + left * off.y, facing, q);
            b.w.person_mut(id).name = format!("{} {} ({})", f.name_of(*r, false), id.0, name);
        }
        anchors.push((u, anchor));
    }
    // The staff behind the centre of the rear row.
    let back = front - fwd * (rows as f64 * (depth + co.column_gap_m) + 4.0);
    for (k, r) in f.staff.iter().enumerate() {
        let id = b.person(staff, *r, f.weapon, f.spare, 0, back + left * (k as f64 * 2.0), facing, q);
        b.w.person_mut(id).name = format!("{} {} ({})", f.name_of(*r, true), id.0, f.name);
    }
    for (u, a) in anchors { brief(b.w, u, task(a)); }
    let staff_anchor = back;
    brief(b.w, staff, task(staff_anchor));
    staff
}

pub fn maida(cfg: &ScenarioConfig, terrain: &Terrain) -> World {
    let mut w = empty_world(cfg.seed, terrain.clone(), pack::catalogue());
    let era = pack::current();
    w.sides = era.sides.iter().map(|a| SideInfo { name: a.name.into() }).collect();
    w.wind = V2::new(2.0, 0.0);
    let kempt = rb_data::formed::formed(era.pack, "kempt_light").unwrap_or_else(|e| panic!("pack {}: {e}", era.pack.id));
    let leger = rb_data::formed::formed(era.pack, "leger_battalion").unwrap_or_else(|e| panic!("pack {}: {e}", era.pack.id));
    let (north, south) = (FRAC_PI_2, -FRAC_PI_2);
    {
        let mut b = Builder::new(&mut w);
        // Kempt's line, its companies abreast, two deep, facing the French.
        battalion(&mut b, &kempt, BRITISH_COMPANIES, BRITISH, MAIDA_LINE, north, BRITISH_COMPANIES, cfg.quality(BRITISH), &|a| Task::Defend { pos: a, facing: north });
        // The 1er Léger: columns of divisions (two companies abreast), side by side, marching on
        // the line and through it.
        for k in 0..FRENCH_BATTALIONS {
            let x = MAIDA_LINE.x + (k as f64 - (FRENCH_BATTALIONS as f64 - 1.0) / 2.0) * COLUMN_SPACING_M;
            let front = V2::new(x, MAIDA_LINE.y + START_GAP_M);
            let through = 40.0;
            battalion(&mut b, &leger, leger.companies.len(), FRENCH, front, south, 2, cfg.quality(FRENCH), &move |a: V2| Task::Assault { obj: V2::new(a.x, MAIDA_LINE.y - through) });
        }
    }
    w
}
