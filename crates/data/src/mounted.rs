//! Horses, blades and mounted bodies of a pack (docs/22): `[horse.<id>]` (a kind of horse:
//! size, gaits, physiology), `[blade.<id>]` (a sabre or lance: reach, interval, chance, energy)
//! and `[mounted.<formed id>]` (which formed body rides, on what, with which blades). A formed
//! body named in `[mounted]` is a squadron: its companies are troops, dressed by the army's
//! cavalry drill (`[doctrine.<id>.cavalry]`, rb-doctrine `cavalry`) and every man has a horse.
use crate::read;
use crate::{Error, Pack, Result, Table};
use rb_core::data::{Param, Strike};
use rb_core::mount::{Blade, HorseType};

fn none(_: &str) -> Option<Param> { None }
fn pv(t: &'static Table, k: &str, ctx: &str) -> Result<f64> { read::param(t, k, None, &none, ctx).map(|p| p.value) }

/// The horse type `id` of `pack`.
pub fn horse(pack: &'static Pack, id: &str) -> Result<HorseType> {
    let all = pack.table("horse").ok_or_else(|| Error("no [horse] tables".into()))?;
    let (id, _) = all.entries.iter().find(|(k, _)| k == id).ok_or_else(|| Error(format!("no horse {id}")))?;
    let ctx = format!("horse.{id}");
    let t = read::table(all, id, "horse")?;
    read::only(t, &["mass_kg", "withers_m", "length_m", "width_m", "walk_m_s", "trot_m_s", "canter_m_s", "gallop_m_s", "charge_m_s", "vo2max", "w_prime_kj", "cp_fraction",
        "recovery_k", "cost_a", "cost_b", "cost_c", "blown_at", "recover_at"], &ctx)?;
    let f = |k: &str| pv(t, k, &ctx);
    let h = HorseType {
        id, mass_kg: f("mass_kg")?, withers_m: f("withers_m")?, length_m: f("length_m")?, width_m: f("width_m")?,
        walk_m_s: f("walk_m_s")?, trot_m_s: f("trot_m_s")?, canter_m_s: f("canter_m_s")?, gallop_m_s: f("gallop_m_s")?, charge_m_s: f("charge_m_s")?,
        vo2max: f("vo2max")?, w_prime_kj: f("w_prime_kj")?, cp_fraction: f("cp_fraction")?, recovery_k: f("recovery_k")?,
        cost_a: f("cost_a")?, cost_b: f("cost_b")?, cost_c: f("cost_c")?, blown_at: f("blown_at")?, recover_at: f("recover_at")?,
    };
    if !(h.walk_m_s < h.trot_m_s && h.trot_m_s < h.canter_m_s && h.canter_m_s < h.gallop_m_s && h.gallop_m_s <= h.charge_m_s) {
        return Err(Error(format!("{ctx}: gait speeds must rise walk < trot < canter < gallop <= charge")))
    }
    if h.recover_at >= h.blown_at { return Err(Error(format!("{ctx}: recover_at must be below blown_at"))) }
    Ok(h)
}

/// The blade `id` of `pack`.
pub fn blade(pack: &'static Pack, id: &str) -> Result<Blade> {
    let all = pack.table("blade").ok_or_else(|| Error("no [blade] tables".into()))?;
    let (id, _) = all.entries.iter().find(|(k, _)| k == id).ok_or_else(|| Error(format!("no blade {id}")))?;
    let ctx = format!("blade.{id}");
    let t = read::table(all, id, "blade")?;
    read::only(t, &["lance", "reach_m", "interval_s", "p_wound", "energy_j"], &ctx)?;
    let p = |k: &str| read::param(t, k, None, &none, &ctx);
    Ok(Blade { id, lance: read::opt_bool(t, "lance", &ctx)?, strike: Strike { reach_m: p("reach_m")?, interval_s: p("interval_s")?, p_wound: p("p_wound")?, energy_j: p("energy_j")? } })
}

/// How a formed body rides (`[mounted.<formed id>]`).
#[derive(Clone, Debug)]
pub struct Mounted {
    pub horse: HorseType,
    /// Blade of the front rank and of the rear rank (lancers: lances in front, sabres behind).
    pub front_blade: Blade,
    pub rear_blade: Blade,
    /// Saddle, arms, cloak, kit and forage on the horse besides the man, kg.
    pub kit_kg: f64,
    pub source: &'static str,
}

/// The mounted table of formed body `id`, if it rides.
pub fn mounted(pack: &'static Pack, id: &str) -> Result<Option<Mounted>> {
    let Some(all) = pack.table("mounted") else { return Ok(None) };
    let Some((id, _)) = all.entries.iter().find(|(k, _)| k == id) else { return Ok(None) };
    let ctx = format!("mounted.{id}");
    let t = read::table(all, id, "mounted")?;
    read::only(t, &["horse", "blade", "rear_blade", "kit_kg", "source"], &ctx)?;
    let front_blade = blade(pack, read::string(t, "blade", &ctx)?)?;
    let rear_blade = if t.get("rear_blade").is_some() { blade(pack, read::string(t, "rear_blade", &ctx)?)? } else { front_blade };
    Ok(Some(Mounted { horse: horse(pack, read::string(t, "horse", &ctx)?)?, front_blade, rear_blade, kit_kg: pv(t, "kit_kg", &ctx)?, source: read::string(t, "source", &ctx)? }))
}

/// Check every horse, blade and mounted table of a pack (`rb check-pack`).
pub fn check(pack: &'static Pack) -> Result<()> {
    for k in pack.table("horse").map(|t| t.keys().collect::<Vec<_>>()).unwrap_or_default() { horse(pack, k)?; }
    for k in pack.table("blade").map(|t| t.keys().collect::<Vec<_>>()).unwrap_or_default() { blade(pack, k)?; }
    for k in pack.table("mounted").map(|t| t.keys().collect::<Vec<_>>()).unwrap_or_default() {
        crate::formed::formed(pack, k)?;
        mounted(pack, k)?;
    }
    Ok(())
}
