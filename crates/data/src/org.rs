//! Roles, armies, organisation tables and signal plans of a pack (docs/06 step 5).
use crate::read;
use crate::{err, Error, Pack, Result, Table, Value};
use rb_core::c2::{Command, SignalPlan};
use rb_core::org::{Billet, BilletTraits, Echelon, Formation};

pub fn echelon(s: &str, ctx: &str) -> Result<Echelon> {
    Ok(match s { "team" => Echelon::Team, "squad" => Echelon::Squad, "platoon" => Echelon::Platoon, "company" => Echelon::Company, "battalion" => Echelon::Battalion, _ => return err(format!("{ctx}: unknown echelon {s:?}")) })
}

pub fn formation(s: &str, ctx: &str) -> Result<Formation> {
    Ok(match s { "column" => Formation::Column, "file" => Formation::File, "wedge" => Formation::Wedge, "line" => Formation::Line, "skirmish" => Formation::Skirmish, _ => return err(format!("{ctx}: unknown formation {s:?}")) })
}

pub fn role(s: &str, ctx: &str) -> Result<Billet> { Billet::from_name(s).ok_or_else(|| Error(format!("{ctx}: unknown role {s:?}"))) }

/// The role table `[role.<id>]`, by billet index: every billet must be listed, but the vehicle
/// crew billets (`Billet::is_crew`), which a pack without vehicles may leave out (the commander
/// then leads his crew as a squad leader, the others as riflemen).
pub fn roles(pack: &Pack) -> Result<[BilletTraits; 22]> {
    let t = pack.table("role").ok_or_else(|| Error("no [role] tables".into()))?;
    for k in t.keys() { role(k, "role")?; }
    let mut out = [BilletTraits { leader_echelon: None, assistant_leader: false, hq: false, crew_number: None, assistant_to: None, fire_weight: 0, messenger: false, medic: false, scout: false, file_closer: false, engineer: false, rank: 1 }; 22];
    for b in Billet::ALL {
        let ctx = format!("role.{}", b.name());
        if b.is_crew() && t.get(b.name()).is_none() {
            if b == Billet::Commander { out[b as usize] = BilletTraits { leader_echelon: Some(Echelon::Squad), hq: true, rank: 7, ..out[b as usize] }; }
            continue
        }
        // An engineer (docs/20) may be left out by a pack without them: trait `engineer`.
        if b == Billet::Engineer && t.get(b.name()).is_none() { out[b as usize] = BilletTraits { engineer: true, rank: 2, ..out[b as usize] }; continue }
        let r = read::table(t, b.name(), "role")?;
        read::only(r, &["leader_echelon", "assistant_leader", "hq", "crew_number", "assistant_to", "fire_weight", "messenger", "medic", "scout", "file_closer", "engineer", "rank"], &ctx)?;
        let small = |k: &str, default: u8| -> Result<u8> {
            if r.get(k).is_none() { return Ok(default) }
            u8::try_from(read::int(r, k, &ctx)?).map_err(|_| Error(format!("{ctx}.{k}: too large")))
        };
        out[b as usize] = BilletTraits {
            leader_echelon: r.get("leader_echelon").map(|_| echelon(read::string(r, "leader_echelon", &ctx)?, &ctx)).transpose()?,
            assistant_leader: read::opt_bool(r, "assistant_leader", &ctx)?,
            hq: read::opt_bool(r, "hq", &ctx)?,
            crew_number: r.get("crew_number").map(|_| small("crew_number", 0)).transpose()?,
            assistant_to: r.get("assistant_to").map(|_| role(read::string(r, "assistant_to", &ctx)?, &ctx)).transpose()?,
            fire_weight: small("fire_weight", 0)?,
            messenger: read::opt_bool(r, "messenger", &ctx)?,
            medic: read::opt_bool(r, "medic", &ctx)?,
            scout: read::opt_bool(r, "scout", &ctx)?,
            file_closer: read::opt_bool(r, "file_closer", &ctx)?,
            engineer: read::opt_bool(r, "engineer", &ctx)?,
            rank: small("rank", 1)?,
        };
    }
    Ok(out)
}

/// An army: the doctrine its men follow and the grenade types they are issued.
#[derive(Clone, Debug, PartialEq)]
pub struct Army {
    pub id: &'static str,
    pub name: &'static str,
    /// Id of its `[doctrine.<id>]` table.
    pub doctrine: &'static str,
    /// Hand grenade and smoke grenade type names (catalogue throwables); empty if the army is
    /// issued none (the field absent from its table).
    pub grenade: &'static str,
    pub smoke: &'static str,
    /// An allied army (`side = "<army>"`): the army of pack.toml `sides` it fights beside, with
    /// a doctrine of its own (the Nassauers under Wellington, docs/07 §11.10); empty for an
    /// army of `sides`.
    pub side: &'static str,
}

pub fn army(pack: &'static Pack, id: &str) -> Result<Army> {
    let all = pack.table("army").ok_or_else(|| Error("no [army] tables".into()))?;
    let (id, _) = all.entries.iter().find(|(k, _)| k == id).ok_or_else(|| Error(format!("no army {id}")))?;
    let ctx = format!("army.{id}");
    let t = read::table(all, id, "army")?;
    read::only(t, &["name", "doctrine", "grenade", "smoke", "side"], &ctx)?;
    let issued = |k: &str| if t.get(k).is_some() { read::string(t, k, &ctx) } else { Ok("") };
    Ok(Army { id, name: read::string(t, "name", &ctx)?, doctrine: read::string(t, "doctrine", &ctx)?, grenade: issued("grenade")?, smoke: issued("smoke")?, side: issued("side")? })
}

/// The armies with a `side` (allies of an army of pack.toml `sides`), in file order; each must
/// name an army of `sides` and must not be one itself.
pub fn allies(pack: &'static Pack) -> Result<Vec<Army>> {
    let sides: Vec<&str> = read::array(&pack.root, "sides", "pack.toml")?.iter().filter_map(|v| v.as_str()).collect();
    let Some(all) = pack.table("army") else { return Ok(vec![]) };
    let mut out = vec![];
    for (id, _) in &all.entries {
        let a = army(pack, id)?;
        if a.side.is_empty() { continue }
        if sides.contains(&a.id) { return Err(Error(format!("army.{id}.side: an army of pack.toml sides has no side of its own"))) }
        if !sides.contains(&a.side) { return Err(Error(format!("army.{id}.side: {:?} is not an army of pack.toml sides", a.side))) }
        out.push(a);
    }
    Ok(out)
}

/// The army of pack.toml `sides` an army fights as or beside (itself, or its `side`).
pub fn side_army(pack: &'static Pack, id: &str) -> Result<&'static str> {
    let a = army(pack, id)?;
    Ok(if a.side.is_empty() { a.id } else { a.side })
}

/// The armies of the scenario sides, by side index (`sides` in pack.toml).
pub fn sides(pack: &'static Pack) -> Result<Vec<Army>> {
    read::array(&pack.root, "sides", "pack.toml")?.iter().map(|v| army(pack, v.as_str().ok_or_else(|| Error("pack.toml sides: expected army ids".into()))?)).collect()
}

/// The signal plan of a doctrine (`[doctrine.<id>.signals]`).
pub fn signals(pack: &'static Pack, doctrine: &str) -> Result<SignalPlan> {
    let ctx = format!("doctrine.{doctrine}.signals");
    let t = read::table(pack.doctrine(doctrine)?, "signals", &format!("doctrine.{doctrine}"))?;
    read::only(t, &["whistle", "flare"], &ctx)?;
    let codes = |key: &str, required: bool| -> Result<Vec<(u8, Command)>> {
        let mut out = vec![];
        if !required && t.get(key).is_none() { return Ok(out) }
        for v in read::array(t, key, &ctx)? {
            let (code, cmd) = match v.as_array() { Some([c, Value::Str(s)]) => (read::int_of(c, &ctx)?, s.as_str()), _ => return err(format!("{ctx}.{key}: expected [code, \"Command\"] pairs")) };
            let cmd = match cmd {
                "GetDown" => Command::GetDown, "FollowMe" => Command::FollowMe, "OpenFire" => Command::OpenFire, "CeaseFire" => Command::CeaseFire,
                "Advance" => Command::Advance, "FallBack" => Command::FallBack, "Rally" => Command::Rally, "ShiftFire" => Command::ShiftFire,
                "OnMe" => Command::OnMe, "Halt" => Command::Halt, "Forward" => Command::Forward,
                _ => return err(format!("{ctx}.{key}: {cmd:?} is not a command a code can stand for")),
            };
            out.push((u8::try_from(code).map_err(|_| Error(format!("{ctx}.{key}: code {code} too large")))?, cmd));
        }
        Ok(out)
    };
    let whistle = codes("whistle", true)?;
    // Flares (docs/16 §2.3): codes of their own, never a whistle's (a man keeps one list of the
    // codes he has seen or heard).
    let flare = codes("flare", false)?;
    if let Some((c, _)) = flare.iter().find(|(c, _)| whistle.iter().any(|w| w.0 == *c)) {
        return err(format!("{ctx}.flare: code {c} is also a whistle code"));
    }
    Ok(SignalPlan { whistle, flare })
}

/// A member of an organisation table.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub role: Billet,
    pub weapon: &'static str,
    /// Rounds carried besides the loaded magazine or belt.
    pub spare: u32,
    /// Dropped when this scenario variant flag is set.
    pub unless: Option<&'static str>,
    /// Present only when this scenario variant flag is set.
    pub only: Option<&'static str>,
    /// Hand grenades he carries, if not his group's number.
    pub grenades: Option<u32>,
    /// A second weapon slung besides his own (an anti-tank weapon; docs/15) and its spare
    /// rounds, and the net of the radio set he carries.
    pub second: Option<(&'static str, u32)>,
    pub radio: Option<&'static str>,
}

impl Member {
    pub fn present(&self, flag: &dyn Fn(&str) -> bool) -> bool {
        self.unless.is_none_or(|f| !flag(f)) && self.only.is_none_or(flag)
    }
}

/// A group of men built together: their roster, grenades each, and placement jitter.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub members: Vec<Member>,
    pub grenades: u32,
    /// Sd of the normal jitter of each man's place, per axis, m.
    pub jitter_m: f64,
}

impl Group {
    /// The members present under the scenario's variant flags, in table order.
    pub fn roster(&self, flag: &dyn Fn(&str) -> bool) -> Vec<&Member> { self.members.iter().filter(|m| m.present(flag)).collect() }
}

/// The platoon headquarters: abreast, `behind_m` behind the platoon's centre, the i-th man
/// `first_m + i * step_m` to the left.
#[derive(Clone, Debug, PartialEq)]
pub struct Hq {
    pub behind_m: f64,
    pub first_m: f64,
    pub step_m: f64,
    pub group: Group,
}

/// How far apart the squads stand, centre to centre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spacing {
    Fixed(f64),
    /// The scenario's frontage divided by this.
    FrontageShare(f64),
}

/// The squads of a platoon, side by side, each in its formation.
#[derive(Clone, Debug, PartialEq)]
pub struct Squads {
    pub names: Vec<&'static str>,
    pub echelon: Echelon,
    pub spacing: Spacing,
    pub formation: Formation,
    /// Interval used to place the men in their formation, m.
    pub place_interval_m: f64,
    pub group: Group,
}

/// An organisation table `[unit.<id>]`.
#[derive(Clone, Debug, PartialEq)]
pub struct OrgUnit {
    pub id: &'static str,
    /// Id of its army.
    pub army: &'static str,
    pub name: &'static str,
    pub echelon: Echelon,
    pub source: &'static str,
    pub hq: Hq,
    pub squads: Squads,
}

fn group(t: &'static Table, ctx: &str) -> Result<Group> {
    let mut members = vec![];
    for (i, v) in read::array(t, "members", ctx)?.iter().enumerate() {
        let ctx = format!("{ctx}.members[{i}]");
        let m = v.as_table().ok_or_else(|| Error(format!("{ctx}: expected {{ role, weapon, spare }}")))?;
        read::only(m, &["role", "weapon", "spare", "unless", "only", "grenades", "second", "second_spare", "radio"], &ctx)?;
        let flag = |k: &str| m.get(k).map(|_| read::string(m, k, &ctx)).transpose();
        members.push(Member {
            role: role(read::string(m, "role", &ctx)?, &ctx)?,
            weapon: read::string(m, "weapon", &ctx)?,
            spare: u32::try_from(read::int(m, "spare", &ctx)?).map_err(|_| Error(format!("{ctx}.spare: too large")))?,
            unless: flag("unless")?,
            only: flag("only")?,
            grenades: m.get("grenades").map(|_| read::int(m, "grenades", &ctx).and_then(|g| u32::try_from(g).map_err(|_| Error(format!("{ctx}.grenades: too large"))))).transpose()?,
            second: flag("second")?.map(|w| Ok::<_, Error>((w, m.get("second_spare").map(|_| read::int(m, "second_spare", &ctx)).transpose()?.unwrap_or(0) as u32))).transpose()?,
            radio: flag("radio")?.map(|n| net(n, &format!("{ctx}.radio")).map(|_| n)).transpose()?,
        });
    }
    Ok(Group { members, grenades: u32::try_from(read::int(t, "grenades", ctx)?).map_err(|_| Error(format!("{ctx}.grenades: too large")))?, jitter_m: read::num(t, "jitter_m", ctx)? })
}

/// A radio net's name: "tank" or "infantry" (rb-core `c2::Net`).
pub fn net(s: &str, ctx: &str) -> Result<rb_core::c2::Net> {
    match s { "tank" => Ok(rb_core::c2::Net::Tank), "infantry" => Ok(rb_core::c2::Net::Infantry), _ => Err(Error(format!("{ctx}: unknown radio net {s:?} (tank, infantry)"))) }
}

pub fn unit(pack: &'static Pack, id: &str) -> Result<OrgUnit> {
    let all = pack.table("unit").ok_or_else(|| Error("no [unit] tables".into()))?;
    let (id, _) = all.entries.iter().find(|(k, _)| k == id).ok_or_else(|| Error(format!("no organisation table {id}")))?;
    let ctx = format!("unit.{id}");
    let t = read::table(all, id, "unit")?;
    read::only(t, &["army", "name", "echelon", "source", "hq", "squads"], &ctx)?;
    let army = read::string(t, "army", &ctx)?;
    crate::org::army(pack, army)?;
    let hctx = format!("{ctx}.hq");
    let h = read::table(t, "hq", &ctx)?;
    read::only(h, &["behind_m", "first_m", "step_m", "jitter_m", "grenades", "members"], &hctx)?;
    let sctx = format!("{ctx}.squads");
    let s = read::table(t, "squads", &ctx)?;
    read::only(s, &["names", "echelon", "spacing_m", "frontage_share", "formation", "place_interval_m", "jitter_m", "grenades", "members"], &sctx)?;
    let spacing = match (s.get("spacing_m"), s.get("frontage_share")) {
        (Some(_), None) => Spacing::Fixed(read::num(s, "spacing_m", &sctx)?),
        (None, Some(_)) => Spacing::FrontageShare(read::num(s, "frontage_share", &sctx)?),
        _ => return err(format!("{sctx}: give one of spacing_m and frontage_share")),
    };
    Ok(OrgUnit {
        id, army,
        name: read::string(t, "name", &ctx)?,
        echelon: echelon(read::string(t, "echelon", &ctx)?, &ctx)?,
        source: read::string(t, "source", &ctx)?,
        hq: Hq { behind_m: read::num(h, "behind_m", &hctx)?, first_m: read::num(h, "first_m", &hctx)?, step_m: read::num(h, "step_m", &hctx)?, group: group(h, &hctx)? },
        squads: Squads {
            names: read::array(s, "names", &sctx)?.iter().map(|v| v.as_str().ok_or_else(|| Error(format!("{sctx}.names: expected strings")))).collect::<Result<_>>()?,
            echelon: echelon(read::string(s, "echelon", &sctx)?, &sctx)?,
            spacing,
            formation: formation(read::string(s, "formation", &sctx)?, &sctx)?,
            place_interval_m: read::num(s, "place_interval_m", &sctx)?,
            group: group(s, &sctx)?,
        },
    })
}

/// Ids of the organisation tables of a pack.
pub fn unit_ids(pack: &'static Pack) -> Vec<&'static str> { pack.table("unit").map(|t| t.keys().collect()).unwrap_or_default() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_org() {
        let p = crate::builtin("1944").unwrap();
        let r = roles(p).unwrap();
        assert_eq!(r[Billet::PlatoonLeader as usize].rank, 9);
        assert_eq!(r[Billet::MgAmmo as usize].assistant_to, Some(Billet::MgGunner));
        assert_eq!(r[Billet::Rifleman as usize].rank, 1);
        let s = sides(p).unwrap();
        assert_eq!((s[0].grenade, s[1].smoke), ("Mk II", "Nb.Hgr. 39"));
        for id in unit_ids(p) { unit(p, id).unwrap(); }
        let us = unit(p, "us_platoon").unwrap();
        assert_eq!(us.squads.group.roster(&|_| false).len(), 12);
        assert_eq!(us.squads.group.roster(&|f| f == "no_bar")[4].role, Billet::Rifleman);
        assert_eq!(signals(p, "german").unwrap().whistle_meaning(5), Some(Command::FallBack));
        assert_eq!(signals(p, "us").unwrap().whistle_meaning(5), Some(Command::Rally));
    }
}
