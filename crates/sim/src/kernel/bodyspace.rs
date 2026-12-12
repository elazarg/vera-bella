//! Body space (docs/29 §9.2; `BODY_SPACE` in a pack's `[params]`, off by default): a man on
//! foot, standing or walking, occupies ground. His body is an ellipse `BODY_W_M` across the
//! shoulders and `BODY_D_M` chest to back (his kit included), turned to his facing. No step
//! takes him into an enemy's ground; he slides along the enemy instead, or stops. He passes a
//! friend only at `SQUEEZE_M_S` (the man turns to let him by) and only a friend who is not
//! himself pressed: held this tick by an enemy or by a pressed friend in front. So the ranks of a
//! body in contact cannot pass through each other and close up behind the front (the press),
//! while a man walks through a body at rest slowly (passage of lines, a man going back through
//! the ranks).
//!
//! Who takes no part (and why, so the things that passed through men keep working by their own
//! rules): men down, unconscious, out of action or prone (stepped over: men passing a casualty,
//! a man crawling); men on a horse, as movers and as obstacles (horse against foot is the
//! cavalry rule, kernel `cavalry`: riding down, refusals at a square, docs/22).
//!
//! Cost: one sorted grid of the men taking part per tick (1 m cells), and for each man who
//! moves the men in the 3 x 3 cells round the end of his step.
//!
//! Two rules on top (docs/41 §10-§11, agent N2; each its own switch, off = the above bit for
//! bit): **the fallen take up ground** (`BODY_UNDERFOOT`): a man down or lying is a disc
//! `UNDERFOOT_R_M` underfoot; a step ending on n of them goes at `UNDERFOOT_PACE_K`^n and may
//! trip him (`UNDERFOOT_TRIP_RATE` x n a second): heaps form where men fall and slow the men
//! who come on over them. **The press** (`CROWD_PRESS`): a man whose step is held by a pressed
//! friend pushes him with his own weight and the push he carries; a man carrying the weight of
//! `CROWD_PUSH_N` men cannot lift his arms (`press_room`, read by the thrust) and, held in
//! front, is knocked off his feet at `CROWD_FALL_RATE`. Only friends push (the man before an
//! enemy push has his own rear to yield into; a push into the enemy's ground is the enemy's
//! body-space limit, not a force).
use super::Sim;
use rb_core::person::Posture;
use rb_core::rng::tag;
use rb_core::{PersonId, V2};
use rb_senses::params as k;

/// Grid cell, m: larger than the widest separation (`BODY_W_M`) plus a tick's step at a run,
/// so the 3 x 3 cells round a point hold every man who can touch it.
const CELL_M: f64 = 1.0;

#[derive(Clone, Debug, Default)]
pub struct BodySpace {
    /// (cell x, cell y, person), sorted; rebuilt each tick while on.
    items: Vec<(i32, i32, u32)>,
    /// Per person: held by an enemy or a pressed friend at the last tick, and this tick.
    pressed: Vec<bool>,
    pressed_now: Vec<bool>,
    /// Ticks a man's step was cut by an enemy or a pressed friend, and squeezes past a friend
    /// (`rb run` report: body space).
    pub held: u64,
    pub squeezed: u64,
    /// The men underfoot (down or lying), sorted like `items` (`BODY_UNDERFOOT`).
    under: Vec<(i32, i32, u32)>,
    /// Per person: the push he carried at the last tick (men's weight), and this tick (`CROWD_PRESS`).
    push: Vec<f64>,
    push_now: Vec<f64>,
    /// Steps taken over the fallen, men tripped by them, men knocked down in the press.
    pub over: u64,
    pub tripped: u64,
    pub crushed: u64,
}

fn cell(p: V2) -> (i32, i32) { ((p.x / CELL_M).floor() as i32, (p.y / CELL_M).floor() as i32) }

/// Half-extent of a body (semi-axes `a` along its facing, `b` across) in direction `u`
/// (unit), relative to the facing `f`.
fn extent(u: V2, f: f64, a: f64, b: f64) -> f64 {
    let fwd = V2::from_angle(f);
    let (c, s) = (u.dot(fwd), u.cross(fwd));
    1.0 / ((c / a).powi(2) + (s / b).powi(2)).sqrt().max(1e-9)
}

impl Sim {
    /// Does person `j` occupy ground (`bodyspace`)?
    fn occupies(&self, j: usize) -> bool {
        let q = &self.w.persons[j];
        q.can_act() && !q.is_casualty() && q.posture != Posture::Prone
            && (self.w.riders.is_empty() || self.w.mounted(q.id).is_none())
    }

    /// At the start of the movement step: the grid of the men who occupy ground.
    pub(super) fn body_space_begin(&mut self) {
        let n = self.w.persons.len();
        let mut items = std::mem::take(&mut self.body.items);
        items.clear();
        for j in 0..n {
            if !self.occupies(j) { continue }
            let (cx, cy) = cell(self.w.persons[j].pos);
            items.push((cx, cy, j as u32));
        }
        items.sort_unstable();
        let b = &mut self.body;
        b.items = items;
        if b.pressed.len() < n { b.pressed.resize(n, false); b.pressed_now.resize(n, false); }
        std::mem::swap(&mut b.pressed, &mut b.pressed_now);
        b.pressed_now.iter_mut().for_each(|x| *x = false);
        if k::BODY_UNDERFOOT.v() >= 0.5 {
            let mut under = std::mem::take(&mut self.body.under);
            under.clear();
            for j in 0..n {
                let q = &self.w.persons[j];
                // down (dead, unconscious, a casualty) or lying; not a man on a horse
                if !(q.body.dead || !q.body.can_act() || !q.body.capacities.can_walk() || q.posture == Posture::Prone) { continue }
                if !self.w.riders.is_empty() && self.w.mounted(q.id).is_some() { continue }
                let (cx, cy) = cell(q.pos);
                under.push((cx, cy, j as u32));
            }
            under.sort_unstable();
            self.body.under = under;
        }
        if k::CROWD_PRESS.v() >= 0.5 {
            let b = &mut self.body;
            if b.push.len() < n { b.push.resize(n, 0.0); b.push_now.resize(n, 0.0); }
            std::mem::swap(&mut b.push, &mut b.push_now);
            b.push_now.iter_mut().for_each(|x| *x = 0.0);
            // Knocked off his feet: the full weight on him while he is held in front.
            let (full, rate, dt) = (k::CROWD_PUSH_N.v(), k::CROWD_FALL_RATE.v(), self.w.dt);
            for j in 0..n {
                if self.body.push[j] < full || !self.body.pressed[j] || !self.occupies(j) { continue }
                let mut r = self.rng(&[tag::MOVEMENT, 0xC0D5, j as u64, self.w.tick]);
                if r.chance(rate * dt) {
                    self.body.crushed += 1;
                    self.change_posture(PersonId(j as u32), Posture::Prone);
                }
            }
        }
    }

    /// The room a man has to use his arms in the press (`CROWD_PRESS`): 1 free, 0 when he
    /// carries the weight of `CROWD_PUSH_N` men or more. 1 with the rule off.
    pub fn press_room(&self, i: usize) -> f64 {
        if k::CROWD_PRESS.v() < 0.5 || k::BODY_SPACE.v() < 0.5 { return 1.0 }
        let w = self.body.push.get(i).copied().unwrap_or(0.0);
        (1.0 - w / k::CROWD_PUSH_N.v().max(1e-9)).clamp(0.0, 1.0)
    }

    /// The men underfoot whose disc holds `q` (`BODY_UNDERFOOT`).
    fn underfoot(&self, q: V2) -> u32 {
        let r = k::UNDERFOOT_R_M.v();
        let (cx, cy) = cell(q);
        let mut n = 0;
        for x in cx - 1..=cx + 1 {
            let lo = self.body.under.partition_point(|e| (e.0, e.1) < (x, cy - 1));
            for e in &self.body.under[lo..] {
                if (e.0, e.1) > (x, cy + 1) { break }
                if self.w.persons[e.2 as usize].pos.dist_le(q, r) { n += 1; }
            }
        }
        n
    }

    /// His step this tick under body space: the direction and speed he can go from his
    /// intended `dir` at `v` (m/s) for `dt`.
    pub(super) fn body_step(&mut self, i: usize, dir: V2, v: f64, dt: f64) -> (V2, f64) {
        if v <= 0.0 || !self.occupies(i) { return (dir, v) }
        // Over the fallen: slower for every body under his step, and he may trip.
        let mut v = v;
        if !self.body.under.is_empty() && k::BODY_UNDERFOOT.v() >= 0.5 {
            let n = self.underfoot(self.w.persons[i].pos + dir * (v * dt));
            if n > 0 {
                self.body.over += 1;
                v *= k::UNDERFOOT_PACE_K.v().powi(n as i32);
                let mut r = self.rng(&[tag::MOVEMENT, 0x0F00, i as u64, self.w.tick]);
                if r.chance((k::UNDERFOOT_TRIP_RATE.v() * n as f64 * dt).min(1.0)) {
                    self.body.tripped += 1;
                    self.change_posture(PersonId(i as u32), Posture::Prone);
                    return (dir, 0.0);
                }
            }
        }
        let (a, b) = (0.5 * k::BODY_D_M.v(), 0.5 * k::BODY_W_M.v());
        let me = &self.w.persons[i];
        let (p, side, f_i) = (me.pos, me.side, me.facing);
        let mut step = dir * (v * dt);
        // The men round the end of his step whose ground he would enter, closing on them:
        // (position, hard: an enemy or a pressed friend, a friend: whom he would push).
        let near = |s: &Sim, step: V2| -> Vec<(V2, bool, Option<u32>)> {
            let q = p + step;
            let (cx, cy) = cell(q);
            let mut out = vec![];
            for x in cx - 1..=cx + 1 {
                let lo = s.body.items.partition_point(|e| (e.0, e.1) < (x, cy - 1));
                for e in &s.body.items[lo..] {
                    if (e.0, e.1) > (x, cy + 1) { break }
                    let j = e.2 as usize;
                    if j == i { continue }
                    let o = &s.w.persons[j];
                    // where he will be at the end of this tick (men after him in the loop
                    // have not stepped yet: their last velocity)
                    let op = if j > i { o.pos + o.vel * dt } else { o.pos };
                    let d0 = op - p;
                    let dq = op - q;
                    let l0 = d0.len();
                    if l0 < 1e-9 { continue }
                    let u = d0 * (1.0 / l0);
                    let sep = extent(u, f_i, a, b) + extent(V2::ZERO - u, o.facing, a, b);
                    if dq.len() < sep && dq.len() < l0 - 1e-6 {
                        let hard = o.side != side || s.body.pressed.get(j).copied().unwrap_or(false);
                        out.push((op, hard, (o.side == side).then_some(j as u32)));
                    }
                }
            }
            out
        };
        let hit = near(self, step);
        if hit.is_empty() { return (dir, v) }
        let mut hard = false;
        if hit.iter().any(|h| h.1) {
            hard = true;
            // Slide along the men who hold him: drop the part of the step that closes on them.
            // The press: his weight and what he carries go onto the friends who hold him.
            if k::CROWD_PRESS.v() >= 0.5 {
                let fr: Vec<u32> = hit.iter().filter(|h| h.1).filter_map(|h| h.2).collect();
                if !fr.is_empty() {
                    let w = (1.0 + self.body.push.get(i).copied().unwrap_or(0.0)) / fr.len() as f64;
                    for j in fr { if let Some(x) = self.body.push_now.get_mut(j as usize) { *x += w; } }
                }
            }
            for (o, h, _) in &hit {
                if !h { continue }
                let n = (*o - p).norm();
                let c = step.dot(n);
                if c > 0.0 { step = step - n * c; }
            }
            if near(self, step).iter().any(|h| h.1) { step = V2::ZERO; }
        }
        let mut speed = step.len() / dt;
        // Past a friend at rest or on the move (not pressed): at the squeeze.
        if speed > 0.0 && !near(self, step).is_empty() {
            speed = speed.min(k::SQUEEZE_M_S.v());
            self.body.squeezed += 1;
        }
        if hard {
            self.body.held += 1;
            if let Some(x) = self.body.pressed_now.get_mut(i) { *x = true; }
        }
        let d = if step.len() > 1e-9 { step.norm() } else { dir };
        (d, speed)
    }
}
