//! Field engineering of a data scenario (docs/20 §6): wire kinds on the map's belts, engineer
//! tools issued to men, minefields laid, the measured crossing. Nothing here runs for a
//! scenario without them, so every other scenario builds exactly as before.
use crate::pack;
use rb_core::engineering::*;
use rb_core::terrain::Terrain;
use rb_core::{PersonId, Rng, Side, World, V2};
use rb_data::scenario::{MapDef, ScenarioDef};

/// Fill each belt's wire (`WireSpec`) from its kind (`[wire.<kind>]` of the pack): depth and
/// pass speed unless the file gave them; the believed-maps rule.
pub fn wire(t: &mut Terrain, m: &MapDef) {
    if m.believed_maps { t.rules.believed_maps = true; }
    let era = pack::current();
    for (o, k) in t.obstacles.iter_mut().zip(&m.wire_kinds) {
        let Some(k) = k else { continue };
        let w = era.eng.wire_kind(k).unwrap_or_else(|| panic!("map.wire: no wire kind {k:?} in pack {} (engineering.toml [wire.*])", era.pack.id));
        if o.depth_m.is_nan() { o.depth_m = w.depth_m.v(); }
        if o.pass_speed_mps.is_nan() { o.pass_speed_mps = 1.0 / w.cross_s_per_m.v(); }
        o.wire = Some(WireSpec { kind: w.name, height_m: w.height_m.v(), catch_per_m: w.catch_per_m.v(), free_s: w.free_s.v(), cut_s_per_m: w.cut_s_per_m.v(), lane_m: w.lane_m.v() });
    }
}

/// The pack's engineering catalogue in the world (once).
fn catalogue(w: &mut World) {
    if w.eng.tools.is_empty() && w.eng.mine_types.is_empty() && w.eng.wire_kinds.is_empty() {
        let e = &pack::current().eng;
        w.eng.wire_kinds = e.wire_kinds.clone();
        w.eng.mine_types = e.mine_types.clone();
        w.eng.tools = e.tools.clone();
        w.eng.shell_cut = e.shell_cut.clone();
        w.eng.take_up_s = e.take_up_s;
        w.eng.own_fields_known = e.own_fields_known;
    }
}

/// Issue engineer tools to a man (docs/20 §5): his kit and his load (docs/19: carried and
/// role mass) grow by their mass.
pub fn issue(w: &mut World, id: PersonId, tools: &[(&str, u32)]) {
    if tools.is_empty() { return }
    catalogue(w);
    let n = w.persons.len();
    if w.eng.kit.len() < n { w.eng.kit.resize(n, Kit::default()); }
    let mut kg = 0.0;
    for (name, count) in tools {
        let t = w.eng.tool(name).unwrap_or_else(|| panic!("tools: no tool {name:?} in pack {} (engineering.toml [[tool]])", pack::current().pack.id));
        kg += w.eng.tools[t as usize].mass_kg.v() * *count as f64;
        let k = &mut w.eng.kit[id.0 as usize];
        match k.tools.iter_mut().find(|e| e.0 == t) { Some(e) => e.1 += count, None => k.tools.push((t, *count)) }
    }
    let p = w.person_mut(id);
    p.kit.carried_kg += kg;
    p.kit.load.role_kg += kg;
}

/// Lay the scenario's minefields (mines scattered at random in each strip from a setup stream
/// of their own, docs/20 §3), brief the other side on fields it knows of, set the measured
/// crossing.
pub fn finish(w: &mut World, def: &ScenarioDef) {
    let e = &def.eng;
    if e.minefields.is_empty() && e.crossing.is_none() && w.eng.kit.is_empty() && def.map.wire_kinds.iter().all(Option::is_none) { return }
    catalogue(w);
    let n = w.persons.len();
    if w.eng.kit.len() < n { w.eng.kit.resize(n, Kit::default()); }
    let mut rng = Rng::stream(w.seed, &[rb_core::rng::tag::SETUP, 0xE161]);
    for (fi, f) in e.minefields.iter().enumerate() {
        let dir = (f.b - f.a).norm();
        let len = f.a.dist(f.b);
        let total: u32 = f.mines.iter().map(|m| m.1).sum();
        let mut k = 0u32;
        let mut at_only = true;
        for (name, count) in &f.mines {
            let ty = w.eng.mine_type(name).unwrap_or_else(|| panic!("minefield {:?}: no mine type {name:?} in pack {}", f.label, pack::current().pack.id));
            at_only &= w.eng.mine_types[ty as usize].class == MineClass::AntiTank;
            for _ in 0..*count {
                // a row: evenly along the line (a necklace); else scattered in the strip
                let pos = if f.row { f.a + dir * (len * (k as f64 + 0.5) / total.max(1) as f64) } else { f.a + dir * (len * rng.f64()) + dir.perp() * (f.depth_m * (rng.f64() - 0.5)) };
                k += 1;
                let pos = w.terrain.clamp(pos);
                // (a mine in a lane cleared before the start was lifted then: drawn all the same,
                // so the stream of the rest of the field does not move)
                let cleared = f.lanes.iter().any(|l| l.cleared && strip_covers(l.a, l.b, 0.5 * l.width_m, pos));
                w.eng.mines.push(Mine { pos, ty, field: fi as u16, state: if cleared { MineState::Lifted } else { MineState::Live } });
            }
        }
        w.eng.fields.push(Minefield { label: f.label.clone(), a: f.a, b: f.b, depth_m: f.depth_m, side: Side(f.side), marked: f.marked, surface: f.surface, at_only });
        if f.known {
            // charted: the other side's men are told of it in their briefing
            let m = MineMark { a: f.a, b: f.b, half_w: 0.5 * f.depth_m, at: 0.0, cue: MineCue::Told, at_only };
            for p in w.persons.iter_mut().filter(|p| p.side.0 != f.side) { p.belief.mines.push(m); }
        }
        if w.eng.own_fields_known {
            // the side that laid it knows it: its men are told where it lies (pack `[clearing]
            // own_fields_known`, docs/20 §15)
            let m = MineMark { a: f.a, b: f.b, half_w: 0.5 * f.depth_m, at: 0.0, cue: MineCue::Told, at_only };
            for p in w.persons.iter_mut().filter(|p| p.side.0 == f.side) { p.belief.mines.push(m); }
        }
        // ways through it made before the start: believed by the side that made them
        for l in &f.lanes {
            let side = l.side.map(Side);
            let made_by = |s: Side| side.map_or(s.0 != f.side, |x| x == s);
            let mark = LaneMark { a: l.a, b: l.b, half_w: 0.5 * l.width_m, at: 0.0 };
            for p in w.persons.iter_mut().filter(|p| made_by(p.side)) { p.belief.lanes.push(mark); }
            let s = side.unwrap_or_else(|| Side(if f.side == 0 { 1 } else { 0 }));
            if l.marked { w.eng.lanes.push(Lane { a: l.a, b: l.b, width_m: l.width_m, side: s, t: 0.0, marked: true, by: PersonId(u32::MAX) }); }
            // (for the replay; not counted as a lane cleared in the run)
            w.eng.log.push(EngLog::Lane { t: 0.0, a: l.a, b: l.b, width_m: l.width_m, side: s, marked: l.marked });
        }
    }
    w.eng.cross_line = e.crossing.map(|(a, b, s, share)| (a, b, Side(s), share));
}

/// A strip's corners (for the replay and tests).
pub fn strip(a: V2, b: V2, depth_m: f64) -> [V2; 4] {
    let n = (b - a).norm().perp() * (0.5 * depth_m);
    [a + n, b + n, b - n, a - n]
}
