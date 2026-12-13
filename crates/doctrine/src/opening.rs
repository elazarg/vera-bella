//! A man at a wall or a loophole fights from the posture that puts his eye over the top or in the
//! hole (agent K7, docs/36 §14; switch `WALL_POSTURE`, off until measured).
//!
//! Before: a defender's fighting posture behind a wall was a fixed table (rb-doctrine util
//! `fighting_spot`, `prepared_position`): kneeling behind a wall of 0.6-1.2 m, prone behind
//! anything else. So a man posted at a loophole in a 4 m building wall, or behind a 1.3 m
//! parapet, lay down under it and saw nothing (drill-kit-loophole: eye 0.3 m under a 1.3 m sill),
//! and a man kneeling behind a 1.2 m wall had his eye (1.0 m) under its top.
//!
//! The rule (every era; geometry, not a fitted number): behind the wall that faces the enemy,
//! the lowest posture whose eye is at least `OVER_TOP_M` over the wall's top (measured from the
//! ground he stands on: a platform or banquette is ground, as Hougoumont's garden states it);
//! if no posture clears the top and the wall has a loophole within `HOLE_REACH_M` of him, the
//! lowest posture whose eye is within the hole's sill and top, and his place behind the hole;
//! else as before (prone: he cannot fire over it). What he exposes is what that posture leaves
//! above the top or in the hole: the senses and the fire model already read the wall and the
//! hole (rb-senses `Clearance::sight`, rb-effects `first_crossing`), so no exposure is set here.
//!
//! Numbers: the postures' eye heights are rb-core's (`Posture::eye_height_m`: 1.6, 1.0, 0.3 m).
//! `OVER_TOP_M` 0.1 m (grade D, geometry: the eye and the line of the sights just clear the top,
//! the rifle resting on it). Cross-check, sourced: the field-fortification "breast height" for
//! standing fire over a parapet, 4 ft 3 in to 4 ft 6 in (1.30-1.37 m) over the banquette (Mahan,
//! A Treatise on Field Fortification, 1836; Instruction in Military Engineering vol. I, 1870;
//! grade B for the figure), is cleared standing by this rule (1.6 - 0.1 = 1.5 m over the
//! ground), and kneeling fire over 3 ft (0.9 m) cover, as the same manuals give for a kneeling
//! trench, by 1.0 - 0.1 = 0.9 m. `HOLE_REACH_M` 1.0 m (grade D: a man within an arm's length of a
//! hole along the wall is at it).
//! A hole whose sill and top hold no posture's eye (e.g. 1.1-1.4 m: kneeling 1.0, standing 1.6)
//! is not used: the model has three postures, not a crouch.

use rb_core::geom::point_segment;
use rb_core::person::Posture;
use rb_core::terrain::{Terrain, Wall};
use rb_core::V2;

use crate::util::on;

/// The switch (1 on, 0 off; off until measured).
pub static WALL_POSTURE: rb_core::data::Tunable = rb_core::data::Tunable::new("WALL_POSTURE", 0.0, "1", rb_core::data::Grade::T,
    "docs/36 §14 (K7): a defender at a wall or loophole fights from the posture that puts his eye over the top (by OVER_TOP_M) or in the hole, and stands behind the hole (off until measured)");
/// The switches of this module (rb-doctrine `tunables`).
pub fn tunables() -> Vec<&'static rb_core::data::Tunable> { vec![&WALL_POSTURE] }
/// Is the rule on?
#[inline]
pub(crate) fn wall_posture_on() -> bool { on(&WALL_POSTURE) }

/// Eye over the wall's top to fire over it, m (grade D, geometry; see the module's note).
pub(crate) const OVER_TOP_M: f64 = 0.1;
/// A loophole within this of a man, along its wall, is his, m (grade D).
pub(crate) const HOLE_REACH_M: f64 = 1.0;
/// Where a man stands behind a hole: from the wall's inner face, m (grade D: his body's depth).
const HOLE_STAND_M: f64 = 0.4;
/// Tolerance on the hole's sill and top, m (rounding of stated heights).
const HOLE_TOL_M: f64 = 0.01;

const LOW_TO_HIGH: [Posture; 3] = [Posture::Prone, Posture::Kneeling, Posture::Standing];

/// The posture for a man at `p` to fire over wall `w` (its top `OVER_TOP_M` under his eye), or
/// through a loophole of `w` within `reach` m of him along the wall; with the hole, where he
/// stands behind it. None: he can do neither from any posture.
pub(crate) fn fire_posture(map: &Terrain, p: V2, w: &Wall, reach: f64) -> Option<(Posture, Option<V2>)> {
    let (_, u) = point_segment(p, w.a, w.b);
    let on_wall = w.a.lerp(w.b, u);
    let gw = map.ground(on_wall);
    let top = gw + w.height_m;
    let gp = map.ground(p);
    if let Some(q) = LOW_TO_HIGH.iter().copied().find(|q| gp + q.eye_height_m() >= top + OVER_TOP_M) {
        return Some((q, None));
    }
    let wd = (w.b - w.a).norm();
    let half = 0.5 * w.thickness_m;
    let mut best: Option<(f64, Posture, V2)> = None;
    for l in &map.loopholes {
        let (d, lu) = point_segment(l.at, w.a, w.b);
        if d > half + 0.05 { continue }
        let along = (w.a.lerp(w.b, lu) - on_wall).dot(wd).abs();
        if along > reach || best.is_some_and(|b| b.0 <= along) { continue }
        let n = wd.perp();
        let side = if (p - l.at).dot(n) >= 0.0 { 1.0 } else { -1.0 };
        let stand = map.clamp(l.at + n * (side * (half + HOLE_STAND_M)));
        let g = map.ground(stand);
        let (lo, hi) = (gw + l.sill_m - HOLE_TOL_M, gw + l.sill_m + l.height_m + HOLE_TOL_M);
        if let Some(q) = LOW_TO_HIGH.iter().copied().find(|q| (lo..=hi).contains(&(g + q.eye_height_m()))) {
            best = Some((along, q, stand));
        }
    }
    best.map(|(_, q, s)| (q, Some(s)))
}

/// The switch on and a wall at arm's length between `p` and `toward` (the rule's own place: he
/// stands to fire only there). Without it the standing fire of the rule leaked to every man whose
/// fighting posture was standing for another reason, a trench's (Merville, 4 seeds, K7).
pub(crate) fn at_wall(map: &Terrain, p: V2, toward: V2) -> bool {
    wall_posture_on() && p.dist(toward) > 1e-6 && wall_in_front(map, p, (toward - p).norm(), map.max_wall_half_thickness() + 1.5, 0.5).is_some()
}

/// The wall in front of `p` facing `fwd` within `r` m (its normal within `min_cos` of `fwd`, the
/// wall ahead of him), the nearest; with its distance.
pub(crate) fn wall_in_front(map: &Terrain, p: V2, fwd: V2, r: f64, min_cos: f64) -> Option<(f64, Wall)> {
    let mut best: Option<(f64, Wall)> = None;
    map.for_walls_near(p, r + map.max_wall_half_thickness(), |_, w| {
        let (d, u) = point_segment(p, w.a, w.b);
        let n = (w.b - w.a).norm().perp();
        let on = w.a.lerp(w.b, u);
        if n.dot(fwd).abs() < min_cos || d > r || (on - p).dot(fwd) <= 0.0 { return }
        if best.as_ref().is_none_or(|(bd, _)| d < *bd) { best = Some((d, w.clone())); }
    });
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::terrain::{Loophole, Material};

    fn wall(h: f64) -> Wall { Wall { a: V2::new(40.0, 50.0), b: V2::new(60.0, 50.0), height_m: h, thickness_m: 0.6, material: Material::Brick } }

    #[test]
    fn the_posture_puts_the_eye_over_the_top_or_in_the_hole() {
        let mut t = Terrain::flat(100.0, 100.0, 2.0);
        let me = V2::new(50.0, 49.0);
        // over the top: the lowest posture whose eye clears it by OVER_TOP_M
        assert_eq!(fire_posture(&t, me, &wall(0.15), 1.0), Some((Posture::Prone, None)));
        assert_eq!(fire_posture(&t, me, &wall(0.8), 1.0), Some((Posture::Kneeling, None)));
        assert_eq!(fire_posture(&t, me, &wall(1.2), 1.0), Some((Posture::Standing, None)));
        assert_eq!(fire_posture(&t, me, &wall(1.5), 1.0), Some((Posture::Standing, None)));
        // too high, no hole: none
        assert_eq!(fire_posture(&t, me, &wall(4.0), 1.0), None);
        // a hole at the default 1.3-1.6 m, 0.6 m along: standing behind it
        t.loopholes.push(Loophole { at: V2::new(50.6, 50.0), sill_m: 1.3, height_m: 0.3, width_m: 0.2 });
        let (q, at) = fire_posture(&t, me, &wall(4.0), 1.0).unwrap();
        assert_eq!(q, Posture::Standing);
        let at = at.unwrap();
        assert!((at.x - 50.6).abs() < 1e-9 && (at.y - (50.0 - 0.3 - 0.4)).abs() < 1e-9, "{at:?}");
        // out of reach along the wall: none
        assert_eq!(fire_posture(&t, V2::new(45.0, 49.0), &wall(4.0), 1.0), None);
        // a kneeling hole (0.8-1.1 m): kneeling
        t.loopholes[0].sill_m = 0.8;
        assert_eq!(fire_posture(&t, me, &wall(4.0), 1.0).map(|x| x.0), Some(Posture::Kneeling));
        // a hole no posture's eye fits (1.1-1.4 m): not used
        t.loopholes[0].sill_m = 1.1;
        assert_eq!(fire_posture(&t, me, &wall(4.0), 1.0), None);
        // standing on a platform 1 m high behind a 2.3 m wall (Hougoumont's garden): standing
        let mut t = Terrain::flat(100.0, 100.0, 2.0);
        for j in 0..t.ny { for i in 0..t.nx { if (j as f64) * 2.0 < 50.0 { let k = j * t.nx + i; t.height_m[k] = 1.0; } } }
        assert_eq!(fire_posture(&t, V2::new(50.0, 46.0), &wall(2.3), 1.0).map(|x| x.0), Some(Posture::Standing));
        // the wall in front, not behind
        t.walls.push(wall(1.2));
        assert!(wall_in_front(&t, me, V2::new(0.0, 1.0), 1.5, 0.7).is_some());
        assert!(wall_in_front(&t, me, V2::new(0.0, -1.0), 1.5, 0.7).is_none());
    }
}
