//! Bounds on formed bodies are shared across observers. The bounds and roster never enter belief.
use std::ops::Range;

use rb_core::belief::{ApparentSize, FormationMark};
use rb_core::org::Formation;
use rb_core::person::{NerveState, Posture};
use rb_core::ports::{Activity, Percept, RelDir, Schedule, Stimulus};
use rb_core::{UnitId, V2, V3, World};

use super::{clearance::RayMemo, fails, k, pair_draw, sector_factor, Look, Tgt};

const MIN_MEMBERS: usize = 8;
const MAX_BODY_RADIUS_M: f64 = 36.0;
const MAX_BODY_GAP_M: f64 = 5.0;
const FRIEND_DETAIL_M: f64 = 85.0;
const OTHER_DETAIL_M: f64 = 175.0;
const POSITION_STEP_M: f64 = 10.0;
const SAMPLE_COUNT: usize = 5;
const REAR_GLANCE_S: f64 = 1.5;
const REAR_LOCAL_M: f64 = 65.0;
const REAR_ALARM_S: f64 = 4.0;

#[derive(Debug, Default)]
pub(crate) struct Formations {
    roots: Vec<(UnitId, usize)>,
    bodies: Vec<Body>,
    /// Members of each node occupy a contiguous slice, shared with its children.
    members: Vec<u32>,
    loose: Vec<u32>,
    by_unit: Vec<Vec<u32>>,
    rank_screen: Vec<Option<V2>>,
    alarms: Vec<bool>,
}

#[derive(Debug)]
struct Body {
    span: Range<usize>,
    children: Option<[usize; 2]>,
    lo: V2,
    hi: V2,
    centre: V2,
    radius: f64,
    ground: f64,
    compact: bool,
    light: f64,
    samples: [u32; SAMPLE_COUNT],
}

impl Formations {
    pub(crate) fn rebuild(&mut self, w: &World, schedule: &Schedule, targets: &[Tgt], pi: &super::pairs::PairIndex, stimuli: &[Stimulus]) {
        self.build_rank_screens(w, schedule, stimuli);
        self.roots.clear();
        self.bodies.clear();
        self.members.clear();
        self.loose.clear();
        self.by_unit.resize_with(w.units.len(), Vec::new);
        for ids in &mut self.by_unit { ids.clear(); }
        for (i, (p, target)) in w.persons.iter().zip(targets).enumerate() {
            if !pi.listed[i] { continue }
            let unit = w.unit(p.unit);
            if unit.close_order && unit.formation != Formation::Skirmish && schedule.active(i)
                && !p.nerve.out_of_ranks && p.can_act() && !target.down && !target.mounted
                && target.posture == Posture::Standing && !target.firing && target.activity == Activity::None
                && target.shown >= 1.0 && target.cut == 0
            {
                self.by_unit[p.unit.0 as usize].push(i as u32);
            } else {
                self.loose.push(i as u32);
            }
        }
        for (u, ids) in self.by_unit.iter().enumerate() {
            if ids.len() < MIN_MEMBERS {
                self.loose.extend_from_slice(ids);
                continue;
            }
            let start = self.members.len();
            self.members.extend_from_slice(ids);
            let root = Self::split(&mut self.bodies, &mut self.members[start..], start, targets);
            self.roots.push((UnitId(u as u32), root));
        }
    }

    fn build_rank_screens(&mut self, w: &World, schedule: &Schedule, stimuli: &[Stimulus]) {
        self.rank_screen.clear();
        self.rank_screen.resize(w.persons.len(), None);
        self.alarms.clear();
        self.alarms.resize(w.persons.len(), false);
        for s in stimuli {
            match *s {
                Stimulus::Hit { victim, .. } | Stimulus::NearMiss { victim, .. } => {
                    self.alarms[victim.0 as usize] = true;
                }
                Stimulus::Blast { at, .. } => {
                    for (p, alarm) in w.persons.iter().zip(&mut self.alarms) {
                        *alarm |= p.pos.dist_le(at, k::BLAST_RANGE_M.v());
                    }
                }
                Stimulus::Shot { .. } => {}
            }
        }
        for (i, p) in w.persons.iter().enumerate() {
            let unit = w.unit(p.unit);
            if !unit.close_order || !matches!(unit.formation, Formation::Line | Formation::Column | Formation::File)
                || !schedule.due(i) || !p.can_act() || p.nerve.out_of_ranks
                || p.nerve.in_square || p.nerve.state != NerveState::Steady
                || p.billet.is_leader() || p.posture != Posture::Standing || self.alarms[i]
                || p.belief.under_fire_at.is_some_and(|t| w.t - t < REAR_ALARM_S)
                || w.aboard_of(p.id).is_some() || w.mounted(p.id).is_some()
            {
                continue;
            }
            // Stagger glances by observer. Time is simulated time, independent of thread count.
            let interval = schedule.since[i].max(w.dt);
            let phase = i as f64 * 0.37;
            if (w.t + phase).rem_euclid(REAR_GLANCE_S) < interval { continue }
            let forward = V2::from_angle(p.facing);
            // A change of watch to a flank lets him look out from behind the ranks.
            if p.watch.is_some_and(|(bearing, _)| V2::from_angle(bearing).dot(forward) < 0.8) { continue }
            let screened = unit.members.iter().filter(|&&who| {
                let q = w.person(who);
                let d = q.pos - p.pos;
                let ahead = d.dot(forward);
                (0.25..3.5).contains(&ahead) && d.cross(forward).abs() <= 1.4
                    && q.can_act() && !q.nerve.out_of_ranks && q.posture == Posture::Standing
                    && w.body_base(q) + q.posture.top_m() >= w.body_base(p) + p.posture.eye_height_m()
            }).take(2).count() == 2;
            if screened { self.rank_screen[i] = Some(forward); }
        }
    }

    pub(crate) fn has_rank_screen(&self, i: usize) -> bool {
        self.rank_screen.get(i).is_some_and(Option::is_some)
    }

    /// Screened ranks defer new distant looks through their own front. Local and lateral
    /// vision, tracked people and the distinct sound and event passes keep their cadence.
    pub(crate) fn defer_search(&self, i: usize, delta: V2, range2: f64) -> bool {
        if range2 <= REAR_LOCAL_M * REAR_LOCAL_M { return false }
        self.rank_screen.get(i).copied().flatten().is_some_and(|forward| {
            let ahead = delta.dot(forward);
            ahead > 0.0 && ahead * ahead > 0.64 * range2
        })
    }

    fn split(bodies: &mut Vec<Body>, members: &mut [u32], start: usize, targets: &[Tgt]) -> usize {
        let first = targets[members[0] as usize].pos;
        let (mut lo, mut hi) = (first, first);
        let (mut ground, mut light) = (f64::INFINITY, 1.0_f64);
        for &id in members.iter() {
            let target = &targets[id as usize];
            lo = V2::new(lo.x.min(target.pos.x), lo.y.min(target.pos.y));
            hi = V2::new(hi.x.max(target.pos.x), hi.y.max(target.pos.y));
            ground = ground.min(target.ground);
            light = light.min(target.light);
        }
        let pos = |id: u32| targets[id as usize].pos;
        let centre = first + members.iter().map(|&id| pos(id) - first).fold(V2::ZERO, |sum, p| sum + p)
            * (1.0 / members.len() as f64);
        let radius = members.iter().map(|&id| pos(id).dist(centre)).fold(0.0_f64, f64::max) + 1e-6;
        let mut samples = [members[0]; SAMPLE_COUNT];
        let mut children = None;
        let mut compact = false;
        if members.len() >= MIN_MEMBERS {
            // Estimate the long axis from the members' positions. A line keeps its bounds and
            // apparent spacing when the entire scene turns relative to the map.
            let furthest = |from: V2| {
                *members.iter().max_by(|&&a, &&b| (pos(a) - from).len2().total_cmp(&(pos(b) - from).len2())
                    .then(b.cmp(&a))).unwrap()
            };
            let a = pos(furthest(first));
            let axis = (pos(furthest(a)) - a).norm();
            let along = |id: u32| (pos(id) - centre).dot(axis);
            let across = axis.perp();
            let width = members.iter().map(|&id| (pos(id) - centre).dot(across)).fold(
                (f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (lo.min(x), hi.max(x)),
            );
            members.sort_unstable_by(|&a, &b| along(a).total_cmp(&along(b)).then(a.cmp(&b)));
            let length = along(members[members.len() - 1]) - along(members[0]);
            compact = (width.1 - width.0) * length <= 12.0 * members.len() as f64
                && members.windows(2).all(|p| along(p[1]) - along(p[0]) <= MAX_BODY_GAP_M);
            for (q, sample) in samples.iter_mut().enumerate() {
                *sample = members[q * (members.len() - 1) / (SAMPLE_COUNT - 1)];
            }
            let middle = members.len() / 2;
            let (left, right) = members.split_at_mut(middle);
            let a = Self::split(bodies, left, start, targets);
            let b = Self::split(bodies, right, start + middle, targets);
            children = Some([a, b]);
        }
        let id = bodies.len();
        bodies.push(Body {
            span: start..start + members.len(), children, lo, hi,
            centre, radius, ground, light, samples, compact,
        });
        id
    }

    pub(crate) fn available(&self, look: &Look<'_>, observer: usize) -> bool {
        !self.roots.is_empty() && look.w.aboard_of(look.w.persons[observer].id).is_none()
    }

    pub(crate) fn candidates(
        &self, look: &Look<'_>, observer: usize, eye: V3, car: super::pairs::Carried,
        friends: &mut Vec<(u32, f64)>, enemies: &mut Vec<u32>, rays: &mut RayMemo, los: &mut u64, out: &mut Vec<Percept>,
    ) {
        let obs = &look.w.persons[observer];
        friends.clear();
        enemies.clear();
        let mut visit = Visit {
            look, observer, eye, friends, enemies, rays, los, out,
            key: rb_core::Rng::stream(look.w.seed, &[rb_core::rng::tag::PERCEPTION, 0xF047, look.w.tick, observer as u64]).u64(),
        };
        visit.individuals(&self.loose);
        for &(unit, root) in &self.roots {
            let org = look.w.unit(unit);
            if unit == obs.unit || org.parent == Some(obs.unit) {
                visit.individuals(&self.members[self.bodies[root].span.clone()]);
            } else {
                visit.body(self, root, org.side == obs.side);
            }
        }
        let pi = look.pi;
        pi.add_element_friends(observer, visit.friends, car);
        for e in &pi.elems {
            if e.side != obs.side.0 && pi.elem_within(e, observer, look.max_r) {
                visit.individuals(&pi.emembers[e.start as usize..e.end as usize]);
            }
        }
        visit.friends.sort_unstable_by_key(|p| p.0);
        visit.enemies.sort_unstable();
    }
}

struct Visit<'a, 'w> {
    look: &'a Look<'w>,
    observer: usize,
    eye: V3,
    friends: &'a mut Vec<(u32, f64)>,
    enemies: &'a mut Vec<u32>,
    rays: &'a mut RayMemo,
    los: &'a mut u64,
    out: &'a mut Vec<Percept>,
    key: u64,
}

impl Visit<'_, '_> {
    fn individuals(&mut self, members: &[u32]) {
        let pi = self.look.pi;
        let o = self.observer;
        for &id in members {
            let i = id as usize;
            let dx = pi.x[i] - pi.x[o];
            let dy = pi.y[i] - pi.y[o];
            let r2 = dx * dx + dy * dy;
            if pi.side[i] == pi.side[o] {
                if i != o && r2 <= pi.lim2[i] { self.friends.push((id, r2)); }
            } else if r2 <= self.look.max2 {
                self.enemies.push(id);
            }
        }
    }

    fn body(&mut self, tree: &Formations, id: usize, friendly: bool) {
        let b = &tree.bodies[id];
        let obs = &self.look.w.persons[self.observer];
        let delta = b.centre - obs.pos;
        let d = delta.len();
        let (near, far) = (d - b.radius, d + b.radius);
        let limit = if friendly { k::FRIEND_RANGE_STANDING.v() } else { self.look.max_r };
        if near > limit { return }
        let detail = if friendly { FRIEND_DETAIL_M.max(k::ROUT_SEE_R_M.v()) } else { OTHER_DETAIL_M };
        if let Some(children) = b.children {
            if near > detail && far <= limit && b.radius <= MAX_BODY_RADIUS_M
                && b.compact
                && (tree.rank_screen[self.observer].is_some_and(|forward| {
                    !friendly && delta.dot(forward) - b.radius > 0.8 * far
                }) || self.impression(id, b, delta, d))
            {
                return;
            }
            for child in children { self.body(tree, child, friendly); }
        } else {
            self.individuals(&tree.members[b.span.clone()]);
        }
    }

    /// Returns whether this body can be read as a group. Ambiguous visibility is refined.
    fn impression(&mut self, id: usize, b: &Body, delta: V2, range: f64) -> bool {
        let w = self.look.w;
        let obs = &w.persons[self.observer];
        if b.light < 0.35 || range + b.radius > k::MAX_VISUAL_RANGE.v() * b.light { return false }
        let top = Posture::Standing.top_m();
        let lo = V2::new(b.lo.x.min(obs.pos.x), b.lo.y.min(obs.pos.y));
        let hi = V2::new(b.hi.x.max(obs.pos.x), b.hi.y.max(obs.pos.y));
        let mut clear = w.smoke.is_empty() && w.terrain.excavations.is_empty()
            && self.look.clr.above_raster(self.eye.z.min(b.ground + top));
        if clear && !w.terrain.walls.is_empty() {
            w.terrain.for_walls_in(lo, hi, |_, wall| {
                if wall.a.x.max(wall.b.x) >= lo.x && wall.a.x.min(wall.b.x) <= hi.x
                    && wall.a.y.max(wall.b.y) >= lo.y && wall.a.y.min(wall.b.y) <= hi.y
                { clear = false; }
            });
        }
        let forward = delta * (1.0 / range);
        let across = forward.perp();
        let mut edges = (f64::INFINITY, f64::NEG_INFINITY);
        let mut motion = V2::ZERO;
        let mut sample_range = 0.0;
        for &sample in &b.samples {
            let t = &self.look.tg[sample as usize];
            if !clear {
                let end = t.pos.with_z(t.ground + top);
                let tau = self.rays.trace(self.eye, sample as usize, end, || {
                    *self.los += 1;
                    self.look.clr.sight(&w.terrain, self.eye, end, k::MIN_TRANSMITTANCE.v())
                });
                let aim = t.pos.with_z(t.ground + top * k::AIM_HEIGHT_FRAC.v());
                if !tau.is_some_and(|transmission| transmission >= 0.5)
                    || self.look.smoke_ts(self.eye, aim) < 0.65
                {
                    return false;
                }
            }
            // Project the samples onto a plane at the approximate centre of the group.
            let p = t.pos - obs.pos;
            let depth = p.dot(forward);
            let x = p.dot(across) * range / depth;
            sample_range += depth;
            edges = (edges.0.min(x), edges.1.max(x));
            motion = motion + w.persons[sample as usize].vel;
        }
        let width = edges.1 - edges.0;
        // A body seen end-on is particularly difficult to size. A glimpse through gaps
        // supports an impression of shared movement but gives no estimate of magnitude.
        let size = if !clear || width < 4.0 { ApparentSize::Unclear }
            else if width < 15.0 { ApparentSize::Several }
            else if width < 40.0 { ApparentSize::Dozens }
            else { ApparentSize::Many };
        let angular_width = width.max(top) / range;
        let mut attention = self.look.tg[self.observer].att * sector_factor(obs, delta.angle());
        // Sun glare or frontal light (only in a world with a sun).
        if let Some(s) = self.look.sun { attention *= crate::sun_factor(s, delta * (1.0 / range.max(1e-9)), k::SUN_GLARE_EYE.v()); }
        let rate = (80.0 * angular_width * b.light).min(5.0) * attention;
        if fails(pair_draw(self.key, id), rate * self.look.sched.since[self.observer]) { return true }
        let velocity = motion * (1.0 / SAMPLE_COUNT as f64);
        let radial = velocity.dot(forward);
        let motion = if radial < -0.4 { RelDir::Toward }
            else if radial > 0.4 { RelDir::Rearward }
            else if velocity.dot(across).abs() > 0.4 { RelDir::Lateral }
            else { RelDir::None };
        let round = |x: f64| (x / POSITION_STEP_M).round() * POSITION_STEP_M;
        let pos = obs.pos + forward * (sample_range / SAMPLE_COUNT as f64) + across * ((edges.0 + edges.1) * 0.5);
        // Known as the enemy (docs/37 §10): its men's detail read, or (IDENT_BY_FRONT) a body
        // coming from the enemy's side where none of one's own is believed to be.
        let side = if clear && range + b.radius < k::IDENT_RANGE.v() * b.light { Some(self.look.tg[b.samples[0] as usize].side) }
            else if clear && k::IDENT_BY_FRONT.v() != 0.0 && crate::in_front(obs, delta, range) && crate::believed_clear(obs, delta, range, w.t) { Some(crate::enemy_of(obs.side)) }
            else { None };
        self.out.push(Percept::SawFormation(FormationMark {
            pos: V2::new(round(pos.x), round(pos.y)),
            extent_m: round(width * 0.5).max(POSITION_STEP_M),
            err_m: POSITION_STEP_M.max(range * 0.08), side, size, motion,
            observed_at: w.t, reported_by: None,
        }));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fixtures, HumanSenses};
    use rb_core::ports::SensesModel;
    use rb_core::terrain::{Material, Wall};

    fn scene(offset: f64, angle: f64) -> World {
        let point = |x, y| V2::new(x, y).rotate(angle) + V2::new(450.0, 450.0 + offset);
        let mut people = vec![
            fixtures::person(0, 0, 0, point(-220.0, 0.0), Posture::Standing),
            fixtures::person(1, 0, 0, point(-20.0, 0.0), Posture::Standing),
        ];
        for i in 0..14 {
            let mut p = fixtures::person(i + 2, 1, 1, point(0.0, 1.5 * i as f64 - 9.75), Posture::Standing);
            p.vel = V2::new(-1.0, 0.0).rotate(angle);
            people.push(p);
        }
        let mut ranks = fixtures::unit(1, 1, (2..16).collect());
        ranks.close_order = true;
        fixtures::world(7, people, vec![fixtures::unit(0, 0, vec![0, 1]), ranks])
    }

    fn look(w: &mut World, sense: &mut HumanSenses, seconds: usize) {
        let mut out = Vec::new();
        for _ in 0..(2 * seconds) {
            sense.perceive(w, &[], 0.5, &mut out);
            sense.integrate(w, &out, &[], 0.5);
            w.t += 0.5;
            w.tick += 5;
        }
    }

    fn screen(w: &mut World, lo: f64, hi: f64) {
        w.terrain.add_wall(Wall {
            a: V2::new(340.0, lo), b: V2::new(340.0, hi), height_m: 3.0,
            thickness_m: 0.1, material: Material::Brick,
        });
    }

    #[test]
    fn observer_translation_and_rotation_preserve_rough_size() {
        for (offset, angle) in [(0.0, 0.0), (13.5, 0.0), (0.0, 0.7)] {
            let mut w = scene(offset, angle);
            look(&mut w, &mut HumanSenses::with_formation_perception(true), 8);
            let far = &w.persons[0].belief;
            let [mark] = far.formations.as_slice() else { panic!("expected one group for offset {offset} and rotation {angle}, got {:?}", far.formations); };
            assert_eq!(mark.size, ApparentSize::Dozens, "{offset}, {angle}");
            assert_eq!(mark.motion, RelDir::Toward);
            assert_eq!(mark.side, None);
            assert!(far.contacts.is_empty());
            let near = &w.persons[1].belief;
            assert!(near.formations.is_empty());
            assert!(!near.contacts.is_empty());
        }
    }

    #[test]
    fn a_screen_changes_only_observers_who_look_through_it_and_memory_expires() {
        let mut w = scene(0.0, 0.0);
        let mut sense = HumanSenses::with_formation_perception(true);
        look(&mut w, &mut sense, 8);
        let before = w.persons[0].belief.formations[0];
        // Two screens leave narrow gaps to four of fourteen people.
        screen(&mut w, 445.5, 449.3);
        screen(&mut w, 450.7, 454.5);
        let occluded_at = w.t;
        look(&mut w, &mut sense, 2);
        assert!(w.persons[0].belief.formations.contains(&before));
        assert!(w.persons[0].belief.formations.iter().all(|m| m.observed_at < occluded_at || m.size == ApparentSize::Unclear));
        assert!(w.persons[1].belief.contacts.iter().any(|c| c.visible));

        screen(&mut w, 443.0, 457.0);
        look(&mut w, &mut sense, 9);
        assert!(w.persons[0].belief.formations.is_empty());
        assert!(w.persons[1].belief.contacts.iter().any(|c| c.visible));

        w.persons[0].pos = V2::new(430.0, 451.0);
        look(&mut w, &mut sense, 8);
        assert!(w.persons[0].belief.formations.is_empty());
        assert!(w.persons[0].belief.contacts.iter().any(|c| c.visible));
    }
    #[test]
    fn rear_rank_defers_only_forward_search_and_wakes_on_blast() {
        let mut w = scene(0.0, 0.0);
        let observer = 2;
        w.t = 1.7;
        let at = w.persons[observer].pos;
        w.persons[observer].facing = 0.0;
        w.persons[3].pos = at + V2::new(0.8, -0.5);
        w.persons[4].pos = at + V2::new(0.8, 0.5);
        for &i in &[observer, 3, 4] {
            w.persons[i].billet = rb_core::org::Billet::Rifleman;
        }
        let sched = Schedule::all(w.persons.len(), 0.5);
        let mut tree = Formations::default();
        tree.build_rank_screens(&w, &sched, &[]);
        assert!(tree.defer_search(observer, V2::new(200.0, 0.0), 40_000.0));
        assert!(!tree.defer_search(observer, V2::new(40.0, 0.0), 1_600.0));
        assert!(!tree.defer_search(observer, V2::new(0.0, 200.0), 40_000.0));
        assert!(tree.rank_screen[3].is_none() && tree.rank_screen[4].is_none());

        let blast = Stimulus::Blast { at, db_1m: 160.0 };
        tree.build_rank_screens(&w, &sched, std::slice::from_ref(&blast));
        assert!(tree.rank_screen[observer].is_none());
        let mut out = Vec::new();
        HumanSenses::with_formation_perception(true).perceive(&w, &[blast], 0.5, &mut out);
        assert!(out[observer].iter().any(|p| matches!(p, Percept::Blast { .. })));

        w.persons[3].posture = Posture::Prone;
        w.persons[4].nerve.out_of_ranks = true;
        tree.build_rank_screens(&w, &sched, &[]);
        assert!(tree.rank_screen[observer].is_none());
    }

}
