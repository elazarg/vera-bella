//! Squad and team leader drills (FM 7-10 1944; H.Dv. 130/2a), run as a small state machine
//! on top of the individual layer: the leader moves himself, shouts drill commands to his
//! unit, and reports to his superior. The men execute the commands in their own layer.
use std::collections::VecDeque;

use rb_core::belief::FriendStatus;
use rb_core::c2::{Addressee, Channel, Command, Content, FireRate, Order, Report, Task};
use rb_core::control::{Act, Observation};
use rb_core::org::Formation;
use rb_core::person::{NerveState, Pace, Posture};
use rb_core::{MsgId, PersonId, Time, UnitId, V2};

use crate::individual::{Individual, Sit, ASSAULT_POSITION_M, BOUND_M, BOUND_S, CLOSE_RANGE_M};
use crate::util::*;
use crate::DoctrineParams;
use std::sync::Arc;

/// A leader in fire and movement does not rush while the middle of his riflemen is more than
/// this behind him, m (grade D: two rushes, BOUND_M 18 m each).
const LEAD_GAP_M: f64 = 36.0;
/// Least time between two smoke grenades from one leader, s.
const SMOKE_INTERVAL_S: f64 = 45.0;
/// Longest the squad leader waits on the move for his men to close up before going on, s
/// (grade D, estimate: a formation change at the walk takes 20-60 s on the training field).
const LAG_WAIT_S: f64 = 45.0;
/// The leader regulates his pace for his men only while they take up a newly signalled
/// formation, s (grade D; on a steady march they keep their places by themselves).
const DEPLOY_S: f64 = 90.0;
/// A leader among pinned men repeats "Advance!" at most this often, s (grade D: once the
/// ~7.5 s shout has been heard and had time to work).
const RALLY_REPEAT_S: f64 = 20.0;
/// Before the final assault the leader waits until half his able men are within
/// ASSEMBLE_SLACK_M beyond the assault position distance of the objective, at most
/// ASSEMBLE_MAX_S (grade D).
const ASSEMBLE_SLACK_M: f64 = 10.0;
const ASSEMBLE_MAX_S: f64 = 90.0;
/// The assault leader signals "shift fire" this close to the objective, m (`assault`, Final
/// phase): at the lip of a trench, the entry grenades thrown (grade D).
const SHIFT_AT_M: f64 = 12.0;
/// While bounding the leader repeats "Advance!" at most this often, s (grade D).
const ADVANCE_REPEAT_S: f64 = 60.0;
/// The base of fire's target is designated again when its bearing has changed by more than
/// this, rad (~15 degrees; grade D).
const DESIGNATE_CHANGE_RAD: f64 = 0.26;
/// "Checked" (docs/31 §8): a squad in fire and movement judges each cycle of rushes (both
/// halves once, 2 x BOUND_S) by what its leader perceives: the ground the squad gained (the
/// median of his own and his riflemen's distances to the objective, as he places them), the
/// men he knows were hit in it and the men he sees pinned. A cycle under fire that cost a man,
/// or gained less than CHECK_GAIN_M with half the squad pinned (fire it cannot get through),
/// has failed; CHECK_CYCLES failed cycles in a row and the squad is checked: down, it
/// fights from where it is, and its leader reports "unable" up. It goes on only when something
/// has changed: its superior's "Advance!" after the check (his answer: fire shifted onto what
/// holds it, `PlatoonLeaderPlan::on_unable`), or no fire on him for the 30 s of `fire_recent`
/// (the enemy's fire slackened). Sources for the triggers: docs/42 §6 (HERO 1988, Clark 1954:
/// no loss threshold; close fire that cannot be suppressed or passed, leaders, neighbours,
/// flank); FM 7-10 (1944) and FM 21-100 (1941): a squad that cannot advance by fire and
/// movement builds up its fire and reports, the platoon leader supports it with the fire of the
/// other squads and manoeuvres them; H.Dv. 130/2a: the Gruppe that cannot get forward takes up
/// the fire fight for fire superiority before the next bound (grade C for the rule, wording not
/// checked on the page; the numbers grade D: a third of a rush, two cycles).
const CHECK_GAIN_M: f64 = 6.0;
const CHECK_CYCLES: u32 = 2;
/// Fire superiority won after a check (docs/31 §9.2): the general rule of fire and movement
/// (FM 7-10, 1944, and FM 21-100, 1941: the squad that has gained fire superiority over the
/// resistance holding it advances on it by rushes, the base of fire keeping it down, grenades at
/// the last; H.Dv. 130/2a: the Gruppe that has won the fire fight goes forward by bounds;
/// grade C for the rule) applied to the one position that holds a checked section: the
/// nearest enemy the leader places within HOLDER_M, silent (by his belief: not seen or heard
/// firing) for SILENT_S while no man of his has been hit, after at least FIGHT_S of the fire
/// fight. The section goes on at that position alone (a new assault order to its own men, by
/// voice), and on to its objective again once it has it. Numbers grade D: HOLDER_M the reach
/// of two or three cycles of rushes (BOUND_M x 2 a cycle) from a check that comes short of the
/// assault position; SILENT_S the 30 s of `fire_recent` (the same reading of "the fire on him
/// has stopped"); FIGHT_S a minute of fire.
const HOLDER_M: f64 = 200.0;
const SILENT_S: f64 = 30.0;
const FIGHT_S: f64 = 60.0;
/// A position already gone on at (within this, m) is not gone on at again.
const WENT_ON_SAME_M: f64 = 20.0;
/// The position he went on at is the objective itself when within this of it, m.
const HOLDER_AT_OBJ_M: f64 = 30.0;
/// Fired on while the objective or the enemy is within this, an assaulting squad goes in at once
/// instead of going to ground for a fire fight (docs/31 §12.3, `I8_RUSH`; docs/42 §32), m.
/// 100 yd: the near edge of the night attack's deployment, from which it assaults "when
/// resistance is encountered" (FM 7-10, 1944, pars. 38-39, A for the text; grade C for its use
/// as the distance of an immediate assault by day or night: no source gives one; ledger queued).
pub(crate) const RUSH_M: f64 = 91.0;
/// He consolidates on a position he took on the way this long before going on, s (grade D).
const TAKEN_PAUSE_S: f64 = 30.0;
/// Error radius a leader gives a contact report he can place by bearing only ("fire from over
/// there"), m: three quarters of the 200 m at which the point is put (grade D).
const UNPLACED_REPORT_ERR_M: f64 = 150.0;
/// A leader changes the rate he has ordered at most this often, s (grade T: one short command
/// heard and acted on before the next; it keeps a flickering contact from making him shout
/// "slow", "rapid" every step).
const RATE_HOLD_S: f64 = 15.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Order held, trigger not yet met (or no order).
    Waiting,
    /// Leading the formation to a point.
    Moving,
    /// Halted after contact, returning fire.
    Contact,
    /// Assault: approach march before contact.
    Approach,
    /// Assault: fire and movement by halves, base of fire up.
    Bounding,
    /// Assault: grenades and the rush onto the objective.
    Final,
    /// Assault: checked short of the assault position (CHECK_GAIN_M): down, firing, the
    /// advance stopped until something changes.
    Checked,
    /// On the objective, clearing the linear work it lies on (trench, hedgerow bank) by bounds.
    Clearing,
    /// On the objective.
    Consolidate,
    /// Moving to a position to defend or support from.
    Occupy,
    /// In position (defend, support by fire, suppress).
    Holding,
    /// Task complete; holding.
    Done,
}

/// A fresh status update can wait briefly while the leader attends to a
/// competing cue. Count from preparation, even if the voice was busy (grade D).
const STATUS_WAIT_S: Time = 1.0;

struct PendingReport {
    report: Report,
    queued: Time,
    retry: bool,
}

impl PendingReport {
    fn ready(&self, t: Time, focused: bool) -> bool {
        // A refused transmission already passed this check. Retrying it
        // should never start another second of waiting.
        !focused || self.retry || t + 1e-9 >= self.queued + STATUS_WAIT_S
            || !matches!(self.report, Report::InPosition | Report::Complete | Report::Casualties { .. })
    }
}

/// The squad / team leader layer.
pub struct SquadLeaderDrill {
    doc: Arc<DoctrineParams>,
    order_id: Option<u64>,
    pub(crate) phase: Phase,
    since: Time,
    relayed: bool,
    /// The order in force is a support-by-fire order, and the new one moves a base of fire
    /// that already held one (`displacing`): briefed even under fire.
    supporting: bool,
    displacing: bool,
    shouts: VecDeque<Command>,
    pending: Vec<PendingReport>,
    /// The unit he has reported taking command of (a successor's `Report::Command`).
    announced: Option<UnitId>,
    contact_reacted: bool,
    inpos_sent: bool,
    complete_sent: bool,
    last_pinned_report: Time,
    last_cas: (u32, u32),
    last_cas_t: Time,
    last_advance: Time,
    last_rally: Time,
    last_designated: Option<f64>,
    last_assign: Time,
    bound_dest: Option<(i64, V2)>,
    wait_since: Option<Time>,
    superior_advance: bool,
    last_smoke: Time,
    /// Fire opened under a hold-fire order.
    opened_fire: bool,
    /// When the unit was last ordered to fall back.
    fallback_at: Time,
    /// Casualties already screened with smoke.
    smoked_for: Vec<PersonId>,
    /// A whistle signal to blow (the clearing party calls the base of fire's shift).
    whistle: Option<u8>,
    /// "Shift fire" called for this order.
    shift_called: bool,
    /// Since when the clearing frame has been lost.
    clear_lost: Option<Time>,
    /// When the briefing on the order in force was started (while it is being given, an
    /// urgent command may cut it short).
    brief_at: Option<Time>,
    /// The last move order's destination and formation, the movement signals still to give
    /// (arm signal, then the word), and a halt signalled from above.
    last_move: Option<(V2, Formation)>,
    signals: VecDeque<Command>,
    halted: bool,
    halt_held: bool,
    /// Waiting for the squad to close up since; not waiting again before.
    lag_wait: Option<Time>,
    lag_skip_until: Time,
    /// A change of formation signalled: the men are moving to their new places until then.
    deploy_until: Time,
    /// "Checked" (CHECK_GAIN_M): the cycle of rushes being judged (index, the squad's distance
    /// to the objective and the men known hit at its start, under fire in it), failed cycles in
    /// a row, when the squad was last checked, and when the superior last said "Advance!".
    rush: Option<(i64, f64, u32, bool)>,
    failed_cycles: u32,
    pub(crate) checked_at: Option<Time>,
    /// Fired on within rushing distance while assaulting: the squad goes in at once
    /// (docs/31 §12.3, `I8_RUSH`).
    rush_in: bool,
    rush_close: bool,
    sup_advance_at: Time,
    /// Going on at the one position that holds the checked section (HOLDER_M): the positions
    /// gone on at, the order to resume once it is taken (the order in force before), orders of
    /// his own given, and the men known hit and when that count last grew.
    went_on: Vec<V2>,
    resume: Option<Order>,
    own_seq: u32,
    urgent_relay: bool,
    hits_seen: (u32, Time),
    /// The fire order's rate he last gave, and when (docs/31 §11, `I7_FIRE_RATE`); a man of his
    /// has called for ammunition (he conserves).
    rate_given: Option<(FireRate, Time)>,
    /// The sight he last ordered for collective fire (m, 0 the battle sight) and when (docs/31
    /// §13, `I9_SIGHT` / `I9_OPEN_RANGE`).
    sight_given: Option<(f64, Time)>,
    ammo_called: bool,
    /// Rapid fire has been kept up for `rapid_s` in this need (slow until it passes).
    rapid_spent: bool,
    /// Since when the need for rapid fire has been absent (docs/31 §13.1): a new period of rapid
    /// fire only after `rapid_s` without it.
    rate_calm_since: Option<Time>,
    /// The word to redistribute ammunition is to be given (on reaching Consolidate, when his
    /// army has a `[doctrine.<id>.supply]` table), and how many he has given.
    redistribute_due: bool,
    redistributed: u32,
}

impl SquadLeaderDrill {
    /// The section's state for the replay: "checked" while it is (`Phase::Checked`).
    pub fn state(&self) -> Option<&'static str> { matches!(self.phase, Phase::Checked).then_some("checked") }

    pub fn new(doc: Arc<DoctrineParams>) -> SquadLeaderDrill {
        SquadLeaderDrill {
            doc,
            order_id: None,
            phase: Phase::Waiting,
            since: 0.0,
            relayed: false,
            supporting: false,
            displacing: false,
            shouts: VecDeque::new(),
            pending: Vec::new(),
            announced: None,
            contact_reacted: false,
            inpos_sent: false,
            complete_sent: false,
            last_pinned_report: -1e9,
            last_cas: (0, 0),
            last_cas_t: -1e9,
            last_advance: -1e9,
            last_rally: -1e9,
            last_designated: None,
            last_assign: -1e9,
            bound_dest: None,
            wait_since: None,
            superior_advance: false,
            last_smoke: -1e9,
            opened_fire: false,
            fallback_at: -1e9,
            smoked_for: Vec::new(),
            whistle: None,
            shift_called: false,
            clear_lost: None,
            brief_at: None,
            last_move: None,
            signals: VecDeque::new(),
            halted: false,
            halt_held: false,
            lag_wait: None,
            lag_skip_until: f64::NEG_INFINITY,
            deploy_until: f64::NEG_INFINITY,
            rush: None,
            failed_cycles: 0,
            checked_at: None,
            rush_in: false,
            rush_close: false,
            sup_advance_at: f64::NEG_INFINITY,
            went_on: Vec::new(),
            resume: None,
            own_seq: 0,
            urgent_relay: false,
            hits_seen: (0, f64::NEG_INFINITY),
            rate_given: None,
            sight_given: None,
            ammo_called: false,
            rapid_spent: false,
            rate_calm_since: None,
            redistribute_due: false,
            redistributed: 0,
        }
    }

    /// Acts the kernel refused: a report or the order briefing that did not go out is said
    /// again; a drill command is shouted again; a smoke grenade out of range is retried soon.
    pub(crate) fn on_refused(&mut self, obs: &Observation) {
        let t = obs.t;
        for (act, why) in &obs.me.refused {
            match act {
                Act::Say { content: Content::Report(r), .. } => self.queue_report(r.clone(), t, true),
                Act::Say { content: Content::Order(_), to: Addressee::Unit(_), .. } => {
                    self.relayed = false;
                    self.brief_at = None;
                }
                Act::Say { content: Content::Command(c), .. } if !self.shouts.contains(c) => self.shouts.push_front(*c),
                Act::ThrowSmoke { .. } if *why != "no smoke grenades" => self.last_smoke = t - SMOKE_INTERVAL_S + 3.0,
                _ => {}
            }
        }
    }

    pub fn phase(&self) -> Phase { self.phase }

    fn set_phase(&mut self, p: Phase, t: Time) {
        // On the objective the leader reorganises his men: "redistribute ammunition" (FM 7-10
        // 1949 ¶48, A for the practice; docs/53 §6 item 4). Given only where the army has the
        // ammunition rules (`[doctrine.<id>.supply]`), which alone read it.
        if p == Phase::Consolidate && self.phase != Phase::Consolidate && self.doc.supply.is_some() {
            self.redistribute_due = true;
        }
        self.phase = p;
        self.since = t;
    }

    /// The fire order's rate (docs/31 §11; docs/42 §31): decided from what he believes, given
    /// by voice when it changes (`Command::FireRate`), kept by himself. Rapid while his men rush
    /// forward under his order (fire and movement: the half that is down covers the half that
    /// moves), while the element his squad supports by fire is closing on its target (friends
    /// he sees, not his own, nearer the target than the base's stand-off), or to meet an enemy he
    /// believes within `rapid_m`; slow in any other fire fight. Having heard a man of his call
    /// for ammunition, he orders rapid fire only to meet an enemy within `rapid_m`. Nothing
    /// before the squad's first fire (holding fire to a range is the opening range's).
    fn fire_order(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, task: Option<&Task>) {
        if !on(&I7_FIRE_RATE) { return }
        let me = obs.me;
        let t = obs.t;
        let members = &obs.billet.unit_members;
        for r in obs.inbox {
            if let Content::Report(Report::Ammo { .. }) = r.understood {
                if r.msg.sender_side == me.side && r.msg.sender != me.id && members.contains(&r.msg.sender) { self.ammo_called = true; }
            }
        }
        let fighting = sit.fire_recent || self.opened_fire || ind.fire_rate.is_some() || sit.target.as_ref().is_some_and(|tg| tg.visible);
        let in_fight = matches!(self.phase, Phase::Contact | Phase::Bounding | Phase::Checked | Phase::Holding | Phase::Consolidate | Phase::Clearing);
        if !fighting || !in_fight || members.len() < 2 { return }
        let fo = &self.doc.fire_order;
        let assault_near = sit.hostile_near_m <= fo.rapid_m;
        let rushing = self.phase == Phase::Bounding;
        let covering = match task {
            Some(Task::SupportByFire { pos, target }) => {
                let stand_off = pos.dist(*target).min(self.doc.support_standoff_m);
                sit.saw_friends.iter().any(|(w, p)| !members.contains(w) && p.dist(*target) < stand_off && p.dist(*target) < me.pos.dist(*target))
            }
            _ => false,
        };
        let need = assault_near || (!self.ammo_called && (rushing || covering));
        // rapid for `rapid_s` at most (FM 7-10, 1944: the final protective line at the rapid rate
        // for two minutes, then 60 a minute), then slow until the need has passed
        // The rapid rate is spent for two minutes at a time (the final protective line's "for two
        // minutes and then 60 rounds per minute until ordered to cease fire", FM 7-10 1944); a
        // need that comes and goes about `rapid_m` does not renew it: only `rapid_s` without the
        // need does (docs/31 §13.1: at Singling a squad leader called rapid and slow by turns
        // every 15 s for three minutes).
        if need { self.rate_calm_since = None; } else if self.rate_calm_since.is_none() { self.rate_calm_since = Some(t); }
        if !need && self.rate_calm_since.is_some_and(|c| t - c >= fo.rapid_s) { self.rapid_spent = false; }
        if need && self.rate_given.is_some_and(|(r, at)| r == FireRate::Rapid && t - at >= fo.rapid_s) { self.rapid_spent = true; }
        let want = if need && !self.rapid_spent { FireRate::Rapid } else { FireRate::Slow };
        if self.rate_given.is_some_and(|(r, at)| r == want || t - at < RATE_HOLD_S) { return }
        self.rate_given = Some((want, t));
        ind.fire_rate = Some((want, t));
        self.shout(Command::FireRate(want));
    }

    /// The range element of the fire order (docs/31 §13; docs/42 §29): beyond the individual-fire
    /// range of his doctrine, fire is collective; he judges the range of the enemy he sees (with
    /// a leader's error, `LEADER_RANGE_LOGSD`), sets it on the graduation and orders it
    /// (`Command::Sight`, by voice), and orders a new one when the range he judges is
    /// `SIGHT_REORDER_M` from the one in force (Schv 1909 §§147-150; MR 1909 ¶¶281-283; IDR 1911
    /// ¶249). When the enemy comes within the individual range he orders the battle sight once
    /// (GLEAVES 1909: "Chief of Platoon orders 'Battle Sight'"), and against horsemen no new
    /// setting at all inside `no_reset_mounted_m` (Schv 1909 §152). Never while his order holds
    /// the squad's fire. Nothing where the doctrine states no individual range.
    fn sight_order(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual) {
        if !(on(&I9_SIGHT) || on(&I9_OPEN_RANGE)) { return }
        use crate::fire_order as fo;
        let ind_max = self.doc.fire_order.individual_fire_max_m;
        if ind_max <= 0.0 || obs.billet.unit_members.len() < 2 { return }
        let t = obs.t;
        let Some(tg) = sit.target.as_ref().filter(|tg| tg.visible) else { return };
        let holding = !sit.order.as_ref().is_none_or(|o| o.fire_at_will) && !self.opened_fire;
        if holding || tg.dist > self.doc.max_range_m(rb_core::data::WeaponClass::Rifle) { return }
        if self.sight_given.is_some_and(|(_, at)| t - at < RATE_HOLD_S) { return }
        let mounted = obs.belief.contact(tg.key).is_some_and(|c| c.mounted);
        let cur = self.sight_given.map(|(m, _)| m);
        if mounted && cur.is_some() && tg.dist <= self.doc.fire_order.no_reset_mounted_m { return }
        let want = if tg.dist <= ind_max {
            // released to individual fire: the battle sight, once, after a collective setting
            if cur.is_none_or(|m| m <= 0.0) { return }
            0.0
        } else {
            let mut rng = rng_for(obs, 914);
            let m = fo::graduate(tg.dist * rng.gauss(0.0, fo::LEADER_RANGE_LOGSD).exp());
            if cur.is_some_and(|c| c > 0.0 && (m - c).abs() < fo::SIGHT_REORDER_M) { return }
            m
        };
        self.sight_given = Some((want, t));
        ind.sight_order = Some((want, t, false));
        self.shout(Command::Sight(want as u32));
    }

    fn report(&mut self, r: Report, t: Time) {
        self.queue_report(r, t, false);
    }

    fn queue_report(&mut self, report: Report, queued: Time, retry: bool) {
        self.pending.retain(|p| std::mem::discriminant(&p.report) != std::mem::discriminant(&report));
        self.pending.push(PendingReport { report, queued, retry });
    }

    fn shout(&mut self, c: Command) {
        if !self.shouts.contains(&c) {
            self.shouts.push_back(c);
        }
    }

    pub(crate) fn step(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan) {
        // A successor's first report to his superior: "I have command" (FM 7-10, 1944; grade C).
        // A superior out of sight of the unit learns of the succession only from it (docs/01 P3).
        if obs.billet.is_leader && obs.billet.unit_members.first() != Some(&obs.me.id) && self.announced != Some(obs.billet.unit) {
            self.announced = Some(obs.billet.unit);
            self.pending.insert(0, PendingReport { report: Report::Command { unit: obs.billet.unit }, queued: obs.t, retry: false });
        }
        let me = obs.me;
        let t = obs.t;
        let order = sit.order.clone();

        if order.as_ref().map(|o| o.id) != self.order_id {
            self.order_id = order.as_ref().map(|o| o.id);
            self.set_phase(Phase::Waiting, t);
            self.relayed = false;
            self.contact_reacted = false;
            self.inpos_sent = false;
            self.complete_sent = false;
            self.bound_dest = None;
            self.wait_since = None;
            self.superior_advance = false;
            self.opened_fire = false;
            self.shift_called = false;
            self.clear_lost = None;
            self.whistle = None;
            self.halted = false;
            self.rush = None;
            self.failed_cycles = 0;
            self.checked_at = None;
            self.rush_in = false;
            self.rush_close = false;
            // a new order from above ends going on at positions on the way (docs/31 §9.2)
            if order.as_ref().is_none_or(|o| o.issuer != me.id) {
                self.resume = None;
                self.went_on.clear();
                self.urgent_relay = false;
            }
            // A change of formation, a halt or the resumption of the same movement is passed by
            // arm signal and word of command, not by a new briefing (FM 21-100, 1941, and FM 22-5:
            // arm-and-hand signals for the squad formations, "halt", "forward"; H.Dv. 130/2a:
            // Zeichen and Zuruf; grade C). The men keep the order they hold.
            let sig = self.movement_signals(order.as_ref().map(|o| &o.task));
            if !sig.is_empty() {
                self.relayed = true;
                self.signals.extend(sig);
            }
            if let Some(Task::Move { to, formation, .. }) = order.as_ref().map(|o| &o.task) {
                self.last_move = Some((*to, *formation));
            }
            self.halt_held = matches!(order.as_ref().map(|o| &o.task), Some(Task::Halt));
            // A base of fire ordered to a new position (the platoon's `displace_base`): the
            // leader gives his men the new position and target at once, under fire too, as he
            // would a fire command (FM 7-10, 1944: the squad leader moves his squad forward by
            // bounds; the fire order is short, "position, target"; grade C). Held back until
            // the fire stopped, as a full briefing is, it never reached them: at Omaha the
            // flanking MG 42 kept the beach under fire, and the leader went up alone.
            self.displacing = self.supporting && matches!(order.as_ref().map(|o| &o.task), Some(Task::SupportByFire { .. }));
        }
        let task = order.as_ref().map(|o| o.task.clone());
        self.supporting = matches!(task, Some(Task::SupportByFire { .. }));

        // commands from the superior (voice, runner, whistle) passed on to the unit
        for &(from, c) in &ind.cmds_in {
            let from_sup = Some(from) == obs.billet.superior || obs.billet.superior.is_none();
            match c {
                Command::ShiftFire | Command::CeaseFire | Command::OpenFire => {
                    if matches!(task, Some(Task::SupportByFire { .. } | Task::Suppress { .. } | Task::Defend { .. })) {
                        self.shout(c);
                    }
                }
                Command::Advance if from_sup => {
                    self.superior_advance = true;
                    self.sup_advance_at = t;
                }
                // movement signals from the platoon leader, passed on to the squad
                Command::Formation(_) | Command::Halt | Command::Forward if from_sup => {
                    self.halted = c == Command::Halt;
                    if let (Command::Formation(f), Some(m)) = (c, self.last_move.as_mut()) {
                        m.1 = f;
                    }
                    self.signals.push_back(c);
                }
                Command::FallBack if from_sup => {
                    self.shout(Command::FallBack);
                    self.fallback_at = t;
                }
                _ => {}
            }
        }

        self.bookkeeping(obs, sit);
        self.react_to_contact(obs, sit);
        self.fire_order(obs, sit, ind, task.as_ref());
        self.sight_order(obs, sit, ind);

        match order {
            None => {
                plan.stay(30, "no orders: holding with the squad");
                if sit.fire_recent || sit.hostile_near_m < 500.0 {
                    plan.set_posture(30, Posture::Prone);
                }
            }
            Some(o) => {
                let active = trigger_met(&o, obs, &ind.codes) || self.superior_advance;
                if self.phase == Phase::Waiting && !active {
                    plan.stay(30, "order held: waiting for the signal");
                    if sit.fire_recent || sit.hostile_near_m < 600.0 {
                        plan.set_posture(30, Posture::Prone);
                    }
                } else {
                    self.run_task(obs, sit, ind, plan, &o);
                }
                if !self.relayed && (!sit.fire_recent || self.displacing || self.urgent_relay) && obs.billet.unit_members.len() > 1 && can_say(obs) && self.shouts.is_empty() {
                    let mut relay = o.clone();
                    relay.to = obs.billet.unit;
                    // raise the voice if some of the men are beyond normal speech
                    let far = obs.billet.unit_members.iter().filter(|&&m| m != me.id).filter_map(|&m| sit.friend_pos(obs, m)).any(|p| p.dist(me.pos) > sit.reach.0);
                    let act = Act::Say { channel: Channel::Voice { shout: far }, to: Addressee::Unit(obs.billet.unit), content: Content::Order(relay) };
                    if plan.say(act) {
                        self.relayed = true;
                        self.urgent_relay = false;
                        self.brief_at = Some(t);
                        plan.note(39, "briefing the squad on the order");
                    }
                }
            }
        }

        self.smoke(obs, sit, plan);

        // "Get down!" / "Fall back!" cut a briefing in progress short: the men get what was
        // said so far, and the briefing is given again once the fire has stopped
        let briefing = self.brief_at.is_some_and(|b| me.speaking_until.is_some_and(|s| s - b <= 10.0));
        if briefing && matches!(self.shouts.front(), Some(Command::GetDown | Command::FallBack)) {
            if let Some(c) = self.shouts.pop_front() {
                plan.cut_in(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Command(c) });
                plan.note(43, "breaking off the briefing: urgent drill command");
                self.relayed = false;
                self.brief_at = None;
            }
        }
        // movement signals: the arm signal (no utterance), the word of command after it
        if let Some(c) = self.signals.pop_front() {
            if !plan.say(Act::Say { channel: Channel::HandSignal, to: Addressee::Unit(obs.billet.unit), content: Content::Command(c) }) {
                self.signals.push_front(c);
            } else {
                plan.note(41, "arm signal to the squad");
                if matches!(c, Command::Formation(_) | Command::Forward) {
                    self.deploy_until = t + DEPLOY_S;
                }
                if !sit.fire_recent {
                    self.shout(c);
                }
            }
        }
        // one utterance at a time: drill commands first, then reports upward
        if can_say(obs) && plan.say.is_none() {
            if let Some(code) = self.whistle.take() {
                let to = Addressee::Unit(obs.billet.parent_unit.unwrap_or(obs.billet.unit));
                plan.say(Act::Say { channel: Channel::Whistle, to, content: Content::Code(code) });
                plan.note(42, "whistle: shift fire, the clearing party is in the work");
            } else if let Some(c) = self.shouts.pop_front() {
                plan.say(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Command(c) });
                plan.note(41, "shouting a drill command to the squad");
            } else if self.redistribute_due && obs.billet.unit_members.len() > 1 {
                self.redistribute_due = false;
                self.redistributed += 1;
                let word = Order { id: ((me.id.0 as u64) << 32) | (1 << 28) | self.redistributed as u64, issuer: me.id, to: obs.billet.unit, task: Task::Word { word: crate::individual::REDISTRIBUTE_WORD }, trigger: rb_core::c2::Trigger::Now, fire_at_will: true, issued_at: t };
                plan.say(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Order(word) });
                plan.note(40, "reorganising: redistribute ammunition");
            } else {
                self.pending.retain(|p| !matches!(p.report, Report::Contact { .. }) || t - p.queued <= 120.0);
                if let (Some(sup), false) = (obs.billet.superior, self.pending.is_empty()) {
                    if let Some(sp) = sit.friend_pos(obs, sup) {
                        if let Some(ch) = voice_for(me.pos.dist(sp), sit.reach) {
                            let focused = obs.belief.attention.as_deref().is_some_and(|a| a.busy(obs.t));
                            // A waiting status update must not block a warning behind it.
                            if let Some(i) = self.pending.iter().position(|p| p.ready(t, focused)) {
                                let report = self.pending.remove(i).report;
                                plan.say(Act::Say { channel: ch, to: Addressee::Person(sup), content: Content::Report(report) });
                                plan.note(38, "reporting to the platoon leader");
                            } else {
                                plan.note(37, "holding a status report while attention is elsewhere");
                            }
                        }
                    }
                }
            }
        }
    }

    /// Signals that take the squad from the movement in force to `task` without a new order:
    /// a new formation on the same destination, a halt, or going on after one.
    fn movement_signals(&self, task: Option<&Task>) -> Vec<Command> {
        let Some((to0, f0)) = self.last_move else { return vec![] };
        match task {
            Some(Task::Halt) => vec![Command::Halt],
            Some(Task::Move { to, formation, .. }) if to.dist(to0) <= 5.0 => {
                let mut v = vec![];
                if self.halt_held {
                    v.push(Command::Forward);
                }
                if *formation != f0 {
                    v.push(Command::Formation(*formation));
                }
                if v.is_empty() { v.push(Command::Forward); }
                v
            }
            _ => vec![],
        }
    }

    /// The leader regulates his pace so that his men can take their places after a change of
    /// formation (FM 21-100, 1941; grade D, wording not checked): he waits while a third or more
    /// of the men he can place are more than two intervals behind their places in the formation
    /// (a squad changing from file to line, men held up by an obstacle), and once halted until every one of them is within
    /// one interval of his place (without that margin he stopped and went on every second).
    /// Scouts (ahead) and gun numbers (by the gun) are not counted.
    fn squad_lagging(&self, obs: &Observation, sit: &Sit, to: V2, waiting: bool) -> bool {
        let me = obs.me;
        let Some((_, f)) = self.last_move else { return false };
        let d = (obs.billet.interval_m.max(2.0) * self.doc.interval_kept(obs.billet.proficiency)).max(crate::individual::MIN_SPACING_M);
        let h = bearing(me.pos, to);
        let fwd = V2::from_angle(h);
        let roles = &obs.billet.member_roles;
        let (mut n, mut behind) = (0, 0);
        for &m in obs.billet.unit_members.iter().filter(|&&m| m != me.id) {
            let role = roles.iter().find(|r| r.0 == m).map(|r| r.1);
            if role.is_some_and(|r| r.traits().scout || r.traits().assistant_to.is_some()) {
                continue;
            }
            if obs.belief.friend(m).is_some_and(|x| matches!(x.status, FriendStatus::Down | FriendStatus::Wounded)) {
                continue;
            }
            let Some(p) = sit.friend_pos(obs, m) else { continue };
            let slot = to_world(me.pos, h, formation_offset(f, slot_index(obs.billet, m), d));
            n += 1;
            if (slot - p).dot(fwd) > if waiting { d } else { 2.0 * d } {
                behind += 1;
            }
        }
        if waiting { behind > 0 } else { n > 0 && 3 * behind >= n }
    }

    /// How far the middle of the riflemen he can place lies behind him toward `obj`, m (the
    /// manoeuvre element only: the gun team and the scouts have places of their own; men he
    /// believes down or wounded not counted; 0 if he can place none).
    fn men_behind(&self, obs: &Observation, sit: &Sit, obj: V2) -> f64 {
        let me = obs.me;
        let fwd = (obj - me.pos).norm();
        let mut behind: Vec<f64> = obs.billet.member_roles.iter()
            .filter(|(m, r)| *m != me.id && self.doc.team_of(*r) == crate::Team::Manoeuvre && !obs.belief.believes_out(*m))
            .filter_map(|(m, _)| sit.friend_pos(obs, *m))
            .map(|p| (me.pos - p).dot(fwd))
            .collect();
        if behind.is_empty() { return 0.0 }
        behind.sort_by(f64::total_cmp);
        behind[behind.len() / 2]
    }

    /// Men of the unit the leader believes hit (wounded or down).
    fn known_hit(obs: &Observation) -> u32 {
        obs.billet.unit_members.iter().filter(|&&m| m != obs.me.id).filter_map(|&m| obs.belief.friend(m)).filter(|f| matches!(f.status, FriendStatus::Wounded | FriendStatus::Down)).count() as u32
    }

    /// The squad's distance to `obj` as its leader places it: the median of his own and his
    /// able riflemen's (the manoeuvre element's) distances.
    fn squad_front(&self, obs: &Observation, sit: &Sit, obj: V2) -> f64 {
        let me = obs.me;
        let mut d: Vec<f64> = obs.billet.member_roles.iter()
            .filter(|(m, r)| *m != me.id && self.doc.team_of(*r) == crate::Team::Manoeuvre && !obs.belief.believes_out(*m))
            .filter_map(|(m, _)| sit.friend_pos(obs, *m))
            .map(|p| p.dist(obj))
            .collect();
        d.push(me.pos.dist(obj));
        d.sort_by(f64::total_cmp);
        d[d.len() / 2]
    }

    /// Judge the cycle of rushes (CHECK_GAIN_M): true when the squad is checked now.
    fn judge_rushes(&mut self, obs: &Observation, sit: &Sit, obj: V2) -> bool {
        let t = obs.t;
        let cyc = ((t - self.since) / (2.0 * BOUND_S)).floor() as i64;
        let front = self.squad_front(obs, sit, obj);
        let hit = Self::known_hit(obs);
        match self.rush {
            Some((c, f0, h0, fired)) if c == cyc => self.rush = Some((c, f0, h0, fired || sit.under_fire)),
            prev => {
                if let Some((_, f0, h0, fired)) = prev {
                    // pinned: half his men or more (and himself counted) seen pinned lately
                    let n = obs.billet.unit_members.len().max(1);
                    let pinned = obs.billet.unit_members.iter().filter(|&&m| m != obs.me.id).filter_map(|&m| obs.belief.friend(m)).filter(|f| f.status == FriendStatus::Pinned && t - f.at <= 30.0).count()
                        + usize::from(obs.me.nerve == NerveState::Pinned);
                    let held = 2 * pinned >= n;
                    let failed = fired && (hit > h0 || (f0 - front < CHECK_GAIN_M && held));
                    self.failed_cycles = if failed { self.failed_cycles + 1 } else { 0 };
                }
                self.rush = Some((cyc, front, hit, sit.under_fire));
            }
        }
        self.failed_cycles >= CHECK_CYCLES
    }

    /// Fire superiority won over the one position holding the checked section (HOLDER_M,
    /// SILENT_S, FIGHT_S): its place, if so. By his belief only: the nearest enemy he places
    /// (seen, not only heard) within HOLDER_M, and no enemy within HOLDER_M seen or heard
    /// firing for SILENT_S, while no man of his has been hit in that time.
    fn fire_fight_won(&mut self, obs: &Observation) -> Option<V2> {
        let t = obs.t;
        let hit = Self::known_hit(obs);
        if hit != self.hits_seen.0 {
            self.hits_seen = (hit, t);
        }
        if self.checked_at.is_none_or(|c| t - c < FIGHT_S) || t - self.hits_seen.1 < SILENT_S {
            return None;
        }
        let me = obs.me.pos;
        let near: Vec<&rb_core::belief::Contact> = obs.belief.hostiles(obs.me.side).filter(|c| !c.heard_only && t - c.last_seen <= 120.0 && c.pos.dist(me) <= HOLDER_M).collect();
        if near.iter().any(|c| t - c.last_fired < SILENT_S) {
            return None;
        }
        let at = near.iter().filter(|c| !self.went_on.iter().any(|w| w.dist(c.pos) <= WENT_ON_SAME_M)).min_by(|a, b| a.pos.dist(me).total_cmp(&b.pos.dist(me)))?.pos;
        Some(at)
    }

    /// An order of his own to his squad (an id of his, issued now).
    fn own_order(&mut self, obs: &Observation, task: Task, fire_at_will: bool) -> Order {
        self.own_seq += 1;
        Order { id: ((obs.me.id.0 as u64) << 32) | (1 << 30) | self.own_seq as u64, issuer: obs.me.id, to: obs.billet.unit, task, trigger: rb_core::c2::Trigger::Now, fire_at_will, issued_at: obs.t }
    }

    /// Go on at the position that held the section: "Advance!" and an assault order on it to
    /// his own men, by voice under fire too (a fire command, not a briefing); the order in force
    /// is resumed once the position is taken, unless the position is the objective's own.
    fn go_on_at(&mut self, obs: &Observation, ind: &mut Individual, at: V2, obj: V2) {
        self.went_on.push(at);
        let Some(cur) = obs.belief.orders.iter().chain(ind.held.iter()).find(|o| Some(o.id) == self.order_id).cloned() else { return };
        if at.dist(obj) > HOLDER_AT_OBJ_M && self.resume.is_none() {
            self.resume = Some(cur.clone());
        }
        let o = self.own_order(obs, Task::Assault { obj: at }, cur.fire_at_will);
        ind.held.push(o);
        self.urgent_relay = true;
        self.shout(Command::Advance);
        self.last_advance = obs.t;
    }

    /// The squad is checked: down where it is, fighting; "unable" reported up (the reply of the
    /// order format, carrying the order's id: docs/31 §8).
    fn check(&mut self, obs: &Observation, o_id: u64) {
        let t = obs.t;
        self.set_phase(Phase::Checked, t);
        self.checked_at = Some(t);
        self.failed_cycles = 0;
        self.rush = None;
        self.shout(Command::GetDown);
        if o_id != 0 {
            self.pending.retain(|p| !matches!(p.report, Report::Unable(_)));
            self.pending.insert(0, PendingReport { report: Report::Unable(MsgId(o_id)), queued: t, retry: false });
        }
    }

    /// Casualty and pinned reports from the friendly picture.
    fn bookkeeping(&mut self, obs: &Observation, sit: &Sit) {
        let t = obs.t;
        let me = obs.me;
        let mut wounded = 0;
        let mut killed = 0;
        let mut pinned = 0;
        let members: Vec<PersonId> = obs.billet.unit_members.iter().copied().filter(|&m| m != me.id).collect();
        for m in &members {
            if let Some(f) = obs.belief.friend(*m) {
                match f.status {
                    FriendStatus::Wounded => wounded += 1,
                    FriendStatus::Down => killed += 1,
                    FriendStatus::Pinned if t - f.at <= 30.0 => pinned += 1,
                    _ => {}
                }
            }
        }
        if (wounded, killed) != self.last_cas && t - self.last_cas_t >= 30.0 {
            self.last_cas = (wounded, killed);
            self.last_cas_t = t;
            self.report(Report::Casualties { wounded, killed }, t);
        }
        let n = members.len() as u32 + 1;
        let pinned_all = pinned + u32::from(me.nerve == NerveState::Pinned);
        if pinned_all * 2 >= n && n > 1 && sit.fire_recent && t - self.last_pinned_report >= 60.0 {
            self.last_pinned_report = t;
            self.report(Report::Pinned, t);
        }
    }

    /// A visible enemy within the range at which the squad reacts.
    fn enemy_in_sight(&self, sit: &Sit) -> bool {
        sit.target.as_ref().is_some_and(|tg| tg.visible && tg.dist <= self.doc.react_range_m)
    }

    /// FM 7-10 react to contact: get down, point out the enemy, return fire, report.
    fn react_to_contact(&mut self, obs: &Observation, sit: &Sit) {
        if self.contact_reacted {
            return;
        }
        // the German Gruppe reacts to what its MG can reach
        let seen = self.enemy_in_sight(sit);
        if !(sit.under_fire || seen) {
            return;
        }
        self.contact_reacted = true;
        // on the move, an enemy seen in range is a contact even before a shot: down and engage
        let on_move = matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Move { .. }) | None);
        // A squad holding or occupying a position (defend, support by fire) is not told "get
        // down!": the drill is for a unit caught on the move (FM 7-10, 1942, react to contact;
        // grade C). In position each man fights from his fighting position, and under fire the
        // reflex already takes him down behind its cover; the command froze men still moving
        // to their places short of the wall, where they could not fire over it (Brécourt: the
        // base of fire fell silent for minutes while the assault went in).
        let positional = matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Defend { .. } | Task::SupportByFire { .. }));
        // Fired on at very short range while assaulting: no fire fight, the squad goes in at
        // once on the objective, firing as it goes (docs/31 §12.3; docs/42 §32). Its objective or
        // the enemy he places within `rush_m`.
        if on(&I8_RUSH) && sit.under_fire && matches!(self.phase, Phase::Waiting | Phase::Approach | Phase::Contact | Phase::Bounding) {
            if let Some(Task::Assault { obj }) = sit.order.as_ref().map(|o| &o.task) {
                let d_enemy = sit.target.as_ref().map(|tg| tg.dist).unwrap_or(f64::INFINITY).min(sit.hostile_near_m);
                if obs.me.pos.dist(*obj).min(d_enemy) <= RUSH_M {
                    self.rush_in = true;
                    self.shout(Command::FollowMe);
                    let at = sit.target.as_ref().map(|tg| tg.pos).or(sit.threat);
                    if let Some(p) = at {
                        self.shout(Command::Enemy { bearing: bearing(obs.me.pos, p) });
                    }
                    return;
                }
            }
        }
        if (sit.under_fire && !positional) || (seen && on_move) {
            self.shout(Command::GetDown);
        }
        let at = sit.target.as_ref().map(|tg| tg.pos).or(sit.threat);
        if let Some(p) = at {
            self.shout(Command::Enemy { bearing: bearing(obs.me.pos, p) });
            let count = obs.belief.hostiles(obs.me.side).filter(|c| c.pos.dist(p) <= 100.0).count().max(1) as u32;
            let side = obs.belief.hostiles(obs.me.side).find(|c| c.pos.dist(p) <= 100.0).and_then(|c| c.side);
            // How well he knows it: the contact's own error; fire placed by bearing only (the
            // threat point is put 200 m out along it) is "over there", range unknown.
            let err_m = obs.belief.hostiles(obs.me.side).filter(|c| c.pos.dist(p) < 1.0).map(|c| c.err_m).fold(f64::INFINITY, f64::min);
            let err_m = if err_m.is_finite() { err_m } else { UNPLACED_REPORT_ERR_M };
            self.report(Report::Contact { at: p, err_m, count, side, observed_at: obs.t }, obs.t);
        }
    }

    fn run_task(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan, o: &Order) {
        let t = obs.t;
        let me = obs.me;
        match o.task.clone() {
            Task::Assault { obj } => self.assault(obs, sit, ind, plan, obj),
            // (never the order in force: `current_order` skips it)
            Task::Signal { .. } | Task::Word { .. } => {}
            Task::SupportByFire { pos, target } => self.occupy(obs, sit, ind, plan, pos, bearing(pos, target), true, o.fire_at_will),
            Task::Defend { pos, facing } => self.occupy(obs, sit, ind, plan, pos, facing, false, o.fire_at_will),
            Task::Suppress { target } => {
                if self.phase == Phase::Waiting {
                    self.set_phase(Phase::Holding, t);
                    self.shout(Command::Enemy { bearing: bearing(me.pos, target) });
                    self.shout(Command::OpenFire);
                    self.last_assign = t;
                }
                plan.stay(35, "suppress: keeping fire on the target area");
                plan.set_posture(35, Posture::Prone);
                plan.watch = Some(Some((bearing(me.pos, target), 0.4)));
            }
            Task::Move { to, pace, .. } => {
                if self.phase == Phase::Waiting {
                    self.set_phase(Phase::Moving, t);
                }
                match self.phase {
                    Phase::Moving => {
                        if self.contact_reacted && (sit.fire_recent || self.enemy_in_sight(sit)) {
                            self.set_phase(Phase::Contact, t);
                        } else if me.pos.dist(to) <= 5.0 {
                            self.set_phase(Phase::Done, t);
                            self.complete(t);
                        } else {
                            if self.halted {
                                plan.stay(35, "halt: the platoon is halted");
                                plan.set_posture(35, Posture::Kneeling);
                            } else if t < self.deploy_until && t >= self.lag_skip_until && self.squad_lagging(obs, sit, to, self.lag_wait.is_some()) {
                                // not for ever: men held up (a wounded man, those helping him)
                                // are left to come on, the squad goes on after LAG_WAIT_S
                                let since = *self.lag_wait.get_or_insert(t);
                                if t - since >= LAG_WAIT_S {
                                    self.lag_wait = None;
                                    self.lag_skip_until = t + 2.0 * LAG_WAIT_S;
                                }
                                plan.stay(35, "move: halting for the squad to close up");
                            } else if self.last_move.is_some_and(|(_, f)| ind.rear_lost(obs, sit, f, 0)) {
                                // the man behind me out of touch: halt until he closes up
                                // (`Individual::rear_lost`; FM 21-75, 1944)
                                plan.stay(35, "move: halted, touch lost with the man behind");
                                plan.set_posture(35, Posture::Kneeling);
                            } else {
                                self.lag_wait = None;
                                plan.go(to, pace, 35, "move: leading the squad to the destination");
                            }
                        }
                    }
                    Phase::Contact => {
                        plan.stay(45, "contact on the move: halted, returning fire");
                        plan.set_posture(45, Posture::Prone);
                        if me.pos.dist(to) <= 15.0 {
                            // close enough: the point is reached
                            self.set_phase(Phase::Done, t);
                            self.complete(t);
                        } else if sit.last_fire_age > 12.0 && me.nerve == NerveState::Steady && !self.enemy_in_sight(sit) {
                            self.contact_reacted = false;
                            self.shout(Command::FollowMe);
                            self.set_phase(Phase::Moving, t);
                        }
                    }
                    _ => plan.stay(30, "move complete: holding"),
                }
            }
            Task::Withdraw { to } => self.go_to(obs, sit, plan, to, Command::FallBack, "withdraw: falling back"),
            Task::Rally { at } => self.go_to(obs, sit, plan, at, Command::Rally, "rally: moving to the rally point"),
            Task::Halt => {
                self.set_phase(Phase::Done, t);
                plan.stay(30, "halt: holding");
                if sit.fire_recent || sit.hostile_near_m < 500.0 {
                    plan.set_posture(30, Posture::Prone);
                }
            }
        }
    }

    fn complete(&mut self, t: Time) {
        if !self.complete_sent {
            self.complete_sent = true;
            self.report(Report::Complete, t);
        }
    }

    fn go_to(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, to: V2, cmd: Command, why: &'static str) {
        let t = obs.t;
        if self.phase == Phase::Waiting {
            self.set_phase(Phase::Moving, t);
            self.shout(cmd);
            if cmd == Command::FallBack {
                self.fallback_at = t;
            }
        }
        // Arrival completes this journey, as for Move. Local movement
        // afterwards must not restart it every time we leave the arrival
        // radius. A different order resets the phase in step().
        if self.phase != Phase::Done && obs.me.pos.dist(to) <= 5.0 {
            self.set_phase(Phase::Done, t);
            self.complete(t);
        }
        if self.phase == Phase::Done {
            plan.stay(30, "at the point: holding");
            if sit.fire_recent {
                plan.set_posture(30, Posture::Prone);
            }
        } else {
            plan.go(to, if sit.under_fire { Pace::Rush } else { Pace::Quick }, 45, why);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn occupy(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan, pos: V2, facing: f64, support: bool, fire_at_will: bool) {
        let t = obs.t;
        let me = obs.me;
        if self.phase == Phase::Waiting {
            self.set_phase(Phase::Occupy, t);
        }
        // the leader's own fighting position: the centre of the line, behind a wall if one is close
        let (spot, posture) = match ind.prepared_for(obs, sit, pos, facing) {
            Some(x) => x,
            None => {
                let (s, p, _) = fighting_spot(obs.map, pos, facing, 8.0);
                (s, p)
            }
        };
        if self.phase == Phase::Occupy {
            if me.pos.dist(spot) > 6.0 {
                if ind.interrupted(obs, sit) {
                    plan.stay(40, "pausing on the way to the position");
                    return;
                }
                plan.go(spot, Pace::Quick, 40, if support { "support by fire: moving to the support position" } else { "defend: moving to the position" });
                return;
            }
            self.set_phase(Phase::Holding, t);
            if support {
                self.shout(Command::Enemy { bearing: facing });
                if fire_at_will {
                    self.shout(Command::OpenFire);
                }
            } else {
                self.shout(Command::GetDown);
            }
            self.last_assign = t;
            if !self.inpos_sent {
                self.inpos_sent = true;
                self.report(Report::InPosition, t);
            }
        }
        let adjusted = ind.hold_adjustment(obs, sit, spot);
        if me.pos.dist(spot) > 10.0 && !adjusted {
            plan.go(spot, Pace::Quick, 40, "returning to the position");
        } else if me.pos.dist(spot) > 1.0 && !sit.under_fire && !adjusted {
            plan.go(spot, Pace::Walk, 35, "taking a fighting position");
        } else {
            plan.stay(35, if support { "support by fire: keeping fire on the target" } else { "defend: holding the position" });
            plan.set_posture(35, posture);
            ind.fight_posture = Some(posture);
        }
        plan.watch = Some(Some((facing, if support { 0.4 } else { 0.8 })));
        if plan.face.is_none() && sit.target.is_none() {
            plan.face = Some(facing);
        }
        // holding fire: the leader opens it when the enemy reaches close range or fires on us
        // (effective fire on us, as in the individual layer: not stray rounds or area fire)
        if !fire_at_will && !self.opened_fire && ((sit.under_fire && sit.heavy) || sit.hostile_near_m <= CLOSE_RANGE_M) {
            self.opened_fire = true;
            if let Some(tg) = &sit.target {
                self.shout(Command::Enemy { bearing: bearing(me.pos, tg.pos) });
            }
            self.shout(Command::OpenFire);
        }
        // target designation for the base of fire: given again only when the target changes
        // (a new bearing), not on a timer; repeating it every 45 s kept the leader shouting
        // (~7.5 s an utterance) instead of observing and firing
        if support && t - self.last_assign >= 45.0 {
            let b = sit.target.as_ref().map_or(facing, |tg| bearing(me.pos, tg.pos));
            if self.last_designated.is_none_or(|d| rb_core::geom::angle_diff(d, b).abs() > DESIGNATE_CHANGE_RAD) {
                self.last_assign = t;
                self.last_designated = Some(b);
                self.shout(Command::Enemy { bearing: b });
            }
        }
    }

    fn assault(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan, obj: V2) {
        let t = obs.t;
        let me = obs.me;
        let d = me.pos.dist(obj);
        if self.phase == Phase::Waiting {
            self.set_phase(Phase::Approach, t);
        }
        let dir = ind.attack_dir().unwrap_or_else(|| bearing(me.pos, obj));
        // fired on within rushing distance (`react_to_contact`): straight into the final assault
        if self.rush_in && matches!(self.phase, Phase::Approach | Phase::Contact | Phase::Bounding) {
            self.set_phase(Phase::Final, t);
        }
        // the men following at the run are called into the final assault once it is close
        // (`Individual::apply_command`, FollowMe: the final assault within 60 m)
        if self.rush_in && !self.rush_close && self.phase == Phase::Final && d <= 60.0 {
            self.rush_close = true;
            self.shout(Command::FollowMe);
        }
        match self.phase {
            Phase::Approach => {
                if self.contact_reacted || d <= 150.0 {
                    if !self.contact_reacted {
                        self.contact_reacted = true;
                        self.shout(Command::Enemy { bearing: bearing(me.pos, obj) });
                    }
                    self.set_phase(Phase::Contact, t);
                    plan.stay(45, "assault: contact, deploying");
                } else {
                    plan.go(obj, Pace::Quick, 40, "assault: approach march toward the objective");
                }
            }
            Phase::Contact => {
                plan.stay(45, "react to contact: returning fire before the advance");
                plan.set_posture(45, Posture::Prone);
                if t - self.since >= 4.0 {
                    self.shout(Command::Advance);
                    self.last_advance = t;
                    self.set_phase(Phase::Bounding, t);
                }
            }
            Phase::Bounding => {
                // (short of the assault position: the assault once launched is pressed home)
                if d > ASSAULT_POSITION_M + 2.0 && self.judge_rushes(obs, sit, obj) {
                    let id = self.order_id.unwrap_or(0);
                    self.check(obs, id);
                    plan.stay(70, "checked: down, returning fire, the advance stopped");
                    plan.set_posture(70, Posture::Prone);
                    return;
                }
                if self.rally(obs, sit, plan) {
                    return;
                }
                if d <= ASSAULT_POSITION_M + 2.0 {
                    let ws = *self.wait_since.get_or_insert(t);
                    let enemy_quiet = !obs.belief.hostiles(me.side).any(|c| c.pos.dist(obj) <= 60.0 && t - c.last_fired <= 5.0);
                    let suppressed = sit.last_fire_age > 4.0 || enemy_quiet;
                    // the assault goes in together: the leader waits until most of his able men
                    // have closed up at the assault position (FM 7-10, 1944: the assault is
                    // launched from the assault position when the assault echelon is there;
                    // grade C), or ASSEMBLE_MAX_S has gone by; he waits only for the men he knows
                    // where they are
                    let (mut able, mut there) = (0, 0);
                    for &m in obs.billet.unit_members.iter().filter(|&&m| m != me.id) {
                        if obs.belief.friend(m).is_some_and(|f| matches!(f.status, FriendStatus::Down | FriendStatus::Wounded)) {
                            continue;
                        }
                        let Some(p) = sit.friend_pos(obs, m) else { continue };
                        able += 1;
                        if p.dist(obj) <= ASSAULT_POSITION_M + ASSEMBLE_SLACK_M {
                            there += 1;
                        }
                    }
                    let assembled = 2 * there >= able || t - ws >= ASSEMBLE_MAX_S;
                    if assembled && (suppressed || t - ws >= 60.0) {
                        self.shout(Command::FollowMe);
                        self.set_phase(Phase::Final, t);
                    } else {
                        plan.stay(50, "assault position: waiting for fire superiority");
                        plan.set_posture(50, Posture::Prone);
                    }
                    return;
                }
                let k = ((t - self.since) / BOUND_S).floor() as i64;
                // The leader rushes with his men, not ahead of them: with the riflemen he can
                // place more than LEAD_GAP_M behind him (the middle man of them, toward the
                // objective) he stays down, fires and calls them on until they come up (FM 7-10,
                // 1944, and FM 21-100, 1941: the squad advances by rushes under its leader's
                // control, from fire position to fire position; H.Dv. 130/2a: the Gruppenführer
                // leads the Schützen forward by bounds, the Gruppe keeps together). Without it
                // the leader crossed the open field at Lanzerath (real ground) 40-80 m ahead of
                // his men and was shot alone 110 m from the line; his men, strung out behind,
                // then stopped (seed 1, docs/31 §7). Grade C for the rule, D for LEAD_GAP_M.
                let lagging = self.men_behind(obs, sit, obj) > LEAD_GAP_M;
                if k.rem_euclid(2) == 0 && !lagging {
                    let dest = match self.bound_dest {
                        Some((ph, p)) if ph == k => p,
                        _ => {
                            let p = me.pos + (obj - me.pos).norm() * BOUND_M.min(d - ASSAULT_POSITION_M + 1.0);
                            // barred (`I8_BOUND_ROUTE`, docs/31 §12.6): by the way open to it
                            let p = if on(&I8_BOUND_ROUTE) && rb_core::nav::walk_cost(obs.map, me.pos, p).is_infinite() { obj } else { p };
                            self.bound_dest = Some((k, p));
                            p
                        }
                    };
                    plan.go(dest, Pace::Rush, 70, "fire and movement: bounding with the assault element");
                } else if lagging {
                    plan.stay(70, "fire and movement: down, waiting for the squad to come up");
                    plan.set_posture(70, Posture::Prone);
                } else {
                    plan.stay(70, "fire and movement: down, covering the other half");
                    plan.set_posture(70, Posture::Prone);
                }
                // repeated for men who missed it, not as a running commentary: every 25 s kept
                // the leader shouting a third of the time (~7.5 s a shout); grade D interval
                if t - self.last_advance >= ADVANCE_REPEAT_S {
                    self.last_advance = t;
                    self.shout(Command::Advance);
                }
            }
            Phase::Checked => {
                // Down, fighting from where he is (his men on "Get down!"), until something
                // has changed: his superior's "Advance!" given after the check (the answer to
                // his report), or no fire on him for the 30 s of `fire_recent`.
                plan.stay(70, "checked: down, returning fire, the advance stopped");
                plan.set_posture(70, Posture::Prone);
                let answered = self.checked_at.is_some_and(|c| self.sup_advance_at > c);
                if (answered || !sit.fire_recent) && me.nerve == NerveState::Steady {
                    self.shout(Command::Advance);
                    self.last_advance = t;
                    self.bound_dest = None;
                    self.set_phase(Phase::Bounding, t);
                } else if me.nerve == NerveState::Steady && on(&I5_GO_ON_SILENCED) {
                    if let Some(at) = self.fire_fight_won(obs) {
                        self.go_on_at(obs, ind, at, obj);
                    }
                }
            }
            Phase::Final => {
                ind.assault_fire = true;
                // An objective in a trench or hole is reached by getting into it, not by lying at
                // its lip: the assault is carried into the position (FM 7-10, 1944, and FM 21-100,
                // 1941: the assault on a trench, the men jump in and clear it; grade C). Stopping
                // 8 m short left the leader lying on the open ground in front of the parapet,
                // where the defender on the fire step shot down at him and he could not fire
                // back below the parapet, and his comrades' fire was held for the friend beside
                // the target (cqb-pair before 2026-12-08: entry in 19 % of runs).
                let entry = if in_cut(obs.map, obj) && !in_cut(obs.map, me.pos) { crate::ground::step_into_cut(obs.map, me.pos, 8.0).filter(|e| e.dist(obj) <= 10.0) } else { None };
                // The supporting fire is shifted on the assault's signal as the men go in: the
                // leader at the lip, the entry grenades thrown (FM 7-10, 1944: supporting fires
                // are kept on the objective until the assault is about to enter, then lifted or
                // shifted on signal; grade C, SHIFT_AT_M grade D). Called only after the entry,
                // the signal never came when the leader was pinned or fell at the lip, and a base
                // that could not see the party kept its traverse on it (Brécourt, ~100 rounds a
                // minute within 10 m of the team); called as the final assault set off 20-30 m
                // out (2026-12-09), it lifted the fire off the MG 42 and the Gruppe leader 11 m
                // from the entry for the 20-40 s the team took to cross, and they shot it down
                // at the lip (2026-12-10, once the whistle was no longer broken off). A leader
                // hit before he whistles is followed by his successor, who gives it on taking
                // over the clearing (`start_clearing`).
                if d <= SHIFT_AT_M {
                    self.call_shift(obs);
                }
                if let Some(e) = entry.filter(|_| d <= 10.0) {
                    // the bay bombed before it is entered (`Individual::bomb_before_entry`)
                    if me.pos.dist(e) <= crate::individual::LIP_NEAR_M && ind.bomb_before_entry(obs, sit, plan, e, obj) {
                        return;
                    }
                    plan.go(e, Pace::Rush, 75, "final assault: into the trench");
                } else if d <= 8.0 {
                    self.complete(t);
                    if ind.clear_frame(obs, me.pos, obj).is_some() {
                        self.start_clearing(obs, t);
                    } else {
                        self.set_phase(Phase::Consolidate, t);
                    }
                } else if !ind.entry_grenade(obs, sit, plan, obj) {
                    plan.go(obj, Pace::Rush, 75, "final assault: rushing the objective");
                }
            }
            Phase::Clearing => self.clearing(obs, sit, ind, plan, obj),
            // the position that held it taken on the way: on to the objective again
            Phase::Consolidate if self.resume.is_some() && t - self.since >= TAKEN_PAUSE_S && can_say(obs) => {
                if let Some(r) = self.resume.take() {
                    let o = self.own_order(obs, r.task.clone(), r.fire_at_will);
                    ind.held.push(o);
                    self.urgent_relay = true;
                }
                plan.stay(40, "position taken: on to the objective");
            }
            _ => {
                // enemy found along the work the objective lies on: clear it
                if ind.clear_frame(obs, me.pos, obj).is_some() {
                    self.start_clearing(obs, t);
                    return;
                }
                if d > 8.0 && !ind.hold_adjustment(obs, sit, obj) {
                    // back from clearing the work: reorganise on the objective itself
                    plan.go(obj, Pace::Quick, 40, "consolidate: back to the objective");
                } else {
                    plan.stay(40, "consolidating on the objective");
                    plan.set_posture(40, Posture::Prone);
                }
                plan.watch = Some(Some((dir, 0.8)));
            }
        }
    }

    /// Into the clearing drill: call the base of fire's shift (whistle code for "shift fire" if
    /// the signal plan has one, FM 7-10 1944: supporting fires are shifted on signal from the
    /// assault; grade C).
    fn start_clearing(&mut self, obs: &Observation, t: Time) {
        self.set_phase(Phase::Clearing, t);
        self.clear_lost = None;
        self.call_shift(obs);
    }

    /// Signal "shift fire" to the base of fire once per assault (the whistle code, if the
    /// signal plan has one).
    fn call_shift(&mut self, obs: &Observation) {
        if !self.shift_called {
            self.shift_called = true;
            self.whistle = obs.billet.signals.whistle_code(Command::ShiftFire);
        }
    }

    /// The leader in the clearing drill (`clearing`): he follows a few metres behind the lead
    /// pair along the work, never past the nearest enemy, and ends the drill when no enemy is
    /// left along the work within reach (then consolidates on the objective).
    fn clearing(&mut self, obs: &Observation, sit: &Sit, ind: &mut Individual, plan: &mut Plan, obj: V2) {
        use crate::clearing::LEADER_GAP_M;
        let t = obs.t;
        let me = obs.me;
        ind.assault_fire = true;
        let Some(f) = ind.clear_frame(obs, me.pos, obj) else {
            let since = *self.clear_lost.get_or_insert(t);
            if t - since >= 5.0 {
                self.set_phase(Phase::Consolidate, t);
            }
            plan.stay(75, "clearing: no enemy in sight along the work");
            return;
        };
        self.clear_lost = None;
        let w = f.work;
        let s_me = w.along(me.pos);
        let (pair, _) = ind.clear_roster(obs);
        let rear = pair.iter().filter_map(|&m| sit.friend_pos(obs, m)).filter(|p| w.holds(*p, 6.0, 5.0)).map(|p| w.along(p)).fold(f64::INFINITY, f64::min);
        let low = if w.trench { Posture::Kneeling } else { Posture::Prone };
        let want = if rear.is_finite() { (rear - LEADER_GAP_M).min(f.enemy_s - 3.0) } else { s_me };
        if want > s_me + 2.0 {
            plan.go(w.point_in(obs.map, want), Pace::Rush, 75, "clearing: following the lead pair along the work");
        } else {
            plan.stay(75, "clearing: directing the clearing party");
            plan.set_posture(75, low);
        }
        plan.watch = Some(Some((w.dir().angle(), 0.5)));
        if sit.target.is_none() {
            plan.face = Some(w.dir().angle());
        }
    }

    /// Smoke (FM 7-10 1944; H.Dv. 130/2a): a leader screens his men from aimed fire with a
    /// smoke grenade thrown between them and the enemy, upwind of the line of sight so the cloud
    /// drifts across it: (a) before a bound across open ground under effective fire, (b) to
    /// break contact and fall back, (c) to cover the recovery of a casualty. Never when not
    /// under fire.
    fn smoke(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        if me.smoke_grenades == 0 || t - self.last_smoke < SMOKE_INTERVAL_S || me.busy != rb_core::person::Busy::Free || plan.grenade.is_some() {
            return;
        }
        if matches!(me.nerve, NerveState::Pinned | NerveState::Broken) || sit.last_fire_age > 5.0 {
            return;
        }
        let Some(threat) = sit.threat else { return };
        let td = threat.dist(me.pos);
        if !(40.0..=800.0).contains(&td) {
            return;
        }
        let max_throw = if me.posture == Posture::Prone { 14.0 } else { 28.0 } * me.capacities.weapon_handling().max(0.3);
        let task = sit.order.as_ref().map(|o| o.task.clone());
        let mut why = None;
        let mut screen = me.pos;
        // (a) about to bound across open ground under effective fire
        if let Some(Task::Assault { obj }) = task {
            let bounding = matches!(self.phase, Phase::Bounding) || (self.phase == Phase::Contact && t - self.since >= 2.0);
            let ahead = me.pos + (obj - me.pos).norm() * 15.0;
            let open = obs.map.cover_near(me.pos, threat, 10.0).is_none() && {
                let s = obs.map.sight(threat.with_z(obs.map.ground(threat) + 1.0), ahead.with_z(obs.map.ground(ahead) + 1.2));
                !s.blocked && s.transmittance > 0.3
            };
            if bounding && open && (sit.heavy || sit.under_fire) && me.pos.dist(obj) > ASSAULT_POSITION_M {
                why = Some("smoke: screening the bound across the open");
                screen = ahead;
            }
        }
        // (b) breaking contact
        let falling_back = matches!(task, Some(Task::Withdraw { .. })) || t - self.fallback_at <= 60.0;
        if why.is_none() && falling_back {
            why = Some("smoke: screening the withdrawal");
        }
        // (c) a casualty in the open close by
        if why.is_none() {
            let cas = sit
                .friends_down
                .iter()
                .filter(|(who, p)| obs.billet.unit_members.contains(who) && p.dist(me.pos) <= 30.0 && !self.smoked_for.contains(who))
                .min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)))
                .copied();
            if let Some((who, p)) = cas {
                self.smoked_for.push(who);
                why = Some("smoke: covering the recovery of a casualty");
                screen = p;
            }
        }
        if let Some(w) = why {
            let at = smoke_point(me.pos, screen, threat, obs.wind, max_throw);
            plan.smoke = Some(at);
            plan.stay(78, w);
            self.last_smoke = t;
        }
    }

    /// Rally pinned men by going to them and shouting (the nerve model computes the effect).
    fn rally(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) -> bool {
        let me = obs.me;
        let t = obs.t;
        if me.nerve != NerveState::Steady {
            return false;
        }
        let members: Vec<PersonId> = obs.billet.unit_members.iter().copied().filter(|&m| m != me.id).collect();
        let pinned: Vec<V2> = members
            .iter()
            .filter_map(|&m| obs.belief.friend(m).filter(|f| f.status == FriendStatus::Pinned && t - f.at <= 30.0).map(|f| sit.friend_pos(obs, m).unwrap_or(f.pos)))
            .filter(|p| p.dist(me.pos) <= 60.0)
            .collect();
        if pinned.is_empty() || pinned.len() * 3 < members.len().max(1) {
            return false;
        }
        let nearest = pinned.iter().copied().min_by(|a, b| a.dist(me.pos).total_cmp(&b.dist(me.pos))).unwrap_or(me.pos);
        if nearest.dist(me.pos) > 10.0 {
            plan.go(nearest, Pace::Quick, 72, "rally: going to pinned men");
        } else {
            plan.stay(72, "rally: among the pinned men, urging them on");
            // the call is repeated when it has had time to work, not every few seconds: a
            // shouted command takes ~7.5 s (comms), and a leader re-shouting every 6 s did
            // nothing but talk (grade D interval)
            if t - self.last_rally >= RALLY_REPEAT_S {
                self.last_rally = t;
                self.shout(Command::Advance);
            }
        }
        true
    }
}
