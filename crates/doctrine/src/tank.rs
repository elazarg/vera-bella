//! Vehicles and the men who fight them (docs/14 §7): a first, coarse tank crew drill and the
//! infantry anti-tank man's stalk.
//!
//! [`Crew`]: the man who commands the vehicle (its commander, else the first able man by seat:
//! gunner, loader, driver, bow gunner) drives it to its order's place and fights it: an enemy
//! armoured vehicle first (armour-piercing from the halt), else enemy infantry (machine guns;
//! high explosive at a group or a man in cover); the hatch shut under fire or with enemy
//! infantry close; the vehicle left when it burns, is knocked out or his nerve breaks. The
//! other crewmen do what he orders (the kernel lays the mounts by their seats).
//!
//! [`TankHunt`]: a man with an anti-tank weapon works toward the flank of an enemy tank he
//! knows of to within his weapon's range and fires from kneeling once aimed.
use crate::platform_orders::PlatformOrders;
use rb_core::belief::{ContactKey, ContactSource, VehicleContact};
use rb_core::c2::{Addressee, Channel, Command, Content, Net, Order, Report, Task};
use rb_core::control::{Act, AimPoint, Observation, VehicleView};
use rb_core::data::WeaponClass;
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::platform::{PlatformClass, RoundKind, SlotRole};
use rb_core::{Side, Time, V2, V3};

/// A tank halting short of mines it has seen stops this much further back than a man would
/// (its front ~3 m ahead of its centre; grade D).
const MINE_HALT_EXTRA_M: f64 = 4.0;

// --- Tanks with infantry (docs/15) ------------------------------------------------------------
// Cooperation range and order durations come from the pack's tank table (docs/33 §8).
/// Enemy armour seen is called on the tank net once per vehicle per this long, s.
pub const ARMOUR_CALL_S: f64 = 120.0;
/// An enemy anti-tank gun (docs/21): remembered this long after it was last seen, s; we are in
/// its arc within this of its trail's line, rad (a Pak 40's 32.5 deg carriage traverse and a
/// margin); backing out of the arc goes this far back and as far to the side, m; the hull is
/// turned to it when more than this off, rad (grade D).
pub const ATG_MEMORY_S: f64 = 60.0;
pub const ATG_ARC_RAD: f64 = 0.7;
pub const ATG_FACE_RAD: f64 = 0.4;
/// A defile: the way ahead has, on both sides, only ground a vehicle cannot use or can barely
/// use (a causeway over a flood or marsh, a road between bogs; a bridge): ground factor under
/// `DEFILE_GROUND` at `DEFILE_SIDE_M` either side, sampled every `DEFILE_STEP_M` for
/// `DEFILE_AHEAD_M` (grade D). A defile under fire is passed at once, not halted in: the column
/// cannot deploy or leave the road, every halt holds it in the enemy's sight, and its infantry
/// cannot come up past it (FM 100-5, 1941, on the passage of defiles; H.Dv. 300/1,
/// Truppenführung, 1933, the same for "Engen"; grade C for the practice). So in a defile a tank
/// neither waits for its infantry nor makes overwatch halts, and it does not try to back out of
/// an anti-tank gun's arc sideways (there is no ground to the side; it fights the gun or goes
/// on). Pz.Ers.Abt. 100's light tanks at La Fière, 6 June 1944, came straight over the ~450 m
/// causeway to the mine necklace by the bridge, their infantry behind them (docs/21 §6).
pub const DEFILE_GROUND: f64 = 0.35;
pub const DEFILE_SIDE_M: f64 = 12.0;
pub const DEFILE_AHEAD_M: f64 = 40.0;
pub const DEFILE_STEP_M: f64 = 20.0;


// --- Doctrine (docs/12 §7a): numbers an army teaches its crews and its infantry, read from the
// pack's `[doctrine.<id>.tank]` and `[doctrine.<id>.anti_tank]` (every key, a child inheriting
// its parent's key by key). The defaults are the 1944 figures, for packs without vehicles.

/// Declares a doctrine table: a struct of `f64` fields, its 1944 defaults, and its reader
/// (every key `{ value, unit, grade, source }`). Exported so that any module can use it as
/// `crate::doctrine_table!` whatever the order of the modules.
/// Keys in an `optional { ... }` block after the required ones may be left out of a pack's
/// table: absent, the code's default (a pack states only where it differs; docs/28 §8).
#[macro_export]
macro_rules! doctrine_table {
    ($(#[$m:meta])* $name:ident { $($(#[$fm:meta])* $f:ident: $default:expr,)* } $(optional { $($(#[$om:meta])* $o:ident: $odefault:expr,)* })?) => {
        $(#[$m])* #[derive(Clone, Debug)]
        pub struct $name { $($(#[$fm])* pub $f: f64,)* $($($(#[$om])* pub $o: f64,)*)? }
        impl Default for $name { fn default() -> Self { $name { $($f: $default,)* $($($o: $odefault,)*)? } } }
        impl $name {
            pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<$name> {
                rb_data::read::only(t, &[$(stringify!($f),)* $($(stringify!($o),)*)?], ctx)?;
                let none = |_: &str| None;
                Ok($name { $($f: rb_data::read::param(t, stringify!($f), None, &none, ctx)?.value,)*
                    $($($o: if t.get(stringify!($o)).is_some() { rb_data::read::param(t, stringify!($o), None, &none, ctx)?.value } else { $odefault },)*)? })
            }
        }
    };
}

crate::doctrine_table! {
/// The tank crew's drill (`Crew`): opening ranges, hatches, backing out, working with infantry,
/// keeping the line, judging the gun futile, flanking (`[doctrine.<id>.tank]`). Every key may be
/// left out (the 1944 figures below): a pack states where its army differs (docs/33 §8).
TankDoctrine {} optional {
    /// Infantry engaged by the machine guns out to this range, m, and by high explosive out to
    /// this (grade T, docs/13 §4).
    mg_range_m: 600.0,
    he_range_m: 1200.0,
    /// Enemy armour engaged out to this range, m (grade T: US and German doctrine opened at
    /// 600-1000 m against tanks; docs/13 §2.4).
    ap_range_m: 1400.0,
    /// ... and only while the crew judge a first-round hit at least this likely
    /// (`FoeAssessment::p_hit`: their gun, sight and round against the range), 0-1. 0: the
    /// opening range alone (grade T, the 1944 packs).
    ap_min_p: 0.0,
    /// In an assault, after each round at armour the tank drives on this long before it halts
    /// to lay again: fire from short halts, the advance kept up between them, s (0: it halts
    /// for as long as it engages armour; grade T, the 1944 packs).
    assault_bound_s: 0.0,
    /// ... and a short halt lasts at most this long, s, fired or not (not read while
    /// `assault_bound_s` is 0).
    assault_halt_s: 12.0,
    /// Holding a firing position (a defend order) under fire with no enemy armour believed within
    /// `shelled_armour_m`: the tank reverses this far off its position into defilade, m, and
    /// goes back up once no fire has come near it for `shelled_quiet_s`, s, or enemy armour is
    /// believed within `shelled_armour_m`, m (a ramp position left during a bombardment; 0: it
    /// stays, grade T, the 1944 packs).
    shelled_back_m: 0.0,
    /// 1: back off only as far as the dead ground, the first place behind the position (10 m
    /// steps, at most `shelled_back_m`) that the ground 400-2000 m ahead cannot see (a turret
    /// 2.4 m up from an eye 2.5 m up there): the crew know their ground; 0: the whole
    /// `shelled_back_m` (grade T, docs/24 §7).
    shelled_dead_ground: 0.0,
    /// No mount is fired with a friend the crew believe in in the line of fire short of the
    /// target: a friendly vehicle within this many metres of the line in front of the muzzle,
    /// or a comrade on foot by the infantry's own margins (`man_in_line`); a masked target is
    /// passed over for the next clear one (0: no check, grade T; docs/24 §7, §9).
    line_of_fire_m: 0.0,
    /// Holding a defend order and off its place, a tank does not halt to engage armour farther
    /// than this, m: it drives on to its firing position first and fights from there (0: it
    /// halts where it is, grade T, the 1944 packs; docs/24 §7).
    position_first_m: 0.0,
    /// Off a shelled position: enemy armour last seen moving toward the position and not seen
    /// since is taken to have kept coming at this speed, m/s, and the tank starts back early
    /// enough to be up before it is within `shelled_armour_m` (0: only where it was last seen,
    /// grade T, the 1944 packs; docs/24 §7).
    unseen_advance_mps: 0.0,
    shelled_quiet_s: 60.0,
    shelled_armour_m: 1000.0,
    /// Enemy armour seen is called on the tank net by every crew (1) or by none (0: line tanks
    /// listen and do not transmit, Soviet-pattern radio discipline; docs/24 §6). Grade T (1944:
    /// every US and German tank had a set and called contacts, docs/15).
    call_armour: 1.0,
    /// Holding a position (a defend order) and engaging armour, or with armour's gun on us: the
    /// hull is pivoted to face it when it is more than this off the hull's front, rad (the frontal
    /// armour turned to the threat; 0: never, grade T, the 1944 packs; docs/24 §6).
    face_armour_rad: 0.0,
    /// Armour whose shown face our gun does not beat is not engaged beyond this range, m (a crew
    /// does not give itself away for nothing; within it a lucky hit on a sight, a track or a gun is
    /// worth trying; grade T).
    ap_hopeless_m: 500.0,
    /// A vehicle holding fire (an order without fire at will: an ambush) opens up when enemy
    /// armour comes within this range, m, or when fired on (grade T).
    ambush_m: 400.0,
    /// The hatch is shut while fire came in within this many seconds or enemy infantry are within
    /// `HATCH_SHUT_M` (grade T).
    hatch_shut_s: 30.0,
    hatch_shut_m: 150.0,
    /// Reversing out of the sight of a tank whose gun beats our front and whose front our gun
    /// does not beat: this far back at most, m, then hold this long before going on, s (grade T;
    /// US crews' practice against Panthers: back into defilade and look for a flank).
    back_off_m: 40.0,
    back_hold_s: 60.0,
    /// In open country a tank may lead the infantry it works with by up to this, m: tanks led or
    /// overwatched across open ground, the infantry following 50-100 m behind (FM 17-36, 1944,
    /// Employment of Tanks with Infantry; FM 7-10, 1944; grade C for the practice, the figure D).
    tank_lead_open_m: 150.0,
    /// In close country (a village, woods, hedgerows) the infantry lead and protect the tanks from
    /// close anti-tank weapons; the tank keeps this far behind their front, m (FM 17-36; Doubler,
    /// Closing with the Enemy, 1994, on the hedgerows and villages; grade C, the figure D).
    inf_lead_close_m: 15.0,
    /// In open country under fire (or with the enemy known near), the tank moves in bounds of this,
    /// m, halting to overwatch this long, s (zero disables these halts, grade D).
    bound_m: 120.0,
    overwatch_s: 15.0,
    /// Keeping the line: on an advance a tank goes no more than this ahead of the foremost other
    /// tank of ours it knows of, m (a platoon moved in line or wedge on its leader, FM 17-30 1942,
    /// H.Dv. 470/7; grade C for the practice, D for the figure); it waits for them at most this
    /// long, s, then goes on (a mate stuck or lost).
    line_lead_m: 50.0,
    line_wait_max_s: 120.0,
    /// A target shown by the infantry or an area to fire on is not fired on with friends believed
    /// this close to it, m: a friendly vehicle, our infantry (grade D).
    clear_of_vehicle_m: 50.0,
    clear_of_infantry_m: 30.0,
    /// Judging the gun futile against a tank from where we are: armour-piercing rounds fired at it
    /// from one place (within `FUTILE_PLACE_M`) at the face it shows, without knocking it out —
    /// fewer when that face is one our drill says our gun does not beat. A crew saw its own tracer
    /// strike and glance off (US crews against the Panther's front, 1944: "bounced off"; Jarymowycz,
    /// Tank Tactics, 2001; grade C for the practice, T for the counts).
    futile_rounds_proof: 3.0,
    futile_rounds: 6.0,
    futile_place_m: 40.0,
    /// Then: work round to its flank — to a point off its side and a little behind its front, at
    /// the present range held to this band, m — for up to this long, s (US doctrine and practice
    /// against the Panther: hold its front with fire or smoke and manoeuvre a section to its flank,
    /// FM 17-30; grade C for the practice, D for the figures). Smoke is not carried in the pack's
    /// rounds yet (docs/12 §7): the blind is left out.
    flank_min_m: 150.0,
    flank_max_m: 400.0,
    flank_s: 180.0,
    atg_back_m: 30.0,
    /// Fire and shift (docs/24 §9): holding a position, after this many main-gun rounds from one
    /// firing point, or once a round has struck the vehicle there, the crew back down into the
    /// dead ground behind it and come up at another firing point: "after a major weapon system
    /// fires its main gun, the vehicle ... must maneuver concealed to another position before
    /// firing again. If [it] immediately reappears in the old position, the enemy will know
    /// where to fire their next round" (FM 5-103, Survivability, 1985, p. 4-13); alternate and
    /// supplementary positions in every tank manual (FM 17-30, 1942; FM 17-12, 1977); 0: the
    /// crew stay where they are (grade D for the count).
    shift_rounds: 0.0,
    /// ... to a point about this far along the front, m (candidates at once and twice it on
    /// either side, each searched 20 m forward and back for a place from which the turret sees
    /// the enemy and, if the old point hid the hull, the hull is hidden; grade D),
    shift_m: 50.0,
    /// ... only by a covered way: dead ground (`dead_ground_back`) within this behind both
    /// points, m; none: the crew stay (grade D),
    shift_back_m: 100.0,
    /// ... and not with enemy armour believed within this, m: the shift takes a minute, in which
    /// armour at 5-6 m/s closes 300 m, and leaving the gun line then loses the fight (grade D).
    shift_close_m: 500.0,
    /// The attacker's deployment from column (docs/24 §9): on an assault a tank keeps its place
    /// in column behind the vehicle ahead of it until it is within this of its objective or of
    /// the nearest enemy vehicle it believes in, or is fired on; then it goes for its own place
    /// in the line (Soviet practice: battalion and company columns, platoon columns at 2-3 km,
    /// line at about 1 km, FM 100-2-1, The Soviet Army: Operations and Tactics, 1984, ch. 5; the
    /// 1944 manuals the same in other figures, FM 17-33; 0: it goes for its place from the
    /// start; grade C for the practice).
    deploy_m: 0.0,
    /// ... at this interval behind the vehicle ahead, m (not read while `deploy_m` is 0).
    column_interval_m: 35.0,
    /// Working with infantry (docs/15; docs/33 §8): 1, the tank waits for or leads the infantry
    /// it believes in within `coop_range_m` (`tank_lead_open_m`, `inf_lead_close_m`), takes the
    /// targets they show and their "move up" and "hold"; 0, none of it: the tank keeps its own
    /// timetable to its objective and fights what it sees (1916: the tanks started ahead of the
    /// infantry to reach the first objective before them; no drill for showing a tank a target
    /// existed before SS 164, 1917). The 1944 figures: 1.
    with_infantry: 1.0,
    /// Friendly infantry within this of the tank count as its own, m (FM 17-36, 1944; grade D).
    coop_range_m: 500.0,
    /// "Move up" from the infantry overrides waiting for this long, s; "hold" holds this long, s;
    /// a target they showed is engaged this long, s (grade T).
    urged_s: 45.0,
    hold_s: 45.0,
    indicated_s: 45.0,
}
}

crate::doctrine_table! {
/// Infantry against tanks (`TankHunt`, rb-doctrine `coop`): stalk, close assault, grenades
/// (`[doctrine.<id>.anti_tank]`).
AntiTankDoctrine {
    /// Infantry anti-tank weapons: fired within this range at most (and within the weapon's own
    /// battle-sight range: a Panzerfaust 60 at 60 m), m (grade T; drafts/platforms.toml bazooka
    /// effective 120 m, Panzerfaust 60 m nominal 60).
    at_fire_m: 90.0,
    /// Aiming time before an anti-tank shot, s (grade T).
    at_aim_s: 2.0,
    /// A stalk is begun from at most this far, m: attacking or moving (grade T; drafts/platforms.toml
    /// bazooka effective 120 m, Panzerfaust 30-60 m), in a defence (the man leaves his hole only
    /// for a tank close by: tank-hunting teams, H.Dv. 469/3 Panzernahbekämpfung 1944, FM 7-10
    /// 1944; grade C for the practice, the figures T). Under an order holding fire (an ambush) he
    /// does not stalk at all: he fires when it comes within his weapon's range.
    at_stalk_attack_m: 300.0,
    at_stalk_defend_m: 150.0,
    close_assault_m: 60.0,
    close_escort_m: 50.0,
    /// Hand grenades are thrown at a tank (its open hatch, a head-out commander) from this close, m,
    /// on the same conditions (grade T).
    grenade_tank_m: 20.0,
    /// The AT weapon is taken up when the target is this much beyond its range, m, and slung again
    /// after this long without a tank in reach, s (grade T).
    take_up_m: 80.0,
    sling_after_s: 30.0,
}
}

/// Does he command his vehicle (the first able man by seat)?
pub fn commands(v: &VehicleView) -> bool {
    let best = v.crew.iter().enumerate().filter(|(_, c)| c.1).min_by_key(|(s, c)| (c.0.command_rank(), *s)).map(|(s, _)| s);
    best == Some(v.slot as usize)
}

/// A warning can help classify a shape in view. Fire at a remembered position
/// requires the crew commander to have identified and located it personally.
fn firing_mark(c: &VehicleContact, t: Time, memory: f64) -> bool {
    c.own_firing_mark() && (c.visible || t - c.last_seen < memory)
}

/// The place an order sends a vehicle to, and the area it is to fire on.
fn task_place(t: &Task) -> (Option<V2>, Option<V2>) {
    match *t {
        Task::Move { to, .. } => (Some(to), None),
        Task::Assault { obj } => (Some(obj), None),
        Task::Withdraw { to } => (Some(to), None),
        Task::Rally { at } => (Some(at), None),
        Task::Defend { pos, .. } => (Some(pos), None),
        Task::SupportByFire { pos, target } => (Some(pos), Some(target)),
        Task::Suppress { target } => (None, Some(target)),
        Task::Halt | Task::Signal { .. } | Task::Word { .. } => (None, None),
    }
}

/// Is the country close (houses, walls, woods, hedgerows) about `p` and ahead of it along
/// `dir`? Sampled every 25 m for 100 m ahead within 40 m either side: close when a third of the
/// samples have a wall or bank higher than 1 m within 15 m or vegetation over 2 m.
pub(crate) fn close_country(map: &rb_core::terrain::Terrain, p: V2, dir: V2) -> bool {
    let (mut n, mut close) = (0, 0);
    for k in 0..5 {
        for s in [-40.0, 0.0, 40.0] {
            let q = p + dir * (k as f64 * 25.0) + dir.perp() * s;
            if !map.contains(q) { continue }
            n += 1;
            let mut wall = false;
            map.for_walls_near(q, 15.0, |_, w| if !wall && w.height_m > 1.0 && rb_core::geom::point_segment(q, w.a, w.b).0 < 15.0 { wall = true; });
            if wall || map.veg_at(q).0 > 2.0 { close += 1; }
        }
    }
    n > 0 && close * 3 >= n
}

/// Is the way from `p` along `dir` a defile (`DEFILE_GROUND`)? Points off the map count as
/// unusable ground.
pub(crate) fn in_defile(map: &rb_core::terrain::Terrain, p: V2, dir: V2) -> bool {
    let mut k = 0.0;
    while k <= DEFILE_AHEAD_M {
        for s in [-1.0, 1.0] {
            let q = p + dir * k + dir.perp() * (s * DEFILE_SIDE_M);
            if map.contains(q) && map.going_at(q).ground >= DEFILE_GROUND { return false }
        }
        k += DEFILE_STEP_M;
    }
    true
}

/// Friendly infantry a vehicle's crew believe in: comrades on foot seen in the last minute
/// (not men close by a friendly vehicle, its crew), within `range_m` (`coop_range_m`).
/// A comrade last perceived in or on a vehicle is its crew, never infantry, wherever the
/// belief puts his vehicle (Montcornet 1940, docs/67 §67.14: an all-tank force waited for "the
/// infantry", its own crews, whenever the belief of a tank's place lagged its motion).
pub(crate) fn our_infantry(obs: &Observation, at: V2, range_m: f64) -> Vec<V2> {
    let t = obs.t;
    let friendly_v: Vec<V2> = obs.belief.vehicles.iter().filter(|c| c.side == Some(obs.me.side)).map(|c| c.pos).collect();
    obs.belief.friends.iter()
        .filter(|f| !f.aboard && t - f.at < 60.0 && f.status != rb_core::belief::FriendStatus::Down && f.pos.dist(at) < range_m)
        .filter(|f| !friendly_v.iter().any(|v| v.dist(f.pos) < 4.0) && f.pos.dist(at) > 4.0)
        .map(|f| f.pos).collect()
}

/// Enemy armour counts toward the ammunition rule's share while seen within this, s (grade D: a
/// tank lost from sight for two minutes is no longer counted on).
const ECONOMY_SEEN_S: f64 = 120.0;

/// A position counts as shelled while bursts are noticed within this of it, m (`shelled_back_m`;
/// grade D: a battery's beaten zone is some 100 m across, and a crew will not drive into its edge).
const POSITION_SHELLED_M: f64 = 120.0;
/// Going back up to a position: metres the enemy is allowed to close per metre the tank has to
/// drive back (his speed over the tank's own, with the time to get going; grade D).
const RETURN_LEAD: f64 = 1.5;

/// How far behind `pos` (against `f`) the dead ground starts: the first place, in 10 m steps from
/// 30 m up to `max_m`, that no eye 2.5 m up on the ground ahead can see at 3 m (the top of a
/// tank): eyes 500-2100 m out on bearings up to 40 degrees either side of the front; `max_m`
/// when there is none (`shelled_dead_ground`).
fn dead_ground_back(map: &rb_core::terrain::Terrain, pos: V2, f: V2, max_m: f64) -> f64 {
    let mut eyes = Vec::new();
    for a in [-40.0f64, -20.0, 0.0, 20.0, 40.0] {
        let u = f.rotate(a.to_radians());
        for d in [500.0, 900.0, 1300.0, 1700.0, 2100.0] { let q = map.clamp(pos + u * d); eyes.push(q.with_z(map.ground(q) + 2.5)); }
    }
    dead_ground_from(map, &eyes, pos, f, 30.0, max_m)
}

/// How far behind `pos` (against `f`), in 10 m steps from `from_m` up to `max_m`, a tank's top
/// (3 m) is first hidden from every one of `eyes`; `max_m` when it never is.
fn dead_ground_from(map: &rb_core::terrain::Terrain, eyes: &[V3], pos: V2, f: V2, from_m: f64, max_m: f64) -> f64 {
    let mut d = from_m;
    while d < max_m {
        let p = pos - f * d; let top = p.with_z(map.ground(p) + 3.0);
        if eyes.iter().all(|&e| map.sight(e, top).blocked) { return d }
        d += 10.0;
    }
    max_m
}

/// A firing point some metres along the front from `from` (`shift_m`), with a covered way to it:
/// (the place backed to behind `from`, the place behind the new point, the new point). The new
/// point is one from which a turret (2.5 m up) sees the enemy he believes in (the nearest three
/// vehicles; none known: the ground 1 km ahead) and, when `from` hid the hull (1.2 m up) from
/// all of them, one that hides it too; no friendly vehicle within 15 m of it; dead ground within
/// `shift_back_m` behind both points (`fire and shift`, docs/24 §9).
fn shift_plan(obs: &Observation, td: &TankDoctrine, from: V2, f: V2, first_side: f64, gun: Option<(Option<(f64, f64)>, f64, f64)>) -> Option<(V2, V2, V2)> {
    let map = obs.map;
    let t = obs.t;
    let mut foes: Vec<(f64, V2)> = obs.belief.vehicles.iter()
        .filter(|c| c.side.is_some_and(|s| s != obs.me.side) && !c.knocked_out && !c.heard_only && t - c.last_seen < 120.0)
        .map(|c| (c.pos.dist(from), c.pos)).collect();
    foes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut eyes: Vec<V3> = foes.iter().take(3).map(|x| x.1.with_z(map.ground(x.1) + 2.0)).collect();
    if eyes.is_empty() { let q = map.clamp(from + f * 1000.0); eyes.push(q.with_z(map.ground(q) + 2.5)); }
    let look = |p: V2| -> (bool, bool) {
        let g = map.ground(p);
        let sees = eyes.iter().any(|&e| !map.sight(p.with_z(g + 2.5), e).blocked);
        let hidden = eyes.iter().all(|&e| map.sight(e, p.with_z(g + 1.2)).blocked);
        (sees, hidden)
    };
    // (hidden from the enemy he is fighting: the eyes above)
    let back = dead_ground_from(map, &eyes, from, f, 10.0, td.shift_back_m);
    if back >= td.shift_back_m { return None }
    let was_hidden = look(from).1;
    let side = f.perp();
    let friends: Vec<V2> = obs.belief.vehicles.iter().filter(|c| c.side == Some(obs.me.side) && !c.knocked_out && t - c.last_seen < 120.0).map(|c| c.pos).collect();
    for k in [1.0, -1.0, 2.0, -2.0] {
        for a in [0.0, -5.0, 5.0, -10.0, 10.0, -15.0, 15.0, -20.0, 20.0] {
            let p = from + side * (k * first_side * td.shift_m) + f * a;
            if !map.contains(p) || friends.iter().any(|q| q.dist(p) < 15.0) { continue }
            let (sees, hidden) = look(p);
            if !sees || (was_hidden && !hidden) { continue }
            // ... and his gun can be laid from it on the enemy he fights there (its vertical
            // limits from the hull pitched on that ground: the kernel's `within_elev`; "West
            // rampart 4" at El Firdan shifted onto a back slope and was refused 33 times,
            // docs/65 §65.17.2).
            if !foes.is_empty() && !gun.is_none_or(|g| foes.iter().take(3).all(|x| can_lay(map, g, p, x.1))) { continue }
            let bn = dead_ground_from(map, &eyes, p, f, 10.0, td.shift_back_m);
            if bn < td.shift_back_m { return Some((map.clamp(from - f * back), map.clamp(p - f * bn), p)) }
        }
    }
    None
}

/// Can a gun with vertical limits `elev` (rad from the hull; None: any), its muzzle `muzzle_h` m
/// up, on a hull `len` m long standing at `p`, be laid on a vehicle at `at` (1 m up, the middle of
/// a hull-down turret or a hull: grade D)? The hull pitched along the bearing by the ground under
/// its ends, as rb-sim `kernel::platform::within_elev`.
fn can_lay(map: &rb_core::terrain::Terrain, gun: (Option<(f64, f64)>, f64, f64), p: V2, at: V2) -> bool {
    let (elev, muzzle_h, len) = gun;
    let Some((lo, hi)) = elev else { return true };
    let d = at - p;
    let dist = d.len().max(0.1);
    let need = ((map.ground(at) + 1.0) - (map.ground(p) + muzzle_h)).atan2(dist);
    let u = d * (0.5 * len / dist);
    let tilt = ((map.ground(p + u) - map.ground(p - u)) / len.max(0.1)).atan();
    let rel = need - tilt;
    rel >= lo && rel <= hi
}

/// A friend counts in the line of fire while seen within this, s (grade D).
const LINE_OF_FIRE_SEEN_S: f64 = 10.0;

/// A friendly vehicle he believes in within `w` m of the line from `me` to `at`, in front of
/// the muzzle and short of the target (`line_of_fire_m`)?
fn friend_in_line(obs: &Observation, me: V2, at: V2, w: f64) -> bool {
    let d = at - me; let len = d.len();
    if len < 1.0 { return false }
    let u = d * (1.0 / len);
    // (friends he sees now or saw in the last seconds: a friend long out of sight is not where
    // he was, and a stale belief would hold the gun for nothing)
    obs.belief.vehicles.iter().filter(|c| c.side == Some(obs.me.side) && !c.knocked_out && (c.visible || obs.t - c.last_seen < LINE_OF_FIRE_SEEN_S)).any(|c| {
        let r = c.pos - me; let along = r.dot(u);
        along > 3.0 && along < len - 3.0 && (r - u * along).len() < w
    }) || man_in_line(obs, me, at)
}

/// A comrade on foot he believes in, in the line from `me` to `at` beyond his own hull (4 m) or
/// close by the target: the test the infantry's own fire follows (rb-doctrine `individual`
/// `friend_in_line`): seen within the last minute and not down, within 1 m + 8 % of the range of
/// the line (at most 3 m) or 1 m + 25 % of it of the target (at most 5 m); any mark he holds
/// beyond 40 m, within 1.5 m + 1 % of the line. Grade D, as there. Before, a vehicle's machine
/// guns and HE had no check on men at all: a Mark I's Hotchkiss guns hit the British infantry in
/// the trench beside it 95 times in flers-d1-1916 seed 4 (docs/33 §5).
fn man_in_line(obs: &Observation, me: V2, at: V2) -> bool {
    let d = at - me; let dist = d.len();
    if dist < 1.0 { return false }
    let u = d * (1.0 / dist);
    let lat_max = (1.0 + 0.08 * dist).min(3.0);
    let radial = (1.0 + 0.25 * dist).min(5.0);
    obs.belief.friends.iter().filter(|f| f.who != obs.me.id && f.status != rb_core::belief::FriendStatus::Down).any(|f| {
        let r = f.pos - me; let along = r.dot(u); let lat = (r - u * along).len();
        let fresh = obs.t - f.at <= 60.0;
        (fresh && ((along > 4.0 && along < dist + 5.0 && lat < lat_max) || (f.pos.dist(at) < radial && f.pos.dist(me) > 4.0)))
            || (along > 40.0 && along < dist + 10.0 && lat < 1.5 + 0.01 * along)
    })
}

/// Is `at` clear of friends he believes in (a vehicle of ours, our infantry), to fire on?
fn clear_of_friends(obs: &Observation, td: &TankDoctrine, at: V2) -> bool {
    let t = obs.t;
    !obs.belief.vehicles.iter().any(|c| c.side == Some(obs.me.side) && t - c.last_seen < 120.0 && c.pos.dist(at) < td.clear_of_vehicle_m)
        && !obs.belief.friends.iter().any(|f| t - f.at < 120.0 && f.status != rb_core::belief::FriendStatus::Down && f.pos.dist(at) < td.clear_of_infantry_m)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Overwatch { FireOrInfantry, VehicleSight, VehicleReport, Briefing }

/// A strong briefing about resistance ahead may justify the unit's
/// ordinary observation halts in open country. A weak expectation affects
/// free search alone. Neither offers a position or an aiming mark.
fn briefing_warning(b: &rb_core::belief::Belief, side: Side, t: Time, advance: V2) -> Option<Overwatch> {
    let e = b.search_hint(t,side)?;
    (e.order.is_none() && e.weight(t)>=0.5 && V2::from_angle(e.bearing).dot(advance.norm())>=0.7)
        .then_some(Overwatch::Briefing)
}

/// An advance can warrant observation even when the gun cannot get a good shot.
/// Use the crew's own engagement envelope over the next bound as a proxy for
/// danger (grade D). No access to the other side's weapons, arcs or orders.
fn vehicle_warning(td: &TankDoctrine, marks: &[VehicleContact], side: Side, t: Time, pos: V2, to: V2) -> Option<Overwatch> {
    let step = to - pos;
    let end = pos + step.norm() * step.len().min(td.bound_m);
    let reach = td.ap_range_m.max(td.he_range_m);
    let mut warning = None;
    for c in marks {
        if c.side.is_none_or(|s| s == side) || c.knocked_out || c.heard_only || c.source == ContactSource::Heard { continue }
        if !c.class.is_some_and(|k| k.armoured() || k == PlatformClass::Gun) { continue }
        // A visible shape whose identity came over the net is still a report.
        // Use the indication window for it, from observation time, and require
        // a location within one bound. A personal sighting takes precedence.
        let identified = c.visually_identified && c.source == ContactSource::Seen;
        let memory = if identified { ATG_MEMORY_S } else { td.indicated_s.min(ATG_MEMORY_S) };
        if !(0.0..memory).contains(&(t - c.last_seen)) || (!identified && c.err_m > td.bound_m) { continue }
        if rb_core::geom::point_segment(c.pos, pos, end).0 > reach { continue }
        if identified { return Some(Overwatch::VehicleSight) }
        warning = Some(Overwatch::VehicleReport);
    }
    warning
}

/// Each seat has a place in the shelter of the wreck. Two men who
/// disagree about the direction of fire can still choose different places.
/// Only their own vehicle's layout and heading enter the drill.
#[derive(Default)]
struct BailPlace {
    heading: f64,
    row: u8,
    column: u8,
    abreast: u8,
}

impl BailPlace {
    fn from_vehicle(v: &VehicleView) -> Self {
        // Allow shoulders and gear, with another row for large crews (grade D).
        let places = (1.0 + (v.width_m - 0.4) / 0.9).max(1.0) as u8;
        let row = v.slot / places;
        let abreast = (v.crew.len() - (row * places) as usize).min(places as usize) as u8;
        Self { heading: v.heading, row, column: v.slot % places, abreast }
    }

    fn across(&self) -> f64 { self.column as f64 - 0.5 * (self.abreast as f64 - 1.0) }

    fn shelter(&self, threat: V2) -> V2 {
        // Repeat the seat order at roughly one-metre intervals around the
        // old four-metre circle. Take the nearest place for this seat on
        // the sheltered side. A continuous offset from each man's own
        // bearing sent neighbours to the same place when bearings differed.
        let radius = 4.0 + 1.5 * self.row as f64;
        if self.abreast <= 1 { return -threat * radius }
        let n = self.abreast as f64;
        let sectors = (std::f64::consts::TAU * radius / n).round().max(1.0);
        let period = std::f64::consts::TAU / sectors;
        let base = self.heading - self.across() * period / n;
        let sector = ((threat.angle() - base) / period).round();
        -V2::from_angle(base + sector * period) * radius
    }
}

/// The crew drill of a man aboard a vehicle.
#[derive(Default)]
pub struct Crew {
    pub why: &'static str,
    /// He got out of a knocked-out vehicle: he keeps away from it and the enemy.
    pub bailed: Option<V2>,
    bail_place: BailPlace,
    /// 0: just out; 1: behind the hull; 2: crawling back clear.
    bail_stage: u8,
    /// Backing out of a frontal threat's sight: the place backed to, and holding until.
    backing: Option<(V2, Time)>,
    /// Commanding the vehicle at the last step (for the replay), and what he engages.
    pub commanding: bool,
    pub target: Option<AimPoint>,
    pub(super) order_id: Option<u64>,
    orders: PlatformOrders,
    /// A target the infantry showed him, and when.
    indicated: Option<(V2, Time)>,
    /// "Move up" heard until; "hold" heard until.
    urged_until: Time,
    hold_until: Time,
    /// Bounding in open country: where the bound began, and halted to overwatch until.
    bound_from: Option<V2>,
    overwatch_until: Time,
    /// Assaulting: driving on after a round until (`assault_bound_s`).
    bound_on_until: Time,
    /// Assaulting: halted to fire since.
    short_halt_since: Option<Time>,
    /// Off a firing position under fire (`shelled_back_m`): the place backed to.
    shelled_to: Option<V2>,
    /// Enemy vehicles he has called on the tank net, and when.
    called: Vec<(ContactKey, Time)>,
    /// Armour-piercing rounds fired at each enemy vehicle: (its key, whether it showed its front,
    /// rounds, where we fired from). Counted from the gun's stock of AP rounds going down while
    /// that vehicle was the target.
    shots_at: Vec<(ContactKey, bool, u32, V2)>,
    ap_last: Option<u32>,
    ap_target: Option<(ContactKey, bool)>,
    /// Working round to the flank of a vehicle our gun did nothing to from here: the place, the
    /// vehicle, until when.
    flanking: Option<(V2, ContactKey, Time)>,
    /// Held back by the line of our tanks since.
    line_wait_since: Option<Time>,
    /// Fire and shift (`shift_rounds`): (the defend order's place, the firing point he holds now:
    /// the order's place until he first shifts); main-gun rounds fired from it; the gun's rounds
    /// at the last step; on the point since; shifts made.
    fire_pt: Option<(V2, V2)>,
    rounds_here: u32,
    gun_last: Option<u32>,
    on_point_since: Option<Time>,
    shifts: u32,
    /// Shifting: the place backed to, the place behind the next point, and the stage (0: backing
    /// down, 1: along the covered way); then up onto the next point by the order's movement.
    shift: Option<(V2, V2, u8)>,
    /// Out of column into line (`deploy_m`), and the vehicle ahead of him in the column.
    deployed: bool,
    col_leader: Option<ContactKey>,
}

impl Crew {
    /// Warnings change the pace of an advance. Do not carry distance across
    /// quiet stretches or let repeated reports prolong a halt.
    fn overwatch_halt(&mut self, td: &TankDoctrine, t: Time, pos: V2, warning: Option<Overwatch>) -> bool {
        let Some(warning) = warning.filter(|_| td.overwatch_s > 0.0 && td.bound_m > 0.0) else {
            self.bound_from = None;
            self.overwatch_until = 0.0;
            return false
        };
        let from = self.bound_from.get_or_insert(pos);
        if t >= self.overwatch_until && pos.dist(*from) > td.bound_m {
            *from = pos;
            self.overwatch_until = t + td.overwatch_s;
        }
        if t < self.overwatch_until {
            self.why = match warning {
                Overwatch::FireOrInfantry => "overwatch halt",
                Overwatch::Briefing => "observation halt on the approach warned of in briefing",
                Overwatch::VehicleSight => "overwatch halt: enemy armour or gun sighted",
                Overwatch::VehicleReport => "overwatch halt: enemy armour or gun reported",
            };
            return true
        }
        if self.why == "watch" {
            self.why = match warning {
                Overwatch::FireOrInfantry => self.why,
                Overwatch::Briefing => "advance by bounds on the approach warned of in briefing",
                Overwatch::VehicleSight => "advance by bounds: enemy armour or gun sighted",
                Overwatch::VehicleReport => "advance by bounds: enemy armour or gun reported",
            };
        }
        false
    }

    pub fn step(&mut self, obs: &Observation, v: &VehicleView, doc: &crate::DoctrineParams) -> Vec<Act> {
        self.order_id = None;
        self.orders.listen(obs);
        let t = obs.t;
        let td = &doc.tank;
        let me = obs.me;
        // Get out of a vehicle that burns or is finished, that a round has gone through (crews
        // bailed out of a tank once it was penetrated, as a rule: about one crewman lost per tank
        // knocked out, docs/13 §4.2), or when his nerve goes.
        if v.burning || v.knocked_out || v.perforated_at.is_some() || (me.nerve == NerveState::Broken && obs.belief.under_fire_at.is_some_and(|u| t - u < 30.0)) {
            self.why = "bail out";
            if self.bailed.is_some() { return vec![] } // getting out already
            self.bailed = Some(v.pos);
            self.bail_place = BailPlace::from_vehicle(v);
            return vec![Act::Dismount];
        }
        self.commanding = commands(v);
        if !self.commanding { self.why = "crew"; self.target = None; return vec![] }
        self.target = None;
        self.why = "watch";
        // What the infantry tell him (docs/15): a target shown by tracer or over the telephone,
        // the hull or the radio; "move up"; "hold". Only by those means (overheard talk among
        // the infantry is theirs).
        // (None of it where the army had no such drill: `with_infantry` 0.)
        for r in obs.inbox.iter().filter(|_| td.with_infantry > 0.0) {
            if r.msg.sender_side != me.side || !matches!(r.msg.channel, Channel::Vehicle { .. } | Channel::Indicate | Channel::Radio { .. }) { continue }
            match &r.understood {
                Content::Report(Report::Contact { at, .. }) if r.msg.channel != Channel::Radio { net: Net::Tank } => self.indicated = Some((*at, t)),
                Content::Command(Command::Advance | Command::Forward) => { self.urged_until = t + td.urged_s; self.hold_until = 0.0; }
                Content::Command(Command::Halt) => self.hold_until = t + td.hold_s,
                _ => {}
            }
        }
        let mut acts = vec![];
        let under_fire = obs.belief.under_fire_at.is_some_and(|u| t - u < td.hatch_shut_s);
        let enemy_inf: Vec<(V2, f64, rb_core::belief::ContactKey, bool)> = obs.belief.contacts.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.down && (c.visible || t - c.last_seen < 10.0 || t - c.last_fired < 10.0))
            .map(|c| (c.pos, c.pos.dist(v.pos), c.key, c.visible)).collect();
        let close_inf = enemy_inf.iter().any(|c| c.1 < td.hatch_shut_m);
        if v.has_hatch {
            let shut = under_fire || close_inf;
            if v.hatch_open && shut { acts.push(Act::Hatch(false)); } else if !v.hatch_open && !shut && v.role == SlotRole::Commander && obs.belief.under_fire_at.is_none_or(|u| t - u > 90.0) { acts.push(Act::Hatch(true)); }
        }
        let (order, _) = self.orders.select(obs);
        self.order_id = order.as_ref().map(|o| o.id);
        let (place, area) = order.as_ref().map_or((None, None), |o| task_place(&o.task));
        let withdrawing = order.as_ref().is_some_and(|o| matches!(o.task, Task::Withdraw { .. }));
        // Fire and shift (`shift_rounds`): the firing point he holds is the order's place until
        // he first shifts; main-gun rounds fired from it are counted.
        let defend = order.as_ref().and_then(|o| if let Task::Defend { pos, facing } = o.task { Some((pos, facing)) } else { None });
        if td.shift_rounds > 0.0 {
            match defend {
                Some((opos, _)) if self.fire_pt.is_none_or(|f| f.0.dist(opos) > 0.5) => { self.fire_pt = Some((opos, opos)); self.rounds_here = 0; self.shift = None; self.on_point_since = None; }
                None => { self.fire_pt = None; self.shift = None; }
                _ => {}
            }
            let gun_now: u32 = v.mounts.iter().filter(|m| m.gun).map(|m| m.stowed.iter().map(|s| s.2).sum::<u32>() + m.loaded.map_or(0, |_| 1)).sum();
            if let (Some(f), Some(prev)) = (self.fire_pt, self.gun_last) {
                let on = v.pos.dist(f.1) < 8.0;
                if on && gun_now < prev { self.rounds_here += prev - gun_now; }
                if on { if self.on_point_since.is_none() && v.speed.abs() < 0.5 { self.on_point_since = Some(t); } } else { self.on_point_since = None; }
            }
            self.gun_last = Some(gun_now);
        }
        let place = match (place, self.fire_pt) { (Some(_), Some(f)) if defend.is_some() => Some(f.1), _ => place };
        // Shelled on a firing position, no enemy armour believed close: off it into defilade
        // until the fire has been quiet a while (`shelled_back_m`; the order's place is taken
        // up again by the movement below).
        if td.shelled_back_m > 0.0 && v.can_move {
            if let Some(Task::Defend { pos, facing }) = order.as_ref().map(|o| o.task.clone()) {
                // ... or shells still bursting on the position he has left (he watches them fall).
                let shelled = obs.belief.under_fire_at.is_some_and(|u| t - u < td.shelled_quiet_s) || obs.belief.shelled_near(t, pos, POSITION_SHELLED_M, td.shelled_quiet_s);
                // Enemy armour close to the position: as he last saw it, or, unseen since and then
                // moving toward the position, where it will have got to at `unseen_advance_mps`;
                // and he allows for the ground it covers while he drives back up.
                let lead = if td.unseen_advance_mps > 0.0 { v.pos.dist(pos) * RETURN_LEAD } else { 0.0 };
                let armour_close = obs.belief.vehicles.iter().any(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && !c.heard_only && {
                    let d = c.pos.dist(pos);
                    let coming = !c.visible && c.moving && td.unseen_advance_mps > 0.0 && (pos - c.pos).norm().dot(V2::from_angle(c.heading)) > 0.5;
                    (if coming { (d - td.unseen_advance_mps * (t - c.last_seen)).max(0.0) } else { d }) < td.shelled_armour_m + lead
                });
                if shelled && !armour_close {
                    self.shift = None;
                    let back = *self.shelled_to.get_or_insert_with(|| {
                        let f = V2::from_angle(facing);
                        let d = if td.shelled_dead_ground > 0.0 { dead_ground_back(obs.map, pos, f, td.shelled_back_m) } else { td.shelled_back_m };
                        obs.map.clamp(pos - f * d)
                    });
                    self.why = "off the position: shelled";
                    if v.pos.dist(back) > 4.0 { if v.moving_to.is_none_or(|m| m.dist(back) > 2.0) { acts.push(Act::Drive { to: Some(back), speed: -1.0 }); } }
                    else if v.moving_to.is_some() { acts.push(Act::Drive { to: None, speed: 0.0 }); }
                    if v.has_hatch && v.hatch_open { acts.push(Act::Hatch(false)); }
                    return acts
                }
                self.shelled_to = None;
            }
        }
        // Fire and shift: enough rounds from this point, or a round has struck us on it, and no
        // enemy armour close: down into the dead ground behind, along it, and up at the next
        // point (the order's movement below takes him up onto it).
        if let (true, Some(f), Some((_, facing))) = (td.shift_rounds > 0.0 && v.can_move && !withdrawing, self.fire_pt, defend) {
            let armour_close = obs.belief.vehicles.iter().any(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && !c.heard_only && c.class.is_some_and(|k| k.armoured()) && c.pos.dist(v.pos) < td.shift_close_m);
            if self.shift.is_some() && armour_close { self.shift = None; }
            if self.shift.is_none() && !armour_close && v.pos.dist(f.1) < 8.0 {
                let struck = v.hit_at.is_some_and(|h| self.on_point_since.is_some_and(|s| h > s) && v.perforated_at.is_none_or(|p| p < h));
                if self.rounds_here as f64 >= td.shift_rounds || struck {
                    let fv = V2::from_angle(facing);
                    let first = if self.shifts % 2 == 0 { 1.0 } else { -1.0 };
                    let gun = v.mounts.iter().find(|m| m.gun).map(|m| (m.elev, m.muzzle_h, v.length_m));
                    match shift_plan(obs, td, f.1, fv, first, gun) {
                        Some((back, behind, next)) => { self.shift = Some((back, behind, 0)); self.fire_pt = Some((f.0, next)); self.shifts += 1; }
                        None => { self.why = "fire and shift: no covered way"; }
                    }
                    // (no covered way: he stays and counts afresh)
                    self.rounds_here = 0; self.on_point_since = Some(t);
                }
            }
            if let Some((back, behind, stage)) = self.shift {
                let goal = if stage == 0 { back } else { behind };
                if v.pos.dist(goal) > 4.0 {
                    self.why = if stage == 0 { "fire and shift: down into dead ground" } else { "fire and shift: to the next firing point" };
                    if v.moving_to.is_none_or(|m| m.dist(goal) > 2.0) { acts.push(Act::Drive { to: Some(goal), speed: if stage == 0 { -1.0 } else { 0.0 } }); }
                    return acts
                }
                self.shift = if stage == 0 { Some((back, behind, 1)) } else { None };
                if self.shift.is_some() { self.why = "fire and shift: to the next firing point"; acts.push(Act::Drive { to: Some(behind), speed: 0.0 }); return acts }
            }
        }
        // Fire only on order (or in self-defence) when the order holds fire.
        let sprung = obs.belief.vehicles.iter().any(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && c.visible && c.pos.dist(v.pos) < td.ambush_m);
        let hold_fire = order.as_ref().is_some_and(|o| !o.fire_at_will) && !under_fire && !sprung;
        // The ammunition rule (docs/65 §65.18.1): "fire is opened as soon as it is possible to
        // inflict material loss, but this rule must be modified to suit the ammunition supply"
        // (Infantry Drill Regulations, 1911, ¶323; docs/42). A crew keeps rounds enough to give
        // every enemy tank it knows of the same chance: it engages one only while the rounds it
        // judges an even chance of a hit to take (`FoeAssessment::rounds_even`, the bracket
        // closing on each round seen) are within its armour-piercing rounds left over the enemy
        // armour it faces, and with the range closing (it comes on, or we do) only for an even
        // chance with the first round: the chance is better for waiting; at a tank firing on it
        // (its gun on us, seen or heard firing within `hatch_shut_s`), within all it has left
        // (grade C for the practice, D for the form: no figure is set).
        let ap_left: f64 = v.mounts.iter().filter(|m| m.gun).map(|m| {
            let ap = |k: RoundKind| matches!(k, RoundKind::Ap | RoundKind::Apcr | RoundKind::Heat);
            m.stowed.iter().filter(|s| ap(s.1)).map(|s| s.2).sum::<u32>() + m.loaded.filter(|r| m.stowed.iter().any(|s| s.0 == *r && ap(s.1))).map_or(0, |_| 1)
        }).sum::<u32>() as f64;
        let faced = obs.belief.vehicles.iter().filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && !c.heard_only && c.class.is_some_and(|k| k.armoured()) && t - c.last_seen < ECONOMY_SEEN_S).count().max(1) as f64;
        // Targets: enemy armour first (the most dangerous: closest, with its gun on us).
        let foe = obs.belief.vehicles.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && firing_mark(c, t, 15.0))
            .filter(|c| c.class.is_some_and(|k| k.armoured()))
            .map(|c| {
                let r = c.pos.dist(v.pos);
                let to_us = (v.pos - c.pos).angle();
                let aim = c.turret_bearing.unwrap_or(c.heading);
                let on_us = c.visually_identified && rb_core::geom::angle_diff(aim, to_us).abs() < 0.3;
                // Which face it shows us, and whether our gun beats it there (a type we know).
                let front = rb_core::geom::angle_diff(c.heading, to_us).abs() < 0.8;
                let fa = v.foes.iter().find(|f| f.key == c.key);
                let we_beat = fa.is_none_or(|f| if front { f.we_beat_front } else { f.we_beat_side });
                let threat = on_us && front && fa.is_some_and(|f| f.it_beats_our_front && !f.we_beat_front);
                let ph = fa.map_or(1.0, |f| f.p_hit);
                let even = fa.map_or(1.0, |f| f.rounds_even);
                let firing_on_us = on_us && t - c.last_fired < td.hatch_shut_s;
                // The range closing (it comes on toward us, or our orders take us toward it): the
                // chance will be better for waiting, so he holds for an even chance with the first
                // round (`rounds_even` 1).
                let comes_on = c.moving && V2::from_angle(c.heading).dot((v.pos - c.pos).norm()) > 0.5;
                let we_go_on = order.as_ref().is_some_and(|o| match o.task { Task::Assault { obj } => (obj - v.pos).dot(c.pos - v.pos) > 0.0, Task::Move { to, .. } => (to - v.pos).dot(c.pos - v.pos) > 0.0, _ => false });
                let budget = if firing_on_us { ap_left } else if comes_on || we_go_on { 1.0 } else { ap_left / faced };
                (r * if on_us { 0.5 } else { 1.0 } * if we_beat { 1.0 } else { 2.0 }, r, c.key, c.pos, threat && c.visible, we_beat, front, c.heading, ph, even <= budget.max(1.0))
            })
            .filter(|x| x.1 < td.ap_range_m && x.8 >= td.ap_min_p && !hold_fire)
            .collect::<Vec<_>>();
        // Rounds gone from the AP stock since the last step went at what he engaged then.
        let ap_now: u32 = v.mounts.iter().filter(|m| m.gun).map(|m| {
            let ap = |k: RoundKind| matches!(k, RoundKind::Ap | RoundKind::Apcr | RoundKind::Heat);
            m.stowed.iter().filter(|s| ap(s.1)).map(|s| s.2).sum::<u32>() + m.loaded.filter(|r| m.stowed.iter().any(|s| s.0 == *r && ap(s.1))).map_or(0, |_| 1)
        }).sum();
        if let (Some(prev), Some((k, fr))) = (self.ap_last, self.ap_target) {
            if ap_now < prev {
                match self.shots_at.iter_mut().find(|x| x.0 == k && x.1 == fr) {
                    Some(x) if x.3.dist(v.pos) < td.futile_place_m => x.2 += prev - ap_now,
                    Some(x) => { x.2 = prev - ap_now; x.3 = v.pos; }
                    None => self.shots_at.push((k, fr, prev - ap_now, v.pos)),
                }
            }
        }
        self.ap_last = Some(ap_now);
        self.ap_target = None;
        // A vehicle our rounds did nothing to from here, at the face it shows: not engaged
        // from here again (the crew of Singling seed 1 fired 48 rounds of APC from 135 m into
        // a Panther's side at 73 deg, every one stopped).
        let futile = |k: ContactKey, front: bool, we_beat: bool, at: V2| self.shots_at.iter()
            .any(|x| x.0 == k && x.1 == front && x.3.dist(at) < td.futile_place_m && x.2 as f64 >= if we_beat { td.futile_rounds } else { td.futile_rounds_proof });
        let proof: Vec<(f64, ContactKey, V2, f64)> = foe.iter().filter(|x| futile(x.2, x.6, x.5, v.pos)).map(|x| (x.1, x.2, x.3, x.7)).collect();
        let foe: Vec<_> = foe.into_iter().filter(|x| !futile(x.2, x.6, x.5, v.pos)).collect();
        // Enemy armour seen is called on the tank net, so every tank of ours knows of it (the
        // radio was the tanks' great advantage over infantry: SCR-508/528, Fu 5; docs/15).
        if td.call_armour > 0.0 && obs.me.speaking_until.is_none() && !matches!(obs.me.busy, rb_core::person::Busy::Speaking { .. }) {
            self.called.retain(|c| t - c.1 < ARMOUR_CALL_S);
            if let Some(c) = obs.belief.vehicles.iter().find(|c| c.side.is_some_and(|s| s != me.side) && c.visible && c.visually_identified && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && !self.called.iter().any(|x| x.0 == c.key)) {
                self.called.push((c.key, t));
                acts.push(Act::Say { channel: Channel::Radio { net: Net::Tank }, to: Addressee::All, content: Content::Report(Report::Armour { key: Some(c.key), at: c.pos, observed_at: t }) });
            }
        }
        // The threat to back away from (the most pressing one), and the armour to engage (one
        // whose shown face we beat, or any within `AP_HOPELESS_M`).
        let threat = foe.iter().filter(|x| x.4).min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.3);
        // A target with a friend in the line of fire (`line_of_fire_m`) is passed over for the next
        // one; with none clear the crew neither halt nor lay on it (they had sat laid on a masked
        // target, firing nothing, while the advance waited: Singling, docs/24 §9).
        // (Not one the ammunition rule holds fire on: it is still a threat to back from, above.)
        let foes: Vec<_> = foe.into_iter().filter(|x| x.9 && (x.5 || x.1 < td.ap_hopeless_m))
            .filter(|x| td.line_of_fire_m <= 0.0 || !friend_in_line(obs, v.pos, x.3, td.line_of_fire_m)).collect();
        let foe = foes.iter().copied().min_by(|a, b| a.0.total_cmp(&b.0));
        // Our gun did nothing to the nearest of them from here: work round to its flank, out of
        // the line of its gun, and take it from the side (or, unable to move, leave it to others
        // and keep calling it on the net).
        if let Some(f) = self.flanking {
            let gone = obs.belief.vehicle(f.1).is_none_or(|c| c.knocked_out) || t > f.2 || v.pos.dist(f.0) < 10.0;
            if gone { self.flanking = None; }
        }
        if self.flanking.is_none() && v.can_move && !withdrawing {
            if let Some(&(r, key, pos, heading)) = proof.iter().min_by(|a, b| a.0.total_cmp(&b.0)) {
                let fwd = V2::from_angle(heading);
                let side = fwd.perp();
                let s = if (v.pos - pos).dot(side) >= 0.0 { 1.0 } else { -1.0 };
                let rr = r.clamp(td.flank_min_m, td.flank_max_m);
                let to = obs.map.clamp(pos + side * (s * rr) - fwd * (0.3 * rr));
                self.flanking = Some((to, key, t + td.flank_s));
            }
        }
        // A frontal threat (its gun on us, its front proof against ours, ours not against its):
        // back out of its sight, then hold before going on (the order's place).
        if let Some((pos, until)) = self.backing {
            if t > until { self.backing = None; }
            else if v.reversing && (threat.is_none() || v.pos.dist(pos) < 3.0) { self.why = "backed out: hold"; self.backing = Some((v.pos, until)); return vec![Act::Drive { to: None, speed: 0.0 }] }
        }
        // (A short-halt assault, `assault_bound_s`, presses on instead: the Soviet-pattern attack
        // does not back off a tank it cannot beat from the front; FM 100-2-1, 1984.)
        let pressing = td.assault_bound_s > 0.0 && order.as_ref().is_some_and(|o| matches!(o.task, Task::Assault { .. }));
        if let (Some(tp), true, None) = (threat, v.can_move && !withdrawing && !pressing, self.backing) {
            {
                let back = v.pos - (tp - v.pos).norm() * td.back_off_m;
                let back = obs.map.clamp(back);
                self.backing = Some((back, t + td.back_hold_s));
                self.why = "back out of a frontal threat";
                let mut acts = vec![Act::Drive { to: Some(back), speed: -1.0 }];
                if v.has_hatch && v.hatch_open { acts.push(Act::Hatch(false)); }
                return acts
            }
        }
        let holding = self.backing.is_some();
        let round_of = |g: usize, want: &[RoundKind]| -> Option<rb_core::platform::RoundTypeId> {
            let m = &v.mounts[g];
            m.stowed.iter().filter(|s| want.contains(&s.1) && s.2 > 0).map(|s| s.0).next()
                .or_else(|| m.loaded.filter(|r| m.stowed.iter().any(|s| s.0 == *r && want.contains(&s.1))))
        };
        // The gun he directs (docs/33 §8): at armour, the first manned gun that has an
        // armour-piercing round (the main armament: the pack lists it first; an M3's 75 mm before
        // its 37 mm); at anything else, the manned gun that bears with the least turn of the hull
        // (a turret gun: none; a sponson's arc about its beam), the first on a tie. A vehicle
        // with one gun: that gun, as before. The other guns fight on their own (below).
        let manned = |m: &rb_core::control::MountView| m.gun && m.operator_able;
        let ap_gun = v.mounts.iter().enumerate().position(|(k, m)| manned(m) && round_of(k, &[RoundKind::Ap, RoundKind::Apcr, RoundKind::Heat]).is_some())
            .or_else(|| v.mounts.iter().position(manned));
        let gun_for = |at: V2| -> Option<usize> {
            let b = (at - v.pos).angle();
            v.mounts.iter().enumerate().filter(|(_, m)| manned(m))
                .map(|(k, m)| (k, m.arc.filter(|_| !m.turret).map_or(0.0, |(h, half)| (rb_core::geom::angle_diff(b, h).abs() - half).max(0.0))))
                .fold(None, |best: Option<(usize, f64)>, (k, x)| if best.is_none_or(|b| x < b.1) { Some((k, x)) } else { best }).map(|b| b.0)
        };
        let ready = |g: Option<usize>| g.filter(|&g| v.gun_ok && v.mounts[g].ready);
        let ready_gun = ready(ap_gun);
        let mut halt = false;
        let mut fired = false;
        if let Some((_, r, key, pos, _, _, front, _, _, _)) = foe {
            self.ap_target = Some((key, front));
            // Armour: turn the turret on it, halt, fire armour-piercing.
            acts.push(Act::Traverse((pos - v.pos).angle()));
            let assaulting = td.assault_bound_s > 0.0 && order.as_ref().is_some_and(|o| matches!(o.task, Task::Assault { .. }));
            // Off the firing position he is to hold, the armour still far: he gets onto it first
            // (`position_first_m`) rather than halt in the open to lay.
            let to_position = td.position_first_m > 0.0 && r > td.position_first_m && v.can_move
                && defend.is_some() && place.is_some_and(|p| p.dist(v.pos) > 8.0);
            if to_position { self.why = "to the firing position first"; }
            if !withdrawing && !(assaulting && t < self.bound_on_until) && !to_position { halt = true; }
            let masked = td.line_of_fire_m > 0.0 && friend_in_line(obs, v.pos, pos, td.line_of_fire_m);
            if masked { self.why = "a friend in the line of fire"; }
            if let (Some(g), false) = (ready_gun, masked) {
                if let Some(rd) = round_of(g, &[RoundKind::Ap, RoundKind::Apcr, RoundKind::Heat]) {
                    acts.push(Act::FireMount { mount: g as u8, at: AimPoint::Contact(key), round: Some(rd), rounds: 1 });
                    fired = true;
                }
            }
            // A short halt: the round gone (the gun loading again) or the halt's time up: on again.
            if assaulting && halt {
                let since = *self.short_halt_since.get_or_insert(t);
                let shot = !v.mounts.iter().any(|m| m.gun && m.ready) && v.speed.abs() < 0.5;
                if shot || t - since > td.assault_halt_s { self.bound_on_until = t + td.assault_bound_s; self.short_halt_since = None; halt = false; }
            } else { self.short_halt_since = None; }
            self.target = Some(AimPoint::Contact(key));
            self.why = if r < 400.0 { "engage tank close" } else { "engage tank" };
        }
        // An enemy anti-tank gun (docs/21), when no armour is engaged: seen, turn the front to it
        // and put high explosive and the machine guns on it; lost from sight while we are in its
        // arc and its gun beats our front, back out of the arc (reversing, front kept to it) and
        // search its place with HE. Tank crews' practice against Pak (FM 17-30, 1942; Doubler,
        // Closing with the Enemy, 1994; grade C for the practice, D for the figures).
        let mut face_gun: Option<V2> = None;
        // Holding a position: the front turned to the armour that threatens us, else to the one
        // engaged (`face_armour_rad`).
        let face_armour = (td.face_armour_rad > 0.0 && v.can_move && !withdrawing && self.backing.is_none()
            && (order.as_ref().is_some_and(|o| matches!(o.task, Task::Defend { .. })) || place.is_some_and(|p| p.dist(v.pos) < 8.0)))
            .then(|| threat.or(foe.map(|f| f.3))).flatten()
            .filter(|p| rb_core::geom::angle_diff(v.heading, (*p - v.pos).angle()).abs() > td.face_armour_rad);
        if !fired && foe.is_none() {
            let atg = obs.belief.vehicles.iter()
                .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && c.class == Some(rb_core::platform::PlatformClass::Gun) && firing_mark(c, t, ATG_MEMORY_S))
                .map(|c| (c.pos.dist(v.pos), c)).filter(|x| x.0 < td.he_range_m).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((r, c)) = atg {
                let to_gun = (c.pos - v.pos).norm();
                let bearing = to_gun.angle();
                let in_arc = rb_core::geom::angle_diff(c.heading, (v.pos - c.pos).angle()).abs() < ATG_ARC_RAD;
                let dangerous = v.foes.iter().find(|f| f.key == c.key).is_none_or(|f| f.it_beats_our_front);
                let he = ready(gun_for(c.pos)).and_then(|g| round_of(g, &[RoundKind::He]).or_else(|| round_of(g, &[RoundKind::Ap, RoundKind::Apcr])).map(|rd| (g, rd)));
                if !c.visible && in_arc && dangerous && v.can_move && !withdrawing && self.backing.is_none() && !in_defile(obs.map, v.pos, V2::from_angle(v.heading)) {
                    let across = V2::from_angle(c.heading).perp();
                    let s = if (v.pos - c.pos).dot(across) >= 0.0 { 1.0 } else { -1.0 };
                    let back = obs.map.clamp(v.pos - to_gun * td.atg_back_m + across * (s * td.atg_back_m));
                    self.backing = Some((back, t + td.back_hold_s));
                    self.why = "back out of an anti-tank gun's arc";
                    acts.push(Act::Traverse(bearing));
                    acts.push(Act::Drive { to: Some(back), speed: -1.0 });
                    if let Some((g, rd)) = he { acts.push(Act::FireMount { mount: g as u8, at: AimPoint::Area(c.pos), round: Some(rd), rounds: 1 }); }
                    self.target = Some(AimPoint::Area(c.pos));
                    return acts
                }
                if c.visible && !hold_fire && !(td.line_of_fire_m > 0.0 && friend_in_line(obs, v.pos, c.pos, td.line_of_fire_m)) {
                    acts.push(Act::Traverse(bearing));
                    if !withdrawing { halt = true; }
                    if v.can_move && !withdrawing && rb_core::geom::angle_diff(v.heading, bearing).abs() > ATG_FACE_RAD { face_gun = Some(c.pos); }
                    if let Some((g, rd)) = he { acts.push(Act::FireMount { mount: g as u8, at: AimPoint::Area(c.pos), round: Some(rd), rounds: 1 }); fired = true; }
                    if r < td.mg_range_m {
                        for (k, m) in v.mounts.iter().enumerate() {
                            if m.gun || !m.ready || !m.usable || m.belt == 0 { continue }
                            if let Some((h, half)) = m.arc { if rb_core::geom::angle_diff(bearing, h).abs() > half { continue } }
                            let mut rng = crate::util::rng_for(obs, 60 + k as u64);
                            acts.push(Act::FireMount { mount: k as u8, at: AimPoint::Area(c.pos), round: None, rounds: doc.burst(WeaponClass::Gpmg, &mut rng) });
                            fired = true;
                        }
                    }
                    self.target = Some(AimPoint::Area(c.pos));
                    self.why = "HE and MG on an anti-tank gun";
                }
            }
        }
        if !fired {

            // Infantry: the nearest seen; MGs, or HE at a group or a man under cover.
            // (not one with a friend in the line: `line_of_fire_m`, men and vehicles)
            let lof = |at: V2| td.line_of_fire_m > 0.0 && friend_in_line(obs, v.pos, at, td.line_of_fire_m);
            let mut tgt = enemy_inf.iter().filter(|c| c.1 < td.he_range_m && !hold_fire && !lof(c.0)).min_by(|a, b| a.1.total_cmp(&b.1)).copied();
            let mut shown = false;
            // A target the infantry showed him, when he has none of his own (docs/15).
            if tgt.is_none() && !hold_fire {
                if let Some((at, since)) = self.indicated.filter(|x| td.with_infantry > 0.0 && t - x.1 < td.indicated_s && x.0.dist(v.pos) < td.he_range_m && clear_of_friends(obs, td, x.0) && !lof(x.0)) {
                    let _ = since;
                    tgt = Some((at, at.dist(v.pos), ContactKey(u32::MAX), false));
                    shown = true;
                }
            }
            if let Some((pos, r, key, vis)) = tgt {
                self.target = Some(if vis { AimPoint::Contact(key) } else { AimPoint::Area(pos) });
                if foe.is_none() { acts.push(Act::Traverse((pos - v.pos).angle())); }
                let group = enemy_inf.iter().filter(|c| c.0.dist(pos) < 15.0).count();
                let at = if vis { AimPoint::Contact(key) } else { AimPoint::Area(pos) };
                let mut done = false;
                if (group >= 3 || !vis || r > td.mg_range_m) && r > 60.0 {
                    if let (Some(g), true) = (ready(gun_for(pos)), foe.is_none()) {
                        if let Some(rd) = round_of(g, &[RoundKind::He]) {
                            acts.push(Act::FireMount { mount: g as u8, at, round: Some(rd), rounds: 1 });
                            done = true;
                            self.why = if shown { "HE on a target the infantry showed" } else { "HE on infantry" };
                        }
                    }
                }
                if !done && r < td.mg_range_m {
                    for (k, m) in v.mounts.iter().enumerate() {
                        if m.gun || !m.ready || !m.usable || m.belt == 0 { continue }
                        if m.turret && foe.is_some() { continue }
                        if let Some((h, half)) = m.arc { if rb_core::geom::angle_diff((pos - v.pos).angle(), h).abs() > half { continue } }
                        // Bursts as the crew's army teaches its machine gunners (the pack's
                        // `burst` table for a gpmg: US 5-10, German 5-10 rounds; FM 23-55, 1940,
                        // and H.Dv. 73: short bursts, fire adjusted by the strike and tracer
                        // between them). Before, 15 rounds inside 200 m and 25 beyond: with a
                        // mount's tight group nearly all on the man laid on (about 3.7 bullets a
                        // man hit, 0.8 of the men first hit by a tank MG killed; docs/17).
                        let mut rng = crate::util::rng_for(obs, 40 + k as u64);
                        let burst = doc.burst(WeaponClass::Gpmg, &mut rng);
                        acts.push(Act::FireMount { mount: k as u8, at, round: None, rounds: burst });
                        self.why = if shown { "MG on a target the infantry showed" } else { "MG on infantry" };
                    }
                }
            } else if let (Some(a), Some(g), true) = (area, area.and_then(|a| ready(gun_for(a))), area.is_some_and(|a| clear_of_friends(obs, td, a) && !lof(a))) {
                // An area to fire on (support by fire, suppress): HE and the coax.
                acts.push(Act::Traverse((a - v.pos).angle()));
                if let Some(rd) = round_of(g, &[RoundKind::He]) { acts.push(Act::FireMount { mount: g as u8, at: AimPoint::Area(a), round: Some(rd), rounds: 1 }); }
                self.target = Some(AimPoint::Area(a));
                self.why = "fire on area";
            }
        }
        // Every other manned gun fights at once, each at what is in its own arc (docs/33 §8):
        // armour first (armour-piercing; one whose shown face we beat, or within
        // `ap_hopeless_m`), else the nearest enemy infantry beyond 60 m in reach of high
        // explosive; a turret gun only on the turret's present bearing (the turret is the
        // directed gun's), a hull gun only within its arc (it does not turn the hull). The Mark
        // I's two sponson 6-pdrs, an M3's 75 mm in the hull and 37 mm in the turret. Not reached
        // with one gun.
        if v.gun_ok && !hold_fire && v.mounts.iter().filter(|m| m.gun).count() > 1 {
            let used: Vec<u8> = acts.iter().filter_map(|a| if let Act::FireMount { mount, .. } = a { Some(*mount) } else { None }).collect();
            let lof = |at: V2| td.line_of_fire_m > 0.0 && friend_in_line(obs, v.pos, at, td.line_of_fire_m);
            for (k, m) in v.mounts.iter().enumerate() {
                if !manned(m) || !m.ready || used.contains(&(k as u8)) { continue }
                let bears = |at: V2| {
                    let b = (at - v.pos).angle();
                    if m.turret { rb_core::geom::angle_diff(b, v.turret_bearing).abs() <= 0.03 } else { m.arc.is_none_or(|(h, half)| rb_core::geom::angle_diff(b, h).abs() <= half) }
                };
                let armour = foes.iter().filter(|x| bears(x.3)).min_by(|a, b| a.0.total_cmp(&b.0));
                if let (Some(x), Some(rd)) = (armour, round_of(k, &[RoundKind::Ap, RoundKind::Apcr, RoundKind::Heat])) {
                    acts.push(Act::FireMount { mount: k as u8, at: AimPoint::Contact(x.2), round: Some(rd), rounds: 1 });
                    continue
                }
                let inf = enemy_inf.iter().filter(|c| c.1 < td.he_range_m && c.1 > 60.0 && bears(c.0) && !lof(c.0)).min_by(|a, b| a.1.total_cmp(&b.1));
                if let (Some(c), Some(rd)) = (inf, round_of(k, &[RoundKind::He])) {
                    acts.push(Act::FireMount { mount: k as u8, at: if c.3 { AimPoint::Contact(c.2) } else { AimPoint::Area(c.0) }, round: Some(rd), rounds: 1 });
                }
            }
        }
        // Movement: to the order's place, halting to fight armour.
        let mut drive_to = if halt || holding || !v.can_move { None } else { place.filter(|p| p.dist(v.pos) > 6.0) };
        // With infantry (docs/15): in open country the tank leads or overwatches, at most
        // `TANK_LEAD_OPEN_M` ahead of the infantry; in close country they lead and it follows
        // `INF_LEAD_CLOSE_M` behind their front; it waits for them rather than running ahead,
        // unless they call it on ("move up"), and holds when they say so. Bounds with halts to
        // overwatch once the enemy is about.
        let advancing = order.as_ref().is_some_and(|o| matches!(o.task, Task::Move { .. } | Task::Assault { .. }));
        let mut overwatch = None;
        if let (Some(p), true) = (drive_to, advancing) {
            let d = (p - v.pos).norm();
            // The attacker's deployment (`deploy_m`): in column behind the vehicle ahead until
            // within the deployment distance of the objective or the enemy, or fired on.
            let assault = order.as_ref().is_some_and(|o| matches!(o.task, Task::Assault { .. }));
            if td.deploy_m > 0.0 && assault && !self.deployed {
                let near = obs.belief.vehicles.iter().filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && !c.heard_only && t - c.last_seen < 60.0)
                    .map(|c| c.pos.dist(v.pos)).fold(f64::INFINITY, f64::min);
                let fired_on = obs.belief.under_fire_at.is_some_and(|u| t - u < 10.0);
                if p.dist(v.pos) < td.deploy_m || near < td.deploy_m || fired_on { self.deployed = true; self.col_leader = None; }
            }
            let in_column = td.deploy_m > 0.0 && assault && !self.deployed;
            if in_column {
                let mate = |c: &&rb_core::belief::VehicleContact| c.side == Some(me.side) && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && t - c.last_seen < 30.0;
                let kept = self.col_leader.and_then(|k| obs.belief.vehicle(k)).filter(|c| mate(c) && (c.pos - v.pos).dot(d) > -10.0).map(|c| c.key);
                self.col_leader = kept.or_else(|| obs.belief.vehicles.iter().filter(mate)
                    .filter(|c| { let r = c.pos - v.pos; let a = r.dot(d); a > 5.0 && a < 4.0 * td.column_interval_m && (r - d * a).len() < 25.0 })
                    .min_by(|a, b| a.pos.dist(v.pos).total_cmp(&b.pos.dist(v.pos))).map(|c| c.key));
                if let Some(l) = self.col_leader.and_then(|k| obs.belief.vehicle(k)) {
                    let gap = l.pos.dist(v.pos);
                    if gap <= td.column_interval_m + 3.0 { drive_to = None; self.why = "in column: closed up"; }
                    else { drive_to = Some(obs.map.clamp(l.pos - (l.pos - v.pos).norm() * td.column_interval_m)); self.why = "in column"; }
                } else { self.why = "in column: at its head"; }
            }
            let d = drive_to.map_or(d, |q| (q - v.pos).norm());
            let mut along: Vec<f64> = if td.with_infantry > 0.0 { our_infantry(obs, v.pos, td.coop_range_m).iter().map(|q| (*q - v.pos).dot(d)).collect() } else { vec![] };
            let close = close_country(obs.map, v.pos, d);
            let defile = in_defile(obs.map, v.pos, d);
            if t < self.hold_until {
                drive_to = None;
                self.why = "hold: the infantry said so";
            } else if in_column {
                // (in column: no waiting for infantry or keeping a line)
            } else if along.len() >= 3 && t > self.urged_until && !defile {
                along.sort_by(f64::total_cmp);
                let front = along[(along.len() * 3) / 4];
                let may = if close { front - td.inf_lead_close_m } else { front + td.tank_lead_open_m };
                if may < 5.0 {
                    drive_to = None;
                    self.why = if close { "wait: infantry lead in close country" } else { "wait for the infantry" };
                } else if may < p.dist(v.pos) {
                    drive_to = Some(obs.map.clamp(v.pos + d * may));
                }
            }
            // Keep the line with our other tanks: not more than `line_lead_m` ahead of the
            // foremost of them (Kommerscheidt seed 1: Panther 1, which saw none of the grenadiers
            // behind it, drove into the village alone while the four others waited for them).
            let mates: Vec<f64> = obs.belief.vehicles.iter()
                .filter(|c| c.side == Some(me.side) && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && t - c.last_seen < 60.0 && c.pos.dist(v.pos) < td.coop_range_m)
                .map(|c| (c.pos - v.pos).dot(d)).collect();
            if let (Some(q), true) = (drive_to, !mates.is_empty() && t > self.urged_until && !in_column) {
                let front = mates.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                let may = front + td.line_lead_m;
                let since = *self.line_wait_since.get_or_insert(t);
                if t - since > td.line_wait_max_s {
                    // waited long enough: on alone
                } else if may < 5.0 {
                    drive_to = None;
                    self.why = "keep the line with our tanks";
                } else if may < q.dist(v.pos) {
                    drive_to = Some(obs.map.clamp(v.pos + d * may));
                    self.line_wait_since = None;
                } else { self.line_wait_since = None; }
            } else { self.line_wait_since = None; }
            // A vehicle warning alone does not interrupt a column, an explicit
            // "move up", or an assault whose drill specifies continuous bounds.
            if let Some(to) = drive_to.filter(|_| !close && !defile) {
                if obs.belief.under_fire_at.is_some_and(|u| t - u < 120.0) || !enemy_inf.is_empty() {
                    overwatch = Some(Overwatch::FireOrInfantry);
                } else if !in_column && !pressing && t >= self.urged_until {
                    overwatch = vehicle_warning(td, &obs.belief.vehicles, me.side, t, v.pos, to)
                        .or_else(|| briefing_warning(obs.belief,me.side,t,to-v.pos));
                }
            }
        }
        if self.overwatch_halt(td, t, v.pos, overwatch) { drive_to = None; }
        if let (Some((to, _, _)), false, true) = (self.flanking, halt || holding, v.can_move) {
            drive_to = Some(to);
            self.why = "to its flank: our gun did nothing from here";
        }
        // Turning the front to an anti-tank gun: a short pivot toward it.
        if let Some(gp) = face_gun { drive_to = Some(obs.map.clamp(v.pos + (gp - v.pos).norm() * 4.0)); self.why = "turn the front to an anti-tank gun"; }
        else if let Some(gp) = face_armour { drive_to = Some(obs.map.clamp(v.pos + (gp - v.pos).norm() * 4.0)); self.why = "turn the front to the armour"; }
        // Mines he has seen or been told of (docs/20 §4): the driver goes round them if the way
        // round is short, else halts short of them (a tank's front some metres ahead of its centre).
        if let Some(p) = drive_to.filter(|_| !obs.belief.mines.is_empty()) {
            use rb_core::engineering::{mine_route_by, MineRoute};
            drive_to = match mine_route_by(&obs.belief.mines, &obs.belief.lanes, v.pos, p, true) {
                MineRoute::Through(q) => Some(q),
                MineRoute::Around(q) => { self.why = "round the mines"; Some(q) }
                MineRoute::Halt(q) => { self.why = "mines ahead: halt"; let d = (q - v.pos).norm(); let q = q - d * MINE_HALT_EXTRA_M; if (q - v.pos).dot(d) > 1.0 { Some(q) } else { None } }
            };
        }
        let drive_to = drive_to;
        match drive_to {

            Some(p) if v.moving_to.is_none_or(|m| m.dist(p) > 2.0) => { acts.push(Act::Drive { to: Some(p), speed: 0.0 }); if self.why.is_empty() || self.why == "crew" || self.why == "watch" { self.why = "drive"; } }
            None if v.moving_to.is_some() && !v.reversing => acts.push(Act::Drive { to: None, speed: 0.0 }),
            _ => {}
        }
        acts
    }

    /// A crewman on foot after bailing out: away from the wreck and the enemy, then down.
    pub fn bailed_out(&mut self, obs: &Observation) -> Option<Vec<Act>> {
        let wreck = self.bailed?;
        if obs.vehicle.is_some() { return None }
        let me = obs.me;
        // Down behind the hull, away from the threat, first (crossing open ground upright under
        // the fire that knocked the vehicle out is what killed bailed-out crews); then, once the
        // fire has slackened, crawl back out of it (grade T).
        let threat = obs.belief.threat_bearing.map(V2::from_angle).unwrap_or_else(|| (wreck - me.pos).norm());
        let away = |distance, offset| {
            let centre = obs.map.clamp(wreck - threat * distance);
            let offset = obs.map.clamp(offset);
            if rb_core::nav::leg_blocked(obs.map, centre, offset)
                || rb_core::nav::outside(obs.map, offset).is_some() { centre } else { offset }
        };
        match self.bail_stage {
            0 => {
                self.bail_stage = 1;
                self.why = "bailed out: behind the hull";
                let to = away(4.0, wreck + self.bail_place.shelter(threat));
                return Some(vec![Act::Move { to, pace: Pace::Rush }]);
            }
            1 if me.moving_to.is_none() && obs.belief.under_fire_at.is_none_or(|u| obs.t - u > 45.0) => {
                self.bail_stage = 2;
                self.why = "bailed out: crawl clear";
                let to = away(100.0, wreck - threat * 100.0 + threat.perp() * (0.9 * self.bail_place.across()));
                return Some(vec![Act::Move { to, pace: Pace::Crawl }]);
            }
            _ => {}
        }
        if me.moving_to.is_none() && me.posture != Posture::Prone { return Some(vec![Act::Posture(Posture::Prone)]) }
        Some(vec![])
    }
}

/// The anti-tank man's stalk and shot, and the close assault (docs/15).
#[derive(Default)]
pub struct TankHunt {
    pub why: &'static str,
    aimed_at: Option<(ContactKey, Time)>,
    /// Last time an enemy tank was within his reach (to sling the AT weapon again after).
    last_tank_t: Time,
}

/// A charge placed by hand (a weapon whose range is this or less, m) is a close assault: only on
/// a tank that cannot see or answer him well: standing still, or with no infantry of its own near
/// it (`CLOSE_ESCORT_M`), from this far at most (grade C for the conditions: "Panzernahbekämpfung"
/// taught attacking tanks that had lost their infantry or stopped; the figures T).
pub const PLACED_M: f64 = 5.0;

impl TankHunt {
    pub fn step(&mut self, obs: &Observation, order: Option<&Order>, doc: &crate::DoctrineParams) -> Option<Vec<Act>> {
        let ad = &doc.anti_tank;
        let me = obs.me;
        let t = obs.t;
        let in_hand = me.weapon == Some(WeaponClass::AntiTank);
        let slung = me.second == Some(WeaponClass::AntiTank) && me.second_rounds > 0;
        let free = me.busy == rb_core::person::Busy::Free;
        // A spent Panzerfaust thrown away, or the AT weapon slung again when no tank is about:
        // the rifle back in hand.
        if in_hand && me.second.is_some_and(|c| c != WeaponClass::AntiTank) && (me.loaded + me.spare == 0 || t - self.last_tank_t > ad.sling_after_s) {
            if !free { return Some(vec![]) }
            self.why = "rifle back in hand";
            return Some(vec![Act::SwitchWeapon]);
        }
        let rounds = if in_hand { me.loaded + me.spare } else if slung { me.second_rounds } else { 0 };
        if rounds == 0 { return None }
        if matches!(me.nerve, NerveState::Pinned | NerveState::FallingBack | NerveState::Broken) { return None }
        let range = if in_hand { me.weapon_range_m } else { me.second_range_m }.max(1.0);
        let placed = range <= PLACED_M;
        let defending = order.is_some_and(|o| matches!(o.task, Task::Defend { .. } | Task::SupportByFire { .. } | Task::Suppress { .. } | Task::Halt));
        let hold = order.is_some_and(|o| !o.fire_at_will) && obs.belief.under_fire_at.is_none_or(|u| t - u > 30.0);
        let stalk = if hold { 0.0 } else if placed { ad.close_assault_m } else if defending { ad.at_stalk_defend_m } else { ad.at_stalk_attack_m };
        let fire_r = if placed { 4.5 } else { range.min(ad.at_fire_m) };
        let enemy_inf: Vec<V2> = obs.belief.contacts.iter().filter(|c| c.side.is_some_and(|s| s != me.side) && !c.down && t - c.last_seen < 30.0).map(|c| c.pos).collect();
        let (r, key, pos, vis, heading, moving, gun) = obs.belief.vehicles.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.knocked_out && c.class.is_some_and(|k| k.armoured()) && t - c.last_seen < 30.0)
            .map(|c| (c.pos.dist(me.pos), c.key, c.pos, c.visible, c.heading, c.moving, c.turret_bearing.unwrap_or(c.heading)))
            .filter(|x| x.0 < stalk.max(fire_r))
            // A placed charge only on a tank standing still or without its infantry about it.
            .filter(|x| !placed || !x.5 || !enemy_inf.iter().any(|q| q.dist(x.2) < ad.close_escort_m))
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        self.last_tank_t = t;
        // Take the AT weapon up when the tank is coming within reach.
        if !in_hand {
            if r > fire_r + if placed { 15.0 } else { ad.take_up_m } { return self.stalk(obs, r, pos, heading, gun, fire_r, placed) }
            if !free { return Some(vec![]) }
            self.why = if placed { "take up the charge" } else { "take up the AT weapon" };
            return Some(vec![Act::SwitchWeapon]);
        }
        if r <= fire_r && vis {
            let mut acts = vec![];
            if me.posture == Posture::Prone && !placed { acts.push(Act::Posture(Posture::Kneeling)); }
            let at = AimPoint::Contact(key);
            let aim_s = if placed { 1.0 } else { ad.at_aim_s };
            match self.aimed_at {
                Some((k, since)) if k == key && me.aiming == Some(at) && t - since >= aim_s && me.loaded > 0 => {
                    acts.push(Act::Fire { at, rounds: 1 });
                    self.aimed_at = None;
                    self.why = if placed { "close assault: charge on the tank" } else { "fire at tank" };
                }
                Some((k, _)) if k == key && me.aiming == Some(at) => { self.why = if placed { "close assault: placing the charge" } else { "aim at tank" }; }
                _ => { acts.push(Act::Aim(at)); self.aimed_at = Some((key, t)); self.why = "aim at tank"; }
            }
            if me.loaded == 0 { acts = vec![Act::Reload]; self.why = "reload AT"; }
            let _ = moving;
            return Some(acts)
        }
        if hold { self.why = "AT: waiting for it to come into range"; return None }
        self.stalk(obs, r, pos, heading, gun, fire_r, placed)
    }

    /// Work toward a firing point off its flank, toward its rear, on his own side of it; into
    /// cover first while its gun bears on him; crawling when close.
    fn stalk(&mut self, obs: &Observation, r: f64, pos: V2, heading: f64, gun: f64, fire_r: f64, placed: bool) -> Option<Vec<Act>> {
        let me = obs.me;
        let to_me = (me.pos - pos).angle();
        if r < 200.0 && rb_core::geom::angle_diff(gun, to_me).abs() < 0.4 && !crate::util::in_cut(obs.map, me.pos) {
            if let Some(c) = crate::util::cover_from_here(obs.map, me.pos, pos, 20.0).filter(|c| c.dist(me.pos) > 1.5) {
                self.why = "stalk: into cover from its gun";
                if me.moving_to.is_some_and(|m| m.dist(c) < 2.0) { return Some(vec![]) }
                return Some(vec![Act::Move { to: c, pace: Pace::Crawl }]);
            }
        }
        let fwd = V2::from_angle(heading);
        let side = fwd.perp();
        let s = if (me.pos - pos).dot(side) >= 0.0 { 1.0 } else { -1.0 };
        let off = if placed { 2.0 } else { 0.8 * fire_r };
        // Off the flank and a little to the rear (away from the bow MG and the driver's view).
        let to = pos + side * (s * off) - fwd * (if placed { 1.5 } else { 0.3 * fire_r });
        let pace = if r < 200.0 && !placed { Pace::Crawl } else if placed && r < 30.0 { Pace::Rush } else if r < 200.0 { Pace::Crawl } else { Pace::Quick };
        self.why = if placed { "close assault: to its rear" } else { "stalk tank" };
        if me.moving_to.is_some_and(|m| m.dist(to) < 3.0) { return Some(vec![]) }
        Some(vec![Act::Move { to: obs.map.clamp(to), pace }])
    }
}

#[cfg(test)]
mod overwatch_tests {
    use super::*;
    use rb_core::PersonId;

    fn report() -> VehicleContact {
        VehicleContact {
            key: ContactKey(8), source: ContactSource::Reported(PersonId(7)),
            visually_identified: false, visible: false, heard_only: false,
            side: Some(Side(1)), class: Some(PlatformClass::Tank), knocked_out: false,
            pos: V2::new(500.0, 20.0), err_m: 30.0, last_seen: 10.0,
            last_heard: -1e9, last_fired: -1e9, heading: 0.0, turret_bearing: None,
            moving: false, type_name: None,
        }
    }

    #[test]
    fn a_report_alone_cannot_trigger_ap_or_a_search_with_he() {
        for (class, memory) in [(PlatformClass::Tank, 15.0), (PlatformClass::Gun, ATG_MEMORY_S)] {
            let mut c = VehicleContact { class: Some(class), ..report() };
            assert!(!firing_mark(&c, 11.0, memory));
            // The indicated shape comes into view and is then lost.
            c.source = ContactSource::Seen;
            c.visible = true;
            assert!(firing_mark(&c, 11.0, memory));
            c.visible = false;
            assert!(!firing_mark(&c, 11.0, memory));
            c.visually_identified = true;
            assert!(firing_mark(&c, 11.0, memory));
            assert!(!firing_mark(&c, 10.0 + memory, memory));
            // Even a vehicle he knew can now be elsewhere on a report.
            c.source = ContactSource::Reported(PersonId(8));
            assert!(!firing_mark(&c, 11.0, memory));
            c.source = ContactSource::Heard;
            assert!(!firing_mark(&c, 11.0, memory));
        }
    }

    #[test]
    fn sight_and_report_use_their_own_memory_from_observation_time() {
        let td = TankDoctrine { indicated_s: 20.0, ..Default::default() };
        let warning = |t, marks: &[VehicleContact]| vehicle_warning(&td, marks, Side(0), t, V2::ZERO, V2::new(800.0, 0.0));
        let mut mark = report();
        assert_eq!(warning(15.0, &[mark.clone()]), Some(Overwatch::VehicleReport));
        // Seeing the indicated shape does not mean identifying it personally.
        mark.visible = true;
        mark.source = ContactSource::Seen;
        assert_eq!(warning(15.0, &[mark.clone()]), Some(Overwatch::VehicleReport));
        mark.visible = false;
        assert_eq!(warning(30.0, &[mark.clone()]), None);
        mark.visually_identified = true;
        mark.class = Some(PlatformClass::Gun);
        assert_eq!(warning(30.0, &[mark.clone()]), Some(Overwatch::VehicleSight));
        assert_eq!(warning(15.0, &[report(), mark.clone()]), Some(Overwatch::VehicleSight));
        assert_eq!(warning(10.0 + ATG_MEMORY_S, &[mark]), None);
    }

    #[test]
    fn only_credible_hostile_marks_near_the_next_bound_count() {
        let td = TankDoctrine::default();
        let warning = |mark| vehicle_warning(&td, &[mark], Side(0), 20.0, V2::ZERO, V2::new(3000.0, 0.0));
        for ignored in [
            VehicleContact { side: None, ..report() },
            VehicleContact { side: Some(Side(0)), ..report() },
            VehicleContact { class: None, ..report() },
            VehicleContact { class: Some(PlatformClass::Truck), ..report() },
            VehicleContact { knocked_out: true, ..report() },
            VehicleContact { heard_only: true, ..report() },
            VehicleContact { source: ContactSource::Heard, last_heard: 20.0, ..report() },
            VehicleContact { err_m: td.bound_m + 1.0, ..report() },
            VehicleContact { pos: V2::new(td.ap_range_m + td.bound_m + 1.0, 0.0), ..report() },
        ] {
            assert_eq!(warning(ignored), None);
        }
        // An approaching tank can be relevant before we are in range to fire.
        let mark = VehicleContact { pos: V2::new(td.ap_range_m + 0.5 * td.bound_m, 0.0), ..report() };
        assert_eq!(warning(mark.clone()), Some(Overwatch::VehicleReport));
        assert_eq!(vehicle_warning(&td, &[mark], Side(0), 20.0, V2::ZERO, V2::new(-500.0, 0.0)), None);
    }

    #[test]
    fn a_strong_briefing_can_change_the_approach_without_a_known_target() {
        use rb_core::belief::{Belief, EnemyExpectation, ExpectedEnemy};
        let mut b = Belief::default();
        let east = V2::new(200.0,0.0);
        b.expectation = Some(EnemyExpectation::briefing(0.0,ExpectedEnemy::Resistance,0.38));
        assert_eq!(briefing_warning(&b,Side(0),0.0,east),None);
        b.expectation = Some(EnemyExpectation::briefing(0.0,ExpectedEnemy::Resistance,0.62));
        assert_eq!(briefing_warning(&b,Side(0),0.0,east),Some(Overwatch::Briefing));
        assert_eq!(briefing_warning(&b,Side(0),0.0,-east),None);
        assert_eq!(briefing_warning(&b,Side(0),300.0,east),None);
        assert!(b.vehicles.is_empty() && b.contacts.is_empty());
    }

    #[test]
    fn a_warning_bounds_the_advance_without_permanent_or_inherited_halts() {
        let mut crew = Crew { why: "watch", ..Default::default() };
        let td = TankDoctrine { bound_m: 80.0, overwatch_s: 8.0, ..Default::default() };
        let warning = Some(Overwatch::VehicleReport);
        let end = V2::new(81.0, 0.0);
        assert!(!crew.overwatch_halt(&td, 10.0, V2::ZERO, warning));
        assert!(crew.why.contains("reported"));
        assert!(crew.overwatch_halt(&td, 25.0, end, warning));
        assert!(crew.overwatch_halt(&td, 32.0, end, Some(Overwatch::VehicleSight)));
        assert!(!crew.overwatch_halt(&td, 33.0, end, warning));
        assert!(!crew.overwatch_halt(&td, 34.0, end, None));
        assert!(!crew.overwatch_halt(&td, 90.0, V2::ZERO, warning));
        assert!(crew.overwatch_halt(&td, 105.0, end, warning));
        assert!(!crew.overwatch_halt(&td, 106.0, end, None));
        assert!(!crew.overwatch_halt(&TankDoctrine { overwatch_s: 0.0, ..td }, 107.0, end, warning));
        assert!(crew.bound_from.is_none());
    }
}
