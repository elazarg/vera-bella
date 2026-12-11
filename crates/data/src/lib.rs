//! rb-data: era packs (docs/06 §3.1). An era pack is a directory of TOML files under
//! `data/eras/<pack>/`; this crate parses them ([`toml`], a hand-written subset), hashes their
//! bytes, and turns them into the typed structs the scenario builder and the controllers read:
//! the weapon and throwable [`Catalogue`](rb_core::data::Catalogue) ([`catalogue`]), role traits,
//! armies, organisation tables and signal plans ([`org`]), and validation bands ([`bands`]).
//! rb-doctrine reads its `DoctrineParams` from [`Pack::doctrine`].
//!
//! Packs are loaded once per process, before any scenario is built, and never by the kernel
//! (P7: no I/O in the kernel). The `rb` binary embeds the built-in packs ([`embed`]); elsewhere
//! (tests) [`builtin`] reads them from the source tree; [`load_dir`] reads a pack from disk. A loaded pack lives for the whole process
//! (`&'static`), so the `&'static str` units and sources of [`Param`] point into it.
use rb_core::data::{Grade, Param};
use std::fmt;
use std::path::Path;
use std::sync::OnceLock;

pub mod bands;
pub mod catalogue;
pub mod engineering;
pub mod expr;
pub mod formed;
pub mod heightmap;
pub mod mounted;
pub mod org;
pub mod platform;
pub mod scenario;
pub mod toml;

pub use toml::{Table, Value};

/// A loading error: the file or entry and what is wrong with it.
#[derive(Clone, Debug, PartialEq)]
pub struct Error(pub String);
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(&self.0) }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
pub(crate) fn err<T>(msg: impl Into<String>) -> Result<T> { Err(Error(msg.into())) }

/// An era pack, parsed: every file's top-level keys merged into one root table (files only
/// organise the data; a key may not be defined in two files, arrays of tables append in file
/// order), except the scenario files (`scenarios/*.toml`, one scenario each: [`scenario`]),
/// kept apart, and the elevation data files (`terrain/*.toml`: [`heightmap`]), also kept apart.
#[derive(Debug)]
pub struct Pack {
    /// `id` of `pack.toml`.
    pub id: String,
    pub title: String,
    /// FNV-1a 64 over each file's path and bytes, in path order (docs/06 §3.1: recorded in the
    /// run header next to the build id).
    pub hash: u64,
    /// Relative paths of the files, sorted.
    pub files: Vec<String>,
    pub root: Table,
    /// The scenario files (`scenarios/<name>.toml`): (path, table), in path order. Hashed with
    /// the rest, not merged into `root`.
    pub scenarios: Vec<(String, Table)>,
    /// The elevation data files (`terrain/<name>.toml`, read by a scenario's `[map]
    /// height_file`): (path, table), in path order. Hashed with the rest, not merged.
    pub terrain: Vec<(String, Table)>,
    /// `[doctrine.<id>]` tables with their `parent` chains resolved (see [`Pack::doctrine`]).
    doctrines: Vec<(String, Table)>,
}

impl Pack {
    /// Parse a pack from (relative path, contents) pairs; `pack.toml` is required.
    pub fn from_files(files: &[(&str, &str)]) -> Result<Pack> {
        let mut files: Vec<(&str, &str)> = files.to_vec();
        files.sort_by(|a, b| a.0.cmp(b.0));
        let mut h = Fnv::new();
        let mut root = Table::default();
        let mut scenarios = vec![];
        let mut terrain = vec![];
        for (path, src) in &files {
            h.write(path.as_bytes());
            h.write(&[0]);
            h.write(&(src.len() as u64).to_le_bytes());
            h.write(src.as_bytes());
            let t = toml::parse(src).map_err(|e| Error(format!("{path}: {e}")))?;
            if path.starts_with("scenarios/") { scenarios.push((path.to_string(), t)); continue }
            if path.starts_with("terrain/") { terrain.push((path.to_string(), t)); continue }
            root.absorb(t).map_err(|e| Error(format!("{path}: {e}")))?;
        }
        if !files.iter().any(|f| f.0 == "pack.toml") { return err("pack.toml missing") }
        let id = read::string(&root, "id", "pack.toml")?.to_string();
        let title = read::string(&root, "title", "pack.toml")?.to_string();
        let mut doctrines = vec![];
        for k in root.get("doctrine").and_then(Value::as_table).map(|t| t.keys().map(str::to_string).collect::<Vec<_>>()).unwrap_or_default() {
            let t = resolve_doctrine(&root, &k)?;
            doctrines.push((k, t));
        }
        Ok(Pack { id, title, hash: h.0, files: files.iter().map(|f| f.0.to_string()).collect(), root, scenarios, terrain, doctrines })
    }

    /// The hash as 16 hex digits.
    pub fn hash_hex(&self) -> String { format!("{:016x}", self.hash) }

    /// `id hash` for run headers.
    pub fn stamp(&self) -> String { format!("{} {}", self.id, self.hash_hex()) }

    /// A top-level table of the pack (`weapon`, `army`, `unit`, …).
    pub fn table(&self, key: &str) -> Option<&Table> { self.root.get(key).and_then(Value::as_table) }

    /// The doctrine table `[doctrine.<id>]` with its `parent` chain merged in (the parent's
    /// keys first, then the child's over them; tables merge key by key, arrays are replaced).
    pub fn doctrine(&self, id: &str) -> Result<&Table> {
        self.doctrines.iter().find(|d| d.0 == id).map(|d| &d.1).ok_or_else(|| Error(format!("no doctrine {id}")))
    }
}

fn resolve_doctrine(root: &Table, id: &str) -> Result<Table> {
    let all = root.get("doctrine").and_then(Value::as_table).ok_or_else(|| Error("no [doctrine] tables".into()))?;
    let mut chain = vec![];
    let mut cur = id;
    loop {
        let t = all.get(cur).and_then(Value::as_table).ok_or_else(|| Error(format!("doctrine {id}: no doctrine {cur}")))?;
        if chain.len() > 8 { return err(format!("doctrine {id}: parent chain too long")) }
        chain.push(t);
        match t.get("parent") {
            Some(p) => cur = p.as_str().ok_or_else(|| Error(format!("doctrine.{cur}.parent: expected a string")))?,
            None => break,
        }
    }
    let mut out = Table::default();
    for t in chain.iter().rev() { out.merge_from(t); }
    out.entries.retain(|(k, _)| k != "parent");
    Ok(out)
}

/// The files of a pack: (path relative to the pack directory, contents).
pub type PackFiles = &'static [(&'static str, &'static str)];

/// Ids of the built-in packs (directories under `data/eras/`; `pack.toml`'s `id`). Adding a
/// pack is one entry here and its table in the `rb` binary's `crates/harness/src/packs.rs`
/// (docs/06 §3.1, "Scenarios name their pack").
pub const BUILTIN: &[&str] = &["1944", "1916", "napoleonic", "1973", "1863", "classical", "1943-pacific"];

/// The source tree's `data/eras`, where the built-in packs are read from when no embedded
/// copy is installed (tests, tools): the TOML files are then not a compile-time input of any
/// crate, so editing them rebuilds nothing (docs/09 WP 0.5).
const SOURCE_ERAS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/eras");

static EMBEDDED: OnceLock<&'static [(&'static str, PackFiles)]> = OnceLock::new();

/// Install the built-in packs' files embedded in a binary (`include_str!`; the `rb` binary
/// does this first thing, so its runs never depend on the source tree). Without it the
/// built-in packs are read from the source tree's `data/eras/<id>`. Only the first call counts.
pub fn embed(packs: &'static [(&'static str, PackFiles)]) { let _ = EMBEDDED.set(packs); }

/// Whether the built-in packs come from files embedded in the binary ([`embed`]).
pub fn embedded() -> bool { EMBEDDED.get().is_some() }

/// Parse built-in pack `id` afresh (not kept): from the embedded files, else from the source
/// tree. `None` if `id` is not a built-in pack.
pub fn parse_builtin(id: &str) -> Option<Result<Pack>> {
    if !BUILTIN.contains(&id) { return None }
    Some(match EMBEDDED.get() {
        Some(packs) => match packs.iter().find(|p| p.0 == id) {
            Some(p) => Pack::from_files(p.1),
            None => err(format!("built-in pack {id} is not embedded in this binary")),
        },
        None => from_dir(&Path::new(SOURCE_ERAS).join(id)),
    })
}

/// A built-in pack, parsed once per process. Panics if a built-in pack does not load (a build
/// error, caught by the tests and `rb check-pack`).
pub fn builtin(id: &str) -> Option<&'static Pack> {
    static PACKS: [OnceLock<Pack>; BUILTIN.len()] = [const { OnceLock::new() }; BUILTIN.len()];
    let i = BUILTIN.iter().position(|p| *p == id)?;
    Some(PACKS[i].get_or_init(|| parse_builtin(id).expect("a built-in id").unwrap_or_else(|e| panic!("built-in pack {id}: {e}"))))
}

/// Parse a pack from a directory: every `*.toml` below it (but under `drafts/`), paths relative to it.
pub fn from_dir(dir: &Path) -> Result<Pack> {
    fn walk(dir: &Path, rel: &str, out: &mut Vec<(String, String)>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().into_owned();
            let rel = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            // `drafts/`: research data not yet part of the pack (docs/13, docs/14 copy from it).
            if e.file_type()?.is_dir() { if name != "drafts" { walk(&e.path(), &rel, out)?; } } else if name.ends_with(".toml") { out.push((rel, std::fs::read_to_string(e.path())?)); }
        }
        Ok(())
    }
    let mut files = vec![];
    walk(dir, "", &mut files).map_err(|e| Error(format!("{}: {e}", dir.display())))?;
    let refs: Vec<(&str, &str)> = files.iter().map(|(p, s)| (p.as_str(), s.as_str())).collect();
    Pack::from_files(&refs)
}

/// Read a pack from a directory ([`from_dir`]). The pack is kept for the rest of the process.
pub fn load_dir(dir: &Path) -> Result<&'static Pack> { Ok(Box::leak(Box::new(from_dir(dir)?))) }

/// Install the role traits of a pack into rb-core (`Billet::traits`), the built-in 1944 pack's
/// if none is given. For test fixtures; the scenario layer installs its pack's roles itself.
pub fn install_roles(pack: Option<&'static Pack>) -> Result<()> {
    let pack = pack.unwrap_or_else(|| builtin("1944").expect("built-in pack"));
    rb_core::org::install_role_traits(org::roles(pack)?).map_err(Error)
}

struct Fnv(u64);
impl Fnv {
    fn new() -> Fnv { Fnv(0xcbf2_9ce4_8422_2325) }
    fn write(&mut self, b: &[u8]) { for &x in b { self.0 = (self.0 ^ x as u64).wrapping_mul(0x0000_0100_0000_01b3); } }
}

/// Typed reads from pack tables, with the entry path in the error.
pub mod read {
    use super::*;

    pub fn get<'t>(t: &'t Table, key: &str, ctx: &str) -> Result<&'t Value> {
        t.get(key).ok_or_else(|| Error(format!("{ctx}: missing {key}")))
    }
    fn typed<'t, T>(t: &'t Table, key: &str, ctx: &str, what: &str, f: impl FnOnce(&'t Value) -> Option<T>) -> Result<T> {
        let v = get(t, key, ctx)?;
        f(v).ok_or_else(|| Error(format!("{ctx}.{key}: expected {what}, found {}", v.type_name())))
    }
    pub fn string<'t>(t: &'t Table, key: &str, ctx: &str) -> Result<&'t str> { typed(t, key, ctx, "a string", Value::as_str) }
    pub fn table<'t>(t: &'t Table, key: &str, ctx: &str) -> Result<&'t Table> { typed(t, key, ctx, "a table", Value::as_table) }
    pub fn array<'t>(t: &'t Table, key: &str, ctx: &str) -> Result<&'t [Value]> { typed(t, key, ctx, "an array", Value::as_array) }
    pub fn boolean(t: &Table, key: &str, ctx: &str) -> Result<bool> { typed(t, key, ctx, "a boolean", Value::as_bool) }
    pub fn num(t: &Table, key: &str, ctx: &str) -> Result<f64> { typed(t, key, ctx, "a number", Value::f64) }
    pub fn int(t: &Table, key: &str, ctx: &str) -> Result<u64> { typed(t, key, ctx, "an unsigned integer", Value::u64) }
    pub fn opt_bool(t: &Table, key: &str, ctx: &str) -> Result<bool> { if t.get(key).is_some() { boolean(t, key, ctx) } else { Ok(false) } }

    /// A number in an array element.
    pub fn num_of(v: &Value, ctx: &str) -> Result<f64> { v.f64().ok_or_else(|| Error(format!("{ctx}: expected a number, found {}", v.type_name()))) }
    pub fn int_of(v: &Value, ctx: &str) -> Result<u64> { v.u64().ok_or_else(|| Error(format!("{ctx}: expected an unsigned integer, found {}", v.type_name()))) }

    /// `[a, b]` of numbers.
    pub fn pair(v: &Value, ctx: &str) -> Result<(f64, f64)> {
        match v.as_array() { Some([a, b]) => Ok((num_of(a, ctx)?, num_of(b, ctx)?)), _ => err(format!("{ctx}: expected [a, b]")) }
    }
    pub fn int_pair(v: &Value, ctx: &str) -> Result<(u64, u64)> {
        match v.as_array() { Some([a, b]) => Ok((int_of(a, ctx)?, int_of(b, ctx)?)), _ => err(format!("{ctx}: expected [a, b] of integers")) }
    }

    pub fn grade(s: &str, ctx: &str) -> Result<Grade> {
        Ok(match s { "A" => Grade::A, "B" => Grade::B, "C" => Grade::C, "D" => Grade::D, "T" => Grade::T, _ => return err(format!("{ctx}: grade {s:?} is not one of A, B, C, D, T")) })
    }

    /// Every key of `t` is one of `known` (catches misspelt fields).
    pub fn only(t: &Table, known: &[&str], ctx: &str) -> Result<()> {
        match t.keys().find(|k| !known.contains(k)) { Some(k) => err(format!("{ctx}: unknown key {k}")), None => Ok(()) }
    }

    /// Unit, grade and source of a group table (`unit`, `grade`, `source` keys beside the
    /// values): every pack value carries them (docs/06 §3.1).
    pub fn provenance(t: &'static Table, ctx: &str) -> Result<(&'static str, Grade, &'static str)> {
        Ok((string(t, "unit", ctx)?, grade(string(t, "grade", ctx)?, ctx)?, string(t, "source", ctx)?))
    }

    /// A `Param` at `key`: either a record `{ value, unit, grade, source }` or a bare number,
    /// completed field by field from `defaults.<key>` (the unit, grade and source shared by a
    /// field of every entry, or a whole default value). A record may name a model parameter
    /// instead of a value, `{ param = "FRAG_RADIUS" }`, looked up with `resolve`. The result
    /// must have all four parts.
    pub fn param(t: &'static Table, key: &str, defaults: Option<&'static Table>, resolve: &dyn Fn(&str) -> Option<Param>, ctx: &str) -> Result<Param> {
        let ctx = format!("{ctx}.{key}");
        let mut value: Option<f64> = None;
        let (mut unit, mut grade_s, mut source): (Option<&'static str>, Option<&'static str>, Option<&'static str>) = (None, None, None);
        let mut layer = |v: &'static Value| -> Result<()> {
            match v {
                Value::Num(_) => value = v.f64(),
                Value::Table(r) => {
                    only(r, &["value", "unit", "grade", "source", "param"], &ctx)?;
                    if let Some(name) = r.get("param") {
                        let name = name.as_str().ok_or_else(|| Error(format!("{ctx}.param: expected a string")))?;
                        let p = resolve(name).ok_or_else(|| Error(format!("{ctx}: no model parameter {name}")))?;
                        (value, unit, source) = (Some(p.value), Some(p.unit), Some(p.source));
                        grade_s = Some(match p.grade { Grade::A => "A", Grade::B => "B", Grade::C => "C", Grade::D => "D", Grade::T => "T" });
                    }
                    if r.get("value").is_some() { value = Some(num(r, "value", &ctx)?); }
                    if r.get("unit").is_some() { unit = Some(string(r, "unit", &ctx)?); }
                    if r.get("grade").is_some() { grade_s = Some(string(r, "grade", &ctx)?); }
                    if r.get("source").is_some() { source = Some(string(r, "source", &ctx)?); }
                }
                _ => return err(format!("{ctx}: expected a number or a {{ value, unit, grade, source }} record, found {}", v.type_name())),
            }
            Ok(())
        };
        if let Some(d) = defaults.and_then(|d| d.get(key)) { layer(d)?; }
        if let Some(v) = t.get(key) { layer(v)?; }
        let missing = |what: &str| Error(format!("{ctx}: no {what} (give it in the entry or in its defaults)"));
        let value = value.ok_or_else(|| missing("value"))?;
        let grade = grade(grade_s.ok_or_else(|| missing("grade"))?, &ctx)?;
        Ok(Param::new(value, unit.ok_or_else(|| missing("unit"))?, grade, source.ok_or_else(|| missing("source"))?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every built-in pack loads (here from the source tree: nothing is embedded in a test)
    /// with its own id. The `rb` binary's test `embedded_tables_match_the_tree` checks that the
    /// files it embeds are exactly those of `data/eras/<id>`.
    #[test]
    fn builtin_loads() {
        assert!(!embedded());
        for id in BUILTIN {
            let p = builtin(id).unwrap();
            assert_eq!(p.id, *id, "pack.toml id of the built-in pack {id}");
            assert!(p.files.iter().any(|f| f == "pack.toml"));
        }
        assert!(builtin("1066").is_none());
    }

    #[test]
    fn param_records() {
        let t: &'static Table = Box::leak(Box::new(toml::parse(r#"
a = 2.5
b = { value = 1.0, unit = "m", grade = "B", source = "s" }
c = { param = "X" }
e = 7
[defaults]
a = { unit = "kg", grade = "A", source = "d" }
d = { value = 3.0, unit = "s", grade = "D", source = "default" }
"#).unwrap()));
        let defaults = t.get("defaults").and_then(Value::as_table);
        let x = |n: &str| (n == "X").then(|| Param::new(15.0, "m", Grade::D, "model"));
        let a = read::param(t, "a", defaults, &x, "t").unwrap();
        assert_eq!((a.value, a.unit, a.grade, a.source), (2.5, "kg", Grade::A, "d"));
        assert_eq!(read::param(t, "b", defaults, &x, "t").unwrap().unit, "m");
        assert_eq!(read::param(t, "c", defaults, &x, "t").unwrap().value, 15.0);
        assert_eq!(read::param(t, "d", defaults, &x, "t").unwrap().source, "default");
        assert!(read::param(t, "e", defaults, &x, "t").is_err(), "a bare number needs unit, grade and source from defaults");
    }

    #[test]
    fn hash_follows_bytes() {
        let a = Pack::from_files(&[("pack.toml", "id = \"x\"\ntitle = \"t\"\n")]).unwrap();
        let b = Pack::from_files(&[("pack.toml", "id = \"x\"\ntitle = \"t\" \n")]).unwrap();
        assert_ne!(a.hash, b.hash);
        assert_eq!(a.stamp(), format!("x {:016x}", a.hash));
    }

    #[test]
    fn terrain_files_kept_apart_and_hashed() {
        let t = "origin = [0, 0]\ncell_m = 10\nnx = 2\nny = 2\nheights = [0, 1, 2, 3]\n";
        let p = Pack::from_files(&[("pack.toml", "id = \"x\"\ntitle = \"t\"\n"), ("terrain/a.toml", t), ("terrain/b.toml", t)]).unwrap();
        assert_eq!(p.terrain.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["terrain/a.toml", "terrain/b.toml"], "two files with the same keys: not merged");
        assert!(p.root.get("heights").is_none());
        let q = Pack::from_files(&[("pack.toml", "id = \"x\"\ntitle = \"t\"\n"), ("terrain/a.toml", t)]).unwrap();
        assert_ne!(p.hash, q.hash);
    }
}
