//! Immediate action on an enemy grenade (FM 21-100, 1941; FM 23-30, 1944, hand grenades; grade
//! C for the practice, D for the numbers): a man who sees a grenade come down or lie near him,
//! hears it land, or hears a comrade shout "Grenade!" for one, takes a moment to take it in
//! (`DoctrineParams::incoming_react`), then shouts the warning himself if he saw or heard it,
//! and gets out of the burst: down in his hole if that hides him from it, else round the
//! traverse or behind cover if it is within a few metres (`incoming_escape_m`), else flat where
//! he is, head away from it (a man lying feet to the burst shows it the soles of his boots,
//! rb-effects `frag_region`; the later drill words it so, FM 23-30 wording not checked).
//! Grenades farther off than `incoming_danger_m` are only kept clear of.
//!
//! Before 2026-12-08 no man ever saw or heard an enemy grenade: only a comrade's shout for
//! his own throw made anyone take cover, and men within 2 m of a burst died at 60-80 %.
use super::*;
use rb_core::rng::tag;
use rb_core::Rng;

/// Marks within this distance are the same grenade, m (as rb-senses INCOMING_MERGE_M).
const SAME_M: f64 = 3.0;
/// A grenade shouted by a comrade is kept in mind this long, s (longer than any fuse).
const WARNED_KEEP_S: f64 = 6.0;
/// Step of the search for a way out along a trench, m.
const ESCAPE_STEP_M: f64 = 0.5;

impl Individual {
    pub(crate) fn incoming(&mut self, obs: &Observation, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        self.warned.retain(|w| t - w.1 <= WARNED_KEEP_S);
        // (where, when known, seen or heard by myself)
        let mut marks: Vec<(V2, Time, bool)> = obs.belief.incoming.iter().map(|m| (m.at, m.noticed_at, true)).collect();
        marks.extend(self.warned.iter().map(|w| (w.0, w.1, false)));
        if marks.is_empty() {
            self.reacted.clear();
            self.shouted.clear();
            return;
        }
        let danger = self.doc.incoming_danger_m;
        let mut worst: Option<(V2, Time, bool, f64)> = None;
        for &(at, noticed, own) in &marks {
            let d = me.pos.dist(at);
            if d >= danger {
                // farther off: he does not walk into it
                if let Some((Motion::Go(to, _), p)) = plan.motion {
                    if p < 98 && point_segment(at, me.pos, to).0 < danger {
                        plan.stay(p.max(85), "grenade: holding clear of it");
                    }
                }
                continue;
            }
            if worst.is_none_or(|w| d < w.3) {
                worst = Some((at, noticed, own, d));
            }
        }
        let Some((at, noticed, own, _)) = worst else { return };
        // when I first knew of this one (a later sighting or shout of it does not restart it)
        let first = match self.reacted.iter().find(|r| r.0.dist(at) <= SAME_M) {
            Some(r) => r.1,
            None => {
                self.reacted.push((at, noticed));
                noticed
            }
        };
        let mut r = Rng::stream(obs.seed, &[tag::DOCTRINE, me.id.0 as u64, first.to_bits(), 0x1C0]);
        if t < first + self.doc.incoming_react(obs.billet.proficiency, me.stress, r.f64()) {
            return; // still taking it in: whatever he was doing goes on
        }
        plan.grenade = None;
        plan.smoke = None;
        plan.treat = None;
        plan.weapon.clear();
        plan.hold_fire = true;
        if own && !self.shouted.iter().any(|s| s.dist(at) <= SAME_M) {
            self.shouted.push(at);
            plan.cut_in(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::All, content: Content::Command(Command::Incoming { at }) });
        }
        let dug = in_cut(obs.map, me.pos);
        let down = if dug { Posture::Kneeling } else { Posture::Prone };
        if !Self::burst_reaches(obs, at, me.pos, down) {
            plan.stay(98, "grenade! down in cover");
            plan.set_posture(98, down);
            return;
        }
        let way_out = if dug { self.cut_escape(obs, at) } else { self.cover_escape(obs, at) };
        if let Some(to) = way_out {
            plan.go(to, Pace::Rush, 98, if dug { "grenade! out of the bay" } else { "grenade! diving for cover" });
            return;
        }
        plan.stay(98, "grenade! flat");
        plan.set_posture(98, Posture::Prone);
        plan.flat = true;
        plan.face = Some(bearing(at, me.pos));
    }

    /// Along the trench I am in, away from the grenade, the nearest place within
    /// `incoming_escape_m` (along the trace) that its burst does not reach: round a traverse,
    /// the next bay. Returns where to go now: the first corner of the trace on the way, else
    /// that place.
    fn cut_escape(&self, obs: &Observation, at: V2) -> Option<V2> {
        let me = obs.me.pos;
        let tr = obs.map.excavation_at(me)?.trace();
        if tr.len() < 2 {
            return None;
        }
        let mut cum = Vec::with_capacity(tr.len());
        cum.push(0.0);
        for s in tr.windows(2) {
            cum.push(cum[cum.len() - 1] + s[0].dist(s[1]));
        }
        let total = cum[cum.len() - 1];
        let along = |p: V2| -> f64 {
            let mut best = (f64::INFINITY, 0.0);
            for (i, s) in tr.windows(2).enumerate() {
                let (d, u) = point_segment(p, s[0], s[1]);
                if d < best.0 {
                    best = (d, cum[i] + u * s[0].dist(s[1]));
                }
            }
            best.1
        };
        let point = |s: f64| -> V2 {
            let i = cum.windows(2).position(|c| s <= c[1]).unwrap_or(cum.len() - 2);
            let l = (cum[i + 1] - cum[i]).max(1e-9);
            tr[i].lerp(tr[i + 1], ((s - cum[i]) / l).clamp(0.0, 1.0))
        };
        let (s_me, s_at) = (along(me), along(at));
        let dir = if s_me >= s_at { 1.0 } else { -1.0 };
        let mut s = s_me;
        while (s - s_me).abs() < self.doc.incoming_escape_m {
            s += dir * ESCAPE_STEP_M;
            if !(0.0..=total).contains(&s) {
                return None;
            }
            let p = point(s);
            if Self::burst_reaches(obs, at, p, Posture::Kneeling) {
                continue;
            }
            // a corner of the trace between: go to it first (the way runs along the cut)
            let corner = cum.iter().enumerate()
                .filter(|&(_, &c)| (c - s_me) * dir > 0.3 && (s - c) * dir > 0.0)
                .min_by(|a, b| ((a.1 - s_me) * dir).total_cmp(&((b.1 - s_me) * dir)))
                .map(|(i, _)| tr[i]);
            return Some(corner.unwrap_or(p));
        }
        None
    }

    /// In the open: the nearest place within `incoming_escape_m` that the burst does not reach
    /// once he is down there (behind a bank or wall, into a hole or cut), with nothing in the
    /// way of the dash.
    fn cover_escape(&self, obs: &Observation, at: V2) -> Option<V2> {
        let me = obs.me.pos;
        let away = (me - at).norm();
        let g = obs.map.ground(me) + 0.5;
        let mut r = 1.5;
        while r <= self.doc.incoming_escape_m + 1e-9 {
            let mut best: Option<(f64, V2)> = None;
            for k in 0..16 {
                let dir = V2::from_angle(k as f64 * PI / 8.0);
                let score = dir.dot(away);
                if score < -0.2 {
                    continue; // not toward it
                }
                let p = obs.map.clamp(me + dir * r);
                let down = if in_cut(obs.map, p) { Posture::Kneeling } else { Posture::Prone };
                if Self::burst_reaches(obs, at, p, down) || obs.map.sight(me.with_z(g), p.with_z(obs.map.ground(p) + 0.5)).blocked {
                    continue;
                }
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, p));
                }
            }
            if let Some(b) = best {
                return Some(b.1);
            }
            r += 1.5;
        }
        None
    }
}
