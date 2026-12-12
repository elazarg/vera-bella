//! `moments` of a replay (render/SCHEMA.md "moments", V5): what happened, read from the run's
//! record (rb-sim `stats::record`, docs/38 §13.1), for the viewer's marks on the timeline and its
//! list of moments. General: chosen by the record's kinds, never by a scenario. Per side the first
//! sight of an enemy, the first shot, the first hit on an enemy and the first man out of the fight;
//! per unit its first man routed and its first man to give himself up; every vehicle knocked out.
//! Each row carries how many marks of its kind and key the run has (`n`), so the list can say "the
//! first of 31".
use rb_sim::stats::record::{record, Kind, NONE};
use std::collections::BTreeMap;

/// `"moments":[[t, kind, side, who, other, x, y, n], ...]` in time order: `who` and `other` as the
/// record has them (a person index; for `knocked_out` `who` is the vehicle's index in `platforms`
/// and `other` the man whose round went through), -1 none; `x, y` the mark's own place, null when
/// it has none (a man's: the viewer takes his place at `t`).
pub fn moments_json(w: &rb_core::World, stats: &rb_sim::stats::Stats) -> String {
    let r = record(w, stats);
    let unit = |p: u32| r.person_unit.get(p as usize).copied().unwrap_or(NONE);
    let key = |m: &rb_sim::stats::record::Mark| -> Option<(&'static str, u32)> {
        Some(match m.kind {
            Kind::Detected => ("sight", m.side as u32),
            Kind::Shot => ("shot", m.side as u32),
            Kind::Hit if m.flag & 1 == 0 => ("hit", m.side as u32),
            Kind::Casualty => ("casualty", m.side as u32),
            Kind::Nerve if m.item == 3 => ("rout", unit(m.who)),
            Kind::Surrendered => ("surrender", unit(m.who)),
            Kind::KnockedOut => ("knocked_out", m.who),
            _ => return None,
        })
    };
    let mut first: BTreeMap<(&'static str, u32), (usize, usize)> = BTreeMap::new();
    for (i, m) in r.marks.iter().enumerate() {
        if let Some(k) = key(m) { first.entry(k).or_insert((i, 0)).1 += 1; }
    }
    let mut rows: Vec<(usize, &'static str, usize)> = first.into_iter().map(|((name, _), (i, n))| (i, name, n)).collect();
    rows.sort_by(|a, b| r.marks[a.0].t.total_cmp(&r.marks[b.0].t).then(a.0.cmp(&b.0)));
    let id = |x: u32| if x == NONE { -1 } else { x as i64 };
    let v: Vec<String> = rows.iter().map(|&(i, name, n)| {
        let m = &r.marks[i];
        let xy = m.place().map_or("null,null".into(), |p| format!("{:.1},{:.1}", p.x, p.y));
        format!("[{:.1},\"{name}\",{},{},{},{xy},{n}]", m.t, m.side, id(m.who), id(m.other))
    }).collect();
    format!(",\"moments\":[{}]", v.join(","))
}
