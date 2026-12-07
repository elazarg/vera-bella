//! Individual layer: immediate actions (FM 21-100, FM 7-10), use of the weapon and
//! ammunition discipline, buddy aid, keeping formation and interval, and response to the
//! drill commands (shouts, whistle codes) of the leaders. Every person runs this layer;
//! leader layers add their drill on top.
use std::collections::VecDeque;
use std::f64::consts::PI;

use rb_core::belief::{ContactKey, FriendStatus};
use rb_core::c2::{Addressee, Channel, Command, Content, Order, Report, Task};
use rb_core::control::{Act, AimPoint, Observation};
use rb_core::data::WeaponClass;
use rb_core::geom::angle_diff;
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::person::{Busy, NerveState, Pace, Posture};
use rb_core::ports::Percept;
use rb_core::{MsgId, PersonId, Time, V2};

use crate::util::*;
use crate::{Doctrine, Team};

/// Duration of one rush in fire and movement, s ("I'm up, he sees me, I'm down").
pub(crate) const BOUND_S: f64 = 4.0;
/// Length of one rush, m.
pub(crate) const BOUND_M: f64 = 18.0;
/// Distance from the objective at which bounding stops and the final assault is awaited, m.
pub(crate) const ASSAULT_POSITION_M: f64 = 40.0;
const INF: f64 = f64::INFINITY;

/// Best hostile contact to engage.
#[derive(Clone, Debug)]
pub(crate) struct Tgt {
    pub key: ContactKey,
    pub pos: V2,
    pub dist: f64,
    pub visible: bool,
    /// Seen or heard firing in the last 10 s.
    pub firing: bool,
}

/// A report heard this step.
#[derive(Clone, Debug)]
pub(crate) struct InReport {
    pub from: PersonId,
    pub report: Report,
    pub origin: V2,
}

/// This person's reading of the situation this step, derived from the observation only.
#[derive(Clone, Debug)]
pub(crate) struct Sit {
    /// Incoming fire in the last 3 s.
    pub under_fire: bool,
    /// Incoming fire in the last 30 s.
    pub fire_recent: bool,
    pub last_fire_age: f64,
    /// Several near misses this step, a hit, or high suppression.
    pub heavy: bool,
    /// Believed source of the threat.
    pub threat: Option<V2>,
    pub threat_bearing: Option<f64>,
    pub target: Option<Tgt>,
    /// Distance to the nearest hostile believed (marks under 2 min old), m.
    pub hostile_near_m: f64,
    /// Believed position of my unit leader (None if I am the leader or it is unknown).
    pub leader: Option<V2>,
    pub order: Option<Order>,
    /// Friends believed down or wounded.
    pub friends_down: Vec<(PersonId, V2)>,
    /// Friends seen this step.
    pub saw_friends: Vec<(PersonId, V2)>,
    /// Voice reach estimate, m: (normal speech, shout).
    pub reach: (f64, f64),
}

impl Sit {
    pub fn friend_pos(&self, obs: &Observation, who: PersonId) -> Option<V2> {
        self.saw_friends.iter().find(|f| f.0 == who).map(|f| f.1).or_else(|| obs.belief.friend(who).map(|f| f.pos))
    }
}

/// Standing drill state from the last commands heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Mode {
    /// Follow the leader in formation (hurry: quick pace until the time given).
    Follow { hurry_until: Time },
    /// "Get down!": stay down and fight from where you are.
    HoldDown { since: Time },
    /// "Advance!": fire and movement by halves (manoeuvre element) or base of fire.
    Bounding { since: Time },
    /// "Follow me!" in the final assault: rush with the leader onto the objective.
    Assaulting { since: Time },
    FallBack { since: Time },
    Rally { since: Time },
}

/// The individual layer.
pub struct Individual {
    pub(crate) role: Billet,
    pub(crate) era: Doctrine,
    /// Orders heard (e.g. relayed by the squad leader).
    held: Vec<Order>,
    /// Whistle codes heard, with time.
    pub(crate) codes: Vec<(u8, Time)>,
    seen: VecDeque<MsgId>,
    pub(crate) mode: Mode,
    /// Explicit fire control from commands (OpenFire / CeaseFire).
    fire_perm: Option<bool>,
    /// Supporting fire shifted off the objective.
    shifted: bool,
    enemy_bearing: Option<(f64, Time)>,
    order_id: Option<u64>,
    attack_dir: Option<f64>,
    aim: Option<(AimPoint, Time)>,
    last_shot: Time,
    pub(crate) last_grenade: Time,
    last_wounded_call: Time,
    last_t: Time,
    track: Option<V2>,
    track_heading: Option<f64>,
    treated: Vec<(PersonId, f64)>,
    bound_dest: Option<(i64, V2)>,
    last_watch: Option<Option<(f64, f64)>>,
    /// Allow unaimed assault fire while moving this step.
    pub(crate) assault_fire: bool,
    pub(crate) reports_in: Vec<InReport>,
    pub(crate) cmds_in: Vec<(PersonId, Command)>,
}

impl Individual {
    pub fn new(role: Billet, era: Doctrine) -> Individual {
        Individual {
            role,
            era,
            held: Vec::new(),
            codes: Vec::new(),
            seen: VecDeque::new(),
            mode: Mode::Follow { hurry_until: -1.0 },
            fire_perm: None,
            shifted: false,
            enemy_bearing: None,
            order_id: None,
            attack_dir: None,
            aim: None,
            last_shot: -1e9,
            last_grenade: -1e9,
            last_wounded_call: -1e9,
            last_t: 0.0,
            track: None,
            track_heading: None,
            treated: Vec::new(),
            bound_dest: None,
            last_watch: None,
            assault_fire: false,
            reports_in: Vec::new(),
            cmds_in: Vec::new(),
        }
    }

    pub(crate) fn team(&self) -> Team { self.era.team_of(self.role) }

    /// Direction of the assault (from where the order was first held toward the objective).
    pub(crate) fn attack_dir(&self) -> Option<f64> { self.attack_dir }

    // ------------------------------------------------------------------ assessment

    /// Read the observation: inbox (commands, codes, orders, reports), percepts and belief.
    pub(crate) fn assess(&mut self, obs: &Observation) -> Sit {
        let me = obs.me;
        let t = obs.t;
        let b = obs.belief;
        let bv = obs.billet;
        self.reports_in.clear();
        self.cmds_in.clear();
        self.assault_fire = false;

        let mut cmds: Vec<(PersonId, Command)> = Vec::new();
        for r in obs.inbox {
            let m = &r.msg;
            if m.sender == me.id || m.sender_side != me.side || self.seen.contains(&m.id) {
                continue;
            }
            self.seen.push_back(m.id);
            if self.seen.len() > 64 {
                self.seen.pop_front();
            }
            let chain = Some(m.sender) == bv.unit_leader || Some(m.sender) == bv.superior;
            match &r.understood {
                Content::Command(c) => {
                    if chain || matches!(c, Command::GetDown | Command::Enemy { .. }) {
                        cmds.push((m.sender, *c));
                    }
                }
                Content::Code(code) => {
                    self.codes.push((*code, t));
                    if let Some(c) = bv.signals.whistle_meaning(*code) {
                        cmds.push((m.sender, c));
                    }
                }
                // A man who could not make out an order does not act on a wrong one; he follows his leader.
                Content::Order(_) if r.quality == rb_core::c2::Reception::Garbled => {}
                Content::Order(o) => {
                    if (o.to == bv.unit || Some(o.to) == bv.parent_unit) && !self.held.iter().any(|h| h.id == o.id) {
                        self.held.push(o.clone());
                    }
                }
                Content::Report(rep) => self.reports_in.push(InReport { from: m.sender, report: rep.clone(), origin: m.origin }),
            }
        }
        if self.codes.len() > 32 {
            self.codes.remove(0);
        }
        if self.held.len() > 16 {
            self.held.remove(0);
        }

        let order = current_order(bv, &[&b.orders, &self.held]);
        let oid = order.as_ref().map(|o| o.id);
        if oid != self.order_id {
            self.order_id = oid;
            self.mode = Mode::Follow { hurry_until: -1.0 };
            self.fire_perm = None;
            self.shifted = false;
            self.bound_dest = None;
            self.attack_dir = order.as_ref().and_then(|o| match o.task {
                Task::Assault { obj } => Some(bearing(me.pos, obj)),
                _ => None,
            });
        }

        // percepts
        let mut near = 0u32;
        let mut hit = false;
        let mut nm_bearing: Option<f64> = None;
        let mut heard_bearing: Option<f64> = None;
        let mut saw_friends = Vec::new();
        let mut friends_down = Vec::new();
        for p in obs.percepts {
            match p {
                Percept::NearMiss { from_bearing, .. } => {
                    near += 1;
                    if from_bearing.is_some() {
                        nm_bearing = *from_bearing;
                    }
                }
                Percept::Hit { .. } => hit = true,
                Percept::SawFriend { who, pos, down } => {
                    saw_friends.push((*who, *pos));
                    if *down && *who != me.id {
                        friends_down.push((*who, *pos));
                    }
                }
                Percept::HeardShot { bearing, key: Some(k), .. } => {
                    if b.contact(*k).is_some_and(|c| c.side != Some(me.side)) {
                        heard_bearing = Some(*bearing);
                    }
                }
                _ => {}
            }
        }
        for f in &b.friends {
            if f.who != me.id && matches!(f.status, FriendStatus::Down | FriendStatus::Wounded) && !friends_down.iter().any(|d| d.0 == f.who) {
                friends_down.push((f.who, f.pos));
            }
        }
        let mut last_fire_age = b.under_fire_at.map_or(INF, |u| (t - u).max(0.0));
        if near > 0 || hit {
            last_fire_age = 0.0;
        }

        // contacts
        let mut best: Option<(f64, Tgt)> = None;
        let mut nearest = INF;
        let mut latest_firer: Option<(Time, V2)> = None;
        for c in b.hostiles(me.side) {
            let d = c.pos.dist(me.pos);
            if t - c.last_seen <= 120.0 || c.visible {
                nearest = nearest.min(d);
            }
            let firing = t - c.last_fired <= 10.0;
            if firing && latest_firer.is_none_or(|(lt, _)| c.last_fired > lt) {
                latest_firer = Some((c.last_fired, c.pos));
            }
            let trackable = c.visible || (t - c.last_seen <= 3.0 && c.err_m <= 15.0 && !c.heard_only);
            if !trackable {
                continue;
            }
            let crew = matches!(c.class, Some(WeaponClass::Gpmg | WeaponClass::Lmg));
            let score = d + if c.visible { 0.0 } else { 150.0 } - if firing { 120.0 } else { 0.0 } - if crew { 60.0 } else { 0.0 } + c.err_m * 2.0;
            if best.as_ref().is_none_or(|(s, _)| score < *s) {
                best = Some((score, Tgt { key: c.key, pos: c.pos, dist: d, visible: c.visible, firing }));
            }
        }
        let target = best.map(|b| b.1);
        let threat = if let Some(tg) = target.as_ref().filter(|tg| tg.firing) {
            Some(tg.pos)
        } else if let Some((_, p)) = latest_firer {
            Some(p)
        } else if let Some(bg) = nm_bearing.or(b.threat_bearing).or(heard_bearing) {
            Some(me.pos + V2::from_angle(bg) * 200.0)
        } else {
            target.as_ref().map(|tg| tg.pos)
        };
        let threat_bearing = threat.map(|p| bearing(me.pos, p));

        let leader = match bv.unit_leader {
            Some(l) if l != me.id => saw_friends.iter().find(|f: &&(PersonId, V2)| f.0 == l).map(|f| f.1).or_else(|| b.friend(l).map(|f| f.pos)),
            _ => None,
        };
        // Reliable reach for a full message (rb-comms: shout ~88 m reliable for a short command in quiet, 10–25 m in a firefight; a 40-word order needs more margin).
        let reach = if last_fire_age < 30.0 { (3.0, 18.0) } else { (10.0, 60.0) };

        for (_, c) in &cmds {
            self.apply_command(*c, t, order.as_ref(), leader);
        }
        self.cmds_in = cmds;

        Sit {
            under_fire: last_fire_age <= 3.0,
            fire_recent: last_fire_age <= 30.0,
            last_fire_age,
            heavy: near >= 2 || hit || me.suppression > 1.0,
            threat,
            threat_bearing,
            target,
            hostile_near_m: nearest,
            leader,
            order,
            friends_down,
            saw_friends,
            reach,
        }
    }

    fn apply_command(&mut self, c: Command, t: Time, order: Option<&Order>, leader: Option<V2>) {
        match c {
            Command::GetDown => self.mode = Mode::HoldDown { since: t },
            Command::Advance => {
                if !matches!(self.mode, Mode::Bounding { .. }) {
                    self.mode = Mode::Bounding { since: t };
                    self.bound_dest = None;
                }
            }
            Command::FollowMe => {
                let final_assault = match (order.map(|o| &o.task), leader) {
                    (Some(Task::Assault { obj }), Some(lp)) => lp.dist(*obj) <= 60.0,
                    _ => false,
                };
                self.mode = if final_assault { Mode::Assaulting { since: t } } else { Mode::Follow { hurry_until: t + 30.0 } };
            }
            Command::OpenFire => {
                self.fire_perm = Some(true);
                self.shifted = false;
            }
            Command::CeaseFire => self.fire_perm = Some(false),
            Command::ShiftFire => self.shifted = true,
            Command::Enemy { bearing } => self.enemy_bearing = Some((bearing, t)),
            Command::FallBack => self.mode = Mode::FallBack { since: t },
            Command::Rally | Command::OnMe => self.mode = Mode::Rally { since: t },
        }
    }

    /// Heading of the formation: toward the order's point from the leader, else the leader's
    /// observed track, else toward the threat.
    pub(crate) fn heading(&mut self, obs: &Observation, sit: &Sit) -> f64 {
        if let Some(lp) = sit.leader {
            match self.track {
                Some(p0) if p0.dist(lp) > 3.0 => {
                    self.track_heading = Some(bearing(p0, lp));
                    self.track = Some(lp);
                }
                None => self.track = Some(lp),
                _ => {}
            }
        }
        let from = sit.leader.unwrap_or(obs.me.pos);
        if let Some(o) = &sit.order {
            match o.task {
                Task::Defend { facing, .. } => return facing,
                Task::SupportByFire { pos, target } => return bearing(pos, target),
                _ => {}
            }
            if let Some(p) = task_point(&o.task) {
                if from.dist(p) > 8.0 {
                    return bearing(from, p);
                }
            }
        }
        self.track_heading.or(self.attack_dir).or(sit.threat_bearing).unwrap_or(obs.me.facing)
    }

    // ------------------------------------------------------------------ tasking

    /// Movement of a man who is not a unit leader: drill mode from commands, then the task
    /// of the order he holds, then keeping his place in the formation.
    pub(crate) fn tasking(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let t = obs.t;
        let me = obs.me;
        let d = obs.billet.interval_m.max(2.0);
        let heading = self.heading(obs, sit);
        if let Some((b, at)) = self.enemy_bearing {
            if t - at <= 30.0 && sit.target.is_none() {
                plan.face = Some(b);
                plan.watch = Some(Some((b, 0.5)));
            }
        }
        match self.mode {
            Mode::HoldDown { since } if t - since > 45.0 && sit.last_fire_age > 20.0 => self.mode = Mode::Follow { hurry_until: -1.0 },
            Mode::Rally { since } | Mode::FallBack { since } if t - since > 60.0 => self.mode = Mode::Follow { hurry_until: -1.0 },
            _ => {}
        }
        let Some(lp) = sit.leader else {
            plan.stay(10, "no leader known: holding");
            if sit.fire_recent || sit.hostile_near_m < 500.0 {
                plan.set_posture(10, Posture::Prone);
            }
            return;
        };
        let k = slot_index(obs.billet, me.id);
        match self.mode {
            Mode::HoldDown { .. } => {
                plan.stay(40, "get down: fighting from where I am");
                plan.set_posture(40, Posture::Prone);
            }
            Mode::Rally { .. } => {
                let slot = to_world(lp, heading, formation_offset(Formation::Wedge, k, d * 0.4));
                plan.go(slot, Pace::Quick, 40, "rally: closing on the leader");
            }
            Mode::FallBack { .. } => {
                let away = sit.threat_bearing.map_or(heading + PI, |b| b + PI);
                let slot = lp + V2::from_angle(away) * (d * 1.5) + V2::from_angle(away + PI / 2.0) * (formation_offset(Formation::Line, k, d).y);
                let pace = if sit.under_fire { Pace::Rush } else { Pace::Quick };
                plan.go(slot, pace, 45, "fall back: moving back past the leader");
            }
            Mode::Bounding { since } => self.bound(obs, sit, plan, since, lp, heading, k),
            Mode::Assaulting { .. } => {
                let obj = sit.order.as_ref().and_then(|o| task_point(&o.task));
                match obj {
                    Some(obj) if lp.dist(obj) <= 12.0 => self.consolidate(obs, plan, obj, k, d),
                    _ => {
                        let h = obj.map_or(heading, |o| bearing(lp, o));
                        let slot = to_world(lp, h, formation_offset(Formation::Line, k, d * 0.6));
                        plan.go(slot, Pace::Rush, 75, "final assault: rushing in with the leader");
                        self.assault_fire = true;
                    }
                }
            }
            Mode::Follow { hurry_until } => self.follow(obs, sit, plan, lp, heading, k, t < hurry_until),
        }
    }

    fn consolidate(&mut self, obs: &Observation, plan: &mut Plan, obj: V2, k: usize, d: f64) {
        let facing = self.attack_dir.unwrap_or(obs.me.facing);
        let slot = to_world(obj, facing, formation_offset(Formation::Line, k, d));
        if obs.me.pos.dist(slot) > 2.0 {
            plan.go(slot, Pace::Quick, 40, "consolidate: taking a place on the objective");
        } else {
            plan.stay(40, "consolidate: holding the objective");
            plan.set_posture(40, Posture::Prone);
        }
        plan.watch = Some(Some((facing, 0.8)));
    }

    /// Place on a line through `pos` facing `facing` (defence, support by fire).
    fn line_slot(&self, obs: &Observation, pos: V2, facing: f64, k: usize, d: f64) -> V2 {
        let n = obs.billet.unit_members.len().saturating_sub(1).max(1);
        let k = match (self.era, self.role) {
            (Doctrine::Us1944, Billet::AutoRifleman) => n,  // BAR on the flank of the squad line
            (Doctrine::German1944, Billet::MgGunner) => 1,  // the Gruppe forms around the MG
            _ => k,
        };
        let d = if self.era == Doctrine::German1944 && self.role != Billet::MgGunner { d * 0.8 } else { d };
        to_world(pos, facing, formation_offset(Formation::Line, k, d))
    }

    /// For gun numbers: place beside the gunner (assumed to precede them in the member list).
    fn gun_slot(&self, obs: &Observation, sit: &Sit, heading: f64) -> Option<V2> {
        let back = match self.role {
            Billet::AsstAutoRifleman | Billet::MgAssistant => 1,
            Billet::AmmoBearer | Billet::MgAmmo => 2,
            _ => return None,
        };
        let members = &obs.billet.unit_members;
        let i = members.iter().position(|&m| m == obs.me.id)?;
        let gunner = *members.get(i.checked_sub(back)?)?;
        if Some(gunner) == obs.billet.unit_leader {
            return None;
        }
        if obs.belief.friend(gunner).is_some_and(|f| f.status == FriendStatus::Down) {
            return None;
        }
        let gp = sit.friend_pos(obs, gunner)?;
        let local = if back == 1 { V2::new(-1.5, 2.0) } else { V2::new(-4.0, -3.0) };
        Some(to_world(gp, heading, local))
    }

    #[allow(clippy::too_many_arguments)]
    fn follow(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, lp: V2, heading: f64, k: usize, hurry: bool) {
        let me = obs.me;
        let d = obs.billet.interval_m.max(2.0);
        let order = sit.order.clone();
        let task = order.as_ref().map(|o| &o.task);
        let near = |p: V2| lp.dist(p) <= 30.0 || me.pos.dist(p) <= 30.0;
        let mut pace_default = match task {
            Some(Task::Move { pace, .. }) => *pace,
            _ => Pace::Walk,
        };
        if hurry {
            pace_default = Pace::Quick;
        }
        let (slot, why, settle) = match task {
            Some(Task::SupportByFire { pos, target }) if near(*pos) => {
                (self.gun_slot(obs, sit, bearing(*pos, *target)).unwrap_or_else(|| self.line_slot(obs, *pos, bearing(*pos, *target), k, d)), "support by fire: taking a fire position", true)
            }
            Some(Task::Defend { pos, facing }) if near(*pos) => {
                (self.gun_slot(obs, sit, *facing).unwrap_or_else(|| self.line_slot(obs, *pos, *facing, k, d)), "defend: taking a place on the line", true)
            }
            Some(Task::Rally { at }) if near(*at) => (to_world(*at, heading, formation_offset(Formation::Wedge, k, d * 0.5)), "rally: at the rally point", false),
            Some(Task::Assault { obj }) if lp.dist(*obj) <= 12.0 => {
                self.consolidate(obs, plan, *obj, k, d);
                return;
            }
            _ => {
                if obs.billet.echelon == Echelon::Platoon {
                    let local = match self.role {
                        Billet::PlatoonSergeant => V2::new(-25.0, 0.0),
                        Billet::Guide => V2::new(-35.0, -8.0),
                        Billet::Medic => V2::new(-15.0, 5.0),
                        Billet::Messenger => V2::new(-6.0, if k.is_multiple_of(2) { 4.0 } else { -4.0 }),
                        _ => formation_offset(obs.billet.formation, k, d),
                    };
                    (to_world(lp, heading, local), "keeping station on the platoon leader", false)
                } else if let Some(g) = self.gun_slot(obs, sit, heading) {
                    (g, "gun number: staying with the gun", false)
                } else if self.era.scouts_lead() && self.role == Billet::Scout && sit.hostile_near_m > 400.0 && !sit.fire_recent && !matches!(task, Some(Task::Halt)) {
                    let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
                    (to_world(lp, heading, V2::new(3.5 * d, side * d)), "scout: leading the squad", false)
                } else {
                    let f = match task {
                        Some(Task::Move { formation, .. }) => *formation,
                        _ => obs.billet.formation,
                    };
                    (to_world(lp, heading, formation_offset(f, k, d)), "keeping place and interval in formation", false)
                }
            }
        };
        let dist = me.pos.dist(slot);
        if dist > 0.6 * d.min(5.0) {
            let pace = if dist > 3.0 * d { Pace::Quick.max_pace(pace_default) } else { pace_default };
            plan.go(slot, pace, 30, why);
            return;
        }
        plan.stay(30, why);
        if settle || sit.fire_recent || sit.hostile_near_m < 500.0 {
            plan.set_posture(30, Posture::Prone);
        }
        if let Some(o) = &order {
            match o.task {
                Task::Defend { facing, .. } => plan.watch = Some(Some((facing, 0.8))),
                Task::SupportByFire { pos, target } => plan.watch = Some(Some((bearing(pos, target), 0.4))),
                _ => {}
            }
        }
        // spread out if bunched
        let bunched = obs
            .belief
            .friends
            .iter()
            .filter(|f| f.who != me.id && f.status != FriendStatus::Down && obs.t - f.at <= 30.0)
            .map(|f| (sit.friend_pos(obs, f.who).unwrap_or(f.pos), f.who))
            .filter(|(p, _)| p.dist(me.pos) < d / 2.0)
            .min_by(|a, b| a.0.dist(me.pos).total_cmp(&b.0.dist(me.pos)));
        if let Some((p, who)) = bunched {
            let mut away = (me.pos - p).norm();
            if away == V2::ZERO {
                away = V2::from_angle(heading + if me.id < who { PI / 2.0 } else { -PI / 2.0 });
            }
            plan.go(me.pos + away * (d / 2.0), Pace::Walk, 31, "spreading out: too close to a comrade");
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn bound(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, since: Time, lp: V2, heading: f64, k: usize) {
        let me = obs.me;
        let t = obs.t;
        let obj = match sit.order.as_ref().map(|o| &o.task) {
            Some(Task::Assault { obj }) => Some(*obj),
            _ => sit.target.as_ref().map(|tg| tg.pos).or(sit.threat),
        };
        let Some(obj) = obj else {
            plan.stay(40, "advance: no direction known, holding");
            return;
        };
        let dist = me.pos.dist(obj);
        match self.team() {
            Team::Base | Team::Scouts => {
                if lp.dist(obj) + self.era.base_displace_m() < dist {
                    let to = lp + (me.pos - lp).norm() * 25.0;
                    plan.go(to, Pace::Rush, 70, "base of fire: displacing forward behind the assault");
                } else if let Some(g) = self.gun_slot(obs, sit, heading).filter(|g| g.dist(me.pos) > 3.0) {
                    plan.go(g, Pace::Quick, 50, "gun number: staying with the gun");
                } else {
                    match obs.map.cover_near(me.pos, obj, 15.0) {
                        Some(c) if c.dist(me.pos) > 1.5 && !sit.under_fire => plan.go(c, Pace::Quick, 50, "base of fire: moving to a covered fire position"),
                        _ => {
                            plan.stay(50, "base of fire: covering the bound");
                            plan.set_posture(50, Posture::Prone);
                        }
                    }
                }
            }
            Team::Manoeuvre | Team::Hq => {
                if dist <= ASSAULT_POSITION_M {
                    plan.stay(70, "fire and movement: at the assault position, waiting for the assault");
                    plan.set_posture(70, Posture::Prone);
                    return;
                }
                let half = (k % 2) as i64;
                let phase = ((t - since) / BOUND_S).floor() as i64;
                if phase.rem_euclid(2) == half {
                    let dest = match self.bound_dest {
                        Some((ph, dst)) if ph == phase => dst,
                        _ => {
                            let dst = me.pos + (obj - me.pos).norm() * BOUND_M.min(dist - ASSAULT_POSITION_M + 5.0);
                            self.bound_dest = Some((phase, dst));
                            dst
                        }
                    };
                    plan.go(dest, Pace::Rush, 70, "fire and movement: my half rushes");
                } else {
                    plan.stay(70, "fire and movement: covering the other half");
                    plan.set_posture(70, Posture::Prone);
                }
            }
        }
    }

    // ------------------------------------------------------------------ personal

    /// Calling for aid, buddy aid (medics: their main job), self-aid.
    pub(crate) fn personal(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        let dt = (t - self.last_t).clamp(0.0, 2.0);
        self.last_t = t;
        if me.bleeding && t - self.last_wounded_call >= 30.0 && can_say(obs) {
            let call = Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Report(Report::Wounded) };
            if plan.say(call) {
                self.last_wounded_call = t;
                plan.note(50, "wounded: calling for aid");
            }
        }
        if me.nerve == NerveState::Broken || me.capacities.weapon_handling() < 0.2 {
            return;
        }
        let medic = self.role == Billet::Medic;
        if obs.billet.is_leader && !medic {
            return; // leaders lead; aid is for the men and the medic
        }
        if !medic && sit.heavy {
            return;
        }
        let radius = if medic { 80.0 } else { 5.0 };
        let limit = if medic { 180.0 } else { 60.0 };
        let mut cands = sit.friends_down.clone();
        if medic {
            for r in &self.reports_in {
                if r.report == Report::Wounded && !cands.iter().any(|c| c.0 == r.from) {
                    cands.push((r.from, r.origin));
                }
            }
        }
        let treated = |who: PersonId, tr: &[(PersonId, f64)]| tr.iter().find(|x| x.0 == who).map_or(0.0, |x| x.1);
        let best = cands
            .iter()
            .filter(|(who, p)| *who != me.id && p.dist(me.pos) <= radius && treated(*who, &self.treated) < limit)
            .min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)).then(a.0.cmp(&b.0)))
            .copied();
        if let Some((who, pos)) = best {
            let prio = if medic { 62 } else { 45 };
            if me.pos.dist(pos) <= 2.0 {
                plan.treat = Some(who);
                plan.stay(prio, if medic { "medic: treating a casualty" } else { "buddy aid: treating a wounded comrade" });
                plan.set_posture(prio, if sit.fire_recent { Posture::Prone } else { Posture::Kneeling });
                match self.treated.iter_mut().find(|x| x.0 == who) {
                    Some(x) => x.1 += dt,
                    None => self.treated.push((who, dt)),
                }
            } else {
                let pace = if sit.fire_recent { Pace::Crawl } else { Pace::Quick };
                plan.go(pos, pace, prio, if medic { "medic: going to a casualty" } else { "buddy aid: going to a wounded comrade" });
            }
            return;
        }
        if me.bleeding && !sit.under_fire && treated(me.id, &self.treated) < 60.0 {
            plan.treat = Some(me.id);
            plan.stay(46, "self-aid: dressing my own wound");
            match self.treated.iter_mut().find(|x| x.0 == me.id) {
                Some(x) => x.1 += dt,
                None => self.treated.push((me.id, dt)),
            }
        }
    }

    // ------------------------------------------------------------------ reflex

    /// Immediate action under fire and the limits set by nerve.
    pub(crate) fn reflex(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let me = obs.me;
        match me.nerve {
            NerveState::Broken => {
                let away = sit.threat_bearing.map_or(me.facing + PI, |b| b + PI);
                let to = obs.map.clamp(me.pos + V2::from_angle(away) * 60.0);
                plan.go(to, Pace::Rush, 100, "broken: running from the threat");
                plan.hold_fire = true;
                return;
            }
            NerveState::Pinned => {
                plan.stay(90, "pinned: staying down");
                plan.set_posture(90, Posture::Prone);
                if let Some(b) = sit.threat_bearing {
                    plan.face = Some(b);
                    plan.watch = Some(Some((b, 0.6)));
                }
                return;
            }
            NerveState::Shaken | NerveState::Steady => {}
        }
        if sit.under_fire {
            if let Some(b) = sit.threat_bearing {
                plan.face = Some(b);
                plan.watch = Some(Some((b, 0.5)));
            }
            let crawling = matches!(plan.motion, Some((Motion::Go(_, Pace::Crawl), p)) if p >= 45);
            if !crawling {
                let cover = sit.threat.and_then(|th| obs.map.cover_near(me.pos, th, 15.0));
                match cover {
                    Some(c) if c.dist(me.pos) > 1.5 && me.nerve == NerveState::Steady => plan.go(c, Pace::Rush, 60, "under fire: rushing to cover"),
                    Some(c) if c.dist(me.pos) > 1.5 => plan.go(c, Pace::Crawl, 60, "shaken: crawling to cover"),
                    _ => plan.stay(60, "under fire: getting down"),
                }
            }
            plan.set_posture(60, Posture::Prone);
        } else if me.nerve == NerveState::Shaken && sit.fire_recent {
            plan.stay(55, "shaken: staying in place, will not advance");
            plan.set_posture(55, Posture::Prone);
        } else if plan.face.is_none() {
            if let Some(tg) = &sit.target {
                plan.face = Some(bearing(me.pos, tg.pos));
            }
        }
    }

    // ------------------------------------------------------------------ weapon

    /// Use of the weapon: target choice, aimed vs area fire, bursts, reload, stoppages, grenades.
    pub(crate) fn weapon(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        let Some(class) = me.weapon else { return };
        if plan.hold_fire || plan.treat.is_some() || me.nerve == NerveState::Broken || me.busy != Busy::Free {
            return;
        }
        if me.aiming.is_none() {
            self.aim = None;
        }
        if me.stoppage {
            plan.weapon.push(Act::ClearStoppage);
            plan.note(65, "stoppage: clearing the weapon");
            return;
        }
        if me.loaded == 0 {
            if me.spare > 0 {
                plan.weapon.push(Act::Reload);
                plan.note(65, "weapon empty: reloading");
            }
            return;
        }
        let task = sit.order.as_ref().map(|o| o.task.clone());
        // hand grenades at close range
        if me.grenades > 0 && t - self.last_grenade >= 8.0 && me.nerve != NerveState::Pinned {
            if let Some(tg) = &sit.target {
                if (8.0..=30.0).contains(&tg.dist) && (tg.visible || tg.firing) && !self.friend_near(obs, tg.pos, 6.0) {
                    plan.grenade = Some(tg.pos);
                    plan.stay(80, "grenade: enemy within 30 m");
                    self.last_grenade = t;
                    return;
                }
            }
        }
        if me.nerve == NerveState::Pinned {
            if let Some(th) = sit.threat {
                let mut rng = rng_for(obs, 1);
                if t - self.last_shot >= 4.0 && rng.chance(0.15) {
                    let rounds = self.era.burst(class, &mut rng).min(me.loaded).max(1);
                    plan.weapon.push(Act::Fire { at: AimPoint::Area(th), rounds });
                    self.last_shot = t;
                    plan.note(91, "pinned: unaimed fire toward the threat");
                }
            }
            return;
        }
        let moving = matches!(plan.motion, Some((Motion::Go(to, p), _)) if p != Pace::Crawl && to.dist(me.pos) > 1.0);
        if moving && !self.assault_fire {
            return;
        }
        let defending = matches!(task, Some(Task::Defend { .. } | Task::SupportByFire { .. }));
        let max_r = self.era.max_range_m(class);
        let open_r = self.era.open_range_m(class, defending);
        let perm = self.fire_perm.unwrap_or(sit.order.as_ref().is_none_or(|o| o.fire_at_will));
        let support_point = match task {
            Some(Task::SupportByFire { target, .. } | Task::Suppress { target }) => Some(target),
            _ => None,
        };
        if let Some(tg) = &sit.target {
            let lifted = self.shifted && support_point.is_some_and(|p| p.dist(tg.pos) <= 60.0);
            let self_defence = (sit.under_fire || (sit.last_fire_age < 10.0 && tg.firing)) && tg.dist <= max_r;
            let allowed = self_defence || (perm && (tg.dist <= open_r || (tg.firing && tg.dist <= max_r)));
            if allowed && !lifted && !self.friend_in_line(obs, tg.pos) {
                if moving {
                    if tg.dist <= 60.0 && t - self.last_shot >= self.era.fire_interval_s(class, true) {
                        let mut rng = rng_for(obs, 2);
                        let rounds = self.era.burst(class, &mut rng).min(me.loaded).max(1);
                        plan.weapon.push(Act::Fire { at: AimPoint::Contact(tg.key), rounds });
                        self.last_shot = t;
                        plan.note(76, "assault fire on the move");
                    }
                    return;
                }
                self.shoot(obs, AimPoint::Contact(tg.key), tg.pos, true, class, plan);
                return;
            }
        }
        if moving {
            return;
        }
        let visible = sit.target.as_ref().is_some_and(|tg| tg.visible);
        if (me.loaded as f64) < 0.3 * me.capacity as f64 && me.spare > 0 && !visible {
            plan.weapon.push(Act::Reload);
            plan.note(35, "lull: topping up the magazine");
            return;
        }
        if perm {
            if let Some(p) = self.area_target(obs, sit) {
                if p.dist(me.pos) <= max_r && !self.friend_in_line(obs, p) {
                    self.shoot(obs, AimPoint::Area(p), p, false, class, plan);
                }
            }
        }
    }

    fn area_target(&self, obs: &Observation, sit: &Sit) -> Option<V2> {
        let me = obs.me;
        let order = sit.order.as_ref()?;
        let point = match order.task {
            Task::SupportByFire { target, .. } | Task::Suppress { target } => target,
            Task::Assault { obj } if matches!(self.mode, Mode::Bounding { .. }) && matches!(self.team(), Team::Base | Team::Scouts) => obj,
            _ => return None,
        };
        if self.shifted {
            return Some(point + (point - me.pos).norm() * 100.0);
        }
        let heard = obs
            .belief
            .hostiles(me.side)
            .filter(|c| !c.visible && c.pos.dist(point) <= 100.0)
            .max_by(|a, b| a.last_fired.total_cmp(&b.last_fired).then(b.key.0.cmp(&a.key.0)))
            .map(|c| c.pos);
        Some(heard.unwrap_or(point))
    }

    #[allow(clippy::too_many_arguments)]
    fn shoot(&mut self, obs: &Observation, at: AimPoint, pos: V2, aimed: bool, class: WeaponClass, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        let dist = me.pos.dist(pos);
        let need = if aimed {
            match class {
                WeaponClass::Rifle | WeaponClass::Carbine => {
                    if dist > 300.0 {
                        2.0
                    } else if dist > 100.0 {
                        1.5
                    } else {
                        0.5
                    }
                }
                WeaponClass::Lmg | WeaponClass::Gpmg => {
                    if dist > 100.0 {
                        0.5
                    } else {
                        0.0
                    }
                }
                _ => 0.0,
            }
        } else {
            0.0
        };
        if me.aiming == Some(at) {
            if self.aim.map(|a| a.0) != Some(at) {
                self.aim = Some((at, t));
            }
        } else {
            self.aim = None;
        }
        if need > 0.0 && me.aiming != Some(at) {
            plan.weapon.push(Act::Aim(at));
            self.aim = Some((at, t));
            plan.note(36, "aiming at the most dangerous contact");
            return;
        }
        if t - self.last_shot < self.era.fire_interval_s(class, !aimed) {
            plan.note(35, "ammunition discipline: waiting for the next shot");
            return;
        }
        let aimed_for = self.aim.map_or(0.0, |(_, s)| t - s);
        if need > 0.0 && aimed_for + 1e-9 < need {
            plan.note(36, "aiming: holding for an aimed shot");
            return;
        }
        let mut rng = rng_for(obs, 3);
        let rounds = self.era.burst(class, &mut rng).min(me.loaded).max(1);
        plan.weapon.push(Act::Fire { at, rounds });
        self.last_shot = t;
        plan.note(
            37,
            match (aimed, rounds > 1) {
                (true, false) => "aimed fire at a contact",
                (true, true) => "burst at a contact",
                (false, _) => "suppressive area fire",
            },
        );
    }

    fn friend_in_line(&self, obs: &Observation, p: V2) -> bool {
        let me = obs.me;
        let dist = me.pos.dist(p);
        let dir = (p - me.pos).norm();
        obs.belief.friends.iter().filter(|f| f.who != me.id && obs.t - f.at <= 60.0).any(|f| {
            let rel = f.pos - me.pos;
            let along = rel.dot(dir);
            (along > 2.0 && along < dist + 5.0 && rel.cross(dir).abs() < 3.0) || f.pos.dist(p) < 5.0
        })
    }

    fn friend_near(&self, obs: &Observation, p: V2, r: f64) -> bool {
        obs.belief.friends.iter().any(|f| f.who != obs.me.id && f.status != FriendStatus::Down && f.pos.dist(p) < r)
    }

    // ------------------------------------------------------------------ resolution

    /// Resolve the plan into acts, applying nerve and body limits.
    pub(crate) fn finish(&mut self, obs: &Observation, sit: &Sit, mut plan: Plan) -> Vec<Act> {
        let me = obs.me;
        let mut acts = Vec::new();
        let mut motion = plan.motion;
        match me.nerve {
            NerveState::Pinned => {
                let keep = matches!(motion, Some((Motion::Go(_, Pace::Crawl), p)) if p >= 95) || matches!(motion, Some((_, p)) if p >= 100);
                if !keep {
                    motion = Some((Motion::Stay, 90));
                }
            }
            NerveState::Shaken => {
                if let Some((Motion::Go(to, _), p)) = motion {
                    let danger = sit.threat.or_else(|| match sit.order.as_ref().map(|o| &o.task) {
                        Some(Task::Assault { obj }) => Some(*obj),
                        _ => None,
                    });
                    if p < 95 && danger.is_some_and(|th| to.dist(th) < me.pos.dist(th) - 1.0) {
                        motion = Some((Motion::Stay, p));
                        plan.note(p, "shaken: refusing to advance");
                    }
                }
            }
            _ => {}
        }
        if plan.treat.is_some() || plan.grenade.is_some() {
            motion = Some((Motion::Stay, 200));
        }
        let can_move = matches!(me.busy, Busy::Free | Busy::Speaking { .. } | Busy::Reloading { .. });
        let mut posture = plan.posture;
        if let Some((Motion::Go(to, pace), mp)) = motion {
            if to.dist(me.pos) > 1.0 {
                if pace == Pace::Crawl {
                    posture = Some((Posture::Prone, 255));
                } else if posture.is_none_or(|(_, pp)| mp >= pp) {
                    posture = Some((Posture::Standing, mp));
                } else {
                    motion = Some((Motion::Stay, mp));
                }
            }
        }
        if let Some((p, _)) = posture {
            if p != me.posture && !matches!(me.busy, Busy::ChangingPosture { .. }) {
                acts.push(Act::Posture(p));
            }
        }
        let mut moving = false;
        match motion {
            Some((Motion::Go(to, pace), _)) if to.dist(me.pos) > 1.0 => {
                if can_move {
                    let to = obs.map.clamp(to);
                    moving = true;
                    if me.moving_to.is_none_or(|m| m.dist(to) > 1.5) || me.pace != pace {
                        acts.push(Act::Move { to, pace });
                    }
                }
            }
            Some(_) => {
                if me.moving_to.is_some() {
                    acts.push(Act::Stop);
                }
            }
            None => {}
        }
        if !moving {
            if let Some(b) = plan.face {
                if angle_diff(b, me.facing).abs() > 0.35 {
                    acts.push(Act::Face(b));
                }
            }
        }
        if let Some(w) = plan.watch {
            let changed = match (self.last_watch, w) {
                (Some(Some((b0, h0))), Some((b1, h1))) => angle_diff(b0, b1).abs() > 0.2 || (h0 - h1).abs() > 0.1,
                (Some(None), None) => false,
                _ => true,
            };
            if changed {
                acts.push(Act::Watch(w));
                self.last_watch = Some(w);
            }
        }
        if me.busy == Busy::Free {
            if let Some(at) = plan.grenade {
                acts.push(Act::ThrowGrenade { at });
            } else if let Some(who) = plan.treat {
                acts.push(Act::Treat(who));
            } else if !plan.hold_fire {
                acts.extend(plan.weapon);
            }
        }
        if let Some(s) = plan.say {
            if can_say(obs) {
                acts.push(s);
            }
        }
        acts
    }
}

trait PaceExt {
    fn max_pace(self, o: Pace) -> Pace;
}
impl PaceExt for Pace {
    fn max_pace(self, o: Pace) -> Pace {
        let r = |p: Pace| match p {
            Pace::Crawl => 0,
            Pace::Walk => 1,
            Pace::Quick => 2,
            Pace::Rush => 3,
        };
        if r(o) > r(self) { o } else { self }
    }
}
