//! The weapon and throwable catalogue of a pack: `[[weapon]]` and `[[throwable]]` entries
//! (rb-core `WeaponType`, `ThrowableType`), with `[defaults.weapon]`, `[defaults.frag]` and
//! `[defaults.smoke]` giving the unit, grade and source of each field, and shared values.
use crate::read::{self, param};
use crate::{err, Error, Pack, Result, Table, Value};
use rb_core::data::{Catalogue, Param, ThrowableKind, ThrowableType, WeaponClass, WeaponType};
use rb_core::world::SmokeKind;

pub fn weapon_class(s: &str, ctx: &str) -> Result<WeaponClass> {
    use WeaponClass::*;
    Ok(match s { "rifle" => Rifle, "carbine" => Carbine, "smg" => Smg, "lmg" => Lmg, "gpmg" => Gpmg, "pistol" => Pistol, "grenade" => Grenade, _ => return err(format!("{ctx}: unknown weapon class {s:?}")) })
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

/// The catalogue of `pack`. `resolve` looks up model parameters named in the pack
/// (`{ param = "FRAG_RADIUS" }`).
pub fn catalogue(pack: &'static Pack, resolve: &dyn Fn(&str) -> Option<Param>) -> Result<Catalogue> {
    let wd = defaults(pack, "weapon");
    let mut weapons = vec![];
    for t in entries(pack, "weapon")? {
        let name = read::string(t, "name", "weapon")?;
        let ctx = format!("weapon {name:?}");
        read::only(t, &["name", "class", "bullet_kg", "muzzle_v", "bc_g1", "dispersion_mrad", "capacity", "cyclic_rpm", "min_interval_s", "reload_s", "mass_kg", "automatic", "bipod", "report_db", "battle_zero_m", "tracer_ratio", "rounds_per_stoppage", "cartridge_kg"], &ctx)?;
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
    Ok(Catalogue { weapons, throwables })
}
