//! The sound of men moving, friend or foe, as one mechanism (docs/37 §1; switch `HEAR_MOVE`).
//!
//! Source: a man moving makes a level at 1 m set by his speed and posture (walking, running,
//! crawling; a horse), what he moves through (undergrowth off a way) and his fieldcraft when he
//! moves deliberately; men moving within MOVE_GROUP_M of one another are one source (their
//! energies summed: a file is louder than a man). Path: spherical spreading from 1 m, the air's
//! excess attenuation (ATM_DB_PER_M) and foliage (ISO 9613-2 Annex A, over the part of the path
//! in dense growth, from the vegetation at both ends). Listener: the masker is the ambient level,
//! rain, the battle din heard between reports (the impulsive 1-s level less RALLY_GLIMPSE_DB, as
//! for a voice) and his own movement (OWN_MASK_DB below his own level), power-summed, never below
//! his absolute threshold (raised by gunfire and hearing damage); he hears a source whose level
//! at his ear is HEAR_SNR_STILL_DB over it when halted, HEAR_SNR_MOVING_DB on the move.
use crate::params as k;
use rb_core::person::Posture;
use rb_core::terrain::Way;
use rb_core::{World, V2};

/// Per step: each man's source level (dB at 1 m, group-summed; NEG_INFINITY silent), the foliage
/// density at his cell (0..1), and as a listener the level a source must reach at his ear (dB)
/// and the farthest any source of this step could be heard by him (squared, m²).
#[derive(Debug, Default)]
pub(crate) struct MoveSounds {
    pub level: Vec<f64>,
    pub foliage: Vec<f64>,
    pub need: Vec<f64>,
    pub reach2: Vec<f64>,
    /// The masker without the threshold (for the signal-to-noise ratio of what is heard).
    pub mask: Vec<f64>,
    own: Vec<f64>,
    cells: Vec<(i64, u32)>,
    /// Running vehicles this step: (position, level at 1 m, dB).
    veh: Vec<(V2, f64)>,
    imp: Vec<f64>,
    pub(super) imp_call: u64,
}

#[inline]
fn psum(a: f64, b: f64) -> f64 {
    if a == f64::NEG_INFINITY { return b }
    if b == f64::NEG_INFINITY { return a }
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    hi + 10.0 * (1.0 + 10f64.powf((lo - hi) / 10.0)).log10()
}

/// Level at 1 m of one man moving (no group), dB; NEG_INFINITY when he makes no sound of moving.
pub(crate) fn source_db(w: &World, i: usize) -> f64 {
    let p = &w.persons[i];
    if !p.can_act() || p.is_casualty() { return f64::NEG_INFINITY }
    let v = p.vel.len();
    if v <= 0.2 { return f64::NEG_INFINITY }
    if !w.aboard.is_empty() && w.aboard_of(p.id).is_some() { return f64::NEG_INFINITY }
    let speed = |base: f64| base + k::MOVE_SPEED_DB_DEC.v() * (v / k::MOVE_WALK_MPS.v()).log10();
    if !w.riders.is_empty() && w.mounted(p.id).is_some() { return speed(k::MOVE_HORSE_DB_1M.v()) }
    let mut l = if p.posture == Posture::Prone { k::MOVE_CRAWL_DB_1M.v() } else { speed(k::MOVE_WALK_DB_1M.v()) };
    let g = w.terrain.going_at(p.pos);
    if g.way == Way::None { l += k::MOVE_BRUSH_DB.v() * g.brush.clamp(0.0, 1.0); }
    if v <= k::MOVE_CAREFUL_MPS.v() { l -= k::MOVE_FIELDCRAFT_DB.v() * p.skills.fieldcraft.clamp(0.0, 1.0); }
    l
}

/// Density of foliage for sound at `p`, 0..1 (growth over 1 m, by its optical extinction).
fn foliage_at(w: &World, p: V2) -> f64 {
    let (h, kh) = w.terrain.veg_at(p);
    if h < 1.0 { 0.0 } else { (kh / k::FOLIAGE_KH_FULL.v()).clamp(0.0, 1.0) }
}

/// Excess attenuation of a foliage path of `df` m (ISO 9613-2 Table A.1), dB.
#[inline]
pub(crate) fn foliage_db(df: f64) -> f64 {
    if df < 10.0 { 0.0 } else if df < 20.0 { 1.0 } else { k::FOLIAGE_DB_PER_M.v() * df }
}

/// Level at a listener `r` m from a source of `l1` dB at 1 m, with mean foliage density `f`.
#[inline]
pub(crate) fn level_at(l1: f64, r: f64, f: f64) -> f64 {
    let r = r.max(1.0);
    l1 - 20.0 * r.log10() - k::ATM_DB_PER_M.v() * r - foliage_db(r * f)
}

/// Engines and tracks of the running vehicles at `p`, dB (power sum; NEG_INFINITY none). A
/// vehicle's engine runs while someone able is aboard and it is not knocked out or destroyed
/// (as rb-sim's fuel law); its level is its type's `idle_db` or, moving, `moving_db` at 1 m. A
/// man aboard is at about 1 m from it: inside a tank the crew hear 93 dB(A) at idle and
/// 108-117 moving (Abrams; Bradley 101-115; M113 106-118: US Army Hearing Program, Fort
/// Campbell, "Common noise levels", B), which the 1-m levels of the platform data (95 / 112)
/// match. A man beside a running tank is deafened to footfalls the same way (docs/37 §8.1).
pub(crate) fn vehicles_at(veh: &[(V2, f64)], p: V2) -> f64 {
    let mut m = f64::NEG_INFINITY;
    for &(q, l1) in veh {
        let l = level_at(l1, q.dist(p), 0.0);
        if l > 0.0 { m = psum(m, l); }
    }
    m
}

/// The running vehicles of the world now: (position, dB at 1 m).
pub(crate) fn running_vehicles(w: &World, out: &mut Vec<(V2, f64)>) {
    out.clear();
    for pl in &w.platforms {
        if pl.destroyed || pl.knocked_out || pl.target { continue }
        if !pl.crew.iter().flatten().any(|&c| { let p = w.person(c); p.can_act() && w.aboard_of(c).is_some() }) { continue }
        let m = &w.catalogue.platform(pl.ty).mobility;
        let l = if pl.speed.abs() > 0.3 { m.moving_db.v() } else { m.idle_db.v() };
        if l > 0.0 { out.push((pl.pos, l)); }
    }
}

/// Masker at a listener, dB: ambient, rain, the din between reports (`imp`, the impulsive 1-s
/// level), his own movement (`own`, his source level), power-summed.
pub(crate) fn masker_db(ambient: f64, rain_mm_h: f64, imp: f64, own: f64) -> f64 {
    let mut m = ambient;
    if rain_mm_h > 0.0 { m = psum(m, k::RAIN_DB_1MMH.v() + k::RAIN_DB_DEC.v() * rain_mm_h.log10()); }
    if imp > -99.0 { m = psum(m, imp - k::RALLY_GLIMPSE_DB.v()); }
    if own > f64::NEG_INFINITY { m = psum(m, own - k::OWN_MASK_DB.v()); }
    m
}

impl MoveSounds {
    /// Recompute for this step. `rise`: each man's threshold rise (gunfire, hearing loss), dB.
    pub fn prepare(&mut self, w: &World, calls: u64, rise: impl Fn(usize) -> f64) {
        let n = w.persons.len();
        self.own.clear();
        self.own.extend((0..n).map(|i| source_db(w, i)));
        // Group sum over the movers within MOVE_GROUP_M (a hash of cells of that size).
        let g = k::MOVE_GROUP_M.v();
        let key = |p: V2| (((p.x / g).floor() as i64) << 32) ^ (((p.y / g).floor() as i64) & 0xFFFF_FFFF);
        self.cells.clear();
        for (i, &l) in self.own.iter().enumerate() { if l > f64::NEG_INFINITY { self.cells.push((key(w.persons[i].pos), i as u32)); } }
        self.cells.sort_unstable();
        self.level.clear();
        let mut lmax = f64::NEG_INFINITY;
        for i in 0..n {
            let l = self.own[i];
            if l == f64::NEG_INFINITY { self.level.push(l); continue }
            let p = w.persons[i].pos;
            let (cx, cy) = ((p.x / g).floor() as i64, (p.y / g).floor() as i64);
            let mut e = 0.0;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let kk = ((cx + dx) << 32) ^ ((cy + dy) & 0xFFFF_FFFF);
                    let s = self.cells.partition_point(|x| x.0 < kk);
                    for &(c, j) in &self.cells[s..] {
                        if c != kk { break }
                        let q = w.persons[j as usize].pos;
                        if (q - p).len2() <= g * g { e += 10f64.powf(self.own[j as usize] / 10.0); }
                    }
                }
            }
            let lg = 10.0 * e.log10();
            lmax = lmax.max(lg);
            self.level.push(lg);
        }
        self.foliage.clear();
        self.foliage.extend(w.persons.iter().map(|p| foliage_at(w, p.pos)));
        // The din between reports: refreshed every other call (its own averaging window is 1 s).
        let quiet = w.noise.recent.is_empty();
        if self.imp.len() != n || calls >= self.imp_call + 2 || quiet {
            self.imp.clear();
            self.imp.extend(w.persons.iter().map(|p| if quiet || !p.can_act() { -100.0 } else { w.noise.level_parts(p.pos, w.t).1 }));
            self.imp_call = calls;
        }
        self.need.clear(); self.reach2.clear(); self.mask.clear();
        let hmax = k::HEAR_MAX_M.v();
        running_vehicles(w, &mut self.veh);
        for (i, p) in w.persons.iter().enumerate() {
            let mut m = masker_db(w.noise.ambient_db, w.weather.rain_mm_h, self.imp[i], self.own[i]);
            if !self.veh.is_empty() { m = psum(m, vehicles_at(&self.veh, p.pos)); }
            let thr = if self.own[i] > f64::NEG_INFINITY { k::HEAR_SNR_MOVING_DB.v() } else { k::HEAR_SNR_STILL_DB.v() };
            let floor = k::HEAR_ABS_DB.v() + rise(i);
            let m = m.max(floor);
            let need = m + thr;
            self.mask.push(m);
            self.need.push(need);
            let hearing = p.body.capacities.hearing > 0.0;
            let r = if hearing && lmax > f64::NEG_INFINITY { 10f64.powf((lmax - need) / 20.0).min(hmax) } else { 0.0 };
            self.reach2.push(r * r);
        }
    }

    /// Battle-din index 0..1 at listener `l` (as `HumanSenses::din_index`).
    pub fn din(&self, l: usize) -> f64 {
        ((self.imp[l] - k::DIN_LO_DB.v()) / (k::DIN_HI_DB.v() - k::DIN_LO_DB.v())).clamp(0.0, 1.0)
    }

    /// Is source `s` heard by listener `l` at range `r`? The margin over the masker, dB.
    #[inline]
    pub fn heard(&self, l: usize, s: usize, r: f64) -> Option<f64> {
        let ls = self.level[s];
        if ls == f64::NEG_INFINITY || l == s { return None }
        let at = level_at(ls, r, 0.5 * (self.foliage[l] + self.foliage[s]));
        (at >= self.need[l]).then_some(at - self.mask[l])
    }
}

/// A normal voice and a whistle at 1 m, dB SPL (as rb-comms VOICE_NORMAL_DB_1M, WHISTLE_DB_1M;
/// a shout is RALLY_SHOUT_DB_1M).
pub(crate) const VOICE_DB_1M: f64 = 60.0;
pub(crate) const WHISTLE_DB_1M: f64 = 110.0;

/// Is a sound of `l1` dB at 1 m made at `from` heard by a man halted and listening at `to` (the
/// masker there: ambient, rain and the din between reports; foliage at both ends)?
pub(crate) fn heard_from(t: &rb_core::terrain::Terrain, noise: &rb_core::world::NoiseField, rain: f64, now: rb_core::Time, from: V2, to: V2, l1: f64) -> bool {
    let fol = |p: V2| { let (h, kh) = t.veg_at(p); if h < 1.0 { 0.0 } else { (kh / k::FOLIAGE_KH_FULL.v()).clamp(0.0, 1.0) } };
    let imp = if noise.recent.is_empty() { -100.0 } else { noise.level_parts(to, now).1 };
    let m = masker_db(noise.ambient_db, rain, imp, f64::NEG_INFINITY).max(k::HEAR_ABS_DB.v());
    level_at(l1, from.dist(to), 0.5 * (fol(from) + fol(to))) >= m + k::HEAR_SNR_STILL_DB.v()
}

/// Range at which a source of `l1` dB at 1 m is heard over masker `m` with threshold `thr`, in
/// foliage of density `f` (bisection on `level_at`), m. For the docs and tests.
pub fn range_m(l1: f64, m: f64, thr: f64, f: f64) -> f64 {
    let (mut a, mut b) = (1.0f64, k::HEAR_MAX_M.v());
    if level_at(l1, a, f) < m + thr { return 0.0 }
    if level_at(l1, b, f) >= m + thr { return b }
    for _ in 0..60 { let c = 0.5 * (a + b); if level_at(l1, c, f) >= m + thr { a = c } else { b = c } }
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The flat FRIEND_HEAR_M (20 m "in battle noise") as a consequence: a comrade walking on open
    /// ground, the listener halted, under moderate and heavy fire.
    #[test]
    fn ranges_by_the_rule() {
        let walk = k::MOVE_WALK_DB_1M.v();
        let still = k::HEAR_SNR_STILL_DB.v();
        // Quiet night countryside, 30 dB: an ordinary walker at ~45 m (FM 21-75 §59: 50 yd).
        let q = range_m(walk, 30.0, still, 0.0);
        assert!((35.0..55.0).contains(&q), "{q}");
        // A creeping man in the same quiet: a few metres.
        let c = range_m(k::MOVE_CRAWL_DB_1M.v(), 30.0, still, 0.0);
        assert!(c < 6.0, "{c}");
        // Heavy fire (impulsive 1-s level 115 dB, the comms firefight): a walker only at arm's length.
        let heavy = range_m(walk, masker_db(40.0, 0.0, 115.0, f64::NEG_INFINITY), still, 0.0);
        assert!(heavy < 3.0, "{heavy}");
        // Jungle by night (55 dB), the listener halted, a walker pushing through brush (0.6).
        let j = range_m(walk + 6.0, 55.0, still, 1.0);
        assert!((2.0..12.0).contains(&j), "{j}");
    }
}
