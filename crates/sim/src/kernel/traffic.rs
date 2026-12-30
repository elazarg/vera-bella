//! Feet sharing a route. The controller chose the destination from its
//! own information. Here a recent sighting can prompt a sidestep. Actual
//! occupancy can stop the step even if the other person was overlooked.
//! Close order, mounted movement and a litter have their own constraints.
use super::{care::CareState, hulls, Fidelity, Posture, World, V2};
use rb_core::geom::{angle_diff, seg_intersect};
use rb_core::person::Person;

// Metres, estimated from the rig. A shoulder line can pass an opening
// sideways. A prone body's legs need much more room behind its root.
#[derive(Clone, Copy)]
struct Capsule {
    a: V2,
    b: V2,
    r: f64,
}

impl Capsule {
    fn gap(self, other: Self) -> f64 {
        hulls::seg_seg(self.a, self.b, other.a, other.b) - self.r - other.r
    }
}

#[derive(Clone, Copy)]
struct Body {
    pos: V2,
    facing: f64,
    posture: Posture,
}

impl Body {
    fn of(p: &Person) -> Self {
        Self {
            pos: p.pos,
            facing: p.facing,
            posture: p.posture,
        }
    }

    fn parts(self) -> (Capsule, Option<Capsule>) {
        let u = V2::from_angle(self.facing);
        if self.posture == Posture::Prone {
            let at = |d| self.pos + u * d;
            (
                Capsule {
                    a: at(-0.23),
                    b: at(0.31),
                    r: 0.18,
                },
                Some(Capsule {
                    a: at(-0.91),
                    b: at(-0.23),
                    r: 0.125,
                }),
            )
        } else {
            let p = self.pos + u * if self.posture == Posture::Kneeling { 0.055 } else { 0.03 };
            let side = u.perp() * 0.09;
            (
                Capsule {
                    a: p - side,
                    b: p + side,
                    r: 0.14,
                },
                None,
            )
        }
    }

    fn gap(self, other: Body) -> f64 {
        let (a, legs) = self.parts();
        let (b, feet) = other.parts();
        let mut g = a.gap(b);
        if let Some(l) = legs {
            g = g.min(l.gap(b));
        }
        if let Some(f) = feet {
            g = g.min(a.gap(f));
            if let Some(l) = legs {
                g = g.min(l.gap(f));
            }
        }
        g
    }

    // Sample the arc swept by the farthest joint as well as translation.
    // Existing overlap may unwind, never deepen or pass through the centre.
    fn permits(self, delta: V2, facing: f64, other: Body) -> bool {
        let arm = if self.posture == Posture::Prone { 0.91 } else { 0.11 };
        let turn = angle_diff(facing, self.facing);
        let length = delta.len() + arm * turn.abs();
        let steps = (length / 0.10).ceil().max(1.0) as usize;
        let mut gap = self.gap(other).min(0.0);
        for k in 1..=steps {
            let f = k as f64 / steps as f64;
            let b = Self {
                pos: self.pos + delta * f,
                facing: self.facing + turn * f,
                ..self
            };
            let next = b.gap(other);
            if next < gap - 1e-6 {
                return false;
            }
            if gap < 0.0 && (b.pos - other.pos).len2() < (self.pos - other.pos).len2() - 1e-8 {
                return false;
            }
            gap = next.min(0.0);
        }
        true
    }
}

// Local motion evidence is small and transient. A walker can anticipate
// an approach using two observations. Physical contact is a separate
// constraint, never an update to what they believe.
#[derive(Clone, Copy)]
struct Sight {
    who: rb_core::PersonId,
    at: f64,
    body: Body,
    velocity: V2,
}

fn notice(recent: &mut Vec<Sight>, at: f64, pos: V2, percepts: &[rb_core::ports::Percept]) {
    use rb_core::ports::{Gait, Percept};
    recent.retain(|s| at - s.at <= 1.1);
    for percept in percepts {
        let Percept::SawFriend {
            who,
            pos: there,
            down,
            cues,
        } = *percept
        else {
            continue;
        };
        if down || cues.aboard || cues.mounted || !pos.dist_le(there, 5.0) {
            if !recent.is_empty() {
                recent.retain(|s| s.who != who);
            }
            continue;
        }
        // Only directional, resolved visual evidence. A heard presence
        // alone is too imprecise to predict the path of a passing foot.
        let Some(posture) = cues.posture else { continue };
        let old = recent.iter_mut().find(|s| s.who == who);
        let mut velocity = V2::ZERO;
        if let Some(prev) = old.as_deref() {
            let dt = at - prev.at;
            if dt > 0.0 && !cues.motion.is_some_and(|c| c.gait == Gait::Still) {
                let d = there - prev.body.pos;
                if d.len2() <= (5.0 * dt).powi(2) {
                    velocity = d * (1.0 / dt);
                }
            }
        }
        let facing = cues.facing.unwrap_or_else(|| {
            if velocity.len2() > 0.01 {
                velocity.angle()
            } else {
                (pos - there).angle()
            }
        });
        let sight = Sight {
            who,
            at,
            body: Body {
                pos: there,
                posture,
                facing,
            },
            velocity,
        };
        if let Some(prev) = old {
            *prev = sight;
        } else {
            recent.push(sight);
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Pass {
    side: f64,
    until: f64,
    blocked: Option<(V2, f64, f64)>,
    settling_until: f64,
}

impl Pass {
    // Repeated orders to the same occupied spot must not leave a
    // walker "moving" indefinitely. A refusal prompts a fresh decision.
    fn stalled(&mut self, now: f64, dt: f64, pos: V2, dest: V2, waiting: bool) -> bool {
        if !waiting {
            self.blocked = None;
            return false;
        }
        let since = match self.blocked {
            Some((goal, since, last)) if goal.dist_le(dest, 0.3) && now - last < 1.5 * dt => since,
            _ => now,
        };
        let expired = now - since >= if pos.dist_le(dest, 1.5) { 1.5 } else { 6.0 };
        self.blocked = (!expired).then_some((dest, since, now));
        expired
    }
}

// A person already on the slope of an earth bank can lie along it or
// over the crest. A wall, hedge or an unscalable bank still blocks the
// limbs. This exception never grants a step through a wall.
fn can_lie(t: &rb_core::terrain::Terrain, from: V2, end: V2) -> bool {
    t.contains(end)
        && !t.any_wall_crossing(from, end, |_, w| {
            seg_intersect(from, end, w.a, w.b).is_some()
                && !(w.material == rb_core::terrain::Material::Earth && w.on_foot(from) && w.climb_s().is_some())
        })
}

/// Rebuilt in stable cell and person order. Candidate steps test the latest
/// committed positions, including those of people who moved earlier this tick.
#[derive(Default)]
pub(super) struct Traffic {
    pub(super) separate_routes: bool,
    cells: Vec<(i32, i32, usize)>,
    tick: Option<u64>,
    passing: Vec<Pass>,
    near: Vec<Body>,
    observed: Vec<Vec<Sight>>,
}

fn cell(p: V2) -> (i32, i32) {
    ((p.x / 4.0).floor() as i32, (p.y / 4.0).floor() as i32)
}

fn independent(w: &World, care: &CareState, p: &Person) -> bool {
    p.can_act()
        && w.unit(p.unit).fidelity == Fidelity::Entity
        && !w.arrivals.held(p.id.0 as usize)
        && w.aboard_of(p.id).is_none()
        && (w.riders.is_empty() || w.mounted(p.id).is_none())
        && !care.attached(p.id)
}

impl Traffic {
    pub(super) fn enabled(&self) -> bool {
        !self.separate_routes
            && rb_senses::params::FOOT_TRAFFIC.v() >= 0.5
            && rb_senses::params::BODY_SPACE.v() < 0.5
    }

    pub(super) fn observe(
        &mut self,
        w: &World,
        care: &CareState,
        sched: &rb_core::ports::Schedule,
        percepts: &[Vec<rb_core::ports::Percept>],
    ) {
        if !self.enabled() {
            return;
        }
        self.observed.resize_with(w.persons.len(), Vec::new);
        for (i, p) in w.persons.iter().enumerate() {
            let recent = &mut self.observed[i];
            if !sched.due(i) {
                continue;
            }
            if !independent(w, care, p) {
                recent.clear();
                continue;
            }
            notice(recent, w.t, p.pos, &percepts[i]);
        }
    }

    fn prepare(&mut self, w: &World, care: &CareState) {
        if self.tick == Some(w.tick) {
            return;
        }
        self.tick = Some(w.tick);
        self.cells.clear();
        self.passing.resize(w.persons.len(), Pass::default());
        for (i, p) in w.persons.iter().enumerate() {
            if !independent(w, care, p) {
                continue;
            }
            let (x, y) = cell(p.pos);
            self.cells.push((x, y, i));
        }
        self.cells.sort_unstable();
    }

    fn neighbours(&mut self, w: &World, i: usize, reach: f64) {
        self.near.clear();
        let p = &w.persons[i];
        let (x, y) = cell(p.pos);
        for cx in x - 1..=x + 1 {
            let first = self.cells.partition_point(|&(u, v, _)| (u, v) < (cx, y - 1));
            for &(u, v, j) in &self.cells[first..] {
                if u != cx || v > y + 1 {
                    break;
                }
                if j == i {
                    continue;
                }
                let q = &w.persons[j];
                if !p.pos.dist_lt(q.pos, reach) {
                    continue;
                }
                self.near.push(Body::of(q));
            }
        }
    }

    /// Facing and lowering are also movements. Try to keep the intended
    /// bearing. In a pinch, angle the legs away from the next person.
    /// Taking cover under fire still wins if no full-length pose fits.
    pub(super) fn pose(&mut self, w: &World, care: &CareState, i: usize, bearing: f64, lowering: bool) -> f64 {
        let p = &w.persons[i];
        if !self.enabled() || !independent(w, care, p) {
            return bearing;
        }
        self.prepare(w, care);
        let me = Body::of(p);
        let prone = lowering || me.posture == Posture::Prone;
        self.neighbours(w, i, if prone { 2.15 } else { 1.30 });
        let t = &w.terrain;
        let limited = prone
            && (!t.walls.is_empty()
                || !t.contains(me.pos - V2::new(1.05, 1.05))
                || !t.contains(me.pos + V2::new(1.05, 1.05)));
        if self.near.is_empty() && !limited {
            return bearing;
        }
        let fits = |a| {
            let dir = V2::from_angle(a);
            [-0.91, 0.31].iter().all(|&length| {
                let end = me.pos + dir * length;
                can_lie(t, me.pos, end)
            })
        };
        if !lowering {
            // Follow the permitted part of the turn. Never snap across
            // a neighbour just because the final position is clear.
            let delta = angle_diff(bearing, me.facing);
            let free = |a| {
                if !self.near.iter().all(|&other| me.permits(V2::ZERO, a, other)) {
                    return false;
                }
                if !limited {
                    return true;
                }
                let arc = angle_diff(a, me.facing);
                let count = (arc.abs() * 10.0).ceil().max(1.0) as usize;
                (1..=count).all(|k| fits(me.facing + arc * (k as f64 / count as f64)))
            };
            if free(bearing) {
                return bearing;
            }
            for part in [0.75, 0.5, 0.25] {
                let a = me.facing + part * delta;
                if free(a) {
                    return a;
                }
            }
            return me.facing;
        }
        // Another person can drop into this spot in the same tick.
        // Keep the body's normal lowering interval available to settle.
        self.passing[i].settling_until = w.t + 1.0;
        let mut best = (bearing, f64::INFINITY);
        for turn in [0.0, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9] {
            let a = bearing + turn;
            let prone = Body {
                posture: Posture::Prone,
                facing: a,
                ..me
            };
            let overlap = self.near.iter().map(|q| (-prone.gap(*q)).max(0.0)).sum::<f64>();
            if overlap >= best.1 {
                continue;
            }
            if limited && !fits(a) {
                continue;
            }
            if overlap == 0.0 {
                return a;
            }
            best = (a, overlap);
        }
        best.0
    }

    // Use the elbows to make room during the drop. Only the person
    // lowering moves. Never displace a neighbour or slide after rest.
    pub(super) fn settle(&mut self, w: &World, care: &CareState, hulls: &[hulls::HullObstacle], i: usize) -> V2 {
        let p = &w.persons[i];
        if !self.passing.get(i).is_some_and(|pass| w.t < pass.settling_until) || !independent(w, care, p) {
            return V2::ZERO;
        }
        self.prepare(w, care);
        self.neighbours(w, i, 2.15);
        let t = &w.terrain;
        let axis = V2::from_angle(p.facing);
        if self.near.is_empty() {
            return V2::ZERO;
        }
        // On a crossing the elbows are subject to the same speed
        // limit as an ordinary step. Never slide onto a new crossing.
        let cap = t.climb_cap(p.pos, None);
        let speed = cap.map_or(0.35, |v| (v / crate::physique::agility_factor(p)).min(0.35));
        if speed <= 0.0 {
            return V2::ZERO;
        }
        settle(Body::of(p), &self.near, w.dt * speed, |d| {
            let end = p.pos + d;
            let clear = |from: V2, to: V2| {
                t.contains(to)
                    && !t.any_wall_crossing(from, to, |_, wall| seg_intersect(from, to, wall.a, wall.b).is_some())
            };
            clear(p.pos, end)
                && can_lie(t, end, end - axis * 0.91)
                && can_lie(t, end, end + axis * 0.31)
                && t.obstacle_speed(p.pos).is_none()
                && t.obstacle_speed(end).is_none()
                && t.climb_cap(end, Some(d.norm())).is_none_or(|v| cap.is_some_and(|c| v >= c))
                // A tangential step around a wall end can enter its
                // footprint even though the directional cap is clear.
                && (!t.rules.walls_block || !rb_core::nav::leg_blocked(t, p.pos, end))
                && (t.excavation_at(p.pos).is_none() || t.excavation_at(end).is_some())
                && hulls::clearance(hulls, p.unit, p.pos, end)
        })
    }

    pub(super) fn step(
        &mut self,
        w: &World,
        care: &CareState,
        hulls: &[hulls::HullObstacle],
        i: usize,
        dir: V2,
        speed: f64,
        dest: V2,
        remaining: f64,
    ) -> (V2, f64, f64, bool) {
        let p = &w.persons[i];
        if speed <= 0.0 || !independent(w, care, p) {
            return (dir, speed, dir.angle(), false);
        }
        self.prepare(w, care);
        self.neighbours(w, i, 3.3);
        let seen = self.observed.get(i).map_or(&[][..], Vec::as_slice);
        if self.near.is_empty() && seen.is_empty() {
            return (dir, speed, dir.angle(), false);
        }
        let cut = std::cell::OnceCell::new();
        let clear_here = std::cell::OnceCell::new();
        let t = &w.terrain;
        let possible = |d: V2| {
            let end = p.pos + d;
            t.contains(end)
                && *clear_here.get_or_init(|| t.obstacle_speed(p.pos).is_none())
                && t.obstacle_speed(end).is_none()
                && t.climb_cap(end, Some(d.norm())).is_none()
                // A tangential step around a wall end can enter its
                // footprint even though the directional cap is clear.
                && (!t.rules.walls_block || !rb_core::nav::leg_blocked(t, p.pos, end))
                && !t.any_wall_crossing(p.pos, end, |_, wall| {
                    seg_intersect(p.pos, end, wall.a, wall.b).is_some()
                })
                && (!*cut.get_or_init(|| t.excavation_at(p.pos).is_some()) || t.excavation_at(end).is_some())
                && hulls::clearance(hulls, p.unit, p.pos, end)
        };
        let pass = &mut self.passing[i];
        let (heading, pace, face) = choose(
            Body::of(p),
            dir,
            speed,
            remaining,
            w.t,
            w.dt,
            &self.near,
            seen,
            pass,
            possible,
        );
        let blocked = pass.stalled(w.t, w.dt, p.pos, dest, pace == 0.0);
        (heading, pace, face, blocked)
    }
}

fn settle(me: Body, near: &[Body], step: f64, possible: impl Fn(V2) -> bool) -> V2 {
    let cost = |p: Body| near.iter().map(|&q| (-p.gap(q)).max(0.0)).sum::<f64>();
    let mut best = cost(me);
    let mut shift = V2::ZERO;
    if best <= 1e-6 {
        return shift;
    }
    let along = V2::from_angle(me.facing) * step;
    let side = along.perp();
    for d in [
        side,
        side * -1.0,
        along,
        along * -1.0,
        (side + along) * 0.707,
        (side - along) * 0.707,
        (along - side) * 0.707,
        (side + along) * -0.707,
    ] {
        let candidate = cost(Body { pos: me.pos + d, ..me });
        if candidate + 1e-6 < best && near.iter().all(|&q| me.permits(d, me.facing, q)) && possible(d) {
            best = candidate;
            shift = d;
            if best == 0.0 {
                break;
            }
        }
    }
    shift
}

// Search only if the intended step is obstructed or the current course
// would put us in another walker's path in the next few tenths of a second.
fn choose(
    me: Body,
    dir: V2,
    speed: f64,
    remaining: f64,
    now: f64,
    dt: f64,
    near: &[Body],
    seen: &[Sight],
    pass: &mut Pass,
    possible: impl Fn(V2) -> bool,
) -> (V2, f64, f64) {
    let facing = dir.angle();
    let horizon = 0.65_f64.min(remaining / speed).min(1.65 / speed);
    let clear = |d: V2, face| {
        near.iter().all(|q| {
            let reach = if me.posture == Posture::Prone { 1.05 } else { 0.25 }
                + if q.posture == Posture::Prone { 1.05 } else { 0.25 };
            !me.pos.dist_lt(q.pos, reach + d.len()) || me.permits(d, face, *q)
        })
    };
    let hazard = |v: V2, face: f64| {
        let mut worst = 0.0;
        let mut toward = 0.0;
        let mut following = false;
        for sight in seen {
            let age = now - sight.at;
            if age > 1.1 {
                continue;
            }
            let motion = sight.velocity;
            let other = Body {
                pos: sight.body.pos + motion * age.min(0.55),
                ..sight.body
            };
            let offset = other.pos - me.pos;
            let rel = v - motion;
            let closing = rel.dot(offset);
            if closing <= 0.0 {
                continue;
            }
            let t = (closing / rel.len2().max(1e-9)).min(horizon);
            if (offset - rel * t).len2() > 2.3 * 2.3 {
                continue;
            }
            let predicted = Body {
                pos: me.pos + rel * t,
                facing: face,
                ..me
            };
            let cost = 0.12 - predicted.gap(other);
            if cost > worst {
                worst = cost;
                toward = dir.cross(offset);
                following = motion.dot(dir) > 0.25 && toward.abs() < 0.38 && offset.dot(dir) > 0.0;
            }
        }
        (worst, toward, following)
    };

    let free = clear(dir * (speed * dt), facing);
    let (risk, toward, following) = hazard(dir * speed, facing);
    if free && risk <= 0.0 {
        return (dir, speed, facing);
    }
    let mut best = (dir, 0.0, me.facing);
    let mut score = f64::INFINITY;
    // When closing up in file, first match the person ahead. Do not
    // steer round the last person to occupy our destination.
    if remaining > 0.55 && !following && (risk > 0.0 || !free) {
        let committed = pass.until > now;
        let preferred = if committed {
            pass.side
        } else if toward < -0.04 {
            1.0
        } else {
            -1.0
        };
        'alternatives: for (forward, lateral) in [(0.8660254037844386, 0.5), (0.5, 0.8660254037844386), (0.0, 1.0)]
        {
            for side in [preferred, -preferred] {
                let candidate = dir * forward + dir.perp() * (side * lateral);
                let pace = speed * (0.65 + 0.25 * forward);
                let step = candidate * (pace * dt);
                // A pure sidestep needs no turn. Swinging a shoulder
                // first can trap us at a prone person's feet.
                let face = if forward == 0.0 {
                    me.facing
                } else {
                    facing + side * lateral * 0.55
                };
                if !possible(step) || !clear(step, face) {
                    continue;
                }
                let (danger, _, _) = hazard(candidate * pace, face);
                let cost =
                    danger + 0.09 * (1.0 - forward) + if committed && side != preferred { 0.18 } else { 0.0 };
                if cost < score {
                    best = (candidate, pace, face);
                    score = cost;
                    if danger == 0.0 && forward > 0.8 && side == preferred {
                        break 'alternatives;
                    }
                }
            }
        }
        if score < risk || !free && score < 0.35 {
            *pass = Pass {
                side: dir.cross(best.0).signum(),
                until: now + 0.55,
                ..*pass
            };
            return best;
        }
    }
    // A short step or a queue. Never shove an idle person aside, and
    // never use a slow pass-through as the escape from an obstruction.
    for share in [0.7, 0.4, 0.2] {
        let v = speed * share;
        if clear(dir * (v * dt), facing) && hazard(dir * v, facing).0 < risk.max(0.01) {
            return (dir, v, facing);
        }
    }
    (dir, 0.0, me.facing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, PI};

    fn standing(x: f64, y: f64) -> Body {
        Body {
            pos: V2::new(x, y),
            facing: 0.0,
            posture: Posture::Standing,
        }
    }

    fn seen(body: Body, velocity: V2, at: f64) -> Sight {
        Sight {
            who: rb_core::PersonId(1),
            body,
            velocity,
            at,
        }
    }

    #[test]
    fn lying_on_a_bank_is_distinct_from_passing_through_a_wall() {
        use rb_core::terrain::{Material, Terrain, Wall};
        for (material, height_m, fits) in [
            (Material::Earth, 1., true),
            (Material::Stone, 1., false),
            (Material::Hedge, 1., false),
            (Material::Earth, 5., false),
        ] {
            let mut t = Terrain::flat(20.0, 20.0, 1.0);
            t.add_wall(Wall {
                a: V2::new(10., 1.),
                b: V2::new(10., 19.),
                material,
                height_m,
                thickness_m: 1.,
            });
            assert_eq!(can_lie(&t, V2::new(9.8, 10.), V2::new(10.3, 10.)), fits);
            assert!(!can_lie(&t, V2::new(9.1, 10.), V2::new(10.01, 10.)));
        }
    }

    #[test]
    fn space_to_turn_depends_on_support_and_orientation() {
        let a = standing(0.0, 0.0);
        assert!(a.gap(standing(0.4, 0.0)) > 0.0);
        assert!(a.gap(standing(0.0, 0.4)) < 0.0);
        let prone = Body {
            posture: Posture::Prone,
            ..a
        };
        let at_feet = standing(0.0, -0.80);
        assert!(a.permits(V2::ZERO, PI, at_feet));
        assert!(prone.gap(at_feet) > 0.0);
        assert!(Body { facing: PI, ..prone }.gap(at_feet) > 0.0);
        assert!(!prone.permits(V2::ZERO, PI, at_feet));
        assert!(prone.permits(V2::ZERO, -FRAC_PI_2, at_feet));
    }

    #[test]
    fn cannot_cross_or_deepen_overlap_but_can_step_clear() {
        let a = standing(0.0, 0.0);
        assert!(!a.permits(V2::new(1.0, 0.0), 0.0, standing(0.5, 0.0)));
        let b = standing(0.2, 0.0);
        assert!(!a.permits(V2::new(0.03, 0.0), 0.0, b));
        assert!(a.permits(V2::new(-0.10, 0.0), 0.0, b));
    }

    #[test]
    fn sidestep_without_rotating_a_shoulder_through_someones_feet() {
        let me = standing(0.0, 0.0);
        let other = Body {
            posture: Posture::Prone,
            ..standing(1.2234, 0.0)
        };
        assert!(me.gap(other) > 0.0);
        let (dir, pace, face) = choose(
            me,
            V2::new(1.0, 0.0),
            1.3,
            8.0,
            0.0,
            0.1,
            &[other],
            &[],
            &mut Pass::default(),
            |_| true,
        );
        assert!(pace > 0.0 && dir.x == 0.0);
        assert_eq!(face, me.facing);
        assert!(me.permits(dir * (pace * 0.1), face, other));
    }

    #[test]
    fn an_unseen_person_does_not_steer_a_clear_step() {
        let ahead = standing(0.95, 0.0);
        let step = |known: &[Sight]| {
            choose(
                standing(0.0, 0.0),
                V2::new(1.0, 0.0),
                1.5,
                8.0,
                0.0,
                0.1,
                &[ahead],
                known,
                &mut Pass::default(),
                |_| true,
            )
        };
        let (dir, v, _) = step(&[]);
        assert_eq!((dir, v), (V2::new(1.0, 0.0), 1.5));
        let (dir, v, _) = step(&[seen(ahead, V2::ZERO, 0.0)]);
        assert!(dir.y < 0.0 && v <= 1.5);
    }

    #[test]
    fn queue_in_a_narrow_gap_and_move_again_when_it_opens() {
        let east = V2::new(1.0, 0.0);
        let mut a = standing(0.0, 0.0);
        let mut pass = Pass::default();
        let b = standing(1.2, 0.0);
        for i in 0..60 {
            let (dir, v, facing) = choose(
                a,
                east,
                1.5,
                5.0,
                i as f64 * 0.1,
                0.1,
                &[b],
                &[seen(b, V2::ZERO, i as f64 * 0.1)],
                &mut pass,
                |d| d.y.abs() < 0.001,
            );
            a.pos = a.pos + dir * (v * 0.1);
            a.facing = facing;
            assert!(a.pos.y == 0.0 && a.gap(b) >= 0.0 && a.pos.x < b.pos.x);
        }
        assert!(a.pos.x > 0.25);
        let (_, v, _) = choose(a, east, 1.5, 5.0, 6.0, 0.1, &[], &[], &mut pass, |_| false);
        assert_eq!(v, 1.5);
    }

    #[test]
    fn apparent_velocity_comes_from_recent_visual_evidence() {
        use rb_core::ports::{Percept, PersonCues};
        let mut history = vec![];
        let at = |x: f64, aboard| Percept::SawFriend {
            who: rb_core::PersonId(7),
            pos: V2::new(x, 0.0),
            down: false,
            cues: PersonCues {
                posture: Some(Posture::Standing),
                aboard,
                ..Default::default()
            },
        };
        notice(&mut history, 0., V2::ZERO, &[at(1.5, false)]);
        assert_eq!(history[0].velocity, V2::ZERO);
        notice(&mut history, 0.5, V2::ZERO, &[at(1., false)]);
        assert_eq!(history[0].velocity, V2::new(-1., 0.));
        notice(&mut history, 1.0, V2::ZERO, &[at(1., true)]);
        assert!(history.is_empty());
        notice(&mut history, 1.5, V2::ZERO, &[at(1., false)]);
        notice(&mut history, 3.0, V2::ZERO, &[]);
        assert!(history.is_empty());
    }

    #[test]
    fn reaching_an_occupied_spot_is_interrupted_but_a_brief_pause_is_not() {
        let mut pass = Pass::default();
        let goal = V2::new(0.4, 0.0);
        for i in 0..14 {
            assert!(!pass.stalled(0.1 * i as f64, 0.1, V2::ZERO, goal, true));
        }
        assert!(!pass.stalled(1.4, 0.1, V2::ZERO, goal, false));
        for i in 15..30 {
            assert!(!pass.stalled(0.1 * i as f64, 0.1, V2::ZERO, goal, true));
        }
        assert!(pass.stalled(3.0, 0.1, V2::ZERO, goal, true));
        assert!(!pass.stalled(3.1, 0.1, V2::ZERO, goal, true));
    }

    #[test]
    fn a_crowded_drop_can_settle_without_sliding_a_resting_neighbour() {
        let mut me = Body {
            posture: Posture::Prone,
            ..standing(0., 0.)
        };
        let other = Body {
            pos: V2::new(0.4, 0.),
            ..me
        };
        assert!(me.gap(other) < 0.);
        assert_eq!(settle(me, &[other], 0.035, |_| false), V2::ZERO);
        for _ in 0..10 {
            let d = settle(me, &[other], 0.035, |v| v.y >= 0.);
            assert!(d.len() <= 0.035001);
            me.pos = me.pos + d;
        }
        assert!(me.gap(other) > -0.02);
        me.pos.y += 0.1;
        assert_eq!(settle(me, &[other], 0.035, |_| true), V2::ZERO);
    }

    #[test]
    fn opposed_walkers_pass_without_exchanging_places_in_one_step() {
        let mut pair = [
            standing(-2.0, 0.0),
            Body {
                facing: PI,
                ..standing(2.0, 0.0)
            },
        ];
        let mut passes = [Pass::default(); 2];
        let mut motion = [V2::new(1.5, 0.0), V2::new(-1.5, 0.0)];
        for i in 0..50 {
            let t = i as f64 * 0.1;
            for j in [0, 1] {
                let (a, b) = (pair[j], pair[1 - j]);
                let to = V2::new(if j == 0 { 3.0 } else { -3.0 }, 0.0) - a.pos;
                let (dir, v, facing) = choose(
                    a,
                    to.norm(),
                    1.5,
                    to.len(),
                    t,
                    0.1,
                    &[b],
                    &[seen(b, motion[1 - j], t)],
                    &mut passes[j],
                    |_| true,
                );
                motion[j] = dir * v;
                pair[j] = Body {
                    pos: a.pos + motion[j] * 0.1,
                    facing,
                    ..a
                };
                assert!(pair[j].gap(b) >= -1e-6 && v <= 1.5);
            }
            if pair[0].pos.x > 1.5 && pair[1].pos.x < -1.5 {
                return;
            }
        }
        panic!("walkers did not pass");
    }

    #[test]
    fn an_upright_turn_needs_room_for_the_shoulders() {
        let a = standing(0.0, 0.0);
        let b = standing(0.32, 0.0);
        assert!(a.gap(b) > 0.0);
        assert!(!a.permits(V2::ZERO, FRAC_PI_2, b));
    }

    #[test]
    fn passing_a_stationary_person_costs_time_but_makes_progress() {
        let mut a = standing(-2.0, 0.0);
        let b = standing(0.0, 0.0);
        let mut pass = Pass::default();
        let mut left = false;
        for i in 0..60 {
            let to = V2::new(3.0, 0.0) - a.pos;
            let (dir, v, facing) = choose(
                a,
                to.norm(),
                1.5,
                to.len(),
                i as f64 * 0.1,
                0.1,
                &[b],
                &[seen(b, V2::ZERO, i as f64 * 0.1)],
                &mut pass,
                |_| true,
            );
            a.pos = a.pos + dir * (v * 0.1);
            a.facing = facing;
            assert!(v <= 1.5 && a.gap(b) >= -1e-6);
            if a.pos.y.abs() > 0.25 {
                left = true;
            }
            if a.pos.x > 2.0 {
                break;
            }
        }
        assert!(left && a.pos.x > 2.0, "stuck at {:?}", a.pos);
    }
}
