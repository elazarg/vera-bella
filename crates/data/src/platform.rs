//! Vehicle types and rounds of a pack (`[[platform]]`, `[[round]]`; rb-core `platform`,
//! docs/14-platforms.md). Each entry carries one grade and source for all its numbers
//! (`grade`, `source`; default grade T "placeholder"), since the values of a vehicle come from
//! one data sheet. Points are `[x, y, z]` in the frame of the part (x forward, y left, z up).
use crate::read;
use crate::{err, Error, Pack, Result, Table, Value};
use rb_core::data::{Catalogue, FragSpec, Grade, Param};
use rb_core::platform::*;
use rb_core::terrain::Material;
use rb_core::V3;

fn entries(pack: &'static Pack, key: &str) -> Result<Vec<&'static Table>> {
    match pack.root.get(key) {
        None => Ok(vec![]),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_table().ok_or_else(|| Error(format!("{key}: expected [[{key}]] tables")))).collect(),
        Some(_) => err(format!("{key}: expected [[{key}]] tables")),
    }
}

struct Prov { grade: Grade, source: &'static str }
impl Prov {
    fn of(t: &'static Table, ctx: &str) -> Result<Prov> {
        let grade = match t.get("grade") { Some(_) => read::grade(read::string(t, "grade", ctx)?, ctx)?, None => Grade::T };
        let source = match t.get("source") { Some(_) => read::string(t, "source", ctx)?, None => "placeholder (no source yet)" };
        Ok(Prov { grade, source })
    }
    fn p(&self, t: &Table, key: &str, unit: &'static str, ctx: &str) -> Result<Param> { Ok(Param::new(read::num(t, key, ctx)?, unit, self.grade, self.source)) }
    fn opt(&self, t: &Table, key: &str, unit: &'static str, dflt: f64, ctx: &str) -> Result<Param> {
        Ok(Param::new(if t.get(key).is_some() { read::num(t, key, ctx)? } else { dflt }, unit, self.grade, self.source))
    }
}

/// An optional positive number of a table under the entry's grade and source.
fn opt_pos(pv: &Prov, t: &Table, key: &str, unit: &'static str, ctx: &str) -> Result<Option<Param>> {
    if t.get(key).is_none() { return Ok(None) }
    let p = pv.p(t, key, unit, ctx)?;
    if !(p.v() > 0.0) { return err(format!("{ctx}.{key}: > 0")) }
    Ok(Some(p))
}

fn v3(v: &Value, ctx: &str) -> Result<V3> {
    let a = v.as_array().ok_or_else(|| Error(format!("{ctx}: expected [x, y, z]")))?;
    if a.len() != 3 { return err(format!("{ctx}: expected [x, y, z]")) }
    Ok(V3::new(read::num_of(&a[0], ctx)?, read::num_of(&a[1], ctx)?, read::num_of(&a[2], ctx)?))
}
fn sub<'t>(t: &'t Table, key: &str, ctx: &str) -> Result<&'t Table> { read::table(t, key, ctx) }
fn list<'t>(t: &'t Table, key: &str, ctx: &str) -> Result<Vec<&'t Table>> {
    match t.get(key) {
        None => Ok(vec![]),
        Some(v) => v.as_array().ok_or_else(|| Error(format!("{ctx}.{key}: expected an array of tables")))?.iter().map(|x| x.as_table().ok_or_else(|| Error(format!("{ctx}.{key}: expected an array of tables")))).collect(),
    }
}
fn part(s: &str, ctx: &str) -> Result<Part> { match s { "hull" => Ok(Part::Hull), "turret" => Ok(Part::Turret), _ => err(format!("{ctx}: part {s:?}: hull or turret")) } }
fn material(s: &str, ctx: &str) -> Result<Material> {
    Ok(match s { "stone" => Material::Stone, "brick" => Material::Brick, "earth" => Material::Earth, "timber" => Material::Timber, "hedge" => Material::Hedge, _ => return err(format!("{ctx}: material {s:?}")) })
}

/// Read `[[round]]` and `[[platform]]` entries into the catalogue (after its weapons: rounds
/// may name the weapon that fires them).
pub fn load(pack: &'static Pack, cat: &mut Catalogue) -> Result<()> {
    for t in entries(pack, "round")? {
        let name = read::string(t, "name", "round")?;
        let ctx = format!("round {name:?}");
        read::only(t, &["name", "kind", "calibre_mm", "mass_kg", "muzzle_v", "bc_g1", "pen_mm", "pen_ref_deg", "obliquity_exp", "obliquity_exp_high", "ricochet_deg", "filler_kg", "frag", "report_db", "weapon", "guidance", "grade", "source"], &ctx)?;
        let pv = Prov::of(t, &ctx)?;
        let kind = RoundKind::from_name(read::string(t, "kind", &ctx)?).ok_or_else(|| Error(format!("{ctx}.kind: ap, apcr, heat, he or bullet")))?;
        let mut pen = vec![];
        if let Some(v) = t.get("pen_mm") {
            for (i, e) in v.as_array().ok_or_else(|| Error(format!("{ctx}.pen_mm: expected [[range_m, mm], ...]")))?.iter().enumerate() {
                let (r, mm) = read::pair(e, &format!("{ctx}.pen_mm[{i}]"))?;
                if pen.last().is_some_and(|l: &(f64, f64)| l.0 >= r) { return err(format!("{ctx}.pen_mm: ranges must increase")) }
                pen.push((r, mm));
            }
        }
        let weapon = match t.get("weapon") { Some(_) => { let w = read::string(t, "weapon", &ctx)?; Some(cat.find(w).ok_or_else(|| Error(format!("{ctx}.weapon: {w:?} is not in the catalogue")))?) } None => None };
        let frag = match t.get("frag") {
            None => None,
            Some(_) => {
                let f = sub(t, "frag", &ctx)?;
                let fc = format!("{ctx}.frag");
                read::only(f, &["count", "mass_median_kg", "mass_logsd", "v0_mps", "decay_m", "e_max_j", "burst_height_m", "radius_m"], &fc)?;
                Some(FragSpec { count: pv.p(f, "count", "fragments", &fc)?, mass_median_kg: pv.p(f, "mass_median_kg", "kg", &fc)?, mass_logsd: pv.p(f, "mass_logsd", "ln", &fc)?, v0_mps: pv.p(f, "v0_mps", "m/s", &fc)?,
                    decay_m: pv.p(f, "decay_m", "m", &fc)?, e_max_j: pv.p(f, "e_max_j", "J", &fc)?, burst_height_m: pv.p(f, "burst_height_m", "m", &fc)?, radius_m: pv.p(f, "radius_m", "m", &fc)? })
            }
        };
        // A guided missile (docs/66): `guidance = { kind, min_m, max_m, sd_settled_m, sd_gather_m,
        // settle_s, response_s, lead_s }`, each number a `{ value, unit, grade, source }` record.
        let guidance = match t.get("guidance") {
            None => None,
            Some(_) => {
                let g = sub(t, "guidance", &ctx)?;
                let gc = format!("{ctx}.guidance");
                read::only(g, &["kind", "min_m", "max_m", "sd_settled_m", "sd_gather_m", "settle_s", "response_s", "lead_s"], &gc)?;
                let kind = GuidanceKind::from_name(read::string(g, "kind", &gc)?).ok_or_else(|| Error(format!("{gc}.kind: mclos or saclos")))?;
                let p = |k: &str| read::param(g, k, None, &|_| None, &gc);
                let gd = Guidance { kind, min_m: p("min_m")?, max_m: p("max_m")?, sd_settled_m: p("sd_settled_m")?, sd_gather_m: p("sd_gather_m")?, settle_s: p("settle_s")?, response_s: p("response_s")?, lead_s: p("lead_s")? };
                if !(gd.min_m.v() >= 0.0 && gd.max_m.v() > gd.min_m.v() && gd.sd_settled_m.v() >= 0.0 && gd.sd_gather_m.v() >= 0.0 && gd.settle_s.v() > 0.0 && gd.response_s.v() > 0.0 && gd.lead_s.v() > 0.0) {
                    return err(format!("{gc}: 0 <= min_m < max_m; sd_settled_m, sd_gather_m >= 0; settle_s, response_s, lead_s > 0"))
                }
                Some(gd)
            }
        };
        if cat.rounds.iter().any(|r| r.name == name) { return err(format!("{ctx}: listed twice")) }
        cat.rounds.push(RoundType {
            name, kind,
            calibre_mm: read::num(t, "calibre_mm", &ctx)?,
            mass_kg: pv.p(t, "mass_kg", "kg", &ctx)?,
            muzzle_v: pv.p(t, "muzzle_v", "m/s", &ctx)?,
            bc_g1: pv.p(t, "bc_g1", "lb/in2", &ctx)?,
            pen_mm: pen,
            pen_ref_deg: if t.get("pen_ref_deg").is_some() { read::num(t, "pen_ref_deg", &ctx)? } else { 0.0 },
            obliquity_exp: if t.get("obliquity_exp").is_some() { read::num(t, "obliquity_exp", &ctx)? } else { 1.0 },
            obliquity_exp_high: if t.get("obliquity_exp_high").is_some() { read::num(t, "obliquity_exp_high", &ctx)? } else { 1.4 },
            ricochet_deg: if t.get("ricochet_deg").is_some() { read::num(t, "ricochet_deg", &ctx)? } else { 65.0 },
            filler_kg: if t.get("filler_kg").is_some() { read::num(t, "filler_kg", &ctx)? } else { 0.0 },
            frag,
            report_db: pv.opt(t, "report_db", "dB SPL @1m", 175.0, &ctx)?,
            weapon,
            guidance,
        });
    }
    for t in entries(pack, "platform")? {
        let name = read::string(t, "name", "platform")?;
        let ctx = format!("platform {name:?}");
        read::only(t, &["name", "class", "hull", "turret", "mobility", "plates", "components", "slots", "mounts", "gun", "gunnery", "ranging", "ammo_fire", "night", "grade", "source"], &ctx)?;
        let pv = Prov::of(t, &ctx)?;
        let class = PlatformClass::from_name(read::string(t, "class", &ctx)?).ok_or_else(|| Error(format!("{ctx}.class: tank, assault_gun, tank_destroyer, half_track, truck or gun")))?;
        let h = sub(t, "hull", &ctx)?;
        let hc = format!("{ctx}.hull");
        read::only(h, &["length_m", "width_m", "height_m", "clearance_m"], &hc)?;
        let hull = HullBox { length_m: read::num(h, "length_m", &hc)?, width_m: read::num(h, "width_m", &hc)?, height_m: read::num(h, "height_m", &hc)?, clearance_m: read::num(h, "clearance_m", &hc)? };
        let turret = match t.get("turret") {
            None => None,
            Some(_) => {
                let u = sub(t, "turret", &ctx)?;
                let uc = format!("{ctx}.turret");
                read::only(u, &["length_m", "width_m", "height_m", "ring_x_m"], &uc)?;
                Some(TurretBox { length_m: read::num(u, "length_m", &uc)?, width_m: read::num(u, "width_m", &uc)?, height_m: read::num(u, "height_m", &uc)?, ring_x_m: read::num(u, "ring_x_m", &uc)? })
            }
        };
        let m = sub(t, "mobility", &ctx)?;
        let mc = format!("{ctx}.mobility");
        read::only(m, &["road_mps", "cross_mps", "reverse_mps", "turn_deg_s", "turret_deg_s", "max_slope_deg", "accel_mps2", "mass_t", "moving_db", "idle_db", "breach", "fell_m", "push_wall_m2", "fuel", "trench_m", "step_m", "mtbf_km", "wire_lane_m", "track_gauge_m"], &mc)?;
        let mut breach = vec![];
        if let Some(b) = m.get("breach") {
            let b = b.as_table().ok_or_else(|| Error(format!("{mc}.breach: a table of material = seconds")))?;
            for (k, v) in &b.entries { breach.push((material(k, &mc)?, read::num_of(v, &format!("{mc}.breach.{k}"))?)); }
        }
        let deg = |k: &str, unit: &'static str| -> Result<Param> { let x = pv.p(m, k, unit, &mc)?; Ok(Param::new(x.value.to_radians(), unit, x.grade, x.source)) };
        let mobility = Mobility {
            road_mps: pv.p(m, "road_mps", "m/s", &mc)?, cross_mps: pv.p(m, "cross_mps", "m/s", &mc)?, reverse_mps: pv.p(m, "reverse_mps", "m/s", &mc)?,
            turn_rad_s: deg("turn_deg_s", "rad/s")?, turret_rad_s: deg("turret_deg_s", "rad/s")?, max_slope: deg("max_slope_deg", "rad")?,
            accel_mps2: pv.p(m, "accel_mps2", "m/s2", &mc)?, mass_t: pv.p(m, "mass_t", "t", &mc)?, breach,
            moving_db: pv.p(m, "moving_db", "dB SPL @1m", &mc)?, idle_db: pv.p(m, "idle_db", "dB SPL @1m", &mc)?,
            // Largest trunk pushed over: given, else 0.2 m at 30 t, as the square root of the
            // mass (grade D: "a medium tank knocks down trees up to 8 in.", docs/14 §11).
            fell_m: if m.get("fell_m").is_some() { pv.p(m, "fell_m", "m", &mc)? } else {
                let mt = read::num(m, "mass_t", &mc)?;
                Param::new(0.2 * (mt / 30.0).max(0.0).sqrt(), "m", Grade::D, "0.2 m at 30 t, as sqrt(mass) (docs/14 §11)")
            },
            push_wall_m2: if m.get("push_wall_m2").is_some() { read::num(m, "push_wall_m2", &mc)? } else { 0.0 },
            fuel: match m.get("fuel") {
                None => None,
                Some(_) => {
                    let f = sub(m, "fuel", &mc)?;
                    let fc = format!("{mc}.fuel");
                    read::only(f, &["capacity_l", "road_l_km", "cross_l_km", "idle_l_h"], &fc)?;
                    let spec = FuelSpec { capacity_l: pv.p(f, "capacity_l", "L", &fc)?, road_l_km: pv.p(f, "road_l_km", "L/km", &fc)?, cross_l_km: pv.p(f, "cross_l_km", "L/km", &fc)?, idle_l_h: pv.p(f, "idle_l_h", "L/h", &fc)? };
                    if spec.capacity_l.v() <= 0.0 || spec.road_l_km.v() < 0.0 || spec.cross_l_km.v() < 0.0 || spec.idle_l_h.v() < 0.0 { return Err(Error(format!("{fc}: capacity > 0 and rates >= 0"))) }
                    Some(spec)
                }
            },
            // Gap crossing, step, breakdown and wire (docs/33 §8): each absent = as before.
            trench_m: opt_pos(&pv, m, "trench_m", "m", &mc)?, step_m: opt_pos(&pv, m, "step_m", "m", &mc)?,
            mtbf_km: opt_pos(&pv, m, "mtbf_km", "km", &mc)?, wire_lane_m: opt_pos(&pv, m, "wire_lane_m", "m", &mc)?,
            track_gauge_m: opt_pos(&pv, m, "track_gauge_m", "m", &mc)?,
        };
        let mut plates = vec![];
        for (i, p) in list(t, "plates", &ctx)?.into_iter().enumerate() {
            let pc = format!("{ctx}.plates[{i}]");
            read::only(p, &["part", "face", "mm", "slope_deg", "quality", "z"], &pc)?;
            let face = Face::from_name(read::string(p, "face", &pc)?).ok_or_else(|| Error(format!("{pc}.face: front, side, rear, top or bottom")))?;
            plates.push(Plate { part: part(read::string(p, "part", &pc)?, &pc)?, face, thickness_mm: pv.p(p, "mm", "mm", &pc)?, slope_deg: if p.get("slope_deg").is_some() { read::num(p, "slope_deg", &pc)? } else { 0.0 },
                quality: if p.get("quality").is_some() { read::num(p, "quality", &pc)? } else { 1.0 },
                z_range: match p.get("z") { Some(v) => Some(read::pair(v, &format!("{pc}.z"))?), None => None } });
        }
        let mut components = vec![];
        for (i, c) in list(t, "components", &ctx)?.into_iter().enumerate() {
            let cc = format!("{ctx}.components[{i}]");
            read::only(c, &["name", "kind", "part", "at", "radius_m", "external", "p_kill", "p_fire"], &cc)?;
            let kind = ComponentKind::from_name(read::string(c, "kind", &cc)?).ok_or_else(|| Error(format!("{cc}.kind: unknown component kind")))?;
            components.push(ComponentType { name: read::string(c, "name", &cc)?, kind, part: part(read::string(c, "part", &cc)?, &cc)?, at: v3(read::get(c, "at", &cc)?, &format!("{cc}.at"))?,
                radius_m: read::num(c, "radius_m", &cc)?, external: read::opt_bool(c, "external", &cc)?, p_kill: pv.p(c, "p_kill", "probability", &cc)?, p_fire: pv.opt(c, "p_fire", "probability", 0.0, &cc)? });
        }
        let mut slots = vec![];
        let mut names: Vec<Option<&str>> = vec![];
        for (i, s) in list(t, "slots", &ctx)?.into_iter().enumerate() {
            let sc = format!("{ctx}.slots[{i}]");
            read::only(s, &["role", "name", "part", "seat", "eye", "hatch", "eye_open_z", "exit_s", "ports"], &sc)?;
            // A seat's own name (docs/33 §8), for two men of one job: a mount's operator or
            // loader names it.
            let sname = match s.get("name") { Some(_) => Some(read::string(s, "name", &sc)?), None => None };
            if sname.is_some_and(|n| SlotRole::from_name(n).is_some() || names.iter().any(|x: &Option<&str>| *x == Some(n))) { return err(format!("{sc}.name: {:?} is a role or another seat's name", sname.unwrap())) }
            names.push(sname);
            let role = SlotRole::from_name(read::string(s, "role", &sc)?).ok_or_else(|| Error(format!("{sc}.role: commander, gunner, loader, driver, bow_gunner or passenger")))?;
            let mut ports = vec![];
            if let Some(v) = s.get("ports") {
                for (j, e) in v.as_array().ok_or_else(|| Error(format!("{sc}.ports: [[az_deg, half_width_deg, magnification], ...]")))?.iter().enumerate() {
                    let pc = format!("{sc}.ports[{j}]");
                    let a = e.as_array().filter(|a| a.len() == 3 || a.len() == 4).ok_or_else(|| Error(format!("{pc}: [az_deg, half_width_deg, magnification] or [.., \"sight\"] (docs/37 §8.4)")))?;
                    let sight = match a.get(3) { Some(x) => x.as_str().ok_or_else(|| Error(format!("{pc}: the fourth element is a sight's name (rb-senses optics::SENSORS)")))?, None => "" };
                    ports.push(ViewPort { az: read::num_of(&a[0], &pc)?.to_radians(), half_width: read::num_of(&a[1], &pc)?.to_radians(), mag: read::num_of(&a[2], &pc)?, sight });
                }
            }
            slots.push(SlotType { role, part: part(read::string(s, "part", &sc)?, &sc)?, seat: v3(read::get(s, "seat", &sc)?, &format!("{sc}.seat"))?, eye: v3(read::get(s, "eye", &sc)?, &format!("{sc}.eye"))?,
                hatch: read::opt_bool(s, "hatch", &sc)?, eye_open_z: if s.get("eye_open_z").is_some() { read::num(s, "eye_open_z", &sc)? } else { 0.0 }, ports, exit_s: pv.opt(s, "exit_s", "s", 6.0, &sc)? });
        }
        // A seat by its name, else the first seat of a role.
        let slot_ix = |s: &str, c: &str| -> Result<usize> {
            if let Some(k) = names.iter().position(|x| *x == Some(s)) { return Ok(k) }
            let r = SlotRole::from_name(s).ok_or_else(|| Error(format!("{c}: no seat named {s:?} and no role {s:?}")))?; slots.iter().position(|x| x.role == r).ok_or_else(|| Error(format!("{c}: no {s} slot")))
        };
        let mut mounts = vec![];
        for (i, mt) in list(t, "mounts", &ctx)?.into_iter().enumerate() {
            let mc = format!("{ctx}.mounts[{i}]");
            read::only(mt, &["name", "part", "at", "arc_deg", "operator", "loader", "gun", "mg", "dispersion_mrad", "head_out", "elev_deg", "arc_az_deg"], &mc)?;
            let armament = match (mt.get("gun"), mt.get("mg")) {
                (Some(_), None) => {
                    let g = sub(mt, "gun", &mc)?;
                    let gc = format!("{mc}.gun");
                    read::only(g, &["rounds", "load_s", "lay_s"], &gc)?;
                    let mut rounds = vec![];
                    for (j, e) in read::array(g, "rounds", &gc)?.iter().enumerate() {
                        let rc = format!("{gc}.rounds[{j}]");
                        let a = e.as_array().filter(|a| a.len() == 2).ok_or_else(|| Error(format!("{rc}: [round name, count]")))?;
                        let rn = a[0].as_str().ok_or_else(|| Error(format!("{rc}: [round name, count]")))?;
                        let id = cat.find_round(rn).ok_or_else(|| Error(format!("{rc}: no round {rn:?}")))?;
                        rounds.push((id, read::int_of(&a[1], &rc)? as u32));
                    }
                    Armament::Gun { rounds, load_s: pv.p(g, "load_s", "s", &gc)?, lay_s: pv.p(g, "lay_s", "s", &gc)? }
                }
                (None, Some(_)) => {
                    let g = sub(mt, "mg", &mc)?;
                    let gc = format!("{mc}.mg");
                    read::only(g, &["weapon", "rounds"], &gc)?;
                    let w = read::string(g, "weapon", &gc)?;
                    Armament::Mg { weapon: cat.find(w).ok_or_else(|| Error(format!("{gc}.weapon: {w:?} is not in the catalogue")))?, rounds: read::int(g, "rounds", &gc)? as u32 }
                }
                _ => return err(format!("{mc}: one of gun or mg")),
            };
            mounts.push(MountType {
                name: read::string(mt, "name", &mc)?, part: part(read::string(mt, "part", &mc)?, &mc)?, at: v3(read::get(mt, "at", &mc)?, &format!("{mc}.at"))?,
                arc_half: if mt.get("arc_deg").is_some() { read::num(mt, "arc_deg", &mc)?.to_radians() } else { std::f64::consts::PI },
                // The arc's centre, degrees left of the bow (a sponson's beam: 90 port, -90
                // starboard); absent, the bow (docs/33 §8).
                arc_az: match mt.get("arc_az_deg") {
                    None => 0.0,
                    Some(_) => { let a = read::num(mt, "arc_az_deg", &mc)?; if !(-180.0..=180.0).contains(&a) || read::string(mt, "part", &mc)? != "hull" { return err(format!("{mc}.arc_az_deg: -180..180, a hull mount")) } a.to_radians() }
                },
                operator: slot_ix(read::string(mt, "operator", &mc)?, &mc)?,
                loader: match mt.get("loader") { Some(_) => Some(slot_ix(read::string(mt, "loader", &mc)?, &mc)?), None => None },
                armament, dispersion_mrad: pv.opt(mt, "dispersion_mrad", "mrad", 0.5, &mc)?, head_out: read::opt_bool(mt, "head_out", &mc)?,
                // `elev_deg = [depression, elevation]` from the hull, degrees (docs/24 §7).
                elev: match mt.get("elev_deg") {
                    None => None,
                    Some(_) => {
                        let a = read::array(mt, "elev_deg", &mc)?;
                        let lo = a.first().map(|v| read::num_of(v, &mc)).transpose()?; let hi = a.get(1).map(|v| read::num_of(v, &mc)).transpose()?;
                        match (lo, hi, a.len()) { (Some(lo), Some(hi), 2) if lo < 0.0 && hi > 0.0 && hi <= 90.0 && lo >= -45.0 => Some((lo.to_radians(), hi.to_radians())), _ => return err(format!("{mc}.elev_deg: [depression < 0, elevation > 0], degrees")) }
                    }
                },
            });
        }
        if turret.is_none() && (slots.iter().any(|s| s.part == Part::Turret) || mounts.iter().any(|m| m.part == Part::Turret)) { return err(format!("{ctx}: turret parts without a turret")) }
        if cat.platforms.iter().any(|p| p.name == name) { return err(format!("{ctx}: listed twice")) }
        // A towed gun served by a detachment on foot (docs/21): `gun = { ... }`.
        let gun = match t.get("gun") {
            None => None,
            Some(_) => {
                let g = sub(t, "gun", &ctx)?;
                let gc = format!("{ctx}.gun");
                read::only(g, &["crew_full", "min_men", "emplace_s", "limber_s", "shift_deg_s", "dug_sink_m", "conceal_open", "conceal_dug", "conceal_camo", "blast_mult", "blast_s", "open_fire_m", "effective_m"], &gc)?;
                let sh = pv.p(g, "shift_deg_s", "rad/s", &gc)?;
                let spec = GunSpec {
                    crew_full: read::int(g, "crew_full", &gc)? as u32, min_men: read::int(g, "min_men", &gc)? as u32,
                    emplace_s: pv.p(g, "emplace_s", "s", &gc)?, limber_s: pv.p(g, "limber_s", "s", &gc)?,
                    shift_rad_s: Param::new(sh.value.to_radians(), "rad/s", sh.grade, sh.source),
                    dug_sink_m: pv.p(g, "dug_sink_m", "m", &gc)?, conceal_open: pv.p(g, "conceal_open", "1", &gc)?, conceal_dug: pv.p(g, "conceal_dug", "1", &gc)?,
                    conceal_camo: pv.p(g, "conceal_camo", "1", &gc)?, blast_mult: pv.p(g, "blast_mult", "1", &gc)?, blast_s: pv.p(g, "blast_s", "s", &gc)?,
                    open_fire_m: pv.p(g, "open_fire_m", "m", &gc)?, effective_m: pv.p(g, "effective_m", "m", &gc)?,
                };
                if class != PlatformClass::Gun { return err(format!("{gc}: only a platform of class gun is served on foot")) }
                if spec.min_men == 0 || spec.min_men > spec.crew_full || spec.crew_full as usize > slots.len() { return err(format!("{gc}: 0 < min_men <= crew_full <= posts (slots)")) }
                if mounts.is_empty() { return err(format!("{gc}: a served gun needs a mount")) }
                Some(spec)
            }
        };
        // Night devices (docs/24 §4): `night = { viewer_mag, searchlight_m, beam_half_deg }`.
        let night = match t.get("night") {
            None => None,
            Some(_) => {
                let f = sub(t, "night", &ctx)?;
                let nc = format!("{ctx}.night");
                read::only(f, &["viewer_mag", "searchlight_m", "beam_half_deg"], &nc)?;
                Some(NightKit { viewer_mag: pv.p(f, "viewer_mag", "x", &nc)?, searchlight_m: pv.opt(f, "searchlight_m", "m", 0.0, &nc)?,
                    beam_half_rad: if f.get("beam_half_deg").is_some() { read::num(f, "beam_half_deg", &nc)?.to_radians() } else { 0.05 } })
            }
        };
        // Gun laying and ammunition fires (docs/12 §7a): `gunnery = { range_err_sd, bracket_keep,
        // lead_err, lay_start_mrad, lay_settled_mrad, moving_mult, grade, source }`,
        // `ammo_fire = { explode_p, cook_off_s, grade, source }`; absent, the 1944 figures.
        let gunnery = match t.get("gunnery") {
            None => Gunnery::default(),
            Some(_) => {
                let f = sub(t, "gunnery", &ctx)?;
                let gc = format!("{ctx}.gunnery");
                read::only(f, &["range_err_sd", "bracket_keep", "lead_err", "lay_start_mrad", "lay_settled_mrad", "moving_mult", "skill_ref_months", "skill_exp", "eye_floor", "grade", "source"], &gc)?;
                let gp = Prov::of(f, &gc)?;
                let g = Gunnery { range_err_sd: gp.p(f, "range_err_sd", "fraction of range", &gc)?, bracket_keep: gp.p(f, "bracket_keep", "1", &gc)?, lead_err: gp.p(f, "lead_err", "fraction of lead", &gc)?,
                    lay_start_mrad: gp.p(f, "lay_start_mrad", "mrad", &gc)?, lay_settled_mrad: gp.p(f, "lay_settled_mrad", "mrad", &gc)?, moving_mult: gp.p(f, "moving_mult", "1", &gc)?,
                    skill_ref_months: if f.get("skill_ref_months").is_some() { read::num(f, "skill_ref_months", &gc)? } else { 8.0 }, skill_exp: gp.opt(f, "skill_exp", "1", 0.0, &gc)?,
                    eye_floor: gp.opt(f, "eye_floor", "fraction of range", 0.0, &gc)?, ranging: None };
                if g.range_err_sd.v() < 0.0 || !(0.0..=1.0).contains(&g.bracket_keep.v()) || g.lead_err.v() < 0.0 || g.lay_settled_mrad.v() < 0.0 || g.lay_start_mrad.v() < g.lay_settled_mrad.v() || g.moving_mult.v() < 1.0 || g.skill_ref_months <= 0.0 || g.skill_exp.v() < 0.0 {
                    return err(format!("{gc}: range_err_sd, lead_err >= 0; bracket_keep in 0..1; lay_start_mrad >= lay_settled_mrad >= 0; moving_mult >= 1; skill_ref_months > 0; skill_exp >= 0"))
                }
                g
            }
        };
        // Its ranging instrument (docs/42 §8; docs/65 §65.18.1): `ranging = { means, sd_1km_m,
        // exp, frac_floor, max_m, grade, source }` (rb-core `Ranging`); absent, the eye alone.
        let mut gunnery = gunnery;
        if t.get("ranging").is_some() {
            let f = sub(t, "ranging", &ctx)?;
            let rc = format!("{ctx}.ranging");
            read::only(f, &["means", "sd_1km_m", "exp", "frac_floor", "max_m", "grade", "source"], &rc)?;
            let rp = Prov::of(f, &rc)?;
            let means = read::string(f, "means", &rc)?;
            if !["stadia", "ranging_mg", "optical", "laser"].contains(&means) { return err(format!("{rc}.means: stadia | ranging_mg | optical | laser")) }
            let r = rb_core::platform::Ranging { means, sd_1km_m: rp.p(f, "sd_1km_m", "m", &rc)?, exp: rp.p(f, "exp", "1", &rc)?,
                frac_floor: rp.opt(f, "frac_floor", "fraction of range", 0.0, &rc)?, max_m: rp.opt(f, "max_m", "m", f64::INFINITY, &rc)? };
            if r.sd_1km_m.v() < 0.0 || r.exp.v() < 0.0 || r.frac_floor.v() < 0.0 || r.max_m.v() <= 0.0 { return err(format!("{rc}: sd_1km_m, exp, frac_floor >= 0; max_m > 0")) }
            gunnery.ranging = Some(r);
        }
        let ammo_fire = match t.get("ammo_fire") {
            None => AmmoFire::default(),
            Some(_) => {
                let f = sub(t, "ammo_fire", &ctx)?;
                let ac = format!("{ctx}.ammo_fire");
                read::only(f, &["explode_p", "cook_off_s", "grade", "source"], &ac)?;
                let ap = Prov::of(f, &ac)?;
                let a = AmmoFire { explode_p: ap.p(f, "explode_p", "probability", &ac)?, cook_off_s: ap.p(f, "cook_off_s", "s", &ac)? };
                if !(0.0..=1.0).contains(&a.explode_p.v()) || a.cook_off_s.v() <= 0.0 { return err(format!("{ac}: explode_p in 0..1, cook_off_s > 0")) }
                a
            }
        };
        cat.platforms.push(PlatformType { name, class, hull, turret, plates, components, slots, mounts, mobility, placeholder: pv.grade == Grade::T, gun, gunnery, ammo_fire, night });
    }
    Ok(())
}
