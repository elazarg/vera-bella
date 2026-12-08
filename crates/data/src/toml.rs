//! The TOML subset the era packs are written in (docs/06 §3.1), parsed by hand so the workspace
//! keeps no external dependencies and number parsing is exactly Rust's.
//!
//! Supported: `#` comments; `[table]` and `[[array.of.tables]]` headers with bare or quoted
//! keys; `key = value` with dotted keys; basic (`"…"`, escapes `\\ \" \n \t \r \uXXXX`) and
//! literal (`'…'`) strings on one line; integers and floats (`_` separators, exponents, signs);
//! booleans; arrays (may span lines, trailing comma allowed); inline tables. Not supported:
//! multi-line strings, dates and times, `inf`/`nan`, hex/octal/binary integers. Every pack file
//! is valid TOML 1.0.
//!
//! Numbers keep their literal text: [`Value::f64`] is `str::parse::<f64>` of that text, which
//! is correctly rounded, so a decimal written in a pack is the same `f64` as the same literal
//! written in Rust (byte-identical results, docs/06 §3.1). Tables keep the order of their keys.
use std::fmt;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Str(String),
    /// A number as written, `_` separators removed.
    Num(String),
    Bool(bool),
    Array(Vec<Value>),
    Table(Table),
}

/// A table: keys in the order they were written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Table {
    pub entries: Vec<(String, Value)>,
    /// Set for a table created by `[[header]]` or written inline: it cannot be reopened.
    sealed: bool,
    /// Set for a table opened by its own `[header]` (a parent made implicitly may be opened once).
    defined: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParseError {
    pub line: usize,
    pub msg: String,
}
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "line {}: {}", self.line, self.msg) }
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self { Value::Str(_) => "string", Value::Num(_) => "number", Value::Bool(_) => "boolean", Value::Array(_) => "array", Value::Table(_) => "table" }
    }
    pub fn as_str(&self) -> Option<&str> { if let Value::Str(s) = self { Some(s) } else { None } }
    pub fn as_table(&self) -> Option<&Table> { if let Value::Table(t) = self { Some(t) } else { None } }
    pub fn as_array(&self) -> Option<&[Value]> { if let Value::Array(a) = self { Some(a) } else { None } }
    pub fn as_bool(&self) -> Option<bool> { if let Value::Bool(b) = self { Some(*b) } else { None } }
    /// The number as `f64` (correctly rounded from its decimal text).
    pub fn f64(&self) -> Option<f64> { if let Value::Num(s) = self { s.parse().ok() } else { None } }
    /// The number as an unsigned integer, if it is written as one.
    pub fn u64(&self) -> Option<u64> { if let Value::Num(s) = self { s.strip_prefix('+').unwrap_or(s).parse().ok() } else { None } }
}

impl Table {
    pub fn get(&self, key: &str) -> Option<&Value> { self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v) }
    pub fn keys(&self) -> impl Iterator<Item = &str> { self.entries.iter().map(|(k, _)| k.as_str()) }
    fn get_mut(&mut self, key: &str) -> Option<&mut Value> { self.entries.iter_mut().find(|(k, _)| k == key).map(|(_, v)| v) }
    /// Merge `other` into `self`: tables merge key by key, any other value of `other` replaces
    /// the one in `self` (arrays are replaced whole). Used for pack-level inheritance.
    pub fn merge_from(&mut self, other: &Table) {
        for (k, v) in &other.entries {
            match (self.get_mut(k), v) {
                (Some(Value::Table(mine)), Value::Table(theirs)) => mine.merge_from(theirs),
                (Some(slot), _) => *slot = v.clone(),
                (None, _) => self.entries.push((k.clone(), v.clone())),
            }
        }
    }
    /// Add the top-level keys of `other` (another file of the same pack): tables merge, arrays
    /// of tables append; any other repeated key is an error.
    pub fn absorb(&mut self, other: Table) -> Result<(), String> {
        for (k, v) in other.entries {
            match (self.get_mut(&k), v) {
                (None, v) => self.entries.push((k, v)),
                (Some(Value::Table(mine)), Value::Table(theirs)) => mine.absorb(theirs).map_err(|e| format!("{k}.{e}"))?,
                (Some(Value::Array(mine)), Value::Array(theirs)) if mine.iter().chain(&theirs).all(|x| matches!(x, Value::Table(_))) => mine.extend(theirs),
                (Some(_), _) => return Err(format!("{k}: defined in two files")),
            }
        }
        Ok(())
    }
}

/// Parse a whole document.
pub fn parse(src: &str) -> Result<Table, ParseError> {
    let mut p = Parser { s: src.as_bytes(), src, i: 0, line: 1 };
    let mut root = Table::default();
    // Path of the table that `key = value` lines go to.
    let mut current: Vec<String> = vec![];
    loop {
        p.skip_ws_comments_newlines();
        if p.eof() { break }
        if p.peek() == b'[' {
            let array = p.s.get(p.i + 1) == Some(&b'[');
            p.i += if array { 2 } else { 1 };
            p.skip_ws();
            let path = p.key_path()?;
            p.skip_ws();
            if !p.eat(b']') || (array && !p.eat(b']')) { return Err(p.err("expected ] closing the table header")) }
            p.end_of_line()?;
            open_header(&mut root, &path, array).map_err(|m| p.err(&m))?;
            current = path;
        } else {
            let key = p.key_path()?;
            p.skip_ws();
            if !p.eat(b'=') { return Err(p.err("expected = after key")) }
            p.skip_ws();
            let v = p.value()?;
            p.end_of_line()?;
            let t = resolve(&mut root, &current).map_err(|m| p.err(&m))?;
            insert(t, &key, v).map_err(|m| p.err(&m))?;
        }
    }
    Ok(root)
}

/// The table at `path`, the last element where a step is an array of tables.
fn resolve<'t>(root: &'t mut Table, path: &[String]) -> Result<&'t mut Table, String> {
    let mut t = root;
    for k in path {
        t = match t.get_mut(k) {
            Some(Value::Table(x)) => x,
            Some(Value::Array(a)) => match a.last_mut() { Some(Value::Table(x)) => x, _ => return Err(format!("{k} is not a table")) },
            _ => return Err(format!("no table {k}")),
        };
    }
    Ok(t)
}

fn open_header(root: &mut Table, path: &[String], array: bool) -> Result<(), String> {
    let (last, parents) = path.split_last().ok_or("empty table header")?;
    let mut t = root;
    for k in parents {
        if t.get(k).is_none() { t.entries.push((k.clone(), Value::Table(Table::default()))); }
        t = match t.get_mut(k) {
            Some(Value::Table(x)) => x,
            Some(Value::Array(a)) => match a.last_mut() { Some(Value::Table(x)) => x, _ => return Err(format!("{k} is not a table")) },
            _ => return Err(format!("{k} is not a table")),
        };
    }
    match (t.get_mut(last), array) {
        (None, false) => t.entries.push((last.clone(), Value::Table(Table { defined: true, ..Table::default() }))),
        (None, true) => t.entries.push((last.clone(), Value::Array(vec![Value::Table(Table { entries: vec![], sealed: true, defined: true })]))),
        (Some(Value::Array(a)), true) if a.iter().all(|x| matches!(x, Value::Table(x) if x.sealed)) => a.push(Value::Table(Table { entries: vec![], sealed: true, defined: true })),
        // A table made implicitly by a dotted header may be opened once by name.
        (Some(Value::Table(x)), false) if !x.sealed && !x.defined => x.defined = true,
        _ => return Err(format!("table {last} defined twice")),
    }
    Ok(())
}

fn insert(t: &mut Table, key: &[String], v: Value) -> Result<(), String> {
    let (last, parents) = key.split_last().ok_or("empty key")?;
    let mut t = t;
    for k in parents {
        if t.get(k).is_none() { t.entries.push((k.clone(), Value::Table(Table::default()))); }
        t = match t.get_mut(k) { Some(Value::Table(x)) if !x.sealed => x, _ => return Err(format!("{k} is not an open table")) };
    }
    if t.get(last).is_some() { return Err(format!("key {last} defined twice")) }
    t.entries.push((last.clone(), v));
    Ok(())
}

struct Parser<'a> {
    s: &'a [u8],
    src: &'a str,
    i: usize,
    line: usize,
}

impl Parser<'_> {
    fn eof(&self) -> bool { self.i >= self.s.len() }
    fn peek(&self) -> u8 { self.s.get(self.i).copied().unwrap_or(0) }
    fn eat(&mut self, c: u8) -> bool { if self.peek() == c { self.i += 1; true } else { false } }
    fn err(&self, msg: &str) -> ParseError { ParseError { line: self.line, msg: msg.to_string() } }
    fn skip_ws(&mut self) { while matches!(self.peek(), b' ' | b'\t') { self.i += 1; } }
    fn skip_comment(&mut self) { if self.peek() == b'#' { while !self.eof() && self.peek() != b'\n' { self.i += 1; } } }
    fn skip_ws_comments_newlines(&mut self) {
        loop {
            self.skip_ws();
            self.skip_comment();
            match self.peek() {
                b'\n' => { self.i += 1; self.line += 1; }
                b'\r' if self.s.get(self.i + 1) == Some(&b'\n') => { self.i += 2; self.line += 1; }
                _ => break,
            }
        }
    }
    fn end_of_line(&mut self) -> Result<(), ParseError> {
        self.skip_ws();
        self.skip_comment();
        if self.eof() || self.peek() == b'\n' || (self.peek() == b'\r' && self.s.get(self.i + 1) == Some(&b'\n')) { Ok(()) } else { Err(self.err("unexpected text after value")) }
    }
    fn key_path(&mut self) -> Result<Vec<String>, ParseError> {
        let mut path = vec![self.key()?];
        loop {
            self.skip_ws();
            if !self.eat(b'.') { break }
            self.skip_ws();
            path.push(self.key()?);
        }
        Ok(path)
    }
    fn key(&mut self) -> Result<String, ParseError> {
        match self.peek() {
            b'"' => self.basic_string(),
            b'\'' => self.literal_string(),
            _ => {
                let start = self.i;
                while matches!(self.peek(), b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-') { self.i += 1; }
                if start == self.i { return Err(self.err("expected a key")) }
                Ok(self.src[start..self.i].to_string())
            }
        }
    }
    fn basic_string(&mut self) -> Result<String, ParseError> {
        self.i += 1;
        let mut out = String::new();
        loop {
            let start = self.i;
            while !matches!(self.peek(), b'"' | b'\\' | b'\n' | 0) { self.i += 1; }
            out.push_str(&self.src[start..self.i]);
            match self.peek() {
                b'"' => { self.i += 1; return Ok(out) }
                b'\\' => {
                    self.i += 1;
                    let c = self.peek();
                    self.i += 1;
                    match c {
                        b'\\' => out.push('\\'),
                        b'"' => out.push('"'),
                        b'n' => out.push('\n'),
                        b't' => out.push('\t'),
                        b'r' => out.push('\r'),
                        b'u' => {
                            let hex = self.src.get(self.i..self.i + 4).ok_or_else(|| self.err("short \\u escape"))?;
                            let c = u32::from_str_radix(hex, 16).ok().and_then(char::from_u32).ok_or_else(|| self.err("bad \\u escape"))?;
                            out.push(c);
                            self.i += 4;
                        }
                        _ => return Err(self.err("unknown escape in string")),
                    }
                }
                _ => return Err(self.err("unterminated string")),
            }
        }
    }
    fn literal_string(&mut self) -> Result<String, ParseError> {
        self.i += 1;
        let start = self.i;
        while !matches!(self.peek(), b'\'' | b'\n' | 0) { self.i += 1; }
        if !self.eat(b'\'') { return Err(self.err("unterminated string")) }
        Ok(self.src[start..self.i - 1].to_string())
    }
    fn value(&mut self) -> Result<Value, ParseError> {
        match self.peek() {
            b'"' => Ok(Value::Str(self.basic_string()?)),
            b'\'' => Ok(Value::Str(self.literal_string()?)),
            b'[' => {
                self.i += 1;
                let mut items = vec![];
                loop {
                    self.skip_ws_comments_newlines();
                    if self.eat(b']') { break }
                    items.push(self.value()?);
                    self.skip_ws_comments_newlines();
                    if self.eat(b',') { continue }
                    if self.eat(b']') { break }
                    return Err(self.err("expected , or ] in array"));
                }
                Ok(Value::Array(items))
            }
            b'{' => {
                self.i += 1;
                let mut t = Table::default();
                self.skip_ws();
                if self.eat(b'}') { t.sealed = true; return Ok(Value::Table(t)) }
                loop {
                    self.skip_ws();
                    let key = self.key_path()?;
                    self.skip_ws();
                    if !self.eat(b'=') { return Err(self.err("expected = in inline table")) }
                    self.skip_ws();
                    let v = self.value()?;
                    insert(&mut t, &key, v).map_err(|m| self.err(&m))?;
                    self.skip_ws();
                    if self.eat(b',') { continue }
                    if self.eat(b'}') { break }
                    return Err(self.err("expected , or } in inline table"));
                }
                t.sealed = true;
                Ok(Value::Table(t))
            }
            b't' | b'f' => {
                for (word, b) in [("true", true), ("false", false)] {
                    if self.src[self.i..].starts_with(word) { self.i += word.len(); return Ok(Value::Bool(b)) }
                }
                Err(self.err("expected a value"))
            }
            _ => self.number(),
        }
    }
    fn number(&mut self) -> Result<Value, ParseError> {
        let start = self.i;
        while matches!(self.peek(), b'0'..=b'9' | b'+' | b'-' | b'.' | b'e' | b'E' | b'_') { self.i += 1; }
        let text: String = self.src[start..self.i].chars().filter(|&c| c != '_').collect();
        if !valid_number(&self.src[start..self.i]) { return Err(self.err(&format!("bad value {:?}", &self.src[start..self.i.max(start + 1).min(self.s.len())]))) }
        Ok(Value::Num(text))
    }
}

/// `[+-]? int ( . digits )? ( [eE] [+-]? digits )?`, digits possibly separated by single `_`,
/// no leading zeros in the integer part.
fn valid_number(s: &str) -> bool {
    fn digits(s: &str) -> bool { !s.is_empty() && !s.starts_with('_') && !s.ends_with('_') && !s.contains("__") && s.chars().all(|c| c.is_ascii_digit() || c == '_') }
    let s = s.strip_prefix(['+', '-']).unwrap_or(s);
    let (mantissa, exp) = match s.find(['e', 'E']) { Some(k) => (&s[..k], Some(&s[k + 1..])), None => (s, None) };
    let (int, frac) = match mantissa.find('.') { Some(k) => (&mantissa[..k], Some(&mantissa[k + 1..])), None => (mantissa, None) };
    digits(int) && !(int.len() > 1 && int.starts_with('0'))
        && frac.is_none_or(digits)
        && exp.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subset() {
        let doc = r#"
# comment
title = "a \"b\" é" # trailing
n = 1_000
x = -0.00972
e = 1.5e-3
ok = true
list = [ 1, 2.5,
  3, ]   # spans lines
inline = { value = 853.0, unit = "m/s", grade = "A" }
a.b = 'lit'

[weapon."MG 42"]
cyclic = 1200.0

[[band]]
metric = "m1"
[[band]]
metric = "m2"
[band.extra]
k = 1
"#;
        let t = parse(doc).unwrap();
        assert_eq!(t.get("title").unwrap().as_str(), Some("a \"b\" é"));
        assert_eq!(t.get("n").unwrap().u64(), Some(1000));
        assert_eq!(t.get("x").unwrap().f64().unwrap().to_bits(), (-0.00972f64).to_bits());
        assert_eq!(t.get("e").unwrap().f64(), Some(1.5e-3));
        assert_eq!(t.get("ok").unwrap().as_bool(), Some(true));
        assert_eq!(t.get("list").unwrap().as_array().unwrap().len(), 3);
        assert_eq!(t.get("inline").unwrap().as_table().unwrap().get("unit").unwrap().as_str(), Some("m/s"));
        assert_eq!(t.get("a").unwrap().as_table().unwrap().get("b").unwrap().as_str(), Some("lit"));
        let mg = t.get("weapon").unwrap().as_table().unwrap().get("MG 42").unwrap().as_table().unwrap();
        assert_eq!(mg.get("cyclic").unwrap().f64(), Some(1200.0));
        let bands = t.get("band").unwrap().as_array().unwrap();
        assert_eq!(bands.len(), 2);
        assert!(bands[1].as_table().unwrap().get("extra").is_some());
        assert_eq!(t.keys().collect::<Vec<_>>(), ["title", "n", "x", "e", "ok", "list", "inline", "a", "weapon", "band"]);
    }

    #[test]
    fn errors() {
        for bad in ["a = 1\na = 2", "a = 01", "a = 1__0", "a = \"x", "[t]\n[t]", "a = [1 2]", "a = 1 b", "a = nan", "x = {a = 1}\nx.b = 2"] {
            assert!(parse(bad).is_err(), "{bad:?} should not parse");
        }
        assert_eq!(parse("a = 1\nb = 2 x").unwrap_err().line, 2);
    }
}
