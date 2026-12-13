//! Field engineering in a scenario file (docs/20 §6): `[[minefield]]`, `crossing`, a man's
//! `tools`. A child module of `scenario` (its checks and context).
use super::*;

/// The engineering of a scenario: minefields to lay and the line whose crossing is measured.
#[derive(Clone, Debug, Default)]
pub struct EngDef {
    pub minefields: Vec<MinefieldDef>,
    /// `crossing = { from, to, side, share }`: men of `side` past the line `from`→`to` (far side
    /// its left) are counted (`EngSummary::crossed`), and the time `share` of them first are.
    pub crossing: Option<(V2, V2, u8, f64)>,
}

/// `[[minefield]]`: a strip from `from` to `to`, `depth_m` deep, laid by `side`, `marked` with
/// signs and a fence or not, holding `mines` (type name of the pack's `[[mine]]`, count),
/// scattered at random within it (the setup stream of the run). `known` (default false): the
/// other side's men are told of it in their briefing (a field charted by patrols or air photos).
/// `surface` (default false): laid on top of the ground (a hasty road block), so the mines are
/// seen. `row` (default false): strung at even intervals along the line from `from` to `to` (a
/// necklace, a daisy chain), not scattered in the strip. `lanes`: ways through it made before
/// the scenario starts (docs/20 §15).
#[derive(Clone, Debug)]
pub struct MinefieldDef {
    pub label: String,
    pub a: V2,
    pub b: V2,
    pub depth_m: f64,
    pub side: u8,
    pub marked: bool,
    pub known: bool,
    pub surface: bool,
    pub row: bool,
    pub mines: Vec<(&'static str, u32)>,
    pub lanes: Vec<LaneDef>,
}

/// `lanes = [{ from, to, width_m, cleared, marked }]` in a `[[minefield]]`: a way through it made
/// before t = 0 (a path felt or probed in the night before an attack, a gap the defender keeps
/// for his own men), believed clear by the side that made it (`side`, default every side but
/// the field's) from the start. `cleared` (default true): no live mine is left in it (false: a
/// way only walked and marked, its mines where they were); `marked` (default false): taped, so
/// men of its side who were not told see it as a lane within the tape's range.
#[derive(Clone, Debug)]
pub struct LaneDef { pub a: V2, pub b: V2, pub width_m: f64, pub side: Option<u8>, pub cleared: bool, pub marked: bool }

pub(super) fn parse(c: &Ctx, t: &'static Table) -> EngDef {
    let mut out = EngDef::default();
    for (mc, m) in c.ok(tables(t, "minefield", "scenario")).unwrap_or_default() {
        c.only(m, &["label", "from", "to", "depth_m", "side", "marked", "known", "surface", "row", "mines", "lanes"], &mc);
        let r = (|| {
            let mines = read::array(m, "mines", &mc)?.iter().enumerate().map(|(i, v)| {
                let ctx = format!("{mc}.mines[{i}]");
                let e = v.as_table().ok_or_else(|| Error(format!("{ctx}: {{ type = \"...\", count = N }}")))?;
                read::only(e, &["type", "count"], &ctx)?;
                Ok((read::string(e, "type", &ctx)?, opt_u32(e, "count", &ctx)?.unwrap_or(1)))
            }).collect::<Result<Vec<_>>>()?;
            let lanes = match m.get("lanes") { None => vec![], Some(_) => read::array(m, "lanes", &mc)?.iter().enumerate().map(|(i, v)| {
                let ctx = format!("{mc}.lanes[{i}]");
                let e = v.as_table().ok_or_else(|| Error(format!("{ctx}: {{ from, to, width_m, cleared, marked, side }}")))?;
                read::only(e, &["from", "to", "width_m", "cleared", "marked", "side"], &ctx)?;
                let side = match e.get("side") { None => None, Some(v) => Some(c.side(v, &format!("{ctx}.side"))?) };
                Ok(LaneDef { a: c.point_at(e, "from", &ctx)?, b: c.point_at(e, "to", &ctx)?, width_m: read::num(e, "width_m", &ctx)?, side,
                    cleared: e.get("cleared").map_or(Ok(true), |_| read::opt_bool(e, "cleared", &ctx))?, marked: read::opt_bool(e, "marked", &ctx)? })
            }).collect::<Result<Vec<_>>>()? };
            Ok(MinefieldDef {
                label: opt_str(m, "label", &mc)?.unwrap_or("").to_string(),
                a: c.point_at(m, "from", &mc)?,
                b: c.point_at(m, "to", &mc)?,
                depth_m: read::num(m, "depth_m", &mc)?,
                side: c.side(read::get(m, "side", &mc)?, &format!("{mc}.side"))?,
                marked: read::opt_bool(m, "marked", &mc)?,
                known: read::opt_bool(m, "known", &mc)?,
                surface: read::opt_bool(m, "surface", &mc)?,
                row: read::opt_bool(m, "row", &mc)?,
                mines,
                lanes,
            })
        })();
        if let Some(x) = c.ok(r) { out.minefields.push(x) }
    }
    if let Some(v) = t.get("crossing") {
        let ctx = "crossing";
        let r = (|| {
            let x = v.as_table().ok_or_else(|| Error("crossing: { from, to, side, share }".into()))?;
            read::only(x, &["from", "to", "side", "share"], ctx)?;
            Ok((c.point_at(x, "from", ctx)?, c.point_at(x, "to", ctx)?, c.side(read::get(x, "side", ctx)?, "crossing.side")?, opt_num(x, "share", ctx)?.unwrap_or(0.5)))
        })();
        out.crossing = c.ok(r);
    }
    out
}

/// A man's `tools = { "wire cutters" = 1, "Bangalore torpedo" = 2 }` (names of the pack's
/// `[[tool]]`, checked when the scenario is built).
pub(super) fn tools(t: &'static Table, ctx: &str) -> Result<Vec<(&'static str, u32)>> {
    let Some(v) = t.get("tools") else { return Ok(vec![]) };
    let x = v.as_table().ok_or_else(|| Error(format!("{ctx}.tools: a table of tool name = count")))?;
    x.entries.iter().map(|(k, v)| {
        let n = read::int_of(v, &format!("{ctx}.tools.{k}"))?;
        Ok((k.as_str(), u32::try_from(n).map_err(|_| Error(format!("{ctx}.tools.{k}: too large")))?))
    }).collect()
}
