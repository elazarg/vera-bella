//! Vehicles in the kernel (docs/14-platforms.md): the acts of their crews routed by seat,
//! their movement after the men's, the fire of their mounts, what a round does when it strikes
//! one (rb-effects `armour`), fire and bailing out, and their fidelity (coarse: the commander
//! perceives and decides for the crew; fine: every crewman does). Nothing here runs in a world
//! without platforms (`World::platforms` empty): the kernel's hooks test for it first.
use super::*;
use rb_core::control::{MountView, VehicleView};
use rb_core::platform::*;
use rb_core::ports::{MountShot, PlatformStrike};

/// Pending boardings and dismounts: (who, done at, boarding (platform, slot) or None to get out).
#[derive(Clone, Debug, Default)]
pub struct PlatState {
    pub pending: Vec<(PersonId, Time, Option<(PlatformId, u8)>)>,
    pub(super) calls: Vec<super::crew_calls::Channel>,
}

// Gun laying (range error, bracketing, lead, lay settling, on the move) and ammunition fires
// (explosion, cook-off) are the vehicle's: rb-core `Gunnery` and `AmmoFire`, the pack's
// `gunnery` and `ammo_fire` (docs/12 §7a). The 1944 figures and their grounds: range error 0.11
// of range (grade T, fitted on drill-tank-gunnery, docs/14 §6.2: first-round hits of the 75 mm
// M61 at 1,000 m 35-50 %, docs/13 §2.4; the KwK 40 and KwK 42 with the same error ~50 % and
// ~65 %, out of sample); bracketing keeps 0.5 per observed round (FM 17-12; T); lead error 0.3
// (D, docs/21 §2); lay 3 -> 0.5 mrad (T); on the move x4 (drafts moving_dispersion_mult, D);
// explosion 0.3 of ammunition fires, cook-off after 90 s (D).
/// Chance per second that a man still inside a burning vehicle is burned (grade T).
pub const BURN_RATE_S: f64 = 0.03;
/// A vehicle is fine while an able enemy on foot is within this distance, m, or within
/// `REFINE_HIT_S` of a hit on it (docs/14 §5).
pub const REFINE_FOOT_M: f64 = 300.0;
pub const REFINE_HIT_S: f64 = 60.0;
/// Speed of a tank crossing a wall low enough to climb, m/s, and the highest wall it climbs, m
/// (grade D: tanks climb 0.6-0.9 m steps).
pub const CLIMB_MPS: f64 = 1.0;
pub const CLIMB_MAX_M: f64 = 0.8;
/// A holed fuel tank leaks at this rate, L/s (grade D: a tank of 150-200 L through a fragment
/// hole low down empties in a few minutes).
pub const FUEL_LEAK_LPS: f64 = 1.0;

fn able(p: &rb_core::person::Person) -> bool { p.can_act() && !p.is_casualty() }

/// The usual step down, 1.2 m out from his side. A man already there
/// (including one who just got out this tick) makes him land a pace along
/// the hull instead. Try his own end first, then the other side if boxed in.
fn dismount_spot(w: &World, a: Aboard) -> V2 {
    let pl = w.platform(a.platform);
    let ty = w.catalogue.platform(pl.ty);
    let seat = ty.slots[a.slot as usize].seat;
    let fwd = V2::from_angle(pl.heading);
    let side = if seat.y >= 0.0 { 1.0 } else { -1.0 };
    let along: f64 = if seat.x >= 0.0 { 1.0 } else { -1.0 };
    let step = fwd.perp() * (side * (0.5 * ty.hull.width_m + 1.2));
    let map = &w.terrain;
    let mut crowded = None;
    for across in [step, -step] {
        for n in [0.0, along, -along, 2.0*along, -2.0*along, 3.0*along, -3.0*along] {
            let x = -0.5 + n;
            if x.abs() > 0.5 * ty.hull.length_m { continue }
            let out = pl.pos + across + fwd * x;
            if !map.contains(out) || rb_core::nav::leg_blocked(map, pl.pos, out)
                || rb_core::nav::outside(map, out).is_some() { continue }
            if w.platforms.iter().any(|other| {
                if other.id == pl.id { return false }
                let h = &w.catalogue.platform(other.ty).hull;
                let u = V2::from_angle(other.heading);
                let d = out - other.pos;
                d.dot(u).abs() < 0.5 * h.length_m + super::hulls::HULL_CLEAR_M
                    && d.dot(u.perp()).abs() < 0.5 * h.width_m + super::hulls::HULL_CLEAR_M
            }) { continue }
            if !w.persons.iter().any(|p| p.pos.dist_le(out, 0.85) && w.aboard_of(p.id).is_none()) {
                return out
            }
            crowded.get_or_insert(out);
        }
    }
    // A crowded exit cannot delay getting out of a burning vehicle. If
    // completely enclosed, retain the existing bounded landing.
    crowded.unwrap_or_else(|| map.clamp(pl.pos + step - fwd * 0.5))
}

/// Keep the condition order of the knockout check. A served gun remains in
/// action when its crew leave their posts. A practice target requires no crew.
fn knockout_rule(w: &World, pl: &Platform) -> Option<KnockoutRule> {
    use KnockoutRule::*;
    let ty = w.catalogue.platform(pl.ty);
    if pl.destroyed { Some(Destroyed) }
    else if pl.burning.is_some() { Some(Burning) }
    else if pl.target { None }
    else if pl.gun.is_some() { (!pl.gun_ok(ty)).then_some(GunDisabled) }
    else if !pl.can_move(ty) && !pl.gun_ok(ty) { Some(ImmobileAndDisarmed) }
    else if able_aboard(w, pl) == 0 { Some(NoAbleCrew) }
    else { None }
}

fn crew_condition(p: &rb_core::person::Person) -> CrewCondition {
    use CrewCondition::*;
    if able(p) { Able }
    else if p.body.dead { Dead }
    else if p.body.consciousness == rb_core::body::Consciousness::Unconscious { Unconscious }
    else if p.out_of_action { OutOfAction }
    else if !p.body.capacities.can_walk() { CannotWalk }
    else { UnableToAct }
}

/// Capture before another action on this tick can change the evidence.
fn record_knockout(w: &mut World, pid: PlatformId, rule: KnockoutRule) {
    let pl = w.platform(pid);
    debug_assert!(!pl.knocked_out && pl.loss.is_none());
    let crew = pl.crew.iter().map(|&seat| {
        let id = seat?;
        w.aboard_of(id).filter(|a| a.platform == pid).map(|_| (id, crew_condition(w.person(id))))
    }).collect();
    let record = KnockoutRecord {
        t: w.t, rule, crew, perforations: pl.impacts.perforations,
        last_perforation: pl.impacts.last_perforation,
    };
    let pl = w.platform_mut(pid);
    pl.loss = Some(Box::new(record));
    pl.knocked_out = true;
}

pub(super) fn seated(w: &World, pl: &Platform, slot: usize) -> Option<PersonId> {
    let id = pl.crew[slot]?;
    (w.aboard_of(id) == Some(Aboard { platform: pl.id, slot: slot as u8 }) && able(w.person(id))).then_some(id)
}

/// The acting commander, also the representative when coarse. Use the
/// same succession as the controller, even if a driver's seat comes first.
pub fn crew_rep(w: &World, pl: &Platform) -> Option<PersonId> {
    let ty = w.catalogue.platform(pl.ty);
    if let Some(id) = ty.slot_of(SlotRole::Commander).and_then(|s| seated(w, pl, s)) { return Some(id) }
    ty.slots.iter().enumerate().filter_map(|(s, slot)| Some((slot.role.command_rank(), seated(w, pl, s)?)))
        .min_by_key(|&(rank, _)| rank).map(|(_, id)| id)
}

/// A crewman's view of his vehicle (rb-core `VehicleView`).
pub fn vehicle_view(w: &World, id: PersonId) -> Option<VehicleView> {
    // A towed gun's detachment on foot see their gun (docs/21).
    let Some(a) = w.aboard_of(id) else { return super::atgun::gun_view(w, id) };
    let pl = w.platform(a.platform);
    let ty = w.catalogue.platform(pl.ty);
    let slot = &ty.slots[a.slot as usize];
    let crew: Vec<(SlotRole, bool)> = ty.slots.iter().enumerate().map(|(s, slot)| (slot.role, seated(w, pl, s).is_some())).collect();
    let mounts = ty.mounts.iter().zip(&pl.mounts).map(|(m, s)| MountView {
        name: m.name, gun: matches!(m.armament, Armament::Gun { .. }), turret: m.part == Part::Turret, operator: m.operator as u8,
        operator_able: crew[m.operator].1,
        loaded: s.loaded, stowed: s.stowed.iter().map(|&(r, n)| (r, w.catalogue.round(r).kind, n)).collect(), belt: s.belt,
        ready: w.t >= s.ready_at,
        // A hull mount's arc about its own centre (`arc_az`: a sponson's beam). A turretless
        // vehicle's gun is shown its arc too (its drill picks the gun that bears; docs/33 §8).
        arc: (m.part == Part::Hull).then_some((pl.heading + m.arc_az, m.arc_half)),
        head_out: m.head_out,
        usable: crew[m.operator].1 && (!m.head_out || pl.crew[m.operator].is_some_and(|o| w.head_out(w.person(o), Aboard { platform: pl.id, slot: m.operator as u8 }))),
        elev: m.elev, muzzle_h: pl.to_world(ty, m.part, m.at).z,
    }).collect();
    let foes = assess_foes(w, id, pl, ty);
    Some(VehicleView { platform: pl.id, type_name: ty.name, class: ty.class, slot: a.slot, role: slot.role, pos: pl.pos, heading: pl.heading,
        turret_bearing: pl.turret_bearing(), speed: pl.speed, moving_to: pl.move_to, hatch_open: pl.hatch_open[a.slot as usize], has_hatch: slot.hatch,
        can_move: pl.can_move(ty), gun_ok: pl.gun_ok(ty), burning: pl.burning.is_some(), knocked_out: pl.knocked_out, crew, mounts, coarse: pl.coarse,
        length_m: ty.hull.length_m, width_m: ty.hull.width_m, hit_at: pl.impacts.hit_at, perforated_at: pl.impacts.last_perforation.map(|h| h.t), turretless: ty.turret.is_none(), reversing: pl.reversing, foes, gun: None })
}

/// Line-of-sight resistance of a face of a vehicle type to round `r` struck square on in the
/// horizontal: its weakest plate (hull or turret), mm (the crews' drill knowledge of armour).
pub fn face_los_mm(ty: &PlatformType, face: Face, r: &RoundType) -> f64 {
    ty.plates.iter().filter(|p| p.face == face).map(|p| {
        let k = if p.slope_deg > 45.0 && r.kind != RoundKind::Heat { r.obliquity_exp_high } else { r.obliquity_exp };
        p.thickness_mm.v() * p.quality / p.slope_deg.to_radians().cos().max(0.05).powf(k)
    }).fold(f64::INFINITY, f64::min)
}

/// Penetration of round `r` at range `m` at 0° (rb-effects `armour::defeat`).
pub fn round_pen_mm(r: &RoundType, m: f64) -> f64 { r.pen_at(if r.kind == RoundKind::Heat { 0.0 } else { m }) / r.pen_ref_deg.to_radians().cos().powf(r.obliquity_exp) }

/// Anti-armour rounds of a type's main guns.
fn ap_rounds(cat: &rb_core::data::Catalogue, ty: &PlatformType) -> Vec<RoundTypeId> {
    ty.mounts.iter().filter_map(|m| match &m.armament { Armament::Gun { rounds, .. } => Some(rounds), _ => None }).flatten()
        .map(|r| r.0).filter(|&r| matches!(cat.round(r).kind, RoundKind::Ap | RoundKind::Apcr | RoundKind::Heat)).collect()
}

/// The crew's judgement of each enemy vehicle they believe in (rb-core `FoeAssessment`): a type
/// they have recognised is judged by its armour and gun at its range; an unrecognised one is
/// taken to be beatable and harmless to the front.
pub(super) fn assess_foes(w: &World, id: PersonId, pl: &Platform, ty: &PlatformType) -> Vec<rb_core::control::FoeAssessment> {
    let me = w.person(id);
    let cat = &w.catalogue;
    let ours: Vec<&RoundType> = ap_rounds(cat, ty).into_iter().map(|r| cat.round(r)).collect();
    let bias = Rng::stream(w.seed, &[rb_core::rng::tag::PLATFORM, 0x7A55, id.0 as u64]).gauss(0.0, ty.gunnery.range_err(me.skills.training_months)).exp();
    me.belief.vehicles.iter().filter(|v| v.side.is_some_and(|s| s != me.side) && !v.knocked_out).map(|v| {
        let r = v.pos.dist(pl.pos);
        let fty = v.type_name.and_then(|n| cat.platforms.iter().find(|t| t.name == n));
        let (bf, bs, ib) = match fty {
            None => (true, true, false),
            Some(ft) => {
                let beat = |f: Face| ours.iter().any(|rd| round_pen_mm(rd, r) > face_los_mm(ft, f, rd));
                let theirs = ap_rounds(cat, ft);
                (beat(Face::Front), beat(Face::Side), theirs.iter().any(|&rd| { let rd = cat.round(rd); round_pen_mm(rd, r) > face_los_mm(ty, Face::Front, rd) }))
            }
        };
        // The target as the crew know it: the recognised type's height and its narrower
        // face (a tank head on), else a mid-sized tank's (grade D).
        let (th, tw) = fty.map_or((2.3, 3.3), |ft| (ft.hull.height_m + ft.turret.as_ref().map_or(0.0, |t| t.height_m), ft.hull.width_m.min(ft.hull.length_m)));
        let th_full = th;
        // ... or the part of it he sees over the ground or the berm in front of it (hull down).
        let g0 = w.ground_at(pl.pos);
        let gm = ap_mounts(cat, ty).next().map(|(m, _)| { let x = pl.to_world(ty, m.part, m.at); V3::new(x.x, x.y, x.z + g0) });
        let (th, tw) = match (gm, v.visible) { (Some(mz), true) => { let e = exposed(w, mz, v.pos, fty); if e.0 { (e.1, e.2) } else { (th, tw) } } _ => (th, tw) };
        // He judges at the range he estimates, with his own eye's bias: one draw per crewman
        // for the run, off by his own range error (`Gunnery::range_err`, as the laying's: his
        // training; docs/24 §6), while the chance he judges is the drill book's (`first_round_ph`),
        // from its own stream so that no other draw moves. (A fresh draw per contact let the
        // crew open on whichever of sixty tanks it most underestimated.)
        let est = r * bias;
        // A target the gun cannot be laid on from here (its vertical limits) is judged no chance.
        let tgt = v.pos.with_z(w.ground_at(v.pos) + 0.5 * th_full);
        let ph = ap_mounts(cat, ty).map(|(m, rd)| if within_elev(w, ty, m, pl.pos, { let x = pl.to_world(ty, m.part, m.at); V3::new(x.x, x.y, x.z + g0) }, tgt) { first_round_ph(ty, m, rd, est, th, tw) } else { 0.0 }).fold(None, |a: Option<f64>, p| Some(a.map_or(p, |x| x.max(p)))).unwrap_or(1.0);
        // The rounds he judges it takes for an even chance of a hit from here (docs/65 §65.18.1,
        // the ammunition rule): each round closing the bracket by `bracket_keep`, starting from
        // the rounds already seen to strike if his gun is laid on it.
        let keep = ty.gunnery.bracket_keep.v();
        let frac0 = ty.gunnery.range_err_at(ty.gunnery.skill_ref_months, est);
        let even = ap_mounts(cat, ty).map(|(m, rd)| {
            let k = ty.mounts.iter().position(|x| std::ptr::eq(x, m)).map_or(0, |i| { let ms = &pl.mounts[i]; if ms.laid_on == Some(rb_core::control::AimPoint::Contact(v.key)) { ms.sensed } else { 0 } });
            if !within_elev(w, ty, m, pl.pos, { let x = pl.to_world(ty, m.part, m.at); V3::new(x.x, x.y, x.z + g0) }, tgt) { return f64::INFINITY }
            let mut miss = 1.0;
            for n in 1..=ROUNDS_EVEN_MAX {
                miss *= 1.0 - ph_at(ty, m, rd, est, th, tw, frac0 * keep.powi((k + n - 1) as i32));
                if miss <= 0.5 { return n as f64 }
            }
            f64::INFINITY
        }).fold(f64::INFINITY, f64::min);
        let even = if ap_mounts(cat, ty).next().is_none() { 1.0 } else { even };
        rb_core::control::FoeAssessment { key: v.key, range_m: r, we_beat_front: bf, we_beat_side: bs, it_beats_our_front: ib, p_hit: ph, rounds_even: even }
    }).collect()
}

/// The most rounds counted for an even chance (`FoeAssessment::rounds_even`): beyond it, never.
const ROUNDS_EVEN_MAX: u32 = 60;

/// Can a crew see where its round struck (docs/65 §65.18.1)? From the sight (0.5 m over the
/// muzzle) to the dust or flash of the strike (1 m over the point where the round ended; grade D):
/// not behind the ground or a wall, through smoke and dust (`smoke_transmittance` above 0.1, D),
/// within the day's visibility. A round lost from sight gives no correction: every gunnery
/// manual's sensings are "over", "short", "target" and "lost", and a lost round is fired again
/// on the same data or the target re-ranged (FM 17-12, 1943, bracketing by the observed fall of
/// shot; FM 6-40 the same for the guns; practice C).
pub fn strike_seen(w: &World, muzzle: V3, end: V3) -> bool {
    let eye = muzzle + V3::new(0.0, 0.0, 0.5);
    let pt = end.xy().with_z(end.z.max(w.ground_at(end.xy())) + 1.0);
    if w.weather.visibility_m > 0.0 && eye.xy().dist(pt.xy()) > w.weather.visibility_m { return false }
    !w.terrain.sight(eye, pt).blocked && w.smoke_transmittance(eye, pt) > 0.1
}

/// What of a vehicle at `at` shows over the ground and walls in front of it, seen from `eye`
/// (docs/24 §8): (hull hidden, the height and width shown, m, the height of the middle of what
/// shows above the ground there, m). A tank hull down shows its turret, or its turret and the top
/// of its hull; the gunner judges his chance on that, and lays on the centre of what he sees
/// ("aim at the centre of the visible mass": the rule of every gunnery manual, e.g. FM 17-12,
/// Tank Gunnery, 1977, ch. 7; grade C for the practice). A vehicle whose hull middle is in view
/// is laid on as before (the full silhouette, 1.2 m up). Type unknown: a mid-sized tank's
/// figures (D).
pub fn exposed(w: &World, eye: V3, at: V2, ty: Option<&PlatformType>) -> (bool, f64, f64, f64) {
    let (cl, hh, tuh, hw, tuw) = ty.map_or((0.45, 1.5, 0.8, 3.3, 2.3), |t| (t.hull.clearance_m, t.hull.height_m, t.turret.as_ref().map_or(0.0, |u| u.height_m), t.hull.width_m.min(t.hull.length_m), t.turret.as_ref().map_or(t.hull.width_m, |u| u.width_m)));
    let g = w.ground_at(at);
    let full = (false, hh + tuh, hw, 1.2);
    if !w.terrain.sight(eye, at.with_z(g + cl + 0.5 * hh)).blocked { return full }
    let top = cl + hh + tuh;
    if tuh > 0.1 && w.terrain.sight(eye, at.with_z(g + cl + hh - 0.1)).blocked { return (true, tuh, tuw, top - 0.5 * tuh) }
    let h = 0.5 * hh + tuh;
    (true, h, if tuh > 0.1 { tuw.max(0.5 * (tuw + hw)) } else { hw }, top - 0.5 * h)
}

/// The main guns' armour-piercing rounds with their mounts.
fn ap_mounts<'a>(cat: &'a rb_core::data::Catalogue, ty: &'a PlatformType) -> impl Iterator<Item = (&'a rb_core::platform::MountType, &'a RoundType)> + 'a {
    ty.mounts.iter().filter_map(move |m| match &m.armament { Armament::Gun { rounds, .. } => Some(rounds.iter().map(move |r| (m, cat.round(r.0)))), _ => None }).flatten()
        .filter(|(_, r)| matches!(r.kind, RoundKind::Ap | RoundKind::Apcr | RoundKind::Heat))
}

/// The crew's judgement of a first-round hit (docs/24 §5): a stationary target `h` m high and
/// `w` m wide at `range` m, laid settled from a halt. Short or over: the error of the range
/// estimate (`Gunnery::range_err_at`: the eye or the crew's instrument at that range, a fraction
/// of the range, 1 sd, for a crew of the reference training) times the slope of the
/// round's fall, g R / v^2 with v at 0.9 of the muzzle velocity (the drag-free flight: the
/// crew's rule, not the trajectory the round then flies; grade D), plus the angular error
/// (`lay_settled_mrad` and the mount's dispersion) in both planes; each plane a normal error,
/// hit if within half the target. What the drill books taught as the chance of a hit by range
/// (FM 17-12, 1943; the IDF and Soviet ranging rules after it): the shape, not a table.
pub fn first_round_ph(ty: &PlatformType, m: &rb_core::platform::MountType, rd: &RoundType, range: f64, h: f64, w: f64) -> f64 {
    let g = &ty.gunnery;
    ph_at(ty, m, rd, range, h, w, g.range_err_at(g.skill_ref_months, range))
}

/// The chance of a hit as `first_round_ph` with a range error of `frac` (1 sd, a fraction of
/// the range): the first round's, or a later one's with the bracket closed.
pub fn ph_at(ty: &PlatformType, m: &rb_core::platform::MountType, rd: &RoundType, range: f64, h: f64, w: f64, frac: f64) -> f64 {
    let g = &ty.gunnery;
    let v = 0.9 * rd.muzzle_v.v().max(100.0);
    let sd_range = 9.81 * range * range * frac / (2.0 * v * v);
    let sd_ang = (g.lay_settled_mrad.v().powi(2) + m.dispersion_mrad.v().powi(2)).sqrt() * 1e-3 * range;
    let sd_v = (sd_range * sd_range + sd_ang * sd_ang).sqrt().max(1e-6);
    let p = |half: f64, sd: f64| rb_core::world::erf(half / (sd.max(1e-6) * std::f64::consts::SQRT_2));
    p(0.5 * h, sd_v) * p(0.5 * w, sd_ang)
}

/// The angle of the hull's pitch along `bearing` where the vehicle stands, rad: the ground's rise
/// over the hull's length along that bearing (the hull lies on the ground under its tracks; the
/// vehicle is otherwise drawn and hit level). The vertical laying limits are measured from it.
pub fn hull_tilt(w: &World, pos: V2, len: f64, bearing: f64) -> f64 {
    let u = V2::from_angle(bearing) * (0.5 * len);
    ((w.ground_at(pos + u) - w.ground_at(pos - u)) / len.max(0.1)).atan()
}

/// Can mount `mt` of a vehicle at `pos` be laid on `aim` from `muzzle` (docs/24 §7)? The line's
/// angle above the horizontal less the hull's pitch along it, within the mount's `elev`.
pub fn within_elev(w: &World, ty: &PlatformType, mt: &rb_core::platform::MountType, pos: V2, muzzle: V3, aim: V3) -> bool {
    let Some((lo, hi)) = mt.elev else { return true };
    let d = aim.xy() - muzzle.xy();
    let need = (aim.z - muzzle.z).atan2(d.len().max(0.1));
    let rel = need - hull_tilt(w, pos, ty.hull.length_m, d.angle());
    rel >= lo && rel <= hi
}

/// Is person `i` a crewman of a coarse vehicle who does not perceive (its commander does)?
pub fn inactive_crew(w: &World, i: usize) -> bool {
    let Some(a) = w.aboard.get(i).copied().flatten() else { return false };
    let pl = w.platform(a.platform);
    pl.coarse && crew_rep(w, pl) != Some(PersonId(i as u32))
}

/// Able men aboard a vehicle (the eyes its commander searches for when coarse).
pub fn able_aboard(w: &World, pl: &Platform) -> usize { pl.crew.iter().flatten().filter(|&&c| able(w.person(c)) && w.aboard_of(c).is_some()).count() }

/// The weapon type of a round (its flight), under a synthetic id for the zero tables.
pub fn round_weapon(cat: &rb_core::data::Catalogue, r: RoundTypeId, dispersion_mrad: Param) -> (WeaponType, rb_core::data::WeaponTypeId) {
    let rt = cat.round(r);
    let p = |v: f64, u: &'static str| Param::new(v, u, rb_core::data::Grade::D, "round of a vehicle's gun (docs/14)");
    (WeaponType { name: rt.name, class: WeaponClass::Cannon, bullet_kg: rt.mass_kg, muzzle_v: rt.muzzle_v, bc_g1: rt.bc_g1, dispersion_mrad, capacity: 1,
        cyclic_rpm: p(0.0, "rpm"), min_interval_s: p(0.0, "s"), reload_s: p(0.0, "s"), mass_kg: p(1000.0, "kg"), automatic: false, bipod: false, report_db: rt.report_db,
        battle_zero_m: p(500.0, "m"), tracer_ratio: 1.0, stoppage_per_round: p(0.0, "1/round"), cartridge_kg: rt.mass_kg, extra: Default::default() },
     rb_core::data::WeaponTypeId(0x8000 + r.0))
}

use rb_core::data::{Param, WeaponType};

impl Sim {
    /// Acts that only a man aboard (or boarding) can make; refuses what a man aboard cannot do.
    /// Returns true if the act was handled here.
    pub(super) fn platform_act(&mut self, who: PersonId, act: &Act) -> bool {
        // A towed gun's detachment act on it from their posts (docs/21, `atgun`).
        if self.w.aboard_of(who).is_none() && self.gun_act(who, act) { return true }
        let aboard = self.w.aboard_of(who);
        match *act {
            Act::Board { platform, slot } => { self.board(who, platform, slot); true }
            Act::Dismount => { self.dismount(who); true }
            Act::Hatch(open) => {
                let Some(a) = aboard else { self.refuse(who, "not aboard"); return true };
                let ty = self.w.platform_type(a.platform);
                if !ty.slots[a.slot as usize].hatch { self.refuse(who, "no hatch"); return true }
                self.w.platform_mut(a.platform).hatch_open[a.slot as usize] = open;
                true
            }
            Act::Drive { to, speed } => {
                let Some(a) = aboard else { self.refuse(who, "not aboard"); return true };
                // A negative speed: reverse to the place, hull kept toward the front.
                let pl = self.w.platform(a.platform);
                let ty = self.w.catalogue.platform(pl.ty);
                let driver = pl.crew_in(ty, SlotRole::Driver).filter(|&d| able(self.w.person(d)) && self.w.aboard_of(d).is_some());
                if driver.is_none() { self.refuse(who, "no driver"); return true }
                if !pl.can_move(ty) { self.refuse(who, "immobilised"); return true }
                let to = to.map(|t| self.w.terrain.clamp(t));
                let pm = self.w.platform_mut(a.platform);
                if pm.move_to.is_none_or(|m| to.is_none_or(|t| t.dist(m) > 5.0)) { pm.detour.clear(); }
                pm.move_to = to; pm.speed_cmd = speed.abs(); pm.reversing = speed < 0.0 && to.is_some();
                true
            }
            Act::Traverse(b) => {
                let Some(a) = aboard else { self.refuse(who, "not aboard"); return true };
                let turretless = self.w.platform_type(a.platform).turret.is_none();
                // A turretless hull is turned to bring a gun to bear: the manned gun that needs the
                // least turn, laid on its arc's centre (the bow for an assault gun; a sponson's beam).
                // (A gun off the bow that already bears needs no turn: the hull stays.)
                let (turn, az) = if turretless { self.bearing_gun_az(a.platform, b) } else { (0.0, 0.0) };
                let pm = self.w.platform_mut(a.platform);
                if turretless { if !(turn == 0.0 && az != 0.0) { pm.slew_to = Some(b - az); } } else { pm.turret_to = rb_core::geom::angle_diff(b, pm.heading); }
                true
            }
            Act::FireMount { mount, at, round, rounds } => { self.fire_mount(who, mount as usize, at, round, rounds); true }
            // A man aboard cannot walk, change posture or treat; he fires his own weapon or
            // throws only with his head out of the hatch.
            Act::Move { .. } | Act::March { .. } | Act::Posture(_) | Act::Treat(_) | Act::Strike { .. } if aboard.is_some() => { self.refuse(who, "aboard a vehicle"); true }
            Act::Fire { .. } | Act::ThrowGrenade { .. } | Act::ThrowSmoke { .. } if aboard.is_some_and(|a| !self.w.head_out(self.w.person(who), a)) => { self.refuse(who, "buttoned up"); true }
            _ => false,
        }
    }

    fn board(&mut self, who: PersonId, pid: PlatformId, slot: u8) {
        let t = self.w.t;
        if self.w.aboard_of(who).is_some() { return self.refuse(who, "already aboard") }
        if !self.free(who) { return self.refuse(who, "busy") }
        let Some(pl) = self.w.platforms.get(pid.0 as usize) else { return self.refuse(who, "no such vehicle") };
        let ty = self.w.catalogue.platform(pl.ty);
        let p = self.w.person(who);
        if pl.destroyed || pl.burning.is_some() { return self.refuse(who, "vehicle wrecked") }
        if pl.side != p.side { return self.refuse(who, "not our vehicle") }
        let s = slot as usize;
        if s >= ty.slots.len() || pl.crew[s].is_some() { return self.refuse(who, "seat taken") }
        if p.pos.dist(pl.pos) > 0.5 * ty.hull.length_m.hypot(ty.hull.width_m) + 2.0 { return self.refuse(who, "not at the vehicle") }
        let until = t + ty.slots[s].exit_s.v();
        self.w.platform_mut(pid).crew[s] = Some(who);
        let pm = self.w.person_mut(who);
        pm.busy = Busy::ChangingPosture { until }; pm.move_to = None; pm.vel = V2::ZERO;
        self.plat.pending.push((who, until, Some((pid, slot))));
    }

    fn dismount(&mut self, who: PersonId) {
        let t = self.w.t;
        let Some(a) = self.w.aboard_of(who) else { return self.refuse(who, "not aboard") };
        if self.plat.pending.iter().any(|x| x.0 == who) { return self.refuse(who, "already getting out") }
        let ty = self.w.platform_type(a.platform);
        let p = self.w.person(who);
        let slow = 1.0 + (1.0 - p.body.capacities.mobility).max(0.0) * 2.0;
        let until = t + ty.slots[a.slot as usize].exit_s.v() * slow;
        self.w.person_mut(who).busy = Busy::ChangingPosture { until };
        self.plat.pending.push((who, until, None));
        self.refine_platform(a.platform, "dismount");
    }

    /// The arc centre (rad left of the bow) of the hull gun of `pid` that needs the least turn of
    /// the hull to bear on `bearing`, among those with a man able at them (any, if none is):
    /// the first such gun on a tie: (the turn it needs, rad, its arc centre); (0, 0) with no gun in
    /// the hull (docs/33 §8).
    pub(super) fn bearing_gun_az(&self, pid: PlatformId, bearing: f64) -> (f64, f64) {
        let pl = self.w.platform(pid);
        let ty = self.w.catalogue.platform(pl.ty);
        let manned = |m: &rb_core::platform::MountType| pl.crew[m.operator].is_some_and(|o| able(self.w.person(o)) && self.w.aboard_of(o).is_some());
        let guns: Vec<&rb_core::platform::MountType> = ty.mounts.iter().filter(|m| m.part == Part::Hull && matches!(m.armament, Armament::Gun { .. })).collect();
        let pick = if guns.iter().any(|m| manned(m)) { guns.iter().filter(|m| manned(m)).copied().collect::<Vec<_>>() } else { guns };
        let turn = |m: &rb_core::platform::MountType| (rb_core::geom::angle_diff(bearing, pl.heading + m.arc_az).abs() - m.arc_half).max(0.0);
        pick.into_iter().fold(None, |best: Option<(f64, f64)>, m| { let x = turn(m); if best.is_none_or(|b| x < b.0) { Some((x, m.arc_az)) } else { best } }).unwrap_or((0.0, 0.0))
    }

    fn refine_platform(&mut self, pid: PlatformId, why: &str) {
        let t = self.w.t;
        let pm = self.w.platform_mut(pid);
        pm.refined_at = t;
        if pm.coarse {
            pm.coarse = false;
            self.w.log.push(Event::PlatformState { t, platform: pid, what: format!("refined ({why})") });
            // The crew look at once.
            let crew: Vec<PersonId> = self.w.platform(pid).crew.iter().flatten().copied().collect();
            for c in crew { if let Some(x) = self.wake.get_mut(c.0 as usize) { *x = true; } }
        }
    }

    /// Resolve the aim point of `who` from his belief (P3): (point, height above the ground there).
    fn mount_aim(&self, who: PersonId, at: AimPoint) -> Option<(V2, f64, Option<PlatformId>)> {
        let b = &self.w.person(who).belief;
        match at {
            AimPoint::Area(x) => Some((x, 0.5, None)),
            AimPoint::Contact(k) => match key_platform(k) {
                Some(pid) => b.vehicle(k).filter(|v| v.own_firing_mark()).map(|v| (v.pos, 1.2, Some(pid))),
                None => b.contact(k).map(|c| (c.pos, 0.5, None)),
            },
        }
    }

    pub(super) fn fire_mount(&mut self, who: PersonId, m: usize, at: AimPoint, round: Option<RoundTypeId>, rounds: u32) {
        let t = self.w.t;
        // A man serving a towed gun on foot (docs/21): its layer and the loading by the men left.
        let served = if self.w.aboard_of(who).is_none() { super::atgun::serve(&self.w, who) } else { None };
        let Some(pid) = self.w.aboard_of(who).map(|a| a.platform).or(served.map(|s| s.0)) else { return self.refuse(who, "not aboard") };
        let pl = self.w.platform(pid);
        let ty = self.w.catalogue.platform(pl.ty).clone();
        if m >= ty.mounts.len() { return self.refuse(who, "no such mount") }
        let mt = &ty.mounts[m];
        let is_gun = matches!(mt.armament, Armament::Gun { .. });
        if pl.destroyed { return self.refuse(who, "vehicle wrecked") }
        if is_gun && !pl.gun_ok(&ty) { return self.refuse(who, "gun out of action") }
        if let Some(g) = &pl.gun { if g.mode != GunMode::InAction { return self.refuse(who, "not in action") } if pl.slew_to.is_some() { return self.refuse(who, "shifting the trail") } }
        let Some(op) = served.map(|s| s.1).or(pl.crew[mt.operator]).filter(|&o| able(self.w.person(o)) && (served.is_some() || self.w.aboard_of(o).is_some())) else { return self.refuse(who, "nobody at the gun") };
        if self.w.person(op).nerve.state == NerveState::Broken { return self.refuse(who, "gunner broken") }
        let Some((aim2, h, _target_pl)) = self.mount_aim(who, at) else { return self.refuse(who, "unknown contact") };
        // A guided missile (docs/66, `kernel/guided`): one in flight per operator; flown, not led.
        let guided = matches!(mt.armament, Armament::Gun { .. }) && pl.mounts[m].loaded.or(round).is_some_and(|r| self.w.catalogue.round(r).guidance.is_some());
        if guided && self.w.missiles.guiding(pid, m as u8) { return self.refuse(who, "guiding a missile") }
        // Launched only at what the operator himself sees (docs/66 §1.1), not on another's report.
        if guided && !super::guided::operator_sees(&self.w, op, _target_pl.map_or(rb_core::guided::MissileTarget::Point(aim2), rb_core::guided::MissileTarget::Platform)) { return self.refuse(who, "the operator cannot see the target") }
        let g0 = self.w.ground_at(pl.pos);
        let muzzle = { let x = pl.to_world(&ty, mt.part, mt.at); V3::new(x.x, x.y, x.z + g0) };
        // A vehicle seen moving (docs/21 §2): the layer tracks it in his sight while he lays (its
        // present place, not the last perception), and the lead he gives it is judged by eye:
        // the rounds fly in no time here (the ballistics are a ray at the instant of the shot),
        // so the lead enters only as its error, 30 % of the lead (velocity x flight time at 0.9
        // MV), 1 sd, drawn per lay (grade D: leads by apparent speed, FM 17-12, 1943). Before,
        // a gun aimed at where the vehicle was last perceived, up to a second behind: 0 hits in
        // 40 rounds of Pak 40 and 57 mm at tanks crossing at 600-700 m (drill-atgun-column).
        let aim2 = match _target_pl {
            Some(tp) if !guided && self.w.person(who).belief.vehicle(platform_key(tp)).is_some_and(|v| v.visible) && self.w.platform(tp).speed.abs() > 0.5 => {
                let tpl = self.w.platform(tp);
                let vel = V2::from_angle(tpl.heading) * tpl.speed;
                let mv = match &mt.armament { Armament::Gun { .. } => pl.mounts[m].loaded.or(round).map_or(700.0, |r| self.w.catalogue.round(r).muzzle_v.v()), Armament::Mg { weapon, .. } => self.w.catalogue.weapon(*weapon).muzzle_v.v() };
                let tof = tpl.pos.dist(muzzle.xy()) / (0.9 * mv.max(100.0));
                let mut r = self.rng(&[tag::PLATFORM, 0x1EAD, pid.0 as u64, m as u64, (pl.mounts[m].laid_since * 10.0) as u64]);
                tpl.pos + vel * (tof * r.gauss(0.0, ty.gunnery.lead_err.v()))
            }
            _ => aim2,
        };
        // Laid on the centre of what he sees of a vehicle hull down (`exposed`).
        let h = match _target_pl { Some(tp) => { let tpl = self.w.platform(tp); let e = exposed(&self.w, muzzle, aim2, Some(self.w.catalogue.platform(tpl.ty))); if e.0 { e.3 } else { h } } None => h };
        let bearing = (aim2 - muzzle.xy()).angle();
        let range = aim2.dist(muzzle.xy());
        if guided {
            let gd = self.w.catalogue.round(pl.mounts[m].loaded.or(round).unwrap()).guidance.unwrap();
            if range < gd.min_m.v() { return self.refuse(who, "inside the missile's minimum range") }
            if range > gd.max_m.v() { return self.refuse(who, "beyond the missile's range") }
        }
        // The gun's vertical limits from the pitched hull (docs/24 §7).
        if !within_elev(&self.w, &ty, mt, pl.pos, muzzle, aim2.with_z(self.w.ground_at(aim2) + h)) { return self.refuse(who, "beyond the gun's elevation or depression") }
        // The turret must be on the bearing (it is ordered round); a hull mount within its arc.
        if mt.part == Part::Turret {
            let off = rb_core::geom::angle_diff(bearing, pl.turret_bearing());
            if off.abs() > 0.03 {
                self.w.platform_mut(pid).turret_to = rb_core::geom::angle_diff(bearing, self.w.platform(pid).heading);
                return self.refuse(who, "traversing");
            }
        } else if rb_core::geom::angle_diff(bearing, pl.heading + mt.arc_az).abs() > mt.arc_half {
            // A gun in the hull (an assault gun, a sponson, a hull gun beside a turret) is laid
            // beyond its arc by slewing the hull, its arc's centre onto the target.
            if is_gun { self.w.platform_mut(pid).slew_to = Some(bearing - mt.arc_az); return self.refuse(who, "slewing") }
            return self.refuse(who, "outside the mount's arc")
        }
        if mt.head_out && !self.w.head_out(self.w.person(op), Aboard { platform: pid, slot: mt.operator as u8 }) { return self.refuse(who, "buttoned up") }
        let ms = &pl.mounts[m];
        if t < ms.ready_at { return self.refuse(who, "loading") }
        // Laying on a new target: an estimate of its range (eye estimation), then the lay settles.
        let lay_s = match &mt.armament { Armament::Gun { lay_s, .. } => lay_s.v(), Armament::Mg { .. } => 1.0 };
        if ms.laid_on != Some(at) {
            let mut r = self.rng(&[tag::PLATFORM, 0x1A7, self.w.tick, pid.0 as u64, m as u64]);
            // His range error by his training (docs/24 §6; the 1944 packs: the same for all).
            // (by eye, or by the instrument he has where it reaches: `Gunnery::range_err_at`)
            let re = ty.gunnery.range_err_at(self.w.person(op).skills.training_months, range);
            let err = r.gauss(0.0, if is_gun { re } else { re * 0.5 });
            let msm = &mut self.w.platform_mut(pid).mounts[m];
            msm.laid_on = Some(at); msm.laid_since = t; msm.range_err = err; msm.shots_at_target = 0; msm.sensed = 0;
            if is_gun { return self.refuse(who, "laying") }
        }
        let pl = self.w.platform(pid);
        let ms = &pl.mounts[m];
        let opp = self.w.person(op);
        let handling = opp.body.capacities.weapon_handling().max(0.2);
        if is_gun && t - ms.laid_since < lay_s / handling { return self.refuse(who, "laying") }
        // Which round: the one asked for (loaded next if another is in the breech), else the one in it.
        let (weapon, wid, n, class, kind, rid) = match &mt.armament {
            Armament::Gun { load_s, .. } => {
                if let Some(want) = round {
                    if ms.loaded != Some(want) {
                        if !ms.stowed.iter().any(|&(r, k)| r == want && k > 0) { return self.refuse(who, "no rounds of that type") }
                        let pm = self.w.platform_mut(pid);
                        let msm = &mut pm.mounts[m];
                        if let Some(old) = msm.loaded.take() { if let Some(e) = msm.stowed.iter_mut().find(|e| e.0 == old) { e.1 += 1; } }
                        if let Some(e) = msm.stowed.iter_mut().find(|e| e.0 == want) { e.1 -= 1; }
                        msm.loaded = Some(want);
                        msm.ready_at = t + load_s.v();
                        return self.refuse(who, "loading");
                    }
                }
                let Some(r) = ms.loaded else { return self.refuse(who, "out of ammunition") };
                let (wt, wid) = round_weapon(&self.w.catalogue, r, mt.dispersion_mrad);
                (wt, wid, 1, WeaponClass::Cannon, Some(self.w.catalogue.round(r).kind), Some(r))
            }
            Armament::Mg { weapon, .. } => {
                if ms.belt == 0 { return self.refuse(who, "out of ammunition") }
                // The round-to-round dispersion of a mounted MG is the mount's, not the gun's on
                // its bipod or tripod: a coaxial gun in the gun cradle, a ball-mounted bow gun
                // laid without a sight by its tracer, a pintle gun fired from a hatch each throw
                // their own cone (`Mount::dispersion_mrad`, platforms.toml). Before, the mount's
                // value was read but not used for MGs.
                let mut wt = self.w.catalogue.weapon(*weapon).clone();
                wt.dispersion_mrad = mt.dispersion_mrad;
                let c = wt.class;
                (wt, *weapon, rounds.clamp(1, ms.belt).min(50), c, None, None)
            }
        };
        // His laying error: settling from LAY_START to LAY_SETTLED, worse on the move, with
        // hurt hands or under fire.
        let since = t - ms.laid_since;
        let moving = pl.speed.abs() > 0.5;
        let gy = &ty.gunnery;
        let sd = (gy.lay_settled_mrad.v() + (gy.lay_start_mrad.v() - gy.lay_settled_mrad.v()) * (-3.0 * since / lay_s.max(0.1)).exp()) * if moving { gy.moving_mult.v() } else { 1.0 }
            / handling * (1.0 + 0.5 * opp.nerve.suppression.min(4.0)) * gy.skill_k(opp.skills.training_months);
        let range_est = range * (1.0 + ms.range_err).max(0.3);
        let aim = aim2.with_z(self.w.ground_at(aim2) + h);
        let loader_f = if let Some(s) = served { s.2 / self.w.person(op).body.capacities.weapon_handling().max(0.3) } else { match mt.loader.and_then(|l| pl.crew[l]) { Some(l) if able(self.w.person(l)) && self.w.aboard_of(l).is_some() => 1.0 / self.w.person(l).body.capacities.weapon_handling().max(0.3), _ => 2.5 } };
        if let (true, Some(r)) = (guided, rid) { return self.launch_missile(op, pid, m, r, _target_pl, aim2, muzzle, &ty) }
        let req = MountShot { shooter: op, platform: pid, weapon: weapon.clone(), weapon_id: wid, muzzle, aim, range_est_m: range_est, sd_mrad: sd, rounds: n, burst_step_mrad: 1.0, impact_fuze: kind == Some(RoundKind::He) };
        let mut rng = self.rng(&[tag::PLATFORM, self.w.tick, pid.0 as u64, m as u64]);
        let t0 = self.tic();
        let mut outcomes = if self.w.blank_fire { vec![] } else { self.models.ballistics.fire_mount(&self.w, &req, &mut rng) };
        self.toc(Stage::Ballistics, t0);
        // Book the shot: rounds used, the next round loaded, the bracket closing if the crew saw
        // where the round struck (`strike_seen`; a strike on the vehicle laid on is seen).
        let seen = outcomes.iter().any(|o| o.platform.as_ref().is_some_and(|s| Some(s.platform) == _target_pl) || o.end.is_some_and(|e| strike_seen(&self.w, muzzle, e)));
        {
            let pm = self.w.platform_mut(pid);
            pm.last_fired = t;
            let msm = &mut pm.mounts[m];
            if seen { msm.range_err *= ty.gunnery.bracket_keep.v(); msm.sensed += 1; }
            msm.shots_at_target += 1;
            match &mt.armament {
                Armament::Gun { load_s, .. } => {
                    let cur = msm.loaded.take();
                    let next = cur.filter(|c| msm.stowed.iter().any(|e| e.0 == *c && e.1 > 0)).or_else(|| msm.stowed.iter().find(|e| e.1 > 0).map(|e| e.0));
                    if let Some(nx) = next { if let Some(e) = msm.stowed.iter_mut().find(|e| e.0 == nx) { e.1 -= 1; } msm.loaded = Some(nx); }
                    msm.ready_at = t + load_s.v() * loader_f;
                }
                Armament::Mg { .. } => {
                    msm.belt -= n;
                    let cyc = weapon.cyclic_rpm.v().max(1.0);
                    msm.ready_at = t + n as f64 * 60.0 / cyc + 0.3;
                }
            }
        }
        let db = weapon.report_db.v();
        self.w.noise.recent.push(Sound { pos: muzzle.xy(), db_1m: db, t, source: Some(op), kind: SoundKind::Shot });
        self.stimuli.push(Stimulus::Shot { shooter: op, from: muzzle.xy(), class, db_1m: db });
        self.w.log.push(Event::PlatformShot { t, platform: pid, mount: m as u8, by: op, round: weapon.name, from: muzzle.xy(), aim: aim2 });
        self.w.person_mut(op).nerve.last_fire_t = t;
        self.w.person_mut(op).last_shot_t = t;
        // A shot holes the walls it goes through (structures; only with `walls_damage`).
        if matches!(kind, Some(RoundKind::Ap | RoundKind::Apcr)) && self.w.terrain.rules.walls_damage {
            let cal = self.w.catalogue.round(rid.unwrap()).calibre_mm;
            for o in &outcomes {
                let Some(end) = o.end else { continue };
                let d = rb_effects::structures::shot_through(&mut self.w.terrain, muzzle, end, cal);
                self.walls_damaged(d);
            }
        }
        // A high-explosive round bursts where it ends (on the ground, a wall or a vehicle).
        if kind == Some(RoundKind::He) {
            let rt = self.w.catalogue.round(rid.unwrap()).clone();
            if let Some(frag) = rt.frag {
                let mut extra = vec![];
                for o in &outcomes {
                    let Some(end) = o.end else { continue };
                    extra.extend(self.he_burst(op, end, &rt, &frag, o.platform.as_ref().map(|s| s.platform), &mut rng));
                }
                outcomes.extend(extra);
            }
        }
        if self.defer_rounds { self.deferred_rounds.push((op, muzzle.xy(), class, outcomes, rng)); } else { self.resolve_rounds(op, muzzle.xy(), class, outcomes, &mut rng); }
    }

    /// A burst of an HE round (or a warhead) at `at`: its fragments (returned, to resolve with
    /// the shot), the sound and the blast, and its effect on external parts of vehicles close by.
    pub(super) fn he_burst(&mut self, by: PersonId, at: V3, rt: &RoundType, frag: &rb_core::data::FragSpec, _on: Option<PlatformId>, rng: &mut Rng) -> Vec<RoundOutcome> {
        let t = self.w.t;
        // A round that struck something standing (a wall, a vehicle) bursts on its near face at
        // the height it struck; one that struck the ground bursts there (the fragment model's
        // burst height). The wall then shields what is behind it (docs/14 §2).
        let g = self.w.ground_at(at.xy());
        let from = self.w.person(by).pos;
        let (xy, f2) = if at.z - g > frag.burst_height_m.v() + 0.05 {
            let mut f2 = *frag;
            f2.burst_height_m = rb_core::data::Param::new(at.z - g, "m", rb_core::data::Grade::D, "burst on the face struck (docs/14)");
            (at.xy() - (at.xy() - from).norm() * 0.3, f2)
        } else { (at.xy(), *frag) };
        let outs = if self.w.blank_fire { vec![] } else { self.models.ballistics.shell(&self.w, by, xy, &f2, rng) };
        // Walls near the burst take its blast (structures; only with `walls_damage`).
        if !self.w.blank_fire && self.w.terrain.rules.walls_damage {
            let d = rb_effects::structures::blast(&mut self.w.terrain, xy.with_z(at.z), rt.filler_kg);
            self.walls_damaged(d);
        }
        let db = 185.0;
        self.w.noise.recent.push(Sound { pos: at.xy(), db_1m: db, t, source: Some(by), kind: SoundKind::Explosion });
        self.stimuli.push(Stimulus::Blast { at: at.xy(), db_1m: db });
        self.w.log.push(Event::Detonation { t, at: at.xy() });
        for i in 0..self.w.platforms.len() {
            if self.w.platforms[i].pos.dist(at.xy()) > 6.0 { continue }
            let hit = rb_effects::armour::blast_outside(&self.w, i, at, rt.filler_kg, rng);
            let pid = self.w.platforms[i].id;
            for c in hit {
                let name = self.w.platform_type(pid).components[c].name;
                self.disable(pid, c, false, &format!("{name} by blast"));
            }
            // The crew feel it (shock, nerve).
            self.crew_shock(pid, by, 1.5, at.xy());
        }
        outs
    }

    /// Log the walls damaged (structures) and let the men's maps know (the terrain version moved).
    pub(super) fn walls_damaged(&mut self, d: Vec<rb_effects::structures::Damage>) {
        let t = self.w.t;
        for x in d { self.w.log.push(Event::WallDamaged { t, at: x.at, state: x.state, open_m: x.open_m }); }
    }

    fn crew_shock(&mut self, pid: PlatformId, by: PersonId, miss_m: f64, from: V2) {
        let crew: Vec<PersonId> = self.w.platform(pid).crew.iter().flatten().copied().filter(|&c| self.w.aboard_of(c).is_some()).collect();
        for c in crew { self.stimuli.push(Stimulus::NearMiss { shooter: by, victim: c, miss_m, supersonic: true, from }); }
    }

    /// Disable component `c` of a vehicle (and set it alight).
    fn disable(&mut self, pid: PlatformId, c: usize, fire: bool, why: &str) {
        let t = self.w.t;
        let ty = self.w.platform_type(pid).clone();
        let pl = self.w.platform_mut(pid);
        let was_move = pl.can_move(&ty);
        let was_gun = pl.gun_ok(&ty);
        let already = pl.components[c] == CompState::Destroyed;
        pl.components[c] = CompState::Destroyed;
        let mut notes = vec![why.to_string()];
        // A holed fuel tank leaks its share of what is aboard (the type's fuel split evenly
        // over its fuel components).
        if !already && ty.components[c].kind == ComponentKind::Fuel && pl.fuel_l.is_finite() {
            let n = ty.components.iter().filter(|x| x.kind == ComponentKind::Fuel).count().max(1) as f64;
            pl.fuel_leak_l += pl.fuel_l / n;
            notes.push("fuel leaking".into());
        }
        if !pl.can_move(&ty) && was_move { notes.push("mobility kill".into()); pl.move_to = None; }
        if !pl.gun_ok(&ty) && was_gun { notes.push("firepower kill".into()); }
        if fire && pl.burning.is_none() {
            pl.burning = Some(t);
            notes.push(format!("{} fire", ty.components[c].name));
        }
        for n in notes { self.w.log.push(Event::PlatformState { t, platform: pid, what: n }); }
        if fire && ty.components[c].kind == ComponentKind::Ammo {
            let mut r = self.rng(&[tag::PLATFORM, 0xA770, pid.0 as u64, self.w.tick]);
            if r.chance(ty.ammo_fire.explode_p.v()) { self.catastrophe(pid, &mut r); }
        }
    }

    /// The ammunition goes up: the vehicle is gutted and the men still in it die or are
    /// terribly burned.
    /// Who set a vehicle burning or blew it up: the firer of the last round through its armour
    /// (burns and the explosion are put down to him, so kill causes read right; docs/14).
    fn fire_cause(&self, pid: PlatformId) -> Option<PersonId> {
        self.w.platform(pid).impacts.last_perforation.map(|h| h.by)
    }

    fn catastrophe(&mut self, pid: PlatformId, rng: &mut Rng) {
        let t = self.w.t;
        let by = self.fire_cause(pid);
        if self.w.platform(pid).destroyed { return }
        let pm = self.w.platform_mut(pid);
        pm.destroyed = true; pm.burning.get_or_insert(t); pm.move_to = None; pm.speed = 0.0;
        self.w.log.push(Event::PlatformState { t, platform: pid, what: "destroyed (ammunition exploded)".into() });
        let crew: Vec<PersonId> = self.w.platform(pid).crew.iter().flatten().copied().filter(|&c| self.w.aboard_of(c).is_some() && !self.w.person(c).body.dead).collect();
        // one blast each (rb-effects body AIS_BLAST; was three 3 kJ burns off the grenade table)
        for c in crew {
            let shooter = by.unwrap_or(c);
            let hit = rb_core::ports::Hit { shooter, victim: c, region: [Region::Thorax, Region::Head, Region::Abdomen][rng.u64() as usize % 3], mechanism: Mechanism::Blast, energy_j: 3000.0, velocity: 0.0, range_m: 0.0 };
            self.w.log.push(Event::Hit { t, shooter, victim: c, region: hit.region, energy_j: hit.energy_j, range_m: 0.0 });
            self.models.body.apply_hit(&mut self.w, &hit, rng);
        }
    }

    /// A round struck a vehicle: the armour, the effects behind it, the record of the hit.
    pub(super) fn platform_strike(&mut self, s: PlatformStrike, rng: &mut Rng) {
        let t = self.w.t;
        let pid = s.platform;
        let d = rb_effects::armour::defeat(&self.w, &s);
        let aft = rb_effects::armour::aftermath(&self.w, &s, &d, rng);
        // (the weapon that fired the bullet: a mount's MG, not the layer's own pistol)
        let rname = s.round.map_or(s.weapon, |r| self.w.catalogue.round(r).name);
        self.w.log.push(Event::PlatformHit { t, platform: pid, by: s.shooter, round: rname, part: s.part, face: s.face, los_mm: d.los_mm, pen_mm: d.pen_mm, perforated: d.perforated, range_m: s.range_m });
        let big = s.round.is_some_and(|r| self.w.catalogue.round(r).calibre_mm >= 20.0);
        if big || d.perforated { self.refine_platform(pid, "hit"); }
        let from = self.w.person(s.shooter).pos;
        self.crew_shock(pid, s.shooter, if d.perforated { 0.3 } else if big { 1.0 } else { 3.0 }, from);
        for h in &aft.wounds {
            // (a dead crewman is not hit again: as in `rb_effects::ballistics`)
            if self.w.person(h.victim).body.dead { continue }
            self.w.log.push(Event::Hit { t, shooter: h.shooter, victim: h.victim, region: h.region, energy_j: h.energy_j, range_m: h.range_m });
            self.stimuli.push(Stimulus::Hit { shooter: h.shooter, victim: h.victim, region: h.region });
            self.loose_dirty = true;
            self.models.body.apply_hit(&mut self.w, h, rng);
        }
        // The hit is on the record before what it sets off, so a fire or explosion it causes is
        // put down to its firer (`fire_cause`), not to the victims (docs/65 §65.18.2).
        let rec = PlatformHit { t, by: s.shooter, round: rname, at: s.local, part: s.part, face: s.face, plate_mm: d.plate_mm, obliquity: d.obliquity, los_mm: d.los_mm, pen_mm: d.pen_mm,
            perforated: d.perforated, range_m: s.range_m, nearest: aft.nearest, effects: aft.notes.clone() };
        self.w.platform_mut(pid).record_hit(rec);
        let ty = self.w.platform_type(pid).clone();
        for &(c, fire) in &aft.components { self.disable(pid, c, fire, &format!("{} hit", ty.components[c].name)); }
        let pm = self.w.platform_mut(pid);
        // A range target is called knocked out at its first perforation (the umpire's rule).
        if pm.target && d.perforated && !pm.knocked_out {
            record_knockout(&mut self.w, pid, KnockoutRule::TargetPerforated);
            self.w.log.push(Event::PlatformState { t, platform: pid, what: "knocked out (range target perforated)".into() });
        }
    }

    /// One tick of every vehicle: boardings and dismounts that are done, movement, turret, the
    /// crew carried, fires, knock-outs and the fidelity policy.
    pub(super) fn platforms_step(&mut self, dt: f64) {
        let t = self.w.t;
        if self.w.aboard.len() < self.w.persons.len() { self.w.aboard.resize(self.w.persons.len(), None); }
        // Boarding and getting out.
        let due: Vec<(PersonId, Time, Option<(PlatformId, u8)>)> = { let (d, k): (Vec<_>, Vec<_>) = std::mem::take(&mut self.plat.pending).into_iter().partition(|x| x.1 <= t); self.plat.pending = k; d };
        for (who, _, b) in due {
            match b {
                Some((pid, slot)) => {
                    if !self.w.person(who).can_act() { self.w.platform_mut(pid).crew[slot as usize] = None; continue }
                    self.w.aboard[who.0 as usize] = Some(Aboard { platform: pid, slot });
                    let pm = self.w.person_mut(who);
                    pm.posture = Posture::Kneeling; pm.busy = Busy::Free;
                    self.w.log.push(Event::Boarded { t, who, platform: pid, slot });
                    self.refine_platform(pid, "boarding");
                }
                None => {
                    let Some(a) = self.w.aboard_of(who) else { continue };
                    if !self.w.person(who).can_act() { continue }
                    let out = dismount_spot(&self.w, a);
                    let pid = a.platform;
                    self.w.platform_mut(pid).crew[a.slot as usize] = None;
                    self.w.aboard[who.0 as usize] = None;
                    let pm = self.w.person_mut(who);
                    pm.pos = out; pm.posture = Posture::Kneeling; pm.busy = Busy::Free; pm.move_to = None; pm.vel = V2::ZERO;
                    self.w.log.push(Event::Dismounted { t, who, platform: pid });
                    self.loose_dirty = true;
                }
            }
        }
        for i in 0..self.w.platforms.len() { self.platform_move(i, dt); }
        self.guns_step(dt);
        // Fires and knock-outs.
        for i in 0..self.w.platforms.len() {
            let pid = self.w.platforms[i].id;
            if let Some(since) = self.w.platforms[i].burning {
                let mut r = self.rng(&[tag::PLATFORM, 0xB0B, i as u64, self.w.tick]);
                let crew: Vec<PersonId> = self.w.platforms[i].crew.iter().flatten().copied().filter(|&c| self.w.aboard_of(c).is_some() && !self.w.person(c).body.dead).collect();
                let by = self.fire_cause(pid);
                for c in crew {
                    if r.chance(BURN_RATE_S * dt) {
                        let shooter = by.unwrap_or(c);
                        let hit = rb_core::ports::Hit { shooter, victim: c, region: [Region::ArmL, Region::ArmR, Region::Head, Region::Thorax, Region::LegL][r.u64() as usize % 5], mechanism: Mechanism::Burn, energy_j: 200.0, velocity: 0.0, range_m: 0.0 };
                        self.w.log.push(Event::Hit { t, shooter, victim: c, region: hit.region, energy_j: hit.energy_j, range_m: 0.0 });
                        self.models.body.apply_hit(&mut self.w, &hit, &mut r);
                    }
                }
                if t - since > self.w.catalogue.platform(self.w.platforms[i].ty).ammo_fire.cook_off_s.v() && !self.w.platforms[i].destroyed { self.catastrophe(pid, &mut r); }
            }
            let pl = &self.w.platforms[i];
            if pl.knocked_out { continue }
            if let Some(rule) = knockout_rule(&self.w, pl) {
                record_knockout(&mut self.w, pid, rule);
                self.w.platforms[i].move_to = None;
                self.w.log.push(Event::PlatformState { t, platform: pid, what: "knocked out".into() });
            }
        }
        if self.w.tick % self.periods.fidelity == 0 { self.platform_policy(); }
    }

    /// Coarse or fine (docs/14 §5): fine while an able enemy on foot is near, after a hit,
    /// boarding or dismounting, or with a seat aboard; else coarse.
    fn platform_policy(&mut self) {
        let t = self.w.t;
        for i in 0..self.w.platforms.len() {
            let pl = &self.w.platforms[i];
            let near = self.w.persons.iter().any(|p| p.side != pl.side && able(p) && self.w.aboard_of(p.id).is_none() && p.pos.dist_le(pl.pos, REFINE_FOOT_M));
            let seat = pl.crew.iter().flatten().any(|c| self.seats.contains(c));
            let busy = self.plat.pending.iter().any(|x| pl.crew.contains(&Some(x.0)));
            let want_fine = near || seat || busy || t - pl.refined_at < REFINE_HIT_S || !self.policy.enabled;
            let pid = pl.id;
            if want_fine && pl.coarse { self.refine_platform(pid, if near { "infantry near" } else if seat { "seat" } else { "recent" }); }
            else if !want_fine && !pl.coarse {
                self.w.platforms[i].coarse = true;
                self.w.log.push(Event::PlatformState { t, platform: pid, what: "coarsened".into() });
            }
        }
    }

    /// Terrain speed of a vehicle at `p` heading `dir` (going and slope, `platform_route`): read
    /// at the hull's front; a hull already in ground it cannot cross creeps out of it.
    fn terrain_speed(&self, ty: &PlatformType, p: V2, dir: V2) -> f64 {
        let t = &self.w.terrain;
        let front = t.clamp(p + dir * (0.5 * ty.hull.length_m));
        let v = super::platform_route::ground_speed(t, ty, front, dir);
        if v > 0.0 { return v }
        if super::platform_route::ground_speed(t, ty, p, dir) <= 0.0 { super::platform_route::CREEP_MPS } else { 0.0 }
    }

    fn platform_move(&mut self, i: usize, dt: f64) {
        // A towed gun is moved by its men (`guns_step`, docs/21 §2), never driven. Before, this
        // also carried it along its heading at the speed the men gave it (no driver, accel 0:
        // the speed never decayed); run trail first, that undid their push every tick and it
        // crept 2-3 m (drill-atgun-column: no "moved by hand" in 16 runs).
        if self.w.platforms[i].gun.is_some() { return }
        let t = self.w.t;
        let ty = self.w.catalogue.platform(self.w.platforms[i].ty).clone();
        let pid = self.w.platforms[i].id;
        // Turret.
        {
            let pl = &mut self.w.platforms[i];
            if ty.turret.is_some() && pl.gun_ok(&ty) {
                let d = rb_core::geom::angle_diff(pl.turret_to, pl.turret_az);
                let step = ty.mobility.turret_rad_s.v() * dt;
                pl.turret_az = rb_core::geom::angle_diff(pl.turret_az + d.clamp(-step, step), 0.0);
            }
        }
        let pl = &self.w.platforms[i];
        let driver_ok = pl.crew_in(&ty, SlotRole::Driver).is_some_and(|d| able(self.w.person(d)) && self.w.aboard_of(d).is_some());
        let mut v_target = 0.0;
        let mut heading = pl.heading;
        let accel = ty.mobility.accel_mps2.v();
        let mobile = driver_ok && pl.can_move(&ty) && !pl.knocked_out && pl.fuel_l > 0.0;
        // Its route: planned round costly going and walls when it is sent somewhere new
        // (`platform_route`), dropped when it has nowhere to go.
        match pl.move_to {
            Some(dest) if mobile && pl.route_for.is_none_or(|r| r.dist(dest) > super::platform_route::REPLAN_M) => {
                let route = super::platform_route::plan(&self.w.terrain, &ty, pl.pos, dest);
                let pm = &mut self.w.platforms[i];
                pm.route = route; pm.route_for = Some(dest);
            }
            None if pl.route_for.is_some() => { let pm = &mut self.w.platforms[i]; pm.route.clear(); pm.route_for = None; }
            _ => {}
        }
        let pl = &self.w.platforms[i];
        // The next point: the first waypoint of a detour round a wall, else of its route, else the destination.
        if mobile && pl.detour.first().is_some_and(|w0| w0.dist(pl.pos) < 3.0) { self.w.platforms[i].detour.remove(0); }
        let pl = &self.w.platforms[i];
        if mobile && pl.detour.is_empty() && pl.route.len() > 1 && pl.route.first().is_some_and(|w0| w0.dist(pl.pos) < 4.0) { self.w.platforms[i].route.remove(0); }
        let pl = &self.w.platforms[i];
        let rev = pl.reversing;
        let ways = !pl.detour.is_empty() || pl.route.len() > 1;
        let target = if pl.move_to.is_some() { pl.detour.first().copied().or(pl.route.first().copied()).or(pl.move_to) } else { None };
        if let (Some(dest), true) = (target, mobile) {
            let d = dest - pl.pos;
            let dist = d.len();
            if dist < 1.5 && !ways { let pm = &mut self.w.platforms[i]; pm.move_to = None; pm.reversing = false; pm.route.clear(); } else {
                // Reversing: the hull's rear toward the place.
                let want = if rev { (V2::ZERO - d).angle() } else { d.angle() };
                let dh = rb_core::geom::angle_diff(want, heading);
                let step = ty.mobility.turn_rad_s.v() * dt;
                heading += dh.clamp(-step, step);
                let dir = V2::from_angle(heading);
                let cmd = if rev { ty.mobility.reverse_mps.v() } else if pl.speed_cmd > 0.0 { pl.speed_cmd } else { f64::INFINITY };
                v_target = self.terrain_speed(&ty, pl.pos, if rev { V2::ZERO - dir } else { dir }).min(cmd).min((2.0 * accel * dist.max(if ways { 10.0 } else { 0.0 })).sqrt());
                // Turning hard: it slows to pivot (grade D).
                if dh.abs() > 0.8 { v_target *= 0.2; } else if dh.abs() > 0.3 { v_target *= 0.6; }
                if rev { v_target = -v_target; }
            }
        } else if let (Some(b), true, None) = (pl.slew_to, mobile, pl.move_to) {
            // An assault gun slews its hull onto the gun's bearing, pivoting in place.
            let dh = rb_core::geom::angle_diff(b, heading);
            let step = ty.mobility.turn_rad_s.v() * dt;
            heading += dh.clamp(-step, step);
            if dh.abs() <= step { self.w.platforms[i].slew_to = None; }
        }
        let pl = &self.w.platforms[i];
        let mut speed = pl.speed + (v_target - pl.speed).clamp(-2.0 * accel * dt, accel * dt);
        if speed.abs() < 1e-3 { speed = 0.0; }
        let dir = V2::from_angle(heading);
        let mut next = pl.pos + dir * (speed * dt);
        // Walls: the hull's front crossing a wall. A low one is climbed slowly; one it can push
        // through (a hedge) holds it for the breach time, then a gap is cut; any other stops it.
        let half = 0.5 * ty.hull.length_m;
        let mut blocked: Option<usize> = None;
        if speed != 0.0 && !self.w.terrain.walls.is_empty() {
            let sg = speed.signum();
            let (a, b) = (pl.pos + dir * (half * sg), next + dir * ((half + 0.3) * sg));
            let mut hit: Option<(usize, f64, rb_core::terrain::Material)> = None;
            self.w.terrain.for_walls_crossing(a, b, |wi, w| {
                if rb_core::geom::seg_intersect(a, b, w.a, w.b).is_some() && hit.is_none_or(|h| w.height_m > h.1) { hit = Some((wi, w.height_m, w.material)); }
            });
            // A wall it cannot cross between its centre and its front: the hull would be through
            // it. The front alone is tested above, and a hull pivoting at a corner swung its
            // front past a house wall, then drove its centre in after it (Montcornet 1940: five
            // R35s shut inside OSM building outlines for good, docs/67 §67.14).
            if hit.is_none_or(|h| super::platform_route::wall_pass(&ty, &self.w.terrain.walls[h.0]) != super::platform_route::WallPass::Block) {
                let c = pl.pos;
                self.w.terrain.for_walls_crossing(c, b, |wi, w| {
                    if super::platform_route::wall_pass(&ty, w) == super::platform_route::WallPass::Block && rb_core::geom::seg_intersect(c, b, w.a, w.b).is_some() { hit = Some((wi, w.height_m, w.material)); }
                });
            }
            if let Some((wi, _, mat)) = hit {
                let pass = super::platform_route::wall_pass(&ty, &self.w.terrain.walls[wi]);
                if pass == super::platform_route::WallPass::Climb { speed = speed.clamp(-CLIMB_MPS, CLIMB_MPS); next = pl.pos + dir * (speed * dt); }
                else if let (super::platform_route::WallPass::Cut(secs) | super::platform_route::WallPass::Push(secs), true) = (pass, speed > 0.0) {
                    match self.w.platforms[i].breaching {
                        Some((w0, done)) if w0 == wi && t >= done => {
                            let w = self.w.terrain.walls[wi].clone();
                            let at = { let (_, u) = rb_core::geom::seg_intersect(a, b, w.a, w.b).unwrap_or((0.0, 0.5)); w.a.lerp(w.b, u) };
                            // A hedge is cut through (a gap); masonry is pushed down (rubble, structures).
                            if let super::platform_route::WallPass::Push(_) = pass { rb_effects::structures::pushed_through(&mut self.w.terrain, &w, at, ty.hull.width_m + 1.0); }
                            else { self.w.terrain.cut_gaps(mat, &[at], ty.hull.width_m + 1.0); }
                            self.w.platforms[i].breaching = None;
                            self.w.log.push(Event::PlatformState { t, platform: pid, what: format!("breached {mat:?}") });
                        }
                        Some((w0, _)) if w0 == wi => { speed = 0.0; next = self.w.platforms[i].pos; }
                        _ => { self.w.platforms[i].breaching = Some((wi, t + secs)); speed = 0.0; next = self.w.platforms[i].pos; }
                    }
                } else { speed = 0.0; next = self.w.platforms[i].pos; blocked = Some(wi); }
            }
        }
        // A cut (trench, ditch) wider than it spans (`mobility.trench_m`): the hull stops at the
        // lip; its routes go round where there is a way (`platform_route::wide_cut`; docs/33 §8).
        if speed != 0.0 && ty.mobility.trench_m.is_some() && !self.w.terrain.excavations.is_empty() {
            let sg = speed.signum();
            let p0 = self.w.platforms[i].pos;
            let (a, b) = (p0 + dir * (half * sg), next + dir * ((half + 0.3) * sg));
            if super::platform_route::wide_cut(&self.w.terrain, &ty, a, b).is_some() {
                if self.w.platforms[i].speed != 0.0 { self.w.log.push(Event::PlatformState { t, platform: pid, what: "halted: a cut wider than it spans".into() }); }
                speed = 0.0; next = p0;
            }
        }
        // A wall it can neither climb nor push through: a way round it, by the nearest passage
        // wide enough (an end of the wall or a gap in its line), to the side of the destination.
        // Its place lies just beyond the wall in front of it (within the hull's half length and
        // the arrival distance), with no more waypoints: it is there, against the wall.
        if let (Some(wi), Some(dest)) = (blocked, self.w.platforms[i].move_to) {
            let pos = self.w.platforms[i].pos;
            let pm = &self.w.platforms[i];
            if pm.detour.is_empty() && pm.route.len() <= 1 && pos.dist(dest) < half + 1.5 {
                let pm = &mut self.w.platforms[i]; pm.move_to = None; pm.reversing = false; pm.route.clear();
            } else {
                let route = self.detour_round(&ty, wi, pos, dest);
                if !route.is_empty() { self.w.platforms[i].detour = route; }
            }
        }
        // Other vehicles: no two hulls overlap (footprints as discs of half their width along
        // the hull's axis, i.e. capsules).
        if speed != 0.0 {
            let cap = |p: V2, h: f64, l: f64| { let ax = V2::from_angle(h) * (0.5 * l); (p - ax, p + ax) };
            let (a0, a1) = cap(next, heading, ty.hull.length_m - ty.hull.width_m);
            for (j, o) in self.w.platforms.iter().enumerate() {
                if j == i { continue }
                let oty = self.w.catalogue.platform(o.ty);
                let (b0, b1) = cap(o.pos, o.heading, oty.hull.length_m - oty.hull.width_m);
                if seg_seg_dist(a0, a1, b0, b1) < 0.5 * (ty.hull.width_m + oty.hull.width_m) && next.dist(o.pos) < self.w.platforms[i].pos.dist(o.pos) { speed = 0.0; next = self.w.platforms[i].pos; break }
            }
        }
        // Men in its path: an able man on foot steps out of the way; it halts for a friend who
        // cannot; anyone else is driven over (an event, and a crushing wound) unless he lies in
        // a hole it passes over.
        if speed != 0.0 {
            let side = self.w.platforms[i].side;
            let n = self.w.persons.len();
            for k in 0..n {
                let q = &self.w.persons[k];
                if self.w.aboard_of(q.id).is_some() || q.out_of_action && q.side == side { continue }
                let rel = (q.pos - next).rotate(-heading);
                if rel.x.abs() > half + 0.4 || rel.y.abs() > 0.5 * ty.hull.width_m + 0.3 { continue }
                if able(q) && !matches!(q.busy, Busy::ChangingPosture { .. }) {
                    let s = if rel.y >= 0.0 { 1.0 } else { -1.0 };
                    let to = next + (V2::new(rel.x, s * (0.5 * ty.hull.width_m + 0.8))).rotate(heading);
                    let to = self.w.terrain.clamp(to);
                    self.w.persons[k].pos = to;
                    continue;
                }
                if q.side == side { speed = 0.0; next = self.w.platforms[i].pos; break }
                if self.w.terrain.excavation_at(q.pos).is_some() { continue }
                let qid = q.id;
                if !q.body.dead && !self.plat_runover(qid) {
                    let mut r = self.rng(&[tag::PLATFORM, 0x2E7, k as u64, self.w.tick]);
                    self.w.log.push(Event::RunOver { t, platform: pid, who: qid });
                    let driver = self.w.platforms[i].crew.iter().flatten().copied().find(|&c| self.w.aboard_of(c).is_some()).unwrap_or(qid);
                    let hit = rb_core::ports::Hit { shooter: driver, victim: qid, region: Region::Thorax, mechanism: Mechanism::Blunt, energy_j: 20000.0, velocity: 0.0, range_m: 0.0 };
                    self.models.body.apply_hit(&mut self.w, &hit, &mut r);
                    self.loose_dirty = true;
                }
            }
        }
        let moved = next.dist(self.w.platforms[i].pos);
        let pl = &mut self.w.platforms[i];
        pl.heading = rb_core::geom::angle_diff(heading, 0.0);
        pl.speed = speed;
        pl.pos = self.w.terrain.clamp(next);
        self.burn_fuel(i, &ty, driver_ok, moved, dt);
        self.raise_dust(i, moved);
        // Breakdown (`mobility.mtbf_km`; docs/33 §8): a failure that stops it, by the metres
        // driven (an exponential law: no memory of the distance already run), from its own stream.
        if let (Some(mtbf), true) = (ty.mobility.mtbf_km.as_ref().map(|p| p.v()), moved > 0.0) {
            let mut r = self.rng(&[tag::PLATFORM, 0xB4EA, pid.0 as u64, self.w.tick]);
            if r.chance(1.0 - (-moved / (mtbf * 1000.0)).exp()) { self.break_down(pid, &ty); }
        }
        // Wire under the tracks (`mobility.wire_lane_m`): the belt it drives through is crushed
        // flat, a lane of its width that men can use (kernel/engineering `crush_wire`); with
        // `track_gauge_m`, one lane under each track.
        if let (Some(lane), true) = (ty.mobility.wire_lane_m.as_ref().map(|p| p.v()), moved > 0.0) {
            let (at, hd) = (self.w.platforms[i].pos, self.w.platforms[i].heading);
            match ty.mobility.track_gauge_m.as_ref().map(|p| p.v()) {
                Some(g) => { let side = V2::from_angle(hd).perp() * (g / 2.0); self.crush_wire(at + side, lane); self.crush_wire(at - side, lane); }
                None => self.crush_wire(at, lane),
            }
        }
        // The crew are carried: each at his seat, facing the way his part faces.
        let pl = self.w.platforms[i].clone();
        for (s, c) in pl.crew.iter().enumerate() {
            let Some(c) = *c else { continue };
            if self.w.aboard_of(c).is_none() { continue }
            let sl = &ty.slots[s];
            let p = pl.to_world(&ty, sl.part, sl.seat).xy();
            let facing = if sl.part == Part::Turret { pl.turret_bearing() } else { pl.heading } + sl.ports.first().map_or(0.0, |v| v.az);
            let pm = &mut self.w.persons[c.0 as usize];
            pm.pos = p; pm.vel = V2::from_angle(pl.heading) * pl.speed; pm.facing = facing; pm.move_to = None;
        }
    }

    /// Fuel (docs/14 §13), the coarse law: while its engine runs (a man able aboard, not knocked
    /// out, fuel left) it burns litres per km driven (road or cross-country, more where the going
    /// holds it to a fraction of its speed: × √(cross speed / speed the going allows), to 3×) or
    /// per hour idling; holed tanks leak their contents. Out of fuel it cannot move.
    fn burn_fuel(&mut self, i: usize, ty: &PlatformType, driver_ok: bool, moved_m: f64, dt: f64) {
        let Some(f) = ty.mobility.fuel else { return };
        let t = self.w.t;
        let pl = &self.w.platforms[i];
        let before = pl.fuel_l;
        if before <= 0.0 { return }
        let running = !pl.knocked_out && !pl.destroyed && (driver_ok || able_aboard(&self.w, pl) > 0);
        let mut used = 0.0;
        if running {
            if moved_m > 0.05 {
                let g = self.w.terrain.going_at(pl.pos);
                let per_km = if g.way == rb_core::terrain::Way::Road { f.road_l_km.v() } else {
                    let v = vehicle_going_mps(ty, &g).max(1e-3);
                    f.cross_l_km.v() * (ty.mobility.cross_mps.v() / v).sqrt().clamp(1.0, 3.0)
                };
                used += per_km * moved_m / 1000.0;
            } else { used += f.idle_l_h.v() * dt / 3600.0; }
        }
        let leak = pl.fuel_leak_l.min(FUEL_LEAK_LPS * dt);
        let pm = &mut self.w.platforms[i];
        if running { pm.engine_s += dt; }
        pm.fuel_leak_l -= leak;
        pm.fuel_l = (pm.fuel_l - used - leak).max(0.0);
        if pm.fuel_l <= 0.0 {
            pm.move_to = None; pm.speed = 0.0;
            let pid = pm.id;
            self.w.log.push(Event::PlatformState { t, platform: pid, what: "out of fuel".into() });
        }
    }

    /// Waypoints round wall `wi` for a vehicle of type `ty` at `pos` bound for `dest`: through
    /// the passage beyond one of its ends (a free end, or a gap to the next wall it cannot cross
    /// on about the same line, wide enough for the hull), the one of least total distance.
    fn detour_round(&self, ty: &PlatformType, wi: usize, pos: V2, dest: V2) -> Vec<V2> {
        let walls = &self.w.terrain.walls;
        let w = &walls[wi];
        let len = w.a.dist(w.b);
        if len < 1e-6 { return vec![] }
        let u = (w.b - w.a) * (1.0 / len);
        let need = ty.hull.width_m + 1.0;
        let blocks = |o: &rb_core::terrain::Wall| super::platform_route::wall_pass(ty, o) == super::platform_route::WallPass::Block;
        let mut best: Option<(f64, V2)> = None;
        for (end, out) in [(w.a, V2::ZERO - u), (w.b, u)] {
            // The gap beyond this end: to the nearest end of another blocking wall near the line.
            let mut gap = f64::INFINITY;
            // (an end that counts lies within 60.5 m of this one: the walls near it, by the index)
            self.w.terrain.for_walls_near(end, 61.0, |j, o| {
                if j == wi || !blocks(o) { return }
                for q in [o.a, o.b] {
                    let (along, off) = ((q - end).dot(out), (q - end).dot(u.perp()).abs());
                    if along > -0.5 && along < 60.0 && off < 4.0 { gap = gap.min(along.max(0.0)); }
                }
            });
            if gap < need { continue }
            let c = if gap.is_finite() { end + out * (0.5 * gap) } else { end + out * (0.5 * need + 1.5) };
            let cost = pos.dist(c) + c.dist(dest);
            if best.is_none_or(|b| cost < b.0) { best = Some((cost, c)); }
        }
        let Some((_, c)) = best else { return vec![] };
        let mut n = u.perp();
        if (dest - c).dot(n) < 0.0 { n = V2::ZERO - n; }
        let k = 0.5 * ty.hull.length_m + 4.0;
        vec![self.w.terrain.clamp(c - n * k), self.w.terrain.clamp(c + n * k)]
    }

    /// A mechanical breakdown: its first working drive train part (transmission, else engine,
    /// else a track) is out; the crew stay with it and fight its guns (docs/33 §8).
    fn break_down(&mut self, pid: PlatformId, ty: &PlatformType) {
        let pl = self.w.platform(pid);
        let part = [ComponentKind::Transmission, ComponentKind::Engine, ComponentKind::Track].into_iter()
            .find_map(|k| ty.components.iter().enumerate().find(|(c, x)| x.kind == k && pl.components[*c] != CompState::Destroyed).map(|(c, _)| c));
        let Some(c) = part else { return };
        let t = self.w.t;
        self.w.log.push(Event::PlatformState { t, platform: pid, what: "broken down".into() });
        self.disable(pid, c, false, "broken down");
    }

    /// Was he already run over (logged once)?
    fn plat_runover(&self, who: PersonId) -> bool { self.w.log.events.iter().rev().take(2000).any(|e| matches!(e, Event::RunOver { who: w, .. } if *w == who)) }
}

/// Distance between segments a0-a1 and b0-b1.
fn seg_seg_dist(a0: V2, a1: V2, b0: V2, b1: V2) -> f64 {
    if rb_core::geom::seg_intersect(a0, a1, b0, b1).is_some() { return 0.0 }
    let d = |p: V2, s0: V2, s1: V2| rb_core::geom::point_segment(p, s0, s1).0;
    d(a0, b0, b1).min(d(a1, b0, b1)).min(d(b0, a0, a1)).min(d(b1, a0, a1))
}

use rb_core::body::{Mechanism, Region};
use rb_core::geom::V3;

#[cfg(test)]
mod knockout_tests {
    use super::*;
    use crate::stats::{summarise, Outcome};

    fn tanks() -> World {
        let sc = crate::scenario::find("singling").unwrap();
        (sc.build)(&Default::default(), &(sc.terrain)())
    }

    #[test]
    fn the_seat_snapshot_distinguishes_departure_from_incapacity() {
        let mut w = tanks();
        let pid = w.platforms[0].id;
        assert_eq!(knockout_rule(&w, w.platform(pid)), None);
        let crew = w.platform(pid).crew.clone();
        let driver = crew[1].unwrap();
        for &id in crew.iter().flatten() { w.person_mut(id).body.dead = true; }
        w.person_mut(driver).body.dead = false;
        assert_eq!(knockout_rule(&w, w.platform(pid)), None);
        // The current rule requires the ability to walk, even inside a vehicle.
        w.person_mut(driver).body.capacities.gait = Gait::Crawl;
        assert!(w.person(driver).can_act());
        assert_eq!(knockout_rule(&w, w.platform(pid)), Some(KnockoutRule::NoAbleCrew));
        w.platform_mut(pid).crew[0] = None;
        w.aboard[crew[0].unwrap().0 as usize] = None;
        w.t = 1262.1;
        record_knockout(&mut w, pid, KnockoutRule::NoAbleCrew);
        w.platform_mut(pid).crew[1] = None;
        w.aboard[driver.0 as usize] = None;
        w.person_mut(driver).body.dead = true;
        let loss = w.platform(pid).loss.as_ref().unwrap();
        assert_eq!(loss.t, 1262.1);
        assert_eq!(loss.crew[0], None);
        assert_eq!(loss.crew[1], Some((driver, CrewCondition::CannotWalk)));
        assert_eq!(loss.crew[2], Some((crew[2].unwrap(), CrewCondition::Dead)));
    }

    #[test]
    fn knockout_rules_keep_the_first_applicable_condition() {
        let w = tanks();
        let mut pl = w.platforms[0].clone();
        let ty = w.catalogue.platform(pl.ty);
        for (state,c) in pl.components.iter_mut().zip(&ty.components) {
            if c.kind.mobility() { *state = CompState::Destroyed; }
        }
        assert_eq!(knockout_rule(&w, &pl), None);
        pl.components.fill(CompState::Destroyed);
        assert_eq!(knockout_rule(&w, &pl), Some(KnockoutRule::ImmobileAndDisarmed));
        pl.target = true;
        pl.crew.fill(None);
        assert_eq!(knockout_rule(&w, &pl), None);
        pl.burning = Some(10.0);
        assert_eq!(knockout_rule(&w, &pl), Some(KnockoutRule::Burning));
        pl.destroyed = true;
        assert_eq!(knockout_rule(&w, &pl), Some(KnockoutRule::Destroyed));
    }

    #[test]
    fn a_later_round_cannot_be_credited_for_an_earlier_loss() {
        let mut w = tanks();
        let round = w.catalogue.rounds.iter().find(|r| r.kind == RoundKind::Ap).unwrap().name;
        let hit = Perforation { t: 4.0, by: PersonId(0), round, range_m: 95.0 };
        let side = w.platforms[0].side;
        let mut tanks = w.platforms.iter().filter(|pl| pl.side == side).map(|pl| pl.id);
        let a = tanks.next().unwrap();
        let b = tanks.next().unwrap();
        w.platform_mut(a).impacts.last_perforation = Some(hit);
        w.platform_mut(a).impacts.perforations = 1;
        w.t = 5.0;
        for pid in [a,b] {
            w.platform_mut(pid).burning = Some(w.t);
            record_knockout(&mut w, pid, KnockoutRule::Burning);
            // Even another hit later on the same tick must be excluded.
            let impacts = &mut w.platform_mut(pid).impacts;
            impacts.last_perforation = Some(Perforation { t: 5.0, range_m: 93.0, ..hit });
            impacts.perforations += 1;
        }
        let r = summarise(&w, &Stats::default(), Outcome::TimeLimit, 1, 0.0);
        let k = side.0 as usize;
        assert_eq!(r.vehicles.perforations[k], 3);
        assert_eq!(r.vehicles.ko_by[k], [1,0,1]);
        assert_eq!(r.vehicles.ko_range_sum[k], 95.0);
    }
}
