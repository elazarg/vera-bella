//! Packs on a base (docs/06 §3.10): a pack names the pack it stands on (`base = "1944"` in
//! `pack.toml`) and writes only what differs. [`resolve`] merges the pack's own tables over its
//! base's resolved tables, kind by kind, before any typed table is read, and records who states
//! each entry ([`Origin`]), so `rb check-pack` and the ledger can count a pack's own numbers.
//!
//! Shapes of a kind (a top-level key of the merged files):
//! - never inherited ([`NEVER`]): the pack's identity, its sides and armies, its validation;
//! - a named list (`[[weapon]]`): entries by `name` (`shell_cut` by `munition`);
//! - a keyed table (`[role.X]`, `[params]`): entries by key; `load.role` and every
//!   `defaults.<list>` are keyed kinds nested in another ([`nested`]);
//! - anything else at the top (a scalar): the pack's own, not inherited.
//!
//! A local entry of the same name replaces the base's whole, in its place; new local entries
//! follow the base's. `take.K = [names]` gives the entries of K in order (a local name is the
//! pack's own entry, any other the base's); `drop.K = [names]` leaves base entries out.
//! Doctrines are taken resolved (`Pack::doctrine` of the base); a local doctrine may name a base
//! doctrine as `parent = "<pack>:<id>"` (resolved in `lib.rs`).
use crate::{err, Error, Pack, Result, Table, Value};

/// Kinds a pack never takes from its base: identity, its own armies, its validation.
pub const NEVER: &[&str] = &["id", "title", "version", "base", "take", "drop", "sides", "army", "band", "run_limit", "oro_ph"];

/// Whether `key` of keyed kind `kind` is a keyed kind of its own (`load.role`, every
/// `defaults.<list>`), merged entry by entry rather than replaced whole.
pub fn nested(kind: &str, key: &str) -> bool { kind == "defaults" || (kind, key) == ("load", "role") }

/// The field naming an entry of a named list.
fn key_field(kind: &str) -> &'static str { if kind == "shell_cut" { "munition" } else { "name" } }

/// Who states one entry of a resolved pack.
#[derive(Clone, Debug, PartialEq)]
pub struct Origin {
    /// The kind: `weapon`, `role`, `params`, `defaults.weapon`, `load.role`, `doctrine`, ...
    pub kind: String,
    /// The entry: a name or key.
    pub entry: String,
    /// The pack whose files write it (for an entry taken through a chain, the pack that wrote it).
    pub from: String,
    /// Written here over an entry of the same name in the base.
    pub replaces: bool,
    /// Numbers in the entry as written by `from` (a `{ value, unit, grade, source }` record is one).
    pub numbers: usize,
}

/// Numbers in a value.
pub fn numbers(v: &Value) -> usize {
    match v {
        Value::Num(_) => 1,
        Value::Array(a) => a.iter().map(numbers).sum(),
        Value::Table(t) => t.entries.iter().map(|(_, v)| numbers(v)).sum(),
        _ => 0,
    }
}

/// `take` or `drop` of a pack, flattened: (kind path, names, used).
struct Lists { what: &'static str, lists: Vec<(String, Vec<String>, bool)> }
impl Lists {
    fn read(local: &Table, what: &'static str) -> Result<Lists> {
        fn walk(t: &Table, prefix: &str, what: &str, out: &mut Vec<(String, Vec<String>, bool)>) -> Result<()> {
            for (k, v) in &t.entries {
                let path = if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") };
                match v {
                    Value::Table(t) => walk(t, &path, what, out)?,
                    Value::Array(a) => {
                        let names = a.iter().map(|x| x.as_str().map(str::to_string).ok_or_else(|| Error(format!("pack.toml {what}.{path}: expected an array of names")))).collect::<Result<Vec<_>>>()?;
                        for (i, n) in names.iter().enumerate() { if names[..i].contains(n) { return err(format!("pack.toml {what}.{path}: {n:?} listed twice")) } }
                        out.push((path, names, false));
                    }
                    _ => return err(format!("pack.toml {what}.{path}: expected an array of names, found {}", v.type_name())),
                }
            }
            Ok(())
        }
        let mut lists = vec![];
        match local.get(what) {
            None => {}
            Some(Value::Table(t)) => walk(t, "", what, &mut lists)?,
            Some(v) => return err(format!("pack.toml {what}: expected a table of name lists, found {}", v.type_name())),
        }
        Ok(Lists { what, lists })
    }
    fn get(&mut self, kind: &str) -> Option<Vec<String>> {
        self.lists.iter_mut().find(|l| l.0 == kind).map(|l| { l.2 = true; l.1.clone() })
    }
    fn unused(&self) -> Option<&str> { self.lists.iter().find(|l| !l.2).map(|l| l.0.as_str()) }
}

struct Ctx<'a> {
    id: &'a str,
    base: Option<&'a Pack>,
    take: Lists,
    drop: Lists,
    origins: Vec<Origin>,
}

impl Ctx<'_> {
    fn base_id(&self) -> &str { self.base.map_or("", |b| b.id.as_str()) }
    /// The pack that wrote base entry `kind.entry`.
    fn base_from(&self, kind: &str, entry: &str) -> String {
        let b = self.base.expect("a base");
        b.origins.iter().find(|o| o.kind == kind && o.entry == entry).map_or_else(|| b.id.clone(), |o| o.from.clone())
    }
    fn local(&mut self, kind: &str, entry: &str, v: &Value, replaces: bool) {
        self.origins.push(Origin { kind: kind.into(), entry: entry.into(), from: self.id.into(), replaces, numbers: numbers(v) });
    }
    fn taken(&mut self, kind: &str, entry: &str, v: &Value) {
        let from = self.base_from(kind, entry);
        self.origins.push(Origin { kind: kind.into(), entry: entry.into(), from, replaces: false, numbers: numbers(v) });
    }

    /// The `take` and `drop` lists of a kind, checked against the names the base and the pack
    /// define. `None`: every base entry.
    fn lists(&mut self, kind: &str, base: &[String], local: &[String]) -> Result<(Option<Vec<String>>, Vec<String>)> {
        let take = self.take.get(kind);
        let drop = self.drop.get(kind).unwrap_or_default();
        let bid = self.base_id().to_string();
        if take.is_some() && !drop.is_empty() { return err(format!("pack.toml take.{kind} and drop.{kind}: give one of them")) }
        for n in take.iter().flatten() {
            if !base.contains(n) && !local.contains(n) { return err(format!("pack.toml take.{kind}: {n:?} is defined neither in this pack nor in its base {bid}")) }
        }
        for n in &drop {
            if !base.contains(n) { return err(format!("pack.toml drop.{kind}: {n:?} is not in base {bid}")) }
            if local.contains(n) { return err(format!("pack.toml drop.{kind}: {n:?} is dropped and also defined in this pack")) }
        }
        Ok((take, drop))
    }

    /// The order of a kind's entries: (name, local?) pairs.
    fn order(&mut self, kind: &str, base: &[String], local: &[String]) -> Result<Vec<(String, bool)>> {
        let (take, drop) = self.lists(kind, base, local)?;
        let mut out: Vec<(String, bool)> = vec![];
        match take {
            Some(t) => for n in t { let l = local.contains(&n); out.push((n, l)); },
            None => for n in base { if !drop.contains(n) { out.push((n.clone(), local.contains(n))) } },
        }
        for n in local { if !out.iter().any(|o| &o.0 == n) { out.push((n.clone(), true)) } }
        Ok(out)
    }

    fn named(&mut self, kind: &str, b: &[Value], l: &[Value]) -> Result<Vec<Value>> {
        let key = key_field(kind);
        let bid = self.base_id().to_string();
        let name = |v: &Value, i: usize, whose: &str| -> Result<String> {
            match v.as_table().and_then(|t| t.get(key)).and_then(Value::as_str) {
                Some(n) => Ok(n.to_string()),
                None if self.base.is_none() => Ok(format!("#{i}")),
                None => err(format!("{kind} #{}{whose}: an entry without {key} cannot be inherited or overridden", i + 1)),
            }
        };
        let bn = b.iter().enumerate().map(|(i, v)| name(v, i, &format!(" of base {bid}"))).collect::<Result<Vec<_>>>()?;
        let ln = l.iter().enumerate().map(|(i, v)| name(v, i, "")).collect::<Result<Vec<_>>>()?;
        let mut out = vec![];
        for (n, is_local) in self.order(kind, &bn, &ln)? {
            if is_local {
                let v = &l[ln.iter().position(|x| *x == n).unwrap()];
                self.local(kind, &n, v, bn.contains(&n));
                out.push(v.clone());
            } else {
                let v = &b[bn.iter().position(|x| *x == n).unwrap()];
                self.taken(kind, &n, v);
                out.push(v.clone());
            }
        }
        Ok(out)
    }

    fn keyed(&mut self, kind: &str, b: Option<&Table>, l: Option<&Table>) -> Result<Table> {
        let empty = Table::default();
        let (b, l) = (b.unwrap_or(&empty), l.unwrap_or(&empty));
        let bn: Vec<String> = b.keys().map(str::to_string).collect();
        let ln: Vec<String> = l.keys().map(str::to_string).collect();
        let bid = self.base_id().to_string();
        let mut out = Table::default();
        for (k, is_local) in self.order(kind, &bn, &ln)? {
            let (bv, lv) = (b.get(&k), l.get(&k));
            if let (Some(x), Some(y)) = (bv, lv) {
                if std::mem::discriminant(x) != std::mem::discriminant(y) {
                    return err(format!("{kind}.{k}: a {} in base {bid}, a {} here (an override keeps the entry's shape)", x.type_name(), y.type_name()))
                }
            }
            if nested(kind, &k) {
                let sub = format!("{kind}.{k}");
                let t = self.keyed(&sub, bv.and_then(Value::as_table), lv.and_then(Value::as_table)).map_err(|e| if lv.is_some_and(|v| v.as_table().is_none()) { Error(format!("{sub}: expected a table")) } else { e })?;
                out.entries.push((k, Value::Table(t)));
                continue
            }
            let v = if is_local {
                let v = lv.unwrap();
                self.local(kind, &k, v, bv.is_some());
                v.clone()
            } else if kind == "doctrine" {
                // a base doctrine is taken resolved: its own parent chain is the base's
                let v = Value::Table(self.base.unwrap().doctrine(&k)?.clone());
                self.taken(kind, &k, &v);
                v
            } else {
                let v = bv.unwrap();
                self.taken(kind, &k, v);
                v.clone()
            };
            out.entries.push((k, v));
        }
        Ok(out)
    }
}

/// The resolved root of pack `id` whose own files merge to `local`, standing on `base`, and who
/// states each entry. Without a base the root is `local` itself (only the origins are new).
pub fn resolve(id: &str, local: &Table, base: Option<&Pack>) -> Result<(Table, Vec<Origin>)> {
    let mut cx = Ctx { id, base, take: Lists::read(local, "take")?, drop: Lists::read(local, "drop")?, origins: vec![] };
    if base.is_none() {
        if let Some(k) = cx.take.lists.first().map(|l| l.0.clone()).or_else(|| cx.drop.lists.first().map(|l| l.0.clone())) {
            return err(format!("pack.toml {}.{k}: only a pack with a base (base = \"<pack id>\") takes or drops entries", if local.get("take").is_some() { "take" } else { "drop" }))
        }
    }
    let empty = Table::default();
    let broot = base.map_or(&empty, |b| &b.root);
    let mut kinds: Vec<&str> = local.keys().collect();
    for k in broot.keys() { if !kinds.contains(&k) && !NEVER.contains(&k) { kinds.push(k) } }
    let mut out = Table::default();
    for k in kinds {
        let (bv, lv) = (broot.get(k).filter(|_| !NEVER.contains(&k)), local.get(k));
        let bid = cx.base_id().to_string();
        let v = match (bv, lv) {
            (_, Some(l)) if NEVER.contains(&k) => {
                // the pack's own; armies and bands are counted as stated here
                if matches!(k, "army" | "band" | "run_limit" | "oro_ph") { cx.local(k, "", l, false); }
                l.clone()
            }
            (Some(Value::Array(b)), Some(Value::Array(l))) => Value::Array(cx.named(k, b, l)?),
            (Some(Value::Array(b)), None) => Value::Array(cx.named(k, b, &[])?),
            (None, Some(Value::Array(l))) if l.iter().all(|x| matches!(x, Value::Table(_))) => Value::Array(cx.named(k, &[], l)?),
            (Some(Value::Table(b)), Some(Value::Table(l))) => Value::Table(cx.keyed(k, Some(b), Some(l))?),
            (Some(Value::Table(b)), None) => Value::Table(cx.keyed(k, Some(b), None)?),
            (None, Some(Value::Table(l))) => Value::Table(cx.keyed(k, None, Some(l))?),
            (Some(b), Some(l)) if std::mem::discriminant(b) != std::mem::discriminant(l) =>
                return err(format!("{k}: a {} in base {bid}, a {} here (an override keeps the kind's shape)", if matches!(b, Value::Array(_)) { "list of [[tables]]" } else { b.type_name() }, if matches!(l, Value::Array(_)) { "list" } else { l.type_name() })),
            (_, Some(l)) => l.clone(),          // a top-level value of the pack's own
            (Some(_), None) | (None, None) => continue, // a base's top-level value: not inherited
        };
        // a kind the pack takes none of and does not write is left out, as if the base had none
        if lv.is_none() && matches!(&v, Value::Array(a) if a.is_empty()) { continue }
        if lv.is_none() && matches!(&v, Value::Table(t) if t.entries.is_empty()) { continue }
        out.entries.push((k.to_string(), v));
    }
    for l in [&cx.take, &cx.drop] {
        if let Some(k) = l.unused() { return err(format!("pack.toml {}.{k}: no kind {k} in this pack or in its base {}", l.what, cx.base_id())) }
    }
    Ok((if base.is_some() { out } else { local.clone() }, cx.origins))
}

/// Canonical text of a pack's resolved tables, one `path = value` line per leaf, for diffing a
/// refactor (`rb check-pack --dump`): top-level kinds sorted, entries in order (the order is the
/// type id), named-list entries by name, numbers as the `f64` (or integer) they read as;
/// doctrines resolved through their parents. Pack identity (`id`, `title`, `version`, `base`,
/// `take`, `drop`) and comments are left out.
pub fn dump(p: &Pack) -> String {
    fn num(s: &str) -> String {
        if let Ok(i) = s.strip_prefix('+').unwrap_or(s).parse::<u64>() { return i.to_string() }
        match s.parse::<f64>() { Ok(x) => format!("{x:?}"), Err(_) => s.to_string() }
    }
    fn scalar(v: &Value) -> String {
        match v {
            Value::Str(s) => format!("{s:?}"),
            Value::Num(n) => num(n),
            Value::Bool(b) => b.to_string(),
            Value::Array(a) => format!("[{}]", a.iter().map(scalar).collect::<Vec<_>>().join(", ")),
            Value::Table(t) => format!("{{ {} }}", t.entries.iter().map(|(k, v)| format!("{k} = {}", scalar(v))).collect::<Vec<_>>().join(", ")),
        }
    }
    fn walk(v: &Value, path: &str, kind: &str, out: &mut String) {
        match v {
            Value::Table(t) => for (k, x) in &t.entries { walk(x, &format!("{path}.{k}"), kind, out) },
            Value::Array(a) if !a.is_empty() && a.iter().all(|x| matches!(x, Value::Table(_))) => {
                let key = key_field(kind);
                for (i, x) in a.iter().enumerate() {
                    let n = x.as_table().and_then(|t| t.get(key)).and_then(Value::as_str).map_or_else(|| i.to_string(), |n| format!("{n:?}"));
                    walk(x, &format!("{path}[{n}]"), kind, out)
                }
            }
            _ => { out.push_str(path); out.push_str(" = "); out.push_str(&scalar(v)); out.push('\n') }
        }
    }
    let mut keys: Vec<&str> = p.root.keys().filter(|k| !matches!(*k, "id" | "title" | "version" | "base" | "take" | "drop" | "doctrine")).collect();
    keys.sort();
    let mut out = String::new();
    for k in keys { walk(p.root.get(k).unwrap(), k, k, &mut out) }
    let mut ids: Vec<&str> = p.root.get("doctrine").and_then(Value::as_table).map(|d| d.keys().collect()).unwrap_or_default();
    ids.sort();
    for id in ids { if let Ok(t) = p.doctrine(id) { walk(&Value::Table(t.clone()), &format!("doctrine.{id}"), "doctrine", &mut out) } }
    out
}

/// A fitted number (docs/06 §3.13): the record at `path` (as `dump` writes it: `params.ROUT_ON`,
/// `weapon["Baker rifle"].dispersion_mrad`, `doctrine.us.tank.ap_range_m`) says `fit_on =
/// [scenarios]`, the scenarios (or trials) it was fitted on; `"?"`: its source says fitted or
/// tuned without naming on what. Kept through inheritance like the record's source.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit { pub path: String, pub on: Vec<String> }

/// Every `fit_on` of a resolved pack (doctrines resolved through their parents), in `dump` order.
pub fn fits(p: &Pack) -> Vec<Fit> {
    fn walk(v: &Value, path: &str, kind: &str, out: &mut Vec<Fit>) {
        match v {
            Value::Table(t) => for (k, x) in &t.entries {
                if k == "fit_on" {
                    let on = x.as_array().map(|a| a.iter().filter_map(Value::as_str).map(str::to_string).collect()).unwrap_or_default();
                    out.push(Fit { path: path.to_string(), on });
                } else { walk(x, &format!("{path}.{k}"), kind, out) }
            },
            Value::Array(a) if !a.is_empty() && a.iter().all(|x| matches!(x, Value::Table(_))) => {
                let key = key_field(kind);
                for (i, x) in a.iter().enumerate() {
                    let n = x.as_table().and_then(|t| t.get(key)).and_then(Value::as_str).map_or_else(|| i.to_string(), |n| format!("{n:?}"));
                    walk(x, &format!("{path}[{n}]"), kind, out)
                }
            }
            _ => {}
        }
    }
    let mut out = vec![];
    let mut keys: Vec<&str> = p.root.keys().filter(|k| !matches!(*k, "id" | "title" | "version" | "base" | "take" | "drop" | "doctrine")).collect();
    keys.sort();
    for k in keys { walk(p.root.get(k).unwrap(), k, k, &mut out) }
    let mut ids: Vec<&str> = p.root.get("doctrine").and_then(Value::as_table).map(|d| d.keys().collect()).unwrap_or_default();
    ids.sort();
    for id in ids { if let Ok(t) = p.doctrine(id) { walk(&Value::Table(t.clone()), &format!("doctrine.{id}"), "doctrine", &mut out) } }
    out
}

/// Every `fit_on` in `root` is a non-empty array of names, in a table beside a value.
pub fn check_fits(root: &Table) -> Result<()> {
    fn walk(t: &Table, path: &str) -> Result<()> {
        for (k, v) in &t.entries {
            let here = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
            if k == "fit_on" {
                let ok = v.as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|x| x.as_str().is_some_and(|s| !s.is_empty())));
                if !ok { return err(format!("{here}: expected a non-empty array of scenario names (\"?\" when the source does not say), found {}", v.type_name())) }
                continue
            }
            match v {
                Value::Table(s) => walk(s, &here)?,
                Value::Array(a) => for x in a { if let Value::Table(s) = x { walk(s, &here)? } },
                _ => {}
            }
        }
        Ok(())
    }
    walk(root, "")
}

/// Per kind: (kind, entries stated here, of them over a base entry, entries taken, numbers
/// stated here, numbers taken), in first-seen order.
pub fn summary(p: &Pack) -> Vec<(String, usize, usize, usize, usize, usize)> {
    let mut out: Vec<(String, usize, usize, usize, usize, usize)> = vec![];
    for o in &p.origins {
        let i = match out.iter().position(|r| r.0 == o.kind) { Some(i) => i, None => { out.push((o.kind.clone(), 0, 0, 0, 0, 0)); out.len() - 1 } };
        let r = &mut out[i];
        if o.from == p.id { r.1 += 1; r.2 += o.replaces as usize; r.4 += o.numbers } else { r.3 += 1; r.5 += o.numbers }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::{Pack, Result};

    /// Packs from in-memory files, bases found among them by id.
    fn get(packs: &[(&str, &[(&str, &str)])], name: &str, as_base: bool, stack: &[String]) -> Result<Pack> {
        let p = packs.iter().find(|p| p.0 == name).ok_or_else(|| crate::Error(format!("pack.toml base: no pack {name:?}")))?;
        Pack::from_files_in(p.1, as_base, &|n: &str, st: &[String]| Ok((get(packs, n, true, st)?, "test".to_string())), stack)
    }
    fn load(packs: &[(&str, &[(&str, &str)])], id: &str) -> Result<Pack> { get(packs, id, false, &[]) }

    const A_PACK: &str = "id = \"a\"\ntitle = \"A\"\nsides = [\"x\"]\n[army.x]\nname = \"X\"\n[params]\nP = 1\nQ = 2\n";
    const A_WEAPONS: &str = r#"
[defaults.weapon]
mass_kg = { unit = "kg", grade = "D", source = "a" }
range = { unit = "m", grade = "D", source = "a" }
[[weapon]]
name = "rifle"
mass_kg = 4.0
[[weapon]]
name = "mg"
mass_kg = 11.0
[[weapon]]
name = "smg"
mass_kg = 4.5
[role.Rifleman]
[role.Scout]
scout = true
[load]
equipment_kg = 15.0
[load.role.Medic]
kg = 3.0
[load.role.MgAmmo]
kg = 4.0
[doctrine.us]
name = "US"
range = 300
[doctrine.us.tank]
k = 1
[doctrine.de]
parent = "us"
name = "DE"
range = 400
[[band]]
name = "b"
"#;
    fn files_a() -> Vec<(&'static str, &'static str)> { vec![("pack.toml", A_PACK), ("weapons.toml", A_WEAPONS), ("scenarios/s.toml", "name = \"s\"\n")] }

    #[test]
    fn resolution_override_order_and_origins() {
        let b_pack = "id = \"b\"\ntitle = \"B\"\nbase = \"a\"\nsides = [\"y\"]\n[army.y]\nname = \"Y\"\n[params]\nQ = 3\n";
        let b_w = "[[weapon]]\nname = \"mg\"\nmass_kg = 9.0\n[[weapon]]\nname = \"lmg\"\nmass_kg = 9.5\n[defaults.weapon]\nrange = { unit = \"yd\", grade = \"C\", source = \"b\" }\n[load.role.Medic]\nkg = 2.0\n";
        let (a, b) = (files_a(), [("pack.toml", b_pack), ("w.toml", b_w)]);
        let packs: [(&str, &[(&str, &str)]); 2] = [("a", &a), ("b", &b)];
        let p = load(&packs, "b").unwrap();
        let names: Vec<&str> = p.root.get("weapon").unwrap().as_array().unwrap().iter().map(|w| w.as_table().unwrap().get("name").unwrap().as_str().unwrap()).collect();
        assert_eq!(names, ["rifle", "mg", "smg", "lmg"], "override in place, new entries after");
        let mg = &p.root.get("weapon").unwrap().as_array().unwrap()[1];
        assert_eq!(mg.as_table().unwrap().get("mass_kg").unwrap().f64(), Some(9.0));
        let d = p.table("defaults").unwrap().get("weapon").unwrap().as_table().unwrap();
        assert_eq!(d.keys().collect::<Vec<_>>(), ["mass_kg", "range"], "defaults by field");
        assert_eq!(d.get("range").unwrap().as_table().unwrap().get("unit").unwrap().as_str(), Some("yd"));
        assert_eq!(p.table("params").unwrap().get("P").unwrap().f64(), Some(1.0));
        assert_eq!(p.table("params").unwrap().get("Q").unwrap().f64(), Some(3.0));
        let load_ = p.table("load").unwrap();
        assert_eq!(load_.get("equipment_kg").unwrap().f64(), Some(15.0));
        let roles = load_.get("role").unwrap().as_table().unwrap();
        assert_eq!(roles.keys().collect::<Vec<_>>(), ["Medic", "MgAmmo"]);
        assert_eq!(roles.get("Medic").unwrap().as_table().unwrap().get("kg").unwrap().f64(), Some(2.0));
        assert_eq!(p.table("role").unwrap().keys().count(), 2);
        // never inherited
        assert_eq!(p.table("army").unwrap().keys().collect::<Vec<_>>(), ["y"]);
        assert!(p.root.get("band").is_none());
        assert!(p.scenarios.is_empty());
        // doctrines taken resolved
        assert_eq!(p.doctrine("de").unwrap().get("range").unwrap().f64(), Some(400.0));
        assert!(p.doctrine("de").unwrap().get("tank").is_some());
        // origins
        let o = |k: &str, e: &str| p.origins.iter().find(|o| o.kind == k && o.entry == e).unwrap_or_else(|| panic!("no origin {k}.{e}")).clone();
        assert_eq!((o("weapon", "mg").from.as_str(), o("weapon", "mg").replaces), ("b", true));
        assert_eq!(o("weapon", "rifle").from, "a");
        assert_eq!(o("weapon", "lmg").from, "b");
        assert_eq!(o("defaults.weapon", "mass_kg").from, "a");
        assert_eq!(o("load.role", "MgAmmo").from, "a");
        assert_eq!(o("doctrine", "us").from, "a");
        let s = super::summary(&p);
        let w = s.iter().find(|r| r.0 == "weapon").unwrap();
        assert_eq!((w.1, w.2, w.3), (2, 1, 2));
        // the hash: own files and the base's; a base scenario does not count, a base table does
        let a2: Vec<(&str, &str)> = files_a().into_iter().map(|(f, s)| if f.starts_with("scenarios/") { (f, "name = \"t\"\n") } else { (f, s) }).collect();
        let packs2: [(&str, &[(&str, &str)]); 2] = [("a", &a2), ("b", &b)];
        assert_eq!(load(&packs2, "b").unwrap().hash, p.hash);
        let a3: Vec<(&str, &str)> = files_a().into_iter().map(|(f, s)| if f == "pack.toml" { (f, "id = \"a\"\ntitle = \"A\"\nsides = [\"x\"]\n[army.x]\nname = \"X\"\n[params]\nP = 1\nQ = 5\n") } else { (f, s) }).collect();
        let packs3: [(&str, &[(&str, &str)]); 2] = [("a", &a3), ("b", &b)];
        assert_ne!(load(&packs3, "b").unwrap().hash, p.hash);
    }

    #[test]
    fn take_drop_and_chain() {
        let b_pack = "id = \"b\"\ntitle = \"B\"\nbase = \"a\"\n[take]\nweapon = [\"smg\", \"carbine\", \"rifle\"]\n[drop]\nrole = [\"Scout\"]\n\"load.role\" = [\"Medic\"]\n[[weapon]]\nname = \"carbine\"\nmass_kg = 2.5\n[[weapon]]\nname = \"pistol\"\nmass_kg = 1.0\n";
        let c_pack = "id = \"c\"\ntitle = \"C\"\nbase = \"b\"\n[drop]\nweapon = [\"rifle\"]\n[doctrine.us]\nparent = \"a:us\"\ndrop = [\"tank\"]\nrange = 200\n[doctrine.de2]\nparent = \"de\"\nname = \"DE2\"\n";
        let (a, b, c) = (files_a(), [("pack.toml", b_pack)], [("pack.toml", c_pack)]);
        let packs: [(&str, &[(&str, &str)]); 3] = [("a", &a), ("b", &b), ("c", &c)];
        let p = load(&packs, "b").unwrap();
        let names = |p: &Pack| -> Vec<String> { p.root.get("weapon").unwrap().as_array().unwrap().iter().map(|w| w.as_table().unwrap().get("name").unwrap().as_str().unwrap().to_string()).collect() };
        assert_eq!(names(&p), ["smg", "carbine", "rifle", "pistol"], "take order, local names in it, unlisted locals after");
        assert_eq!(p.table("role").unwrap().keys().collect::<Vec<_>>(), ["Rifleman"]);
        assert_eq!(p.table("load").unwrap().get("role").unwrap().as_table().unwrap().keys().collect::<Vec<_>>(), ["MgAmmo"]);
        let q = load(&packs, "c").unwrap();
        assert_eq!(names(&q), ["smg", "carbine", "pistol"]);
        let us = q.doctrine("us").unwrap();
        assert_eq!(us.get("range").unwrap().f64(), Some(200.0));
        assert!(us.get("tank").is_none() && us.get("drop").is_none() && us.get("parent").is_none());
        assert_eq!(us.get("name").unwrap().as_str(), Some("US"));
        // de is inherited resolved against a's us (with its tank), whatever c says of us
        assert!(q.doctrine("de").unwrap().get("tank").is_some());
        // de2 is c's, on the inherited de
        assert_eq!(q.doctrine("de2").unwrap().get("range").unwrap().f64(), Some(400.0));
        let o = q.origins.iter().find(|o| o.kind == "weapon" && o.entry == "smg").unwrap();
        assert_eq!(o.from, "a", "through the chain: the pack that wrote it");
        let o = q.origins.iter().find(|o| o.kind == "weapon" && o.entry == "carbine").unwrap();
        assert_eq!(o.from, "b");
    }

    #[test]
    fn errors_name_file_and_key() {
        let e = |pack: &str, extra: &[(&str, &str)]| -> String {
            let a = files_a();
            let mut b = vec![("pack.toml", pack)];
            b.extend_from_slice(extra);
            let cyc = [("pack.toml", "id = \"cyc\"\ntitle = \"C\"\nbase = \"b\"\n")];
            let packs: [(&str, &[(&str, &str)]); 3] = [("a", &a), ("b", &b), ("cyc", &cyc)];
            load(&packs, "b").unwrap_err().0
        };
        let base = "id = \"b\"\ntitle = \"B\"\nbase = \"a\"\n";
        let msg = e("id = \"b\"\ntitle = \"B\"\nbase = \"zz\"\n", &[]);
        assert!(msg.contains("base") && msg.contains("zz"), "{msg}");
        let msg = e("id = \"b\"\ntitle = \"B\"\nbase = \"cyc\"\n", &[]);
        assert!(msg.contains("cycle b -> cyc -> b"), "{msg}");
        let msg = e("id = \"b\"\ntitle = \"B\"\nbase = \"b\"\n", &[]);
        assert!(msg.contains("cycle b -> b"), "{msg}");
        let msg = e(&format!("{base}[take]\nweapon = [\"rifel\"]\n"), &[]);
        assert!(msg.contains("take.weapon") && msg.contains("rifel") && msg.contains("base a"), "{msg}");
        let msg = e(&format!("{base}[drop]\nweapon = [\"rifel\"]\n"), &[]);
        assert!(msg.contains("drop.weapon") && msg.contains("rifel"), "{msg}");
        let msg = e(&format!("{base}[drop]\nweapn = [\"rifle\"]\n"), &[]);
        assert!(msg.contains("drop.weapn") && msg.contains("no kind"), "{msg}");
        let msg = e(&format!("{base}[drop]\nweapon = [\"rifle\"]\n[take]\nweapon = [\"mg\"]\n"), &[]);
        assert!(msg.contains("give one"), "{msg}");
        let msg = e(&format!("{base}[drop]\nweapon = [\"rifle\"]\n"), &[("w.toml", "[[weapon]]\nname = \"rifle\"\n")]);
        assert!(msg.contains("also defined"), "{msg}");
        // shape: a role entry as a number; a named list as a table
        let msg = e(base, &[("r.toml", "[role]\nScout = 3\n")]);
        assert!(msg.contains("role.Scout") && msg.contains("table in base a"), "{msg}");
        let msg = e(base, &[("r.toml", "[weapon.rifle]\nmass_kg = 1\n")]);
        assert!(msg.starts_with("weapon:") && msg.contains("base a"), "{msg}");
        // a base doctrine that does not exist; a doctrine drop of a key the parent lacks
        let msg = e(base, &[("d.toml", "[doctrine.us]\nparent = \"a:uss\"\n")]);
        assert!(msg.contains("doctrine us") && msg.contains("a:uss"), "{msg}");
        let msg = e(base, &[("d.toml", "[doctrine.us]\nparent = \"q:us\"\n")]);
        assert!(msg.contains("no pack q"), "{msg}");
        let msg = e(base, &[("d.toml", "[doctrine.us]\nparent = \"a:us\"\ndrop = [\"tunk\"]\n")]);
        assert!(msg.contains("drop") && msg.contains("tunk"), "{msg}");
        // take, drop and a base parent need a base
        let lone = |s: &str| Pack::from_files(&[("pack.toml", s)]).unwrap_err().0;
        assert!(lone("id = \"x\"\ntitle = \"t\"\n[drop]\nweapon = [\"a\"]\n").contains("only a pack with a base"));
        assert!(lone("id = \"x\"\ntitle = \"t\"\n[doctrine.us]\nparent = \"a:us\"\n").contains("no base"));
    }

    /// Without a base nothing changes: the root is the files' root, the hash the files' hash.
    #[test]
    fn no_base_is_identity() {
        let a = files_a();
        let p = Pack::from_files(&a).unwrap();
        let mut root = crate::Table::default();
        for (f, s) in &a { if !f.starts_with("scenarios/") { root.absorb(crate::toml::parse(s).unwrap()).unwrap(); } }
        assert_eq!(p.root, root);
        assert!(p.origins.iter().all(|o| o.from == "a"));
        assert!(super::dump(&p).contains("weapon[\"mg\"].mass_kg = 11.0\n"));
    }

    /// `fit_on` beside a fitted number: kept through inheritance (a child taking the entry, or
    /// a doctrine on a base doctrine, reports the base's fit at its own path), checked in form,
    /// and ignored by the readers' unknown-key check (`read::only`), as `note` is.
    #[test]
    fn fits_travel_with_their_entry() {
        let base: &[(&str, &[(&str, &str)])] = &[
            ("a", &[("pack.toml", "id = \"a\"\ntitle = \"A\"\n[params]\nP = { value = 0.9, unit = \"1\", grade = \"T\", source = \"tuned\", fit_on = [\"maida-1806\"] }\n[doctrine.us]\nx = { value = 1.0, unit = \"m\", grade = \"T\", source = \"fitted\", fit_on = [\"?\"] }\n")]),
            ("b", &[("pack.toml", "id = \"b\"\ntitle = \"B\"\nbase = \"a\"\n[doctrine.de]\nparent = \"a:us\"\ny = 2\n")]),
        ];
        let b = load(base, "b").unwrap();
        let got: Vec<(String, Vec<String>)> = super::fits(&b).into_iter().map(|f| (f.path, f.on)).collect();
        assert_eq!(got, [("params.P".to_string(), vec!["maida-1806".to_string()]), ("doctrine.de.x".into(), vec!["?".into()]), ("doctrine.us.x".into(), vec!["?".into()])]);
        // a child doctrine stating the record again with a value of its own is not the parent's fit
        let base2: &[(&str, &[(&str, &str)])] = &[base[0],
            ("b", &[("pack.toml", "id = \"b\"\ntitle = \"B\"\nbase = \"a\"\n[doctrine.de]\nparent = \"a:us\"\nx = { value = 2.0, unit = \"m\", grade = \"D\", source = \"own\" }\n")]),
        ];
        let b2 = load(base2, "b").unwrap();
        let got: Vec<String> = super::fits(&b2).into_iter().map(|f| f.path).collect();
        assert_eq!(got, ["params.P", "doctrine.us.x"]);
        let bad = |s: &str| Pack::from_files(&[("pack.toml", s)]).unwrap_err().0;
        assert!(bad("id = \"x\"\ntitle = \"t\"\n[params]\nP = { value = 1, fit_on = \"maida\" }\n").contains("params.P.fit_on"));
        assert!(bad("id = \"x\"\ntitle = \"t\"\n[params]\nP = { value = 1, fit_on = [] }\n").contains("non-empty"));
        let t = crate::toml::parse("a = 1\nfit_on = [\"s\"]\nnote = \"not the same\"\n").unwrap();
        assert!(crate::read::only(&t, &["a"], "t").is_ok());
        assert!(crate::read::only(&t, &["b"], "t").is_err());
    }
}
