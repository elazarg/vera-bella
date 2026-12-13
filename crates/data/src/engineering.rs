//! A pack's field-engineering data (`engineering.toml`, docs/20): kinds of wire
//! (`[wire.<kind>]`), mine types (`[[mine]]`), engineer tools (`[[tool]]`) and the chance a
//! munition cuts wire (`[[shell_cut]]`). Every number a `{ value, unit, grade, source }` record.
//! A pack without the file has none: its scenarios cannot name a wire kind, a mine or a tool.
use crate::{err, read, Error, Pack, Result, Value};
use rb_core::data::Param;
use rb_core::engineering::*;

fn entries(pack: &'static Pack, key: &str) -> Result<Vec<&'static crate::Table>> {
    match pack.root.get(key) {
        None => Ok(vec![]),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_table().ok_or_else(|| Error(format!("{key}: expected [[{key}]] tables")))).collect(),
        Some(_) => err(format!("{key}: expected [[{key}]] tables")),
    }
}

/// The catalogue part of `Engineering` (wire kinds, mine types, tools, shell cutting); the
/// fields, mines and kit are a scenario's.
pub fn load(pack: &'static Pack, munitions: &[&str]) -> Result<Engineering> {
    let none = |_: &str| -> Option<Param> { None };
    let mut e = Engineering::default();
    if let Some(w) = pack.table("wire") {
        for k in w.keys() {
            let ctx = format!("wire.{k}");
            let t = read::table(w, k, "wire")?;
            read::only(t, &["depth_m", "height_m", "cross_s_per_m", "catch_per_m", "free_s", "cut_s_per_m", "lane_m", "source"], &ctx)?;
            let p = |f: &str| read::param(t, f, None, &none, &ctx);
            e.wire_kinds.push(WireKind { name: k, depth_m: p("depth_m")?, height_m: p("height_m")?, cross_s_per_m: p("cross_s_per_m")?, catch_per_m: p("catch_per_m")?, free_s: p("free_s")?, cut_s_per_m: p("cut_s_per_m")?, lane_m: p("lane_m")? });
        }
    }
    for t in entries(pack, "mine")? {
        let name = read::string(t, "name", "mine")?;
        let ctx = format!("mine {name:?}");
        read::only(t, &["name", "class", "effect", "trigger_w_m", "fire_p", "fire_kg", "delay_s", "munition", "foot_ais", "metal", "cue", "mass_kg"], &ctx)?;
        let p = |f: &str| read::param(t, f, None, &none, &ctx);
        let class = match read::string(t, "class", &ctx)? { "ap" => MineClass::AntiPersonnel, "at" => MineClass::AntiTank, s => return err(format!("{ctx}.class {s:?}: ap or at")) };
        let effect = match read::string(t, "effect", &ctx)? { "blast" => MineEffect::Blast, "bounding" => MineEffect::Bounding, "track" => MineEffect::Track, s => return err(format!("{ctx}.effect {s:?}: blast, bounding or track")) };
        let munition = if t.get("munition").is_some() { Some(read::string(t, "munition", &ctx)?) } else { None };
        if let Some(m) = munition { if !munitions.contains(&m) { return err(format!("{ctx}.munition: no [[munition]] {m:?}")) } }
        if effect == MineEffect::Bounding && munition.is_none() { return err(format!("{ctx}: a bounding mine needs its munition (the burst)")) }
        let delay_s = if t.get("delay_s").is_some() { p("delay_s")? } else { Param::new(0.0, "s", rb_core::data::Grade::A, "no delay") };
        let foot_ais = if t.get("foot_ais").is_some() { u8::try_from(read::int(t, "foot_ais", &ctx)?).ok().filter(|a| (1..=6).contains(a)).ok_or_else(|| Error(format!("{ctx}.foot_ais: 1-6")))? } else { 0 };
        if e.mine_types.iter().any(|m| m.name == name) { return err(format!("{ctx}: listed twice")) }
        e.mine_types.push(MineType { name, class, effect, trigger_w_m: p("trigger_w_m")?, fire_p: p("fire_p")?, fire_kg: p("fire_kg")?, delay_s, munition, foot_ais, metal: read::opt_bool(t, "metal", &ctx)?, cue: read::opt_bool(t, "cue", &ctx)?, mass_kg: p("mass_kg")? });
    }
    for t in entries(pack, "tool")? {
        let name = read::string(t, "name", "tool")?;
        let ctx = format!("tool {name:?}");
        let p = |f: &str| read::param(t, f, None, &none, &ctx);
        let kind = read::string(t, "kind", &ctx)?;
        let keys: &[&str] = match kind {
            "cutters" => &["rate"],
            "bangalore" => &["section_m", "sections", "gap_m", "place_s", "fuse_s", "mine_clear_m", "munition", "misfire_p", "reprime_s"],
            "detector" => &["lane_m", "m2_per_man_h", "party_max", "night_factor", "p_metal", "p_other", "lift_s"],
            "probe" => &["lane_m", "m2_per_man_h", "party_max", "night_factor", "p_find", "p_cue", "lift_s"],
            "tape" => &[],
            s => return err(format!("{ctx}.kind {s:?}: cutters, bangalore, detector, probe or tape")),
        };
        let mut known = vec!["name", "kind", "mass_kg"];
        known.extend_from_slice(keys);
        read::only(t, &known, &ctx)?;
        // a lane cleared as a task of the party (docs/20 §10): its area rate per man-hour, the
        // men who can be at it at once (absent: one), its night factor (absent: none)
        let work = || -> Result<TaskRate> {
            Ok(TaskRate {
                m2_per_man_h: p("m2_per_man_h")?,
                party_max: if t.get("party_max").is_some() { u32::try_from(read::int(t, "party_max", &ctx)?).ok().filter(|&n| n >= 1).ok_or_else(|| Error(format!("{ctx}.party_max: at least 1")))? } else { 1 },
                night_factor: if t.get("night_factor").is_some() { p("night_factor")? } else { Param::new(1.0, "1", rb_core::data::Grade::T, "not given: night as day") },
            })
        };
        let kind = match kind {
            "cutters" => ToolKind::Cutters { rate: p("rate")? },
            "bangalore" => {
                let m = read::string(t, "munition", &ctx)?;
                if !munitions.contains(&m) { return err(format!("{ctx}.munition: no [[munition]] {m:?}")) }
                ToolKind::Bangalore { section_m: p("section_m")?, sections: read::int(t, "sections", &ctx)?.max(1) as u32, gap_m: p("gap_m")?, place_s: p("place_s")?, fuse_s: p("fuse_s")?, mine_clear_m: p("mine_clear_m")?, munition: m,
                    // (optional: a pack without them has igniters that never fail)
                    misfire_p: if t.get("misfire_p").is_some() { p("misfire_p")? } else { Param::new(0.0, "1", rb_core::data::Grade::T, "not given: never fails") },
                    reprime_s: if t.get("reprime_s").is_some() { p("reprime_s")? } else { Param::new(20.0, "s", rb_core::data::Grade::T, "not given") } }
            }
            "detector" => ToolKind::Detector { lane_m: p("lane_m")?, work: work()?, p_metal: p("p_metal")?, p_other: p("p_other")?, lift_s: p("lift_s")? },
            "probe" => {
                // a mine with a cue a hand finds (prongs, a trip wire): absent, as any other
                let p_find = p("p_find")?;
                let p_cue = if t.get("p_cue").is_some() { p("p_cue")? } else { p_find };
                ToolKind::Probe { lane_m: p("lane_m")?, work: work()?, p_find, p_cue, lift_s: p("lift_s")? }
            }
            _ => ToolKind::Tape,
        };
        if e.tools.iter().any(|x| x.name == name) { return err(format!("{ctx}: listed twice")) }
        e.tools.push(Tool { name, kind, mass_kg: p("mass_kg")? });
    }
    for t in entries(pack, "shell_cut")? {
        let m = read::string(t, "munition", "shell_cut")?;
        let ctx = format!("shell_cut {m:?}");
        read::only(t, &["munition", "area_m2"], &ctx)?;
        if !munitions.contains(&m) { return err(format!("{ctx}: no [[munition]] {m:?}")) }
        e.shell_cut.push((m, read::param(t, "area_m2", None, &none, &ctx)?));
    }
    // how parties clear and who knows a field (docs/20 §15): `take_up_s`, the delay before the
    // next man of a party takes up a lane left unfinished (absent: rb-core `TAKE_UP_S`);
    // `own_fields_known` (1: the side that laid a field knows it from the start; absent: 0)
    e.take_up_s = TAKE_UP_S;
    if let Some(c) = pack.table("clearing") {
        read::only(c, &["take_up_s", "own_fields_known"], "clearing")?;
        if c.get("take_up_s").is_some() { e.take_up_s = read::param(c, "take_up_s", None, &none, "clearing")?.v(); }
        if c.get("own_fields_known").is_some() { e.own_fields_known = read::param(c, "own_fields_known", None, &none, "clearing")?.v() > 0.5; }
    }
    Ok(e)
}
