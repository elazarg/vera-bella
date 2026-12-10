//! The replay's `engineering` object (docs/20 §8): wire belts with their kind, gaps as they
//! open, men caught in wire, minefields once a side knows of them or a mine in them fires,
//! mines fired and found, lanes cleared, Bangalores placed and fired, engineer work. Written
//! only when the world has field engineering. Live mines nobody has found are never written.
use rb_core::engineering::EngLog;
use rb_core::World;
use std::fmt::Write as _;

pub(crate) fn engineering_json(w: &World) -> Option<String> {
    let e = &w.eng;
    let kinded = w.terrain.obstacles.iter().any(|o| o.wire.is_some());
    if !kinded && e.log.is_empty() && e.fields.is_empty() && e.mines.is_empty() { return None }
    let esc = super::json_esc;
    let mut s = String::from("{\"wire\":[");
    let mut first = true;
    for (k, o) in w.terrain.obstacles.iter().enumerate() {
        let Some(sp) = o.wire else { continue };
        if !first { s.push(','); }
        first = false;
        write!(s, "{{\"belt\":{k},\"kind\":\"{}\",\"a\":[{:.2},{:.2}],\"b\":[{:.2},{:.2}],\"depth_m\":{:.2},\"height_m\":{:.2}}}", esc(sp.kind), o.a.x, o.a.y, o.b.x, o.b.y, o.depth_m, sp.height_m).unwrap();
    }
    let (mut gaps, mut caught, mut mines, mut found, mut lanes, mut charges, mut work, mut misfires) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
    let mut shown: Vec<Option<f64>> = vec![None; e.fields.len()];
    let mut known: Vec<Vec<String>> = vec![vec![]; e.fields.len()];
    let first_t = |x: &mut Option<f64>, t: f64| { if x.is_none_or(|v| t < v) { *x = Some(t) } };
    for l in &e.log {
        match l {
            EngLog::Gap { t, belt, along, width_m, how, at } => gaps.push(format!("[{t:.1},{belt},{along:.2},{width_m:.2},\"{how}\",{:.2},{:.2}]", at.x, at.y)),
            EngLog::Caught { t, who, at, until } => caught.push(format!("[{t:.1},{until:.1},{},{:.2},{:.2}]", who.0, at.x, at.y)),
            EngLog::MineFired { t, ty, at, who, vehicle } => {
                let field = e.fields.iter().position(|f| f.covers(*at));
                if let Some(f) = field { first_t(&mut shown[f], *t); }
                mines.push(format!("[{t:.1},{:.2},{:.2},\"{}\",{},{}]", at.x, at.y, esc(e.mine_types[*ty as usize].name), who.map_or(-1, |p| p.0 as i64), vehicle.map_or(-1, |v| v as i64)));
            }
            EngLog::MineFound { t, at, who } => found.push(format!("[{t:.1},{:.2},{:.2},{}]", at.x, at.y, who.0)),
            EngLog::FieldKnown { t, field, side } => { first_t(&mut shown[*field as usize], *t); known[*field as usize].push(format!("[{t:.1},{}]", side.0)); }
            EngLog::Lane { t, a, b, width_m, side, marked } => lanes.push(format!("[{t:.1},{:.2},{:.2},{:.2},{:.2},{width_m:.2},{},{}]", a.x, a.y, b.x, b.y, side.0, *marked as u8)),
            EngLog::Charge { t, at, to, who, fires } => charges.push(format!("[{t:.1},{fires:.1},{:.2},{:.2},{:.2},{:.2},{}]", at.x, at.y, to.x, to.y, who.0)),
            EngLog::Misfire { t, at, who } => misfires.push(format!("[{t:.1},{:.2},{:.2},{}]", at.x, at.y, who.0)),
            EngLog::Work { t, who, what, start, at } => work.push(format!("[{t:.1},{},\"{what}\",{},{:.2},{:.2}]", who.0, *start as u8, at.x, at.y)),
        }
    }
    let mut fields = vec![];
    for (k, f) in e.fields.iter().enumerate() {
        let Some(from) = shown[k] else { continue };
        // a field laid on the surface: its mines are in plain sight, so they are drawn
        let surf: Vec<String> = if f.surface { e.mines.iter().filter(|m| m.field as usize == k).map(|m| format!("[{:.2},{:.2}]", m.pos.x, m.pos.y)).collect() } else { vec![] };
        fields.push(format!("{{\"field\":{k},\"label\":\"{}\",\"a\":[{:.2},{:.2}],\"b\":[{:.2},{:.2}],\"depth_m\":{:.2},\"side\":{},\"marked\":{},\"surface\":{},\"shown_from\":{from:.1},\"known\":[{}],\"mines\":[{}]}}",
            esc(&f.label), f.a.x, f.a.y, f.b.x, f.b.y, f.depth_m, f.side.0, f.marked, f.surface, known[k].join(","), surf.join(",")));
    }
    write!(s, "],\"gaps\":[{}],\"caught\":[{}],\"minefields\":[{}],\"mines_fired\":[{}],\"mines_found\":[{}],\"lanes\":[{}],\"charges\":[{}],\"misfires\":[{}],\"work\":[{}]}}",
        gaps.join(","), caught.join(","), fields.join(","), mines.join(","), found.join(","), lanes.join(","), charges.join(","), misfires.join(","), work.join(",")).unwrap();
    Some(s)
}
