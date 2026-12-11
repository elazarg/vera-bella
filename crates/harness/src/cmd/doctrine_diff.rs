//! `rb doctrine-diff [PACK|DIR...]`: how the packs' doctrines differ (docs/28, the calibration
//! ledger's raw material). Every `[doctrine.<id>]` of the given packs (default: every built-in
//! pack), resolved through its `parent` chain as the loader resolves it (rb-data), flattened to
//! one line per key: `tank.ap_min_p`, `open_range_m.rifle`, `close_order.rank_m`. A key's grade
//! and source are its record's, or those of the group it is in (a weapon-class or training-level
//! table). Only what the packs state is read: a table a doctrine leaves out (`tank`,
//! `anti_tank`, `gun_drill`, `coop`) takes the code's 1944 defaults, shown as "(code default)".
//!
//! Output: every key whose values differ between the doctrines that state it (or that some
//! doctrines leave to the code's defaults), its values grouped with the doctrines that state them; `--all` every key; `--tsv` one
//! line per doctrine and key (pack, doctrine, key, value, unit, grade, source, from: the pack
//! whose files state the key, another than `pack` for a key taken from a base, docs/06 §3.10).
//! A pack on a base: a key it takes from the base shows as `pack/doctrine<base` in the listing. Reads the TOML
//! only: no simulation, no pack load beyond the parse.
use super::{Command, Group};
use rb_data::{Table, Value};

pub const CMD: Command = Command { name: "doctrine-diff", group: Group::Dev, run: main, help:
"  rb doctrine-diff [PACK|DIR...] [--all] [--tsv]    doctrine keys that differ between packs and sides (docs/28)
" };

/// One stated key of one doctrine.
struct Leaf { key: String, value: String, num: Option<f64>, unit: String, grade: String, source: String, from: String }

/// A value as written, compactly.
fn show(v: &Value) -> String {
    match v {
        Value::Str(s) => format!("{s:?}"),
        Value::Num(n) => n.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Array(a) => format!("[{}]", a.iter().map(show).collect::<Vec<_>>().join(", ")),
        Value::Table(t) => format!("{{ {} }}", t.entries.iter().map(|(k, v)| format!("{k} = {}", show(v))).collect::<Vec<_>>().join(", ")),
    }
}

fn str_of(t: &Table, k: &str) -> String { t.get(k).map(|v| v.as_str().map(str::to_string).unwrap_or_else(|| show(v))).unwrap_or_default() }

/// Flatten a resolved doctrine table: a `{ value, ... }` record is a leaf; a table with a grade
/// or source and no value is a group whose provenance its plain members take.
fn flatten(t: &Table, prefix: &str, group: Option<(String, String, String)>, out: &mut Vec<Leaf>) {
    let own = (t.get("grade").is_some() || t.get("source").is_some()) && t.get("value").is_none();
    let group = if own { Some((str_of(t, "unit"), str_of(t, "grade"), str_of(t, "source"))) } else { group };
    for (k, v) in &t.entries {
        if own && matches!(k.as_str(), "unit" | "grade" | "source") { continue }
        let key = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
        match v {
            Value::Table(r) if r.get("value").is_some() => {
                let val = r.get("value").unwrap();
                out.push(Leaf { key, value: show(val), num: val.f64(), unit: str_of(r, "unit"), grade: str_of(r, "grade"), source: str_of(r, "source"), from: String::new() })
            }
            Value::Table(r) => flatten(r, &key, group.clone(), out),
            _ => {
                let (unit, grade, source) = group.clone().unwrap_or_default();
                out.push(Leaf { key, value: show(v), num: v.f64(), unit, grade, source, from: String::new() })
            }
        }
    }
}

fn main(args: &[String]) {
    let all = args.iter().any(|a| a == "--all");
    let tsv = args.iter().any(|a| a == "--tsv");
    let mut targets: Vec<String> = args[1..].iter().filter(|a| !a.starts_with("--")).cloned().collect();
    if let Some(bad) = args[1..].iter().find(|a| a.starts_with("--") && *a != "--all" && *a != "--tsv") {
        eprintln!("rb doctrine-diff: unknown option {bad} (rb doctrine-diff [PACK|DIR...] [--all] [--tsv])");
        std::process::exit(2)
    }
    if targets.is_empty() { targets = rb_data::BUILTIN.iter().map(|s| s.to_string()).collect() }
    // (pack, doctrine id, its stated keys)
    let mut docs: Vec<(String, String, Vec<Leaf>)> = vec![];
    for t in &targets {
        let path = std::path::Path::new(t);
        let pack = if path.is_dir() { rb_data::from_dir(path) } else {
            match rb_data::parse_builtin(t) { Some(p) => p, None => { eprintln!("rb doctrine-diff: {t}: neither a directory nor a built-in pack ({})", rb_data::BUILTIN.join(", ")); std::process::exit(2) } }
        };
        let pack = pack.unwrap_or_else(|e| { eprintln!("rb doctrine-diff: {t}: {e}"); std::process::exit(1) });
        let ids: Vec<String> = pack.root.get("doctrine").and_then(Value::as_table).map(|d| d.keys().map(str::to_string).collect()).unwrap_or_default();
        for id in ids {
            let table = pack.doctrine(&id).unwrap_or_else(|e| { eprintln!("rb doctrine-diff: {t}: {e}"); std::process::exit(1) });
            let mut leaves = vec![];
            flatten(table, "", None, &mut leaves);
            for l in &mut leaves { l.from = pack.doctrine_key_from(&id, &l.key.split('.').collect::<Vec<_>>()); }
            docs.push((pack.id.clone(), id, leaves));
        }
    }
    if tsv {
        println!("pack\tdoctrine\tkey\tvalue\tunit\tgrade\tsource\tfrom");
        for (p, d, ls) in &docs { for l in ls { println!("{p}\t{d}\t{}\t{}\t{}\t{}\t{}\t{}", l.key, l.value, l.unit, l.grade, l.source.replace(['\t', '\n'], " "), l.from) } }
        return
    }
    // every key, in first-seen order
    let mut keys: Vec<&str> = vec![];
    for (_, _, ls) in &docs { for l in ls { if !keys.contains(&l.key.as_str()) { keys.push(&l.key) } } }
    let same = |a: &Leaf, b: &Leaf| match (a.num, b.num) { (Some(x), Some(y)) => x == y, _ => a.value == b.value };
    let tables_with_defaults = ["tank.", "anti_tank.", "gun_drill.", "coop."];
    let mut shown = 0;
    println!("doctrine-diff: {} doctrines of {} ({} keys); grade in brackets, '(code default)': the table is left out and the code's 1944 figure is used",
        docs.len(), targets.join(", "), keys.len());
    for k in &keys {
        // groups of equal values: (representative leaf, doctrines)
        let mut groups: Vec<(&Leaf, Vec<String>)> = vec![];
        let mut absent: Vec<String> = vec![];
        for (p, d, ls) in &docs {
            match ls.iter().find(|l| l.key == *k) {
                Some(l) => {
                    let tag = if l.from == *p { format!("{p}/{d}") } else { format!("{p}/{d}<{}", l.from) };
                    match groups.iter_mut().find(|g| same(g.0, l)) { Some(g) => g.1.push(tag), None => groups.push((l, vec![tag])) }
                }
                None => absent.push(format!("{p}/{d}")),
            }
        }
        // a key some doctrines leave out matters where the code supplies a figure instead (a
        // left-out `tank` table); elsewhere it is a table of another drill (close order, cavalry)
        let defaulted = tables_with_defaults.iter().any(|t| k.starts_with(t));
        if !all && groups.len() <= 1 && (absent.is_empty() || !defaulted) { continue }
        shown += 1;
        println!("{k}");
        for (l, ds) in &groups {
            let grades: Vec<String> = docs.iter().filter(|(p, d, _)| ds.iter().any(|x| x.split('<').next() == Some(format!("{p}/{d}").as_str()))).filter_map(|(_, _, ls)| ls.iter().find(|x| x.key == *k)).map(|x| x.grade.clone()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
            println!("    {:<24} [{}] {}", format!("{} {}", l.value, l.unit).trim(), grades.join(","), ds.join(" "));
        }
        if !absent.is_empty() {
            let note = if defaulted { "(code default)" } else { "(not stated)" };
            println!("    {:<24} {}", note, absent.join(" "));
        }
    }
    println!("doctrine-diff: {shown} of {} keys {}", keys.len(), if all { "listed" } else { "differ (or are left to the code's defaults somewhere)" });
}
