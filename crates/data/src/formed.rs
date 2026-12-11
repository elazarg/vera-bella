//! Formed bodies of a pack (`[formed.<id>]`): a battalion of companies in close order, each
//! company its officers, sergeants, drummers and rank and file in the order of succession
//! (docs/07 §8.1 "Organisation"). The close-order scenario builder (rb-sim `napoleonic`) builds
//! them; where each man stands is the doctrine's drill (rb-doctrine `CloseOrder`), not this table.
use crate::org::role;
use crate::read;
use crate::{Error, Pack, Result, Table};
use rb_core::org::Billet;

#[derive(Clone, Debug, PartialEq)]
pub struct Formed {
    pub id: &'static str,
    /// Id of its army.
    pub army: &'static str,
    pub name: &'static str,
    pub source: &'static str,
    /// Weapon of every man (catalogue name) and the rounds he carries besides the load in it.
    pub weapon: &'static str,
    pub spare: u32,
    /// The battalion staff, in succession order (the first commands).
    pub staff: Vec<Billet>,
    /// Company names, in the order they stand from the right of the line (or the head of the
    /// column).
    pub companies: Vec<&'static str>,
    /// Each company: its officers in succession order, then `sergeants`, `drummers` and
    /// `rank_and_file` men of the roles below.
    pub officers: Vec<Billet>,
    pub sergeants: u32,
    pub drummers: u32,
    pub rank_and_file: u32,
    /// How many of the companies, counted from the last, are light companies (voltigeurs, light
    /// infantry): dressed ahead of the battalion as its skirmish screen (docs/07 §11.8). 0: none.
    pub light: u32,
    /// What the log calls each role in a company, and in the staff.
    pub names: Vec<(Billet, &'static str)>,
    pub staff_names: Vec<(Billet, &'static str)>,
}

impl Formed {
    /// The name of a role in a company (`staff`: in the battalion staff), or its role id.
    pub fn name_of(&self, role: Billet, staff: bool) -> &'static str {
        let find = |v: &Vec<(Billet, &'static str)>| v.iter().find(|x| x.0 == role).map(|x| x.1);
        (if staff { find(&self.staff_names).or_else(|| find(&self.names)) } else { find(&self.names) }).unwrap_or(role.name())
    }
}

fn roles(t: &'static Table, key: &str, ctx: &str) -> Result<Vec<Billet>> {
    read::array(t, key, ctx)?.iter().map(|v| role(v.as_str().ok_or_else(|| Error(format!("{ctx}.{key}: expected role ids")))?, ctx)).collect()
}

fn names(t: &'static Table, key: &str, ctx: &str) -> Result<Vec<(Billet, &'static str)>> {
    let n = read::table(t, key, ctx)?;
    n.entries.iter().map(|(k, v)| Ok((role(k, ctx)?, v.as_str().ok_or_else(|| Error(format!("{ctx}.{key}.{k}: expected a string")))?))).collect()
}

fn count(t: &'static Table, key: &str, ctx: &str) -> Result<u32> { u32::try_from(read::int(t, key, ctx)?).map_err(|_| Error(format!("{ctx}.{key}: too large"))) }

/// The formed body `id` of `pack`.
pub fn formed(pack: &'static Pack, id: &str) -> Result<Formed> {
    let all = pack.table("formed").ok_or_else(|| Error("no [formed] tables".into()))?;
    let (id, _) = all.entries.iter().find(|(k, _)| k == id).ok_or_else(|| Error(format!("no formed body {id}")))?;
    let ctx = format!("formed.{id}");
    let t = read::table(all, id, "formed")?;
    read::only(t, &["army", "name", "source", "weapon", "spare", "staff", "companies", "officers", "sergeants", "drummers", "rank_and_file", "light", "names", "staff_names"], &ctx)?;
    let army = read::string(t, "army", &ctx)?;
    crate::org::army(pack, army)?;
    let officers = roles(t, "officers", &ctx)?;
    // (a body of no companies, its staff alone, needs none: a picket post, docs/30)
    if officers.is_empty() && !t.get("companies").and_then(|v| v.as_array()).is_some_and(|a| a.is_empty()) { return Err(Error(format!("{ctx}.officers: a company needs an officer"))) }
    Ok(Formed {
        id, army,
        name: read::string(t, "name", &ctx)?,
        source: read::string(t, "source", &ctx)?,
        weapon: read::string(t, "weapon", &ctx)?,
        spare: count(t, "spare", &ctx)?,
        staff: roles(t, "staff", &ctx)?,
        companies: read::array(t, "companies", &ctx)?.iter().map(|v| v.as_str().ok_or_else(|| Error(format!("{ctx}.companies: expected strings")))).collect::<Result<_>>()?,
        officers,
        sergeants: count(t, "sergeants", &ctx)?,
        drummers: count(t, "drummers", &ctx)?,
        rank_and_file: count(t, "rank_and_file", &ctx)?,
        light: if t.get("light").is_some() { count(t, "light", &ctx)? } else { 0 },
        names: names(t, "names", &ctx)?,
        staff_names: if t.get("staff_names").is_some() { names(t, "staff_names", &ctx)? } else { vec![] },
    })
}

/// Ids of the formed bodies of a pack.
pub fn formed_ids(pack: &'static Pack) -> Vec<&'static str> { pack.table("formed").map(|t| t.keys().collect()).unwrap_or_default() }
