//! General defaults of pack keys (docs/06 §3.11): the one place where a key a pack need not
//! state is given its value, with unit, grade and source like any number of a pack.
//!
//! A reader of a pack table (`read::param` in the catalogue, the doctrine tables, the
//! platforms ...) requires each key it reads: a table that leaves one out fails to load. A key
//! listed here is filled in by the loader, after inheritance ([`crate::inherit`]) and before any
//! reader sees the pack, into every table matching the entry's path that does not state it,
//! as the record `{ value, unit, grade, source }` written below. So:
//! - a pack (or a pack's base) that states the key keeps its own value: nothing changes for it;
//! - a pack that does not state it loads with the default, and `rb check-pack --origins` shows
//!   the key with `default` as the pack that states it (kind = the table's path, entry = the key);
//! - a key not listed here stays required, as before;
//! - a default only fills a table that exists (a pack with no `[defaults.smoke]` has no smoke
//!   grenades, and gets no smoke keys); it never creates one.
//!
//! Every entry is a ledger row (docs/28 §8, rows F*): a general default is a claim about every
//! pack that does not say otherwise, so its source says why it holds in general. Add a default
//! when a key is added to a table every pack must state (the new key then needs no line in the
//! packs that do not use it), or when the same statement is restated in several packs with the
//! same value, unit and grade; then remove the restatements that equal it, proving the refactor
//! with `rb check-pack --dump` before and after (the same lines, sorted: a default is appended to
//! its table) and `rb fingerprint`.
//!
//! Paths: dot-separated keys from the pack's root; `*` matches every key of a table; a key whose
//! value is a `[[list]]` addresses each of its entries (`platform`: every platform). A path starting with `doctrine.` applies to each doctrine as resolved
//! through its `parent` chain (`doctrine.*.tank`: the tank table of every doctrine that has one).
use crate::inherit::Origin;
use crate::{Table, Value};

/// One general default: the key `key` of every table at `path`.
#[derive(Clone, Copy, Debug)]
pub struct KeyDefault {
    /// The table: `defaults.smoke`, `doctrine.*.tank`, `platform` (each entry of the list).
    pub path: &'static str,
    pub key: &'static str,
    /// The number as it would be written in a pack (`1.5`, `0.0`): it is stored as written.
    pub value: &'static str,
    pub unit: &'static str,
    /// A, B, C, D or T (docs/06 §3.1).
    pub grade: &'static str,
    pub source: &'static str,
}

const THROW: &str = "time to take, arm and throw a hand grenade, estimate (general default: one figure for any hand-thrown grenade of 0.4-0.8 kg; stated alike in the 1916, 1944 and 1973 packs before docs/06 §3.11)";
const LAND: &str = "impact of a 0.5-0.8 kg grenade or canister on hard ground, estimate (general default: a dull thud or clatter, well above quiet-country ambient within a few metres; soft ground and grass damp it, rb-senses LAND_SOFT_DB; stated alike in the 1916, 1944 and 1973 packs before docs/06 §3.11)";
const PRONE: &str = "longest throw lying down, estimate (general default: about half the standing throw, the arm only; stated alike in the 1916, 1944 and 1973 packs before docs/06 §3.13)";
const NO_BURST: &str = "no burst: a smoke grenade has no bursting charge (general default, docs/06 §3.11)";

/// The general defaults, by table. Order is the order a default is appended to its table.
pub const KEYS: &[KeyDefault] = &[
    // Hand grenades (rb-data catalogue: [defaults.frag] completes every frag throwable).
    KeyDefault { path: "defaults.frag", key: "throw_s", value: "1.5", unit: "s", grade: "D", source: THROW },
    KeyDefault { path: "defaults.frag", key: "land_db", value: "70.0", unit: "dB SPL @1m", grade: "D", source: LAND },
    // D3 (docs/06 §3.13): stated alike in 1916, 1944 and 1973 before.
    KeyDefault { path: "defaults.frag", key: "max_range_prone_m", value: "18.0", unit: "m", grade: "D", source: PRONE },
    KeyDefault { path: "defaults.frag", key: "burst_db", value: "165.0", unit: "dB SPL @1m", grade: "D", source: "burst level of a hand grenade's ~50-250 g filling, estimate (general default: one figure for any fragmentation hand grenade; stated alike in the 1916, 1944 and 1973 packs before docs/06 §3.13)" },
    // Smoke grenades ([defaults.smoke]).
    KeyDefault { path: "defaults.smoke", key: "throw_s", value: "1.5", unit: "s", grade: "D", source: THROW },
    KeyDefault { path: "defaults.smoke", key: "fuse_s", value: "0.0", unit: "s", grade: "D", source: "the smoke source starts where the grenade lands, at release (no fuse delay modelled; general default, docs/06 §3.11)" },
    KeyDefault { path: "defaults.smoke", key: "burst_db", value: "0.0", unit: "dB SPL @1m", grade: "D", source: NO_BURST },
    KeyDefault { path: "defaults.smoke", key: "danger_radius_m", value: "0.0", unit: "m", grade: "D", source: NO_BURST },
    KeyDefault { path: "defaults.smoke", key: "land_db", value: "70.0", unit: "dB SPL @1m", grade: "D", source: LAND },
    // D3 (docs/06 §3.13): the throws of a 0.5-0.7 kg canister; 1916 stated 25 m standing, 1944 and
    // 1973 30 m; the prone throw stated alike in the three.
    KeyDefault { path: "defaults.smoke", key: "max_range_standing_m", value: "30.0", unit: "m", grade: "C", source: "FM 23-30 (1988), the AN-M8 HC smoke grenade (0.7 kg): 'an average soldier can throw it 30 meters' (also FAS, m8-hc); taken for any 0.5-0.7 kg smoke canister thrown standing or kneeling (the 1916 No. 27 and Rauchhandgranate, 0.6 kg; general default, docs/06 §3.13: 1916 stated 25 m, 1944 and 1973 30 m, all estimates)" },
    KeyDefault { path: "defaults.smoke", key: "max_range_prone_m", value: "15.0", unit: "m", grade: "D", source: PRONE },
];

/// The record a default is filled in as.
pub fn record(d: &KeyDefault) -> Value {
    let mut t = Table::default();
    t.entries.push(("value".into(), Value::Num(d.value.into())));
    t.entries.push(("unit".into(), Value::Str(d.unit.into())));
    t.entries.push(("grade".into(), Value::Str(d.grade.into())));
    t.entries.push(("source".into(), Value::Str(d.source.into())));
    Value::Table(t)
}

/// Fill `defaults` into every matching table of `root` (paths not under `doctrine.`) and of the
/// resolved `doctrines`; one [`Origin`] (from `default`) per key filled.
pub fn apply(defaults: &[KeyDefault], root: &mut Table, doctrines: &mut [(String, Table)], origins: &mut Vec<Origin>) {
    for d in defaults {
        let segs: Vec<&str> = d.path.split('.').collect();
        match segs.split_first() {
            Some((&"doctrine", rest)) => {
                let Some((id, rest)) = rest.split_first() else { continue };
                for (name, t) in doctrines.iter_mut() {
                    if *id != "*" && *id != name.as_str() { continue }
                    fill(t, rest, &format!("doctrine.{name}"), d, origins);
                }
            }
            _ => fill(root, &segs, "", d, origins),
        }
    }
}

/// Fill default `d` into the tables at `segs` below `t` (whose path is `at`).
fn fill(t: &mut Table, segs: &[&str], at: &str, d: &KeyDefault, origins: &mut Vec<Origin>) {
    let join = |k: &str| if at.is_empty() { k.to_string() } else { format!("{at}.{k}") };
    let Some((first, rest)) = segs.split_first() else {
        if t.get(d.key).is_none() {
            t.entries.push((d.key.to_string(), record(d)));
            origins.push(Origin { kind: at.to_string(), entry: d.key.to_string(), from: "default".into(), replaces: false, numbers: 1 });
        }
        return
    };
    for (k, v) in t.entries.iter_mut() {
        if *first != "*" && *first != k.as_str() { continue }
        let here = join(k);
        match v {
            Value::Table(s) => fill(s, rest, &here, d, origins),
            Value::Array(a) => for (i, x) in a.iter_mut().enumerate() {
                if let Value::Table(s) = x {
                    let name = s.get("name").and_then(Value::as_str).map_or_else(|| i.to_string(), str::to_string);
                    fill(s, rest, &format!("{here}[{name}]"), d, origins)
                }
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pack;

    const SMOKE: KeyDefault = KeyDefault { path: "defaults.smoke", key: "burst_db", value: "0.0", unit: "dB", grade: "D", source: "no burst" };
    const TANK: KeyDefault = KeyDefault { path: "doctrine.*.tank", key: "shift_m", value: "30", unit: "m", grade: "D", source: "general" };
    const PLAT: KeyDefault = KeyDefault { path: "platform", key: "crew", value: "4", unit: "men", grade: "C", source: "general" };

    fn parse(src: &str) -> Table { crate::toml::parse(src).unwrap() }

    #[test]
    fn fills_only_what_is_missing_and_only_existing_tables() {
        let mut root = parse("[defaults.smoke]\nland_db = 70.0\n[defaults.frag]\nthrow_s = 1.5\n[[platform]]\nname = \"a\"\ncrew = 3\n[[platform]]\nname = \"b\"\n");
        let mut doctrines = vec![("us".to_string(), parse("[tank]\nshift_m = 40\n")), ("de".to_string(), parse("[tank]\nx = 1\n")), ("old".to_string(), parse("a = 1\n"))];
        let mut o = vec![];
        apply(&[SMOKE, TANK, PLAT], &mut root, &mut doctrines, &mut o);
        let smoke = root.get("defaults").and_then(Value::as_table).and_then(|t| t.get("smoke")).and_then(Value::as_table).unwrap();
        assert_eq!(smoke.get("burst_db"), Some(&record(&SMOKE)));
        assert!(root.get("defaults").and_then(Value::as_table).and_then(|t| t.get("frag")).and_then(Value::as_table).unwrap().get("burst_db").is_none(), "another table");
        let plats = root.get("platform").and_then(Value::as_array).unwrap();
        assert_eq!(plats[0].as_table().unwrap().get("crew"), Some(&Value::Num("3".into())), "a stated key is kept");
        assert_eq!(plats[1].as_table().unwrap().get("crew"), Some(&record(&PLAT)));
        assert_eq!(doctrines[0].1.get("tank").and_then(Value::as_table).unwrap().get("shift_m"), Some(&Value::Num("40".into())));
        assert_eq!(doctrines[1].1.get("tank").and_then(Value::as_table).unwrap().get("shift_m"), Some(&record(&TANK)));
        assert!(doctrines[2].1.get("tank").is_none(), "a table is never created");
        let got: Vec<(String, String, String)> = o.iter().map(|x| (x.kind.clone(), x.entry.clone(), x.from.clone())).collect();
        assert_eq!(got, [("defaults.smoke".into(), "burst_db".into(), "default".into()), ("doctrine.de.tank".into(), "shift_m".into(), "default".into()), ("platform[b]".into(), "crew".into(), "default".into())]);
    }

    /// The built-in defaults through the loader: a pack without the keys loads with them, a pack
    /// stating one keeps its own, and the defaults are well-formed records.
    #[test]
    fn loader_applies_the_general_defaults() {
        for d in KEYS {
            assert!(crate::read::grade(d.grade, d.key).is_ok() && d.value.parse::<f64>().is_ok() && !d.source.is_empty() && !d.unit.is_empty(), "{}.{}", d.path, d.key);
        }
        let files = [("pack.toml", "id = \"x\"\ntitle = \"t\"\n[defaults.smoke]\nmass_kg = { unit = \"kg\", grade = \"D\", source = \"s\" }\nland_db = { value = 60.0, unit = \"dB SPL @1m\", grade = \"C\", source = \"mine\" }\n")];
        let p = Pack::from_files(&files).unwrap();
        let smoke = p.root.get("defaults").and_then(Value::as_table).and_then(|t| t.get("smoke")).and_then(Value::as_table).unwrap();
        assert_eq!(smoke.get("land_db").and_then(Value::as_table).and_then(|r| r.get("value")), Some(&Value::Num("60.0".into())));
        assert_eq!(smoke.get("burst_db").and_then(Value::as_table).and_then(|r| r.get("source")).and_then(Value::as_str), Some(NO_BURST));
        assert!(p.origins.iter().any(|o| o.kind == "defaults.smoke" && o.entry == "burst_db" && o.from == "default"));
        assert!(!p.origins.iter().any(|o| o.entry == "land_db" && o.from == "default"));
        assert!(p.root.get("defaults").and_then(Value::as_table).unwrap().get("frag").is_none());
    }
}
