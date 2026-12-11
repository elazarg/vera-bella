//! Protection by region (docs/29 §9.4): a pack's `[protection.<item>]` tables. The strike (kernel
//! `musket`) and the body model (rb-effects `body::through_cover`, for missiles) take the energy
//! each item stops out of a blow that meets it. A pack without the table: nothing is worn,
//! nothing changes.
//!
//! Who wears an item (docs/49 §5): the armies named in its `armies` (the ids of the pack's
//! `[army.<id>]` tables), or every man of the pack when it names none (as before). An item with
//! a `mass_kg` adds it to its wearer's carried load (`Load::equipment_kg`); without one it adds
//! nothing (its mass is in the pack's `[load] equipment_kg`, as before). `rigid = true`: a plate,
//! a helm, a shield's face, which a missile arriving obliquely may glance off (rb-effects
//! `missile`, docs/49 §4); absent: false.
//!
//! ```toml
//! [protection.aspis]
//! regions = ["thorax", "abdomen", "pelvis", "arm_l"]
//! coverage = { value = 0.85, unit = "1", grade = "D", source = "..." }
//! arc_deg = { value = 75, unit = "deg", grade = "D", source = "..." }
//! stop_blade_j = { value = 250, unit = "J", grade = "D", source = "..." }
//! stop_missile_j = { value = 250, unit = "J", grade = "D", source = "..." }
//! rigid = true                       # optional
//! armies = ["athens"]                # optional
//! mass_kg = { value = 7, unit = "kg", grade = "D", source = "..." }   # optional
//! ```
use rb_core::body::{Cover, Region};
use rb_core::World;
use rb_data::{read, Error};

const REGIONS: [(&str, Region); 9] = [("head", Region::Head), ("neck", Region::Neck), ("thorax", Region::Thorax), ("abdomen", Region::Abdomen), ("pelvis", Region::Pelvis),
    ("arm_l", Region::ArmL), ("arm_r", Region::ArmR), ("leg_l", Region::LegL), ("leg_r", Region::LegR)];

/// An item and who wears it: (the item, the armies that wear it (empty: all), its mass, kg).
pub type Worn = (Cover, Vec<&'static str>, f64);

/// The items of the pack's `[protection]` table with who wears them, in name order.
pub fn worn(pack: &'static rb_data::Pack) -> Result<Vec<Worn>, Error> {
    let Some(t) = pack.table("protection") else { return Ok(vec![]) };
    let mut out = vec![];
    for name in t.keys() {
        let ctx = format!("protection.{name}");
        let it = t.get(name).and_then(rb_data::Value::as_table).ok_or_else(|| Error(format!("{ctx}: expected a table")))?;
        read::only(it, &["regions", "coverage", "arc_deg", "stop_blade_j", "stop_missile_j", "rigid", "armies", "mass_kg"], &ctx)?;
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
        let rigid = read::opt_bool(it, "rigid", &ctx)?;
        let mut armies = vec![];
        if it.get("armies").is_some() {
            for a in read::array(it, "armies", &ctx)? {
                let a = a.as_str().ok_or_else(|| Error(format!("{ctx}.armies: expected army ids")))?;
                let known = pack.table("army").is_some_and(|t| t.get(a).is_some());
                if !known { return Err(Error(format!("{ctx}.armies: no [army.{a}] in the pack"))) }
                armies.push(a);
            }
        }
        let mass = if it.get("mass_kg").is_some() { p("mass_kg", "kg")? } else { 0.0 };
        out.push((Cover { name, regions, coverage, arc_rad: p("arc_deg", "deg")?.to_radians(), stop_blade_j: p("stop_blade_j", "J")?, stop_missile_j: p("stop_missile_j", "J")?, rigid }, armies, mass));
    }
    Ok(out)
}

/// Every man wears the pack's items his army wears (all of them when an item names no army),
/// and carries their mass.
pub(super) fn equip(w: &mut World) {
    let era = crate::pack::current();
    let items = worn(era.pack).unwrap_or_else(|e| panic!("pack {}: {e}", era.pack.id));
    if items.is_empty() { return }
    if items.iter().all(|it| it.1.is_empty() && it.2 == 0.0) {
        let all: Vec<Cover> = items.into_iter().map(|it| it.0).collect();
        for p in w.persons.iter_mut() { p.body.cover = all.clone(); }
        return;
    }
    for i in 0..w.persons.len() {
        let u = w.unit(w.persons[i].unit);
        let army = if u.army == 0 { era.sides.get(u.side.0 as usize).map(|a| a.id) } else { era.allies.get(u.army as usize - 1).map(|a| a.0.id) };
        let mine: Vec<&Worn> = items.iter().filter(|it| it.1.is_empty() || army.is_some_and(|a| it.1.contains(&a))).collect();
        let kg: f64 = mine.iter().map(|it| it.2).sum();
        let p = &mut w.persons[i];
        p.body.cover = mine.iter().map(|it| it.0.clone()).collect();
        p.kit.carried_kg += kg;
        p.kit.load.equipment_kg += kg;
    }
}
