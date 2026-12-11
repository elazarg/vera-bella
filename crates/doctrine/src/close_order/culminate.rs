//! The culmination of an attack by a formed body (docs/41 §1.2-1.3): the officer of an attacking
//! body halts it to fire when his men falter, falls back in order (recoil) when half of them
//! will not go on, and comes on again when they have steadied; the commander at the top orders
//! the retreat on a trigger (docs/42 §6: no source gives a loss share at which attacks stop):
//! an enemy he sees on his flank or in his rear, his body thrown back `max_pushes` times, or,
//! once it has been thrown back, the losses he has seen reaching `spent`.
//!
//! Read from `[doctrine.<id>.close_order.culminate]`; no table: none of this runs (today's
//! behaviour bit for bit). Every input is the officer's belief (P3): the friends he believes
//! down, the men he sees cowering or fleeing this step (their display), the men of his company
//! he believes `hang_m` further behind their places than the rest of the company while the body is on the march, the
//! enemy he believes in front. Only a body whose order is `Assault` (an attack) is judged.
use super::{Formed, Frame, Mode};
use rb_core::belief::FriendStatus;
use rb_core::c2::Task;
use rb_core::control::{Act, Observation};
use rb_core::org::Billet;
use rb_core::ports::{Display, Percept};
use rb_core::{Time, V2};

/// The rules (`[doctrine.<id>.close_order.culminate]`; every number a pack Param).
#[derive(Clone, Debug, PartialEq)]
pub struct Rules {
    /// Share of his men up that he sees faltering at which an advancing body halts to fire.
    pub halt_share: f64,
    /// ... at which the body falls back in order (recoils).
    pub recoil_share: f64,
    /// A man of the ranks this far further behind his place than the middle of his company is
    /// hanging back, m.
    pub hang_m: f64,
    /// Ground given in a recoil, m.
    pub recoil_m: f64,
    /// A body that recoiled comes on again after standing this long with its men steady, s.
    pub rally_s: f64,
    /// The commander orders the retreat when, his body thrown back once already, he has seen
    /// this share of his men fall (losses are one input, never alone: docs/42 §6) ...
    pub spent: f64,
    /// ... or when his body has been thrown back this many times ...
    pub max_pushes: f64,
    /// ... or when he sees `flank_n` enemies up within `flank_m` of his body's centre level with
    /// it or behind it (on its flank or in its rear), m.
    pub flank_m: f64,
    pub flank_n: f64,
    /// On the retreat the frame goes back this far past the start of the advance, m.
    pub retire_m: f64,
    /// The words of command (codes): fall back in order, and the retreat.
    pub recoil: u8,
    pub retire: u8,
}

impl Rules {
    pub fn from_table(t: &'static rb_data::Table, ctx: &str) -> rb_data::Result<Rules> {
        use rb_data::{read, Error};
        read::only(t, &["halt_share", "recoil_share", "hang_m", "recoil_m", "rally_s", "spent", "max_pushes", "flank_m", "flank_n", "retire_m", "recoil", "retire"], ctx)?;
        let none = |_: &str| None;
        let f = |k: &str| read::param(t, k, None, &none, ctx).map(|p| p.value);
        let w = |k: &str| -> rb_data::Result<u8> { u8::try_from(read::int(t, k, ctx)?).map_err(|_| Error(format!("{ctx}.{k}: too large"))) };
        Ok(Rules { halt_share: f("halt_share")?, recoil_share: f("recoil_share")?, hang_m: f("hang_m")?, recoil_m: f("recoil_m")?, rally_s: f("rally_s")?,
            spent: f("spent")?, max_pushes: f("max_pushes")?, flank_m: f("flank_m")?, flank_n: f("flank_n")?, retire_m: f("retire_m")?, recoil: w("recoil")?, retire: w("retire")? })
    }
}

/// The commander counts the men he sees this far off, m (as the 1863 colonel, `regiment`).
const SEE_M: f64 = 250.0;
/// His men stand when their centre moved less than `STAND_M` over `STAND_S`.
const STAND_S: f64 = 30.0;
const STAND_M: f64 = 5.0;
/// A man's display or mark this old still counts, s.
const FRESH_S: f64 = 10.0;

/// Why he ordered the retreat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why { Flank, Repulsed, Spent }

impl Why {
    pub fn reason(self) -> &'static str {
        match self {
            Why::Flank => "culminate: orders the retreat (enemy on his flank or rear)",
            Why::Repulsed => "culminate: orders the retreat (thrown back again)",
            Why::Spent => "culminate: orders the retreat (thrown back, spent)",
        }
    }
}

/// What the commander decides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Decision { Retire, Forward }

/// The commander's judgement of his attack (`Formed` at the top of a body, the 1863 colonel):
/// how often he has seen it thrown back, and whether it is spent.
#[derive(Clone, Debug, Default)]
pub struct Commander {
    /// Centre of his men up, along the advance, over the last `STAND_S`.
    centre: Vec<(Time, f64)>,
    /// The furthest forward the centre has been since the last recoil was counted, and the
    /// furthest back since (to see it come on again).
    best: Option<f64>,
    low: f64,
    /// Recoils seen, and when the last began; in a recoil now.
    pub recoils: u32,
    back_at: Time,
    backing: bool,
    pub retired: bool,
    /// Why he ordered it.
    pub why: Option<Why>,
}

impl Commander {
    /// His judgement this step: the retreat, or the attack renewed after a recoil (`renew`:
    /// he gives that word himself). `fwd`: the direction of the attack.
    pub fn judge(&mut self, obs: &Observation, r: &Rules, fwd: V2, renew: bool) -> Option<Decision> {
        if self.retired { return None }
        let t = obs.t;
        let me = obs.me;
        let (mut n, mut fallen, mut c) = (0usize, 0usize, V2::ZERO);
        for f in &obs.belief.friends {
            if f.who == me.id || !f.pos.dist_le(me.pos, SEE_M) { continue }
            n += 1;
            if matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) { fallen += 1; } else { c = c + f.pos; }
        }
        if n == 0 || n == fallen { return None }
        let along = (c * (1.0 / (n - fallen) as f64)).dot(fwd);
        self.centre.push((t, along));
        self.centre.retain(|x| t - x.0 <= STAND_S);
        let best = *self.best.get_or_insert(along);
        if !self.backing {
            if along > best { self.best = Some(along); }
            if along < best - 0.5 * r.recoil_m {
                self.backing = true;
                self.recoils += 1;
                self.back_at = t;
                self.low = along;
            }
        } else {
            self.low = self.low.min(along);
            // Come on again of itself (a superior's word, or a company's own): counted afresh.
            if along > self.low + 0.5 * r.recoil_m { self.backing = false; self.best = Some(along); }
        }
        let cen = c * (1.0 / (n - fallen) as f64);
        let flank = obs.belief.contacts.iter().filter(|e| {
            e.side.is_some_and(|s| s != me.side) && !e.down && !e.heard_only && t - e.last_seen <= FRESH_S
                && e.pos.dist_le(cen, r.flank_m) && (e.pos - cen).dot(fwd) <= 0.0
        }).count();
        let why = if flank as f64 >= r.flank_n { Some(Why::Flank) }
            else if self.recoils as f64 >= r.max_pushes { Some(Why::Repulsed) }
            else if self.recoils >= 1 && fallen as f64 >= r.spent * n as f64 { Some(Why::Spent) }
            else { None };
        if let Some(w) = why {
            self.retired = true;
            self.why = Some(w);
            return Some(Decision::Retire);
        }
        let stands = match (self.centre.first(), self.centre.last()) {
            (Some(a), Some(b)) => b.0 - a.0 >= 0.9 * STAND_S && (a.1 - b.1).abs() < STAND_M,
            _ => false,
        };
        if renew && self.backing && stands && t - self.back_at >= r.rally_s && falter_seen(obs) < r.halt_share {
            self.backing = false;
            self.best = Some(along);
            return Some(Decision::Forward);
        }
        None
    }
}

/// Share of the friends he sees up this step who are cowering or fleeing.
fn falter_seen(obs: &Observation) -> f64 {
    let (mut up, mut bad) = (0u32, 0u32);
    for x in obs.percepts {
        if let Percept::SawFriend { down: false, cues, pos, .. } = x {
            if !pos.dist_le(obs.me.pos, SEE_M) { continue }
            up += 1;
            if matches!(cues.display, Display::Cowering | Display::Fleeing) { bad += 1; }
        }
    }
    if up == 0 { 0.0 } else { bad as f64 / up as f64 }
}

/// The body's state as its officer believes it (`State`).
#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    /// When the last recoil began (his own word or heard); the body halted by this rule.
    recoil_at: Option<Time>,
    halted: bool,
    /// The retreat heard or given: forward is no longer obeyed.
    pub(crate) retired: bool,
    cmd: Commander,
}

impl Formed {
    fn culminate_rules(&self) -> Option<&Rules> { self.co().culminate.as_ref() }

    /// A word of this rule heard (its latency run), applied to his frame `fr`: true when it was
    /// one. The recoil once (a word repeated by his captain and his commanding officer is the
    /// same word), the retreat once.
    pub(super) fn culminate_word(&mut self, w: u8, fr: &mut Frame, t: Time, acts: &mut Vec<Act>) -> bool {
        let Some(r) = self.culminate_rules().cloned() else { return false };
        let quick = self.co().quick_m_s;
        if w == r.recoil {
            if self.cu.retired || self.cu.recoil_at.is_some_and(|a| t - a < 30.0) { return true }
            self.cu.recoil_at = Some(t);
            self.cu.halted = false;
            self.fall_in(acts);
            self.mode = Mode::Ranks;
            fr.speed = -quick;
            fr.goal = Some(fr.s - r.recoil_m);
            true
        } else if w == r.retire {
            if self.cu.retired { return true }
            self.cu.retired = true;
            self.fall_in(acts);
            self.mode = Mode::Ranks;
            fr.speed = -quick;
            fr.goal = Some(fr.s.min(0.0) - r.retire_m);
            true
        } else { false }
    }

    /// A forward heard: the body halted by this rule may halt again.
    pub(super) fn culminate_forward(&mut self) { self.cu.halted = false; self.cu.recoil_at = None; }

    /// The body's culmination state for the viewer (`Controller::formation_state`, docs/41 §7):
    /// "retiring", "falling back" (a recoil under way), "rallying" (recoiled, standing), "halted"
    /// (halted to fire); None when none applies.
    pub(super) fn culminate_state(&self) -> Option<&'static str> {
        let back = self.frame.is_some_and(|f| f.speed < 0.0);
        if self.cu.retired { return Some("retiring") }
        if self.cu.recoil_at.is_some() { return Some(if back { "falling back" } else { "rallying" }) }
        if self.cu.halted { return Some("halted") }
        None
    }

    /// The officer of an attacking body: the halt to fire, the recoil, and at the top the
    /// commander's retreat and renewed advance. True when he gave a word this step.
    pub(super) fn culminate(&mut self, obs: &Observation, fr: &Frame, near: f64, acts: &mut Vec<Act>) -> bool {
        let Some(r) = self.culminate_rules().cloned() else { return false };
        if !matches!(Self::task(obs), Some(Task::Assault { .. })) { return false }
        if self.cu.retired { return true }
        if matches!(self.mode, Mode::Charge { .. }) { return false }
        let co = self.co().clone();
        let fwd = V2::from_angle(fr.facing);
        let t = obs.t;
        // The commander at the top of the body.
        if obs.billet.superior.is_none() {
            match self.cu.cmd.judge(obs, &r, fwd, true) {
                Some(Decision::Retire) => {
                    let mut f = self.frame.unwrap_or(*fr);
                    self.culminate_word(r.retire, &mut f, t, acts);
                    self.frame = Some(f);
                    acts.push(self.say(r.retire, obs));
                    self.reason = self.cu.cmd.why.map_or("culminate: orders the retreat", Why::reason);
                    return true;
                }
                Some(Decision::Forward) => {
                    let mut f = self.frame.unwrap_or(*fr);
                    f.speed = co.ordinary_m_s;
                    f.goal = self.goal0(&f);
                    self.frame = Some(f);
                    self.cu.halted = false;
                    acts.push(self.say(co.words.forward, obs));
                    self.reason = "culminate: comes on again";
                    return true;
                }
                None => {}
            }
        }
        // His company: the men of its roll he believes up, and those he sees faltering.
        let roles: Vec<Billet> = obs.billet.member_roles.iter().map(|x| x.1).collect();
        if !roles.contains(&Billet::Rifleman) { return false }
        let ranks = co.ranks(obs.billet.formation);
        let places = co.places(&roles, ranks);
        let marching = fr.speed > 0.0 && matches!(self.mode, Mode::Ranks);
        let ranks_now = matches!(self.mode, Mode::Ranks);
        let s = fr.goal.map_or(fr.s, |g| fr.s.min(g));
        let shown = |who| obs.percepts.iter().find_map(|x| match x { Percept::SawFriend { who: w, cues, .. } if *w == who => Some(cues.display), _ => None });
        // Each man's lag behind his place, and the company's middle lag: a man hangs back when he
        // is `hang_m` behind the rest, not behind the drill's pace (on mud, a slope or broken
        // ground the whole body lags its frame alike: that is the going, not the men; E10's
        // Agincourt, docs/46).
        let mut men: Vec<(rb_core::PersonId, f64)> = Vec::new();
        for (i, (who, role)) in obs.billet.member_roles.iter().enumerate() {
            if *role != Billet::Rifleman || *who == obs.me.id { continue }
            let Some(f) = obs.belief.friends.iter().find(|f| f.who == *who && t - f.at <= FRESH_S) else { continue };
            if matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) { continue }
            let slot = fr.anchor0 + fwd * s + places[i].rotate(fr.facing);
            men.push((*who, (slot - f.pos).dot(fwd)));
        }
        let mut lags: Vec<f64> = men.iter().map(|m| m.1).collect();
        lags.sort_by(|a, b| a.total_cmp(b));
        let mid = lags.get(lags.len() / 2).copied().unwrap_or(0.0);
        let (mut up, mut bad) = (0u32, 0u32);
        for (who, lag) in &men {
            up += 1;
            let hangs = ranks_now && lag - mid > r.hang_m;
            if hangs || shown(*who).is_some_and(|d| matches!(d, Display::Cowering | Display::Fleeing)) { bad += 1; }
        }
        if up < 3 { return false }
        let share = bad as f64 / up as f64;
        let recoiling = fr.speed < 0.0 && self.cu.recoil_at.is_some();
        // The recoil: half his men will not go on, an enemy in front within his fire range or
        // the ground he would give.
        let range = co.fire_at_will_m.max(co.close_fire_m).max(co.first_volley_m);
        if !recoiling && share >= r.recoil_share && near <= range.max(r.recoil_m) {
            let mut f = self.frame.unwrap_or(*fr);
            self.cu.recoil_at = None;
            self.culminate_word(r.recoil, &mut f, t, acts);
            self.frame = Some(f);
            acts.push(self.say(r.recoil, obs));
            self.reason = "culminate: falls back in order";
            return true;
        }
        // The halt to fire: his men falter on the march with the enemy in range.
        if marching && !self.cu.halted && share >= r.halt_share && near <= range {
            self.cu.halted = true;
            if let Some(f) = self.frame.as_mut() { f.speed = 0.0; f.goal = Some(f.s); }
            acts.push(self.say(co.words.halt, obs));
            self.reason = "culminate: halts to fire";
            return true;
        }
        false
    }
}
