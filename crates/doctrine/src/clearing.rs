//! Clearing a linear work (trench, or a hedgerow bank with the enemy strung along it) after the
//! assault has broken into one end of it.
//!
//! Sources (grade C): FM 7-10 (1944), *Rifle Company*, and FM 21-100 (1941), *Soldier's
//! Handbook*: an enemy trench entered is cleared from the point of entry by short bounds; the
//! leading men throw grenades into the next stretch and rush it as soon as they burst, the
//! others follow close behind and cover along the trench; supporting fire is shifted ahead of
//! the clearing party along the work. The Brécourt accounts (Winters 2006; Ambrose 1992; docs/03
//! V2) describe the same: the teams worked along the trench from the western end under the
//! M1919s' fire, grenading each gun position before rushing it.
//!
//! Every man knows the drill and works out his part from what he sees: the work from the map,
//! the enemy along it from his own picture, his place from his leader's position. Nobody needs
//! the true positions (P3).
use rb_core::control::Observation;
use rb_core::V2;

use crate::ground::{bank_near, LinearWork};

/// The party clears along the work while an enemy is believed on it within this distance of
/// the objective, m (beyond it the enemy no longer threatens the objective with aimed small-arms
/// fire; grade D).
pub(crate) const CLEAR_REACH_M: f64 = 150.0;
/// After the enemy was last seen on the trench, the party presumes him in the next bay for this
/// long, s, and places him this far ahead of its leader, m (one bay and the traverse: the throw
/// distance plus a few metres). Grade D.
pub(crate) const CLEAR_PRESUME_S: f64 = 120.0;
pub(crate) const PRESUMED_AHEAD_M: f64 = 20.0;
/// Hostiles within this distance of a trench line count as in the trench, m; of a bank line, m.
const ON_TRENCH_M: f64 = 4.0;
const ON_BANK_M: f64 = 5.0;
/// A contact older than this, or placed less precisely, is not relied on (s, m).
const CONTACT_AGE_S: f64 = 120.0;
const CONTACT_ERR_M: f64 = 15.0;
/// An enemy this close along the work is dealt with first, whichever way the rest lie, m.
const NEAR_FIRST_M: f64 = 25.0;
/// Spacing in the drill along the work, m (grade D: more than the ~3 m within which one grenade
/// takes two men, FM 21-100 "do not bunch"): between the lead pair, from the rear man of the
/// pair back to the leader, and between the men following in file.
pub(crate) const PAIR_GAP_M: f64 = 3.5;
pub(crate) const LEADER_GAP_M: f64 = 5.0;
pub(crate) const FILE_GAP_M: f64 = 4.0;
/// The lead pair throws this far ahead of the front man, m: beyond the 15 m fragment danger
/// radius of the thrower in a straight trench with no traverse to shelter him (grade D).
pub(crate) const THROW_AHEAD_M: f64 = 18.0;
/// In a trench with traverses (a zig-zag trace, legs ~10 m) the pair throws into the next bay,
/// this far ahead of the front man, m: the traverse between shields the thrower, and a shorter
/// throw lands in a 1.2 m cut more often (landing error ~0.1 × range per axis, rb-effects).
/// FM 21-100 (1941): grenades are thrown round the traverse into the next bay (grade C/D).
pub(crate) const TRAVERSE_THROW_AHEAD_M: f64 = 11.0;
/// After the burst the pair rushes to this distance short of the burst point, m.
pub(crate) const SHORT_OF_BURST_M: f64 = 2.0;
/// Without grenades the pair bounds this far at a time, m.
pub(crate) const BARE_BOUND_M: f64 = 10.0;
/// The pair does not draw further ahead of its leader than this, m.
pub(crate) const PAIR_LEASH_M: f64 = 25.0;
/// Supporting fire lands at least this far ahead of the clearing party along the work, m
/// (grade D: the lateral dispersion of an MG firing across the work from 200 m is a few metres;
/// the margin allows for misjudging where the party's front is).
pub(crate) const SHIFT_AHEAD_M: f64 = 35.0;
/// A supporting weapon does not fire where its beaten zone may reach a friend it believes
/// there: within DANGER_LATERAL_M of the line of fire, from DANGER_SHORT_M short of the aim
/// point to DANGER_OVER_M beyond it, nor within DANGER_RADIAL_M of the aim point whichever way
/// (ricochets, and strikes off the aim point). The beaten zone of an MG is long along the line
/// of fire and narrow across it: a few mils of lateral dispersion against tens of metres in
/// range at a few hundred metres (FM 23-55, 1942, M1919A4 cone of fire and beaten zone; grade
/// C for the shape, D for the margins, which also cover the gunner's misjudging where the
/// friends are). So fire across the assault's line of advance continues closer to it than fire
/// along it (FM 7-10, 1944: supporting fires are lifted or shifted by the assault's progress;
/// fire from a flank can be kept on longest).
pub(crate) const DANGER_LATERAL_M: f64 = 10.0;
pub(crate) const DANGER_SHORT_M: f64 = 30.0;
pub(crate) const DANGER_OVER_M: f64 = 40.0;
pub(crate) const DANGER_RADIAL_M: f64 = 15.0;

/// Does fire from `from` aimed at `aim` endanger a friend believed at `friend`? (The beaten
/// zone above. A radial 25 m danger-close test was used before; this test lifts fire earlier
/// when the assault closes along the line of fire and later when it closes across it.)
///
/// A friend inside the beaten zone whom the gun's rounds cannot reach is not endangered: the
/// line from the gun to the middle of a crouching man there (MASK_BODY_Z_M above his ground)
/// runs into a bank, a wall or the ground, and he is not in an excavation. Rounds that fall short or go wide travel along such
/// lines, and an earth bank stops them (core `Material::stop_thickness_m`). Masking is the
/// reason a covered approach lets supporting fire be kept on until the assault leaves it
/// (FM 7-10, 1944: the assault moves under cover of supporting fire as close as the ground
/// allows; FM 23-55, 1942: fire over and past friendly troops is safe where the ground masks
/// them; grade C for the rule, D for the height). Without it the Brécourt base of fire lifted
/// off the MG 42 and the Gruppe leader at the western end while the assault team was still
/// behind the N-S hedgerow 15-20 m west of the gun's line of fire, and the Germans there shot
/// the team up as it came round the corner. The radial margin round the aim point is kept
/// whatever the masking (ricochets and strikes off the aim point).
pub(crate) fn endangers(map: &rb_core::terrain::Terrain, gun_eye: rb_core::V3, aim: V2, friend: V2) -> bool {
    let from = gun_eye.xy();
    let rel = friend - aim;
    if rel.len() < DANGER_RADIAL_M {
        return true;
    }
    let dir = (aim - from).norm();
    let along = rel.dot(dir);
    let in_zone = along > -DANGER_SHORT_M && along < DANGER_OVER_M && rel.cross(dir).abs() < DANGER_LATERAL_M;
    // (a friend in a trench or hole is not masked by its parapet: the fire is going into the
    // work itself, and rounds aimed at it strike inside it)
    in_zone && (map.excavation_at(friend).is_some() || !map.sight(gun_eye, friend.with_z(map.ground(friend) + MASK_BODY_Z_M)).blocked)
}

/// Height above his ground of the point on a friend that a round must reach to endanger him,
/// for the masking test in `endangers`, m (a crouching or kneeling man's chest; grade D).
pub(crate) const MASK_BODY_Z_M: f64 = 0.9;

/// An aimed shot from the base of fire at a man seen on the work needs this margin ahead of
/// the clearing party's front, m (grade D).
pub(crate) const AIMED_AHEAD_M: f64 = 15.0;

/// The drill's frame of reference: the work oriented so that distance along it increases toward
/// the enemy still to be cleared.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    pub work: LinearWork,
    /// Distance along the work of the nearest hostile ahead of the reference point.
    pub enemy_s: f64,
}

/// Find the work through the objective and the enemy still along it, seen from `reference` (the
/// clearing party's leader). `toward_b`: the direction chosen before, kept while there is enemy
/// that way so that the party does not turn about. None when there is no work through the
/// objective, the reference is not on it, or no enemy is believed along it within reach.
pub(crate) fn frame(obs: &Observation, trenches: &[LinearWork], reference: V2, obj: V2, toward_b: Option<bool>) -> Option<(Frame, bool)> {
    let work = trenches
        .iter()
        .filter(|w| w.holds(obj, 6.0, 3.0) && w.holds(reference, 8.0, 10.0))
        .min_by(|x, y| x.lateral(obj).total_cmp(&y.lateral(obj)))
        .copied()
        .or_else(|| bank_near(obs.map, obj, 6.0, reference).filter(|w| w.holds(reference, 8.0, 10.0)))?;
    let on = if work.trench { ON_TRENCH_M } else { ON_BANK_M };
    let t = obs.t;
    let s_ref = work.along(reference);
    let s_obj = work.along(obj);
    let hostiles: Vec<f64> = obs
        .belief
        .hostiles(obs.me.side)
        .filter(|c| (c.visible || (t - c.last_seen <= CONTACT_AGE_S && c.err_m <= CONTACT_ERR_M)) && !c.heard_only && work.holds(c.pos, on, 5.0))
        .map(|c| work.along(c.pos))
        .collect();
    // (an enemy abreast of the reference, within 1 m along the work, is ahead: he is the first to
    // deal with; before, he fell in neither direction, and a party that broke in right on top of
    // a defender cleared away from him with him at its back, cqb-pair)
    let fwd: Vec<f64> = hostiles.iter().copied().filter(|&s| s >= s_ref - 1.0 && s - s_obj <= CLEAR_REACH_M).collect();
    let back: Vec<f64> = hostiles.iter().copied().filter(|&s| s < s_ref - 1.0 && s_obj - s <= CLEAR_REACH_M).collect();
    // a trench is cleared while one enemy is left in it; along a bank the enemy must be strung
    // along it (two or more), else it is an ordinary fight
    let need = if work.trench { 1 } else { 2 };
    let near_f = fwd.iter().map(|s| s - s_ref).fold(f64::INFINITY, f64::min);
    let near_b = back.iter().map(|s| s_ref - s).fold(f64::INFINITY, f64::min);
    let dir = match toward_b {
        Some(true) if fwd.len() >= need => true,
        Some(false) if back.len() >= need => false,
        // the enemy at your elbow first (the short stretch), then the long one
        None if near_f.min(near_b) <= NEAR_FIRST_M && !fwd.is_empty() && !back.is_empty() => near_f <= near_b,
        _ if fwd.len() >= need && fwd.len() >= back.len() => true,
        _ if back.len() >= need => false,
        _ => return None,
    };
    let (w, enemy_s) = if dir {
        (work, fwd.iter().copied().fold(f64::INFINITY, f64::min))
    } else {
        (work.flipped(), work.len() - back.iter().copied().fold(f64::NEG_INFINITY, f64::max))
    };
    Some((Frame { work: w, enemy_s }, dir))
}
