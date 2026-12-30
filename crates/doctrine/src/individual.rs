//! Individual layer: immediate actions (FM 21-100, FM 7-10), use of the weapon and
//! ammunition discipline, buddy aid, keeping formation and interval, and response to the
//! drill commands (shouts, whistle codes) of the leaders. Every person runs this layer;
//! leader layers add their drill on top.
use std::collections::VecDeque;
use std::f64::consts::PI;

use rb_core::belief::{ContactKey, FriendStatus};
use rb_core::c2::{Addressee, Channel, Command, Content, Order, Report, Task, Trigger};
use rb_core::control::{Act, AimPoint, Observation};
use rb_core::data::WeaponClass;
use rb_core::geom::{angle_diff, point_segment};
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::person::{Busy, NerveState, Pace, Posture};
use rb_core::ports::Percept;
use rb_core::{MsgId, PersonId, Time, V2};

use crate::clearing::{self, Frame};
use crate::ground::{trenches, LinearWork};
use crate::util::*;
use crate::{DoctrineParams, GunnerSlot, Team};
use std::sync::Arc;

mod incoming;

/// Duration of one rush in fire and movement, s ("I'm up, he sees me, I'm down").
pub(crate) const BOUND_S: f64 = 4.0;
/// Length of one rush, m.
pub(crate) const BOUND_M: f64 = 18.0;
/// Distance from the objective at which bounding stops and the final assault is awaited, m.
pub(crate) const ASSAULT_POSITION_M: f64 = 40.0;
/// The challenge (`IDENT_CHALLENGE`, docs/37 §11.1): a man at a post challenges a figure he cannot
/// name "when within about 30 paces" (FM 26-5, 1940, par. 27j; Manual of Interior Guard Duty 1914
/// par. 186: grade A), m; and fires if it has not answered (stopped, named itself) by the third
/// "halt" (FM 21-100, 1941, par. 223b, A), this long after the first, s (the three calls and the
/// wait for an answer: grade D); a challenge is remembered this long, s (D).
const CHALLENGE_M: f64 = 27.0;
const CHALLENGE_WAIT_S: f64 = 5.0;
const CHALLENGE_FORGET_S: f64 = 120.0;
/// The squad leader within this of a movement's end is there (`squad::run_task`, Move: the same
/// 5 m at which he reports it done; no new number): his men deploy about it (`I8_DEPLOY`).
const DEPLOY_AT_M: f64 = 5.0;
/// Grenades before the entry (`entry_grenade`): thrown from at most `DoctrineParams::entry_throw_m`,
/// at most this many at one point, and the radius within which a comrade's grenade counts as at
/// the same point, m (grade D: one or two grenades into the bay to be entered, FM 21-100, 1941).
const ENTRY_GRENADES_PER_POINT: usize = 2;
const ENTRY_SAME_POINT_M: f64 = 5.0;
/// A comrade's grenade at the point still counts this long after its burst, s: the men rush in
/// as the grenades burst, they do not throw again (grade D). Before, the count fell to nothing
/// once a grenade had burst and the next men threw a second volley, and every man held clear of
/// each burst: Brécourt's final 20 m took 30 s (seed 4: grenades at 1:09, then 1:16-1:17) while
/// the MG 42 crew came up again.
const ENTRY_VOLLEY_S: f64 = 10.0;
/// An enemy believed in a cut within this distance of the objective is the entry grenade's
/// target, m (grade D).
const ENTRY_TARGET_R_M: f64 = 15.0;
/// Assault fire (`assault_fire_point`): at an enemy believed within ASSAULT_FIRE_OBJ_R_M of the
/// objective, from at most ASSAULT_FIRE_RANGE_M (grade D: the final assault from ~40 m, the
/// objective's extent).
const ASSAULT_FIRE_OBJ_R_M: f64 = 20.0;
/// How long after last hearing a close enemy fire a pinned man still fires back at the place
/// (`weapon`, Pinned), s (grade D: the shooter at a few metres stays where he was between bursts).
const CLOSE_RETURN_FIRE_S: f64 = 10.0;
const ASSAULT_FIRE_RANGE_M: f64 = 60.0;
/// A pinned man returns the fire of an enemy he sees firing within this distance, m (see
/// `weapon`; grade D: grenade range).
const CLOSE_RETURN_FIRE_M: f64 = 25.0;
/// Least distance at which a grenade is thrown at a man in the open, m, and at a man in a trench
/// or hole by a thrower outside it, m (grade D: the walls of the cut contain the burst, so a
/// grenade is dropped into a hole a few metres off; FM 21-100, 1941, trench and dugout clearing;
/// whether the thrower is clear is still checked against the burst, `burst_reaches`).
const MIN_THROW_M: f64 = 8.0;
/// The clearing pair fires on the move at an enemy it sees within this distance (`clear_drill`),
/// m (grade D: a bay and the next, the reach of fire from the hip along a trench).
const CLEAR_RUSH_FIRE_M: f64 = 20.0;
/// An enemy in a cut placed by his fire alone (`grenade_target`) is grenaded only when placed
/// within this error, m (grade D: about the radius within which a burst in a 1.2 m cut disables).
const HEARD_GRENADE_ERR_M: f64 = 4.0;
const CUT_MIN_THROW_M: f64 = 3.0;
/// The throwers of the clearing drill: this many men in file behind the lead pair throw over it
/// when they hold more grenades ([SS-Bombers] (1916) paras. 4 and 8: two throwers behind the two
/// bayonet men; grade C; see `Individual::thrower_grenade`).
const CLEAR_THROWERS_IN_FILE: usize = 2;
/// A thrower in file throws over the pair when no grenade has gone into the work ahead for this
/// long, s (the pair's own throw comes within ~1-6 s of its halt; grade D).
const THROWER_WAIT_S: f64 = 6.0;
/// The bay is bombed before it is entered (`bomb_before_entry`): from the lip, into the stretch
/// of the work within LIP_STRETCH_M of the entry, at LIP_THROW_IN_M along it unless an enemy is
/// placed in the stretch; the men at the lip wait for the burst and go in on it, or after
/// LIP_WAIT_S if nobody at the lip has a grenade (grade D for the numbers: a bay is ~10 m between
/// traverses, FM 5-15 (1944); the drill is grade C: [SS-Bombers] (1916), SS 143 (1917), FM 21-100
/// (1941), FM 7-10 (1944); Winters 2006 at Brécourt: grenades first at each gun position).
const LIP_STRETCH_M: f64 = 15.0;
const LIP_THROW_IN_M: f64 = 6.0;
const LIP_WAIT_S: f64 = 8.0;
/// A man is at the lip when the step into the cut is this short, m (grade D: a bound's last
/// stride; further out he is still rushing in).
pub(crate) const LIP_NEAR_M: f64 = 3.0;
/// A man who has not seen his leader for this long has lost him (`follow`, withdrawing), s
/// (grade D: a minute, as the raid's briefing gives a man who missed the whistle).
const LEADER_LOST_S: f64 = 60.0;
/// Movement enough to tell that the group has set off (model estimates).
const MOVED_OFF_M: f64 = 10.0;
/// Gap left on catching up to the last known position.
const CATCH_UP_GAP_M: f64 = 25.0;
/// A friendly vehicle in the line of fire (`friend_vehicle_in_line`): marks this fresh, s, and
/// the half width of a hull with a margin, m (grade D: a tank is 2.5-4 m wide).
const FRIEND_VEHICLE_AGE_S: f64 = 30.0;
/// Keeping touch (`follow`, `touch_pred`): a comrade not perceived (seen or heard) for this
/// long is out of touch, s (grade D: a man in file looks to the man ahead every few seconds;
/// FM 21-75, 1944, night movement: each man keeps the man ahead in sight). A man waits this long
/// for the man behind him before going on, s (grade D, as the squad's LAG_WAIT_S), and comes up
/// within this of the place where he last perceived the man ahead before halting there, m.
const TOUCH_S: f64 = 6.0;
const TOUCH_WAIT_S: f64 = 60.0;
const TOUCH_CLOSE_M: f64 = 2.0;
const VEHICLE_HALF_M: f64 = 2.5;
/// Close assault on a man in a position (`close_assault`, `give_up`): an enemy believed within
/// CLOSE_ASSAULT_ENEMY_M of him (seen, or heard firing within CLOSE_ASSAULT_HEARD_S and placed
/// within CLOSE_ASSAULT_ERR_M) is "on him": in his trench or at its lip, firing along it.
/// Grade D: grenade-burst and point-blank range, the distance at which the fight in a trench is
/// decided (FM 21-100, 1941, trench clearing by bays of ~10 m).
const CLOSE_ASSAULT_ENEMY_M: f64 = 10.0;
/// An enemy tank this close, seen this recently, is "on him" for giving up (`tank_on_me`), m, s.
const TANK_ON_ME_M: f64 = 30.0;
const TANK_ON_ME_S: f64 = 10.0;
const CLOSE_ASSAULT_HEARD_S: f64 = 5.0;
const CLOSE_ASSAULT_ERR_M: f64 = 5.0;
/// A shaken or broken man withdraws along his trench this far from where he is, away from the
/// enemy, m (about two bays; grade D), if no enemy is believed on that stretch within this much
/// beyond it, m.
const WITHDRAW_BOUND_M: f64 = 20.0;
/// Falling back (docs/10 §3): with no leader or friend behind him to go to, a man goes this far
/// back from where he is, away from the threat, to the nearest cover there (grade D: the next
/// hedge, bank or fold of ground behind, a field's depth in close country).
const FALLBACK_STEP_M: f64 = 50.0;
/// ... and if still under fire this long after reaching it, he goes back again (s, grade D).
const FALLBACK_AGAIN_S: f64 = 40.0;
/// A routed man runs until no enemy he knows of is within this distance and he is not under
/// fire, then lies hidden (m, grade D: out of effective small-arms range in close country).
const ROUT_CLEAR_M: f64 = 250.0;
/// A man falling back in a hole of the position he holds stays in it while no enemy is seen
/// within this distance (m, grade D: grenade range and the final rush, as CLOSE_ASSAULT_M).
const FALLBACK_HOLD_CLEAR_M: f64 = 30.0;
const WITHDRAW_CLEAR_M: f64 = 10.0;
/// Shorter than this a withdrawal is no way out (he is at the end of the work), m.
const WITHDRAW_MIN_M: f64 = 5.0;
/// Margins a man keeps between his line of fire and a comrade he believes there (`friend_in_line`):
/// lateral FRIEND_LINE_LAT_BASE_M + FRIEND_LINE_LAT_PER_M x range (at most 3 m), and around the
/// target FRIEND_LINE_LAT_BASE_M + FRIEND_LINE_RADIAL_PER_M x range (at most 5 m). Grade D: a burst
/// spreads a few mils and a man misjudges where his comrade is by a metre or so; the caps are the
/// former fixed margins, reached at ~25 m and ~16 m. Before, a fixed 5 m round the target kept two
/// men 3 m apart in a trench, each with a comrade beside his enemy, from firing for minutes.
const FRIEND_LINE_LAT_BASE_M: f64 = 1.0;
const FRIEND_LINE_LAT_PER_M: f64 = 0.08;
const FRIEND_LINE_RADIAL_PER_M: f64 = 0.25;
/// Flanking fire past one's own men (docs/42 §22, SAT7-39 Lesson 126, British 1939, grade A):
/// a machine gun stops when a friend comes within 3 degrees of its line of fire, and the limit
/// runs on to 300 yd (275 m) beyond the fall of the top bullet: fire on a trench lifts while the
/// section closing on it is at it or beyond it, not only while it is short of it. For the
/// automatic weapons (LMG, GPMG) the 3 degrees, plus a man's width, is applied from the target
/// out to SAFETY_BEYOND_M past it, to every friend he has seen there in the last
/// SAFETY_FRESH_S (the assault is where he last saw it going in; grade D for the age).
/// The word a post's leader gives when he gives the post up (`post_gives_up`).
pub(crate) const POST_SURRENDER_WORD: &str = "surrender";
/// The word a leader gives his men when he reorganises them on an objective: redistribute
/// ammunition (FM 7-10 1949 ¶48, A for the practice; docs/53 §6 item 4). Read by rb-doctrine
/// `supply` (levelling at any count while it stands); without a `[doctrine.<id>.supply]` table it
/// changes nothing a man does.
pub(crate) const REDISTRIBUTE_WORD: &str = "redistribute ammunition";
/// An enemy this close to the post (to him or a man of his he sees up) is on it: hand-grenade
/// range (docs/42 §20: "the enemy at grenade range or firing into the pits"; the 1944 pack's
/// standing throw is 30-35 m; grade C for the trigger, D for the number).
const POST_ENEMY_M: f64 = 30.0;
const SAFETY_ANGLE_RAD: f64 = 3.0 * std::f64::consts::PI / 180.0;
const SAFETY_BEYOND_M: f64 = 275.0;
const SAFETY_FRESH_S: f64 = 120.0;
/// Under "hold fire" the men still open on an enemy this close, m.
pub(crate) const CLOSE_RANGE_M: f64 = 150.0;
const INF: f64 = f64::INFINITY;
/// A contact is placed well enough to face, name as the threat or report as a point when its
/// error radius is at most this fraction of its range (~20 deg of bearing; grade D).
pub(crate) const PLACED_BEARING_TAN: f64 = 0.36;
/// The main threat sector stands for the threat when at least this intense (0..1) and updated
/// within MAIN_THREAT_FRESH_S (grade D: a few reports or one seen firer).
const MAIN_THREAT_MIN: f64 = 0.2;
const MAIN_THREAT_FRESH_S: f64 = 30.0;
/// A change smaller than this does not call for a turn of the body (rad).
const TURN_RAD: f64 = 0.35;
/// How long incoming fire counts as immediate in the reflex drill (s).
const UNDER_FIRE_S: f64 = 3.0;
/// Within this distance of an ordered position (defend, support by fire) a man goes straight
/// to his own fighting position instead of following in formation, m.
const POSITION_REACH_M: f64 = 60.0;
/// A fighting position snaps to a wall within this distance of the man's place on the line, m.
const COVER_SNAP_M: f64 = 8.0;
/// Wait for a brief interruption to end before returning to a fixed post
/// (grade D, the same window used for an immediate response in assess).
const RESUME_AFTER_S: f64 = 3.0;
/// Least distance between two men in the assault and on the objective, m. FM 21-100 (1941) and
/// FM 7-10 (1942): men keep their interval and do not bunch, so that one burst or one grenade
/// does not take several (grade C; 3 m is about the radius within which a grenade or a burst
/// that hits one man also hits his neighbour, grade D).
pub(crate) const MIN_SPACING_M: f64 = 3.5;
/// Traversing area fire of a supporting weapon along a linear target: half the width swept
/// either side of the target point, m, and the shift from one burst to the next along it, m
/// (FM 23-45, 1940: distributed fire, the gun traversed between bursts; a section's target is
/// about a squad's frontage; grade D for both figures: ~50 m, ~20 mils at 250 m).
const SUPPORT_TRAVERSE_HALF_M: f64 = 25.0;
/// A casualty who cannot walk drags himself to cover no farther than this, m (`casualty`;
/// grade D: a few body lengths on the elbows under fire).
const CASUALTY_CRAWL_M: f64 = 10.0;
/// The walking wounded go back this far from the threat toward the aid station, m (`casualty`;
/// FM 8-10, 1942: the battalion aid station some hundreds of yards behind the companies; grade D,
/// shortened to what the maps hold).
const AID_BACK_M: f64 = 200.0;
/// The pace a base of fire presumes a clearing party out of its sight makes along the work,
/// m/s: a bay (~10 m) and its traverse every 40 s or so, grenade, burst, rush and search
/// (grade D; Brécourt seed 1 at 133acd7: the leader 58 m along the trench in 200 s).
const CLEAR_PRESUMED_M_S: f64 = 0.25;
/// A supporting MG engages a man seen within this distance beyond its traverse of the target
/// point, m, and off its target only an enemy within SUPPORT_SELF_DEFENCE_M of itself (grade D:
/// the enemy at the point of the assault, and an enemy close enough to rush the gun).
const SUPPORT_REACH_EXTRA_M: f64 = 15.0;
const SUPPORT_SELF_DEFENCE_M: f64 = 100.0;
const SUPPORT_TRAVERSE_STEP_M: f64 = 5.0;
/// Fire over and past comrades out of sight (`friend_in_line`, docs/16 §3.2). A man does not
/// fire where his line of fire passes low over comrades he knows or presumes are out in front,
/// nor where his rounds fall among them: overhead fire only with the line clear of them by
/// OVERHEAD_CLEAR_M + OVERHEAD_CLEAR_PER_M x range (the cone's lowest shots and the aim error:
/// ~3.5 m at 150 m), within a lane of half-width DANGER_LAT_* (base + per metre of range) about
/// the line, to the aim and DANGER_OVER_* past it (the beaten zone). FM 23-55 (1942) and
/// H.Dv. 130/3: overhead fire over own troops only with the cone safely clear of them, else
/// it is lifted or shifted; FM 7-10 (1944): supporting fire is lifted on signal or when the
/// assault nears the objective. Grade C for the rule, D for the figures.
const OVERHEAD_CLEAR_M: f64 = 2.0;
const OVERHEAD_CLEAR_PER_M: f64 = 0.01;
const DANGER_LAT_AUTO: (f64, f64) = (2.0, 0.02);
const DANGER_LAT_AIMED: (f64, f64) = (1.5, 0.012);
const DANGER_OVER_AUTO_M: f64 = 30.0;
const DANGER_OVER_AIMED_M: f64 = 10.0;
/// Comrades who went forward out of sight are presumed where last seen or anywhere along their
/// way since (the line they were last seen moving on), at PRESUMED_PACE_M_S for up to
/// PRESUMED_MAX_M; the way is forgotten after PRESUMED_FOR_S, the place where he was last seen
/// is not (grade D: an attack's advance by rushes and halts; ten minutes of a fight).
const PRESUMED_PACE_M_S: f64 = 1.0;
const PRESUMED_MAX_M: f64 = 300.0;
const PRESUMED_FOR_S: f64 = 600.0;
const PRESUMED_STEP_M: f64 = 10.0;
/// ... and to either side of it by PRESUMED_SPREAD_M_S per second since he was seen, up to
/// PRESUMED_SPREAD_MAX_M (grade D: men in an attack drift and spread across their lane).
const PRESUMED_SPREAD_M_S: f64 = 0.05;
const PRESUMED_SPREAD_MAX_M: f64 = 25.0;

/// The gunner's billet a gun number serves.
fn gunner_billet(role: Billet) -> Option<Billet> { role.traits().assistant_to }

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
    /// Optional coordinated movement needs a current journey. A future
    /// instruction can be held without authorizing movement yet.
    pub advancing_to: Option<V2>,
    /// Friends believed down or wounded.
    pub friends_down: Vec<(PersonId, V2)>,
    /// Friends seen this step.
    pub saw_friends: Vec<(PersonId, V2)>,
    /// Reliable voice reach for a full order or report, m: (normal speech, shout).
    pub reach: (f64, f64),
    /// Reach of a shouted short drill command, m.
    pub cmd_reach: f64,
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
    /// "Halt!": down on a knee where I am, watching my side of the formation, until "Forward!"
    /// or until I see the leader move off (`at`: where he was when the halt was given).
    Halt { since: Time, at: V2 },
}

/// An uncertain bearing can change with each shot heard and as a contact's
/// growing error moves it across the placement threshold. Keep watching
/// immediately, but check a changed direction at the next look before
/// swinging the whole body and weapon. The first alert and renewed incoming
/// fire take effect at once. Even conflicting cues cannot defer a turn for
/// longer than the reflex window (grade D).
struct ThreatTurn {
    bearing: f64,
    followed_at: Time,
    under_fire: bool,
}

impl ThreatTurn {
    fn follow(last: &mut Option<Self>, t: Time, bearing: f64, facing: f64, under_fire: bool) -> bool {
        let check = last.get_or_insert(Self { bearing, followed_at: t, under_fire });
        let follow = angle_diff(bearing, facing).abs() <= TURN_RAD
            || angle_diff(bearing, check.bearing).abs() <= TURN_RAD
            || (under_fire && !check.under_fire) || t - check.followed_at >= UNDER_FIRE_S;
        check.bearing = bearing;
        check.under_fire = under_fire;
        if follow { check.followed_at = t; }
        follow
    }
}

/// The individual layer.
pub struct Individual {
    pub(crate) role: Billet,
    pub(crate) doc: Arc<DoctrineParams>,
    /// Orders heard (e.g. relayed by the squad leader).
    pub(crate) held: Vec<Order>,
    /// Orders overheard, not meant for him, that concern his unit or the units under it: his
    /// leader's orders to the sub-units, his superior's to his leader (docs/31 §9.1). What a
    /// second-in-command knows of the plan beyond his own briefing; adopted when he succeeds.
    pub(crate) noted: Vec<Order>,
    /// He has given his post the word to give itself up (`post_gives_up`).
    pub(crate) gave_post_word: bool,
    /// Launcher against a work (`launcher_on_work`): the contact aimed at and since when, the
    /// last time a work target was held, and whether he took the launcher up for it.
    work_aim: Option<(ContactKey, Time)>,
    work_held_at: Time,
    took_launcher: bool,
    order_task: Option<Task>,
    /// Figures challenged (`IDENT_CHALLENGE`): the contact and when; and whether to call the
    /// challenge this step.
    challenged: Vec<(ContactKey, Time)>,
    challenge_now: bool,
    /// Whistle codes heard, with time.
    pub(crate) codes: Vec<(u8, Time)>,
    seen: VecDeque<MsgId>,
    pub(crate) mode: Mode,
    /// Explicit fire control from commands (OpenFire / CeaseFire).
    fire_perm: Option<bool>,
    /// The rate of the last fire order heard (`Command::FireRate`, docs/31 §11) and when; it
    /// stands until a new rate is ordered (read only with `I7_FIRE_RATE` on).
    pub(crate) fire_rate: Option<(rb_core::c2::FireRate, Time)>,
    /// Rounds of his last trigger pull (an ordered rate counts rounds, not pulls).
    last_rounds: u32,
    /// The sight kept set (docs/31 §13.2, `I9_SIGHT`): the setting on his weapon as he set it, m
    /// (None: none set yet); the last setting ordered (m, 0 the battle sight; when heard; acted
    /// on); when he may next re-set on his own; and the range of the nearest enemy he saw, when,
    /// and how fast it closed (to judge a fast closer).
    pub(crate) sight: Option<f64>,
    pub(crate) sight_order: Option<(f64, Time, bool)>,
    sight_self_at: Time,
    sight_track: Option<(f64, Time, f64)>,
    /// Supporting fire shifted off the objective.
    shifted: bool,
    enemy_bearing: Option<(f64, Time)>,
    order_id: Option<u64>,
    /// A sole waiting order can be selected for the drill before it takes effect.
    order_active: bool,
    /// Last local adjustment requested on this order. Only counts once reached.
    local_place: Option<V2>,
    /// Last interruption of routine station keeping on this order.
    interrupted_at: Time,
    attack_dir: Option<f64>,
    aim: Option<(AimPoint, Time)>,
    last_shot: Time,
    pub(crate) last_grenade: Time,
    last_wounded_call: Time,
    /// Where a walking wounded man is making for (`casualty`): back toward the aid station.
    aid_point: Option<V2>,
    last_t: Time,
    track: Option<V2>,
    track_heading: Option<f64>,
    treated: Vec<(PersonId, f64)>,
    approaching: Option<PersonId>,
    bound_dest: Option<(i64, V2)>,
    /// First fresh position of this leader during the current advance.
    advance_anchor: Option<(PersonId, V2)>,
    last_watch: Option<Option<(f64, f64)>>,
    threat_turn: Option<ThreatTurn>,
    /// Allow unaimed assault fire while moving this step.
    pub(crate) assault_fire: bool,
    pub(crate) reports_in: Vec<InReport>,
    pub(crate) cmds_in: Vec<(PersonId, Command)>,
    /// Where the unit leader was first seen; until he moves, a man without orders holds his
    /// place instead of closing on him.
    leader_anchor: Option<V2>,
    leader_moved: bool,
    /// The man I dress on and where I first perceived him with no orders (`follow`).
    ahead_anchor: Option<(PersonId, V2)>,
    /// My place on the line: ((order id, men on the line), index).
    line_place: Option<((u64, usize), usize)>,
    /// Posture of the fighting position taken this step (kneeling behind a low wall).
    pub(crate) fight_posture: Option<Posture>,
    /// Refusals: a move refused (destination, time), standing refused until, fire refused.
    move_refused: Option<(V2, Time)>,
    /// Treat refused as out of reach, per patient.
    reach_fails: Vec<(PersonId, u32)>,
    stand_refused_until: Time,
    fire_refused: Option<(AimPoint, Time)>,
    /// My prepared fighting position (foxhole) in a defence, once found: (place, posture).
    prepared: Option<(V2, Posture)>,
    prepared_checked: bool,
    /// "Grenade!" warnings heard, and my own throws: (aim point, time by which it has burst).
    pub(crate) grenade_warn: Vec<(V2, Time)>,
    /// Grenades of ours called at a point and when they burst (+0.5 s), kept ENTRY_VOLLEY_S
    /// after (`entry_grenade`).
    entry_volley: Vec<(V2, Time)>,
    /// A grenade I have just thrown, to be announced with the shout: (aim point, time thrown).
    throw_shout: Option<(V2, Time)>,
    /// Blowing a whistle signal until this time (`finish`): the "Grenade!" warning waits for it.
    whistle_until: Time,
    /// Grenades I carried at the start (taken as every man's load) and the throws heard from
    /// each comrade: who in the squad still has grenades, as far as I can tell.
    grenade_load: u32,
    thrown_by: Vec<(PersonId, u32)>,
    /// Enemy grenades a comrade has shouted a warning of: (where, when heard). My own
    /// sightings are in belief (`Belief::incoming`).
    warned: Vec<(V2, Time)>,
    /// Grenades I have reacted to: (where, when I first knew of it), and those I have shouted
    /// a warning of (`incoming`).
    reacted: Vec<(V2, Time)>,
    shouted: Vec<V2>,
    /// My unit leader has reached the objective of the assault order in force.
    on_obj: bool,
    /// The assault order for which I have thrown my grenade into the enemy work before the
    /// entry (`entry_grenade`).
    entry_thrown: Option<u64>,
    /// Bombing the bay before the entry (`bomb_before_entry`): the order, since when I have been
    /// at the lip, and the burst I am waiting on; the order whose entry is bombed (I go in).
    lip: Option<(u64, Time, Option<Time>)>,
    lip_done: Option<u64>,
    /// Clearing drill: the trenches on the map (found once), the direction of the roll, the
    /// last frame (kept a little while when the enemy drops out of sight), my hold point along
    /// the work as one of the lead pair, the burst I am waiting on (place along the work, time
    /// it has burst) and since when I have been at my hold point.
    trench_map: Option<Vec<LinearWork>>,
    pub(crate) clear_dir: Option<bool>,
    clear_last: Option<(Frame, Time)>,
    clear_hold: Option<f64>,
    clear_burst: Option<(f64, Time)>,
    clear_at_hold: Option<Time>,
    /// This decision's precise step into the trench or round a corner, if still the winning move.
    file_step: Option<V2>,
    /// Base of fire: the direction its fire shifts along a work (latched once chosen).
    shift_dir: Option<bool>,
    /// When "shift fire" was taken (`party_front`: from then the party is presumed to work
    /// along the work ahead of the target point).
    shifted_at: Time,
    /// Base of fire: bursts fired in traversing area fire along a work (the gunner's place in
    /// his sweep across the target).
    traverse_k: u32,
    /// Line of fire to an unseen target (area fire, a heard or lost contact): (my place, the
    /// target, when checked, the posture it is clear from: None if masked), and the posture I
    /// must come up to for the current shot if lying down masks it (see `line_of_fire`).
    fire_mask: Option<(V2, V2, Time, Option<Posture>)>,
    fire_up: Option<Posture>,
    /// Pending replies (message, sender, heard well enough to act on, when heard).
    acks: VecDeque<(MsgId, PersonId, bool, Time)>,
    /// Formation last signalled by the leader (overrides the one in the order held, until a new
    /// order is adopted), and movement signals seen or heard but not yet acted on (time due).
    formation_cmd: Option<Formation>,
    signals_due: Vec<(Time, Command)>,
    /// Falling back (docs/10): where to, and when chosen.
    fallback: Option<(V2, Time)>,
    /// Memoised terrain queries and voice reach (exact; performance only).
    memo: TerrainMemo,
    /// Comrades as I last saw them move: (who, where, when, the way he was going), for
    /// presuming where those out of sight are (`friend_in_line`).
    gone: std::collections::BTreeMap<u32, (V2, Time, V2)>,
    /// Keeping touch: since when I have lost the man ahead (None: in touch), the interval I keep
    /// on him since I last closed up to regain him (the distance I could then perceive him at),
    /// and since when I have waited for the man behind (and until when I do not wait again).
    touch_lost: Option<Time>,
    touch_gap: Option<f64>,
    rear_wait: Option<Time>,
    rear_skip_until: Time,
}

impl Individual {
    /// Id of the order in force at the last decision (`current_order`), if any.
    pub fn active_order(&self) -> Option<u64> { self.order_id.filter(|_| self.order_active) }
    /// The way a comrade was going when I last saw him move, if I saw him move.
    pub(crate) fn gone_heading(&self, who: PersonId) -> Option<V2> { self.gone.get(&who.0).map(|g| g.2).filter(|h| *h != V2::ZERO) }
    /// The task of the order in force at the last decision, if any.
    pub(crate) fn order_task(&self) -> Option<&Task> { self.order_task.as_ref() }

    pub fn new(role: Billet, doc: Arc<DoctrineParams>) -> Individual {
        Individual {
            role,
            doc,
            held: Vec::new(),
            noted: Vec::new(),
            gave_post_word: false,
            work_aim: None,
            work_held_at: f64::NEG_INFINITY,
            took_launcher: false,
            order_task: None,
            challenged: Vec::new(),
            challenge_now: false,
            codes: Vec::new(),
            seen: VecDeque::new(),
            mode: Mode::Follow { hurry_until: -1.0 },
            fire_perm: None,
            fire_rate: None,
            last_rounds: 1,
            sight: None,
            sight_order: None,
            sight_self_at: 0.0,
            sight_track: None,
            shifted: false,
            enemy_bearing: None,
            order_id: None,
            order_active: false,
            local_place: None,
            interrupted_at: -INF,
            attack_dir: None,
            aim: None,
            last_shot: -1e9,
            last_grenade: -1e9,
            last_wounded_call: -1e9,
            aid_point: None,
            last_t: 0.0,
            track: None,
            track_heading: None,
            treated: Vec::new(),
            approaching: None,
            bound_dest: None,
            advance_anchor: None,
            last_watch: None,
            threat_turn: None,
            assault_fire: false,
            reports_in: Vec::new(),
            cmds_in: Vec::new(),
            leader_anchor: None,
            leader_moved: false,
            ahead_anchor: None,
            line_place: None,
            fight_posture: None,
            move_refused: None,
            reach_fails: Vec::new(),
            stand_refused_until: -1e9,
            fire_refused: None,
            prepared: None,
            prepared_checked: false,
            grenade_warn: Vec::new(),
            entry_volley: Vec::new(),
            throw_shout: None,
            whistle_until: -1e9,
            grenade_load: 0,
            thrown_by: Vec::new(),
            warned: Vec::new(),
            reacted: Vec::new(),
            shouted: Vec::new(),
            on_obj: false,
            entry_thrown: None,
            lip: None,
            lip_done: None,
            trench_map: None,
            clear_dir: None,
            clear_last: None,
            clear_hold: None,
            clear_burst: None,
            clear_at_hold: None,
            file_step: None,
            shift_dir: None,
            shifted_at: -1e9,
            traverse_k: 0,
            fire_mask: None,
            fire_up: None,
            fallback: None,
            acks: VecDeque::new(),
            formation_cmd: None,
            signals_due: Vec::new(),
            memo: TerrainMemo::default(),
            gone: std::collections::BTreeMap::new(),
            touch_lost: None,
            touch_gap: None,
            rear_wait: None,
            rear_skip_until: f64::NEG_INFINITY,
        }
    }

    fn mark_treated(&mut self, who: PersonId) {
        match self.treated.iter_mut().find(|x| x.0 == who) {
            Some(x) => x.1 = f64::INFINITY,
            None => self.treated.push((who, f64::INFINITY)),
        }
    }

    /// Note the acts the kernel refused: do not repeat a refused move or posture at once, and
    /// do not keep firing through a friend.
    pub(crate) fn on_refused(&mut self, obs: &Observation) {
        let t = obs.t;
        for (act, why) in &obs.me.refused {
            match act {
                Act::Move { to, .. } => self.move_refused = Some((*to, t)),
                Act::Posture(Posture::Standing) => self.stand_refused_until = t + 5.0,
                Act::Fire { at, .. } | Act::Aim(at) if *why == "friend in line of fire" => self.fire_refused = Some((*at, t)),
                // dead, or dressed already: nothing more to do for him
                Act::Treat(who) if *why == "nothing to treat" => self.mark_treated(*who),
                Act::Treat(who) if *why == "patient not within reach" => {
                    let n = match self.reach_fails.iter_mut().find(|x| x.0 == *who) {
                        Some(x) => {
                            x.1 += 1;
                            x.1
                        }
                        None => {
                            self.reach_fails.push((*who, 1));
                            1
                        }
                    };
                    if n >= 3 {
                        self.mark_treated(*who); // cannot get to him where I believe he is
                    }
                }
                Act::ThrowGrenade { .. } => {
                    // nothing thrown, nothing to announce
                    self.throw_shout = None;
                    if *why == "out of throwing range" || *why == "busy" {
                        self.last_grenade = t - 6.0;
                    }
                }
                _ => {}
            }
        }
    }

    pub(crate) fn team(&self) -> Team { self.doc.team_of(self.role) }

    /// Acknowledge an order given to me personally ("Wilco", Report::Ack) or, if I could not
    /// make it out, ask for it again (Report::SayAgain), by voice if the sender is within reach
    /// of a short report; otherwise the sender gets no acknowledgement. Runs before the leader
    /// layers, so the acknowledgement comes before a squad leader briefs his men (FM 7-10,
    /// 1942: orders are acknowledged; grade C as practice, D as timing).
    pub(crate) fn acknowledge(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let t = obs.t;
        // "Halt! Who is there?" (IDENT_CHALLENGE, `assess`): a shout at the figure, heard by his
        // comrades in earshot (to them it is the alarm: rb-senses readiness) and by the figure.
        if self.challenge_now && plan.say.is_none() && can_say(obs) {
            if let Some(&(key, _)) = self.challenged.last() {
                plan.say(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Person(PersonId(key.0)), content: Content::Command(Command::Halt) });
                plan.note(37, "challenging a figure: halt, who is there?");
                return;
            }
        }
        self.acks.retain(|a| t - a.3 <= 20.0);
        if plan.say.is_some() || !can_say(obs) {
            return;
        }
        let Some((id, sender, ok, _)) = self.acks.pop_front() else { return };
        let Some(at) = sit.friend_pos(obs, sender) else { return };
        let reach = (sit.reach.0, sit.cmd_reach.max(sit.reach.1));
        if let Some(ch) = voice_for(obs.me.pos.dist(at), reach) {
            let r = if ok { Report::Ack(id) } else { Report::SayAgain(id) };
            plan.say(Act::Say { channel: ch, to: Addressee::Person(sender), content: Content::Report(r) });
            plan.note(37, if ok { "acknowledging the order" } else { "asking for the order again" });
        }
    }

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
        self.file_step = None;
        self.fight_posture = None;

        let mut cmds: Vec<(PersonId, Command)> = Vec::new();
        let mut flare_codes: Vec<u8> = Vec::new();
        for r in obs.inbox {
            let m = &r.msg;
            if m.sender == me.id || m.sender_side != me.side || self.seen.contains(&m.id) {
                continue;
            }
            self.seen.push_back(m.id);
            if self.seen.len() > 64 {
                self.seen.pop_front();
            }
            // Voice and whistle carry to everyone in earshot: act only on what is meant for me.
            let chain = Some(m.sender) == bv.unit_leader || Some(m.sender) == bv.superior;
            let addressed = match m.to {
                Addressee::Person(p) => p == me.id,
                Addressee::Unit(u) => u == bv.unit || Some(u) == bv.parent_unit,
                Addressee::All => true,
            };
            let to_my_platoon = match m.to {
                Addressee::Unit(u) => u == bv.unit || Some(u) == bv.parent_unit,
                _ => false,
            };
            match &r.understood {
                // "Grenade!" from any comrade: keep clear of where it goes until it has burst
                Content::Command(Command::Grenade { at }) => {
                    self.grenade_warn.push((*at, m.emitted_at + me.grenade_fuse_s + 0.5));
                    self.entry_volley.push((*at, m.emitted_at + me.grenade_fuse_s + 0.5));
                    match self.thrown_by.iter_mut().find(|x| x.0 == m.sender) {
                        Some(x) => x.1 += 1,
                        None => self.thrown_by.push((m.sender, 1)),
                    }
                }
                // "Grenade!" from a comrade who has seen or heard an enemy grenade come down
                Content::Command(Command::Incoming { at }) => self.warned.push((*at, r.at)),
                Content::Command(c) => {
                    // "Get down!" and "Enemy, half right!" from any comrade nearby are heeded:
                    // from a man of my own unit, or one close by (a warning shouted to those
                    // round him; 30 m grade D). A shout from another team 200 m off, half
                    // heard, no longer pins a base of fire at its guns.
                    let nearby = bv.unit_members.contains(&m.sender) || b.friend(m.sender).is_some_and(|f| f.pos.dist(me.pos) <= 30.0);
                    if (chain && addressed) || (nearby && matches!(c, Command::GetDown | Command::Enemy { .. })) {
                        cmds.push((m.sender, *c));
                    }
                }
                // A flare (docs/16 §2.3) from any of our leaders is seen by all: its code is
                // noted (an order held for it comes into force) and a lift of fire is acted on by
                // everyone; its other meanings only from my own leaders.
                Content::Code(code) if m.channel == Channel::Flare => {
                    self.codes.push((*code, t));
                    if let Some(c) = bv.signals.flare_meaning(*code) {
                        if chain || c == Command::ShiftFire {
                            cmds.push((m.sender, c));
                            flare_codes.push(*code);
                        }
                    }
                }
                Content::Code(code) => {
                    // whistle signals only from my own leaders (my platoon's), never another platoon's
                    if chain || to_my_platoon {
                        self.codes.push((*code, t));
                        if let Some(c) = bv.signals.whistle_meaning(*code) {
                            cmds.push((m.sender, c));
                        }
                    }
                }
                // A man who could not make out an order does not act on a wrong one; he follows his
                // leader, and asks for it again if it was meant for him.
                Content::Order(_) if r.quality == rb_core::c2::Reception::Garbled => {
                    if m.to == Addressee::Person(me.id) {
                        self.acks.push_back((m.id, m.sender, false, t));
                    }
                }
                // Overheard, not his: noted if it concerns his unit or a unit under it (the
                // second-in-command keeps himself informed so that he can take command at any
                // time: FM 7-10 (1944) on the company executive and the platoon sergeant; H.Dv.
                // 300 (1933) §§36-37: every leader acts within the intent above him; docs/31 §9.1).
                Content::Order(o) if !addressed => {
                    let mine = o.to == bv.unit || bv.subordinates.iter().any(|s| s.0 == o.to);
                    if mine && crate::company::plan_passes() && !self.noted.iter().any(|h| h.id == o.id) {
                        self.noted.push(o.clone());
                        if self.noted.len() > 32 {
                            self.noted.remove(0);
                        }
                    }
                }
                Content::Order(o) => {
                    if (o.to == bv.unit || Some(o.to) == bv.parent_unit) && !self.held.iter().any(|h| h.id == o.id) {
                        self.held.push(o.clone());
                    }
                    if m.to == Addressee::Person(me.id) {
                        self.acks.push_back((m.id, m.sender, true, t));
                    }
                }
                Content::Report(rep) => self.reports_in.push(InReport { from: m.sender, report: rep.clone() }),
            }
        }
        if self.codes.len() > 32 {
            self.codes.remove(0);
        }
        self.grenade_warn.retain(|w| w.1 > t);
        self.grenade_load = self.grenade_load.max(me.grenades);
        if self.held.len() > 16 {
            self.held.remove(0);
        }
        // An order in execution passes with the command (docs/31 §9.1): a man who has come to
        // lead his unit and holds no order for it takes the orders he heard given to it (to his
        // fallen leader) as his own, and goes on with them.
        if bv.is_leader {
            let task_order = |o: &&Order| o.to == bv.unit && !matches!(o.task, Task::Signal { .. } | Task::Word { .. });
            if !b.orders.iter().chain(self.held.iter()).any(|o| task_order(&o)) {
                let take: Vec<Order> = self.noted.iter().filter(task_order).cloned().collect();
                for o in take {
                    if !self.held.iter().any(|h| h.id == o.id) {
                        self.held.push(o);
                    }
                }
            }
        }

        let order = current_order(obs, &[&b.orders, &self.held], &self.codes);
        let oid = order.as_ref().map(|o| o.id);
        self.order_task = order.as_ref().map(|o| o.task.clone());
        if oid != self.order_id {
            self.order_id = oid;
            self.local_place = None;
            self.approaching = None;
            self.interrupted_at = -INF;
            self.formation_cmd = None;
            self.mode = Mode::Follow { hurry_until: -1.0 };
            self.fire_perm = None;
            self.shifted = false;
            self.bound_dest = None;
            self.advance_anchor = None;
            self.on_obj = false;
            self.clear_dir = None;
            self.clear_last = None;
            self.clear_hold = None;
            self.clear_burst = None;
            self.clear_at_hold = None;
            self.shift_dir = None;
            self.attack_dir = order.as_ref().and_then(|o| match o.task {
                Task::Assault { obj } => Some(bearing(me.pos, obj)),
                _ => None,
            });
        }

        // which way my comrades were going when I last saw them (`friend_in_line`)
        for f in &b.friends {
            if f.who == me.id {
                continue;
            }
            match self.gone.get_mut(&f.who.0) {
                Some(g) if f.at > g.1 => {
                    let d = f.pos - g.0;
                    if d.len() >= 3.0 {
                        *g = (f.pos, f.at, d.norm());
                    } else if f.status == FriendStatus::Down || f.status == FriendStatus::Wounded {
                        g.2 = V2::ZERO;
                    }
                }
                Some(_) => {}
                None => {
                    self.gone.insert(f.who.0, (f.pos, f.at, V2::ZERO));
                }
            }
        }

        // percepts
        let mut near = 0u32;
        let mut hit = false;
        let mut nm_bearing: Option<f64> = None;
        let mut heard_bearing: Option<f64> = None;
        let mut saw_friends = Vec::with_capacity(obs.percepts.len());
        let mut friends_down = Vec::with_capacity(8);
        for p in obs.percepts {
            match p {
                Percept::NearMiss { from_bearing, .. } => {
                    near += 1;
                    if from_bearing.is_some() {
                        nm_bearing = *from_bearing;
                    }
                }
                Percept::Hit { .. } => hit = true,
                Percept::SawFriend { who, pos, down, .. } => {
                    saw_friends.push((*who, *pos));
                    if *down && *who != me.id {
                        friends_down.push((*who, *pos));
                    }
                }
                Percept::HeardShot { bearing, key: Some(k), .. } if b.contact(*k).is_some_and(|c| c.side != Some(me.side)) => heard_bearing = Some(*bearing),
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
        // The challenge (IDENT_CHALLENGE, docs/37 §11.1; docs/42 §30): a man at a post (holding,
        // defending, or with no task), before the fight (no fire at or near him, no enemy shot
        // heard, no enemy known for one), does not fire at a figure he cannot name that is not
        // firing: beyond CHALLENGE_M he watches it; within it he challenges once and fires only
        // if it is still there CHALLENGE_WAIT_S later. "You do not need to challenge if you are
        // certain you have recognized the enemy" (FM 21-100, 1941): a contact known for the
        // enemy is a target as before. Men on the attack are not at a post: "all persons met
        // should be considered unfriendly" (FM 21-75, 1944, par. 19k).
        let at_post = on(&IDENT_CHALLENGE)
            && matches!(self.order_task, None | Some(Task::Halt | Task::Defend { .. }))
            && b.under_fire_at.is_none()
            && heard_bearing.is_none()
            && !b.contacts.iter().any(|c| c.side.is_some_and(|s| s != me.side) && !c.down);
        self.challenge_now = false;
        if at_post { self.challenged.retain(|x| t - x.1 <= CHALLENGE_FORGET_S) } else { self.challenged.clear() }
        for c in b.hostiles(me.side) {
            let d = c.pos.dist(me.pos);
            if t - c.last_seen <= 120.0 || c.visible {
                nearest = nearest.min(d);
            }
            let firing = t - c.last_fired <= 10.0;
            // Only a firer placed well enough to point at is "the threat": in view, or known
            // within PLACED_BEARING_TAN of its range (~20 deg). A heard source +-150 m at 200 m,
            // or one seen minutes ago and since moved who knows where, is "over there": the
            // threat sectors and the bearing of the fire carry that (below). Before, any contact
            // a shot was put down to became the threat however poorly placed, and men faced and
            // reported a point 150 m from any enemy (bocage seed 3, 6:30-10:00).
            let placed = c.visible || c.err_m <= PLACED_BEARING_TAN * d.max(1.0);
            if firing && placed && latest_firer.is_none_or(|(lt, _)| c.last_fired > lt) {
                latest_firer = Some((c.last_fired, c.pos));
            }
            if at_post && c.side.is_none() && !firing {
                if d > CHALLENGE_M || !c.visible {
                    continue;
                }
                match self.challenged.iter().find(|x| x.0 == c.key) {
                    None => {
                        self.challenged.push((c.key, t));
                        self.challenge_now = true;
                        continue;
                    }
                    Some(x) if t - x.1 < CHALLENGE_WAIT_S => continue,
                    _ => {}
                }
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
        } else if let Some(bg) = nm_bearing {
            // a round cracking past him now: that is where it came from
            Some(me.pos + V2::from_angle(bg) * 200.0)
        } else if let Some((bg, sec)) = b.situation.main_threat().filter(|(_, s)| s.intensity >= MAIN_THREAT_MIN && t - s.at <= MAIN_THREAT_FRESH_S) {
            // the quarter most of the fire, heard and seen and read from friends, comes from
            // (docs/04 §3): steadier than the last single report, whose bearing may be 30 deg off
            Some(me.pos + V2::from_angle(bg) * sec.range_m.unwrap_or(200.0).clamp(30.0, 400.0))
        } else if let Some(bg) = b.threat_bearing.or(heard_bearing) {
            Some(me.pos + V2::from_angle(bg) * 200.0)
        } else {
            target.as_ref().map(|tg| tg.pos)
        };
        let threat_bearing = threat.map(|p| bearing(me.pos, p));

        let leader = match bv.unit_leader {
            Some(l) if l != me.id => saw_friends.iter().find(|f: &&(PersonId, V2)| f.0 == l).map(|f| f.1).or_else(|| b.friend(l).map(|f| f.pos)),
            _ => None,
        };
        // Reliable reach from the noise the man hears: speech must clear it by a margin (more
        // for a 15-word order than for a two-word drill command). Without a noise reading,
        // fall back to the firefight / quiet estimate.
        let (reach, cmd_reach) = if me.noise_db.is_finite() && me.noise_db > 0.0 {
            self.memo.reach(me.noise_db)
        } else if last_fire_age < 30.0 {
            ((3.0, 18.0), 25.0)
        } else {
            ((10.0, 60.0), 88.0)
        };

        // Movement signals (formation, halt, forward) are acted on after the man's reaction time
        // (`signal_latency`); the rest at once.
        for (_, c) in &cmds {
            if matches!(c, Command::Formation(_) | Command::Halt | Command::Forward) {
                let mut r = rng_for(obs, 11);
                let due = t + self.doc.signal_latency(bv.proficiency, r.f64());
                self.signals_due.push((due, *c));
            }
        }
        let due: Vec<Command> = self.signals_due.iter().filter(|x| x.0 <= t).map(|x| x.1).collect();
        self.signals_due.retain(|x| x.0 > t);
        for c in due {
            self.apply_command(c, t, order.as_ref(), leader);
        }
        // a flare that brought an order of mine into force (a lift onto a given target) is not
        // also a lift off that order's target
        let lifted_by_order = order.as_ref().is_some_and(|o| matches!(o.trigger, Trigger::OnCode(c) if flare_codes.contains(&c)));
        for (_, c) in &cmds {
            if matches!(c, Command::Formation(_) | Command::Halt | Command::Forward) {
                continue;
            }
            if lifted_by_order && *c == Command::ShiftFire {
                continue;
            }
            self.apply_command(*c, t, order.as_ref(), leader);
        }
        self.cmds_in = cmds;

        // Re-evaluate every decision. A signal or phase line can release the same order id
        // without changing the underlying drill or resetting a movement in progress.
        self.order_active = order.as_ref().is_some_and(|o| trigger_met(o, obs, &self.codes));
        let advancing_to = order.as_ref().and_then(|o| match o.task {
            Task::Move { to, .. } | Task::Assault { obj: to } if self.order_active => Some(to),
            _ => None,
        });
        if advancing_to.is_none() || !matches!(self.mode, Mode::Bounding { .. })
            || self.advance_anchor.is_some_and(|(id, _)| Some(id) != bv.unit_leader)
        {
            self.advance_anchor = None;
        }
        Sit {
            advancing_to,
            under_fire: last_fire_age <= UNDER_FIRE_S,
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
            cmd_reach,
        }
    }

    fn apply_command(&mut self, c: Command, t: Time, order: Option<&Order>, leader: Option<V2>) {
        match c {
            Command::GetDown => self.mode = Mode::HoldDown { since: t },
            Command::Advance => {
                if !matches!(self.mode, Mode::Bounding { .. }) {
                    self.mode = Mode::Bounding { since: t };
                    self.bound_dest = None;
                    self.advance_anchor = None;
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
            Command::FireRate(r) => self.fire_rate = Some((r, t)),
            Command::Sight(m) => self.sight_order = Some((m as f64, t, false)),
            Command::ShiftFire => {
                if !self.shifted {
                    self.shifted_at = t;
                }
                self.shifted = true;
            }
            Command::Enemy { bearing } => self.enemy_bearing = Some((bearing, t)),
            Command::FallBack => self.mode = Mode::FallBack { since: t },
            Command::Rally | Command::OnMe => self.mode = Mode::Rally { since: t },
            Command::Grenade { .. } | Command::Incoming { .. } => {}
            Command::Formation(f) => self.formation_cmd = Some(f),
            Command::Halt => self.mode = Mode::Halt { since: t, at: leader.unwrap_or(V2::ZERO) },
            Command::Forward => {
                if matches!(self.mode, Mode::Halt { .. }) {
                    self.mode = Mode::Follow { hurry_until: -1.0 };
                }
            }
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
            // in position the line faces the enemy; on the way there it heads for the position
            match o.task {
                Task::Defend { pos, facing } => return if from.dist(pos) > POSITION_REACH_M { bearing(from, pos) } else { facing },
                Task::SupportByFire { pos, target } => return if from.dist(pos) > POSITION_REACH_M { bearing(from, pos) } else { bearing(pos, target) },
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
            // the "Forward!" missed: the leader is seen going on (a cue observed, docs/04 §6.2)
            Mode::Halt { at, .. } if sit.leader.is_some_and(|lp| lp.dist(at) > 2.0 * d) => self.mode = Mode::Follow { hurry_until: -1.0 },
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
        // My leader has reached the objective of the assault and I went in with him ("follow
        // me"): clear the work it lies on, then consolidate. Men still bounding (the squad's
        // base of fire) keep covering until called forward.
        if let Some(Task::Assault { obj }) = sit.order.as_ref().map(|o| o.task.clone()) {
            if lp.dist(obj) <= 12.0 && matches!(self.mode, Mode::Assaulting { .. } | Mode::Follow { .. }) {
                self.on_obj = true;
            }
            // (the drill has its own postures: a "get down!" does not stop it)
            if self.on_obj && matches!(self.mode, Mode::Assaulting { .. } | Mode::Follow { .. } | Mode::HoldDown { .. }) {
                self.on_objective(obs, sit, plan, obj, lp, k, d);
                return;
            }
        }
        match self.mode {
            Mode::Halt { .. } => self.halt(sit, plan, heading, k),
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
                if let Some(obj) = obj {
                    if self.entry_grenade(obs, sit, plan, obj) {
                        return;
                    }
                }
                match obj {
                    Some(obj) if lp.dist(obj) <= 12.0 => self.consolidate(obs, sit, plan, obj, k, d),
                    Some(obj) => {
                        // Each man rushes his own lane onto the objective: his place in a line
                        // abreast, set off from the leader across the line of the assault but
                        // carried onto the objective, so that the assault goes on when the
                        // leader is hit or pinned. The assault, once launched, is pressed home
                        // (FM 7-10, 1944, the assault: the men close with the enemy without halting;
                        // grade C). Before, each man kept station on the leader where he lay, and a
                        // pinned leader stopped his whole team 7-15 m short (cqb-pair: the second
                        // man lay down beside him, steady, for the rest of the fight).
                        let h = bearing(lp, obj);
                        let off = formation_offset(Formation::Line, k, (d * 0.6).max(MIN_SPACING_M + 1.0));
                        let lane = to_world(obj, h, V2::new(0.0, off.y));
                        // abreast of the leader while he is going, never behind where he lies
                        let abreast = to_world(lp, h, off);
                        let ahead = (abreast - me.pos).dot(V2::from_angle(h)) > 1.0 && sit.leader.is_some_and(|_| self.leader_going(obs));
                        let mut to = if ahead { abreast } else { lane };
                        // A wall across my lane short of the objective (a hedgerow between the
                        // assault position and the enemy) is passed at its gap on the way to the
                        // objective itself, not taken for my place: a lane point just beyond a
                        // hedge is read by the body as "at the hedge" (kernel `walls`, NEAR_M),
                        // and at Brécourt a man of the team ran north along the wrong side of the
                        // N-S hedgerow to its corner and lay there 20 s while the others went in
                        // through the gate one by one (seed 4). Grade C: the assault goes onto the
                        // objective by the way open to it (FM 7-10, 1944; the bocage gaps, docs/03).
                        // A lateral leg around an obstacle can make the old
                        // station appear reachable again. Keep the active route
                        // until arrival in the destination area or interruption.
                        let en_route = me.moving_to == Some(obj) && me.pos.dist(obj) > WALL_SHORT_OF_M;
                        if obs.map.rules.walls_block && (en_route || wall_short_of(obs.map, me.pos, to, obj)) {
                            to = obj;
                        }
                        // into the cut if the objective lies in one (`squad::assault`, Final)
                        if in_cut(obs.map, obj) && !in_cut(obs.map, me.pos) && me.pos.dist(obj) <= 12.0 {
                            if let Some(e) = crate::ground::step_into_cut(obs.map, me.pos, 8.0) {
                                if me.pos.dist(e) <= LIP_NEAR_M && self.bomb_before_entry(obs, sit, plan, e, obj) {
                                    return;
                                }
                                to = e;
                            }
                        }
                        plan.go(to, Pace::Rush, 75, "final assault: rushing in with the leader");
                        self.assault_fire = true;
                    }
                    None => {
                        let slot = to_world(lp, heading, formation_offset(Formation::Line, k, (d * 0.6).max(MIN_SPACING_M + 1.0)));
                        plan.go(slot, Pace::Rush, 75, "final assault: rushing in with the leader");
                        self.assault_fire = true;
                    }
                }
            }
            Mode::Follow { hurry_until } => {
                self.follow(obs, sit, plan, lp, heading, k, t < hurry_until);
                // on the march, an enemy in sight within my opening range: down and engage
                // (immediate action; the leader's "get down" follows)
                let marching = matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Move { .. }) | None);
                let range = me.weapon.map_or(150.0, |c| self.doc.open_range_m(c, false).max(150.0));
                if marching && sit.target.as_ref().is_some_and(|tg| tg.visible && tg.dist <= range) {
                    plan.stay(45, "enemy in sight: down and engaging");
                    plan.set_posture(45, Posture::Prone);
                }
            }
        }
    }

    /// Is my leader, as I last saw him, up and going (not pinned, wounded or down)?
    fn leader_lost(&self, obs: &Observation) -> bool {
        obs.billet.unit_leader.filter(|&l| l != obs.me.id).is_some_and(|l| obs.belief.friend(l).is_none_or(|f| f.status != FriendStatus::Ok || obs.t - f.at > LEADER_LOST_S))
    }

    fn leader_going(&self, obs: &Observation) -> bool {
        obs.billet.unit_leader.and_then(|l| obs.belief.friend(l)).is_none_or(|f| f.status == FriendStatus::Ok)
    }

    /// On the objective of an assault: if it lies on a linear work with the enemy still along
    /// it, the clearing drill (see `clearing`); else consolidation.
    #[allow(clippy::too_many_arguments)]
    fn on_objective(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, obj: V2, lp: V2, k: usize, d: f64) {
        match self.clear_frame(obs, lp, obj) {
            Some(f) => self.clear_drill(obs, sit, plan, &f, lp),
            None => {
                self.clear_hold = None;
                self.clear_burst = None;
                self.clear_at_hold = None;
                self.consolidate(obs, sit, plan, obj, k, d.max(MIN_SPACING_M + 1.0));
                self.keep_spacing(obs, sit, plan);
            }
        }
        // The clearing drill already specifies the file interval and
        // which pair waits. A general dispersal order here made a man
        // reverse every half-second between his place and a clear gap.
    }

    /// The clearing frame seen from `reference` (the clearing party's leader). When the enemy
    /// drops out of sight for a moment the last frame is kept a few seconds (without an enemy
    /// to bound toward).
    pub(crate) fn clear_frame(&mut self, obs: &Observation, reference: V2, obj: V2) -> Option<Frame> {
        let t = obs.t;
        let dir = self.clear_dir;
        let tr = self.trench_map.get_or_insert_with(|| trenches(obs.map));
        match clearing::frame(obs, tr, reference, obj, dir) {
            Some((f, dir)) => {
                self.clear_dir = Some(dir);
                self.clear_last = Some((f, t));
                Some(f)
            }
            None => match self.clear_last {
                Some((f, at)) if t - at <= 8.0 && f.work.holds(reference, 8.0, 10.0) => Some(Frame { enemy_s: INF, ..f }),
                // An enemy trench is presumed held bay by bay until cleared: men crouched below
                // its parapet behind a traverse are not seen, yet the drill grenades the next bay
                // before rushing it (FM 21-100, 1941; FM 7-10, 1944: clearing a trench; grade C).
                // Once the enemy has been seen on the work the party presumes him in the next bay
                // ahead, within reach of the objective, until the work is cleared to that reach.
                // (Before, the presumption ran out CLEAR_PRESUME_S = 120 s after the last man was
                // seen: a party that had cleared a few bays and lost sight of the enemy crouched
                // behind the next traverse stopped for good and consolidated at the point of
                // entry, while one that had seen nobody cleared on; at Brécourt the team lay for
                // minutes at the trench end, 20-30 m from the rest of the Gruppe, which then shot
                // it from its bays.)
                Some((f, _)) if f.work.trench && f.work.holds(reference, 8.0, 10.0) => {
                    let s_ref = f.work.along(reference);
                    let s = s_ref + clearing::PRESUMED_AHEAD_M;
                    (s < f.work.len() && s - f.work.along(obj) <= clearing::CLEAR_REACH_M).then_some(Frame { enemy_s: s, ..f })
                }
                // Arriving at the objective of an assault on a trench with no enemy in sight in it:
                // the trench is presumed held from the point of entry onward (the enemy crouched
                // below the parapet is not seen until one is in the cut with him), and the party
                // clears it away from the end it is nearer to (FM 7-10, 1944: a trench entered is
                // cleared from the point of entry; grade C).
                None => {
                    let work = tr.iter().filter(|w| w.trench && w.holds(obj, 6.0, 3.0) && w.holds(reference, 8.0, 10.0)).min_by(|x, y| x.lateral(obj).total_cmp(&y.lateral(obj))).copied()?;
                    let toward_b = work.along(reference) <= 0.5 * work.len();
                    let w = if toward_b { work } else { work.flipped() };
                    let s = w.along(reference) + clearing::PRESUMED_AHEAD_M;
                    if s >= w.len() || s - w.along(obj) > clearing::CLEAR_REACH_M {
                        return None;
                    }
                    let f = Frame { work: w, enemy_s: s };
                    self.clear_dir = Some(toward_b);
                    self.clear_last = Some((f, t));
                    Some(f)
                }
                _ => None,
            },
        }
    }

    /// Grenades a comrade still has, as far as I can tell: the load I started with, less the
    /// throws I heard him announce.
    fn grenades_left(&self, obs: &Observation, who: PersonId) -> u32 {
        if who == obs.me.id {
            return obs.me.grenades;
        }
        self.grenade_load.saturating_sub(self.thrown_by.iter().find(|x| x.0 == who).map_or(0, |x| x.1))
    }

    /// The clearing party as I see it: the lead pair (the first two able men of the unit, in
    /// roster order: the leader names them, and every man knows who they are) and the others,
    /// who follow the leader in file. The unit leader is in neither. A man of the pair who is
    /// hit or pinned is replaced by the next.
    pub(crate) fn clear_roster(&self, obs: &Observation) -> (Vec<PersonId>, Vec<PersonId>) {
        let b = obs.billet;
        let me = obs.me;
        let able = |m: PersonId| {
            if m == me.id {
                // pinned in the cut he keeps his part in the drill (see `reflex`)
                matches!(me.nerve, NerveState::Steady | NerveState::Shaken) || (me.nerve == NerveState::Pinned && in_cut(obs.map, me.pos))
            } else {
                obs.belief.friend(m).is_none_or(|f| f.status == FriendStatus::Ok || (f.status == FriendStatus::Pinned && obs.t - f.at > 30.0))
            }
        };
        let mut men: Vec<PersonId> = b.unit_members.iter().copied().filter(|&m| Some(m) != b.unit_leader && Self::alive(obs, m)).filter(|&m| m == me.id || obs.belief.friend(m).is_none_or(|f| f.status != FriendStatus::Wounded)).collect();
        // The assistant leader is not named to the lead pair: he keeps the rear of the party and
        // takes over if the leader falls (FM 7-10, 1944: the assistant squad leader at the rear
        // of the squad; grade C). Before, being second in the roster, he led the clearing at
        // Brécourt with his rifle while the team's Thompson men followed in file behind him.
        let asl = |m: &PersonId| b.member_roles.iter().any(|x| x.0 == *m && x.1.traits().assistant_leader);
        men.sort_by_key(|m| asl(m));
        let pair: Vec<PersonId> = men.iter().copied().filter(|&m| able(m)).take(2).collect();
        let rest = men.into_iter().filter(|m| !pair.contains(m)).collect();
        (pair, rest)
    }

    /// My part in the clearing drill (see `clearing`). The lead pair holds a few metres ahead
    /// of the leader; one of them (whoever has more grenades left) throws into the stretch
    /// ahead and shouts; both wait for the burst and then rush to just short of it, firing; the
    /// next bound follows. The others follow the leader in file, covering along the work.
    fn clear_drill(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, f: &Frame, lp: V2) {
        use clearing::*;
        let me = obs.me;
        let t = obs.t;
        let w = f.work;
        let s_me = w.along(me.pos);
        let s_lp = w.along(lp);
        let ahead = w.dir().angle();
        plan.watch = Some(Some((ahead, 0.5)));
        if sit.target.is_none() {
            plan.face = Some(ahead);
        }
        // in a trench a man fights crouched below its parapet; along a bank lying at its foot
        let low = if w.trench { Posture::Kneeling } else { Posture::Prone };
        let (pair, rest) = self.clear_roster(obs);
        if let Some(i) = pair.iter().position(|&m| m == me.id) {
            let i = i as f64;
            // the burst we wait on: a grenade announced into the work ahead of me
            for &(at, until) in &self.grenade_warn {
                let s_at = w.along(at);
                if w.holds(at, 6.0, 5.0) && s_at > s_me && s_at - s_me <= 30.0 && self.clear_burst.is_none_or(|(_, u)| until > u) {
                    self.clear_burst = Some((s_at, until));
                }
            }
            let mut hold = *self.clear_hold.get_or_insert(s_lp + LEADER_GAP_M + PAIR_GAP_M * (1.0 - i));
            if let Some((s_at, until)) = self.clear_burst {
                if t < until {
                    plan.stay(75, "clearing: down, waiting for the grenade to burst");
                    plan.set_posture(75, low);
                    self.clear_at_hold = None;
                    return;
                }
                // it has burst: rush the stretch
                hold = hold.max(s_at - SHORT_OF_BURST_M - PAIR_GAP_M * i);
                self.clear_burst = None;
            }
            hold = hold.min(w.len());
            self.clear_hold = Some(hold);
            // never past the nearest enemy: close up to him and fight
            let target = hold.min((f.enemy_s - 2.0 - PAIR_GAP_M * i).max(s_me.min(hold)));
            let spot = w.point_in(obs.map, target);
            if !at_spot(obs.map, me.pos, spot) {
                // flat out into the burst, no slowing for assault fire at the suspected places:
                // the grenade's shock is the suppression and lasts only seconds (an enemy in
                // sight is still fired at, `weapon`)
                plan.go(spot, Pace::Rush, 75, "clearing: rushing the next stretch of the work");
                // ... but an enemy in sight along the work is fired at as the pair goes in: the
                // rush is made firing from the hip (FM 7-10, 1944, and FM 21-100, 1941: the
                // bay is rushed as the grenade bursts, the leading men firing as they go; grade
                // C). Before, the pair's rush carried no fire at all (`weapon` fires on the move
                // only with assault fire), so a pair closing on a German SMG gunner 5 m along
                // the first bay at Brécourt rushed at him for up to 20 s without a shot while he
                // shot them down (seed 2: 15 hits at 4-8 m, none in return).
                self.assault_fire = sit.target.as_ref().is_some_and(|tg| tg.visible && tg.dist <= CLEAR_RUSH_FIRE_M);
                self.clear_at_hold = None;
                return;
            }
            plan.stay(75, "clearing: lead pair, covering along the work");
            plan.set_posture(75, low);
            let since = *self.clear_at_hold.get_or_insert(t);
            if !f.enemy_s.is_finite() || hold - s_lp > PAIR_LEASH_M || t - since < 1.0 {
                return;
            }
            let mine = me.grenades;
            let theirs = pair.iter().copied().find(|&m| m != me.id).map_or(0, |m| self.grenades_left(obs, m));
            // whose turn: more grenades left throws; even, the front man; nobody, then either
            let my_turn = mine > theirs || (mine == theirs && i == 0.0) || t - since >= 6.0;
            let front = hold + PAIR_GAP_M * i;
            // An enemy round the next traverse (the line from my eye, crouched, to a man crouched
            // where he is believed runs into its earth): the grenade goes over the traverse into
            // his bay before the pair rounds it, however close he is, since the traverse shields
            // the thrower (FM 21-100, 1941, and FM 7-10, 1944, trench clearing: grenade the next
            // bay, rush it on the burst; grade C). Without a traverse between, not closer than
            // MIN_THROW_M (the thrower would be in the burst).
            let round_traverse = w.trench && w.traversed && f.enemy_s.is_finite() && {
                let crouched = |q: V2| q.with_z(obs.map.base_z(q, Posture::Kneeling) + Posture::Kneeling.eye_height_m());
                obs.map.sight(crouched(me.pos), crouched(w.point_in(obs.map, f.enemy_s))).blocked
            };
            let min_gap = if round_traverse { CUT_MIN_THROW_M } else { MIN_THROW_M };
            if mine > 0 && my_turn && t - self.last_grenade >= 6.0 && f.enemy_s - s_me >= min_gap {
                // (lying, as a wounded man of the pair does, only as far as a prone throw: the
                // kernel refuses a longer one, and the refusal clears the 6 s wait, so he asked
                // again every step, 274 times in Brécourt seed 4)
                let reach = if me.posture == Posture::Prone { self.prone_reach(obs) } else { self.doc.standing_throw_m * me.capacities.weapon_handling().max(0.3) };
                // in a trench with traverses, into the next bay (the traverse shields the thrower);
                // in a straight work, beyond the fragment danger radius
                let ahead = if w.trench && w.traversed { TRAVERSE_THROW_AHEAD_M } else { THROW_AHEAD_M };
                let mut s_at = (front + ahead).min(s_me + reach - 1.0);
                if round_traverse {
                    // into his bay, not the one beyond
                    s_at = s_at.min(f.enemy_s + 1.0).max(s_me + min_gap);
                }
                let at = w.point_in(obs.map, s_at);
                if !self.friend_in_burst(obs, at, at.dist(me.pos)) {
                    plan.grenade = Some(at);
                    self.last_grenade = t;
                    plan.stay(80, "clearing: grenade into the next stretch");
                }
            } else if mine == 0 && theirs == 0 && t - since >= 3.0 + THROWER_WAIT_S {
                // no grenades left in the pair, and none from the throwers behind it: bound with
                // fire alone
                self.clear_hold = Some(hold + BARE_BOUND_M);
            }
            return;
        }
        self.clear_hold = None;
        self.clear_burst = None;
        // the others: in file behind the leader, staggered across the trench floor
        let j = rest.iter().position(|&m| m == me.id).unwrap_or(rest.len());
        let s = s_lp - FILE_GAP_M * (j as f64 + 1.0);
        if w.trench && s < 0.0 {
            // No room yet. Queue at whole file intervals short of the mouth on each man's
            // approach. Never send a man back to fill a gap or out of cover to join the queue.
            let mouth = w.point_in(obs.map, 0.0);
            let wait = (-s / FILE_GAP_M).ceil() * FILE_GAP_M;
            let dug = in_cut(obs.map, me.pos);
            let to = mouth + (me.pos - mouth).norm() * wait;
            if me.pos.dist(mouth) > wait + SPOT_M && !dug && !sit.under_fire && !in_cut(obs.map, to)
                && self.memo.prepared_position(obs.map, me.pos, sit.threat_bearing.unwrap_or(ahead)).is_none()
                && !rb_core::nav::crosses_wall(obs.map, me.pos, to) && !rb_core::nav::leg_blocked(obs.map, me.pos, to)
            {
                plan.go(to, Pace::Quick, 72, "clearing: closing up short of the trench entrance");
                self.assault_fire = true;
            } else {
                plan.stay(72, "clearing: waiting for room in the trench");
                plan.set_posture(72, if dug { Posture::Kneeling } else { Posture::Prone });
            }
            if dug && j < CLEAR_THROWERS_IN_FILE && me.pos.dist(mouth) <= SPOT_M {
                self.thrower_grenade(obs, sit, plan, f, &pair, j);
            } else {
                self.clear_at_hold = None;
            }
            return;
        }
        let spot = if w.traversed {
            w.point_in(obs.map, s)
        } else if w.trench {
            // Leave room for shoulders and the last fraction of a step on either lip.
            let p = w.point(s);
            let side = obs.map.excavation_at(p).map_or(0.0, |e| (0.5 * e.width_m - 0.35).clamp(0.0, 0.25));
            p + w.dir().perp() * if j % 2 == 0 { side } else { -side }
        } else {
            w.point(s)
        };
        let dist = me.pos.dist(spot);
        if w.traversed && !in_cut(obs.map, spot) {
            plan.stay(72, "clearing: waiting for a place in the trench");
            plan.set_posture(72, if in_cut(obs.map, me.pos) { low } else { Posture::Prone });
            self.clear_at_hold = None;
        } else if !at_spot(obs.map, me.pos, spot) {
            let to = if w.traversed { file_leg(obs.map, me.pos, spot) } else { spot };
            if w.trench && (to != spot || dist <= 1.0) {
                self.file_step = Some(to);
            }
            plan.go(to, if dist > 8.0 { Pace::Rush } else { Pace::Quick }, 72, "clearing: following along the work, covering ahead");
            self.assault_fire = true;
            self.clear_at_hold = None;
        } else {
            plan.stay(72, "clearing: in file along the work, covering ahead");
            plan.set_posture(72, low);
            if j < CLEAR_THROWERS_IN_FILE {
                self.thrower_grenade(obs, sit, plan, f, &pair, j);
            }
        }
    }

    /// A thrower in file behind the lead pair. The grenades of a clearing party are carried by
    /// its throwers and carriers, not by the leading pair, who go first with rifle and bayonet:
    /// the throwers, close behind them, throw over them into the next bay and the pair rushes it
    /// on the burst ([SS-Bombers] (1916) paras. 4 and 8: Nos. 1-2 bayonet men, 3-4 throwers,
    /// 6-7 carriers; SS 143 (1917): the bombers follow the leading bayonet men; FM 21-100
    /// (1941): grenades thrown into the next bay ahead of the men who rush it; grade C). Before,
    /// only the pair threw: a 1916 bombing squad's throwers and carriers, holding 40 of its 48
    /// bombs, followed in file and threw almost none (raid-1916 seeds 1-2: 29 British throws in
    /// all against 34 German), and once the pair's own were gone it bounded with fire alone.
    /// No man knows his comrades' grenades exactly, so the rule is by turn, not by count: one of
    /// the first CLEAR_THROWERS_IN_FILE men in file, at his place, throws over the pair into the
    /// stretch ahead of its front man when no grenade has been announced into the work ahead for
    /// THROWER_WAIT_S (the first of them first; the second after a further THROWER_WAIT_S).
    fn thrower_grenade(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, f: &Frame, pair: &[PersonId], j: usize) {
        use clearing::*;
        let me = obs.me;
        let t = obs.t;
        let w = f.work;
        let since = *self.clear_at_hold.get_or_insert(t);
        if me.grenades == 0 || !f.enemy_s.is_finite() || t - self.last_grenade < THROWER_WAIT_S {
            return;
        }
        // a grenade announced into the work ahead lately: the pair is waiting on it or rushing it
        let s_me = w.along(me.pos);
        let quiet_since = self.grenade_warn.iter().filter(|&&(at, _)| w.holds(at, 6.0, 5.0) && w.along(at) > s_me).map(|&(_, until)| until).fold(since, f64::max);
        if t - quiet_since < THROWER_WAIT_S * (j as f64 + 1.0) {
            return;
        }
        let Some(front) = pair.iter().filter_map(|&m| sit.friend_pos(obs, m)).map(|p| w.along(p)).max_by(f64::total_cmp) else { return };
        if front <= s_me {
            return;
        }
        let reach = self.doc.standing_throw_m * me.capacities.weapon_handling().max(0.3);
        let ahead = if w.trench && w.traversed { TRAVERSE_THROW_AHEAD_M } else { THROW_AHEAD_M };
        let s_at = (front + ahead).min(f.enemy_s + 1.0).min(s_me + reach - 1.0).min(w.len());
        if s_at - front < CUT_MIN_THROW_M {
            return;
        }
        let at = w.point_in(obs.map, s_at);
        if !self.friend_in_burst(obs, at, at.dist(me.pos)) {
            plan.grenade = Some(at);
            self.last_grenade = t;
            plan.stay(80, "clearing: thrower, grenade over the leading pair into the next stretch");
        }
    }

    /// Keep at least `MIN_SPACING_M` from the nearest comrade in sight while holding a place
    /// on the objective (step apart, directly away from him).
    fn keep_spacing(&self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let me = obs.me;
        let prio = match plan.motion {
            Some((Motion::Stay, p)) => p.saturating_add(1),
            None => 30,
            _ => return,
        };
        if prio >= 85 || plan.grenade.is_some() || plan.treat.is_some() {
            return;
        }
        let down = |w: PersonId| sit.friends_down.iter().any(|d| d.0 == w);
        let near = sit
            .saw_friends
            .iter()
            .filter(|(w, p)| *w != me.id && !down(*w) && p.dist(me.pos) < MIN_SPACING_M)
            .min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)).then(a.0.cmp(&b.0)))
            .copied();
        if let Some((who, p)) = near {
            let mut away = (me.pos - p).norm();
            if away == V2::ZERO {
                away = V2::from_angle(me.facing + if me.id < who { PI / 2.0 } else { -PI / 2.0 });
            }
            let to = me.pos + away * (MIN_SPACING_M - p.dist(me.pos) + 0.5);
            // In a trench he steps apart along it, not out over the parapet: stepping straight
            // away from a comrade across a 1.2 m cut left men of the clearing party lying on the
            // parapet a metre from the enemy in the bay, where they could neither get into it
            // nor fire into it (Brécourt replays, 2026-12-09).
            let to = if in_cut(obs.map, me.pos) {
                match obs.map.snap_into_cut(to, 3.0) {
                    Some(q) if q.dist(me.pos) > 0.3 => q,
                    _ => return,
                }
            } else {
                to
            };
            plan.go(to, Pace::Quick, prio, "spacing: too close to a comrade");
        }
    }

    /// Grenade warning (FM 21-100; FM 23-30, 1944): a man who hears "Grenade!" from a comrade
    /// keeps out of the burst until it has gone off: inside the danger radius with no cover
    /// between him and the burst he drops flat where he is; outside it he does not move into
    /// it (any move that would take him within it waits).
    pub(crate) fn grenade_caution(&mut self, obs: &Observation, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        self.grenade_warn.retain(|w| w.1 > t);
        if self.grenade_warn.is_empty() || me.nerve == NerveState::Broken {
            return;
        }
        if matches!(plan.motion, Some((_, p)) if p >= 90) {
            return;
        }
        for &(at, _) in &self.grenade_warn {
            let d = me.pos.dist(at);
            let exposed = d < me.grenade_danger_m && Self::burst_reaches(obs, at, me.pos, me.posture);
            if exposed {
                plan.stay(85, "grenade! down, clear of the burst");
                plan.set_posture(85, Posture::Prone);
                return;
            }
            if let Some((Motion::Go(to, _), _)) = plan.motion {
                if point_segment(at, me.pos, to).0 < me.grenade_danger_m {
                    plan.stay(85, "grenade warning: holding clear of the burst");
                }
            }
        }
    }

    /// Consolidation (FM 7-10, 1942: reorganize on the objective, using the enemy's own
    /// positions): if the objective lies on a linear work (trench parapet, bank, wall), the line
    /// is laid along it and each man takes the near side of it as cover; else a line across the
    /// attack direction.
    fn consolidate(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, obj: V2, k: usize, d: f64) {
        let mut facing = self.attack_dir.unwrap_or(obs.me.facing);
        let fwd = V2::from_angle(facing);
        let work = obs
            .map
            .walls
            .iter()
            .filter(|w| w.height_m >= 0.5 && w.a.dist(w.b) >= 10.0)
            .filter(|w| point_segment(obj, w.a, w.b).0 <= 6.0 && (w.b - w.a).norm().perp().dot(fwd).abs() >= 0.5)
            .min_by(|a, b| point_segment(obj, a.a, a.b).0.total_cmp(&point_segment(obj, b.a, b.b).0));
        if let Some(w) = work {
            let n = (w.b - w.a).norm().perp();
            facing = if n.dot(fwd) >= 0.0 { n.angle() } else { (-n).angle() };
        }
        let slot = to_world(obj, facing, formation_offset(Formation::Line, k, d));
        // the enemy's own dug positions first: a place in his trench or holes near my slot
        let dug = obs.map.snap_into_cut(slot, 4.0);
        let (spot, posture) = if let Some(c) = dug {
            (c, Posture::Standing)
        } else if work.is_some() {
            let (s, p, _) = self.memo.fighting_spot(obs.map, slot, facing, COVER_SNAP_M);
            (s, p)
        } else {
            (slot, Posture::Prone)
        };
        if obs.me.pos.dist(spot) > 2.0 && !self.hold_adjustment(obs, sit, spot) {
            plan.go(spot, Pace::Quick, 40, "consolidate: taking a place on the objective");
        } else {
            plan.stay(40, "consolidate: holding the objective");
            plan.set_posture(40, posture);
            self.fight_posture = Some(posture);
        }
        plan.watch = Some(Some((facing, 0.8)));
    }

    /// Billets of my unit's members (from the billet view; if the kernel gave none, everyone
    /// but me is taken for a rifleman).
    fn roles(&self, obs: &Observation) -> Vec<(PersonId, Billet)> {
        let b = obs.billet;
        if !b.member_roles.is_empty() {
            return b.member_roles.clone();
        }
        b.unit_members.iter().map(|&m| (m, if m == obs.me.id { b.role } else { Billet::Rifleman })).collect()
    }

    fn alive(obs: &Observation, p: PersonId) -> bool {
        p == obs.me.id || obs.belief.friend(p).is_none_or(|f| f.status != FriendStatus::Down)
    }

    /// The gunner a gun number serves, found by billet (None if I am no gun number, or the
    /// gunner is down or is the acting leader).
    /// A unit with several guns (an MG section of two crews) pairs its gun numbers with the
    /// guns in roster order: the k-th assistant serves the k-th gun (each crew is told off to its
    /// own gun: FM 23-45, 1940, M1919 squad of gunner, assistant and ammunition bearers; German
    /// MG-Trupp of Schütze 1–3, H.Dv. 130/2a; grade B/C). Without it every assistant of a
    /// two-gun section crowded the first gun and lay in its line of fire. If my gun is down or
    /// its gunner leads the unit, I go to any gun still manned.
    fn my_gunner(&self, obs: &Observation, roles: &[(PersonId, Billet)], role: Billet, who: PersonId) -> Option<PersonId> {
        let g = gunner_billet(role)?;
        let usable = |p: PersonId| p != who && Some(p) != obs.billet.unit_leader && Self::alive(obs, p);
        let k = roles.iter().filter(|(_, r)| *r == role).position(|(p, _)| *p == who);
        let guns: Vec<PersonId> = roles.iter().filter(|(_, r)| *r == g).map(|x| x.0).collect();
        if let Some(&mine) = k.and_then(|k| guns.get(k)) {
            if usable(mine) {
                return Some(mine);
            }
        }
        guns.into_iter().find(|&p| usable(p))
    }

    /// My place on the unit's line through `pos`, spread ACROSS the facing over `frontage` m.
    /// The leader takes the centre; the German MG stands next to him (the Gruppe fights around
    /// the MG), the US BAR on a flank; the others keep their order from left to right as they
    /// stand, so nobody crosses the line. Gun numbers are not on the line: they stay by the gun.
    fn line_slot(&mut self, obs: &Observation, sit: &Sit, pos: V2, facing: f64, frontage: f64) -> V2 {
        let me = obs.me;
        let d = obs.billet.interval_m.max(2.0);
        let lat = V2::from_angle(facing + PI / 2.0);
        let roles = self.roles(obs);
        let line: Vec<(PersonId, Billet)> = roles
            .iter()
            .copied()
            .filter(|(p, r)| Some(*p) != obs.billet.unit_leader && Self::alive(obs, *p) && self.my_gunner(obs, &roles, *r, *p).is_none())
            .collect();
        let n = line.len() + 1;
        // at least 5 m between fighting positions (room for the gun crew beside the gun)
        let spacing = (frontage / (n.saturating_sub(1).max(1)) as f64).clamp(5.0, (1.5 * d).max(5.0));
        let centre = (n - 1) / 2;
        // the leader's place, the centre, is the ordered position itself
        let off = |j: usize| (j as f64 - centre as f64) * spacing;
        // the place is chosen once per order (and again if the line loses a man), so that
        // moving to it does not reshuffle the line
        let key = (sit.order.as_ref().map_or(0, |o| o.id), n);
        if let Some((k, j)) = self.line_place {
            if k == key {
                return pos + lat * off(j);
            }
        }
        let mut free: Vec<usize> = (0..n).filter(|&j| j != centre).collect();
        let mut assigned: Vec<(PersonId, usize)> = Vec::new();
        for (p, r) in &line {
            let want = match self.doc.gunner_slot.iter().find(|g| g.0 == *r).map(|g| g.1) {
                Some(GunnerSlot::CentrePlus1) => free.iter().copied().find(|&j| j == centre + 1).or_else(|| free.first().copied()),
                Some(GunnerSlot::Last) => free.last().copied(),
                None => None,
            };
            if let Some(j) = want {
                assigned.push((*p, j));
                free.retain(|&x| x != j);
            }
        }
        let lateral = |p: PersonId| {
            let at = if p == me.id { Some(me.pos) } else { sit.friend_pos(obs, p) };
            at.map_or(0.0, |q| (q - pos).dot(lat))
        };
        let mut rest: Vec<(f64, PersonId)> = line.iter().filter(|(p, _)| !assigned.iter().any(|a| a.0 == *p)).map(|(p, _)| (lateral(*p), *p)).collect();
        rest.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        assigned.extend(rest.into_iter().map(|x| x.1).zip(free));
        let j = assigned.iter().find(|a| a.0 == me.id).map_or(centre, |a| a.1);
        self.line_place = Some((key, j));
        pos + lat * off(j)
    }

    /// My prepared position (foxhole) for a defence of `pos`: found where I stand when my first
    /// defence order begins (a man already dug in), then kept for as long as the ordered position stays within reach of it
    /// (a fresh order re-siting the squad line does not pull a man out of his hole).
    pub(crate) fn prepared_for(&mut self, obs: &Observation, sit: &Sit, pos: V2, facing: f64) -> Option<(V2, Posture)> {
        if !matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Defend { .. })) {
            return None;
        }
        if !self.prepared_checked {
            self.prepared_checked = true;
            if let Some(posture) = prepared_position(obs.map, obs.me.pos, facing) {
                self.prepared = Some((obs.me.pos, posture));
            }
        }
        self.prepared.filter(|(p, _)| p.dist(pos) <= POSITION_REACH_M + self.doc.squad_frontage_m)
    }

    /// My fighting position for a defence or support-by-fire task: my prepared position if I
    /// have one, else my place on the line (or by the gun), snapped behind a wall facing the
    /// enemy if one is within a few metres.
    fn fighting_position(&mut self, obs: &Observation, sit: &Sit, pos: V2, facing: f64, frontage: f64) -> (V2, Posture, &'static str) {
        if let Some((spot, posture)) = self.prepared_for(obs, sit, pos, facing) {
            return (spot, posture, "in my prepared fighting position");
        }
        let roles = self.roles(obs);
        if let Some(gunner) = self.my_gunner(obs, &roles, self.role, obs.me.id) {
            if let Some(gp) = sit.friend_pos(obs, gunner) {
                // beside the gun on the side away from the squad centre (the leader's place):
                // the assistant at 1.5 m, the ammunition bearer at 3 m and a little back
                let lat = V2::from_angle(facing + PI / 2.0);
                let away = if (gp - pos).dot(lat) >= 0.0 { lat } else { -lat };
                let back = -V2::from_angle(facing);
                let g = if self.role.traits().crew_number == Some(1) { gp + away * 1.5 } else { gp + away * 3.0 + back * 0.5 };
                let (spot, posture, _) = self.memo.fighting_spot(obs.map, g, facing, 3.0);
                return (spot, posture, "gun number: in position by the gun");
            }
        }
        let slot = self.line_slot(obs, sit, pos, facing, frontage);
        let (spot, posture, covered) = self.memo.fighting_spot(obs.map, slot, facing, COVER_SNAP_M);
        (spot, posture, if covered { "taking a fighting position behind the wall" } else { "taking a fighting position on the line" })
    }

    /// For gun numbers: place beside the gunner (found by billet).
    fn gun_slot(&self, obs: &Observation, sit: &Sit, heading: f64) -> Option<V2> {
        let roles = self.roles(obs);
        let gunner = self.my_gunner(obs, &roles, self.role, obs.me.id)?;
        let gp = sit.friend_pos(obs, gunner)?;
        let local = if self.role.traits().crew_number == Some(1) { V2::new(-1.5, 2.0) } else { V2::new(-4.0, -3.0) };
        Some(to_world(gp, heading, local))
    }

    /// At the halt (FM 21-100, 1941: at a halt the men drop to a knee where they are and watch;
    /// grade C): kneel in place, facing out to alternate sides of the line of march (grade D).
    fn halt(&mut self, sit: &Sit, plan: &mut Plan, heading: f64, k: usize) {
        plan.stay(32, "halt: down on a knee, watching my side");
        plan.set_posture(32, if sit.fire_recent { Posture::Prone } else { Posture::Kneeling });
        let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
        let out = heading + side * 0.3 * PI;
        if sit.target.is_none() {
            plan.face = Some(out);
            plan.watch = Some(Some((out, 0.8)));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn follow(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, lp: V2, heading: f64, k: usize, hurry: bool) {
        let me = obs.me;
        let d = obs.billet.interval_m.max(2.0);
        let order = sit.order.clone();
        let task = order.as_ref().map(|o| &o.task);
        let near = |p: V2| lp.dist(p) <= 30.0 || me.pos.dist(p) <= 30.0;
        // No orders yet and the leader where he was: the unit is in place; hold, do not close on him.
        if order.is_none() && !hurry && obs.billet.echelon != Echelon::Platoon {
            let anchor = *self.leader_anchor.get_or_insert(lp);
            if lp.dist(anchor) > MOVED_OFF_M {
                self.leader_moved = true;
            }
            // The man I dress on, perceived, has moved off: the unit is going, and I go with it on
            // the cue I see, with or without the order (a briefing that reached me garbled, a
            // leader out of my sight: FM 21-75, 1944, each man follows the man ahead; the cue
            // observed, docs/04 §6.2; grade C). Before, the last two men of drill-dawn-patrol,
            // 100-110 m from the leader at the briefing, got it garbled and held their places for
            // the whole run while the man ahead of them walked off (docs/31 §8.5).
            let order_m = self.march_order(obs);
            if let Some((a, _)) = Self::dress_on(&order_m, obs.billet.formation, k) {
                if Self::in_touch(obs, sit, a) {
                    if let Some(p) = sit.friend_pos(obs, a) {
                        let anc = *self.ahead_anchor.get_or_insert((a, p));
                        if anc.0 == a && anc.1.dist(p) > MOVED_OFF_M {
                            self.leader_moved = true;
                        }
                    }
                }
            }
            if !self.leader_moved && me.pos.dist(lp) <= 8.0 * d {
                plan.stay(30, "no orders: holding my place");
                if sit.fire_recent || sit.hostile_near_m < 500.0 {
                    plan.set_posture(30, Posture::Prone);
                }
                return;
            }
        }
        let mut pace_default = match task {
            Some(Task::Move { pace, .. }) => *pace,
            _ => Pace::Walk,
        };
        if hurry {
            pace_default = Pace::Quick;
        }
        let in_reach = |p: V2| lp.dist(p) <= POSITION_REACH_M || me.pos.dist(p) <= POSITION_REACH_M;
        let mut fight: Option<Posture> = None;
        let mut station = false;
        let (slot, why, settle) = match task {
            Some(Task::SupportByFire { pos, target }) if in_reach(*pos) => {
                let (spot, posture, why) = self.fighting_position(obs, sit, *pos, bearing(*pos, *target), 0.6 * self.doc.squad_frontage_m);
                fight = Some(posture);
                (spot, why, true)
            }
            Some(Task::Defend { pos, facing }) if in_reach(*pos) => {
                let (spot, posture, why) = self.fighting_position(obs, sit, *pos, *facing, self.doc.squad_frontage_m);
                fight = Some(posture);
                (spot, why, true)
            }
            // Withdrawing with my leader lost (not seen for LEADER_LOST_S, or down or hit): back to
            // the place the order names on my own, not station kept on where I last saw him
            // (raid-1916 by night: men of squads whose leaders were already back in their own
            // trench lay 100-160 m out "keeping place" on stale marks until the time limit, and
            // the raid never counted as back; the briefing: "a man who has not heard it goes back
            // by his watch"; FM 7-10 (1944), the withdrawal: every man knows the assembly area;
            // grade C, LEADER_LOST_S grade D).
            Some(Task::Withdraw { to }) if self.leader_lost(obs) => (*to, "withdraw: back on my own, my leader lost", false),
            Some(Task::Rally { at }) if near(*at) => (to_world(*at, heading, formation_offset(Formation::Wedge, k, d * 0.5)), "rally: at the rally point", false),
            Some(Task::Assault { obj }) if lp.dist(*obj) <= 12.0 || self.on_obj => {
                self.on_obj = true;
                self.on_objective(obs, sit, plan, *obj, lp, k, d);
                return;
            }
            Some(Task::Halt) if obs.billet.echelon != Echelon::Platoon => {
                self.halt(sit, plan, heading, k);
                return;
            }
            // The squad's leader at the end of its movement: every man goes to his place in a
            // line about the point across the way they came, not where he halted in the file
            // (docs/31 §12.4, `I8_DEPLOY`; docs/42 §32: the squad on its objective reorganises
            // and deploys to hold it; grade C). The interval is the formation's own.
            Some(Task::Move { to, .. }) if on(&I8_DEPLOY) && obs.billet.echelon != Echelon::Platoon && lp.dist(*to) <= DEPLOY_AT_M && gunner_billet(self.role).is_none() => {
                (to_world(*to, heading, formation_offset(Formation::Line, k, d)), "end of the movement: deploying to my place in line", true)
            }
            _ => {
                station = true;
                if obs.billet.echelon == Echelon::Platoon {
                    let r = self.role.traits();
                    let local = if r.assistant_leader {
                        V2::new(-25.0, 0.0)
                    } else if r.file_closer {
                        V2::new(-35.0, -8.0)
                    } else if r.medic {
                        V2::new(-15.0, 5.0)
                    } else if r.messenger {
                        V2::new(-6.0, if k.is_multiple_of(2) { 4.0 } else { -4.0 })
                    } else {
                        formation_offset(obs.billet.formation, k, d)
                    };
                    (to_world(lp, heading, local), "keeping station on the platoon leader", false)
                } else if let Some(g) = self.gun_slot(obs, sit, heading) {
                    (g, "gun number: staying with the gun", false)
                } else if self.doc.scouts_lead && self.role.traits().scout && sit.hostile_near_m > 400.0 && !sit.fire_recent && !matches!(task, Some(Task::Halt)) {
                    let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
                    (to_world(lp, heading, V2::new(3.5 * d, side * d)), "scout: leading the squad", false)
                } else {
                    // the formation last signalled, else the order's; the interval as the man keeps it
                    let f = self.formation_cmd.unwrap_or(match task {
                        Some(Task::Move { formation, .. }) => *formation,
                        _ => obs.billet.formation,
                    });
                    let kept = (d * self.doc.interval_kept(obs.billet.proficiency)).max(MIN_SPACING_M);
                    // Keeping touch on the move: the man behind me lost, I wait for him
                    if self.rear_lost(obs, sit, f, k) {
                        plan.stay(30, "keeping touch: halted, waiting for the man behind");
                        plan.set_posture(30, Posture::Kneeling);
                        return;
                    }
                    match self.touch_station(obs, sit, f, k, kept, heading) {
                        Some(Ok(slot)) => (slot, "keeping touch: station on the man ahead", false),
                        // Lost for TOUCH_WAIT_S at the place I last perceived him: the file ahead
                        // halts for me at most that long at a time (`rear_lost`) and does not come
                        // back, so I go on by the route the order gives, at the quick, and pick the
                        // man ahead up again where the file waits (FM 21-75, 1944, night movement: a
                        // man who has lost touch goes on along the route toward the objective or
                        // rally point, he does not stay put; grade C, wording not checked). Before,
                        // he waited at the stale mark for good: drill-dawn-patrol seed 1, the last
                        // two men of the squad stayed within 21 m of the start for the whole run
                        // while the head went 560 m (docs/31 §8.5).
                        Some(Err(_)) if self.touch_lost.is_some_and(|l| obs.t - l >= TOUCH_WAIT_S) && matches!(task, Some(Task::Move { .. })) => {
                            let to = match task { Some(Task::Move { to, .. }) => *to, _ => me.pos };
                            station = false;
                            (to, "lost touch: going on by the route to find the file", false)
                        }
                        // A remembered station is still a station. Only the
                        // explicit route above supersedes a local interruption.
                        Some(Err(at)) if me.pos.dist(at) > TOUCH_CLOSE_M => (at, "lost touch: closing up to where I last saw the man ahead", false),
                        Some(Err(_)) => {
                            plan.stay(30, "lost touch: halted where I last saw the man ahead");
                            plan.set_posture(30, Posture::Kneeling);
                            return;
                        }
                        None => (to_world(lp, heading, formation_offset(f, k, kept)), "keeping place and interval in formation", false),
                    }
                }
            }
        };
        let dist = me.pos.dist(slot);
        let tolerance = if settle { 1.0 } else { 0.6 * d.min(5.0) };
        // A station on a neighbour can move. Wait through a momentary
        // interruption, then follow as soon as the two places cease to
        // overlap. Resuming the ordered route still calls for travel.
        let pause = if fight.is_some() {
            self.hold_adjustment(obs, sit, slot)
        } else {
            station && (self.just_interrupted(obs.t) || (dist <= tolerance + COVER_SNAP_M && self.near_adjustment(obs, sit)))
        };
        if dist > tolerance && !pause {
            // Closing on my place I step out at the quick time until I am in it: at the leader's
            // own pace a man a few metres back never makes up the gap (the place moves on as fast
            // as he does), and a squad changing formation stayed strung out behind its leader for
            // minutes (training field, drill-squad-*). FM 22-5 (1941), extended order: men move
            // to their places at a run (double time); grade C, wording not checked. Only more than
            // the interval he keeps out (and well outside the halt tolerance): inside it he walks
            // on at the unit's pace and keeps his distance; closing right up to the tolerance made
            // him stop, drop back and close again by turns, and a column on the march never
            // settled (scenario march, P9).
            let kept = (d * self.doc.interval_kept(obs.billet.proficiency)).max(MIN_SPACING_M);
            let closing = dist > kept.max(tolerance + 1.5);
            let pace = if closing { Pace::Quick.max_pace(pace_default) } else { pace_default };
            plan.go(slot, pace, 30, why);
            return;
        }
        plan.stay(30, why);
        if let Some(fp) = fight {
            self.fight_posture = Some(fp);
            plan.set_posture(30, fp);
        } else if sit.fire_recent || sit.hostile_near_m < 500.0 {
            plan.set_posture(30, Posture::Prone);
        }
        if let Some(o) = &order {
            match o.task {
                Task::Defend { facing, .. } => plan.watch = Some(Some((facing, 0.8))),
                Task::SupportByFire { pos, target } => plan.watch = Some(Some((bearing(pos, target), 0.4))),
                _ => {}
            }
        }
        // spread out if bunched (not in a fighting position, and not the gun crew round the gun)
        if settle || pause || gunner_billet(self.role).is_some() {
            return;
        }
        let bunched = obs
            .belief
            .friends
            .iter()
            .filter(|f| f.who != me.id && f.status != FriendStatus::Down && obs.t - f.at <= 30.0)
            .map(|f| (sit.friend_pos(obs, f.who).unwrap_or(f.pos), f.who))
            // Of two men too close, one steps aside (the junior in roster order), not both: both
            // stepping away and back into their places kept men shuttling between two spots
            // after arrival, so the unit never came to rest (training field).
            // Only men of my own unit: they keep the same formation; a man of another unit
            // passing through (the platoon leader among the squads) keeps his own place, and
            // stepping aside from him into my place and back never ended.
            .filter(|(p, who)| p.dist(me.pos) < (d * self.doc.interval_kept(obs.billet.proficiency)).max(MIN_SPACING_M) / 2.0 && *who < me.id && obs.billet.unit_members.contains(who))
            .min_by(|a, b| a.0.dist(me.pos).total_cmp(&b.0.dist(me.pos)));
        if let Some((p, who)) = bunched {
            let mut away = (me.pos - p).norm();
            if away == V2::ZERO {
                away = V2::from_angle(heading + if me.id < who { PI / 2.0 } else { -PI / 2.0 });
            }
            plan.go(me.pos + away * (d / 2.0), Pace::Walk, 31, "spreading out: too close to a comrade");
        }
    }

    /// The order of march as I believe it: the leader (slot 0) and the members I do not
    /// believe out of the fight, with their slots; the scouts out ahead (`scouts_lead`) are not
    /// in it.
    fn march_order(&self, obs: &Observation) -> Vec<(PersonId, usize)> {
        let b = obs.billet;
        let mut v: Vec<(PersonId, usize)> = b.unit_leader.map(|l| (l, 0)).into_iter().collect();
        for &m in &b.unit_members {
            if Some(m) == b.unit_leader { continue }
            let k = slot_index(b, m);
            let scout = b.member_roles.iter().find(|r| r.0 == m).is_some_and(|r| r.1.traits().scout);
            if (scout && self.doc.scouts_lead) || (m != obs.me.id && obs.belief.believes_out(m)) { continue }
            v.push((m, k));
        }
        v
    }

    /// The man `k` dresses on in formation `f`: of the men before him in the order of march, the
    /// one whose place is nearest his own (the man ahead in a file, ahead in his own file of a
    /// column, the next inward in a line or wedge; the leader for the first).
    fn dress_on(order: &[(PersonId, usize)], f: Formation, k: usize) -> Option<(PersonId, usize)> {
        let mine = formation_offset(f, k, 1.0);
        order.iter().copied().filter(|&(_, j)| j < k).min_by(|a, b| formation_offset(f, a.1, 1.0).dist(mine).total_cmp(&formation_offset(f, b.1, 1.0).dist(mine)).then(b.1.cmp(&a.1)))
    }

    /// Is the man perceived within TOUCH_S (seen this step, or his mark that fresh)?
    fn in_touch(obs: &Observation, sit: &Sit, who: PersonId) -> bool {
        sit.saw_friends.iter().any(|f| f.0 == who) || obs.belief.friend(who).is_some_and(|f| obs.t - f.at <= TOUCH_S)
    }

    /// Keeping touch (docs/32 §6.8, docs/31 §8): with my leader out of touch (not perceived for
    /// TOUCH_S), I keep station on the man I dress on as I perceive him, not on where I last
    /// knew the leader to be (a file in the jungle stopped on the leader's stale mark in the
    /// first minute: docs/32 §4.2, 11-12 of 16 men left behind). In a file I follow his trail at
    /// my interval; in another formation I keep my place relative to his. Having lost him too, I
    /// close up to where I last perceived him, then halt there (`Err`). Once I have had to close
    /// up to regain him, I keep him at the distance I regained him at (the interval shortens
    /// with what a man can perceive: by night, in jungle, in smoke). None: my leader is in touch,
    /// or I know of nobody ahead (the rule of the formation as before). FM 21-75 (1944), night
    /// movement: each man keeps the man ahead in sight, a file closes up as the light fails;
    /// FM 31-20 (1944) and FM 72-20 (1944) on jungle trails: touch from man to man. Grade C for
    /// the rule, D for TOUCH_S and TOUCH_CLOSE_M.
    fn touch_station(&mut self, obs: &Observation, sit: &Sit, f: Formation, k: usize, kept: f64, heading: f64) -> Option<Result<V2, V2>> {
        let me = obs.me;
        let leader = obs.billet.unit_leader.filter(|&l| l != me.id)?;
        if Self::in_touch(obs, sit, leader) {
            self.touch_lost = None;
            self.touch_gap = None;
            return None
        }
        let order = self.march_order(obs);
        let (ahead, j) = Self::dress_on(&order, f, k)?;
        let Some(at) = sit.friend_pos(obs, ahead) else { return None };
        if !Self::in_touch(obs, sit, ahead) {
            self.touch_lost.get_or_insert(obs.t);
            return Some(Err(at));
        }
        let gap = (formation_offset(f, k, kept) - formation_offset(f, j, kept)).len();
        if self.touch_lost.take().is_some() {
            let r = me.pos.dist(at);
            if r < gap { self.touch_gap = Some((0.8 * r).max(MIN_SPACING_M.min(gap))); }
        }
        let gap_kept = self.touch_gap.map_or(gap, |g| g.min(gap));
        let slot = if f == Formation::File {
            let back = me.pos - at;
            if back.len() < 0.1 { me.pos } else { at + back.norm() * gap_kept }
        } else {
            at + (formation_offset(f, k, kept) - formation_offset(f, j, kept)).rotate(heading) * (gap_kept / gap.max(1e-6))
        };
        Some(Ok(slot))
    }

    /// Keeping touch with the man behind (FM 21-75, 1944: contact is kept from front to rear; a
    /// man who loses the man behind him halts until he closes up): on the move in a file or a
    /// column, out of the fight, the man who dresses on me (`k`: my slot, 0 for the leader) not
    /// perceived for TOUCH_S and not believed out, I wait for him, at most TOUCH_WAIT_S at a
    /// time (a man held up for good is left to come on). His halting carries the halt up the
    /// file to the leader, as the word "halt, lost touch" was passed. Grade C, numbers D.
    pub(crate) fn rear_lost(&mut self, obs: &Observation, sit: &Sit, f: Formation, k: usize) -> bool {
        let t = obs.t;
        let marching = matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Move { .. }));
        if !marching || !matches!(f, Formation::File | Formation::Column) || sit.fire_recent || t < self.rear_skip_until {
            self.rear_wait = None;
            return false;
        }
        let order = self.march_order(obs);
        let behind = order.iter().copied().filter(|&(_, j)| j > k).find(|&(_, j)| Self::dress_on(&order, f, j).is_some_and(|p| p.1 == k));
        let Some((who, _)) = behind else { self.rear_wait = None; return false };
        if Self::in_touch(obs, sit, who) {
            self.rear_wait = None;
            return false;
        }
        let since = *self.rear_wait.get_or_insert(t);
        if t - since >= TOUCH_WAIT_S {
            self.rear_wait = None;
            self.rear_skip_until = t + TOUCH_WAIT_S;
            return false;
        }
        true
    }

    /// Did I see this leader make progress on this journey before losing
    /// contact? A single old position, a future order and a sideways move
    /// are not evidence that the group left. Never extrapolate a position.
    fn lost_moving_leader(&mut self, obs: &Observation, sit: &Sit, since: Time, lp: V2) -> bool {
        let Some(id) = obs.billet.unit_leader else { return false };
        let Some(goal) = sit.advancing_to else { return false };
        let mark = obs.belief.friend(id).filter(|f| f.at >= since);
        // Use the same loss of touch as following a neighbour. Waiting
        // a full minute before setting off can lose the group for good.
        if Self::in_touch(obs, sit, id) {
            if mark.is_some() || sit.saw_friends.iter().any(|f| f.0 == id) {
                self.advance_anchor.get_or_insert((id, lp));
            }
            return false;
        }
        mark.is_some_and(|f| f.status == FriendStatus::Ok)
            && self.advance_anchor.is_some_and(|(who, start)| {
                who == id && start.dist(goal) - lp.dist(goal) > MOVED_OFF_M
            })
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
        // Down between rushes, each man faces the objective: the base of fire its target area,
        // the manoeuvre element the direction of its assault (FM 7-10, 1944, fire and movement:
        // the base of fire keeps the enemy under fire, the rest observe and fire to the front;
        // grade C). Without it a man lay facing wherever his last rush or a stale contact had
        // left him. A target in view, or fire on him, turns him (reflex) — only those.
        if sit.target.is_none() {
            plan.face = Some(bearing(me.pos, obj));
        }
        match self.team() {
            Team::Base | Team::Scouts => {
                // Measure progress toward the assigned place. A change of
                // attention alone must not move the catch-up boundary.
                let goal = sit.order.as_ref().filter(|o| trigger_met(o, obs, &self.codes))
                    .and_then(|o| task_point(&o.task)).unwrap_or(obj);
                let remaining = me.pos.dist(goal);
                let leader_remaining = lp.dist(goal);
                // The usual gap can exceed the distance at which we lost
                // touch. Close only to the usual catch-up point, then wait
                // for new information. The same boundary applies to local
                // alternatives so they cannot immediately undo the trip.
                let regroup = self.lost_moving_leader(obs, sit, since, lp);
                let normal = leader_remaining + self.doc.base_displace_m;
                let limit = if regroup { normal.min(leader_remaining + CATCH_UP_GAP_M + SPOT_M) } else { normal };
                let in_reach = |p: V2| p.dist(goal) <= limit;
                if remaining > limit {
                    let to = lp + (me.pos - lp).norm() * CATCH_UP_GAP_M;
                    if remaining > normal {
                        plan.go(to, Pace::Rush, 70, "base of fire: displacing forward behind the assault");
                    } else if !self.interrupted(obs, sit) {
                        plan.go(to, Pace::Quick, 50, "lost touch: closing on the leader's last known position");
                    }
                    return;
                }
                let station = self.gun_slot(obs, sit, heading).filter(|&g| in_reach(g));
                if let Some(g) = station.filter(|g| g.dist(me.pos) > 3.0) {
                    plan.go(g, Pace::Quick, 50, "gun number: staying with the gun");
                    return;
                }
                let cover = if station.is_some() { self.memo.cover_from_here(obs.map, me.pos, obj, 15.0) }
                    else { self.free_cover(obs, obj) };
                match cover {
                    Some(c) if !sit.under_fire && c.dist(me.pos) > 1.5 && in_reach(c) && station.is_none_or(|g| g.dist(c) <= 3.0) => {
                        plan.go(c, Pace::Quick, 50, "base of fire: moving to a covered fire position");
                    }
                    _ => {
                        plan.stay(50, "base of fire: covering the bound");
                        plan.set_posture(50, Posture::Prone);
                    }
                }
            }
            Team::Manoeuvre | Team::Hq => {
                // Bound straight ahead in my own lane (parallel to the attack direction), keeping
                // the interval to my neighbours, not toward the objective point: rushes aimed at
                // one point converge and bunch the line at the assault position (FM 7-10, 1942:
                // the squad advances keeping its intervals; grade C).
                let lane = self.attack_dir.map(V2::from_angle).filter(|_| matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Assault { .. })));
                let (dir_v, dist) = match lane {
                    Some(u) => (u, (obj - me.pos).dot(u).max(0.0).max(dist - 30.0)),
                    None => ((obj - me.pos).norm(), dist),
                };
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
                            let dst = me.pos + dir_v * BOUND_M.min(dist - ASSAULT_POSITION_M + 5.0);
                            // A rush whose straight line is barred by ground no man can cross (the
                            // canal at Bénouville: docs/31 §12.1) goes onto the objective by the way
                            // open to it, the kernel's route, for the rush's time (`I8_BOUND_ROUTE`;
                            // grade C: the assault goes by the way open to it, FM 7-10, 1944).
                            let dst = if on(&I8_BOUND_ROUTE) && rb_core::nav::walk_cost(obs.map, me.pos, dst).is_infinite() { obj } else { dst };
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

    // ------------------------------------------------------------------ casualty

    /// A wounded man out of the fight (docs/17 §7). FM 8-10 (1942) and FM 21-11 (1944): a man
    /// who is hit gets into cover and gives himself first aid; the walking wounded make their own
    /// way back to the aid station when the fire allows; litter cases (a fractured leg, chest,
    /// abdominal and severe head wounds) lie where they are, in cover if they can drag themselves
    /// to it, until the aid men and litter bearers reach them. Grade C for the rules, D for the
    /// distances.
    /// - Cannot walk (his `Gait` is a crawl at most): crawls to cover within CASUALTY_CRAWL_M of
    ///   him if he is in the open and fire is about, else lies still.
    /// - Walking wounded (can walk but not run, or cannot hold his weapon): in cover until the
    ///   fire slackens (30 s without fire), then walks back AID_BACK_M from the threat, weapon
    ///   slung. Leaders and aid men carry on while they can walk (a wounded leader keeping
    ///   command is the commonplace of the accounts); so does a man who can still run.
    /// Before 2026-12-10 the wounded followed their orders at whatever speed the wound left:
    /// Lanzerath and Kommerscheidt men down with thorax, abdomen or pelvis wounds walked with the
    /// assault for minutes, leg-wounded men rushed (gallery 938cc52).
    pub(crate) fn casualty(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        const PRIO: u8 = 92;
        let me = obs.me;
        let caps = &me.capacities;
        if !me.wounded {
            return;
        }
        let medic = self.role.traits().medic;
        let leader = obs.billet.is_leader;
        let walking = caps.can_walk() && !medic && !leader && (caps.gait <= rb_core::body::Gait::Walk || caps.weapon_handling() < 0.3);
        if caps.can_walk() && !walking {
            return; // fights on
        }
        let threat = sit.threat;
        let threat_dir = sit.threat_bearing.unwrap_or(me.facing);
        let in_hole = in_cut(obs.map, me.pos);
        let in_cover = in_hole || self.memo.prepared_position(obs.map, me.pos, threat_dir).is_some();
        let cover_within = |memo: &mut TerrainMemo, r: f64| threat.and_then(|th| memo.cover_from_here(obs.map, me.pos, th, r)).filter(|c| c.dist(me.pos) > 1.0);
        if !caps.can_walk() {
            if !in_cover && sit.fire_recent {
                if let Some(c) = cover_within(&mut self.memo, CASUALTY_CRAWL_M) {
                    plan.go(c, Pace::Crawl, 95, "wounded: crawling to cover");
                    plan.set_posture(95, Posture::Prone);
                    return;
                }
            }
            plan.stay(PRIO, "wounded: down, waiting for the aid man");
            plan.set_posture(PRIO, Posture::Prone);
            plan.flat = in_hole;
            return;
        }
        // walking wounded: his own first aid first (`personal`), out of the fire
        let dressing = me.bleeding && self.treated.iter().find(|x| x.0 == me.id).map_or(0.0, |x| x.1) < 60.0;
        if sit.fire_recent || dressing {
            if !in_cover && sit.fire_recent {
                if let Some(c) = cover_within(&mut self.memo, CASUALTY_CRAWL_M) {
                    plan.go(c, Pace::Crawl, 95, "walking wounded: to cover");
                    plan.set_posture(95, Posture::Prone);
                    return;
                }
            }
            if !dressing {
                plan.stay(PRIO, "walking wounded: in cover until the fire slackens");
                plan.set_posture(PRIO, Posture::Prone);
            }
            return;
        }
        let away = threat.map(|th| (me.pos - th).norm()).unwrap_or_else(|| V2::from_angle(threat_dir + PI));
        let to = *self.aid_point.get_or_insert_with(|| obs.map.clamp(me.pos + away * AID_BACK_M));
        if to.dist(me.pos) > 3.0 {
            plan.go(to, Pace::Walk, PRIO, "walking wounded: back to the aid station");
            plan.hold_fire = true;
        } else {
            plan.stay(PRIO, "walking wounded: at the aid station");
            plan.set_posture(PRIO, Posture::Prone);
        }
    }

    // ------------------------------------------------------------------ personal

    /// Calling for aid, buddy aid (medics: their main job), self-aid.
    pub(crate) fn personal(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let me = obs.me;
        let t = obs.t;
        let dt = (t - self.last_t).clamp(0.0, 2.0);
        self.last_t = t;
        let approaching = self.approaching.take();
        // "Medic!" once per wound: called when he starts bleeding, again only after the bleeding
        // has been stopped and starts again (a new wound or the dressing failing). Calling every
        // 30 s kept wounded men talking (one German at Lanzerath called 480 times a run, and a
        // man speaking cannot fire or be treated); the squad already knows he is hit (FM 21-11,
        // 1944: the wounded man calls once and gives self-aid; grade C/D).
        if !me.bleeding {
            self.last_wounded_call = -1e9;
        }
        if me.bleeding && self.last_wounded_call < 0.0 && can_say(obs) {
            let call = Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::Unit(obs.billet.unit), content: Content::Report(Report::Wounded) };
            if plan.say(call) {
                self.last_wounded_call = t;
                plan.note(50, "wounded: calling for aid");
            }
        }
        if matches!(me.nerve, NerveState::Broken | NerveState::FallingBack) || me.capacities.weapon_handling() < 0.2 {
            return;
        }
        let medic = self.role.traits().medic;
        // Behind cover toward the threat (a parapet, bank or wall he can lie against): FM 21-11
        // (1944), First Aid for Soldiers, teaches self-aid lying in cover — sulfa and the first
        // aid dressing — and aid to a comrade beside you in the same cover (grade B, manual).
        let threat_dir = sit.threat_bearing.unwrap_or(me.facing);
        let covered = |p: V2| prepared_position(obs.map, p, threat_dir).is_some();
        let in_cover = self.memo.prepared_position(obs.map, me.pos, threat_dir).is_some();
        let leader = obs.billet.is_leader && !medic; // leaders lead; aid is for the men and the medic
        let pinned_down = !medic && sit.heavy;
        let radius = if medic { 80.0 } else if pinned_down { 2.0 } else { 5.0 };
        let limit = if medic { 180.0 } else { 60.0 };
        let mut cands = sit.friends_down.clone();
        if medic {
            for r in &self.reports_in {
                if r.report == Report::Wounded && !cands.iter().any(|c| c.0 == r.from) {
                    if let Some(at) = sit.friend_pos(obs, r.from) { cands.push((r.from, at)); }
                }
            }
        }
        let treated = |who: PersonId, tr: &[(PersonId, f64)]| tr.iter().find(|x| x.0 == who).map_or(0.0, |x| x.1);
        let buddy_ok = !leader && (!pinned_down || in_cover);
        // The radius limits starting a trip. A detour can take the walker
        // outside it. Continue only the same approach, still under way to
        // the same place, and keep the stricter limit when pinned down.
        let continuing = |who, pos: V2| !pinned_down && approaching == Some(who)
            && me.moving_to.is_some_and(|to| to.dist(pos) <= SPOT_M);
        let best = cands
            .iter()
            .filter(|_| buddy_ok)
            .filter(|(who, p)| *who != me.id && (p.dist(me.pos) <= radius || continuing(*who, *p)) && treated(*who, &self.treated) < limit)
            .filter(|(_, p)| !pinned_down || covered(*p) || p.dist(me.pos) <= 1.5)
            .min_by(|a, b| a.1.dist(me.pos).total_cmp(&b.1.dist(me.pos)).then(a.0.cmp(&b.0)))
            .copied();
        if let Some((who, pos)) = best {
            let prio = if medic { 62 } else { 45 };
            // after a refusal for reach, close right in before trying again
            let reach = if self.reach_fails.iter().any(|x| x.0 == who) { 1.0 } else { 2.0 };
            if me.pos.dist(pos) <= reach {
                plan.treat = Some(who);
                plan.stay(prio, if medic { "medic: treating a casualty" } else { "buddy aid: treating a wounded comrade" });
                plan.set_posture(prio, if sit.fire_recent { Posture::Prone } else { Posture::Kneeling });
                match self.treated.iter_mut().find(|x| x.0 == who) {
                    Some(x) => x.1 += dt,
                    None => self.treated.push((who, dt)),
                }
            } else {
                let pace = if sit.fire_recent { Pace::Crawl } else { Pace::Quick };
                self.approaching = Some(who);
                plan.go(pos, pace, prio, if medic { "medic: going to a casualty" } else { "buddy aid: going to a wounded comrade" });
            }
            return;
        }
        if me.bleeding && (!sit.under_fire || in_cover) && treated(me.id, &self.treated) < 60.0 {
            plan.treat = Some(me.id);
            plan.stay(46, "self-aid: dressing my own wound");
            if sit.under_fire {
                plan.set_posture(46, Posture::Prone);
            }
            match self.treated.iter_mut().find(|x| x.0 == me.id) {
                Some(x) => x.1 += dt,
                None => self.treated.push((me.id, dt)),
            }
        }
    }

    // ------------------------------------------------------------------ reflex

    /// If another man has the nearest cover, try either side of him along the same wall.
    /// Keep our own place once there. There is no claim on unseen ground or another man's route.
    fn free_cover(&mut self, obs: &Observation, threat: V2) -> Option<V2> {
        const REACH: f64 = 15.0;
        let me = obs.me;
        let map = obs.map;
        let spot = self.memo.cover_from_here(map, me.pos, threat, REACH)?;
        if me.pos.dist(spot) <= SPOT_M { return Some(spot) }
        let taken = |p: V2| obs.belief.friends.iter().find(|f| f.who != me.id && !f.aboard
            && (0.0..=TOUCH_S).contains(&(obs.t - f.at)) && f.pos.dist(p) < MIN_SPACING_M);
        let Some(other) = taken(spot) else { return Some(spot) };
        let (_, wall) = crate::opening::wall_in_front(map, spot, (threat - spot).norm(),
            map.max_wall_half_thickness() + 1.0, 0.5)?;
        let along = (wall.b - wall.a).norm();
        // Anchor the alternatives to the occupied place, not to a fresh step from our feet.
        let centre = spot + along * (other.pos - spot).dot(along);
        // In an exact tie let adjacent men in the file try opposite sides first.
        let side = along * (MIN_SPACING_M + 0.5) * if me.id.0 % 2 == 0 { 1.0 } else { -1.0 };
        [centre - side, centre + side].into_iter()
            .filter(|&p| {
                let (_, u) = point_segment(p, wall.a, wall.b);
                u > 0.0 && u < 1.0 && map.contains(p) && me.pos.dist(p) <= REACH && taken(p).is_none()
                    && !rb_core::nav::crosses_wall(map, me.pos, p) && !rb_core::nav::leg_blocked(map, me.pos, p)
                    && map.obstacle_speed(p).is_none()
            })
            .min_by(|a,b| a.dist(me.pos).total_cmp(&b.dist(me.pos)))
    }

    /// Immediate action under fire and the limits set by nerve.
    pub(crate) fn reflex(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) {
        let me = obs.me;
        if self.close_assault(obs, sit, plan) {
            return;
        }
        if me.nerve != NerveState::FallingBack {
            self.fallback = None;
        }
        match me.nerve {
            NerveState::Broken => {
                // Out of the fight: away from the threat until clear of it, then hidden.
                let clear = !sit.under_fire && sit.threat.is_none_or(|th| th.dist(me.pos) > ROUT_CLEAR_M);
                if clear {
                    plan.stay(100, "routed: out of the fight, lying hidden");
                    plan.set_posture(100, Posture::Prone);
                } else {
                    let away = sit.threat.map(|th| (me.pos - th).angle()).or(sit.threat_bearing.map(|b| b + PI)).unwrap_or(me.facing + PI);
                    let to = obs.map.clamp(me.pos + V2::from_angle(away) * 60.0);
                    plan.go(to, if sit.fire_recent { Pace::Rush } else { Pace::Quick }, 100, "routed: running from the fight");
                }
                plan.hold_fire = true;
                return;
            }
            NerveState::FallingBack => {
                if self.fall_back(obs, sit, plan) {
                    return;
                }
            }
            NerveState::Pinned if in_cut(obs.map, me.pos) => {
                // Pinned in a trench or hole: suppression keeps his head below the parapet (he
                // does not stand to fire, and the kernel refuses standing to a pinned man), but
                // below it he is already in cover, so a drill along the floor (crouched moves
                // from bay to bay, a grenade lobbed into the next bay) still goes on. Men in a
                // trench under fire worked along it with grenades (FM 21-100, 1941, trench
                // clearing; docs/03 V2, Brécourt; grade C). The stay ranks under the clearing
                // drill (72-80) and over consolidation and fire.
                plan.stay(70, "pinned: head down in the cut");
                plan.set_posture(70, Posture::Kneeling);
                if let Some(b) = sit.threat_bearing {
                    plan.turn_to_threat(b);
                    plan.watch = Some(Some((b, 0.6)));
                }
                return;
            }
            NerveState::Pinned => {
                // His appraisal (docs/10 §6, fine model only) chose to crawl to cover a few
                // metres off rather than lie in the open.
                let crawl_to = if me.pin_choice == rb_core::person::PinChoice::Crawl {
                    sit.threat.and_then(|th| self.memo.cover_from_here(obs.map, me.pos, th, 10.0)).filter(|c| c.dist(me.pos) > 1.5)
                } else { None };
                match crawl_to {
                    Some(c) => plan.go(c, Pace::Crawl, 90, "pinned: crawling to cover"),
                    None => plan.stay(90, "pinned: staying down"),
                }
                plan.set_posture(90, Posture::Prone);
                if let Some(b) = sit.threat_bearing {
                    plan.turn_to_threat(b);
                    plan.watch = Some(Some((b, 0.6)));
                }
                return;
            }
            NerveState::Shaken | NerveState::Steady => {}
        }
        if sit.under_fire {
            if let Some(b) = sit.threat_bearing {
                plan.turn_to_threat(b);
                plan.watch = Some(Some((b, 0.5)));
            }
            let crawling = matches!(plan.motion, Some((Motion::Go(_, Pace::Crawl), p)) if p >= 45);
            if in_cut(obs.map, me.pos) {
                // in a hole he is in cover: he stays in it and crouches (finish maps "down" to a
                // crouch below the parapet; he never lies down in it to fight)
                if !crawling {
                    plan.stay(60, "under fire: down in my hole");
                }
            } else if !crawling {
                let cover = sit.threat.and_then(|th| self.free_cover(obs, th));
                match cover {
                    Some(c) if c.dist(me.pos) > 1.5 && me.nerve == NerveState::Steady => plan.adjust(c, Pace::Rush, 60, "under fire: rushing to cover"),
                    Some(c) if c.dist(me.pos) > 1.5 => plan.adjust(c, Pace::Crawl, 60, "shaken: crawling to cover"),
                    _ => plan.stay(60, "under fire: getting down"),
                }
            }
            // under fire everyone gets down; behind a parapet the weapon layer brings him up
            // on a knee for each shot (duck and pop up)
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
        // hand grenades at close range (also at an enemy behind a wall, where rifle fire does not reach him)
        if me.grenades > 0 && t - self.last_grenade >= 8.0 {
            // A pinned man does not come up to throw, but he still lobs a grenade from where he
            // lies at an enemy in a trench or hole within a prone throw: the grenade is the
            // weapon for a man in a hole, and it is thrown from the prone position without
            // exposing the thrower (FM 23-30, 1944, hand grenades: prone throwing position;
            // FM 21-100, 1941; grade C/D). Without it an assault team pinned round the end of
            // the Brécourt trench lay 1-7 m from one German SMG gunner crouched in it, whom
            // their rifles could not reach below the parapet, while he shot and grenaded them
            // (102 near misses and five men hit in 80 s, seed 9).
            let pinned = me.nerve == NerveState::Pinned;
            let target = self.grenade_target(obs).filter(|(at, _)| !pinned || (in_cut(obs.map, *at) && !in_cut(obs.map, me.pos) && at.dist(me.pos) <= self.prone_reach(obs)));
            if let Some((at, behind_wall)) = target {
                let d = at.dist(me.pos);
                if me.posture == Posture::Prone && d > self.prone_reach(obs) {
                    // too far to throw lying down: come up on a knee first
                    plan.set_posture(80, Posture::Kneeling);
                    plan.stay(80, "grenade: coming up to throw");
                } else {
                    plan.grenade = Some(at);
                    plan.stay(80, if behind_wall { "grenade: enemy behind the wall" } else { "grenade: enemy within 30 m" });
                    self.last_grenade = t;
                }
                return;
            }
        }
        if me.nerve == NerveState::Pinned {
            // Pinned, with the enemy who is firing in plain sight at grenade range: going to
            // ground does not take him out of that man's fire, and he fires back from where he
            // lies or crouches (unaimed, as a pinned man's fire is: rb-effects PINNED_UNAIMED).
            // Immediate action on close contact is to return the fire at once (FM 21-75, 1944,
            // and FM 21-100, 1941: fire on an enemy who appears at close range; grade C/D: the
            // wording was not checked, CLOSE_RETURN_FIRE_M is an estimate). Without this a
            // pinned team lay 6-8 m from one German SMG gunner without firing while he shot
            // them one by one (Brécourt replays).
            // (A man firing a burst at him from a few metres is placed by the report and the
            // flash even when he is not picked out by eye: fire at where he was heard.)
            let close = sit.target.as_ref().filter(|tg| tg.visible && tg.firing && tg.dist <= CLOSE_RETURN_FIRE_M).map(|tg| (AimPoint::Contact(tg.key), tg.pos)).or_else(|| {
                obs.belief
                    .hostiles(me.side)
                    .filter(|c| !c.down && t - c.last_fired <= CLOSE_RETURN_FIRE_S && c.pos.dist(me.pos) <= CLOSE_RETURN_FIRE_M && c.err_m <= c.pos.dist(me.pos) + 5.0)
                    .min_by(|a, b| a.pos.dist(me.pos).total_cmp(&b.pos.dist(me.pos)).then(a.key.0.cmp(&b.key.0)))
                    .map(|c| (AimPoint::Area(c.pos), c.pos))
            });
            if let Some((at, pos)) = close {
                if t - self.last_shot >= self.doc.fire_interval_s(class, false) && !self.friend_in_line(obs, pos) {
                    let mut rng = rng_for(obs, 4);
                    let rounds = self.doc.burst(class, &mut rng).min(me.loaded).max(1);
                    plan.weapon.push(Act::Fire { at, rounds });
                    self.last_shot = t;
                    plan.note(91, "pinned: firing back at the enemy close in front");
                }
                return;
            }
            if let Some(th) = sit.threat.filter(|_| !in_cut(obs.map, me.pos)) {
                let mut rng = rng_for(obs, 1);
                // (not into the ground in front of him: he does not raise himself to clear it)
                if t - self.last_shot >= 4.0 && rng.chance(0.15) && self.line_of_fire(obs, th) == Some(me.posture) {
                    let rounds = self.doc.burst(class, &mut rng).min(me.loaded).max(1);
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
        self.fire_up = None;
        let defending = matches!(task, Some(Task::Defend { .. } | Task::SupportByFire { .. }));
        let max_r = self.doc.max_range_m(class);
        let open_r = self.open_range(class, defending);
        // Fire control. An order without fire at will means: hold fire until the enemy is at
        // close range, or I am fired upon, or the leader gives "open fire" (voice or whistle).
        // "Fired upon" means effective fire on me (a hit, several near misses at once, or heavy
        // suppression), not stray rounds or area fire raking the line: fire is withheld to keep
        // the positions concealed until it can be decisive (FM 7-10, 1942, defence: fire control;
        // grade C), and that reason lapses once the enemy is plainly hitting my position.
        let at_will = sit.order.as_ref().is_none_or(|o| o.fire_at_will);
        if !at_will && self.fire_perm.is_none() && sit.under_fire && sit.heavy {
            self.fire_perm = Some(true); // the fire fight has begun
        }
        let holding = !at_will && self.fire_perm != Some(true);
        let perm = !holding && self.fire_perm != Some(false);
        let support_point = match task {
            Some(Task::SupportByFire { target, .. } | Task::Suppress { target }) => Some(target),
            _ => None,
        };
        if let Some(tg) = &sit.target {
            // A machine gun of a base of fire keeps its fire on the target it was given (the
            // enemy at the point of the assault) and does not chase targets of opportunity
            // elsewhere along the enemy position; only an enemy close enough to threaten the gun
            // itself is engaged off the target (FM 23-55, 1942, and FM 7-10, 1944: fire
            // distribution by the section leader; the base of fire keeps the enemy at the point
            // of the assault down until the assault arrives; grade C).
            let off_target = support_point.is_some_and(|p| {
                matches!(class, WeaponClass::Lmg | WeaponClass::Gpmg) && tg.pos.dist(p) > SUPPORT_TRAVERSE_HALF_M + SUPPORT_REACH_EXTRA_M && tg.dist > SUPPORT_SELF_DEFENCE_M
            });
            let lifted = off_target || support_point.is_some_and(|p| !self.support_safe(obs, p, tg.pos, true));
            let self_defence = (sit.under_fire || (sit.last_fire_age < 10.0 && tg.firing)) && tg.dist <= max_r;
            let allowed = if holding {
                tg.dist <= CLOSE_RANGE_M && self.fire_perm != Some(false)
            } else {
                self_defence || (perm && (tg.dist <= open_r || (tg.firing && tg.dist <= max_r)))
            };
            let refused = self.fire_refused.is_some_and(|(a, at)| a == AimPoint::Contact(tg.key) && t - at < 3.0);
            // an unseen target (heard, or lost from view) only with a line of fire to it
            let line = if tg.visible || moving { Some(me.posture) } else if allowed && !lifted && !refused { self.line_of_fire(obs, tg.pos) } else { None };
            if allowed && !lifted && !refused && line.is_some() && !self.friend_in_line(obs, tg.pos) {
                self.fire_up = line.filter(|p| *p != me.posture && (*p == Posture::Kneeling || (*p == Posture::Standing && crate::opening::at_wall(obs.map, me.pos, tg.pos))));
                if moving {
                    if tg.dist <= 60.0 && t - self.last_shot >= self.doc.fire_interval_s(class, true) {
                        let mut rng = rng_for(obs, 2);
                        let rounds = self.doc.burst(class, &mut rng).min(me.loaded).max(1);
                        jog_to_fire(plan);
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
        // Assault fire at the enemy's known or suspected places when none is in sight: the men
        // closing on the objective, and the clearing party along the work, keep the defenders'
        // heads down with fire from the hip or shoulder as they go (FM 7-10, 1944: assault fire
        // is delivered while advancing at likely enemy locations, to keep him down until the
        // assault arrives; grade C).
        if self.assault_fire && perm && sit.target.as_ref().is_none_or(|tg| !tg.visible) {
            if let Some(p) = self.assault_fire_point(obs, sit) {
                if t - self.last_shot >= self.doc.fire_interval_s(class, true) && !self.friend_in_line(obs, p) && (moving || self.line_of_fire(obs, p).is_some()) {
                    let mut rng = rng_for(obs, 5);
                    let rounds = self.doc.burst(class, &mut rng).min(me.loaded).max(1);
                    if moving {
                        jog_to_fire(plan);
                    }
                    plan.weapon.push(Act::Fire { at: AimPoint::Area(p), rounds });
                    self.last_shot = t;
                    plan.note(76, "assault fire at the enemy's position");
                    return;
                }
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
        // Under a fire order (docs/31 §11) fire ceases when the enemy disappears: no area fire at
        // where he was believed, unless the order is to fire on a place (support by fire,
        // suppress): IDR 1911 ¶254 "a cessation of fire when the enemy disappears", ¶419
        // "suspending fire when there is nothing to shoot at" (A).
        let ceased = on(&I7_FIRE_RATE) && self.fire_rate.is_some() && support_point.is_none() && !self.assault_fire;
        if perm && !ceased {
            if let Some(p) = self.area_target(obs, sit) {
                let line = if p.dist(me.pos) <= max_r { self.line_of_fire(obs, p) } else { None };
                if line.is_some() && !self.friend_in_line(obs, p) {
                    self.fire_up = line.filter(|q| *q != me.posture && (*q == Posture::Kneeling || (*q == Posture::Standing && crate::opening::at_wall(obs.map, me.pos, p))));
                    self.shoot(obs, AimPoint::Area(p), p, false, class, plan);
                }
            }
        }
    }

    /// Where assault fire goes with no enemy in sight (`weapon`): in the clearing drill, the
    /// enemy (seen or presumed) next along the work; closing on the objective, the enemy believed
    /// nearest to it (a man heard firing counts), else the objective itself. Within
    /// ASSAULT_FIRE_RANGE_M only.
    fn assault_fire_point(&self, obs: &Observation, sit: &Sit) -> Option<V2> {
        let me = obs.me;
        let Some(Task::Assault { obj }) = sit.order.as_ref().map(|o| o.task.clone()) else { return None };
        let p = if self.on_obj {
            let (f, _) = self.clear_last?;
            if !f.enemy_s.is_finite() || f.enemy_s > f.work.len() {
                return None;
            }
            f.work.point(f.enemy_s)
        } else {
            obs.belief
                .hostiles(me.side)
                .filter(|c| !c.down && obs.t - c.last_seen.max(c.last_fired) <= 30.0 && c.pos.dist(obj) <= ASSAULT_FIRE_OBJ_R_M)
                .min_by(|a, b| a.pos.dist(obj).total_cmp(&b.pos.dist(obj)).then(a.key.0.cmp(&b.key.0)))
                .map_or(obj, |c| c.pos)
        };
        (p.dist(me.pos) <= ASSAULT_FIRE_RANGE_M).then_some(p)
    }

    fn area_target(&mut self, obs: &Observation, sit: &Sit) -> Option<V2> {
        let me = obs.me;
        let order = sit.order.as_ref()?;
        let (point, support) = match order.task {
            Task::SupportByFire { target, .. } | Task::Suppress { target } => (target, true),
            Task::Assault { obj } if matches!(self.mode, Mode::Bounding { .. }) && matches!(self.team(), Team::Base | Team::Scouts) => (obj, false),
            _ => return None,
        };
        // Supporting fire along a linear work is shifted ahead of the clearing party, along the
        // work, and never onto the stretch being cleared (FM 7-10, 1944; grade C).
        // Friends believed outside my unit, read once for the three uses below.
        let far = if support { self.far_friends(obs) } else { Vec::new() };
        if support {
            if let Some((w, front)) = self.party_front(obs, point, &far) {
                let s = w.along(point).max(front + clearing::SHIFT_AHEAD_M);
                if s > w.len() {
                    return None; // nothing left along the work beyond the party: hold fire
                }
                let aim = w.point(s);
                return (!far.iter().any(|f| clearing::endangers(obs.map, Self::gun_eye(obs), aim, *f))).then_some(aim);
            }
        }
        if self.shifted {
            return Some(point + (point - me.pos).norm() * 100.0);
        }
        // A target on a linear work (a trench, or a bank the enemy lines) is a linear target: the
        // supporting weapon distributes its fire over the stretch held by the enemy round the
        // target point, traversing from burst to burst, instead of firing every burst at one
        // spot or at a heard report placed tens of metres off it (FM 23-45, 1940, Browning MG
        // M1919A4: distributed fire over a target of width, traversing between bursts; FM 7-10,
        // 1944: the base of fire keeps the whole objective under fire; grade C. Sweep width and
        // step grade D).
        if support {
            if let Some(w) = self.work_at(obs, point) {
                // Two or more guns of one section on one linear target split it: each gun
                // distributes its fire over its own part, the right gun on the right part and
                // the left gun on the left (FM 23-55, 1942, distribution of fire by a section:
                // each gun takes the part of the target that corresponds to its place in the
                // section; grade C, wording not checked). Before, both guns swept the whole 50 m and a point of
                // the target was fired on once every ~30-60 s, far longer than suppression
                // lasts (SUPP_TAU_S ~5 s); the MG 42 and the Gruppe leader at the end the
                // assault entered were left free most of the time.
                let (lo, width) = self.gun_share(obs, &w, w.along(point) - SUPPORT_TRAVERSE_HALF_M, 2.0 * SUPPORT_TRAVERSE_HALF_M);
                let n = (width / SUPPORT_TRAVERSE_STEP_M).round().max(1.0) as u32;
                for _ in 0..=n {
                    // back and forth over [lo, lo + width]
                    let k = self.traverse_k % (2 * n);
                    let j = if k <= n { k } else { 2 * n - k };
                    let s = lo + j as f64 * width / n as f64;
                    let aim = w.point(s);
                    // A part of the target the gun cannot reach from where it is (masked by a
                    // bank, a hedge corner, the lip of the work) is passed over for the next
                    // part, as a part where friends are (FM 23-55, 1942: the gunner distributes
                    // his fire over the target he can engage; grade C). Before, the traverse
                    // stepped on only when a burst was fired, so a gun whose first point was
                    // masked never fired: at brecourt-real both M1919s were laid on the trench's
                    // west end behind the hedge corner and fired nothing at their target in the
                    // first two minutes (seed 1, docs/31 §8.2).
                    if !far.iter().any(|f| clearing::endangers(obs.map, Self::gun_eye(obs), aim, *f)) && self.line_of_fire(obs, aim).is_some() {
                        return Some(aim);
                    }
                    self.traverse_k = self.traverse_k.wrapping_add(1);
                }
                return None;
            }
        }
        let heard = obs
            .belief
            .hostiles(me.side)
            .filter(|c| !c.visible && c.pos.dist(point) <= 100.0)
            .max_by(|a, b| a.last_fired.total_cmp(&b.last_fired).then(b.key.0.cmp(&a.key.0)))
            .map(|c| c.pos);
        let aim = heard.unwrap_or(point);
        if support && far.iter().any(|f| clearing::endangers(obs.map, Self::gun_eye(obs), aim, *f)) {
            return None;
        }
        Some(aim)
    }

    /// The nearest enemy who is on me (CLOSE_ASSAULT_ENEMY_M), from belief.
    fn enemy_on_me(&self, obs: &Observation) -> Option<V2> {
        let me = obs.me;
        let t = obs.t;
        obs.belief
            .hostiles(me.side)
            .filter(|c| !c.down && (c.visible || (t - c.last_fired <= CLOSE_ASSAULT_HEARD_S && c.err_m <= CLOSE_ASSAULT_ERR_M)))
            .map(|c| c.pos)
            .filter(|p| p.dist(me.pos) <= CLOSE_ASSAULT_ENEMY_M)
            .min_by(|a, b| a.dist(me.pos).total_cmp(&b.dist(me.pos)))
    }

    /// Where to withdraw along the trench I am in, away from the enemy at `enemy`: WITHDRAW_BOUND_M
    /// along it, if that is at least WITHDRAW_MIN_M (not the end of the work) and no enemy is
    /// believed on that stretch. None: no way out along the work.
    fn withdraw_route(&mut self, obs: &Observation, enemy: V2) -> Option<V2> {
        let me = obs.me;
        let tr = self.trench_map.get_or_insert_with(|| trenches(obs.map));
        let w = tr.iter().filter(|w| w.holds(me.pos, 4.0, 2.0)).min_by(|x, y| x.lateral(me.pos).total_cmp(&y.lateral(me.pos))).copied()?;
        let (s_me, s_e) = (w.along(me.pos), w.along(enemy));
        if (s_me - s_e).abs() < 0.5 {
            return None;
        }
        let w = if s_me > s_e { w } else { w.flipped() };
        let s_me = w.along(me.pos);
        let to = (s_me + WITHDRAW_BOUND_M).min(w.len());
        if to - s_me < WITHDRAW_MIN_M {
            return None;
        }
        let blocked = obs.belief.hostiles(me.side).filter(|c| !c.down && !c.heard_only && w.holds(c.pos, 4.0, 2.0)).any(|c| {
            let s = w.along(c.pos);
            s > s_me + 1.0 && s <= to + WITHDRAW_CLEAR_M
        });
        (!blocked).then(|| w.point_in(obs.map, to))
    }

    /// Falling back (docs/10 §3): back to cover in the rear, to his leader if he is behind him,
    /// else to the nearest friend behind him, else FALLBACK_STEP_M straight back; there he lies
    /// in cover facing the threat until his nerve recovers (rb-senses: quiet, cohesion, a leader
    /// rallying him), and goes back again if the fire finds him there. A man in a hole keeps his
    /// head down in it: holding a position, until he recovers (leaving a foxhole under fire was
    /// worse than staying in it; docs/03 V1, the I&R platoon held in its holes); otherwise
    /// until the fire slackens. A man whose
    /// orders already take him back (a withdrawal) goes with them. Movement toward the threat is
    /// refused (`finish`), so he rejoins only once recovered. False when no
    /// threat is known (he then behaves as a shaken man).
    fn fall_back(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) -> bool {
        let me = obs.me;
        let t = obs.t;
        let Some(th) = sit.threat.or_else(|| sit.threat_bearing.map(|b| me.pos + V2::from_angle(b) * 100.0)) else {
            self.fallback = None;
            return false;
        };
        let d_me = me.pos.dist(th);
        // already going back by his orders (a withdrawal, "fall back!"): he goes with them
        if let Some((Motion::Go(to, _), _)) = plan.motion {
            if to.dist(th) > d_me + 5.0 {
                plan.hold_fire = true;
                return true;
            }
        }
        // In a hole: the hole is his cover. Holding a position he stays down in it while the enemy
        // is not close; otherwise (the assault on him, or not holding) he leaves it once the fire
        // slackens (an enemy on him: `close_assault` / `give_up`).
        let close = obs.belief.hostiles(me.side).any(|c| !c.heard_only && t - c.last_seen <= 10.0 && c.pos.dist(me.pos) <= FALLBACK_HOLD_CLEAR_M);
        let holding = !close && matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Defend { .. }));
        if in_cut(obs.map, me.pos) && (sit.under_fire || holding) {
            plan.stay(85, "falling back: head down in the hole");
            plan.set_posture(85, Posture::Kneeling);
            plan.turn_to_threat(bearing(me.pos, th));
            plan.hold_fire = true;
            return true;
        }
        let again = self.fallback.is_some_and(|(to, since)| to.dist(me.pos) <= 3.0 && sit.under_fire && t - since > FALLBACK_AGAIN_S);
        if self.fallback.is_none() || again {
            let behind = |p: &V2| p.dist(th) >= d_me + 15.0;
            let leader = obs.billet.unit_leader.filter(|&l| l != me.id).and_then(|l| sit.friend_pos(obs, l)).filter(|p| behind(p) && p.dist(me.pos) <= 150.0);
            let friend = || {
                obs.belief
                    .friends
                    .iter()
                    .filter(|f| f.who != me.id && f.status != FriendStatus::Down && t - f.at <= 30.0)
                    .map(|f| sit.friend_pos(obs, f.who).unwrap_or(f.pos))
                    .filter(|p| behind(p) && p.dist(me.pos) <= 80.0)
                    .min_by(|a, b| a.dist(me.pos).total_cmp(&b.dist(me.pos)))
            };
            let base = leader.or_else(friend).unwrap_or(me.pos + (me.pos - th).norm() * FALLBACK_STEP_M);
            let to = self.memo.cover_near(obs.map, base, th, 15.0).filter(|c| c.dist(th) >= d_me + 10.0).unwrap_or(base);
            self.fallback = Some((obs.map.clamp(to), t));
        }
        let Some((to, _)) = self.fallback else { return false };
        if to.dist(me.pos) > 2.0 {
            plan.go(to, if sit.under_fire { Pace::Rush } else { Pace::Quick }, 85, "falling back: to cover in the rear");
            plan.hold_fire = true;
        } else {
            plan.stay(85, "fallen back: in cover, recovering");
            plan.set_posture(85, Posture::Prone);
            plan.turn_to_threat(bearing(me.pos, th));
            plan.watch = Some(Some((bearing(me.pos, th), 0.6)));
        }
        true
    }

    /// Close assault on a man holding a position (a Defend order): the enemy is on him (in his trench or at its lip,
    /// `enemy_on_me`) and his nerve has gone (shaken or broken). He gets away along the trench
    /// if he can (`close_assault`, in the reflex layer), else he gives himself up: weapon down,
    /// hands up (`Act::Surrender`; the kernel logs `Event::Surrendered`). A man who cannot move
    /// (mobility < 0.3) has no way out either.
    ///
    /// Sources: defenders reached by the assault seldom fought it out; they withdrew or
    /// surrendered (Rowland, *The Stress of Battle*, 2006, on close combat, seen via secondary
    /// summaries: grade C/D, unverified at the primary; docs/03 row 21). Wehrmacht soldiers
    /// surrendered when their primary group had broken up round them or their position was
    /// lost, rarely while the group held together (Shils & Janowitz, "Cohesion and
    /// Disintegration in the Wehrmacht in World War II", *Public Opinion Quarterly* 12, 1948;
    /// grade C, qualitative): here only a shaken or broken man gives up, and nerve already
    /// carries cohesion, the leader's presence and isolation (rb-senses nerve model). At
    /// Brécourt about 12 of ~50-60 Germans were captured (docs/03 V2, Wikipedia infobox from
    /// Winters' account; one witness, grade D) and others left the trench for the manor. No
    /// rate is set: the decision follows from the state; how often it comes about is an
    /// outcome, checked against the Brécourt band, not fitted to it.
    /// Launchers against works (docs/31 §10.5; switch I6_LAUNCHER_WORKS, read by the caller). A man with a light
    /// anti-armour or HE launcher (class AntiTank, fired from the shoulder: not a placed charge)
    /// fires it at an enemy he sees firing from a field work (a trench or pit: an excavation on
    /// the map) within the launcher's range against a point target (its `battle_zero_m`) and
    /// beyond WORK_MIN_M, while his own position is under fire and no enemy armour is believed
    /// about (the launcher is kept for vehicles when there are any). The manuals give the
    /// rocket launcher and its successors works as a second role: FM 23-30 (1944), the 2.36-inch
    /// rocket launcher's use against pillboxes, emplacements and buildings; the British 66 mm
    /// and 84 mm against bunkers and sangars (grade C: the wording to be quoted from the page;
    /// docs/31 §10.5). The round goes through the ordinary fire path, and its warhead bursts
    /// where it ends (the kernel's `he_burst`): what that does to men behind the cover it
    /// strikes is rb-effects', not this rule's. He takes the launcher up, aims for the
    /// anti-tank aim time, fires one round, and puts it away again (back to his own weapon)
    /// when it is spent or no such target has been held for WORK_LET_GO_S.
    pub(crate) fn launcher_on_work(&mut self, obs: &Observation, sit: &Sit, aim_s: f64) -> Option<(Vec<Act>, &'static str)> {
        const WORK_MIN_M: f64 = 15.0; // backblast and arming distance of the shoulder rockets (D)
        const WORK_LET_GO_S: f64 = 20.0; // (D)
        const PLACED_M: f64 = 5.0;
        let me = obs.me;
        let t = obs.t;
        let in_hand = me.weapon == Some(WeaponClass::AntiTank) && me.weapon_range_m > PLACED_M;
        let slung = me.second == Some(WeaponClass::AntiTank) && me.second_rounds > 0 && me.second_range_m > PLACED_M;
        let free = me.busy == Busy::Free;
        let rounds = if in_hand { me.loaded + me.spare } else if slung { me.second_rounds } else { 0 };
        // put it away again: spent, or no target held for a while (only one he took up himself)
        if in_hand && self.took_launcher && me.second.is_some_and(|c| c != WeaponClass::AntiTank) && (rounds == 0 || t - self.work_held_at > WORK_LET_GO_S) {
            if !free {
                return Some((vec![], "launcher: putting it away"));
            }
            self.took_launcher = false;
            self.work_aim = None;
            return Some((vec![Act::SwitchWeapon], "launcher: back to his own weapon"));
        }
        if rounds == 0 || !free || matches!(me.nerve, NerveState::Pinned | NerveState::FallingBack | NerveState::Broken) || !sit.fire_recent {
            return None;
        }
        let armour = obs.belief.vehicles.iter().any(|v| v.side.is_some_and(|s| s != me.side) && !v.knocked_out && v.class.is_some_and(|k| k.armoured()) && t - v.last_seen < 60.0);
        if armour {
            return None;
        }
        let range = if in_hand { me.weapon_range_m } else { me.second_range_m };
        let target = obs
            .belief
            .hostiles(me.side)
            .filter(|c| !c.down && !c.heard_only && c.visible && t - c.last_fired <= 30.0)
            .filter(|c| (WORK_MIN_M..=range).contains(&c.pos.dist(me.pos)) && in_cut(obs.map, c.pos))
            .filter(|c| !self.friend_in_line(obs, c.pos))
            .min_by(|a, b| a.pos.dist(me.pos).total_cmp(&b.pos.dist(me.pos)).then(a.key.0.cmp(&b.key.0)))
            .map(|c| c.key)?;
        self.work_held_at = t;
        if !in_hand {
            self.took_launcher = true;
            self.work_aim = None;
            return Some((vec![Act::SwitchWeapon], "launcher: taken up against the work"));
        }
        let mut acts = vec![];
        if me.posture == Posture::Prone {
            acts.push(Act::Posture(Posture::Kneeling));
        }
        let at = AimPoint::Contact(target);
        match self.work_aim {
            Some((k, since)) if k == target && me.aiming == Some(at) && t - since >= aim_s && me.loaded > 0 => {
                acts.push(Act::Fire { at, rounds: 1 });
                self.work_aim = None;
                Some((acts, "launcher: fire at the work"))
            }
            Some((k, _)) if k == target && me.aiming == Some(at) => Some((acts, "launcher: aim at the work")),
            _ => {
                acts.push(Act::Aim(at));
                self.work_aim = Some((target, t));
                Some((acts, "launcher: aim at the work"))
            }
        }
    }

    pub(crate) fn give_up(&mut self, obs: &Observation, sit: &Sit) -> bool {
        let me = obs.me;
        // His post's leader has given it up (`post_gives_up`): he follows the word unless he can
        // get away along the work (docs/31 §9.4; docs/42 §20: the surrender of a post is decided
        // in the group and given by its NCO).
        // (the word replaces his Defend order in his belief: it is the word, not the order, that
        // says he was holding the post)
        if self.post_word(obs) {
            let enemy = obs.belief.hostiles(me.side).filter(|c| !c.down && !c.heard_only).map(|c| c.pos).min_by(|a, b| a.dist(me.pos).total_cmp(&b.dist(me.pos)));
            if let Some(e) = enemy {
                if !me.capacities.can_walk() || !in_cut(obs.map, me.pos) || self.withdraw_route(obs, e).is_none() {
                    return true;
                }
            }
        }
        // A man with nothing left to fight with (no round for either weapon, no grenade) has
        // no choice to make when the enemy is on him, whatever his nerve: he gives himself up
        // if he cannot get away along the work. Before, a German rifleman who had fired his
        // last round stayed steady in his pit at Omaha until the end, 40 m from the Americans
        // on the crest. Shils & Janowitz (1948) on the Wehrmacht's prisoners: surrender once
        // the means of resistance were gone ("out of ammunition") was accepted in the units
        // themselves as a soldier's end of the fight (grade C, qualitative); Stouffer (1949):
        // fear rose with helplessness.
        let disarmed = me.loaded + me.spare + me.second_rounds == 0 && me.grenades == 0;
        if !me.nerve.stressed() && !disarmed {
            return false;
        }
        // The order does not decide whether a man can be taken: any man on foot whose nerve has
        // gone (or who has nothing to fight with), with an enemy on him and no way out, gives
        // himself up, an attacker or a crewman who has bailed out as much as a man holding a
        // post (docs/65 §65.18.3). Before, only a man on a Defend order could: the crewmen of
        // the tanks knocked out at El Firdan lay routed in the open with Egyptians 1-10 m from
        // them for two or three minutes and never gave up, where the record has four taken
        // (docs/65 §65.10 row 8). Sources: the overrun remnant "will then have to surrender or
        // withdraw under the most hazardous circumstances" (SR99 p. 58, docs/42 §20.2, B);
        // passive surrender, men "waiting to be overrun" (SJ48 p. 283, A/B); unless they could
        // withdraw, twice as many surrendered as were killed (ROW89 p. 589, B). What the order
        // still decides: the way out. A man holding a work gets away only along it
        // (`withdraw_route`); an attacker who has broken into a work and loses his nerve goes
        // back the way he came, over the parapet (the broken reflex), so in a work only the
        // defender is trapped. In the open no one gets away from an enemy within
        // CLOSE_ASSAULT_ENEMY_M who sees him (a man who rises and runs at grenade range is shot
        // down: the "most hazardous circumstances" of SR99). A tank on him (`tank_on_me`) is
        // kept to the man holding a house or a hole, as before (Singling; docs/23 §4): a
        // tank cannot take a man, and an attacker in the open goes to ground or back from it.
        let in_position = matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Defend { .. }));
        let Some(enemy) = self.enemy_on_me(obs).or_else(|| if in_position { Self::tank_on_me(obs) } else { None }) else { return false };
        if !me.capacities.can_walk() {
            return true;
        }
        if in_cut(obs.map, me.pos) {
            return in_position && self.withdraw_route(obs, enemy).is_none();
        }
        true
    }

    /// Has his post's leader given the word to give the post up (a `Task::Word` "surrender" to
    /// his unit, from its leader)?
    fn post_word(&self, obs: &Observation) -> bool {
        let bv = obs.billet;
        obs.belief.orders.iter().chain(self.held.iter()).any(|o| o.to == bv.unit && o.task == Task::Word { word: POST_SURRENDER_WORD } && Some(o.issuer) != Some(obs.me.id))
    }

    /// The leader of a post holding a position decides for it (docs/31 §9.4; docs/42 §20, the
    /// engineer's table: the decision belongs to the post, not the man; it comes when the enemy
    /// is at grenade range of the post or firing into its pits, there is no way back, and its
    /// means of resistance are going: Shils & Janowitz 1948, Rowland 1989, the Tobruk posts
    /// (AOH pp. 209-214: 11 of 13 posts entered gave up); losses are a weak and late term).
    /// By his belief: an enemy within POST_ENEMY_M of him or of a man of his he sees up; no way
    /// back for himself (out of a work, or no route along it); and one of: half or more of his
    /// post believed hit, he himself shaken or broken, or nothing left to fight with. True: he
    /// gives the word now (`Some(order)`, said to his unit) and gives himself up after it.
    pub(crate) fn post_gives_up(&mut self, obs: &Observation, sit: &Sit) -> Option<Order> {
        let me = obs.me;
        let bv = obs.billet;
        if !on(&I5_POST_GIVES_UP) || !bv.is_leader || bv.unit_members.len() < 2 || !matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Defend { .. })) {
            return None;
        }
        let t = obs.t;
        let mine_up: Vec<V2> = bv.unit_members.iter().filter(|&&m| m != me.id).filter_map(|&m| obs.belief.friend(m)).filter(|f| t - f.at <= 30.0 && !matches!(f.status, FriendStatus::Down | FriendStatus::Wounded)).map(|f| f.pos).chain(std::iter::once(me.pos)).collect();
        let enemy = obs.belief.hostiles(me.side).filter(|c| !c.down && !c.heard_only && t - c.last_seen <= 10.0).map(|c| c.pos).filter(|p| mine_up.iter().any(|q| q.dist(*p) <= POST_ENEMY_M)).min_by(|a, b| a.dist(me.pos).total_cmp(&b.dist(me.pos)))?;
        let hit = bv.unit_members.iter().filter(|&&m| m != me.id).filter(|&&m| obs.belief.friend(m).is_some_and(|f| matches!(f.status, FriendStatus::Down | FriendStatus::Wounded))).count();
        let n = bv.unit_members.len();
        let disarmed = me.loaded + me.spare + me.second_rounds == 0 && me.grenades == 0;
        let going = 2 * hit >= n || me.nerve.stressed() || disarmed;
        if !going {
            return None;
        }
        let no_way = !me.capacities.can_walk() || !in_cut(obs.map, me.pos) || self.withdraw_route(obs, enemy).is_none();
        if !no_way {
            return None;
        }
        Some(Order { id: ((me.id.0 as u64) << 32) | (1 << 29), issuer: me.id, to: bv.unit, task: Task::Word { word: POST_SURRENDER_WORD }, trigger: rb_core::c2::Trigger::Now, fire_at_will: false, issued_at: t })
    }

    /// An enemy fighting vehicle (tank, assault gun; not knocked out) seen in the last
    /// TANK_ON_ME_S within TANK_ON_ME_M of me: a shaken man holding a house or a hole gives
    /// himself up to it as to infantry on him (`give_up`; docs/23 §4). Singling (docs/13 §6.1):
    /// the grenadiers in the houses surrendered once the Shermans were at the walls with the
    /// infantry (56 prisoners); a tank's machine guns and gun at a few tens of metres leave no
    /// fighting chance to men with rifles. Grade C for the behaviour, D for the distance (a
    /// tank at the wall of the house or across the street).
    fn tank_on_me(obs: &Observation) -> Option<V2> {
        let me = obs.me;
        obs.belief
            .vehicles
            .iter()
            .filter(|v| !v.knocked_out && v.side.is_some_and(|s| s != me.side) && !v.heard_only && (v.visible || obs.t - v.last_seen <= TANK_ON_ME_S))
            .map(|v| v.pos)
            .filter(|p| p.dist(me.pos) <= TANK_ON_ME_M)
            .min_by(|a, b| a.dist(me.pos).total_cmp(&b.dist(me.pos)))
    }

    /// The other half of `give_up`: a shaken or broken man in a trench with the enemy on him and
    /// a way out along it withdraws, crouched along the floor, instead of standing up and running
    /// across the open (the broken reflex) or staying to be killed. True when he does.
    fn close_assault(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan) -> bool {
        let me = obs.me;
        if !me.nerve.stressed() || !in_cut(obs.map, me.pos) || !matches!(sit.order.as_ref().map(|o| &o.task), Some(Task::Defend { .. })) {
            return false;
        }
        let Some(enemy) = self.enemy_on_me(obs) else { return false };
        let Some(to) = self.withdraw_route(obs, enemy) else { return false };
        plan.go(to, Pace::Rush, 100, "close assault: withdrawing along the trench");
        plan.set_posture(100, Posture::Kneeling);
        plan.hold_fire = true;
        true
    }

    /// My gun's share of a linear target [lo, lo + width] (distance along `w`) when the guns of
    /// my unit fire on it together (`area_target`): the guns able to fire are ordered by where
    /// they stand along the target's direction, and the k-th of n takes the k-th of n equal
    /// parts. A lone gun, or a man who is no gunner, takes the whole.
    fn gun_share(&self, obs: &Observation, w: &LinearWork, lo: f64, width: f64) -> (f64, f64) {
        let me = obs.me;
        if !matches!(me.weapon, Some(WeaponClass::Lmg | WeaponClass::Gpmg)) || gunner_billet(self.role).is_some() {
            return (lo, width);
        }
        let roles = self.roles(obs);
        let mut guns: Vec<(f64, PersonId)> = roles
            .iter()
            .filter(|(p, r)| *r == self.role && Self::alive(obs, *p))
            .filter_map(|(p, _)| if *p == me.id { Some(me.pos) } else { obs.belief.friend(*p).map(|f| f.pos) }.map(|q| (w.along(q), *p)))
            .collect();
        guns.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let n = guns.len().max(1);
        let k = guns.iter().position(|g| g.1 == me.id).unwrap_or(0);
        let part = width / n as f64;
        (lo + k as f64 * part, part)
    }

    /// The muzzle end of a line of fire from where I am: my eye in the posture I fire from (in a
    /// dug position standing on its floor or step; otherwise kneeling, the posture a gunner behind
    /// a bank fires from at least).
    fn gun_eye(obs: &Observation) -> rb_core::V3 {
        let me = obs.me;
        let posture = if in_cut(obs.map, me.pos) { Posture::Standing } else if me.posture == Posture::Standing { Posture::Standing } else { Posture::Kneeling };
        me.pos.with_z(obs.map.base_z(me.pos, posture) + posture.eye_height_m())
    }

    /// Friends outside my unit believed up and about (where a base of fire believes the
    /// assaulting men are).
    fn far_friends(&self, obs: &Observation) -> Vec<V2> {
        let me = obs.me;
        obs.belief
            .friends
            .iter()
            // a base of fire that loses sight of the assault (gone into the trench, behind the
            // bank) presumes it still where last seen for a few minutes, and keeps its fire off
            // the wounded lying there too (FM 7-10, 1944: supporting fire lifts or shifts by the
            // assault's progress, not by whether it is in view; grade C, 180 s grade D)
            .filter(|f| f.who != me.id && !obs.billet.unit_members.contains(&f.who) && obs.t - f.at <= 180.0)
            .map(|f| f.pos)
            .collect()
    }

    /// For a base of fire whose target lies on a linear work: the work, oriented in the
    /// direction the clearing party rolls, and the party's front along it (the farthest friend
    /// believed on the work). Without friends seen on the work, after "shift fire" the front is
    /// taken at the target itself (the party is about to enter). None if the target is not on a
    /// work, or there is no party on it and no shift was called.
    /// The linear work (trench, or bank) a support target point lies on, if any.
    fn work_at(&mut self, obs: &Observation, point: V2) -> Option<LinearWork> {
        let tr = self.trench_map.get_or_insert_with(|| trenches(obs.map));
        tr.iter()
            .filter(|w| w.holds(point, 6.0, 3.0))
            .min_by(|x, y| x.lateral(point).total_cmp(&y.lateral(point)))
            .copied()
            .or_else(|| crate::ground::bank_near(obs.map, point, 6.0, obs.me.pos))
    }

    fn party_front(&mut self, obs: &Observation, point: V2, far: &[V2]) -> Option<(LinearWork, f64)> {
        let work = self.work_at(obs, point)?;
        let on: Vec<f64> = far.iter().filter(|p| work.holds(**p, 8.0, 5.0)).map(|p| work.along(*p)).collect();
        if on.is_empty() && !self.shifted {
            return None;
        }
        let s_pt = work.along(point);
        // the party rolls from where it is toward the target (latched, so that it does not turn
        // about once the party has passed the target); without a party seen, away from the
        // nearer end of the work
        // (a party that broke in on the target stretch itself rolls from the nearer end of the
        // work toward the far one: the side of the target point it happens to be seen on first
        // says nothing; before, a friend mark a few metres past the point latched the shift the
        // wrong way and the base of fire fell silent for the rest of the fight)
        let dir = *self.shift_dir.get_or_insert_with(|| {
            if on.is_empty() {
                // away from the nearer end, as documented above (the test was inverted)
                return s_pt < work.len() * 0.5;
            }
            let m = on.iter().sum::<f64>() / on.len() as f64;
            if (m - s_pt).abs() <= SUPPORT_TRAVERSE_HALF_M { m < work.len() * 0.5 } else { m <= s_pt }
        });
        let w = if dir { work } else { work.flipped() };
        // The party's front: the farthest friend believed on the work, presumed to have cleared
        // on along it since he was last seen, at the pace of the drill (CLEAR_PRESUMED_M_S);
        // after "shift fire", at least the target point, presumed cleared on from it since the
        // signal. A party below the parapet is not seen from the base of fire 200 m off, and
        // its front stood still at the target point or the last place a man was seen: fire 35
        // m ahead of that fell into the bays the party held a minute later (FM 7-10, 1944:
        // supporting fire shifts by the assault's progress; grade C for the rule, D for the
        // pace; Brécourt, docs/03 V2).
        let t = obs.t;
        let me = obs.me.id;
        let units = &obs.billet.unit_members;
        let seen = obs
            .belief
            .friends
            .iter()
            .filter(|f| f.who != me && !units.contains(&f.who) && t - f.at <= 180.0 && w.holds(f.pos, 8.0, 5.0))
            .map(|f| w.along(f.pos) + CLEAR_PRESUMED_M_S * (t - f.at))
            .fold(f64::NEG_INFINITY, f64::max);
        let signalled = if self.shifted { w.along(point) + CLEAR_PRESUMED_M_S * (t - self.shifted_at).max(0.0) } else { f64::NEG_INFINITY };
        let front = seen.max(signalled);
        let front = if front.is_finite() { front.min(w.len()) } else { w.along(point) };
        Some((w, front))
    }

    /// May a base of fire fire at `aim` (its target point `point`) without endangering friends:
    /// not within the danger-close distance of any friend it believes there, and along a work
    /// only ahead of the clearing party's front by a margin (smaller for an aimed shot at a man
    /// seen than for area fire).
    fn support_safe(&mut self, obs: &Observation, point: V2, aim: V2, aimed: bool) -> bool {
        let far = self.far_friends(obs);
        if far.iter().any(|f| clearing::endangers(obs.map, Self::gun_eye(obs), aim, *f)) {
            return false;
        }
        match self.party_front(obs, point, &far) {
            Some((w, front)) => {
                let margin = if aimed { clearing::AIMED_AHEAD_M } else { clearing::SHIFT_AHEAD_M };
                !w.holds(aim, 8.0, 5.0) || w.along(aim) >= front + margin
            }
            None => !(self.shifted && point.dist(aim) <= 60.0),
        }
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
        // Behind a parapet: duck between shots (the reflex layer puts him down under fire)
        // and come up on a knee to aim and fire; prone→kneeling takes the kernel ~0.7 s.
        // In a dug position he crouches below ground between shots and stands up on the floor
        // or fire step to fire over the parapet (FM 21-100, 1941), unless the target can be
        // fired at from the crouch (along the trench he is in).
        let dug = in_cut(obs.map, me.pos);
        let parapet = if dug { !Self::fire_from(obs, Posture::Kneeling, pos) } else { self.fight_posture == Some(Posture::Kneeling) || self.fire_up == Some(Posture::Kneeling) };
        let mut up = if dug { Posture::Standing } else { Posture::Kneeling };
        // (WALL_POSTURE, docs/36 §14: behind a wall or at a loophole he comes up to the posture
        // that puts his eye over the top or in the hole, standing as well as kneeling)
        let stand_up = !dug && crate::opening::at_wall(obs.map, me.pos, pos) && (self.fight_posture == Some(Posture::Standing) || self.fire_up == Some(Posture::Standing));
        let parapet = parapet || stand_up;
        if stand_up { up = Posture::Standing; }
        let next_in = self.fire_gap(class, !aimed, dist) - (t - self.last_shot);
        if parapet && next_in <= 1.0 {
            plan.set_posture(65, up);
        }
        // An enemy along my trench (in the cut, a few bays off) is fired at crouched, along the
        // floor: from the fire step the line runs into the walls of the cut. Before, a man
        // standing to fire over the parapet kept firing into the earth at an enemy 8 m along the
        // trench, both men pinning each other with near misses for minutes (cqb-traverse).
        let crouch = dug && !parapet && me.posture != Posture::Kneeling && !Self::fire_from(obs, me.posture, pos);
        if crouch {
            plan.set_posture(66, Posture::Kneeling);
        }
        if need > 0.0 && me.aiming != Some(at) {
            plan.weapon.push(Act::Aim(at));
            self.aim = Some((at, t));
            plan.note(36, "aiming at the most dangerous contact");
            return;
        }
        if next_in > 0.0 {
            plan.note(35, if parapet && next_in > 1.0 { "behind the parapet: down between shots" } else { "ammunition discipline: waiting for the next shot" });
            return;
        }
        let aimed_for = self.aim.map_or(0.0, |(_, s)| t - s);
        if need > 0.0 && aimed_for + 1e-9 < need {
            plan.note(36, "aiming: holding for an aimed shot");
            return;
        }
        if parapet && me.posture != up {
            plan.note(37, "popping up over the parapet to fire");
            return;
        }
        if crouch {
            plan.note(37, "crouching to fire along the trench");
            return;
        }
        let mut rng = rng_for(obs, 3);
        let rounds = self.doc.burst(class, &mut rng).min(me.loaded).max(1);
        if on(&I9_SIGHT) && matches!(class, WeaponClass::Rifle | WeaponClass::Carbine | WeaponClass::Lmg | WeaponClass::Gpmg) {
            if let Some(m) = self.sight_step(obs, dist) {
                plan.weapon.push(Act::Sight(Some(m)));
                self.sight = Some(m);
            }
        }
        plan.weapon.push(Act::Fire { at, rounds });
        self.last_shot = t;
        self.last_rounds = rounds;
        if !aimed {
            self.traverse_k = self.traverse_k.wrapping_add(1);
        }
        plan.note(
            37,
            match (aimed, rounds > 1) {
                (true, false) => "aimed fire at a contact",
                (true, true) => "burst at a contact",
                (false, _) => "suppressive area fire",
            },
        );
    }

    /// The range at which he opens fire on his own initiative (fire at will, not fired upon), m:
    /// the doctrine's `open_range_m`; with `I9_OPEN_RANGE` on and the doctrine's ranges stated
    /// for night (`open_range_for = "night"`, docs/31 §13.3), by day no cap of that night: the
    /// rifle and carbine to the individual-fire range, and beyond it, to the weapon's longest
    /// range, only on his leader's collective fire order (a sight ordered beyond it: Schv 1909
    /// §§132, 147; MR 1909 ¶¶281-283, 314; docs/42 §29); a machine gun, fired on its commander's
    /// order, as soon as fire can reach and break up the enemy (IDR 1911 ¶¶323, 404: "fire is
    /// opened as soon as it is possible to break up the enemy's formation", A; for the MG C), to
    /// its longest range. What he can see and know for an enemy in this light limits all of it
    /// (rb-senses: only a contact known hostile is a target).
    fn open_range(&self, class: WeaponClass, defending: bool) -> f64 {
        let base = self.doc.open_range_m(class, defending);
        let fo = &self.doc.fire_order;
        if !on(&I9_OPEN_RANGE) || !fo.open_range_night { return base }
        match class {
            WeaponClass::Rifle | WeaponClass::Carbine if fo.individual_fire_max_m > 0.0 => {
                let collective = self.sight_order.is_some_and(|(m, _, _)| m > fo.individual_fire_max_m);
                if collective { self.doc.max_range_m(class) } else { fo.individual_fire_max_m }
            }
            WeaponClass::Lmg | WeaponClass::Gpmg => self.doc.max_range_m(class),
            _ => base,
        }
    }

    /// The sight he sets before this shot, if it changes (docs/31 §13.2; docs/42 §29.4): set when
    /// he opens fire (to the setting his leader ordered, or by his own judgment: his battle sight
    /// within his own range, else the range he judges); then set again only on a new setting
    /// ordered, carried out `SIGHT_RESET_DELAY_S` after he heard it with `SIGHT_RESET_P` (much
    /// less against a fast closer), or on his own judgment with `SIGHT_SELF_RESET_P` every
    /// `SIGHT_SELF_RESET_S`. Nothing returns it to the battle sight by itself.
    fn sight_step(&mut self, obs: &Observation, dist: f64) -> Option<f64> {
        use crate::fire_order as fo;
        let t = obs.t;
        let ind_max = self.doc.fire_order.individual_fire_max_m;
        let own_max = if ind_max > 0.0 { ind_max } else { fo::OWN_BATTLE_SIGHT_MAX_M };
        let battle = obs.me.weapon_range_m.max(fo::SIGHT_STEP_M);
        // how fast the enemy closes on him: the range of the nearest enemy he sees, from shot to
        // shot (whatever man he aims at: a line of riders is one fast closer)
        let near = obs.belief.hostiles(obs.me.side).filter(|c| c.visible && !c.down).map(|c| c.pos.dist(obs.me.pos)).fold(dist, f64::min);
        let closing = match self.sight_track {
            Some((d0, t0, v)) => if t - t0 >= 2.0 { (d0 - near) / (t - t0) } else { v },
            None => 0.0,
        };
        if self.sight_track.is_none_or(|(_, t0, _)| t - t0 >= 2.0) { self.sight_track = Some((near, t, closing)); }
        let hurried = closing > fo::FAST_CLOSER_MPS;
        let mut rng = rng_for(obs, 913);
        let judged = dist * rng.gauss(0.0, fo::OWN_RANGE_LOGSD).exp();
        let own = if judged <= own_max { battle } else { fo::graduate(judged) };
        let ordered = |m: f64| if m <= 0.0 { battle } else { m };
        let Some(cur) = self.sight else {
            // opening fire: the setting ordered, or his own
            if let Some((m, _, _)) = self.sight_order.as_mut().map(|o| { o.2 = true; *o }) { return Some(ordered(m)) }
            self.sight_self_at = t + fo::SIGHT_SELF_RESET_S;
            return Some(own);
        };
        if let Some((m, heard, done)) = self.sight_order {
            if !done && t - heard >= fo::SIGHT_RESET_DELAY_S {
                self.sight_order = Some((m, heard, true));
                let m = ordered(m);
                return (m != cur && rng.chance(fo::reset_p(false, hurried))).then_some(m);
            }
            if !done { return None }
        }
        if t >= self.sight_self_at {
            self.sight_self_at = t + fo::SIGHT_SELF_RESET_S;
            if (own - cur).abs() >= fo::SIGHT_STEP_M && rng.chance(fo::reset_p(true, hurried)) { return Some(own) }
        }
        None
    }

    /// The least time between trigger pulls at a target `dist` off: the doctrine's interval, or
    /// under the fire order he heard (docs/31 §11, `I7_FIRE_RATE`) no faster than its rate for his
    /// weapon, except within `fire_at_will_m`, where he fires at will, and in the assault and the
    /// clearing (`assault_fire`), where fire control is released to the men (FM 7-10 1944 ¶149:
    /// "fire control must be released to the individual skirmishers"; IDR 1911 ¶255: the highest
    /// rate in the assault; docs/31 §13.1).
    fn fire_gap(&self, class: WeaponClass, area: bool, dist: f64) -> f64 {
        let own = self.doc.fire_interval_s(class, area);
        match self.fire_rate {
            Some((r, _)) if on(&I7_FIRE_RATE) && dist > self.doc.fire_order.fire_at_will_m && !self.assault_fire => self.doc.fire_order.interval(class, r, self.last_rounds, own),
            _ => own,
        }
    }

    /// Is his unit reorganising: has its leader given the word to redistribute ammunition
    /// (`REDISTRIBUTE_WORD`, docs/53 §6 item 4, docs/31 §11.3) since its last order of a task?
    pub(crate) fn reorganising(&self, obs: &Observation) -> bool {
        let unit = obs.billet.unit;
        let known = || obs.belief.orders.iter().chain(self.held.iter());
        let word = known().filter(|o| o.to == unit && o.task == Task::Word { word: REDISTRIBUTE_WORD }).map(|o| o.issued_at).fold(f64::NEG_INFINITY, f64::max);
        word > f64::NEG_INFINITY && !known().any(|o| o.to == unit && !matches!(o.task, Task::Word { .. } | Task::Signal { .. }) && o.issued_at > word)
    }

    fn friend_in_line(&self, obs: &Observation, p: V2) -> bool {
        let me = obs.me;
        let dist = me.pos.dist(p);
        let dir = (p - me.pos).norm();
        // The kernel refuses a shot by every friend mark the shooter holds, however old (with a
        // margin of 1.5 m + 1 % of the distance, to 10 m past the aim): a man knows where he
        // last saw his comrades. Ignoring marks older than 60 s here made the base of fire at
        // Brécourt try, and be refused, ~750 times a run; marks of men seen down are left out.
        // Close in, the margins shrink with the distance: the spread of a burst at a few metres
        // is a few centimetres, and a man at grenade range fires at an enemy with a comrade a
        // couple of metres to one side of him (FRIEND_LINE_* below). A comrade seen down (lying)
        // is fired over unless I am lying myself (the kernel checks the height of the line).
        let lat_max = (FRIEND_LINE_LAT_BASE_M + FRIEND_LINE_LAT_PER_M * dist).min(3.0);
        let radial = (FRIEND_LINE_LAT_BASE_M + FRIEND_LINE_RADIAL_PER_M * dist).min(5.0);
        let low = me.posture == Posture::Prone;
        let auto = matches!(me.weapon, Some(WeaponClass::Lmg | WeaponClass::Gpmg)) && on(&I5_FLANK_SAFETY);
        obs.belief.friends.iter().filter(|f| f.who != me.id && (obs.t - f.at <= 60.0 || f.status != FriendStatus::Down)).filter(|f| low || f.status != FriendStatus::Down || f.pos.dist(me.pos) > 40.0).any(|f| {
            let rel = f.pos - me.pos;
            let along = rel.dot(dir);
            let lat = rel.cross(dir).abs();
            let fresh = obs.t - f.at <= 60.0;
            (fresh && ((along > 1.0 && along < dist + 5.0 && lat < lat_max) || f.pos.dist(p) < radial)) || (along > 40.0 && along < dist + 10.0 && lat < 1.5 + 0.01 * along)
                || (auto && obs.t - f.at <= SAFETY_FRESH_S && f.status != FriendStatus::Down && along >= dist && along < dist + SAFETY_BEYOND_M && lat < 0.5 + SAFETY_ANGLE_RAD.tan() * along)
        }) || self.friend_vehicle_in_line(obs, p) || self.overhead_danger(obs, p)
    }

    /// A friendly vehicle he believes in his line of fire to `p` (seen in the last
    /// FRIEND_VEHICLE_AGE_S): its hull, VEHICLE_HALF_M either side of where he believes it, short
    /// of the aim point. A man does not fire through his own tank (FM 17-36 (1944) and FM 7-10
    /// (1944) on infantry with tanks: fire past, not into, the friendly armour; grade C). Before,
    /// only comrades on foot counted: 5-12 rifle bullets a run struck the Mark I the infantry
    /// fired past (flers-d1-1916, docs/33 §5 item 12).
    fn friend_vehicle_in_line(&self, obs: &Observation, p: V2) -> bool {
        let me = obs.me;
        let dist = me.pos.dist(p);
        let dir = (p - me.pos).norm();
        obs.belief.vehicles.iter().filter(|v| v.side == Some(me.side) && obs.t - v.last_seen <= FRIEND_VEHICLE_AGE_S).any(|v| {
            let rel = v.pos - me.pos;
            let along = rel.dot(dir);
            along > 0.0 && along < dist + VEHICLE_HALF_M && rel.cross(dir).abs() < VEHICLE_HALF_M + v.err_m.min(3.0)
        })
    }

    /// Would fire at `p` pass low over, or fall among, comrades out in front that I know of or
    /// presume (docs/16 §3.2; OVERHEAD_CLEAR_M and the lane above)? Beyond 40 m only (closer,
    /// the kernel sees who is in the way). A comrade last seen going forward out of sight is
    /// presumed anywhere along his way since (PRESUMED_*); one seen down lies where he fell.
    fn overhead_danger(&self, obs: &Observation, p: V2) -> bool {
        let me = obs.me;
        let t = obs.t;
        let r = me.pos.dist(p);
        if r <= 40.0 {
            return false;
        }
        let auto = matches!(me.weapon, Some(WeaponClass::Lmg | WeaponClass::Gpmg));
        let ((lb, lk), over) = if auto { (DANGER_LAT_AUTO, DANGER_OVER_AUTO_M) } else { (DANGER_LAT_AIMED, DANGER_OVER_AIMED_M) };
        let dir = (p - me.pos).norm();
        let zm = obs.map.base_z(me.pos, me.posture) + me.posture.eye_height_m();
        let za = obs.map.ground(p) + 0.5;
        let danger = |q: V2, unc: f64| -> bool {
            let rel = q - me.pos;
            let along = rel.dot(dir);
            if along <= 40.0 || along >= r + over || rel.cross(dir).abs() >= lb + lk * along + unc {
                return false;
            }
            if along >= r - 5.0 {
                return true; // at the aim and past it: where the rounds come down
            }
            let z = zm + (za - zm) * along / r;
            z - obs.map.ground(q) < OVERHEAD_CLEAR_M + OVERHEAD_CLEAR_PER_M * along
        };
        obs.belief.friends.iter().filter(|f| f.who != me.id).any(|f| {
            let down = matches!(f.status, FriendStatus::Down | FriendStatus::Wounded);
            let age = t - f.at;
            // where he may be now about where he was seen: a few metres a minute to either side
            let unc = if down { 0.0 } else { (PRESUMED_SPREAD_M_S * age).min(PRESUMED_SPREAD_MAX_M) };
            if danger(f.pos, unc) {
                return true;
            }
            if down || age <= 5.0 || age > PRESUMED_FOR_S {
                return false;
            }
            let Some(h) = self.gone.get(&f.who.0).map(|g| g.2).filter(|h| *h != V2::ZERO) else { return false };
            let travel = (PRESUMED_PACE_M_S * age).min(PRESUMED_MAX_M);
            // (the whole way out of the lane, or behind me: nothing to sample)
            let (a0, b0) = (f.pos - me.pos, f.pos + h * travel - me.pos);
            let (ca, cb) = (a0.cross(dir), b0.cross(dir));
            let lane = lb + lk * (r + over) + unc;
            if (a0.dot(dir) <= 40.0 && b0.dot(dir) <= 40.0) || (ca.signum() == cb.signum() && ca.abs().min(cb.abs()) >= lane) {
                return false;
            }
            let mut s = PRESUMED_STEP_M;
            while s <= travel + 1e-9 {
                if danger(f.pos + h * s, unc) {
                    return true;
                }
                s += PRESUMED_STEP_M;
            }
            false
        })
    }

    /// Grenades before the entry (FM 7-10, 1944, and FM 21-100, 1941: the assault on an enemy
    /// trench or emplacement; grade C): closing on an objective where the enemy is in a trench or
    /// hole, the men throw grenades into it before they go in, and rush in as the grenades burst,
    /// while the defenders' heads are down. A man with grenades within `DoctrineParams::entry_throw_m` of the
    /// target throws one, unless ENTRY_GRENADES_PER_POINT of his comrades' are already on their way
    /// to it; the others close up and are held short of the burst by the warning
    /// (`grenade_caution`). The target is the nearest enemy he believes in a cut near the
    /// objective, or, with none known, the objective itself when it lies in a cut (an enemy
    /// trench is presumed held until cleared; see `clear_frame`). Returns true while he is
    /// throwing (or coming up to throw).
    /// Do not enter a bay that has not been bombed. A man at the lip of an enemy trench, about to
    /// step into it at `entry`, first has the stretch he will enter bombed: if no grenade has
    /// been announced into it he throws one himself from the lip (outside the cut, so the walls
    /// of the cut take the fragments, CUT_MIN_THROW_M), at the enemy placed in the stretch or
    /// LIP_THROW_IN_M along it in the direction of the clearing; he and the men beside him lie at
    /// the lip, out of the cut, until it has burst, and go in on the burst. A man with no grenade
    /// waits LIP_WAIT_S for a comrade's, then goes in. Returns true while he holds at the lip.
    /// ([SS-Bombers] (1916) and SS 143 (1917): bays are bombed before they are entered; FM 21-100
    /// (1941) and FM 7-10 (1944) on the assault of a trench: grenades into it, then in on the
    /// burst; Winters 2006 at Brécourt: grenades first at each gun position; grade C.) Before,
    /// the team ran in through the gate in file onto an SMG 6-8 m along the first bay, where the
    /// men in the cut with him could not throw (MIN_THROW_M) and only the front man could fire;
    /// the entry grenade, thrown 8-25 m out at the trench end, burst 16 s before they went in
    /// and 5-8 m short of him (Brécourt seed 2, docs/31 §1.1).
    pub(crate) fn bomb_before_entry(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, entry: V2, obj: V2) -> bool {
        let me = obs.me;
        let t = obs.t;
        let Some(oid) = sit.order.as_ref().map(|o| o.id) else { return false };
        if self.lip_done == Some(oid) || in_cut(obs.map, me.pos) || matches!(me.nerve, NerveState::Broken) {
            return false;
        }
        let Some(f) = self.clear_frame(obs, entry, obj) else { return false };
        let w = f.work;
        let s_e = w.along(entry);
        let (since, mut burst) = match self.lip {
            Some((o, since, b)) if o == oid => (since, b),
            _ => (t, None),
        };
        // a grenade announced into the stretch I am going into
        for &(at, until) in &self.grenade_warn {
            let s_at = w.along(at);
            if w.holds(at, 6.0, 5.0) && s_at - s_e >= -3.0 && s_at - s_e <= LIP_STRETCH_M && burst.is_none_or(|b| until > b) {
                burst = Some(until);
            }
        }
        self.lip = Some((oid, since, burst));
        let low = |plan: &mut Plan, why: &'static str| {
            plan.stay(77, why);
            plan.set_posture(77, Posture::Prone);
        };
        if let Some(b) = burst {
            if t >= b {
                // it has burst: in on it
                self.lip_done = Some(oid);
                return false;
            }
            low(plan, "entry: down at the lip, waiting for the grenade to burst");
            return true;
        }
        if me.grenades > 0 && me.busy == Busy::Free && t - self.last_grenade >= 6.0 {
            let placed = obs
                .belief
                .hostiles(me.side)
                .filter(|c| !c.down && c.err_m <= 8.0 && t - c.last_seen.max(c.last_fired) <= 30.0 && w.holds(c.pos, 3.0, 3.0))
                .map(|c| w.along(c.pos))
                .filter(|&s| s - s_e >= 0.0 && s - s_e <= LIP_STRETCH_M)
                .min_by(f64::total_cmp);
            let s_at = placed.unwrap_or(s_e + LIP_THROW_IN_M).min(w.len());
            let at = w.point_in(obs.map, s_at);
            let d = at.dist(me.pos);
            let reach = if me.posture == Posture::Prone { self.prone_reach(obs) } else { self.doc.standing_throw_m * me.capacities.weapon_handling().max(0.3) };
            if d >= CUT_MIN_THROW_M && !self.friend_in_burst(obs, at, d) && !Self::burst_reaches(obs, at, me.pos, Posture::Prone) {
                if d <= reach {
                    plan.grenade = Some(at);
                    self.last_grenade = t;
                    plan.stay(80, "entry: grenade into the bay before going in");
                    plan.set_posture(77, Posture::Prone);
                    return true;
                }
            }
        }
        if t - since >= LIP_WAIT_S {
            self.lip_done = Some(oid);
            return false;
        }
        low(plan, "entry: down at the lip, the bay to be bombed first");
        true
    }

    pub(crate) fn entry_grenade(&mut self, obs: &Observation, sit: &Sit, plan: &mut Plan, obj: V2) -> bool {
        let me = obs.me;
        let t = obs.t;
        let Some(oid) = sit.order.as_ref().map(|o| o.id) else { return false };
        if me.grenades == 0 || self.entry_thrown == Some(oid) || me.busy != Busy::Free || matches!(me.nerve, NerveState::Pinned | NerveState::Broken) || in_cut(obs.map, me.pos) {
            return false;
        }
        let known = obs
            .belief
            .hostiles(me.side)
            .filter(|c| !c.down && !c.heard_only && t - c.last_seen <= 60.0 && c.err_m <= 10.0 && c.pos.dist(obj) <= ENTRY_TARGET_R_M && in_cut(obs.map, c.pos))
            .min_by(|a, b| a.pos.dist(me.pos).total_cmp(&b.pos.dist(me.pos)).then(a.key.0.cmp(&b.key.0)))
            .map(|c| c.pos);
        let Some(at) = known.or_else(|| in_cut(obs.map, obj).then_some(obj)) else { return false };
        let d = at.dist(me.pos);
        if !(8.0..=self.doc.entry_throw_m).contains(&d) {
            return false;
        }
        self.entry_volley.retain(|w| w.1 + ENTRY_VOLLEY_S > t);
        let volley = self.entry_volley.iter().filter(|w| w.0.dist(at) < ENTRY_SAME_POINT_M).count();
        if volley >= ENTRY_GRENADES_PER_POINT || (volley > 0 && self.entry_volley.iter().any(|w| w.0.dist(at) < ENTRY_SAME_POINT_M && w.1 <= t)) {
            self.entry_thrown = Some(oid);
            return false;
        }
        if self.friend_in_burst(obs, at, d) || (d < me.grenade_danger_m && Self::burst_reaches(obs, at, me.pos, me.posture)) {
            return false;
        }
        if me.posture == Posture::Prone && d > self.prone_reach(obs) {
            plan.set_posture(80, Posture::Kneeling);
            plan.stay(80, "assault: coming up to throw a grenade into the trench");
            return true;
        }
        plan.grenade = Some(at);
        plan.stay(80, "assault: grenade into the trench before going in");
        self.last_grenade = t;
        self.entry_thrown = Some(oid);
        true
    }

    /// A hostile to grenade: 8 m to throwing range, seen, firing, or known behind a wall close
    /// in front of him (rifle fire cannot reach him there). Those behind a wall come first.
    fn grenade_target(&self, obs: &Observation) -> Option<(V2, bool)> {
        let me = obs.me;
        let t = obs.t;
        let reach = self.doc.standing_throw_m * me.capacities.weapon_handling().max(0.3);
        let mut best: Option<(f64, V2, bool)> = None;
        for c in obs.belief.hostiles(me.side) {
            let d = c.pos.dist(me.pos);
            // (inside MIN_THROW_M only into a cut the thrower is not in: its walls take the
            // fragments, `burst_reaches` below)
            let min = if in_cut(obs.map, c.pos) && !in_cut(obs.map, me.pos) { CUT_MIN_THROW_M } else { MIN_THROW_M };
            // A man firing from a trench or hole within a prone throw is grenaded where his
            // fire comes from, though nobody has seen him below the parapet: the report and the
            // flash at a few metres place him (FM 21-100, 1941, and FM 23-30, 1944: the grenade
            // is the weapon against an enemy in a trench or hole whom rifle fire cannot reach;
            // grade C/D). Before, a grenade went only at a man seen in the last 15 s, and at the
            // Brécourt trench end the Gruppe leader crouched in his bay, unseen, shot the team
            // lying a few metres off on the lip while none of them threw (docs/23 §2).
            let placed_by_fire = !c.down && in_cut(obs.map, c.pos) && !in_cut(obs.map, me.pos) && t - c.last_fired <= CLOSE_RETURN_FIRE_S && c.err_m <= HEARD_GRENADE_ERR_M && d <= self.prone_reach(obs);
            if !(min..=reach).contains(&d) || ((c.heard_only || c.err_m > 8.0 || t - c.last_seen > 15.0) && !placed_by_fire) {
                continue;
            }
            // (a man in a foxhole or trench is as good as behind a wall: rifle fire reaches only
            // his head and shoulders, and not him at all when he crouches; from inside a trench
            // the clearing drill decides the throws)
            let behind_wall = (in_cut(obs.map, c.pos) && !in_cut(obs.map, me.pos))
                || obs.map.walls.iter().any(|w| {
                    rb_core::geom::seg_intersect(me.pos, c.pos, w.a, w.b).is_some_and(|(tt, _)| (1.0 - tt) * d <= 4.0) && w.height_m >= 0.5
                });
            let firing = t - c.last_fired <= 5.0;
            // a man does not throw where the burst would reach a comrade (FM 23-30, 1944: the
            // danger radius of the fragments; the kernel refuses such a throw too) or himself
            // in the open
            if !(c.visible || firing || behind_wall) || self.friend_in_burst(obs, c.pos, d) || (d < me.grenade_danger_m && Self::burst_reaches(obs, c.pos, me.pos, me.posture)) {
                continue;
            }
            let score = d - if behind_wall { 100.0 } else { 0.0 };
            if best.as_ref().is_none_or(|(s, _, _)| score < *s) {
                best = Some((score, c.pos, behind_wall));
            }
        }
        best.map(|b| (b.1, b.2))
    }

    /// How far I can throw lying down, m: the doctrinal prone throw, shortened as the kernel
    /// shortens it for a wounded arm or hand (`weapon_handling`), so that a wounded man does not
    /// ask for a throw the kernel refuses.
    fn prone_reach(&self, obs: &Observation) -> f64 { self.doc.prone_throw_m * obs.me.capacities.weapon_handling().max(0.3) }

    /// Clearance a thrower keeps between his aim point and any comrade, m: the fragment danger
    /// radius of his grenade (less the margin the kernel allows) plus about two standard
    /// deviations of the landing error at that distance (rb-effects GRENADE_ERR_FRAC 0.10 per
    /// axis; grade D), so that a short throw does not land among the men in front.
    fn throw_clearance(danger_m: f64, dist: f64) -> f64 { danger_m * 0.8 + 0.25 * dist }

    /// Is a comrade too close to a grenade aimed at `at` from `dist` m: within the kernel's
    /// margin anyway, or within the clearance and in the open toward the burst (a man in a
    /// foxhole or behind a bank is safe from a burst beyond it).
    fn friend_in_burst(&self, obs: &Observation, at: V2, dist: f64) -> bool {
        let danger = obs.me.grenade_danger_m;
        let clear = Self::throw_clearance(danger, dist);
        obs.belief.friends.iter().filter(|f| f.who != obs.me.id && f.status != FriendStatus::Down).any(|f| {
            let d = f.pos.dist(at);
            d < danger * 0.8 || (d < clear && Self::burst_reaches(obs, at, f.pos, Posture::Kneeling))
        })
    }

    /// Would fragments from a burst at `at` reach a man at `p` (no wall, bank or wall of a cut
    /// between)? A man in an excavation stands on its floor or fire step.
    fn burst_reaches(obs: &Observation, at: V2, p: V2, posture: Posture) -> bool {
        !obs.map.sight(at.with_z(burst_z(obs.map, at)), p.with_z(obs.map.base_z(p, posture) + posture.top_m() * 0.6)).blocked
    }

    /// The posture from which I have a line of fire to an unseen target at `pos` (area fire, a
    /// heard or lost contact), or None if the ground or a wall masks it. A man does not fire into
    /// a crest or bank in front of him: a firing position needs a field of fire, and fire from
    /// behind a masking crest is wasted and endangers friends in front (FM 7-10, 1942, and
    /// FM 21-100, 1941: fields of fire, masking crests; grade C). Lying down masked but clear
    /// kneeling, he comes up on a knee for each shot, as behind a parapet; in a dug position he
    /// stands to fire. The line runs from his eye to 0.5 m above the ground at the target (the
    /// kernel's aim point for an unseen target), tested only to half the range short of the
    /// target, at most MASK_SHORT_M and at least MASK_NEAR_M, so that a bank or parapet right in
    /// front of the enemy does not count as masking (fire on it is aimed suppressive fire). A
    /// target in a cut whose floor he can see into (along the same trench, into a bay from its
    /// junction) is in his line of fire (the kernel then aims at a man crouched there).
    /// Before 2026-12-08 any target within 16 m counted as clear: men at a trench junction fired
    /// ~1 000 rounds a run into the corner at an enemy round it (cqb-traverse). Checked at most
    /// every 3 s from about the same place.
    fn line_of_fire(&mut self, obs: &Observation, pos: V2) -> Option<Posture> {
        const MASK_SHORT_M: f64 = 15.0;
        // the parapet or bank at the enemy's own place: a cut's width and its spoil (grade D)
        const MASK_NEAR_M: f64 = 1.5;
        let me = obs.me;
        if let Some((at, tg, when, r)) = self.fire_mask {
            if at.dist(me.pos) < 2.0 && tg.dist(pos) < 3.0 && obs.t - when < 3.0 {
                return r;
            }
        }
        let map = obs.map;
        let d = me.pos.dist(pos);
        let slack = (0.5 * d).clamp(MASK_NEAR_M, MASK_SHORT_M);
        let floor = map.base_z(pos, Posture::Kneeling);
        let in_cut_at = floor < map.ground(pos) - 0.3;
        let clear = |posture: Posture| {
            let eye = me.pos.with_z(map.base_z(me.pos, posture) + posture.eye_height_m());
            if in_cut_at && !map.sight(eye, pos.with_z(floor + 0.6 * Posture::Kneeling.top_m())).blocked {
                return true;
            }
            let tz = map.ground(pos) + 0.5;
            if d <= slack + 0.5 {
                return true;
            }
            let f = 1.0 - slack / d;
            let q = me.pos.lerp(pos, f).with_z(eye.z + (tz - eye.z) * f);
            !map.sight(eye, q).blocked
        };
        let r = if in_cut(map, me.pos) {
            clear(Posture::Standing).then_some(Posture::Standing)
        } else if clear(me.posture) {
            Some(me.posture)
        } else if me.posture == Posture::Prone && clear(Posture::Kneeling) {
            Some(Posture::Kneeling)
        } else if me.posture != Posture::Standing && self.fight_posture == Some(Posture::Standing) && crate::opening::at_wall(map, me.pos, pos) && clear(Posture::Standing) {
            Some(Posture::Standing) // (WALL_POSTURE: over a wall or through a loophole, docs/36 §14)
        } else {
            None
        };
        self.fire_mask = Some((me.pos, pos, obs.t, r));
        r
    }

    /// Can I fire at a target at `pos` from where I am in this posture: is the line from my eye
    /// to it clear of the ground and the walls of my cut? The target is taken at chest height of
    /// a man standing there, or of a man crouched if he is in a cut himself.
    fn fire_from(obs: &Observation, posture: Posture, pos: V2) -> bool {
        let me = obs.me.pos;
        let eye = me.with_z(obs.map.base_z(me, posture) + posture.eye_height_m());
        let tz = if in_cut(obs.map, pos) { obs.map.base_z(pos, Posture::Kneeling) + 0.8 } else { obs.map.ground(pos) + 1.0 };
        !obs.map.sight(eye, pos.with_z(tz)).blocked
    }


    fn just_interrupted(&self, t: Time) -> bool { t - self.interrupted_at <= RESUME_AFTER_S }

    fn near_adjustment(&self, obs: &Observation, sit: &Sit) -> bool {
        sit.fire_recent && self.local_place.is_some_and(|p| obs.me.pos.dist(p) <= 2.0 * SPOT_M)
    }

    /// A brief lapse in a reaction need not mean it is over. Even if it
    /// ended just short of the requested point, defer a routine correction
    /// while the interruption is recent. This never counts as arrival.
    pub(crate) fn interrupted(&self, obs: &Observation, sit: &Sit) -> bool {
        self.just_interrupted(obs.t) || self.near_adjustment(obs, sit)
    }

    /// Only an occupied alternative near a fixed post survives the interruption.
    pub(crate) fn hold_adjustment(&self, obs: &Observation, sit: &Sit, slot: V2) -> bool {
        let at = obs.me.pos;
        self.interrupted(obs, sit)
            || (at.dist(slot) <= COVER_SNAP_M && self.local_place.is_some_and(|p| at_spot(obs.map, at, p)))
    }

    // ------------------------------------------------------------------ resolution

    /// Resolve the plan into acts, applying nerve and body limits.
    pub(crate) fn finish(&mut self, obs: &Observation, sit: &Sit, mut plan: Plan) -> Vec<Act> {
        let me = obs.me;
        let mut acts = Vec::new();
        let mut motion = plan.motion;
        match me.nerve {
            NerveState::Pinned => {
                // (in a cut he may still move along its floor, crouched: see `reflex`)
                let along_cut = in_cut(obs.map, me.pos) && matches!(motion, Some((Motion::Go(to, _), _)) if in_cut(obs.map, to));
                let keep = along_cut || matches!(motion, Some((Motion::Go(_, Pace::Crawl), p)) if p >= 95) || matches!(motion, Some((_, p)) if p >= 100);
                if !keep {
                    motion = Some((Motion::Stay, 90));
                }
            }
            NerveState::Shaken | NerveState::FallingBack => {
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
        if plan.treat.is_some() || plan.grenade.is_some() || plan.smoke.is_some() {
            motion = Some((Motion::Stay, 200));
        }
        // a move the kernel just refused (pinned, shaken, immobile) is not asked again at once
        let t = obs.t;
        if let (Some((Motion::Go(to, pace), p)), Some((rto, at))) = (motion, self.move_refused) {
            if t - at < 5.0 && to.dist(rto) < 5.0 && pace != Pace::Crawl {
                motion = Some((Motion::Stay, p));
                plan.note(p, "move refused: staying put for now");
            }
        }
        if t < self.stand_refused_until {
            if let Some((Motion::Go(_, pace), p)) = motion {
                if pace != Pace::Crawl {
                    motion = Some((Motion::Stay, p));
                }
            }
        }
        // (a man whose legs no longer carry him does not try: the kernel refuses a move below
        // 0.15 mobility, ~700 refusals a run at Lanzerath)
        let can_move = matches!(me.busy, Busy::Free | Busy::Speaking { .. } | Busy::Reloading { .. }) && me.capacities.can_move();
        if plan.motion_kind != MotionKind::Ordinary {
            self.interrupted_at = t;
        }
        let local = plan.motion_kind == MotionKind::Adjustment;
        // Keep the occupied point when two local choices have overlapping
        // arrival tolerances. Do not walk the remembered point along with them.
        if let Some((Motion::Go(to, _), p)) = motion {
            if local && self.local_place.is_some_and(|old| {
                old.dist(to) <= 2.0 * SPOT_M && in_cut(obs.map, old) == in_cut(obs.map, to)
                    && (at_spot(obs.map, me.pos, old) || (sit.fire_recent && me.pos.dist(old).max(me.pos.dist(to)) <= 2.0 * SPOT_M))
            }) {
                motion = Some((Motion::Stay, p));
            }
        }
        // A normal one-metre tolerance can strand a follower outside the lip or short of
        // a turn. Resolve just that step to the movement kernel's arrival margin.
        let precise = matches!(motion, Some((Motion::Go(to, _), _)) if self.file_step == Some(to));
        let arrival = if precise { FILE_STEP_M } else { 1.0 };
        let mut posture = plan.posture;
        // In a dug position a man never lies down to fight: "down" is a crouch below the parapet
        // (covered, but he can neither fire nor observe over it); he stands to fire and observe
        // (FM 21-100, 1941; FM 5-15, 1944). Along a trench he moves crouched (the kernel moves a
        // man from a cut to a cut in a crouch).
        let dug = in_cut(obs.map, me.pos);
        let mut crouch_move = false;
        if let Some((Motion::Go(to, _), _)) = motion {
            if dug && to.dist(me.pos) > arrival && in_cut(obs.map, to) {
                crouch_move = true;
            }
        }
        if crouch_move {
            posture = Some((Posture::Kneeling, 255));
        } else if dug && !plan.flat {
            if let Some((Posture::Prone, pp)) = posture {
                posture = Some((Posture::Kneeling, pp));
            }
        }
        if let Some((Motion::Go(to, pace), mp)) = motion.filter(|_| !crouch_move) {
            if to.dist(me.pos) > arrival {
                if pace == Pace::Crawl {
                    posture = Some((Posture::Prone, 255));
                } else if posture.is_none_or(|(_, pp)| mp >= pp) {
                    posture = Some((Posture::Standing, mp));
                } else {
                    motion = Some((Motion::Stay, mp));
                }
            }
        }
        // A throw is made from the posture he is in (the throw was planned for its reach) and he
        // goes down after it: a posture change first would make him busy and the kernel would
        // refuse the throw ("busy"), every step, so smoke was never thrown.
        let throwing = me.busy == Busy::Free && (plan.grenade.is_some() || plan.smoke.is_some());
        if let Some((p, _)) = posture.filter(|_| !throwing) {
            let refused = p == Posture::Standing && t < self.stand_refused_until;
            if p != me.posture && !refused && !matches!(me.busy, Busy::ChangingPosture { .. }) {
                acts.push(Act::Posture(p));
            }
        }
        let mut moving = false;
        match motion {
            Some((Motion::Go(to, pace), _)) if to.dist(me.pos) > arrival => {
                if can_move {
                    self.local_place = local.then_some(to);
                    // (through a gap if an obstacle belt lies across his way: `Terrain::obstacle_detour`)
                    let to = obs.map.obstacle_detour(me.pos, obs.map.clamp(to));
                    moving = true;
                    let retarget = if precise { FILE_STEP_M } else { 1.5 };
                    if me.moving_to.is_none_or(|m| m.dist(to) > retarget) || me.pace != pace {
                        acts.push(Act::Move { to, pace });
                    }
                }
            }
            Some(_) if me.moving_to.is_some() => acts.push(Act::Stop),
            _ => {}
        }
        if moving {
            self.threat_turn = None;
        } else {
            // A man at rest with no explicit facing turns to his sector of observation, else to
            // the believed threat, else to the unit's direction of advance — never keeps the
            // direction he happened to be walking in (FM 21-100 1941 §§ on observation; FM 7-10
            // 1944: every man observes to his front or assigned sector when halted). Grade C.
            // Only a sector assigned now counts: the last one given (`last_watch`) may be minutes
            // old, from a halt or a shout of "enemy, half right!" long since overtaken.
            let assigned = plan.face.or_else(|| plan.watch.flatten().map(|(b, _)| b));
            let b = assigned.or(sit.threat_bearing).unwrap_or_else(|| self.heading(obs, sit));
            let uncertain = (plan.face_threat || (assigned.is_none() && sit.threat_bearing.is_some()))
                && sit.target.is_none() && me.moving_to.is_none()
                && !plan.flat && plan.grenade.is_none() && plan.smoke.is_none()
                && !plan.weapon.iter().any(|a| matches!(a, Act::Aim(_) | Act::Fire { .. }));
            let turn = if uncertain {
                ThreatTurn::follow(&mut self.threat_turn, t, b, me.facing, sit.under_fire)
            } else {
                self.threat_turn = None;
                true
            };
            if turn && angle_diff(b, me.facing).abs() > TURN_RAD { acts.push(Act::Face(b)); }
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
        // "Grenade!": shouted as the grenade leaves the hand (the step after the throw was
        // accepted; a shout is allowed while throwing). Listeners keep clear of the burst.
        // A whistle signal being blown is finished first: broken off, its blasts so far are
        // the signal heard (rb-comms `resolve`), so a leader who threw as he whistled "shift
        // fire" (four blasts) was heard to blow one, "open fire", and the base of fire never
        // shifted (Brécourt seed 1: the whistle at 1:09 broken off after 0.5 s by the warning
        // for his own entry grenade). The warning follows the whistle, before the burst.
        if let Some((at, thrown)) = self.throw_shout.take() {
            if t < self.whistle_until && t < thrown + me.grenade_fuse_s - 1.0 {
                self.throw_shout = Some((at, thrown));
            } else if matches!(me.busy, Busy::Throwing { .. }) || t < thrown + me.grenade_fuse_s - 1.0 {
                // the warning cuts into anything else he was saying
                if me.speaking_until.is_some() && t >= self.whistle_until {
                    acts.push(Act::Interrupt);
                }
                acts.push(Act::Say { channel: Channel::Voice { shout: true }, to: Addressee::All, content: Content::Command(Command::Grenade { at }) });
                self.grenade_warn.push((at, thrown + me.grenade_fuse_s + 0.5));
            }
        }
        // A posture change makes him busy at once. The kernel applies body acts (posture, move,
        // treat) before shots, so a shot asked with a posture change is always refused (~2 000
        // refusals a run at Lanzerath): it waits for the next step, when he is up or down. A
        // treat goes before the posture change (he starts the dressing, then lies down).
        let first = acts.iter().position(|a| matches!(a, Act::Posture(_) | Act::Move { .. })).unwrap_or(acts.len());
        // (only a posture change makes him busy: a new move or pace, as when a rushing man slows
        // to a jog to fire on the move, `jog_to_fire`, does not, and the shot goes with it;
        // before 2026-12-08 every assault-fire burst from a rush was dropped here)
        let changing = acts.iter().any(|a| matches!(a, Act::Posture(_)));
        let mut now: Vec<Act> = Vec::new();
        if me.busy == Busy::Free {
            if let Some(at) = plan.grenade {
                now.push(Act::ThrowGrenade { at });
                self.throw_shout = Some((at, t));
            } else if let Some(at) = plan.smoke {
                now.push(Act::ThrowSmoke { at });
            } else if let Some(who) = plan.treat {
                now.push(Act::Treat(who));
            } else if !plan.hold_fire {
                now.extend(plan.weapon.into_iter().filter(|a| !(changing && matches!(a, Act::Fire { .. }))));
            }
        }
        acts.splice(first..first, now);
        if let Some(s) = plan.say {
            // one utterance at a time: a new one waits for the current one to end, unless a
            // layer cut in (urgent): then the current one is broken off first
            let speaking = obs.me.speaking_until.is_some();
            let whistle = |a: &Act| match a {
                Act::Say { channel: Channel::Whistle, content: Content::Code(c), .. } => Some(0.5 * *c as f64),
                _ => None,
            };
            let said = if plan.interrupt && speaking && !matches!(me.busy, Busy::Treating { .. }) && t >= self.whistle_until {
                acts.push(Act::Interrupt);
                true
            } else {
                can_say(obs)
            };
            if said {
                if let Some(d) = whistle(&s) {
                    self.whistle_until = t + d + 0.5;
                }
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

/// Assault fire on the move: a man rushing who fires this step slows to the double for the shot
/// (the kernel refuses fire at a sprint). FM 7-10 (1944): assault fire is delivered while
/// advancing, from the hip or shoulder (grade C); before, every such shot in a final assault or
/// a clearing rush was refused ("cannot fire on the run") and the assault went in silent.
/// Does the way from `me` to `to` cross a wall (that he cannot see or step over: higher than
/// WALL_SHORT_OF_H_M) more than WALL_SHORT_OF_M from the objective `obj`? (A wall at the
/// objective is the objective's own: a hedgerow held by the enemy.)
fn wall_short_of(map: &rb_core::terrain::Terrain, me: V2, to: V2, obj: V2) -> bool {
    map.walls.iter().any(|w| {
        w.height_m > WALL_SHORT_OF_H_M && rb_core::geom::seg_intersect(me, to, w.a, w.b).is_some_and(|(t, _)| me.lerp(to, t).dist(obj) > WALL_SHORT_OF_M)
    })
}
/// See `wall_short_of`: m (grade D: a man's height; the objective's extent).
const WALL_SHORT_OF_H_M: f64 = 1.5;
const WALL_SHORT_OF_M: f64 = 8.0;

const SPOT_M: f64 = 1.5;
const FILE_STEP_M: f64 = 0.3;

/// `point_in` places the destination in the cut. Check the journey too, when the man is
/// already in the same trench. Between consecutive corners the cut is convex, so a straight
/// leg is safe if it passes within a half-width of each intervening corner, in either direction.
fn file_leg(map: &rb_core::terrain::Terrain, from: V2, spot: V2) -> V2 {
    let Some(cut) = map.excavations.iter().find(|e| e.kind == rb_core::terrain::ExcavationKind::Trench
        && e.trace().len() > 2 && e.contains(from) && e.contains(spot)) else { return spot };
    let tr = cut.trace();
    let bay = |p| tr.windows(2).enumerate().map(|(i, s)| (i, point_segment(p, s[0], s[1]).0))
        .min_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
    let (a, b) = (bay(from), bay(spot));
    let n = a.abs_diff(b);
    let corner = |i: usize| if a < b { tr[a + 1 + i] } else { tr[a - i] };
    if (0..n).all(|i| point_segment(corner(i), from, spot).0 <= 0.5 * cut.width_m) {
        return spot;
    }
    // A man inside the arrival margin of a corner is already in the next bay too.
    (0..n).map(corner).find(|p| from.dist(*p) > FILE_STEP_M).unwrap_or(spot)
}

/// Is a man of the clearing party at his spot along the work: within 1.5 m of it, and in the
/// cut if the spot is in one. The spots lie just inside an edge of the cut (`LinearWork::point_in`
/// snaps the work's straight line into the zig-zag cut), so a man coming from the other side
/// was within 1.5 m of his spot while still lying on the near lip: at Brécourt most of the
/// party halted there, outside the trench, where they could not see the German crouched in the
/// bay 5 m along it while he, on his fire step, shot them (seed 2: 15 hits at 4-8 m, none back).
fn at_spot(map: &rb_core::terrain::Terrain, me: V2, spot: V2) -> bool {
    me.dist(spot) <= SPOT_M && (in_cut(map, me) || !in_cut(map, spot))
}

fn jog_to_fire(plan: &mut Plan) {
    if let Some((Motion::Go(to, Pace::Rush), p)) = plan.motion {
        plan.motion = Some((Motion::Go(to, Pace::Quick), p));
    }
}
