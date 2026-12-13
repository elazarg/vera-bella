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
pub mod defaults;
pub mod engineering;
pub mod expr;
pub mod formed;
pub mod heightmap;
pub mod inherit;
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
    /// The pack this one stands on (`base = "<id>"` in `pack.toml`, docs/06 §3.10), parsed
    /// without its scenario and terrain files; `root` is this pack's files resolved over it.
    pub base: Option<Box<Pack>>,
    /// Where the base was found ("built-in", or a directory).
    pub base_from: String,
    /// This pack's own files merged, before the base is applied (`root` when there is no base).
    pub local: Table,
    /// Who states each entry of `root` (rb-data [`inherit`]): every entry is this pack's when
    /// it has no base.
    pub origins: Vec<inherit::Origin>,
    /// The packs named by `like = "<pack>:<name>"` in this pack's files (docs/06 §3.15), parsed
    /// as bases: entries are taken from them whether or not this pack stands on them.
    pub likes: Vec<Pack>,
}

/// Finds a pack's base by id: (the base parsed as a base, where it was found). The second
/// argument is the chain of packs being resolved, for refusing a cycle.
pub type FindBase<'a> = dyn Fn(&str, &[String]) -> Result<(Pack, String)> + 'a;

impl Pack {
    /// Parse a pack from (relative path, contents) pairs; `pack.toml` is required. A base it
    /// names is the built-in pack of that id.
    pub fn from_files(files: &[(&str, &str)]) -> Result<Pack> { Pack::from_files_in(files, false, &find_builtin, &[]) }

    /// Parse a pack, its base found by `find`. `as_base`: parsed as another pack's base, so
    /// its scenario and terrain files are neither read nor hashed (they are never inherited).
    /// `stack`: the packs standing on this one, being resolved (a cycle is an error).
    pub fn from_files_in(files: &[(&str, &str)], as_base: bool, find: &FindBase, stack: &[String]) -> Result<Pack> {
        let mut files: Vec<(&str, &str)> = files.to_vec();
        if as_base { files.retain(|f| !f.0.starts_with("scenarios/") && !f.0.starts_with("terrain/")); }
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
        if stack.contains(&id) { return err(format!("pack.toml base: cycle {} -> {id}", stack.join(" -> "))) }
        let (base, base_from) = match root.get("base") {
            None => (None, String::new()),
            Some(v) => {
                let b = v.as_str().ok_or_else(|| Error(format!("pack.toml base: expected a pack id, found {}", v.type_name())))?;
                let mut st = stack.to_vec();
                st.push(id.clone());
                let (p, from) = find(b, &st)?;
                if p.id != b { return err(format!("pack.toml base: {b:?} found at {from} has id {:?}", p.id)) }
                // the base's hash covers its inherited files and its own base: a change anywhere
                // in the chain changes this pack's hash
                h.write(b"\0base\0");
                h.write(&p.hash.to_le_bytes());
                (Some(Box::new(p)), from)
            }
        };
        // entries written `like` an entry of another pack (docs/06 §3.15): the packs they name,
        // found as a base is, and their hashes in this pack's (a change there changes this pack)
        let mut likes = vec![];
        for p in inherit::like_packs(&id, &root) {
            let mut st = stack.to_vec();
            st.push(id.clone());
            let (q, _) = find(&p, &st).map_err(|e| Error(format!("like \"{p}:...\": {e}")))?;
            h.write(b"\0like\0");
            h.write(p.as_bytes());
            h.write(&q.hash.to_le_bytes());
            likes.push(q);
        }
        let (expanded, liked) = inherit::expand_likes(&id, &root, base.as_deref(), &likes).map_err(|e| Error(format!("pack {id}: {e}")))?;
        let written = std::mem::replace(&mut root, expanded);
        let (resolved, origins) = inherit::resolve(&id, &root, base.as_deref()).map_err(|e| match &base { Some(b) if !e.0.starts_with("pack.toml") => Error(format!("{e} (pack {id} on base {})", b.id)), _ => e })?;
        let _ = std::mem::replace(&mut root, resolved);
        let local = written;
        let mut doctrines = vec![];
        for k in root.get("doctrine").and_then(Value::as_table).map(|t| t.keys().map(str::to_string).collect::<Vec<_>>()).unwrap_or_default() {
            let t = resolve_doctrine(&root, &k, base.as_deref())?;
            doctrines.push((k, t));
        }
        // general defaults (docs/06 §3.11) for keys the pack and its bases leave out
        let mut origins = origins;
        defaults::apply(defaults::KEYS, &mut root, &mut doctrines, &mut origins);
        // `fit_on = ["scenario", ...]` beside a fitted number: an array of names (docs/06 §3.13)
        inherit::check_fits(&root).map_err(|e| Error(format!("pack {id}: {e}")))?;
        let mut p = Pack { id, title, hash: h.0, files: files.iter().map(|f| f.0.to_string()).collect(), root, scenarios, terrain, doctrines, base, base_from, local, origins, likes };
        // a local doctrine on a base doctrine: the keys it takes are counted as the base's
        let taken: Vec<inherit::Origin> = p.origins.iter().filter(|o| o.kind == "doctrine" && o.from == p.id).filter_map(|o| {
            let par = p.local.get("doctrine")?.as_table()?.get(&o.entry)?.as_table()?.get("parent")?.as_str()?;
            let (bp, bd) = par.split_once(':')?;
            let n = inherit::numbers(&Value::Table(p.doctrine(&o.entry).ok()?.clone())).saturating_sub(o.numbers);
            Some(inherit::Origin { kind: "doctrine".into(), entry: format!("{} (keys of {bp}:{bd})", o.entry), from: bp.to_string(), replaces: false, numbers: n })
        }).collect();
        p.origins.extend(taken);
        // what an entry written `like` another takes: counted as that pack's, not this one's
        for l in liked {
            if let Some(o) = p.origins.iter_mut().find(|o| o.kind == l.kind && o.entry == l.entry && o.from == p.id) { o.numbers = o.numbers.saturating_sub(l.taken); }
            p.origins.push(inherit::Origin { kind: l.kind.clone(), entry: format!("{} (keys of {}:{})", l.entry, l.pack, l.name), from: l.pack.clone(), replaces: false, numbers: l.taken });
        }
        Ok(p)
    }

    /// The pack a base doctrine name `"<pack>:<id>"` points to: this pack's base or a base of it.
    fn in_chain(&self, pack: &str) -> Option<&Pack> {
        let mut b = self.base.as_deref();
        while let Some(p) = b { if p.id == pack { return Some(p) } b = p.base.as_deref() }
        None
    }

    /// The pack whose files state key `path` (`["open_range_m", "rifle"]`, `["tank", "ap_min_p"]`)
    /// of doctrine `id` as resolved: this pack, or the base (or a base of it) the key comes from.
    pub fn doctrine_key_from(&self, id: &str, path: &[&str]) -> String {
        fn has(t: &Table, path: &[&str]) -> bool {
            match path { [] => true, [k, rest @ ..] => match t.get(k) { Some(Value::Table(s)) => has(s, rest), Some(_) => rest.is_empty(), None => false } }
        }
        let mine = self.local.get("doctrine").and_then(Value::as_table);
        let mut cur = id.to_string();
        for _ in 0..10 {
            let Some(t) = mine.and_then(|d| d.get(&cur)).and_then(Value::as_table) else {
                // not this pack's: inherited whole from the base
                return self.base.as_deref().map_or_else(|| self.id.clone(), |b| b.doctrine_key_from(&cur, path))
            };
            if has(t, path) { return self.id.clone() }
            // a sub-table written `like` another pack's (docs/06 §3.15): the keys it does not write
            let mut sub = t;
            for (i, k) in path.iter().enumerate() {
                let Some(s) = sub.get(k).and_then(Value::as_table) else { break };
                sub = s;
                if let Some((bp, bd)) = sub.get("like").and_then(Value::as_str).and_then(|l| l.split_once(':')) {
                    if let Some(q) = self.likes.iter().find(|q| q.id == bp) { let _ = i; return q.doctrine_key_from(bd, path) }
                }
            }
            match t.get("parent").and_then(Value::as_str) {
                None => return self.id.clone(),
                Some(p) => match p.split_once(':') {
                    Some((bp, bd)) => return self.in_chain(bp).map_or_else(|| self.id.clone(), |b| b.doctrine_key_from(bd, path)),
                    None => cur = p.to_string(),
                },
            }
        }
        self.id.clone()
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

/// Doctrine `id` of a pack's resolved root with its `parent` chain merged in. A parent
/// `"<pack>:<doctrine>"` is a doctrine of the base chain, taken resolved, and ends the chain; a
/// doctrine's `drop = [keys]` leaves keys of its parent out (docs/06 §3.10).
fn resolve_doctrine(root: &Table, id: &str, base: Option<&Pack>) -> Result<Table> {
    let all = root.get("doctrine").and_then(Value::as_table).ok_or_else(|| Error("no [doctrine] tables".into()))?;
    let mut chain = vec![];
    let mut cur = id;
    let mut out = Table::default();
    loop {
        let t = all.get(cur).and_then(Value::as_table).ok_or_else(|| Error(format!("doctrine {id}: no doctrine {cur}")))?;
        if chain.len() > 8 { return err(format!("doctrine {id}: parent chain too long")) }
        chain.push((cur, t));
        match t.get("parent") {
            Some(p) => {
                let p = p.as_str().ok_or_else(|| Error(format!("doctrine.{cur}.parent: expected a string")))?;
                if let Some((bp, bd)) = p.split_once(':') {
                    let b = base.ok_or_else(|| Error(format!("doctrine.{cur}.parent: {p:?} names a pack, but this pack has no base")))?;
                    let pack = if b.id == bp { Some(b) } else { b.in_chain(bp) };
                    let pack = pack.ok_or_else(|| Error(format!("doctrine.{cur}.parent: {p:?}: no pack {bp} among this pack's bases ({})", std::iter::successors(Some(b), |x| x.base.as_deref()).map(|x| x.id.as_str()).collect::<Vec<_>>().join(", "))))?;
                    out = pack.doctrine(bd).map_err(|_| Error(format!("doctrine {id}: parent {p:?}: pack {bp} has no doctrine {bd}")))?.clone();
                    break
                }
                cur = p
            }
            None => break,
        }
    }
    for (name, t) in chain.iter().rev() {
        if let Some(d) = t.get("drop") {
            let keys = d.as_array().ok_or_else(|| Error(format!("doctrine.{name}.drop: expected an array of keys")))?;
            for k in keys {
                let k = k.as_str().ok_or_else(|| Error(format!("doctrine.{name}.drop: expected an array of keys")))?;
                if out.get(k).is_none() { return err(format!("doctrine.{name}.drop: {k:?} is not a key of its parent")) }
                out.entries.retain(|(x, _)| x != k);
            }
        }
        unfit_restated(&mut out, t);
        out.merge_from(t);
    }
    out.entries.retain(|(k, _)| k != "parent" && k != "drop");
    Ok(out)
}

/// A record a child doctrine states again with a value of its own (`{ value = .., source = .. }`
/// without `fit_on`) is no longer the parent's fit: the parent's `fit_on` is not merged into it
/// (docs/06 §3.14). Records the child does not write keep theirs (a fit travels when taken).
fn unfit_restated(out: &mut Table, child: &Table) {
    for (k, v) in &child.entries {
        let (Value::Table(c), Some((_, Value::Table(o)))) = (v, out.entries.iter_mut().find(|(x, _)| x == k)) else { continue };
        if c.get("value").is_some() && c.get("fit_on").is_none() {
            o.entries.retain(|(x, _)| x != "fit_on");
        } else {
            unfit_restated(o, c);
        }
    }
}

/// The files of a pack: (path relative to the pack directory, contents).
pub type PackFiles = &'static [(&'static str, &'static str)];

// `pub const BUILTIN: &[&str]`: ids of the built-in packs (directories under `data/eras/`;
// `pack.toml`'s `id`), in the order of `data/eras/packs.toml`, written by `build.rs` (which
// watches only that file). Adding a pack is its directory and its id there; the `rb` binary
// embeds its files by itself (rb-harness build.rs; docs/06 §3.9).
include!(concat!(env!("OUT_DIR"), "/builtin.rs"));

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

/// The built-in pack `name`, parsed as a base ([`FindBase`]).
fn find_builtin(name: &str, stack: &[String]) -> Result<(Pack, String)> {
    if !BUILTIN.contains(&name) { return err(format!("pack.toml base: no pack {name:?} (not a built-in pack: {})", BUILTIN.join(", "))) }
    match EMBEDDED.get() {
        Some(packs) => match packs.iter().find(|p| p.0 == name) {
            Some(p) => Ok((Pack::from_files_in(p.1, true, &find_builtin, stack).map_err(|e| Error(format!("base {name}: {e}")))?, "built-in".into())),
            None => err(format!("pack.toml base: built-in pack {name} is not embedded in this binary")),
        },
        None => Ok((from_dir_in(&Path::new(SOURCE_ERAS).join(name), true, stack).map_err(|e| Error(format!("base {name}: {e}")))?, "built-in, from the source tree".into())),
    }
}

/// A built-in pack, parsed once per process. Panics if a built-in pack does not load (a build
/// error, caught by the tests and `rb check-pack`).
pub fn builtin(id: &str) -> Option<&'static Pack> {
    static PACKS: [OnceLock<Pack>; BUILTIN.len()] = [const { OnceLock::new() }; BUILTIN.len()];
    let i = BUILTIN.iter().position(|p| *p == id)?;
    Some(PACKS[i].get_or_init(|| parse_builtin(id).expect("a built-in id").unwrap_or_else(|e| panic!("built-in pack {id}: {e}"))))
}

/// Parse a pack from a directory: every `*.toml` below it (but under `drafts/`), paths relative
/// to it. A base it names is the sibling directory of that name if it holds a `pack.toml`
/// (a pack on disk is edited together with its base on disk), else the built-in pack.
pub fn from_dir(dir: &Path) -> Result<Pack> { from_dir_in(dir, false, &[]) }

fn from_dir_in(dir: &Path, as_base: bool, stack: &[String]) -> Result<Pack> {
    fn walk(dir: &Path, rel: &str, as_base: bool, out: &mut Vec<(String, String)>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().into_owned();
            let rel = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            // `drafts/`: research data not yet part of the pack (docs/13, docs/14 copy from it);
            // a base's scenarios and terrain are never inherited (not read)
            let skip = name == "drafts" || (as_base && (rel == "scenarios" || rel == "terrain"));
            if e.file_type()?.is_dir() { if !skip { walk(&e.path(), &rel, as_base, out)?; } } else if name.ends_with(".toml") { out.push((rel, std::fs::read_to_string(e.path())?)); }
        }
        Ok(())
    }
    let mut files = vec![];
    walk(dir, "", as_base, &mut files).map_err(|e| Error(format!("{}: {e}", dir.display())))?;
    let refs: Vec<(&str, &str)> = files.iter().map(|(p, s)| (p.as_str(), s.as_str())).collect();
    let parent = dir.parent().map(Path::to_path_buf).unwrap_or_default();
    let find = move |name: &str, stack: &[String]| -> Result<(Pack, String)> {
        let sib = parent.join(name);
        if sib.join("pack.toml").is_file() {
            return Ok((from_dir_in(&sib, true, stack).map_err(|e| Error(format!("base {name} ({}): {e}", sib.display())))?, sib.display().to_string()))
        }
        find_builtin(name, stack).map_err(|e| if e.0.starts_with("pack.toml base: no pack") { Error(format!("{e}; no directory {}", sib.display())) } else { e })
    };
    Pack::from_files_in(&refs, as_base, &find, stack)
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

    /// Every key of `t` is one of `known` (catches misspelt fields). Two keys are provenance,
    /// like `source`, allowed in any table and read by no reader of values (docs/06 §3.13):
    /// `fit_on`, the scenarios a number was fitted on (its form checked by the loader,
    /// [`crate::inherit::check_fits`]), and `note`, a line for the reader (`tools/pack-lint`
    /// skips a twin whose note says it is "not the same" thing as another pack's entry).
    pub fn only(t: &Table, known: &[&str], ctx: &str) -> Result<()> {
        match t.keys().find(|k| !known.contains(k) && !PROVENANCE.contains(k)) { Some(k) => err(format!("{ctx}: unknown key {k}")), None => Ok(()) }
    }

    /// Keys of provenance any table may carry (see [`only`]).
    pub const PROVENANCE: &[&str] = &["fit_on", "note"];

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
        // every id of data/eras/packs.toml `order` is a pack directory, listed once (a pack
        // directory not listed is not built in: `--pack DIR`)
        for (i, id) in BUILTIN.iter().enumerate() {
            assert!(Path::new(SOURCE_ERAS).join(id).join("pack.toml").is_file(), "data/eras/packs.toml names {id}: no data/eras/{id}/pack.toml");
            assert!(!BUILTIN[..i].contains(id), "data/eras/packs.toml names {id} twice");
        }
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
