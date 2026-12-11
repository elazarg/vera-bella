//! Mounted bodies (docs/22): a formed body named in the pack's `[mounted]` is a regiment of
//! squadrons (its `companies`), each dressed two deep by the army's cavalry drill
//! (`[doctrine.<id>.cavalry]`, rb-doctrine `cavalry::Drill::places`), every man on a horse of the
//! pack's type with its blade (front rank and rear rank may differ: lances in front). The men
//! are close-order controllers (rb-doctrine `close_order::Formed`), which hand a man on a horse
//! to the cavalry drill.
use crate::pack;
use crate::scenario::{Builder, Quality};
use crate::scenario_formed::{brief, company_roles};
use rb_core::c2::Task;
use rb_core::mount::{Horse, Rider};
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::{Side, UnitId, V2};
use rb_data::formed::Formed;
use rb_data::mounted::Mounted;

/// Dress a regiment's squadrons abreast (`per_row` a row, rows `rank_m` x 4 apart), front
/// centre at `front`, facing `facing`; each squadron's order from `task` of its anchor. Returns
/// the staff unit (its officers ride behind the centre).
pub fn squadrons(b: &mut Builder, f: &Formed, m: &Mounted, n: usize, side: Side, front: V2, facing: f64, per_row: usize, q: Quality, task: &dyn Fn(V2) -> Task) -> UnitId {
    let era = pack::current();
    let army = era.army_ix(f.army);
    let d = era.doctrine_of(side, army).cavalry.clone().unwrap_or_else(|| panic!("mounted body {}: the army's doctrine has no [cavalry] drill", f.id));
    let sig = era.signals_of(side, army);
    let fwd = V2::from_angle(facing);
    let left = fwd.perp();
    let roles = company_roles(f);
    let places = d.places(&roles);
    let files = roles.iter().filter(|r| **r == Billet::Rifleman).count().div_ceil(2) as f64;
    let width = (files + 2.0) * d.file_m;
    let depth = 2.0 * d.rank_m + 2.0 * d.rank_m;
    let gap = 12.0; // interval between squadrons in line, m (estimate: the French 1/4 of a squadron front was the rule for échelons; docs/22 §2)
    let n = n.min(f.companies.len());
    let rows = n.div_ceil(per_row.max(1));
    let staff = b.unit(f.name, side, Echelon::Company, None, sig.clone(), q);
    b.w.unit_mut(staff).formation = Formation::Line;
    b.w.unit_mut(staff).close_order = true;
    b.w.unit_mut(staff).army = army;
    let mut anchors = vec![];
    let horse = |b: &mut Builder, id: rb_core::PersonId, rear: bool| {
        let p = b.w.person(id);
        let (load, pos) = (p.physio.mass_kg + p.kit.carried_kg + m.kit_kg, p.pos);
        let i = id.0 as usize;
        if b.w.riders.len() <= i { b.w.riders.resize(i + 1, None); }
        let mut h = Horse::new(m.horse, load);
        h.heading = facing;
        h.pos = pos;
        b.w.riders[i] = Some(Rider { horse: h, mounted: true, blade: Some(if rear { m.rear_blade } else { m.front_blade }), trapped_until: -1e9, fell_at: None });
    };
    for (i, name) in f.companies.iter().take(n).enumerate() {
        let (row, col) = (i / per_row.max(1), i % per_row.max(1));
        let lat = (col as f64 - (per_row.max(1) as f64 - 1.0) / 2.0) * (width + gap);
        let anchor = front - left * lat - fwd * row as f64 * (depth + gap);
        let u = b.unit(&format!("{} {}", f.name, name), side, Echelon::Platoon, Some(staff), sig.clone(), q);
        b.w.unit_mut(u).formation = Formation::Line;
        b.w.unit_mut(u).close_order = true;
        b.w.unit_mut(u).army = army;
        let mut k = 0usize;
        for (r, off) in roles.iter().zip(&places) {
            let id = b.person(u, *r, f.weapon, f.spare, 0, anchor + fwd * off.x + left * off.y, facing, q);
            b.w.person_mut(id).name = format!("{} {} ({})", f.name_of(*r, false), id.0, name);
            let rear = *r == Billet::Rifleman && { k += 1; k % 2 == 0 };
            horse(b, id, rear);
        }
        anchors.push((u, anchor));
    }
    // The colonel and his staff behind the centre.
    let back = front - fwd * (rows as f64 * (depth + gap) + 6.0);
    for (k, r) in f.staff.iter().enumerate() {
        let id = b.person(staff, *r, f.weapon, f.spare, 0, back + left * (k as f64 * 3.0), facing, q);
        b.w.person_mut(id).name = format!("{} {} ({})", f.name_of(*r, true), id.0, f.name);
        horse(b, id, false);
    }
    let len = b.w.persons.len();
    if b.w.riders.len() < len { b.w.riders.resize(len, None); }
    for (u, a) in anchors { brief(b.w, u, task(a)); }
    brief(b.w, staff, task(back));
    staff
}
