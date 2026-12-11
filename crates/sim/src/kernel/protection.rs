//! Protection by region (docs/29 §9.4): a pack's `[protection.<item>]` tables, worn by every man
//! of the pack (`Body::cover`, rb-core). The strike (kernel `musket`) and the body model (rb-effects
//! `body::through_cover`, for missiles) take the energy each item stops out of a blow that meets
//! it. A pack without the table: nothing is worn, nothing changes.
//!
//! ```toml
//! [protection.aspis]
//! regions = ["thorax", "abdomen", "pelvis", "arm_l"]
//! coverage = { value = 0.85, unit = "1", grade = "D", source = "..." }
//! arc_deg = { value = 75, unit = "deg", grade = "D", source = "..." }
//! stop_blade_j = { value = 250, unit = "J", grade = "D", source = "..." }
//! stop_missile_j = { value = 250, unit = "J", grade = "D", source = "..." }
//! ```
use rb_core::body::{Cover, Region};
use rb_core::World;
use rb_data::{read, Error};

const REGIONS: [(&str, Region); 9] = [("head", Region::Head), ("neck", Region::Neck), ("thorax", Region::Thorax), ("abdomen", Region::Abdomen), ("pelvis", Region::Pelvis),
    ("arm_l", Region::ArmL), ("arm_r", Region::ArmR), ("leg_l", Region::LegL), ("leg_r", Region::LegR)];

/// The items of the pack's `[protection]` table, in name order.
pub fn items(pack: &'static rb_data::Pack) -> Result<Vec<Cover>, Error> {
    let Some(t) = pack.table("protection") else { return Ok(vec![]) };
    let mut out = vec![];
    for name in t.keys() {
        let ctx = format!("protection.{name}");
        let it = t.get(name).and_then(rb_data::Value::as_table).ok_or_else(|| Error(format!("{ctx}: expected a table")))?;
        read::only(it, &["regions", "coverage", "arc_deg", "stop_blade_j", "stop_missile_j"], &ctx)?;
        let mut regions = 0u16;
        for r in read::array(it, "regions", &ctx)? {
            let s = r.as_str().ok_or_else(|| Error(format!("{ctx}.regions: expected region names")))?;
            let k = REGIONS.iter().position(|x| x.0 == s).ok_or_else(|| Error(format!("{ctx}.regions: no region {s} (head neck thorax abdomen pelvis arm_l arm_r leg_l leg_r)")))?;
            let bit = Region::ALL.iter().position(|x| *x == REGIONS[k].1).unwrap_or(0);
            regions |= 1 << bit;
        }
        let p = |k: &str, unit: &str| -> Result<f64, Error> {
            let p = read::param(it, k, None, &|_| None, &ctx)?;
            if p.unit != unit { return Err(Error(format!("{ctx}.{k}: unit {:?}, expected {unit:?}", p.unit))) }
            Ok(p.value)
        };
        let coverage = p("coverage", "1")?;
        if !(0.0..=1.0).contains(&coverage) { return Err(Error(format!("{ctx}.coverage: not in 0..1"))) }
        out.push(Cover { name, regions, coverage, arc_rad: p("arc_deg", "deg")?.to_radians(), stop_blade_j: p("stop_blade_j", "J")?, stop_missile_j: p("stop_missile_j", "J")? });
    }
    Ok(out)
}

/// Every man of the world wears the pack's items.
pub(super) fn equip(w: &mut World) {
    let items = items(crate::pack::current().pack).unwrap_or_else(|e| panic!("pack {}: {e}", crate::pack::current().pack.id));
    if items.is_empty() { return }
    for p in w.persons.iter_mut() { p.body.cover = items.clone(); }
}
