//! The square against horse (docs/22 §3): on its commanding officer's word a battalion in line
//! folds into a square four deep facing outward, the centre companies standing fast as the front
//! face and the flank companies wheeling back to make the sides and rear; its officers, colours
//! and drummers inside. A company caught alone (its captain sees horse close and has no word
//! from his commanding officer) forms its own rallying square. On the word `line` they go back
//! to their places in line.
//!
//! The square's geometry follows from what each man knows: his company's frame, its place in
//! the battalion's line (`BilletView::place_in_parent`, the briefed order of battle) and the
//! roles of its roll. Every man walks from his place in line to his place in the square, so how
//! long a square takes to form is the walk of its flank files at the quick step plus the word's
//! latency; while he walks he is no part of a solid front (rb-sim kernel `cavalry`: a horse
//! refuses only standing men facing it). In his place he tells the kernel he is in square
//! (`Act::Square`), which lowers his fear of horse (rb-senses `CAV_SQUARE_K`).
//!
//! Nothing here runs for a doctrine without a `square` table.
use super::{Formed, Frame, Mode};
use rb_core::control::{Act, AimPoint, Observation};
use rb_core::org::Billet;
use rb_core::person::{Busy, Posture};
use rb_core::{Time, V2};
use std::f64::consts::{FRAC_PI_2, PI};

/// The square drill of a close-order doctrine (`[doctrine.<id>.close_order.square]`).
#[derive(Clone, Debug, PartialEq)]
pub struct Drill {
    /// Ranks of each face.
    pub ranks: usize,
    /// The commanding officer forms square when he sees horse this close, m; a captain alone
    /// forms a rallying square at `rally_m`.
    pub threat_m: f64,
    pub rally_m: f64,
    /// Back to line after this long with no horse seen within `threat_m`, s.
    pub reform_s: f64,
    /// The faces fire at will at an enemy within this range, m.
    pub fire_m: f64,
    /// Words of command: form square, rallying square, form line.
    pub square: u8,
    pub rally: u8,
    pub line: u8,
}

impl Drill {
    pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<Drill> {
        use rb_data::{read, Error};
        read::only(t, &["ranks", "threat_m", "rally_m", "reform_s", "fire_m", "square", "rally", "line"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let w = |k: &str| -> rb_data::Result<u8> { u8::try_from(read::int(t, k, ctx)?).map_err(|_| Error(format!("{ctx}.{k}: too large"))) };
        let ranks = f("ranks")?;
        if ranks < 2.0 || ranks.fract() != 0.0 { return Err(Error(format!("{ctx}.ranks: expected a whole number, at least 2"))) }
        Ok(Drill { ranks: ranks as usize, threat_m: f("threat_m")?, rally_m: f("rally_m")?, reform_s: f("reform_s")?, fire_m: f("fire_m")?, square: w("square")?, rally: w("rally")?, line: w("line")? })
    }
}

/// A man's square state (in `Formed`).
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    /// In square (or forming it): since this time; a rallying square of his company alone.
    pub on: Option<Time>,
    pub rally: bool,
    /// He has told the kernel he is in his place (`Act::Square`).
    pub placed: bool,
    /// Last time the officer saw horse within `threat_m`.
    pub horse_seen: Time,
    /// When the officer judges his part of the square formed.
    pub formed_at: Option<Time>,
    /// Where the square was formed: its centre and front facing (fixed at the word).
    pub centre: Option<(V2, f64)>,
    /// The commanding officer holds a superior's order to stand in line (the word `line` from
    /// his superior, docs/22 §6): he forms square only when he judges the horse too close.
    pub ordered_line: bool,
}

/// Geometry of the square for a company: its centre, front facing and side, m.
struct Geo { centre: V2, facing: f64, side: f64, k: usize, n: usize, files: usize, half_line: f64, company_w: f64 }

impl Formed {
    pub(super) fn square_drill(&self) -> Option<&Drill> { self.doc.close_order.as_ref().and_then(|c| c.square.as_ref()) }

    /// Is `w` a word of the square drill? Act on it.
    pub(super) fn square_word(&mut self, w: u8, obs: &Observation, fr: &Frame) -> bool {
        let Some(d) = self.square_drill().cloned() else { return false };
        if w == d.square || w == d.rally {
            if self.sq.on.is_none() {
                self.sq.on = Some(obs.t);
                self.sq.rally = w == d.rally;
                self.sq.formed_at = None;
                self.sq.centre = None;
                let g = self.geo(obs, fr);
                self.sq.centre = g.map(|g| (g.centre, g.facing));
                self.mode = Mode::Ranks;
                if let Some(f) = self.frame.as_mut() { f.speed = 0.0; f.goal = Some(f.s); }
            }
            true
        } else if w == d.line {
            self.sq.on = None;
            self.sq.formed_at = None;
            true
        } else { false }
    }

    /// The square his company is part of, from its frame and place in the line.
    fn geo(&self, obs: &Observation, fr: &Frame) -> Option<Geo> {
        let co = self.co();
        let d = co.square.as_ref()?;
        if let Some((c, f)) = self.sq.centre {
            let (k, n) = self.kn(obs);
            let files = self.files(obs);
            let company_w = (files as f64 + 1.0) * co.file_m;
            let half_line = 0.5 * (n as f64 * company_w + (n as f64 - 1.0) * co.company_gap_m);
            let side = (2.0 * half_line) * co.line_ranks as f64 / d.ranks as f64 / 4.0;
            return Some(Geo { centre: c, facing: f, side: side.max(4.0 * d.ranks as f64 * co.rank_m), k, n, files, half_line, company_w });
        }
        let (k, n) = self.kn(obs);
        let files = self.files(obs);
        let company_w = (files as f64 + 1.0) * co.file_m;
        let gap = co.company_gap_m;
        let half_line = 0.5 * (n as f64 * company_w + (n as f64 - 1.0) * gap);
        let fwd = V2::from_angle(fr.facing);
        let left = V2::new(-fwd.y, fwd.x);
        let anchor = fr.anchor0 + fwd * fr.s;
        // The battalion's dressing (rb-sim `scenario_formed::battalion`): anchor_k = front - left * lat_k;
        // the staff behind the centre, a company's depth, a column gap and 4 m back.
        let front = if obs.billet.subordinates.is_empty() {
            anchor + left * ((k as f64 - (n as f64 - 1.0) / 2.0) * (company_w + gap))
        } else {
            let depth = (co.line_ranks as f64 - 1.0) * co.rank_m + co.closer_m + 1.0;
            anchor + fwd * (depth + co.column_gap_m + 4.0)
        };
        let side = ((2.0 * half_line) * co.line_ranks as f64 / d.ranks as f64 / 4.0).max(4.0 * d.ranks as f64 * co.rank_m);
        // The front face stands where the line's centre stood.
        Some(Geo { centre: front - fwd * (0.5 * side), facing: fr.facing, side, k, n, files, half_line, company_w })
    }

    /// His company's place in the battalion and how many (a rallying square: alone).
    fn kn(&self, obs: &Observation) -> (usize, usize) {
        if self.sq.rally { return (0, 1) }
        if !obs.billet.subordinates.is_empty() { return (0, obs.billet.subordinates.len()) } // the staff: at the line's centre
        obs.billet.place_in_parent.unwrap_or((0, 1))
    }

    /// Files of his company in line.
    fn files(&self, obs: &Observation) -> usize {
        let co = self.co();
        let roles: &[(rb_core::PersonId, Billet)] = if obs.billet.subordinates.is_empty() { &obs.billet.member_roles } else { &[] };
        let n = if roles.is_empty() {
            obs.billet.subordinate_roles.first().map_or(0, |(_, r)| r.iter().filter(|b| **b == Billet::Rifleman).count())
        } else { roles.iter().filter(|x| x.1 == Billet::Rifleman).count() };
        n.div_ceil(co.line_ranks).max(1)
    }

    /// His place in the square and the way he faces; officers, sergeants and drummers inside.
    fn square_slot(&self, obs: &Observation, fr: &Frame, off: V2) -> Option<(V2, f64)> {
        let co = self.co();
        let d = co.square.as_ref()?;
        let g = self.geo(obs, fr)?;
        let a = g.side;
        let rot = |p: V2| g.centre + p.rotate(g.facing);
        if self.role != Billet::Rifleman || !obs.billet.subordinates.is_empty() {
            // Inside, near the face his company makes (the staff at the centre).
            let inner = if obs.billet.subordinates.is_empty() { self.perimeter(&g, 0.0, 0.5 * g.company_w) } else { (V2::ZERO, g.facing) };
            let p = inner.0 * 0.4 + V2::new(off.x * 0.2, off.y * 0.2);
            return Some((rot(p), g.facing + inner.1));
        }
        // His file and rank in line, from his offset in the company frame (`CloseOrder::places`:
        // y = -(file - half) file_m, x = -rank rank_m).
        let half = (g.files as f64 - 1.0) / 2.0;
        let file = (half - off.y / co.file_m).round().max(0.0) as usize;
        let rank = (-off.x / co.rank_m).round().max(0.0) as usize;
        // Files fold: d.ranks / line_ranks line files make one square file.
        let fold = (d.ranks / co.line_ranks).max(1);
        let base_file = file - file % fold;
        let depth = rank + co.line_ranks * (file % fold);
        let y_in_company = -(base_file as f64 - half) * co.file_m;
        let (p, face) = self.perimeter(&g, y_in_company, 0.0);
        let inward = V2::from_angle(face) * -1.0;
        let _ = a;
        Some((rot(p + inward * (depth as f64 * co.rank_m)), g.facing + face))
    }

    /// The point of the square's outer edge (square frame: x forward, y left) taken by the line
    /// position `y_in_company` of his company, and the face's outward bearing (relative). The
    /// line unrolls onto the square: its centre on the middle of the front face, its flanks
    /// meeting at the middle of the rear face.
    fn perimeter(&self, g: &Geo, y_in_company: f64, _inset: f64) -> (V2, f64) {
        let co = self.co();
        let lat = (g.k as f64 - (g.n as f64 - 1.0) / 2.0) * (g.company_w + co.company_gap_m);
        // Line position from the battalion's centre, left positive (anchor_k = front - left lat_k).
        let y = -lat + y_in_company;
        let xi = ((y + g.half_line) / (2.0 * g.half_line)).clamp(0.0, 1.0);
        let a = g.side;
        let u = xi * 4.0 * a;
        let h = 0.5 * a;
        // From the middle of the rear face (right half), round by the right, front, left faces.
        if u < h { (V2::new(-h, -u), PI) }
        else if u < 3.0 * h { (V2::new(-h + (u - h), -h), -FRAC_PI_2) }
        else if u < 5.0 * h { (V2::new(h, -h + (u - 3.0 * h)), 0.0) }
        else if u < 7.0 * h { (V2::new(h - (u - 5.0 * h), h), FRAC_PI_2) }
        else { (V2::new(-h, h - (u - 7.0 * h)), PI) }
    }

    /// The officer's square: form it when he sees horse coming, go back to line when it has gone.
    /// True if he gave a word (nothing else this step) or holds the square (no volleys by the line).
    pub(super) fn square_command(&mut self, obs: &Observation, fr: &Frame, anchor: V2, commanded: bool, acts: &mut Vec<Act>) -> bool {
        let Some(d) = self.square_drill().cloned() else { return false };
        let side = obs.me.side;
        let horse = obs.belief.contacts.iter().filter(|c| c.mounted && c.side.is_some_and(|s| s != side) && !c.down && obs.t - c.last_seen < 15.0)
            .map(|c| c.pos.dist(anchor)).fold(f64::INFINITY, f64::min);
        if horse <= d.threat_m { self.sq.horse_seen = obs.t; }
        match self.sq.on {
            None => {
                // Under a superior's order to stand in line he obeys it until he judges the horse
                // too close: within rally_m (where a captain forms square without waiting for a
                // word), or within threat_m once his own nerve has gone (his fear of the horse,
                // rb-senses `cavalry_fear`, has pinned or shaken him).
                if self.sq.ordered_line {
                    let too_close = horse <= d.rally_m || (horse <= d.threat_m && obs.me.nerve != rb_core::person::NerveState::Steady);
                    if !too_close { return false }
                    self.sq.ordered_line = false;
                }
                // The commanding officer (or a captain alone) at threat_m; a captain under him
                // without his word, at rally_m.
                let word = if !commanded && horse <= d.threat_m { Some(if obs.billet.place_in_parent.is_some() && obs.billet.subordinates.is_empty() && obs.billet.superior.is_some() { d.rally } else { d.square }) }
                    else if commanded && horse <= d.rally_m { Some(d.rally) } else { None };
                if let Some(w) = word {
                    acts.push(self.say(w, obs));
                    self.square_word(w, obs, fr);
                    self.reason = if w == d.square { "form square!" } else { "rallying square!" };
                    return true;
                }
                false
            }
            Some(_) => {
                if !commanded && obs.t - self.sq.horse_seen >= d.reform_s {
                    acts.push(self.say(d.line, obs));
                    self.square_word(d.line, obs, fr);
                    self.reason = "form line";
                }
                true
            }
        }
    }

    /// A man in square: to his place, face out, fire at will at what comes at his face, the
    /// bayonet at a man within reach.
    pub(super) fn square_step(&mut self, obs: &Observation, fr: &Frame, off: V2, mut acts: Vec<Act>) -> Vec<Act> {
        let me = obs.me;
        let co = self.co().clone();
        let Some(d) = co.square.clone() else { return acts };
        let Some((slot, facing)) = self.square_slot(obs, fr, off) else { return acts };
        let gap = slot.dist(me.pos);
        if gap > 0.4 {
            if self.sq.placed { acts.push(Act::Square(false)); self.sq.placed = false; }
            let speed = if gap > 1.5 { co.quick_m_s * 1.25 } else { co.quick_m_s };
            acts.push(Act::March { to: slot, speed });
            if self.reason.is_empty() { self.reason = "to his place in square"; }
        } else {
            if me.moving_to.is_some() { acts.push(Act::Stop); }
            if !self.sq.placed { acts.push(Act::Square(true)); self.sq.placed = true; }
            if self.reason.is_empty() { self.reason = "in square"; }
        }
        if rb_core::geom::angle_diff(me.facing, facing).abs() > 0.2 && me.aiming.is_none() && gap <= 1.5 { acts.push(Act::Face(facing)); }
        if me.posture != Posture::Standing { acts.push(Act::Posture(Posture::Standing)); }
        if self.role != Billet::Rifleman || gap > 1.5 { return acts }
        // The bayonet at a man within reach; fire at will at the enemy before his face.
        if let Some((c, dist)) = Self::front(obs, me.pos, facing).filter(|x| x.0.visible).min_by(|a, b| a.1.total_cmp(&b.1)) {
            if dist < me.reach_m && super::reaches_past(obs, c.pos) && matches!(me.busy, Busy::Free) { self.reason = "thrusts"; acts.push(Act::Strike { at: c.key }); return acts }
        }
        if !matches!(me.busy, Busy::Free) { return acts }
        if me.stoppage { acts.push(Act::ClearStoppage); return acts }
        if me.loaded == 0 && me.spare > 0 { self.presented = None; acts.push(Act::Reload); return acts }
        if me.loaded == 0 { return acts }
        let mark = Self::front(obs, me.pos, facing).filter(|x| x.1 <= d.fire_m && x.0.visible).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| AimPoint::Contact(x.0.key));
        match (self.presented, mark) {
            (None, Some(m)) => { acts.push(Act::Aim(m)); self.presented = Some(m); self.reason = "presents (square)"; }
            (Some(m), _) if me.aim_since.is_some_and(|a| obs.t - a >= 1.0) => { acts.push(Act::Fire { at: m, rounds: 1 }); self.presented = None; self.reason = "fires (square)"; }
            (Some(_), _) if me.aiming.is_none() => { self.presented = None; }
            _ => {}
        }
        acts
    }

    /// Unit formation state for the replay: forming or formed (the officer's judgement: the
    /// walk of his farthest file at the quick step from the word, plus a dressing pause).
    pub(super) fn square_state(&self, obs_t: Time) -> Option<&'static str> {
        let on = self.sq.on?;
        Some(if self.sq.formed_at.is_some_and(|f| obs_t >= f) { "square" } else { let _ = on; "square_forming" })
    }

    /// Set when his part of the square should be formed (the officer, once at the word).
    pub(super) fn square_judge(&mut self, obs: &Observation, fr: &Frame) {
        if self.sq.on.is_none() || self.sq.formed_at.is_some() { return }
        let co = self.co().clone();
        let roles: Vec<Billet> = obs.billet.member_roles.iter().map(|x| x.1).collect();
        let places = co.places(&roles, co.ranks(obs.billet.formation));
        let fwd = fr.facing;
        let anchor = fr.anchor0 + V2::from_angle(fwd) * fr.s;
        let mut far: f64 = 0.0;
        for (i, (_, r)) in obs.billet.member_roles.iter().enumerate() {
            if *r != Billet::Rifleman { continue }
            let line = anchor + places[i].rotate(fwd);
            if let Some((s, _)) = self.square_slot(obs, fr, places[i]) { far = far.max(line.dist(s)); }
        }
        self.sq.formed_at = Some(self.sq.on.unwrap_or(obs.t) + far / co.quick_m_s + 2.0 * co.word_s + 5.0);
    }
}
