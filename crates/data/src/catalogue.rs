//! The weapon and throwable catalogue of a pack: `[[weapon]]` and `[[throwable]]` entries
//! (rb-core `WeaponType`, `ThrowableType`), with `[defaults.weapon]`, `[defaults.frag]` and
//! `[defaults.smoke]` giving the unit, grade and source of each field, and shared values.
use crate::read::{self, param};
use crate::{err, Error, Pack, Result, Table, Value};
use rb_core::data::{Aim, Catalogue, Drag, FragSpec, Munition, Param, Strike, ThrowableKind, ThrowableType, WeaponClass, WeaponExtra, WeaponType};
use rb_core::world::SmokeKind;

pub fn weapon_class(s: &str, ctx: &str) -> Result<WeaponClass> {
    use WeaponClass::*;
    Ok(match s { "rifle" => Rifle, "carbine" => Carbine, "smg" => Smg, "lmg" => Lmg, "gpmg" => Gpmg, "pistol" => Pistol, "grenade" => Grenade, "anti_tank" => AntiTank, "cannon" => Cannon, _ => return err(format!("{ctx}: unknown weapon class {s:?}")) })
}

fn entries(pack: &'static Pack, key: &str) -> Result<Vec<&'static Table>> {
    match pack.root.get(key) {
        None => Ok(vec![]),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_table().ok_or_else(|| Error(format!("{key}: expected [[{key}]] tables")))).collect(),
        Some(_) => err(format!("{key}: expected [[{key}]] tables")),
    }
}

fn defaults(pack: &'static Pack, key: &str) -> Option<&'static Table> {
    pack.table("defaults").and_then(|d| d.get(key)).and_then(Value::as_table)
}

/// The optional fields of a weapon entry beyond the cartridge firearm (rb-core `WeaponExtra`):
/// absent fields keep the 1944 behaviour. `drag = "sphere"` takes `ball_diameter_m`; a bayonet
/// takes all four `bayonet_*` fields.
fn extra(t: &'static Table, wd: Option<&'static Table>, p: &dyn Fn(&str) -> Result<Param>, ctx: &str) -> Result<WeaponExtra> {
    // Present in the entry, or with a value in the defaults.
    let given = |k: &str| t.get(k).is_some() || wd.and_then(|d| d.get(k)).and_then(Value::as_table).is_some_and(|x| x.get("value").is_some());
    let opt = |k: &str| -> Result<Option<Param>> { if given(k) { p(k).map(Some) } else { Ok(None) } };
    let drag = match t.get("drag").map(|_| read::string(t, "drag", ctx)).transpose()? {
        None | Some("g1") => { if given("ball_diameter_m") { return err(format!("{ctx}: ball_diameter_m needs drag = \"sphere\"")) } Drag::G1 }
        Some("sphere") => Drag::Sphere { diameter_m: p("ball_diameter_m")?.value },
        // A slow missile: a constant coefficient on the frontal area of `calibre_mm` (docs/49 §2).
        Some("form") => {
            let cd = p("drag_cd")?;
            if cd.unit != "1" || cd.value <= 0.0 { return err(format!("{ctx}.drag_cd: a positive coefficient, unit \"1\"")) }
            let d = opt("calibre_mm")?.ok_or_else(|| Error(format!("{ctx}: drag = \"form\" needs calibre_mm (the frontal diameter)")))?;
            Drag::Form { cd: cd.value, diameter_m: d.value / 1000.0 }
        }
        Some(d) => return err(format!("{ctx}.drag: {d:?} is not g1, sphere or form")),
    };
    if !matches!(drag, Drag::Form { .. }) && t.get("drag_cd").is_some() { return err(format!("{ctx}: drag_cd needs drag = \"form\"")) }
    let aim = match t.get("aim").map(|_| read::string(t, "aim", ctx)).transpose()? {
        None | Some("sight") => Aim::Sight,
        Some("elevation") => Aim::Elevation,
        Some(a) => return err(format!("{ctx}.aim: {a:?} is not sight or elevation")),
    };
    let bayonet = match (opt("bayonet_reach_m")?, opt("bayonet_interval_s")?, opt("bayonet_p_wound")?, opt("bayonet_energy_j")?) {
        (None, None, None, None) => None,
        (Some(reach_m), Some(interval_s), Some(p_wound), Some(energy_j)) => Some(Strike { reach_m, interval_s, p_wound, energy_j }),
        _ => return err(format!("{ctx}: a bayonet needs bayonet_reach_m, bayonet_interval_s, bayonet_p_wound and bayonet_energy_j")),
    };
    Ok(WeaponExtra { drag, muzzle_ahead_m: opt("muzzle_ahead_m")?, smoke_kg: opt("smoke_kg")?, misfire: read::opt_bool(t, "misfire", ctx)?, fouling_per_round: opt("fouling_per_round")?, bayonet,
        barrel_hot_rounds: opt("barrel_hot_rounds")?, barrel_cool_s: opt("barrel_cool_s")?, barrel_change_s: opt("barrel_change_s")?, calibre_mm: opt("calibre_mm")?, aim })
}

/// The catalogue of `pack`. `resolve` looks up model parameters named in the pack
/// (`{ param = "FRAG_RADIUS" }`).
pub fn catalogue(pack: &'static Pack, resolve: &dyn Fn(&str) -> Option<Param>) -> Result<Catalogue> {
    let wd = defaults(pack, "weapon");
    let mut weapons = vec![];
    for t in entries(pack, "weapon")? {
        let name = read::string(t, "name", "weapon")?;
        let ctx = format!("weapon {name:?}");
        read::only(t, &["name", "class", "bullet_kg", "muzzle_v", "bc_g1", "dispersion_mrad", "capacity", "cyclic_rpm", "min_interval_s", "reload_s", "mass_kg", "automatic", "bipod", "report_db", "battle_zero_m", "tracer_ratio", "rounds_per_stoppage", "cartridge_kg",
            "drag", "ball_diameter_m", "muzzle_ahead_m", "smoke_kg", "misfire", "fouling_per_round", "bayonet_reach_m", "bayonet_interval_s", "bayonet_p_wound", "bayonet_energy_j", "barrel_hot_rounds", "barrel_cool_s", "barrel_change_s", "calibre_mm", "drag_cd", "aim"], &ctx)?;
        let p = |k: &str| param(t, k, wd, resolve, &ctx);
        // Stored as rounds per stoppage, used as its inverse (computed as in Rust: 1.0 / x).
        let rps = p("rounds_per_stoppage")?;
        weapons.push(WeaponType {
            name,
            class: weapon_class(read::string(t, "class", &ctx)?, &ctx)?,
            bullet_kg: p("bullet_kg")?,
            muzzle_v: p("muzzle_v")?,
            bc_g1: p("bc_g1")?,
            dispersion_mrad: p("dispersion_mrad")?,
            capacity: u32::try_from(read::int(t, "capacity", &ctx)?).map_err(|_| Error(format!("{ctx}.capacity: too large")))?,
            cyclic_rpm: p("cyclic_rpm")?,
            min_interval_s: p("min_interval_s")?,
            reload_s: p("reload_s")?,
            mass_kg: p("mass_kg")?,
            automatic: read::boolean(t, "automatic", &ctx)?,
            bipod: read::boolean(t, "bipod", &ctx)?,
            report_db: p("report_db")?,
            battle_zero_m: p("battle_zero_m")?,
            tracer_ratio: p("tracer_ratio")?.value,
            stoppage_per_round: Param::new(1.0 / rps.value, "1/round", rps.grade, rps.source),
            cartridge_kg: p("cartridge_kg")?,
            extra: extra(t, wd, &p, &ctx)?,
        });
    }
    let mut throwables = vec![];
    for t in entries(pack, "throwable")? {
        let name = read::string(t, "name", "throwable")?;
        let ctx = format!("throwable {name:?}");
        read::only(t, &["name", "kind", "smoke", "mass_kg", "throw_s", "fuse_s", "max_range_standing_m", "max_range_prone_m", "burst_db", "danger_radius_m", "land_db"], &ctx)?;
        let (kind_name, kind) = match read::string(t, "kind", &ctx)? {
            "frag" => ("frag", ThrowableKind::Frag),
            "smoke" => ("smoke", ThrowableKind::Smoke(match read::string(t, "smoke", &ctx)? {
                "hc" => SmokeKind::Hc,
                "wp" => SmokeKind::Wp,
                "nb39" => SmokeKind::Nb39,
                s => return err(format!("{ctx}.smoke: unknown smoke kind {s:?}")),
            })),
            s => return err(format!("{ctx}.kind: {s:?} is not frag or smoke")),
        };
        let d = defaults(pack, kind_name);
        let p = |k: &str| param(t, k, d, resolve, &ctx);
        throwables.push(ThrowableType {
            name, kind,
            mass_kg: p("mass_kg")?,
            throw_s: p("throw_s")?,
            fuse_s: p("fuse_s")?,
            max_range_standing_m: p("max_range_standing_m")?,
            max_range_prone_m: p("max_range_prone_m")?,
            burst_db: p("burst_db")?,
            danger_radius_m: p("danger_radius_m")?,
            land_db: p("land_db")?,
        });
    }
    let names = |v: Vec<&str>| -> Result<()> {
        for (i, n) in v.iter().enumerate() { if v[..i].contains(n) { return err(format!("catalogue: {n:?} listed twice")) } }
        Ok(())
    };
    names(weapons.iter().map(|w| w.name).collect())?;
    names(throwables.iter().map(|w| w.name).collect())?;
    Ok(Catalogue { weapons, throwables, ..Default::default() })
}

/// The area-fire munitions of `pack`: `[[munition]]` entries (rb-core `Munition`), each with
/// its burst's fragment data as an inline `frag` table of records.
pub fn munitions(pack: &'static Pack, resolve: &dyn Fn(&str) -> Option<Param>) -> Result<Vec<Munition>> {
    let mut out: Vec<Munition> = vec![];
    for t in entries(pack, "munition")? {
        let name = read::string(t, "name", "munition")?;
        let ctx = format!("munition {name:?}");
        read::only(t, &["name", "mass_kg", "burst_db", "wire_gap_m", "frag", "filler_kg", "smoke"], &ctx)?;
        let p = |k: &str| param(t, k, None, resolve, &ctx);
        let f = read::table(t, "frag", &ctx)?;
        let fctx = format!("{ctx}.frag");
        read::only(f, &["count", "mass_median_kg", "mass_logsd", "v0_mps", "decay_m", "e_max_j", "burst_height_m", "radius_m"], &fctx)?;
        let q = |k: &str| param(f, k, None, resolve, &fctx);
        if out.iter().any(|m| m.name == name) { return err(format!("{ctx}: listed twice")) }
        // A smoke round: `smoke = { kind = "wp" | "hc" | "nb39", grenades = PARAM }`.
        let smoke = match t.get("smoke") {
            None => None,
            Some(_) => {
                let st = read::table(t, "smoke", &ctx)?;
                let sctx = format!("{ctx}.smoke");
                read::only(st, &["kind", "grenades"], &sctx)?;
                let kind = match read::string(st, "kind", &sctx)? {
                    "hc" => SmokeKind::Hc, "wp" => SmokeKind::Wp, "nb39" => SmokeKind::Nb39,
                    k => return err(format!("{sctx}.kind: {k:?}: hc, wp or nb39")),
                };
                Some(rb_core::data::ShellSmoke { kind, grenades: param(st, "grenades", None, resolve, &sctx)? })
            }
        };
        out.push(Munition {
            smoke,
            name,
            mass_kg: p("mass_kg")?,
            burst_db: p("burst_db")?,
            wire_gap_m: p("wire_gap_m")?,
            filler_kg: if t.get("filler_kg").is_some() { read::num(t, "filler_kg", &ctx)? } else { 0.0 },
            frag: FragSpec { count: q("count")?, mass_median_kg: q("mass_median_kg")?, mass_logsd: q("mass_logsd")?, v0_mps: q("v0_mps")?, decay_m: q("decay_m")?, e_max_j: q("e_max_j")?, burst_height_m: q("burst_height_m")?, radius_m: q("radius_m")? },
        });
    }
    Ok(out)
}
