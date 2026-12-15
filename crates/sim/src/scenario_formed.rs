//! Formed bodies in close order (docs/07 §8.1): a battalion of companies dressed in line or in
//! column, every man a close-order controller (rb-doctrine `close_order`); the bodies are the
//! pack's (`[formed.*]`), where each man stands is the doctrine's drill (`close_order` tables).
//! Built by the scenario files' `formed` forces (`scenario_data`; first used by Maida,
//! data/eras/napoleonic/scenarios/maida-1806.toml).
use crate::pack;
use crate::scenario::{Builder, Quality};
use rb_core::c2::{Order, Task, Trigger};
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::world::World;
use rb_core::{Side, UnitId, V2};
use rb_data::formed::Formed;

/// Roles of one company in succession order, and of the staff.
pub fn company_roles(f: &Formed) -> Vec<Billet> {
    let mut v = f.officers.clone();
    v.extend(std::iter::repeat_n(Billet::SquadLeader, f.sergeants as usize));
    v.extend(std::iter::repeat_n(Billet::Messenger, f.drummers as usize));
    v.extend(std::iter::repeat_n(Billet::Rifleman, f.rank_and_file as usize));
    v
}

/// Give an order to a unit and brief every man of it (formed bodies are told the movement before
/// it begins; the words of command during it come by voice).
pub fn brief(w: &mut World, unit: UnitId, task: Task) {
    let leader = w.unit_leader(unit).expect("unit has a leader");
    let o = Order { id: 1000 + unit.0 as u64, issuer: leader, to: unit, task, trigger: Trigger::Now, fire_at_will: false, issued_at: 0.0 };
    w.unit_mut(unit).orders.push(o.clone());
    for m in w.unit(unit).members.clone() { w.person_mut(m).belief.orders.push(o.clone()); }
}

/// Dress a battalion: its companies `per_row` abreast, rows one behind the other (in line:
/// all abreast), front centre at `front`, facing `facing`; each company's order from `task` of
/// its anchor. Returns the battalion's staff unit.
///
/// Light companies (`Formed::light`, the last of those dressed) with a skirmish drill in the
/// doctrine (docs/07 §11.8): extended as a chain (`CloseOrder::skirmish_places`), side by side,
/// `screen_m` ahead of `front`, unit formation `Skirmish`; the other companies and the staff are
/// then its supports (formation `Column`). Without either, every company is dressed as before.
pub fn battalion(b: &mut Builder, f: &Formed, companies: usize, side: Side, front: V2, facing: f64, per_row: usize, q: Quality, task: &dyn Fn(V2) -> Task) -> UnitId {
    let era = pack::current();
    // (the body's own army: its side's, or an ally with a doctrine of its own, `Era::allies`)
    let army = era.army_ix(f.army);
    let co = era.doctrine_of(side, army).close_order.clone().expect("close-order doctrine");
    let sig = era.signals_of(side, army);
    let fwd = V2::from_angle(facing);
    let left = fwd.perp();
    let roles = company_roles(f);
    let ranks = co.line_ranks;
    let places = co.places(&roles, ranks);
    let files = (f.rank_and_file as usize).div_ceil(ranks) as f64;
    let width = (files + 1.0) * co.file_m;
    let depth = (ranks as f64 - 1.0) * co.rank_m + co.closer_m + 1.0;
    let companies = companies.min(f.companies.len());
    let light = if co.skirmish.is_some() && (f.light as usize) < companies { f.light as usize } else { 0 };
    let formed = companies - light;
    let main = if light > 0 { Formation::Column } else { Formation::Line };
    let rows = formed.div_ceil(per_row);
    let staff = b.unit(f.name, side, Echelon::Battalion, None, sig.clone(), q);
    b.w.unit_mut(staff).formation = main;
    b.w.unit_mut(staff).close_order = true;
    b.w.unit_mut(staff).army = army;
    let mut anchors = vec![];
    let chain = if light > 0 { co.skirmish_places(&roles) } else { vec![] };
    let chain_w = chain.iter().map(|p| p.y.abs()).fold(0.0, f64::max) * 2.0 + 10.0;
    for (i, name) in f.companies.iter().take(companies).enumerate() {
        let is_light = i >= formed;
        let (anchor, places) = if is_light {
            let k = i - formed;
            let lat = (k as f64 - (light as f64 - 1.0) / 2.0) * chain_w;
            (front - left * lat + fwd * co.skirmish.as_ref().map_or(0.0, |d| d.screen_m), &chain)
        } else {
            let (row, col) = (i / per_row, i % per_row);
            // Companies from the right: the right of the line (or of a row) is -left.
            let lat = (col as f64 - (per_row as f64 - 1.0) / 2.0) * (width + co.company_gap_m);
            (front - left * lat - fwd * row as f64 * (depth + co.column_gap_m), &places)
        };
        let u = b.unit(&format!("{} {}", f.name, name), side, Echelon::Company, Some(staff), sig.clone(), q);
        b.w.unit_mut(u).formation = if is_light { Formation::Skirmish } else { main };
        b.w.unit_mut(u).close_order = true;
        b.w.unit_mut(u).army = army;
        for (r, off) in roles.iter().zip(places) {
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
