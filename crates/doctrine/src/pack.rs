//! `DoctrineParams` from an era pack (`[doctrine.<id>]`, docs/06 §3.5 and step 4).
use crate::company::CompanyDoctrine;
use crate::{CloseOrder, DoctrineParams, GunnerSlot, LeaderPlace};
use rb_data::read;
use rb_data::{Error, Pack, Result, Table};

/// Weapon-class keys of the per-class tables, in `WeaponClass` declaration order.
const CLASSES: [&str; 7] = ["rifle", "carbine", "smg", "lmg", "gpmg", "pistol", "grenade"];

/// A per-weapon-class group: its provenance and one value per class.
fn per_class<T: Copy + Default>(t: &'static Table, key: &str, ctx: &str, f: impl Fn(&rb_data::Value, &str) -> Result<T>) -> Result<[T; 7]> {
    let ctx = format!("{ctx}.{key}");
    let g = read::table(t, key, &ctx)?;
    read::provenance(g, &ctx)?;
    let mut known = vec!["unit", "grade", "source"];
    known.extend(CLASSES);
    read::only(g, &known, &ctx)?;
    let mut out = [T::default(); 7];
    for (i, c) in CLASSES.iter().enumerate() { out[i] = f(read::get(g, c, &ctx)?, &format!("{ctx}.{c}"))?; }
    Ok(out)
}

/// A training-level group: green, trained, veteran.
fn levels<T: Copy + Default>(t: &'static Table, key: &str, ctx: &str, f: impl Fn(&rb_data::Value, &str) -> Result<T>) -> Result<[T; 3]> {
    let ctx = format!("{ctx}.{key}");
    let g = read::table(t, key, &ctx)?;
    read::provenance(g, &ctx)?;
    read::only(g, &["unit", "grade", "source", "green", "trained", "veteran"], &ctx)?;
    let mut out = [T::default(); 3];
    for (i, c) in ["green", "trained", "veteran"].iter().enumerate() { out[i] = f(read::get(g, c, &ctx)?, &format!("{ctx}.{c}"))?; }
    Ok(out)
}

/// `[doctrine.<id>.company]`: the commander's judgement above platoon (rb-doctrine `company`,
/// docs/16 §3); every key is needed (a child doctrine inherits its parent's table key by key).
fn company(t: &'static Table, ctx: &str) -> Result<CompanyDoctrine> {
    const KEYS: [&str; 20] = ["update_s", "first_look_s", "stall_s", "pinned_share", "fallen_back_share", "losses_share", "break_in_m", "assault_zone_m", "shift_m",
        "reorganise_min_s", "reorganise_max_s", "rally_radius_m", "attempts", "reserve_fires", "reserve_to_stalled", "flank_gain",
        // optional (docs/31 §9.2): the defaults of `CompanyDoctrine` where a pack does not state them
        "fire_answer_s", "withdraw_flank_m", "withdraw_flank_n", "withdraw_spent"];
    read::only(t, &KEYS, ctx)?;
    let none = |_: &str| None;
    let v = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
    let attempts = v("attempts")?;
    if !(attempts >= 1.0 && attempts.fract() == 0.0) { return Err(Error(format!("{ctx}.attempts: a whole number, at least 1"))) }
    let c = CompanyDoctrine {
        update_s: v("update_s")?,
        first_look_s: v("first_look_s")?,
        stall_s: v("stall_s")?,
        pinned_share: v("pinned_share")?,
        fallen_back_share: v("fallen_back_share")?,
        losses_share: v("losses_share")?,
        break_in_m: v("break_in_m")?,
        assault_zone_m: v("assault_zone_m")?,
        shift_m: v("shift_m")?,
        reorganise_s: (v("reorganise_min_s")?, v("reorganise_max_s")?),
        rally_radius_m: v("rally_radius_m")?,
        attempts: attempts as u32,
        reserve_fires: read::boolean(t, "reserve_fires", ctx)?,
        reserve_to_stalled: read::boolean(t, "reserve_to_stalled", ctx)?,
        flank_gain: v("flank_gain")?,
        ..CompanyDoctrine::default()
    };
    let mut c = c;
    let opt = |k: &str, d: f64| if t.get(k).is_some() { v(k) } else { Ok(d) };
    c.fire_answer_s = opt("fire_answer_s", c.fire_answer_s)?;
    c.withdraw_flank_m = opt("withdraw_flank_m", c.withdraw_flank_m)?;
    c.withdraw_flank_n = opt("withdraw_flank_n", c.withdraw_flank_n)?;
    c.withdraw_spent = opt("withdraw_spent", c.withdraw_spent)?;
    if c.update_s <= 0.0 || c.reorganise_s.0 > c.reorganise_s.1 { return Err(Error(format!("{ctx}: update_s > 0 and reorganise_min_s <= reorganise_max_s"))) }
    Ok(c)
}

impl DoctrineParams {
    /// The doctrine `id` of `pack`, its parent chain resolved.
    pub fn from_pack(pack: &'static Pack, id: &str) -> Result<DoctrineParams> {
        let t: &'static Table = pack.doctrine(id)?;
        let ctx = format!("doctrine.{id}");
        read::only(t, &["name", "scouts_lead", "scout_team", "support_standoff_m", "squad_frontage_m", "base_displace_m", "react_range_m", "leader_place", "gunner_slot", "prone_throw_m", "standing_throw_m", "entry_throw_m", "open_range_m", "max_range_m", "fire_interval_s", "burst", "signal_latency_s", "interval_kept", "signals", "incoming_react_s", "incoming_stress_k", "incoming_escape_m", "incoming_danger_m", "close_order", "regiment", "company", "cavalry", "tank", "anti_tank", "gun_drill", "coop", "supply", "fire_order"], &ctx)?;
        let none = |_: &str| None;
        let scalar = |k: &str| read::param(t, k, None, &none, &ctx).map(|p| p.value);
        let lp = read::table(t, "leader_place", &ctx)?;
        let lctx = format!("{ctx}.leader_place");
        read::only(lp, &["kind", "value", "unit", "grade", "source"], &lctx)?;
        read::provenance(lp, &lctx)?;
        let m = read::num(lp, "value", &lctx)?;
        let leader_place = match read::string(lp, "kind", &lctx)? {
            "behind" => LeaderPlace::Behind(m),
            "ahead_of_front" => LeaderPlace::AheadOfFront(m),
            k => return Err(Error(format!("{lctx}.kind: {k:?} is not behind or ahead_of_front"))),
        };
        let mut gunner_slot = vec![];
        for (i, v) in read::array(t, "gunner_slot", &ctx)?.iter().enumerate() {
            let gctx = format!("{ctx}.gunner_slot[{i}]");
            let g = v.as_table().ok_or_else(|| Error(format!("{gctx}: expected {{ role, slot }}")))?;
            read::only(g, &["role", "slot"], &gctx)?;
            let slot = match read::string(g, "slot", &gctx)? {
                "centre_plus_1" => GunnerSlot::CentrePlus1,
                "last" => GunnerSlot::Last,
                s => return Err(Error(format!("{gctx}.slot: {s:?} is not centre_plus_1 or last"))),
            };
            gunner_slot.push((rb_data::org::role(read::string(g, "role", &gctx)?, &gctx)?, slot));
        }
        let u32_pair = |v: &rb_data::Value, c: &str| -> Result<(u32, u32)> {
            let (a, b) = read::int_pair(v, c)?;
            Ok((u32::try_from(a).map_err(|_| Error(format!("{c}: too large")))?, u32::try_from(b).map_err(|_| Error(format!("{c}: too large")))?))
        };
        Ok(DoctrineParams {
            name: read::string(t, "name", &ctx)?,
            open_range_m: per_class(t, "open_range_m", &ctx, read::pair)?,
            max_range_m: per_class(t, "max_range_m", &ctx, read::num_of)?,
            fire_interval_s: per_class(t, "fire_interval_s", &ctx, read::pair)?,
            burst: per_class(t, "burst", &ctx, u32_pair)?,
            support_standoff_m: scalar("support_standoff_m")?,
            squad_frontage_m: scalar("squad_frontage_m")?,
            base_displace_m: scalar("base_displace_m")?,
            scouts_lead: read::boolean(t, "scouts_lead", &ctx)?,
            scout_team: read::boolean(t, "scout_team", &ctx)?,
            react_range_m: scalar("react_range_m")?,
            leader_place,
            gunner_slot,
            prone_throw_m: scalar("prone_throw_m")?,
            standing_throw_m: scalar("standing_throw_m")?,
            entry_throw_m: scalar("entry_throw_m")?,
            signal_latency_s: levels(t, "signal_latency_s", &ctx, read::pair)?,
            interval_kept: levels(t, "interval_kept", &ctx, read::num_of)?,
            incoming_react_s: levels(t, "incoming_react_s", &ctx, read::pair)?,
            incoming_stress_k: scalar("incoming_stress_k")?,
            incoming_escape_m: scalar("incoming_escape_m")?,
            incoming_danger_m: scalar("incoming_danger_m")?,
            close_order: if t.get("close_order").is_some() { Some(CloseOrder::from_table(read::table(t, "close_order", &ctx)?, &format!("{ctx}.close_order"))?) } else { None },
            regiment: if t.get("regiment").is_some() { Some(crate::regiment::Rules::from_table(read::table(t, "regiment", &ctx)?, &format!("{ctx}.regiment"))?) } else { None },
            company: if t.get("company").is_some() { Some(company(read::table(t, "company", &ctx)?, &format!("{ctx}.company"))?) } else { None },
            cavalry: if t.get("cavalry").is_some() { Some(crate::cavalry::Drill::from_table(read::table(t, "cavalry", &ctx)?, &format!("{ctx}.cavalry"))?) } else { None },
            tank: if t.get("tank").is_some() { crate::tank::TankDoctrine::from_table(read::table(t, "tank", &ctx)?, &format!("{ctx}.tank"))? } else { Default::default() },
            gun_drill: if t.get("gun_drill").is_some() { crate::atgun::GunDrillDoctrine::from_table(read::table(t, "gun_drill", &ctx)?, &format!("{ctx}.gun_drill"))? } else { Default::default() },
            coop: if t.get("coop").is_some() { crate::coop::CoopDoctrine::from_table(read::table(t, "coop", &ctx)?, &format!("{ctx}.coop"))? } else { Default::default() },
            supply: if t.get("supply").is_some() { Some(crate::supply::SupplyDoctrine::from_table(read::table(t, "supply", &ctx)?, &format!("{ctx}.supply"))?) } else { None },
            fire_order: if t.get("fire_order").is_some() { crate::fire_order::FireOrderDoctrine::from_table(read::table(t, "fire_order", &ctx)?, &format!("{ctx}.fire_order"))? } else { Default::default() },
            anti_tank: if t.get("anti_tank").is_some() { crate::tank::AntiTankDoctrine::from_table(read::table(t, "anti_tank", &ctx)?, &format!("{ctx}.anti_tank"))? } else { Default::default() },
        })
    }
}
