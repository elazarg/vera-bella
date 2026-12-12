//! `meta.look` of a replay (render/SCHEMA.md "meta.look"): what the viewer draws, said by the
//! pack in general terms (data/eras/<id>/look.toml, the `[look]` tables), so that a new pack is
//! drawn right without anybody editing the viewer. Presentation only: no rule of the simulation
//! reads these tables; the export copies them into the replay as they are (a pack's own entries
//! over its base's, key by key), and the viewer draws a name it does not know as a plain neutral
//! marker, never as another era's model.
//!
//! The shapes the viewer can draw are fixed lists ([`ARMS`], [`ARMOUR`], [`HELMS`],
//! [`VEHICLE_SHAPES`], [`WALL_SHAPES`], [`OBSTACLE_SHAPES`]); colours are named
//! ([`COLOURS`], render/catalogue/colours.json) or `[r, g, b]`. [`check`] holds a pack's look to
//! them (the export's tests check every pack under data/eras).
use rb_data::{Table, Value};

/// What a man carries, as the viewer draws it (`[look.weapon."<name>"] arm`): a firearm (the
/// default for every weapon class but none), a long arm (spear, pike, poleaxe or lance:
/// `length_m`), a bow, a short arm and a shield (`shield`: round, oval or kite; `length_m`),
/// nothing.
pub const ARMS: &[&str] = &["firearm", "long", "bow", "shield", "none"];
/// What he wears over his clothes (`armour`): plate (steel from head to foot), mail, a padded
/// jack, a bronze corslet.
pub const ARMOUR: &[&str] = &["none", "plate", "mail", "padded", "bronze"];
/// Headgear (`helm`).
pub const HELMS: &[&str] = &["bare", "cap", "kepi", "shako", "pith", "m1", "m35", "stahl", "brodie", "adrian", "corinthian", "bascinet", "kettle", "hood", "fur"];
/// Shield outlines (`shield`).
pub const SHIELDS: &[&str] = &["round", "oval", "kite"];
/// A vehicle's family (`[look.platform."<type>"] shape`), sized by the platform's own boxes.
pub const VEHICLE_SHAPES: &[&str] = &["turreted", "casemate", "rhomboid", "half_track", "wheeled", "truck", "towed"];
/// A wall's build (`[look.wall.<material>] shape`), drawn at the wall's own height and thickness.
pub const WALL_SHAPES: &[&str] = &["stone", "brick", "bank", "sacks", "boxes", "timber", "hedge"];
/// An obstacle belt's build (`[look.obstacle] shape`).
pub const OBSTACLE_SHAPES: &[&str] = &["wire", "stakes"];
/// The named cloth and paint colours (render/catalogue/colours.json has their sRGB values).
pub const COLOURS: &[&str] = &[
    "scarlet", "madder", "dark_blue", "navy", "light_blue", "green", "rifle_green", "white", "off_white", "snow", "black",
    "grey", "field_grey", "dark_grey", "khaki", "khaki_drill", "olive", "olive_drab", "dpm", "brown", "russet", "buff",
    "tan", "sand", "hide", "undyed", "linen", "steel", "bronze", "iron", "gold", "skin_light", "skin_dark", "wood",
];
/// Keys whose value is a colour.
const COLOUR_KEYS: &[&str] = &["jacket", "trousers", "lower", "boots", "helmet", "kit", "pack", "cross", "cuff", "plume", "roll", "skin", "shield_colour", "paint", "colour"];

/// The pack's `[look]` table: its base's first, then its own over it, key by key.
pub fn look_table(p: &rb_data::Pack) -> Table {
    let mut t = p.base.as_deref().map(look_table).unwrap_or_default();
    if let Some(Value::Table(l)) = p.local.get("look") { t.merge_from(l); }
    t
}

/// A TOML value as JSON (numbers as their `f64`, provenance kept: `source` says where a look
/// comes from).
pub fn json(v: &Value) -> String {
    match v {
        Value::Str(s) => super::json_str(s),
        Value::Num(_) => v.f64().filter(|x| x.is_finite()).map_or("null".into(), |x| format!("{x}")),
        Value::Bool(b) => b.to_string(),
        Value::Array(a) => format!("[{}]", a.iter().map(json).collect::<Vec<_>>().join(",")),
        Value::Table(t) => table_json(t),
    }
}

pub fn table_json(t: &Table) -> String {
    format!("{{{}}}", t.entries.iter().map(|(k, v)| format!("{}:{}", super::json_str(k), json(v))).collect::<Vec<_>>().join(","))
}

/// `"look":{...},` for the replay's meta, or nothing when the pack states no look and stands on
/// no base. `bases`: the packs it stands on, nearest first, so that a viewer that knows none of
/// this pack's looks can take its base's (a pack on 1944 is drawn as 1944 where it says nothing).
pub fn meta_look() -> String {
    let p = rb_sim::pack::current().pack;
    let t = look_table(p);
    let mut bases = vec![];
    let mut b = p.base.as_deref();
    while let Some(x) = b { bases.push(super::json_str(&x.id)); b = x.base.as_deref(); }
    if t.entries.is_empty() && bases.is_empty() { return String::new() }
    let body = table_json(&t);
    let inner = &body[1..body.len() - 1];
    format!("\"look\":{{{inner}{}\"bases\":[{}]}},", if inner.is_empty() { "" } else { "," }, bases.join(","))
}

/// The scenario file's table of scenario `name` in the pack in use (None: a scenario built in Rust).
pub fn scenario_table(name: &str) -> Option<&'static Table> {
    find_scenario_table(&rb_sim::pack::current().pack.scenarios, name)
}

fn find_scenario_table<'a>(scenarios: &'a [(String, Table)], name: &str) -> Option<&'a Table> {
    scenarios.iter().find_map(|(path, table)| {
        let declared_name = match table.get("name") {
            Some(value) => value.as_str()?,
            None => rb_data::scenario::file_stem(path),
        };
        (declared_name == name).then_some(table)
    })
}

/// The army id of each unit: its side's army, or the allied army it fights in (rb-core
/// `Unit::army`, rb-sim `pack::Era::allies`); "" when the pack does not say.
pub fn army_of(u: &rb_core::org::Unit) -> &'static str {
    let era = rb_sim::pack::current();
    if u.army == 0 { era.sides.get(u.side.0 as usize).map_or("", |a| a.id) } else { era.allies.get(u.army as usize - 1).map_or("", |a| a.0.id) }
}

/// What is wrong with a `[look]` table (empty: nothing): names outside the fixed lists, colours
/// neither named nor `[r, g, b]` in 0-255, unknown sections.
pub fn check(t: &Table) -> Vec<String> {
    let mut bad = vec![];
    let colour = |k: &str, v: &Value, bad: &mut Vec<String>| match v {
        Value::Str(s) if COLOURS.contains(&s.as_str()) => {}
        Value::Array(a) if a.len() == 3 && a.iter().all(|x| x.f64().is_some_and(|c| (0.0..=255.0).contains(&c))) => {}
        _ => bad.push(format!("{k}: a colour is one of {} or [r, g, b]", COLOURS.join(" "))),
    };
    let one_of = |k: &str, v: &Value, list: &[&str], bad: &mut Vec<String>| {
        if !v.as_str().is_some_and(|s| list.contains(&s)) { bad.push(format!("{k}: one of {}", list.join(" "))) }
    };
    fn entries<'a>(t: &'a Table, k: &str, bad: &mut Vec<String>) -> Vec<(String, &'a Table)> {
        match t.get(k) {
            None => vec![],
            Some(Value::Table(s)) => s.entries.iter().filter_map(|(n, v)| match v { Value::Table(e) => Some((format!("look.{k}.{n}"), e)), _ => { bad.push(format!("look.{k}.{n}: a table")); None } }).collect(),
            Some(_) => { bad.push(format!("look.{k}: a table of tables")); vec![] }
        }
    }
    let figure = |ctx: &str, e: &Table, bad: &mut Vec<String>| {
        for (k, v) in &e.entries {
            let kk = format!("{ctx}.{k}");
            match k.as_str() {
                "arm" => one_of(&kk, v, ARMS, bad),
                "armour" => one_of(&kk, v, ARMOUR, bad),
                "helm" => one_of(&kk, v, HELMS, bad),
                "shield" => one_of(&kk, v, SHIELDS, bad),
                "length_m" => if !v.f64().is_some_and(|x| (0.2..=7.0).contains(&x)) { bad.push(format!("{kk}: metres in [0.2, 7]")) },
                "pack" if v.as_str() == Some("none") => {}
                k if COLOUR_KEYS.contains(&k) => colour(&kk, v, bad),
                "source" | "note" => {}
                _ => bad.push(format!("{kk}: unknown key")),
            }
        }
    };
    for (k, v) in &t.entries {
        match k.as_str() {
            "era" => if let Value::Table(e) = v {
                for (k, v) in &e.entries {
                    match k.as_str() {
                        "label" | "long" | "source" | "note" | "biome" => if v.as_str().is_none() { bad.push(format!("look.era.{k}: a string")) },
                        "year" => if v.f64().is_none() { bad.push("look.era.year: a number".into()) },
                        "powder" => one_of(&format!("look.era.{k}"), v, &["black", "smokeless", "none"], &mut bad),
                        "long_m" | "bayonet_m" => if !v.f64().is_some_and(|x| (0.0..=7.0).contains(&x)) { bad.push(format!("look.era.{k}: metres in [0, 7]")) },
                        "carry" => one_of(&format!("look.era.{k}"), v, &["port", "shoulder"], &mut bad),
                        _ => bad.push(format!("look.era.{k}: unknown key")),
                    }
                }
            } else { bad.push("look.era: a table".into()) },
            "army" | "weapon" => for (ctx, e) in entries(t, k, &mut bad) { figure(&ctx, e, &mut bad) },
            "platform" => for (ctx, e) in entries(t, k, &mut bad) {
                for (k, v) in &e.entries {
                    match k.as_str() {
                        "shape" => one_of(&format!("{ctx}.shape"), v, VEHICLE_SHAPES, &mut bad),
                        "model" => if v.as_str().is_none() { bad.push(format!("{ctx}.model: a string")) },
                        "paint" => colour(&format!("{ctx}.paint"), v, &mut bad),
                        "source" | "note" => {}
                        _ => bad.push(format!("{ctx}.{k}: unknown key")),
                    }
                }
            },
            "wall" => for (ctx, e) in entries(t, k, &mut bad) {
                if !["stone", "brick", "earth", "timber", "hedge"].contains(&ctx.trim_start_matches("look.wall.")) { bad.push(format!("{ctx}: a wall material is stone, brick, earth, timber or hedge")) }
                for (k, v) in &e.entries {
                    match k.as_str() {
                        "shape" => one_of(&format!("{ctx}.shape"), v, WALL_SHAPES, &mut bad),
                        "colour" => colour(&format!("{ctx}.colour"), v, &mut bad),
                        "source" | "note" => {}
                        _ => bad.push(format!("{ctx}.{k}: unknown key")),
                    }
                }
            },
            "obstacle" => if let Value::Table(e) = v {
                for (k, v) in &e.entries {
                    match k.as_str() {
                        "shape" => one_of("look.obstacle.shape", v, OBSTACLE_SHAPES, &mut bad),
                        "colour" => colour("look.obstacle.colour", v, &mut bad),
                        "source" | "note" => {}
                        _ => bad.push(format!("look.obstacle.{k}: unknown key")),
                    }
                }
            } else { bad.push("look.obstacle: a table".into()) },
            "source" | "note" => {}
            _ => bad.push(format!("look.{k}: unknown section (era, army, weapon, platform, wall, obstacle)")),
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenario_lookup_uses_the_filename_only_when_name_is_absent() {
        let scenarios = [
            ("scenarios/from-file.toml".into(), rb_data::toml::parse("look_for = 'Changing light'\n").unwrap()),
            ("scenarios/overridden.toml".into(), rb_data::toml::parse("name = 'from-header'\n").unwrap()),
        ];
        let table = find_scenario_table(&scenarios, "from-file").unwrap();
        assert_eq!(table.get("look_for").and_then(Value::as_str), Some("Changing light"));
        assert!(find_scenario_table(&scenarios, "from-header").is_some());
        assert!(find_scenario_table(&scenarios, "overridden").is_none());
    }

    /// Every pack's look.toml (data/eras/*/look.toml) states only what the viewer can draw.
    #[test]
    fn every_pack_look_is_drawable() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/eras");
        let mut n = 0;
        for d in std::fs::read_dir(&root).unwrap().flatten() {
            let f = d.path().join("look.toml");
            let Ok(src) = std::fs::read_to_string(&f) else { continue };
            let t = rb_data::toml::parse(&src).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
            let look = t.get("look").and_then(Value::as_table).unwrap_or_else(|| panic!("{}: no [look] table", f.display()));
            let bad = check(look);
            assert!(bad.is_empty(), "{}: {}", f.display(), bad.join("; "));
            assert_eq!(t.keys().collect::<Vec<_>>(), vec!["look"], "{}: only [look] tables", f.display());
            n += 1;
        }
        assert!(n >= 4, "the look of the four new packs at least: {n}");
    }

    #[test]
    fn check_names_what_is_wrong() {
        let t = rb_data::toml::parse("[look.army.x]\nhelm = \"tophat\"\njacket = [300, 0, 0]\n[look.wall.earth]\nshape = \"sacks\"\n[look.colour]\n").unwrap();
        let bad = check(t.get("look").unwrap().as_table().unwrap());
        assert_eq!(bad.len(), 3, "{bad:?}");
    }
}
