//! Horses in the kernel (docs/22): a mounted man moves at his horse's gait, the horse tires by
//! the physique laws (rb-sim `physique::book_with`, its own CP, W' and VO2max), it refuses to
//! go on into a solid, steady line of men facing it, it rides down men who are not, it is
//! wounded and killed by fire, and when it goes down it throws or traps its rider and its body
//! slides on into whatever is in front. Every path here is reached only through `World::riders`,
//! which is empty in every scenario without horses, so those runs are unchanged.
//!
//! Who sees what: the horse's refusal reads the men within a few metres in front of it as they
//! are (P3 governs men's beliefs and decisions; a horse balking at bayonets at its nose is
//! physics of the animal here, as the wall a man cannot climb is). The rider only feels it
//! (`MountView::refusing`).
use super::Sim;
use rb_core::body::{Mechanism, Region};
use rb_core::data::{Grade, Param};
use rb_core::events::Event;
use rb_core::control::Act;
use rb_core::mount::{Gait, Horse, HorseAct, HorseStrike, MountView};
use rb_core::person::{Pace, Posture};
use rb_core::ports::{Hit, Stimulus};
use rb_core::rng::{tag, Rng};
use rb_core::{PersonId, World, V2};

/// A person on foot knocked over by a horse (docs/22). Recorded before
/// changing the person's posture. `rider` identifies the horse by its
/// assigned rider, who may already be out of the saddle in a fall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorseContact {
    pub t: f64,
    pub person: PersonId,
    pub rider: PersonId,
    pub falling: bool,
    pub speed_m_s: f64,
    pub posture: Posture,
    pub reloading: bool,
    pub in_square: bool,
    pub broken: bool,
    pub person_at: V2,
    /// Centre used in the path test, before the move or slide.
    pub horse_at: V2,
    /// Absolute angle from the person's facing to that centre.
    pub facing_offset_rad: f64,
}

const fn p(v: f64, unit: &'static str, g: Grade, s: &'static str) -> Param { Param::new(v, unit, g, s) }

/// Acceleration and braking of a ridden horse, m/s².
pub const ACCEL: Param = p(2.0, "m/s2", Grade::D, "a horse goes from the walk to a gallop of ~10 m/s in ~5 s (estimate; racehorses reach 2-3 m/s2 from a standing start)");
pub const DECEL: Param = p(4.0, "m/s2", Grade::D, "a ridden horse pulled up from the gallop stops in ~10-15 m (estimate)");
/// The refusal: men upright, facing the horse within REFUSE_FACING_RAD and not going away,
/// at least REFUSE_MIN_MEN of them within REFUSE_LATERAL_M of its path and REFUSE_LOOK_M (or its
/// stopping distance) ahead, make a front it will not go on into; it stops STOP_SHORT_M short.
pub const REFUSE_LOOK_M: Param = p(5.0, "m", Grade::D, "a horse balks at an obstacle it sees a few lengths ahead; estimate");
pub const REFUSE_LATERAL_M: Param = p(1.2, "m", Grade::D, "half the gap a horse needs to pass (a horse ~0.65 m wide and a man's half width, with margin; estimate)");
pub const REFUSE_FACING_RAD: Param = p(1.3, "rad", Grade::D, "a man counts in the front if he faces the horse within ~75 degrees (the bayonet points at it); estimate");
pub const REFUSE_MIN_MEN: Param = p(2.0, "men", Grade::D, "two men side by side or one behind the other in its path make a front; a lone man is ridden down (estimate)");
pub const STOP_SHORT_M: Param = p(1.5, "m", Grade::D, "the horse pulls up with its chest short of the bayonet points (~1.5 m from the front rank's bodies); estimate");
/// ... and, against men presenting bayonets, POINT_SHORT_M short of the points themselves: the
/// points stand the weapon's bayonet reach (`WeaponExtra::bayonet`) ahead of the man, so a horse
/// refused at a musket front stops its chest ~2.4 m from the front rank and its rider ~3.5 m off,
/// beyond a lance's reach (3.1 m) as well as a sabre's (docs/22 §8, December 2026: with the stop
/// measured from the bodies a refused lancer sat 2.65 m from the front rank and speared it).
pub const POINT_SHORT_M: Param = p(0.5, "m", Grade::D, "a horse will not put its chest onto the points of a bayonet hedge: it balks a little short of them (the universal testimony that horses would not face the bayonets of a steady square and stopped or swerved short of them, e.g. Siborne 1894 on the squares at Waterloo, Mercer's horses refusing the guns; the margin an estimate)");
/// Riding down: men on foot in the horse's path, not in a steady front, are knocked over above
/// RIDE_DOWN_MIN_M_S; the chance of an injury rises with speed; the horse loses a share of its
/// speed for each.
pub const RIDE_DOWN_LATERAL_M: Param = p(0.6, "m", Grade::D, "half the horse's chest and the man's half width; estimate");
pub const RIDE_DOWN_MIN_M_S: Param = p(3.0, "m/s", Grade::D, "above a fast walk a horse's chest knocks a man over (500-600 kg); estimate");
pub const RIDE_DOWN_INJURY: Param = p(0.03, "1/(m/s)", Grade::D, "chance of an injury per m/s of the horse's speed (a gallop of 10 m/s: 0.3); estimate");
pub const RIDE_DOWN_SLOW: Param = p(0.8, "1", Grade::D, "speed kept after riding a man down; estimate");
/// A horse going down at speed slides and rolls on: d = v² / (2 μ g).
pub const FALL_FRICTION: Param = p(0.6, "1", Grade::D, "sliding friction of a falling horse on turf (0.5-0.7 for a body on grass, estimate); a horse killed at a gallop of 10 m/s goes on ~8 m: the Garcia Hernandez case (KGL dragoons, 23 July 1812: a dying horse fell into the French square and opened it; Beamish's history, cited)");
/// The rider when his horse goes down: thrown (an injury drawn) or pinned under it.
pub const THROWN_INJURY: Param = p(0.3, "1", Grade::D, "chance a rider thrown at a canter or gallop is hurt (fractures, concussion); estimate");
pub const TRAPPED_P: Param = p(0.2, "1", Grade::D, "chance a rider is pinned under his fallen horse; estimate");
pub const TRAPPED_S: Param = p(60.0, "s", Grade::D, "mean time pinned under the horse (20-120 s); estimate");
/// Wounds of a horse by a ball, by where it strikes (docs/22 §3).
pub const HORSE_SPENT_J: Param = p(150.0, "J", Grade::D, "a ball below this energy bruises a horse without effect; estimate");
pub const HEAD_KILL_P: Param = p(0.6, "1", Grade::D, "a ball in the head or upper neck kills at once (Waterloo Uncovered 2019: horses at Mont-Saint-Jean killed by musket balls to the head; press note, cited); share estimated");
pub const CHEST_KILL_P: Param = p(0.15, "1", Grade::D, "chest and forehand: heart or great vessels; estimate");
pub const CHEST_FAIL_P: Param = p(0.5, "1", Grade::D, "chest and forehand: down within 20-180 s; estimate");
pub const BODY_FAIL_P: Param = p(0.25, "1", Grade::D, "barrel and quarters: down within 2-15 min (bleeding); most carry on; estimate");
pub const LEG_LAME_P: Param = p(0.6, "1", Grade::D, "a ball low in the body or legs lames; estimate");
pub const LEG_FALL_P: Param = p(0.5, "1", Grade::D, "a horse lamed at the canter or gallop falls; estimate");

/// Dismounted action (docs/22 §10, docs/22 §10.0): a man gets off his horse only at the halt or a
/// walk, and getting off or on takes him DISMOUNT_S / MOUNT_S; a horse-holder takes a dismounted
/// man's horse within HOLD_REACH_M, at most HOLD_MAX besides his own, and leading them he goes no
/// faster than LED_MAX (a share of the trot).
pub const DISMOUNT_MAX_M_S: Param = p(1.5, "m/s", Grade::D, "a man gets off a horse at the halt or a slow walk (estimate; the drills dismount from the halt)");
pub const DISMOUNT_S: Param = p(4.0, "s", Grade::C, "US 1st Cavalry Brigade standard 1914-16: fire opened under 3 s and general fire under 10 s after the command to dismount, the horses off the ground in 12 s (Parker, The Mounted Rifleman 1916, pp. 43, 47, 79, B); a trained man's own part a few seconds, docs/22 §10.0");
pub const MOUNT_S: Param = p(5.0, "s", Grade::D, "to sling the rifle and get up into the saddle (estimate)");
pub const HOLD_REACH_M: Param = p(4.0, "m", Grade::D, "a holder takes the reins of a horse beside his own (a file's interval and a horse's length; estimate)");
pub const HOLD_MAX: Param = p(3.0, "horses", Grade::A, "one man in four holds the horses: 'all except the Nos. 3 dismount ... hand them to the No. 3' (Yeomanry and Mounted Rifle Training 1912 s. 108, pp. 112-114); US: 'a single horse holder to each four' (Cavalry Drill Regulations 1916 pars. 421-431); docs/22 §10.0");
/// A cut or parapet in the horse's way (docs/22 §10.4, `CAV_JUMP`): jumped at the canter or faster
/// when no wider than JUMP_BROAD_M and its parapet no higher than JUMP_HIGH_M, with a fall at
/// JUMP_FALL_P; refused otherwise (the horse pulls up at the lip).
pub const JUMP_BROAD_M: Param = p(2.4, "m", Grade::C, "troop horses are schooled over broad jumps up to 8 ft and high jumps up to 3 ft (US Cavalry Drill Regulations 1916 par. 288, A as a training limit; what a horse will take in the field, C)");
pub const JUMP_HIGH_M: Param = p(0.9, "m", Grade::C, "high jumps up to 3 ft (CDR 1916 par. 288), as JUMP_BROAD_M");
pub const JUMP_FALL_P: Param = p(0.01, "1", Grade::D, "Beersheba 1917: 'some of the chaps jumped clear over the trenches in places, some fell into them'; 'three or four horses came down' (Dengate, 12th LH, quoted by the AWM, C) of some 700 riders over the works: ~0.005-0.01 a jump; estimate");
pub const LED_MAX: Param = p(1.0, "1", Grade::D, "a holder leading three horses goes no faster than the trot (estimate)");

/// Metabolic rate of a horse going at `v` with its load, W: (horse + load) (a + b v + c v²).
/// The gait a horse takes for a man's pace (walk; quick: trot; rush: gallop), m/s: the speed
/// a rider asks of it, before its own limits (`Horse::max_speed`). One law for both fidelity
/// tiers (rb-sim `fidelity` reads it for a mounted element).
pub fn pace_speed(h: &Horse, pace: Pace) -> f64 { match pace { Pace::Crawl | Pace::Walk => h.ty.walk_m_s, Pace::Quick => h.ty.trot_m_s, Pace::Rush => h.ty.gallop_m_s } }

pub fn horse_watts(h: &Horse, v: f64) -> f64 { (h.ty.mass_kg + h.load_kg) * (h.ty.cost_a + h.ty.cost_b * v + h.ty.cost_c * v * v) }
/// Its critical power, W: `cp_fraction` of its VO2max as metabolic power.
pub fn horse_cp_w(h: &Horse) -> f64 { h.ty.cp_fraction * crate::physique::vo2max_w(&h.physio) }
/// Book a horse going at `v` for `dt` s (energy, W', endurance; blown and recovered). Exact for a
/// steady rate over the step, so an element step of 1 s books what ten 0.1-s kernel steps do
/// (P9: the coarse tier calls this same law, `fidelity::element_step`).
pub fn book_horse(h: &mut Horse, v: f64, dt: f64) {
    if !h.alive { return }
    let w = if h.down { h.ty.cost_a * (h.ty.mass_kg + h.load_kg) } else { horse_watts(h, v) };
    let cp = horse_cp_w(h);
    crate::physique::book_with(&mut h.physio, w, dt, cp, h.ty.recovery_k);
    if h.physio.fatigue >= h.ty.blown_at { h.blown = true } else if h.blown && h.physio.fatigue <= h.ty.recover_at { h.blown = false }
}

/// What a man knows of his own horse (P3: he feels its gait, breath and wounds).
pub fn mount_view(w: &World, id: PersonId) -> Option<MountView> {
    let r = w.rider(id)?;
    let h = &r.horse;
    let b = r.blade;
    Some(MountView {
        mounted: r.mounted && !h.down, gait: h.gait(), state: h.state(), speed: h.speed, max_speed: h.max_speed(), fatigue: h.physio.fatigue,
        walk_m_s: h.ty.walk_m_s, trot_m_s: h.ty.trot_m_s, gallop_m_s: h.ty.gallop_m_s, charge_m_s: h.ty.charge_m_s,
        reach_m: b.map_or(0.0, |b| b.strike.reach_m.v()), lance: b.is_some_and(|b| b.lance),
        trapped: w.t < r.trapped_until, refusing: w.t - h.refused_at < 3.0,
        dismounted: !r.mounted && h.left && h.alive && !h.down, leading: h.leading,
        horse_at: if r.mounted && !h.down { w.persons[id.0 as usize].pos } else { h.pos },
    })
}

impl Sim {
    /// Is he pinned under his fallen horse?
    pub(super) fn trapped(&self, i: usize) -> bool { self.w.riders.get(i).and_then(|r| r.as_ref()).is_some_and(|r| self.w.t < r.trapped_until) }

    /// Speed of a mounted man's horse this tick toward `dir` (destination `dest` at `dist`), m/s:
    /// his march cadence or his pace's gait, no faster than the horse can go now (`Horse::max_speed`,
    /// ground and slope), within its acceleration and braking; it pulls up short of a solid front
    /// of men facing it, and rides down men in its path who are not one.
    pub(super) fn horse_speed(&mut self, i: usize, dest: V2, dir: V2, dist: f64, slope_f: f64, dt: f64) -> f64 {
        let t = self.w.t;
        let p = &self.w.persons[i];
        let (pos, pace) = (p.pos, p.pace);
        let h = &self.w.riders[i].as_ref().expect("mounted").horse;
        let want = match self.cadence_cap(i, dest) {
            Some(c) => c,
            None => pace_speed(h, pace),
        };
        let going = self.w.terrain.foot_going(pos).clamp(0.3, 1.0);
        let mut cap = h.max_speed() * slope_f * going;
        if h.leading > 0 { cap = cap.min(LED_MAX.v() * h.ty.trot_m_s); }
        let prev = h.speed;
        // The rider sits over the middle of the horse (the target box is centred on him): its
        // chest is half its length ahead of him.
        let chest = 0.5 * h.ty.length_m;
        let (acc, dec) = (ACCEL.v(), DECEL.v());
        let mut v = want.min(cap).min((2.0 * dec * dist).sqrt());
        v = v.clamp((prev - dec * dt).max(0.0), prev + acc * dt).min(dist / dt);
        // The refusal: a solid front in its path within its stopping distance (and a few metres).
        let look = chest + REFUSE_LOOK_M.v().max(v * v / (2.0 * dec) + STOP_SHORT_M.v() + 1.0);
        // (looking 2.5 m farther: a bayonet hedge's points stand up to ~2 m ahead of the men)
        if let Some((df, points)) = self.solid_front(i, pos, dir, look + 2.5) {
            let room = (df - chest - STOP_SHORT_M.v().max(points + POINT_SHORT_M.v())).max(0.0);
            let allow = (2.0 * dec * room).sqrt().min(room / dt);
            if v >= allow {
                v = allow;
                if room < 1.0 { self.w.riders[i].as_mut().expect("mounted").horse.refused_at = t; }
            }
        }
        if !self.w.terrain.excavations.is_empty() && rb_doctrine::cavalry::switch_on(&rb_doctrine::cavalry::CAV_JUMP) { v = self.cut_ahead(i, pos, dir, v, dt); }
        if v > RIDE_DOWN_MIN_M_S.v() { v = self.ride_down(i, pos, dir, v, dt); }
        v
    }

    /// A cut (trench, ditch, pit) across the horse's way within its stopping distance (docs/22
    /// §10.4): jumped at the canter or faster within JUMP_BROAD_M and JUMP_HIGH_M (the fall drawn
    /// as it takes off), else refused at the lip. Returns the horse's speed.
    fn cut_ahead(&mut self, i: usize, pos: V2, dir: V2, v: f64, dt: f64) -> f64 {
        let (chest, canter) = { let h = &self.w.riders[i].as_ref().expect("mounted").horse; (0.5 * h.ty.length_m, 0.5 * (h.ty.trot_m_s + h.ty.canter_m_s)) };
        let dec = DECEL.v();
        let look = chest + v * v / (2.0 * dec) + 2.0;
        let b = pos + dir * look;
        let mut near: Option<(f64, bool)> = None;
        for e in &self.w.terrain.excavations {
            if e.trace().len() < 2 { continue }
            let (lo, hi) = e.bbox();
            if pos.x.max(b.x) < lo.x || pos.x.min(b.x) > hi.x || pos.y.max(b.y) < lo.y || pos.y.min(b.y) > hi.y { continue }
            let jumpable = e.width_m <= JUMP_BROAD_M.v() && e.parapet_height_m <= JUMP_HIGH_M.v();
            for w in e.trace().windows(2) {
                // the near lip: the centre line less half the width
                if let Some((u, _)) = rb_core::geom::seg_intersect(pos, b, w[0], w[1]) {
                    let d = (u * look - 0.5 * e.width_m).max(0.0);
                    if near.is_none_or(|x| d < x.0) { near = Some((d, jumpable)); }
                }
            }
        }
        let Some((d, jumpable)) = near else { return v };
        let room = d - chest;
        if jumpable && v >= canter {
            // Taking off this tick: the jump, and perhaps a fall into the cut.
            if room <= v * dt && room > -0.5 {
                let mut rng = self.rng(&[tag::BALLISTICS, 0xCA3, i as u64, self.w.tick]);
                if rng.chance(JUMP_FALL_P.v()) { self.horse_falls(i, true, "falls at a trench"); return 0.0 }
            }
            return v;
        }
        if room <= 0.0 { return v } // already over the lip (a man on a slow horse in the cut)
        let allow = (2.0 * dec * (room - 0.3).max(0.0)).sqrt().min((room - 0.3).max(0.0) / dt);
        if v >= allow {
            if room < 1.0 { self.w.riders[i].as_mut().expect("mounted").horse.refused_at = self.w.t; }
            return allow;
        }
        v
    }

    /// Distance to the nearest man of a solid front in the horse's path, if there is one: enemy
    /// men on foot, able, upright, facing the horse and not going away from it, at least
    /// REFUSE_MIN_MEN within REFUSE_LATERAL_M of its path and `look` ahead; and the reach of the
    /// bayonets presented in it (the longest), m.
    fn solid_front(&self, i: usize, pos: V2, dir: V2, look: f64) -> Option<(f64, f64)> {
        let me = &self.w.persons[i];
        let side = me.side;
        let (lat_max, face) = (REFUSE_LATERAL_M.v(), REFUSE_FACING_RAD.v());
        let r2 = (look + 2.0) * (look + 2.0);
        let mut n = 0u32;
        let mut near = f64::INFINITY;
        let mut points: f64 = 0.0;
        for q in &self.w.persons {
            if q.side == side || (q.pos - pos).len2() > r2 { continue }
            if !q.can_act() || q.is_casualty() || q.out_of_action || q.posture == Posture::Prone { continue }
            if q.nerve.state == rb_core::person::NerveState::Broken { continue }
            if !self.w.riders.is_empty() && self.w.mounted(q.id).is_some() { continue }
            let rel = q.pos - pos;
            let along = rel.dot(dir);
            if along <= 0.0 || along > look || rel.cross(dir).abs() > lat_max { continue }
            let to_horse = (pos - q.pos).angle();
            if rb_core::geom::angle_diff(q.facing, to_horse).abs() > face { continue }
            if q.vel.dot(-rel.norm()) < -1.0 { continue } // going away from it
            n += 1;
            near = near.min(along);
            if let Some(b) = q.kit.weapon.as_ref().and_then(|ws| self.w.catalogue.weapon(ws.ty).extra.bayonet) { points = points.max(b.reach_m.v()); }
        }
        (n as f64 >= REFUSE_MIN_MEN.v()).then_some((near, points))
    }

    /// Men on foot in the horse's path this tick (enemies, upright, not in a front that stopped
    /// it) are knocked over; some hurt. Returns the horse's speed after them.
    fn ride_down(&mut self, i: usize, pos: V2, dir: V2, v: f64, dt: f64) -> f64 {
        let side = self.w.persons[i].side;
        let rider = PersonId(i as u32);
        let half = self.w.riders[i].as_ref().map_or(1.2, |r| 0.5 * r.horse.ty.length_m);
        let reach = v * dt + half;
        let mut struck = vec![];
        let mut bayonet = false;
        for q in &self.w.persons {
            if q.side == side || !q.can_act() || q.is_casualty() || q.posture == Posture::Prone { continue }
            let rel = q.pos - pos;
            let along = rel.dot(dir);
            if along < 0.0 || along > reach || rel.cross(dir).abs() > RIDE_DOWN_LATERAL_M.v() { continue }
            if !self.w.riders.is_empty() && self.w.mounted(q.id).is_some() { continue }
            // A man of a square's face, steady, his bayonet towards the horse: it will not go
            // onto the point even alone (riding along a face, or at a corner), it shies off.
            let presents = q.nerve.in_square && q.nerve.state != rb_core::person::NerveState::Broken
                && rb_core::geom::angle_diff(q.facing, (pos - q.pos).angle()).abs() <= REFUSE_FACING_RAD.v();
            if presents { bayonet = true; continue }
            struck.push(q.id);
        }
        if bayonet {
            self.w.riders[i].as_mut().expect("mounted").horse.refused_at = self.w.t;
            return 0.0;
        }
        let mut v = v;
        for q in struck {
            self.knock_down(q, rider, v, pos, false);
            v *= RIDE_DOWN_SLOW.v();
        }
        v
    }

    /// A man knocked over by a horse at `v` m/s (ridden down, or struck by a falling horse): down
    /// on the ground, perhaps hurt (a blunt injury), and he feels it as a hit.
    fn knock_down(&mut self, who: PersonId, by: PersonId, v: f64, horse_at: V2, falling: bool) {
        let t = self.w.t;
        let what = if falling { "struck by a falling horse" } else { "ridden down" };
        let q = self.w.person(who);
        self.horse_contacts.push(HorseContact {
            t, person: who, rider: by, falling, speed_m_s: v, posture: q.posture,
            reloading: matches!(q.busy, rb_core::person::Busy::Reloading { .. }),
            in_square: q.nerve.in_square,
            broken: q.nerve.state == rb_core::person::NerveState::Broken,
            person_at: q.pos, horse_at,
            facing_offset_rad: rb_core::geom::angle_diff(q.facing, (horse_at - q.pos).angle()).abs(),
        });
        let mut rng = self.rng(&[tag::BALLISTICS, 0xCA1, who.0 as u64, self.w.tick]);
        {
            let q = self.w.person_mut(who);
            q.posture = Posture::Prone;
            q.move_to = None;
            q.vel = V2::ZERO;
        }
        self.loose_dirty = true;
        let how = { let q = self.w.person(who); if q.nerve.state == rb_core::person::NerveState::Broken { "broken" } else if q.nerve.in_square { "in his place in square" } else if q.nerve.out_of_ranks { "out of the ranks" } else { "in the ranks" } };
        self.w.log.push(Event::Note { t, who: Some(who), text: format!("horse: {what} at {v:.1} m/s ({how})") });
        self.stats.line.ridden_down[self.w.person(by).side.0.min(1) as usize] += 1;
        if rng.chance((RIDE_DOWN_INJURY.v() * v).min(0.9)) {
            let u = rng.f64();
            let region = Region::ALL[(u * Region::ALL.len() as f64) as usize % Region::ALL.len()];
            let hit = Hit { shooter: by, victim: who, region, mechanism: Mechanism::Blunt, energy_j: 60.0 * v, velocity: v, range_m: 0.0 };
            self.models.body.apply_hit(&mut self.w, &hit, &mut rng);
            self.stimuli.push(Stimulus::Hit { shooter: by, victim: who, region });
        } else {
            self.stimuli.push(Stimulus::NearMiss { shooter: by, victim: who, miss_m: 0.3, supersonic: false, from: self.w.person(by).pos });
        }
        if self.w.mounted(by).is_some() { self.colour_taken(by, who); }
    }

    /// A colour taken (docs/22 §6): a horseman cut down or rode over an ensign of a battalion's
    /// colour party (a subaltern of a staff, the unit with companies under it). Once a battalion.
    pub(super) fn colour_taken(&mut self, by: PersonId, victim: PersonId) {
        if self.w.mounted(by).is_none() { return }
        let q = self.w.person(victim);
        let down = q.is_casualty() || !q.can_act() || q.posture == Posture::Prone;
        let u = self.w.unit(q.unit);
        if !down || q.billet != rb_core::org::Billet::PlatoonSergeant || u.children.is_empty() { return }
        let (unit, name) = (u.id.0, u.name.clone());
        if self.stats.line.colours.iter().any(|c| c.2 == unit) { return }
        let side = self.w.person(by).side.0.min(1) as u8;
        self.stats.line.colours.push((self.w.t, side, unit));
        self.w.log.push(Event::Note { t: self.w.t, who: Some(victim), text: format!("horse: colour of {name} taken") });
    }

    /// Acts with horses (docs/22 §10): `Act::Dismount` in the saddle (not aboard a vehicle) and
    /// `Act::Horse`. Returns true if the act was handled here.
    pub(super) fn horse_act(&mut self, who: PersonId, act: &Act) -> bool {
        let i = who.0 as usize;
        let t = self.w.t;
        match *act {
            Act::Dismount => {
                if self.w.aboard.get(i).copied().flatten().is_some() { return false }
                let Some(r) = self.w.mounted(who) else { return false };
                if r.horse.speed > DISMOUNT_MAX_M_S.v() { self.refuse(who, "horse not at the halt"); return true }
                if !self.free(who) { self.refuse(who, "busy"); return true }
                let pos = self.w.persons[i].pos;
                let r = self.w.riders[i].as_mut().expect("rider");
                r.mounted = false;
                r.horse.left = true;
                r.horse.speed = 0.0;
                r.horse.pos = pos;
                let pm = self.w.person_mut(who);
                pm.busy = rb_core::person::Busy::ChangingPosture { until: t + DISMOUNT_S.v() };
                pm.move_to = None; pm.vel = V2::ZERO; pm.posture = Posture::Standing;
                self.loose_dirty = true;
                self.w.log.push(Event::Note { t, who: Some(who), text: "horse: dismounts to fight on foot".into() });
                true
            }
            Act::Horse(HorseAct::Hold(of)) => {
                let j = of.0 as usize;
                let Some(me) = self.w.mounted(who) else { self.refuse(who, "not in the saddle"); return true };
                if me.horse.leading as f64 >= HOLD_MAX.v() { self.refuse(who, "holds as many as he can"); return true }
                let at = self.w.persons[i].pos;
                let ok = self.w.riders.get(j).and_then(|r| r.as_ref()).is_some_and(|r| !r.mounted && r.horse.left && r.horse.alive && !r.horse.down && r.horse.led_by.is_none() && r.horse.pos.dist_le(at, HOLD_REACH_M.v()));
                if !ok || j == i { self.refuse(who, "no horse to hold within reach"); return true }
                self.w.riders[j].as_mut().expect("rider").horse.led_by = Some(who);
                self.w.riders[i].as_mut().expect("rider").horse.leading += 1;
                true
            }
            Act::Horse(HorseAct::Mount) => {
                let Some(r) = self.w.rider(who) else { self.refuse(who, "no horse"); return true };
                let (h, holder) = (&r.horse, r.horse.led_by);
                let at_hand = !r.mounted && h.alive && !h.down && h.pos.dist_le(self.w.persons[i].pos, 2.0);
                if !at_hand { self.refuse(who, "his horse not at hand"); return true }
                if !self.free(who) { self.refuse(who, "busy"); return true }
                let r = self.w.riders[i].as_mut().expect("rider");
                r.mounted = true;
                r.horse.left = false;
                r.horse.led_by = None;
                if let Some(hd) = holder { if let Some(hr) = self.w.riders[hd.0 as usize].as_mut() { hr.horse.leading = hr.horse.leading.saturating_sub(1); } }
                let hpos = self.w.riders[i].as_ref().expect("rider").horse.pos;
                let pm = self.w.person_mut(who);
                pm.pos = hpos;
                pm.busy = rb_core::person::Busy::ChangingPosture { until: t + MOUNT_S.v() };
                pm.move_to = None; pm.vel = V2::ZERO; pm.posture = Posture::Standing;
                self.loose_dirty = true;
                self.w.log.push(Event::Note { t, who: Some(who), text: "horse: mounts".into() });
                true
            }
            _ => false,
        }
    }

    /// Once a tick: each horse under its rider takes his place and speed; its energy, W' and
    /// endurance are booked; a rider who is down falls off; a horse whose wounds bring it down
    /// falls now.
    pub(super) fn horses_step(&mut self, dt: f64) {
        let t = self.w.t;
        let mut falls = vec![];
        let mut off = vec![];
        {
            let w = &mut self.w;
            let (riders, persons) = (&mut w.riders, &w.persons);
            for (i, slot) in riders.iter_mut().enumerate() {
                let Some(r) = slot.as_mut() else { continue };
                let p = &persons[i];
                if r.mounted && !r.horse.down {
                    r.horse.pos = p.pos;
                    let v = p.vel.len();
                    r.horse.speed = v;
                    if v > 0.1 { r.horse.heading = p.vel.angle(); }
                    if p.is_casualty() || !p.can_act() { r.mounted = false; r.horse.speed = 0.0; off.push(i); }
                } else if !r.horse.down {
                    // Led by a holder in the saddle: at his side, at his pace; else it stands.
                    match r.horse.led_by.map(|h| &persons[h.0 as usize]) {
                        Some(hp) if hp.can_act() && !hp.is_casualty() => {
                            r.horse.pos = hp.pos - V2::from_angle(hp.facing).perp() * 1.0;
                            r.horse.speed = hp.vel.len();
                            if r.horse.speed > 0.1 { r.horse.heading = hp.vel.angle(); }
                        }
                        _ => { r.horse.speed = 0.0; }
                    }
                }
                let v = r.horse.speed;
                book_horse(&mut r.horse, v, dt);
                if r.horse.alive && !r.horse.down && r.horse.fails_at.is_some_and(|f| t >= f) { falls.push((i, true)); }
            }
        }
        for i in off { self.w.log.push(Event::Note { t, who: Some(PersonId(i as u32)), text: "horse: rider falls from the saddle".into() }); }
        for (i, alive) in falls { self.horse_falls(i, alive, "falls (wounds)"); }
    }

    /// A horse goes down (`alive`: still living, else killed): its rider is thrown or pinned,
    /// and at speed its body slides on, knocking over the men in front.
    fn horse_falls(&mut self, i: usize, alive: bool, why: &'static str) {
        let t = self.w.t;
        let rider = PersonId(i as u32);
        let mut rng = self.rng(&[tag::BALLISTICS, 0xCA2, i as u64, self.w.tick]);
        let Some(r) = self.w.riders[i].as_ref() else { return };
        if r.horse.down && (alive || !r.horse.alive) { return }
        let (v, heading, pos, was_mounted) = (r.horse.speed, r.horse.heading, if r.mounted { self.w.persons[i].pos } else { r.horse.pos }, r.mounted);
        let dir = V2::from_angle(heading);
        let slide = if v > 5.0 { v * v / (2.0 * FALL_FRICTION.v() * 9.81) } else { 0.0 };
        let rest = self.w.terrain.clamp(pos + dir * slide);
        let r = self.w.riders[i].as_mut().expect("rider");
        r.horse.down = true;
        r.horse.alive = alive;
        r.horse.fails_at = None;
        r.horse.pos = rest;
        r.horse.speed = 0.0;
        let trot = r.horse.ty.trot_m_s;
        self.w.log.push(Event::Note { t, who: Some(rider), text: format!("horse: {} at {v:.1} m/s ({why})", if alive { "goes down" } else { "killed" }) });
        // Its rider.
        if was_mounted {
            let r = self.w.riders[i].as_mut().expect("rider");
            r.mounted = false;
            r.fell_at = Some(t);
            let fast = v > trot;
            if rng.chance(if fast { TRAPPED_P.v() } else { 0.5 * TRAPPED_P.v() }) { r.trapped_until = t + TRAPPED_S.v() * rng.range(0.33, 2.0); }
            let hurt = rng.chance(if fast { THROWN_INJURY.v() } else { 0.2 * THROWN_INJURY.v() });
            {
                let at = self.w.terrain.clamp(pos + dir * (0.6 * slide));
                let pm = self.w.person_mut(rider);
                pm.posture = Posture::Prone;
                pm.move_to = None;
                pm.vel = V2::ZERO;
                pm.pos = at;
            }
            self.loose_dirty = true;
            if hurt {
                let region = [Region::Head, Region::Thorax, Region::ArmL, Region::ArmR, Region::LegL, Region::LegR][(rng.f64() * 6.0) as usize % 6];
                let hit = Hit { shooter: rider, victim: rider, region, mechanism: Mechanism::Blunt, energy_j: 40.0 * v.max(2.0), velocity: v, range_m: 0.0 };
                self.models.body.apply_hit(&mut self.w, &hit, &mut rng);
            }
            self.stimuli.push(Stimulus::NearMiss { shooter: rider, victim: rider, miss_m: 0.2, supersonic: false, from: pos });
        }
        // The body slides on into the men in front (either side but its rider).
        if slide > 0.5 {
            let mut struck = vec![];
            for q in &self.w.persons {
                if q.id == rider || !q.can_act() || q.is_casualty() || q.posture == Posture::Prone { continue }
                if !self.w.riders.is_empty() && self.w.mounted(q.id).is_some() { continue }
                let rel = q.pos - pos;
                let along = rel.dot(dir);
                if along < 0.0 || along > slide + 1.2 || rel.cross(dir).abs() > RIDE_DOWN_LATERAL_M.v() { continue }
                struck.push(q.id);
            }
            for q in struck { self.knock_down(q, rider, v, pos, true); }
        }
    }

    /// A round struck a horse (rb-effects `ballistics`): the wound by where it struck.
    pub(super) fn horse_hit(&mut self, h: HorseStrike, rng: &mut Rng) {
        let t = self.w.t;
        let i = h.rider.0 as usize;
        let Some(r) = self.w.riders.get_mut(i).and_then(|r| r.as_mut()) else { return };
        if !r.horse.alive || r.horse.down { return }
        let side = self.w.persons[h.shooter.0 as usize].side.0.min(1) as usize;
        self.stats.line.horse_hits[side] += 1;
        // The rider feels it (stumbles, rears): a very near miss.
        self.stimuli.push(Stimulus::NearMiss { shooter: h.shooter, victim: h.rider, miss_m: 0.3, supersonic: false, from: self.w.persons[h.shooter.0 as usize].pos });
        if h.energy_j < HORSE_SPENT_J.v() { return }
        let r = self.w.riders[i].as_mut().expect("rider");
        r.horse.wounds += 1;
        let fast = r.horse.gait() >= Gait::Canter;
        let (what, outcome): (&str, Option<(bool, f64)>) = if h.along > 0.75 && h.height > 0.45 {
            if rng.chance(HEAD_KILL_P.v()) { ("head", Some((false, 0.0))) } else if rng.chance(0.4) { ("head", Some((true, rng.range(30.0, 90.0)))) } else { ("head", None) }
        } else if h.height < 0.3 {
            if rng.chance(LEG_LAME_P.v()) {
                r.horse.lame = true;
                if fast && rng.chance(LEG_FALL_P.v()) { ("leg", Some((true, 0.0))) } else { ("leg", None) }
            } else { ("leg", None) }
        } else if h.along > 0.55 {
            if rng.chance(CHEST_KILL_P.v()) { ("chest", Some((false, 0.0))) } else if rng.chance(CHEST_FAIL_P.v() / (1.0 - CHEST_KILL_P.v())) { ("chest", Some((true, rng.range(20.0, 180.0)))) } else { ("chest", None) }
        } else if rng.chance(0.03) { ("body", Some((false, 0.0))) } else if rng.chance(BODY_FAIL_P.v()) { ("body", Some((true, rng.range(120.0, 900.0)))) } else { ("body", None) };
        self.w.log.push(Event::Note { t, who: Some(h.rider), text: format!("horse: hit in the {what} at {:.0} m ({:.0} J)", h.range_m, h.energy_j) });
        match outcome {
            Some((false, _)) => { self.stats.line.horses_killed[side] += 1; self.horse_falls(i, false, "shot") }
            Some((true, s)) if s <= 0.0 => self.horse_falls(i, true, "lamed at speed"),
            Some((true, s)) => { let r = self.w.riders[i].as_mut().expect("rider"); let f = t + s; r.horse.fails_at = Some(r.horse.fails_at.map_or(f, |x| x.min(f))); }
            None => {}
        }
    }
}
