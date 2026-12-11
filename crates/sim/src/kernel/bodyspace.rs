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
use super::Sim;
use rb_core::person::Posture;
use rb_core::V2;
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
    }

    /// His step this tick under body space: the direction and speed he can go from his
    /// intended `dir` at `v` (m/s) for `dt`.
    pub(super) fn body_step(&mut self, i: usize, dir: V2, v: f64, dt: f64) -> (V2, f64) {
        if v <= 0.0 || !self.occupies(i) { return (dir, v) }
        let (a, b) = (0.5 * k::BODY_D_M.v(), 0.5 * k::BODY_W_M.v());
        let me = &self.w.persons[i];
        let (p, side, f_i) = (me.pos, me.side, me.facing);
        let mut step = dir * (v * dt);
        // The men round the end of his step whose ground he would enter, closing on them:
        // (position, hard: an enemy or a pressed friend).
        let near = |s: &Sim, step: V2| -> Vec<(V2, bool)> {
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
                        out.push((op, hard));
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
            for (o, h) in &hit {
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
