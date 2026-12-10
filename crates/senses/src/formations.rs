//! Visual impressions of distant close-order bodies at Entity fidelity.
use std::collections::BTreeMap;

use rb_core::belief::{ApparentSize, FormationMark};
use rb_core::data::{Grade, Param};
use rb_core::org::Formation;
use rb_core::person::Posture;
use rb_core::ports::{Activity, Percept, RelDir, Schedule};
use rb_core::{UnitId, V2, V3, World};

use super::{k, line_of_sight, lit_ranges, posture_code, rows::Row, Look, SightEntry, SightKey, Tgt};

const PATCH_M: Param = Param::new(24.0, "m", Grade::D, "visual patches of a formed unit, small enough to sample across their width");
const MIN_MEMBERS: usize = 8;
const FRIEND_DETAIL_M: Param = Param::new(55.0, "m", Grade::D, "keep the nearby ranks individual for local cues");
const OTHER_DETAIL_M: Param = Param::new(160.0, "m", Grade::D, "keep other bodies individual inside the uniform recognition range");
const OTHER_GROUP_RANGE_M: Param = Param::new(360.0, "m", Grade::D, "pilot range for recognizing a compact body by its shape");
const POSITION_STEP_M: f64 = 10.0;

#[derive(Debug, Default)]
pub(crate) struct Formations {
    patches: Vec<Patch>,
    /// One plus the patch index. Zero denotes a target still processed individually.
    patch_of: Vec<usize>,
}

#[derive(Debug)]
struct Patch {
    unit: UnitId,
    centre: V2,
    radius: f64,
    samples: [usize; 3],
    size: ApparentSize,
    light: f64,
}

impl Formations {
    pub(crate) fn rebuild(&mut self, w: &World, schedule: &Schedule, targets: &[Tgt]) {
        self.patches.clear();
        self.patch_of.clear();
        self.patch_of.resize(targets.len(), 0);
        let mut cells = BTreeMap::<_, Vec<usize>>::new();
        for (i, (p, target)) in w.persons.iter().zip(targets).enumerate() {
            let unit = w.unit(p.unit);
            if !unit.close_order || unit.formation == Formation::Skirmish || !schedule.active(i) || p.nerve.out_of_ranks || !p.can_act()
                || target.down || target.mounted || target.posture != Posture::Standing
                || target.firing || target.activity == Activity::Throwing
            {
                continue;
            }
            let cell = ((p.pos.x / PATCH_M.v()).floor() as i64, (p.pos.y / PATCH_M.v()).floor() as i64);
            cells.entry((p.unit.0, cell)).or_default().push(i);
        }
        for ((unit, _), members) in cells {
            if members.len() < MIN_MEMBERS { continue }
            let positions = members.iter().map(|&i| targets[i].pos);
            let (lo, hi) = positions.fold((targets[members[0]].pos, targets[members[0]].pos), |(lo, hi), p| {
                (V2::new(lo.x.min(p.x), lo.y.min(p.y)), V2::new(hi.x.max(p.x), hi.y.max(p.y)))
            });
            let span = hi - lo;
            // A loose collection of stragglers inside the same map cell is still individuals.
            if span.x * span.y > 9.0 * members.len() as f64 { continue }
            let centre = (lo + hi) * 0.5;
            let axis = |i: usize| if span.x >= span.y { targets[i].pos.x } else { targets[i].pos.y };
            let left = *members.iter().min_by(|&&a, &&b| axis(a).total_cmp(&axis(b))).unwrap();
            let right = *members.iter().max_by(|&&a, &&b| axis(a).total_cmp(&axis(b))).unwrap();
            let middle = *members.iter().filter(|&&i| i != left && i != right).min_by(|&&a, &&b| {
                (targets[a].pos - centre).len2().total_cmp(&(targets[b].pos - centre).len2())
            }).unwrap();
            let radius = span.len() * 0.5;
            let light = members.iter().map(|&i| targets[i].light).fold(1.0, f64::min);
            let size = ApparentSize::for_group(members.len());
            self.patches.push(Patch { unit: UnitId(unit), centre, radius, samples: [left, middle, right], size, light });
            for i in members { self.patch_of[i] = self.patches.len(); }
        }
    }

    #[inline]
    pub(crate) fn uses_individual(&self, target: usize, grouped: &[bool]) -> bool {
        grouped.is_empty() || !grouped[self.patch_of[target]]
    }

    pub(crate) fn observe(&self, look: &Look<'_>, observer: usize, eye: V3, row: &mut Row, grouped: &mut Vec<bool>, los: &mut u64, out: &mut Vec<Percept>) {
        grouped.clear();
        if self.patches.is_empty() { return }
        let w = look.w;
        let obs = &w.persons[observer];
        if w.aboard_of(obs.id).is_some() { return }
        grouped.resize(self.patches.len() + 1, false);
        let po = posture_code(obs.posture);
        for (i, patch) in self.patches.iter().enumerate() {
            // Keep observations of one's own ranks and the people one leads individually.
            let unit = w.unit(patch.unit);
            if patch.unit == obs.unit || unit.parent == Some(obs.unit) { continue }
            let friendly = unit.side == obs.side;
            let detail = if friendly { FRIEND_DETAIL_M.v().max(k::ROUT_SEE_R_M.v()) } else { OTHER_DETAIL_M.v() };
            let distance = (patch.centre - obs.pos).len();
            if distance - patch.radius <= detail { continue }
            let limit = if friendly { k::FRIEND_RANGE_STANDING.v() } else { look.max_r };
            if distance - patch.radius > limit {
                grouped[i + 1] = true;
                continue;
            }
            if (!friendly && distance + patch.radius > OTHER_GROUP_RANGE_M.v())
                || distance + patch.radius > limit || lit_ranges(distance + patch.radius, patch.light).2 == 0.0 {
                // Let the individual model handle a body straddling the edge of visible range.
                continue;
            }

            let mut seen = 0;
            let mut motion = 0.0;
            for &id in &patch.samples {
                let target = &look.tg[id];
                // Use the same per-observer geometry cache as the individual sight pass.
                // Group samples refresh when they leave a 2 m cell or change posture.
                let key = SightKey { o: look.tg[observer].qk[0], t: target.qk[0], po, pt: target.pc, q: 0 };
                let tau = match row.ix(id).and_then(|ix| row.sight[ix]) {
                    Some(sample) if sample.key == key => sample.tau,
                    _ => {
                        *los += 1;
                        let tau = line_of_sight(look.clr, &w.terrain, eye, target.pos, target.ground, target.posture);
                        let ix = row.slot(id);
                        row.sight[ix] = Some(SightEntry { key, tau, call: look.calls });
                        tau
                    }
                };
                if tau.is_none() { continue }
                let aim = target.pos.with_z(target.ground + k::AIM_HEIGHT_FRAC.v() * target.posture.top_m());
                if look.smoke_ts(eye, aim) < k::SMOKE_OPAQUE.v() { continue }
                seen += 1;
                let d = target.pos - obs.pos;
                motion += w.persons[id].vel.dot(d) / d.len();
            }

            // A partially visible patch resolves individually. A fully screened patch is
            // suppressed for this observer. A different observer samples his own sight lines.
            if seen != 0 && seen != patch.samples.len() { continue }
            grouped[i + 1] = true;
            if seen == 0 { continue }
            let motion = if motion < -1.5 { RelDir::Toward } else if motion > 1.5 { RelDir::Rearward } else { RelDir::None };
            let round = |x: f64| (x / POSITION_STEP_M).round() * POSITION_STEP_M;
            out.push(Percept::SawFormation(FormationMark {
                pos: V2::new(round(patch.centre.x), round(patch.centre.y)),
                extent_m: round(patch.radius).max(POSITION_STEP_M),
                friendly,
                size: patch.size,
                motion,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{fixtures, HumanSenses};
    use rb_core::ports::SensesModel;
    use rb_core::terrain::{Material, Wall};

    #[test]
    fn a_formation_is_a_rough_belief_until_it_resolves() {
        let observers = [
            fixtures::person(0, 0, 0, V2::new(100.0, 490.0), Posture::Standing),
            fixtures::person(1, 0, 0, V2::new(300.0, 490.0), Posture::Standing),
        ];
        let mut people = Vec::from(observers);
        for i in 0..14 {
            let mut p = fixtures::person(i + 2, 1, 1, V2::new(320.0, 481.0 + i as f64 * 1.5), Posture::Standing);
            p.vel = V2::new(-1.0, 0.0);
            people.push(p);
        }
        let mut formed = fixtures::unit(1, 1, (2..16).collect());
        formed.close_order = true;
        let mut w = fixtures::world(7, people, vec![fixtures::unit(0, 0, vec![0, 1]), formed]);
        let mut model = HumanSenses::with_formation_perception(true);
        let mut out = Vec::new();
        for i in 0..16 {
            w.t = i as f64 * 0.5;
            w.tick = i * 5;
            model.perceive(&w, &[], 0.5, &mut out);
            model.integrate(&mut w, &out, &[], 0.5);
        }
        let far = &w.persons[0].belief;
        assert!(far.contacts.is_empty());
        let [mark] = far.formations.as_slice() else { panic!("expected one group"); };
        assert_eq!(mark.size, ApparentSize::Dozens);
        assert_eq!(mark.motion, RelDir::Toward);
        assert!(!mark.friendly);
        let near = &w.persons[1].belief;
        assert!(near.formations.is_empty());
        assert!(!near.contacts.is_empty());

        w.terrain.walls.push(Wall {
            a: V2::new(200.0, 400.0), b: V2::new(200.0, 600.0),
            height_m: 3.0, thickness_m: 0.5, material: Material::Brick,
        });
        w.terrain.index_walls();
        w.t += 0.5;
        w.tick += 5;
        model.perceive(&w, &[], 0.5, &mut out);
        model.integrate(&mut w, &out, &[], 0.5);
        assert!(w.persons[0].belief.formations.is_empty());
        assert!(!w.persons[1].belief.contacts.is_empty());

        w.persons[0].pos = V2::new(302.0, 490.0);
        for _ in 0..16 {
            w.t += 0.5;
            w.tick += 5;
            model.perceive(&w, &[], 0.5, &mut out);
            model.integrate(&mut w, &out, &[], 0.5);
        }
        assert!(w.persons[0].belief.formations.is_empty());
        assert!(!w.persons[0].belief.contacts.is_empty());
    }
}
