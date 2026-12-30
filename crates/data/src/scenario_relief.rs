//! Bind a battalion watch, two forward posts and one reserve by unit and billet.
//! Resolve the slots at load time. Conditional or table-built slots would change
//! their identity under a variant, breaking comparison of the same desk decision.
use super::*;

#[derive(Clone, Copy, Debug)]
pub struct ReliefDef {
    pub headquarters: &'static str,
    pub side: u8,
    /// Slots in the headquarters roster, in order of duty, relief, signals,
    /// stores and carrier. The first two also form the succession list.
    pub staff: [usize; 5],
    /// Child index, optional post within that company, runner's local slot.
    pub posts: [(usize, Option<usize>, usize); 2],
    pub reserve: usize,
    /// Reserve slot and briefed exchange point on the first trip.
    pub relay: Option<(usize, V2)>,
    /// Name of the attached aid party and earliest request time.
    pub aid: Option<(&'static str, f64)>,
    pub relief_s: u32,
    pub decision_s: u32,
    pub wait_s: u32,
    pub call_rounds: u32,
    pub load: u32,
}

pub(super) fn parse(
    c: &Ctx,
    t: &'static Table,
    forces: &[ForceDef],
    outcome: &OutcomeDef,
    engagement: bool,
    care: Option<CasualtyTransfer>,
) -> Result<ReliefDef> {
    let ctx = "battalion_relief";
    read::only(
        t,
        &[
            "headquarters",
            "duty",
            "relief",
            "signals",
            "stores",
            "carrier",
            "left",
            "right",
            "reserve",
            "side",
            "escort",
            "exchange",
            "aid",
            "relief_s",
            "decision_s",
            "wait_s",
            "call_rounds",
            "load",
        ],
        ctx,
    )?;
    let text = |field| read::string(t, field, ctx);
    let number = |field| {
        u32::try_from(read::int(t, field, ctx)?).map_err(|_| Error(format!("{ctx}.{field}: too large")))
    };
    let (relief_s, decision_s, wait_s) = (number("relief_s")?, number("decision_s")?, number("wait_s")?);
    let (call_rounds, load) = (number("call_rounds")?, number("load")?);
    if relief_s == 0 || decision_s <= relief_s || wait_s == 0 || load == 0 {
        return err("battalion_relief: handover must precede the decision, with positive times and load");
    }
    let headquarters = text("headquarters")?;
    let side = if engagement {
        let side = c.side(read::get(t, "side", ctx)?, "battalion_relief.side")?;
        if side == outcome.attacker || !forces.iter().any(|f| f.side == outcome.attacker) {
            return err("battalion_relief: bind the defending headquarters opposite an attacking force");
        }
        side
    } else {
        if ["side", "escort", "exchange"].iter().any(|k| t.get(k).is_some()) {
            return err("battalion_relief: side, escort and exchange belong to a battle");
        }
        outcome.attacker
    };
    let mut hqs = forces.iter().filter(|f| {
        f.side == side
            && matches!(f.body, Body::Custom { name, echelon: Echelon::Battalion, .. } if name == headquarters)
    });
    let Some(hq) = hqs.next() else { return err("battalion_relief: missing named battalion headquarters") };
    let fixed = |m: &ManDef| m.only.is_none() && m.unless.is_none() && m.jitter.is_none();
    if hqs.next().is_some()
        || hq.arrive.is_some()
        || !hq.commands
        || hq.plan.is_some()
        || !hq.place.is_empty()
        || !hq.men.iter().all(fixed)
    {
        return err("battalion_relief: expected one fixed headquarters commanding its own subunits");
    }
    let mut staff = [0; 5];
    for (i, key) in ["duty", "relief", "signals", "stores", "carrier"].iter().enumerate() {
        let role = crate::org::role(text(key)?, &format!("{ctx}.{key}"))?;
        let mut slots = hq.men.iter().enumerate().filter(|(_, m)| m.role == role);
        let Some((k, _)) = slots.next() else {
            return err(format!("{ctx}.{key}: missing headquarters billet"));
        };
        if slots.next().is_some() || staff[..i].contains(&k) || (i < 2 && i != k) {
            return err(format!(
                "{ctx}.{key}: use a distinct billet, with duty and relief first in succession"
            ));
        }
        staff[i] = k;
    }
    let [officer, relief, signals, stores, carrier] = staff.map(|k| &hq.men[k]);
    if !officer.at.dist_le(relief.at, 2.5)
        || ![officer, relief].iter().all(|p| p.at.dist_le(signals.at, 2.5) && p.at.dist_le(stores.at, 2.5))
        || !stores.at.dist_le(carrier.at, 2.5)
        || carrier.spare != 0
        || stores.weapon != carrier.weapon
    {
        return err("battalion_relief: staff must be in reach, with matching weapons and an empty carrier");
    }
    let child = |key, nested| {
        let label = text(key)?;
        let mut units = hq
            .subunits
            .iter()
            .enumerate()
            .flat_map(|(i, u)| {
                std::iter::once((i, None, u)).chain(
                    u.subunits
                        .iter()
                        .enumerate()
                        .filter(move |_| nested && matches!(u.body, Body::Custom { .. }))
                        .map(move |(j, s)| (i, Some(j), s)),
                )
            })
            .filter(|(_, _, u)| matches!(u.body, Body::Custom { name, .. } if name == label));
        let Some((k, j, u)) = units.next() else {
            return err(format!("{ctx}.{key}: expected named subunit"));
        };
        if units.next().is_some() || u.men.is_empty() || !u.men.iter().all(fixed) {
            return err(format!("{ctx}.{key}: expected one fixed roster"));
        }
        Ok((k, j, u))
    };
    let post = |key| {
        let (k, sub, u) = child(key, true)?;
        let mut runners = u.men.iter().enumerate().filter(|(_, m)| m.role == Billet::Messenger);
        let Some((j, runner)) = runners.next() else { return err(format!("{ctx}.{key}: missing Messenger")) };
        let leader = &u.men[0];
        if j == 0
            || runners.next().is_some()
            || !leader.at.dist_le(runner.at, 2.5)
            || leader.weapon != carrier.weapon
        {
            return err(format!(
                "{ctx}.{key}: expected one runner beside the leader, whose weapon matches stores"
            ));
        }
        Ok((k, sub, j))
    };
    let posts = [post("left")?, post("right")?];
    let (reserve, _, unit) = child("reserve", false)?;
    if posts[0] == posts[1]
        || posts.iter().any(|p| p.0 == reserve)
        || !unit.orders.is_empty()
        || !unit.subunits.is_empty()
    {
        return err("battalion_relief: two different posts and a separate uncommitted reserve required");
    }
    let relay = if engagement {
        let role = crate::org::role(text("escort")?, "battalion_relief.escort")?;
        let mut slots = unit.men.iter().enumerate().filter(|(_, m)| m.role == role);
        let Some((i, escort)) = slots.next() else {
            return err("battalion_relief.escort: missing reserve billet");
        };
        if i == 0
            || slots.next().is_some()
            || !matches!(role, Billet::Scout | Billet::Rifleman | Billet::Grenadier)
            || escort.weapon != carrier.weapon
            || !escort.at.dist_le(stores.at, 2.5)
        {
            return err("battalion_relief.escort: choose one non-command reserve rifleman beside stores with a matching weapon");
        }
        let at = c.point_at(t, "exchange", ctx)?;
        if at.dist_le(stores.at, 2.5) {
            return err("battalion_relief.exchange: choose a point away from stores");
        }
        Some((i, at))
    } else {
        None
    };
    let aid = match (opt_str(t, "aid", ctx)?, care) {
        (None, None) => None,
        (Some(party), Some(c)) if c.airlift.is_none() && c.litter_kg > 0.0 => {
            let mut named = forces
                .iter()
                .filter(|f| f.side == side && matches!(f.body, Body::Custom { name, .. } if name == party));
            let Some(f) = named.next() else { return err("battalion_relief.aid: no such party") };
            let m = &f.men;
            if named.next().is_some()
                || party == headquarters
                || f.arrive.is_some()
                || m.len() != 4
                || !m.iter().all(fixed)
                || m[0].role != c.bearer
                || Some(m[1].role) != c.assistant
                || m[2].role != c.patient
                || m[3].role != Billet::Messenger
                || !(m[0].at + m[1].at).dist_le(m[2].at * 2.0, 0.001)
                || (m[0].at.dist(m[1].at) - 2.2).abs() > 0.001
                || !m[0].at.dist_le(m[3].at, 2.5)
            {
                return err("battalion_relief.aid: assign the two litter handles, patient and nearby Messenger in order");
            }
            Some((party, c.pickup_at_s))
        }
        _ => return err("battalion_relief.aid: attach a ground litter exercise and name its party together"),
    };
    Ok(ReliefDef {
        headquarters,
        side,
        staff,
        posts,
        reserve,
        relay,
        aid,
        relief_s,
        decision_s,
        wait_s,
        call_rounds,
        load,
    })
}

#[test]
fn relief_requires_a_reproducible_chain_of_custody() {
    let pack = crate::builtin("1944").unwrap();
    let src = include_str!("../../../data/eras/1944/scenarios/drill-battalion-relief.toml");
    for (old, new) in [
        ("load = 24", "load = 0"),
        ("relief_s = 40", "relief_s = 50"),
        ("role = \"AmmoBearer\"", "role = \"AmmoBearer\"\nunless = \"absent\""),
        ("signals = \"Messenger\"", "signals = \"Guide\""),
        ("right = \"Right post\"", "right = \"Left post\""),
        ("at = [42.5, 71]", "at = [60, 50]"),
        ("blank_fire = true", "blank_fire = false"),
    ] {
        let table = Box::leak(Box::new(crate::toml::parse(&src.replace(old, new)).unwrap()));
        let error = super::parse(pack, "scenarios/test.toml", table).unwrap_err().0;
        assert!(error.contains("battalion_relief"), "{error}");
    }
}

#[test]
fn live_relay_requires_a_local_reserve_escort_and_a_real_opposing_force() {
    let pack = crate::builtin("1944").unwrap();
    let src = include_str!("../../../data/eras/1944/scenarios/battalion-crossroads.toml");
    let parse = |src: &str| {
        let t = Box::leak(Box::new(crate::toml::parse(src).unwrap()));
        super::parse(pack, "scenarios/test.toml", t)
    };
    let def = parse(src).unwrap();
    let spec = def.battalion_relief.unwrap();
    assert_ne!(spec.side, def.outcome.attacker);
    assert_eq!(spec.relay.unwrap().1, V2::new(200.0, 81.0));
    for (a, b) in [
        ("escort = \"Scout\"", "escort = \"SquadLeader\""),
        ("escort = \"Scout\"", "escort = \"Rifleman\""),
        ("escort = \"Scout\"", ""),
        ("exchange = \"gate\"", "exchange = [201, 36]"),
        ("at = [202.9, 35.5]", "at = [203, 60]"),
        ("[battalion_relief]\nside = \"us\"", "[battalion_relief]\nside = \"german\""),
        ("section = \"battle\"", "section = \"drill\""),
    ] {
        assert!(src.contains(a), "missing input for {a}");
        let error = parse(&src.replacen(a, b, 1)).unwrap_err().0;
        assert!(error.contains("battalion_relief"), "{error}");
    }
}
