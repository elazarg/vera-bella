use rb_core::belief::{Belief, Contact, ContactKey, FriendMark, FriendStatus};
use rb_core::body::{Capacities, Consciousness};
use rb_core::c2::{Addressee, Channel, Command, Content, MessageHeader, Order, Reception, Receipt, SignalPlan, Task, Trigger};
use rb_core::control::{Act, AimPoint, BilletView, Controller, Observation, SelfView};
use rb_core::data::WeaponClass;
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::person::{Busy, NerveState, Pace, Posture};
use rb_core::ports::Percept;
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::{MsgId, PersonId, Side, UnitId, V2};

use crate::*;

mod platform_orders;

// The 1944 doctrine tables of the built-in pack, and its role traits (`Billet::traits`).
fn pack_1944() -> &'static rb_data::Pack {
    rb_data::install_roles(None).expect("built-in role table");
    rb_data::builtin("1944").expect("built-in pack")
}
fn us() -> Arc<DoctrineParams> { Arc::new(DoctrineParams::from_pack(pack_1944(), "us").unwrap()) }
fn german() -> Arc<DoctrineParams> { Arc::new(DoctrineParams::from_pack(pack_1944(), "german").unwrap()) }

fn me_at(id: u32, pos: V2, weapon: Option<WeaponClass>) -> SelfView {
    SelfView {
        id: PersonId(id),
        side: Side(0),
        pos,
        facing: 0.0,
        posture: Posture::Standing,
        moving_to: None,
        pace: Pace::Walk,
        rush_s: 0.0,
        capacities: Capacities::default(),
        consciousness: Consciousness::Alert,
        wounded: false,
        bleeding: false,
        suppression: 0.0,
        stress: 0.0,
        nerve: NerveState::Steady,
        pin_choice: rb_core::person::PinChoice::Go,
        fatigue: 0.0,
        weapon,
        loaded: 8,
        spare: 80,
        capacity: 8,
        stoppage: false,
        grenades: 2,
        grenade_fuse_s: 5.0,
        grenade_danger_m: 15.0,
        busy: Busy::Free,
        aiming: None,
        aim_since: None,
        refused: vec![],
        noise_db: 40.0,
        smoke_grenades: 0,
        carrying_message: false,
        carry_to: None,
        speaking_until: None,
        second: None,
        second_rounds: 0,
        weapon_range_m: 300.0,
        reach_m: 2.0,
        thrust_past: u32::MAX,
        second_range_m: 0.0,
        radio: None,
        mount: None,
        eng: Default::default(),
    }
}

/// US rifle squad billets in succession order (FM 7-10 1944).
fn us_squad_billets() -> Vec<Billet> {
    use Billet::*;
    vec![SquadLeader, AsstSquadLeader, Scout, Scout, Rifleman, AutoRifleman, AsstAutoRifleman, AmmoBearer, Rifleman, Rifleman, Rifleman, Rifleman]
}

/// Members 10..=21 with the US squad billets.
fn squad_roles() -> Vec<(PersonId, Billet)> { (10..22).map(PersonId).zip(us_squad_billets()).collect() }

/// Squad 1 (unit 1) of platoon (unit 0): members 10..=21, leader 10. Platoon leader 1.
fn squad_billet(role: Billet, leader: bool) -> BilletView {
    BilletView {
        unit: UnitId(1),
        echelon: Echelon::Squad,
        role,
        is_leader: leader,
        unit_leader: Some(PersonId(10)),
        superior: Some(PersonId(1)),
        parent_unit: Some(UnitId(0)),
        subordinates: vec![],
        unit_members: (10..22).map(PersonId).collect(),
        formation: Formation::Wedge,
        interval_m: 8.0,
        signals: SignalPlan { whistle: vec![(1, Command::OpenFire), (2, Command::Advance), (3, Command::ShiftFire)], flare: vec![] },
        messengers: vec![],
        proficiency: 0.7,
        member_roles: squad_roles(),
        subordinate_roles: vec![],
        place_in_parent: None,
        heir_of_parent: false,
    }
}

fn platoon_billet() -> BilletView {
    BilletView {
        unit: UnitId(0),
        echelon: Echelon::Platoon,
        role: Billet::PlatoonLeader,
        is_leader: true,
        unit_leader: Some(PersonId(1)),
        superior: None,
        parent_unit: None,
        subordinates: vec![(UnitId(1), Some(PersonId(10))), (UnitId(2), Some(PersonId(30))), (UnitId(3), Some(PersonId(50)))],
        unit_members: vec![PersonId(1), PersonId(2), PersonId(3), PersonId(4), PersonId(5)],
        formation: Formation::Wedge,
        interval_m: 10.0,
        signals: SignalPlan { whistle: vec![(1, Command::OpenFire), (2, Command::Advance), (3, Command::ShiftFire)], flare: vec![] },
        messengers: vec![PersonId(4), PersonId(5)],
        proficiency: 0.7,
        member_roles: vec![
            (PersonId(1), Billet::PlatoonLeader),
            (PersonId(2), Billet::PlatoonSergeant),
            (PersonId(3), Billet::Guide),
            (PersonId(4), Billet::Messenger),
            (PersonId(5), Billet::Messenger),
        ],
        subordinate_roles: vec![(UnitId(1), us_squad_billets()), (UnitId(2), us_squad_billets()), (UnitId(3), us_squad_billets())],
        place_in_parent: None,
        heir_of_parent: false,
    }
}

fn enemy(key: u32, pos: V2, t: f64, visible: bool, firing: bool) -> Contact {
    Contact {
        key: ContactKey(key),
        pos,
        err_m: 3.0,
        last_seen: t,
        visible,
        side: Some(Side(1)),
        class: Some(WeaponClass::Rifle),
        last_fired: if firing { t - 0.5 } else { -1e9 },
        down: false,
        heard_only: false,
        mounted: false,
        source: rb_core::belief::ContactSource::Seen,
    }
}

fn friend(who: u32, pos: V2, t: f64, status: FriendStatus) -> FriendMark { FriendMark { who: PersonId(who), pos, at: t, status, aboard: false } }

fn order(id: u64, to: u32, task: Task, trigger: Trigger) -> Order {
    Order { id, issuer: PersonId(1), to: UnitId(to), task, trigger, fire_at_will: true, issued_at: 0.0 }
}

fn heard(id: u64, sender: u32, t: f64, content: Content) -> Receipt {
    let msg = MessageHeader {
        id: MsgId(id),
        sender: PersonId(sender),
        sender_side: Side(0),
        channel: Channel::Voice { shout: true },
        to: Addressee::Unit(UnitId(1)),
        emitted_at: t - 1.0,
    };
    Receipt { msg, at: t, quality: Reception::Clear, understood: content }
}

struct Fx {
    map: Terrain,
    wind: V2,
}
impl Fx {
    fn new() -> Fx { Fx { map: Terrain::flat(1000.0, 1000.0, 2.0), wind: V2::new(3.0, 0.0) } }
    #[allow(clippy::too_many_arguments)]
    fn step(&self, c: &mut dyn Controller, t: f64, me: &SelfView, percepts: &[Percept], inbox: &[Receipt], belief: &Belief, billet: &BilletView) -> Vec<Act> {
        let obs = Observation { t, me, percepts, inbox, belief, billet, map: &self.map, seed: 1, wind: self.wind, vehicle: None };
        c.step(&obs)
    }
}

fn moves(acts: &[Act]) -> Vec<(V2, Pace)> {
    acts.iter().filter_map(|a| if let Act::Move { to, pace } = a { Some((*to, *pace)) } else { None }).collect()
}

fn turn(acts: &[Act]) -> Option<f64> {
    acts.iter().find_map(|a| if let Act::Face(b) = a { Some(*b) } else { None })
}

#[test]
fn an_uncertain_firer_changes_the_watch_immediately_but_must_hold_to_turn_the_body() {
    use rb_core::belief::{ContactSource, ThreatSector};
    use std::f64::consts::FRAC_PI_2;
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut me = me_at(12, V2::new(500.0, 500.0), None);
    me.posture = Posture::Prone;
    let mut ind = Individual::new(billet.role, us());
    let mut step = |t, error| {
        let mut belief = Belief::default();
        belief.under_fire_at = Some(10.0);
        belief.situation.threat.push(ThreatSector { intensity: 0.8, at: 10.0, ..Default::default() });
        belief.contacts.push(Contact {
            err_m: error, heard_only: true, source: ContactSource::Heard, side: None,
            ..enemy(7, V2::new(500.0, 600.0), t, false, true)
        });
        let obs = Observation { t, me: &me, percepts: &[], inbox: &[], belief: &belief,
            billet: &billet, map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        assert!(sit.target.is_none());
        let mut plan = util::Plan::default();
        ind.reflex(&obs, &sit, &mut plan);
        (sit.threat_bearing.unwrap(), ind.finish(&obs, &sit, plan))
    };
    let limit = 100.0 * individual::PLACED_BEARING_TAN;
    assert_eq!(step(10.0, limit + 1.0).0, 0.0);
    let (b, acts) = step(10.5, limit - 0.1);
    assert_eq!(b, FRAC_PI_2);
    assert!(acts.contains(&Act::Watch(Some((b, 0.5)))));
    assert_eq!(turn(&acts), None);
    // Half a second of ageing puts the estimate outside the threshold.
    let (b, acts) = step(11.0, limit + 0.4);
    assert_eq!((b, turn(&acts)), (0.0, None));
    assert_eq!(turn(&step(11.5, limit - 1.0).1), None);
    assert_eq!(turn(&step(12.0, limit - 0.5).1), Some(FRAC_PI_2));
}

#[test]
fn fresh_fire_a_visible_target_and_an_assigned_sector_turn_without_waiting() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut me = me_at(12, V2::new(500.0, 500.0), Some(WeaponClass::Rifle));
    me.posture = Posture::Prone;
    let mut ind = Individual::new(billet.role, us());
    let mut step = |t, me: &SelfView, percepts: &[Percept], belief: &Belief, watch| {
        let obs = Observation { t, me, percepts, inbox: &[], belief, billet: &billet,
            map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        let mut plan = util::Plan { watch, ..Default::default() };
        ind.reflex(&obs, &sit, &mut plan);
        if sit.target.is_some() { ind.weapon(&obs, &sit, &mut plan); }
        ind.finish(&obs, &sit, plan)
    };
    let mut belief = Belief::default();
    belief.threat_bearing = Some(1.0);
    let first = turn(&step(10.0, &me, &[], &belief, None)).unwrap();
    assert!((first - 1.0).abs() < 1e-6);
    me.facing = first;
    let incoming = Percept::NearMiss { miss_m: 1.0, from_bearing: Some(-1.0), supersonic: true };
    let alert = turn(&step(10.5, &me, &[incoming], &belief, None)).unwrap();
    assert!((alert + 1.0).abs() < 1e-6);
    me.facing = alert;
    belief.contacts.push(enemy(7, V2::new(600.0, 500.0), 11.0, true, true));
    let acts = step(11.0, &me, &[], &belief, None);
    assert_eq!(turn(&acts), Some(0.0));
    assert!(acts.iter().any(|a| matches!(a, Act::Aim(AimPoint::Contact(ContactKey(7))) | Act::Fire { at: AimPoint::Contact(ContactKey(7)), .. })));
    me.facing = 0.0;
    belief.contacts.clear();
    step(11.5, &me, &[], &belief, None);
    assert_eq!(turn(&step(12.0, &me, &[], &belief, Some(Some((-2.0, 0.6))))), Some(-2.0));
}

#[test]
fn conflicting_bearings_cannot_leave_a_stationary_man_facing_away_indefinitely() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let me = me_at(12, V2::new(500.0, 500.0), None);
    let mut ind = Individual::new(billet.role, us());
    let mut step = |t, bearing| {
        let mut belief = Belief::default();
        belief.threat_bearing = Some(bearing);
        let obs = Observation { t, me: &me, percepts: &[], inbox: &[], belief: &belief,
            billet: &billet, map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        turn(&ind.finish(&obs, &sit, util::Plan::default()))
    };
    assert_eq!(step(10.0, 0.0), None);
    for i in 1..6 {
        assert_eq!(step(10.0 + 0.5 * i as f64, if i % 2 == 1 { -1.0 } else { 1.0 }), None);
    }
    assert!(step(13.0, 1.0).is_some());
}

#[test]
fn rifleman_under_near_miss_goes_prone_and_returns_fire() {
    let fx = Fx::new();
    let mut c = explaining_controller_for(Billet::Rifleman, us());
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let t = 10.0;
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), t, true, true));
    belief.friends.push(friend(10, V2::new(505.0, 310.0), t, FriendStatus::Ok));
    belief.under_fire_at = Some(t);
    let percepts = [Percept::NearMiss { miss_m: 1.5, from_bearing: Some(std::f64::consts::FRAC_PI_2), supersonic: true }];
    let acts = fx.step(c.as_mut(), t, &me, &percepts, &[], &belief, &billet);
    assert!(acts.contains(&Act::Posture(Posture::Prone)), "{acts:?}");
    assert!(moves(&acts).is_empty(), "no cover nearby: should not move {acts:?}");
    let engages = acts.iter().any(|a| matches!(a, Act::Aim(AimPoint::Contact(ContactKey(7))) | Act::Fire { at: AimPoint::Contact(ContactKey(7)), .. }));
    assert!(engages, "{acts:?}");
    assert!(!c.reason().is_empty());

    // aimed for 1.5 s at 200 m -> fires a single aimed shot
    let mut me2 = me.clone();
    me2.posture = Posture::Prone;
    me2.aiming = Some(AimPoint::Contact(ContactKey(7)));
    let mut fired = None;
    for i in 1..=4 {
        let tt = t + 0.5 * i as f64;
        let mut b2 = belief.clone();
        b2.contacts[0].last_seen = tt;
        b2.under_fire_at = Some(tt);
        let acts = fx.step(c.as_mut(), tt, &me2, &[], &[], &b2, &billet);
        if let Some(Act::Fire { at, rounds }) = acts.iter().find(|a| matches!(a, Act::Fire { .. })) {
            fired = Some((tt, *at, *rounds));
            break;
        }
    }
    let (tt, at, rounds) = fired.expect("should fire after aiming");
    assert_eq!(at, AimPoint::Contact(ContactKey(7)));
    assert_eq!(rounds, 1);
    assert!(tt - t >= 1.5 - 1e-9, "aimed at least 1.5 s, fired at {tt}");
}

#[test]
fn rifleman_under_fire_rushes_to_nearby_cover() {
    let mut fx = Fx::new();
    // wall 6 m north of the man, enemy further north
    fx.map.walls.push(Wall { a: V2::new(480.0, 306.0), b: V2::new(520.0, 306.0), height_m: 1.2, thickness_m: 0.5, material: Material::Stone });
    let mut c = controller_for(Billet::Rifleman, us());
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), 10.0, true, true));
    belief.under_fire_at = Some(10.0);
    let acts = fx.step(c.as_mut(), 10.0, &me, &[Percept::NearMiss { miss_m: 2.0, from_bearing: None, supersonic: true }], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1, "{acts:?}");
    assert_eq!(mv[0].1, Pace::Rush);
    assert!(mv[0].0.y < 306.0 && mv[0].0.dist(me.pos) < 15.0, "cover on the near side of the wall: {:?}", mv[0].0);
}

#[test]
fn contested_cover_uses_free_space_along_the_wall_or_gets_down() {
    let mut fx = Fx::new();
    let wall = Wall { a: V2::new(480.0, 306.0), b: V2::new(520.0, 306.0),
        height_m: 1.2, thickness_m: 0.5, material: Material::Stone };
    fx.map.walls.push(wall);
    let billet = squad_billet(Billet::Rifleman, false);
    let threat = V2::new(500.0, 500.0);
    let start = V2::new(500.0, 300.0);
    let centre = fx.map.cover_from_here(start, threat, 15.0).unwrap();
    let choose = |id, pos, friends| {
        let me = me_at(id, pos, Some(WeaponClass::Rifle));
        let mut c = controller_for(billet.role, us());
        let mut b = Belief::default();
        b.under_fire_at = Some(10.0);
        b.contacts.push(enemy(7, threat, 10.0, true, true));
        b.friends = friends;
        moves(&fx.step(c.as_mut(), 10.0, &me, &[], &[], &b, &billet)).first().map(|m| m.0)
    };
    let mark = |id, p| friend(id, p, 10.0, FriendStatus::Ok);
    let one = choose(12, start, vec![mark(11, centre)]).unwrap();
    let two = choose(13, start, vec![mark(11, centre)]).unwrap();
    assert!(one.x < centre.x && two.x > centre.x && one.y == centre.y && two.y == centre.y);
    assert_eq!(choose(12, start, vec![mark(11, centre), mark(13, one)]), Some(two));
    assert_eq!(choose(12, start, vec![mark(11, centre), mark(13, one), mark(14, two)]), None);
    assert_eq!(choose(12, centre, vec![mark(11, centre)]), None, "do not drive someone out of cover");
    assert_eq!(choose(12, start, vec![friend(11, centre, 0.0, FriendStatus::Ok)]), Some(centre));
    assert_eq!(choose(12, start, vec![FriendMark { aboard: true, ..mark(11, centre) }]), Some(centre));
}

#[test]
fn pinned_rifleman_does_not_advance() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, us());
    let mut me = me_at(13, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    me.nerve = NerveState::Pinned;
    me.posture = Posture::Prone;
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 600.0) }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(500.0, 340.0), 20.0, FriendStatus::Ok));
    belief.contacts.push(enemy(7, V2::new(500.0, 600.0), 20.0, false, true));
    belief.under_fire_at = Some(18.0);
    // the squad leader shouts "Advance!" and "Follow me!"
    let inbox = [heard(1, 10, 20.0, Content::Command(Command::Advance)), heard(2, 10, 20.0, Content::Command(Command::FollowMe))];
    for i in 0..10 {
        let t = 20.0 + 0.5 * i as f64;
        let ib: &[Receipt] = if i == 0 { &inbox } else { &[] };
        let acts = fx.step(c.as_mut(), t, &me, &[], ib, &belief, &billet);
        assert!(moves(&acts).is_empty(), "pinned man moved: {acts:?}");
        assert!(!acts.iter().any(|a| matches!(a, Act::Aim(_))), "pinned man should not aim: {acts:?}");
        assert!(!acts.contains(&Act::Posture(Posture::Standing)));
    }
}

#[test]
fn steady_rifleman_bounds_on_advance_and_shaken_one_does_not() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 600.0) }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(500.0, 320.0), 20.0, FriendStatus::Ok));
    let inbox = [heard(1, 10, 20.0, Content::Command(Command::Advance))];
    let run = |nerve: NerveState| {
        let mut c = controller_for(Billet::Rifleman, us());
        let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
        me.nerve = nerve;
        let mut all = vec![];
        for i in 0..20 {
            let t = 20.0 + 0.5 * i as f64;
            let ib: &[Receipt] = if i == 0 { &inbox } else { &[] };
            all.extend(fx.step(c.as_mut(), t, &me, &[], ib, &belief, &billet));
        }
        all
    };
    let steady = run(NerveState::Steady);
    let fwd: Vec<_> = moves(&steady).into_iter().filter(|(to, p)| to.y > 300.0 + 5.0 && *p == Pace::Rush).collect();
    assert!(!fwd.is_empty(), "steady man should rush forward: {steady:?}");
    let shaken = run(NerveState::Shaken);
    assert!(moves(&shaken).iter().all(|(to, _)| to.y <= 301.0), "shaken man advanced: {shaken:?}");
}

#[test]
fn routed_man_runs_away_from_threat() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, german());
    let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    me.nerve = NerveState::Broken;
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), 10.0, true, true));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1);
    assert!(matches!(mv[0].1, Pace::Rush | Pace::Quick));
    assert!(mv[0].0.y < 300.0 - 30.0);
    assert!(!acts.iter().any(|a| matches!(a, Act::Fire { .. } | Act::Aim(_))));
}

/// Falling back (docs/10): a man in the open goes back, away from the threat, to cover in the
/// rear; he does not fire on the move.
#[test]
fn falling_back_man_goes_rearward() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, german());
    let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    me.nerve = NerveState::FallingBack;
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), 10.0, true, true));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1, "{acts:?}");
    assert!(mv[0].0.y < 300.0 - 20.0, "{acts:?}");
    assert!(!acts.iter().any(|a| matches!(a, Act::Fire { .. })));
}

#[test]
fn reload_stoppage_and_bursts() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::AutoRifleman, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 380.0), 10.0, true, true));
    belief.under_fire_at = Some(10.0);
    let mut c = controller_for(Billet::AutoRifleman, us());
    let mut me = me_at(15, V2::new(500.0, 300.0), Some(WeaponClass::Lmg));
    me.posture = Posture::Prone;
    me.capacity = 20;
    me.loaded = 0;
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    assert!(acts.contains(&Act::Reload), "{acts:?}");
    me.loaded = 20;
    me.stoppage = true;
    let acts = fx.step(c.as_mut(), 10.5, &me, &[], &[], &belief, &billet);
    assert!(acts.contains(&Act::ClearStoppage), "{acts:?}");
    me.stoppage = false;
    let acts = fx.step(c.as_mut(), 11.0, &me, &[], &[], &belief, &billet);
    let burst = acts.iter().find_map(|a| if let Act::Fire { rounds, .. } = a { Some(*rounds) } else { None });
    let rounds = burst.unwrap_or_else(|| panic!("BAR at 80 m fires a burst at once: {acts:?}"));
    assert!((3..=7).contains(&rounds), "BAR burst {rounds}");
}

#[test]
fn buddy_aid_for_a_friend_down_close_by() {
    let fx = Fx::new();
    let mut c = explaining_controller_for(Billet::Rifleman, us());
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.friends.push(friend(14, V2::new(501.0, 301.0), 10.0, FriendStatus::Wounded));
    belief.friends.push(friend(10, V2::new(520.0, 300.0), 10.0, FriendStatus::Ok));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[Percept::SawFriend { who: PersonId(14), pos: V2::new(501.0, 301.0), down: true, cues: Default::default() }], &[], &belief, &billet);
    assert!(acts.contains(&Act::Treat(PersonId(14))), "{acts:?}");
    assert!(c.reason().contains("aid"), "{}", c.reason());
}

#[test]
fn a_detour_does_not_cancel_an_approach_or_extend_its_starting_radius() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let pos = V2::new(500.0, 300.0);
    let mut ind = Individual::new(billet.role, us());
    let mut step = |t, distance, moving_to, who, point| {
        let mut me = me_at(12, pos + V2::new(distance, 0.0), None);
        me.moving_to = moving_to;
        me.pace = Pace::Quick;
        let mut belief = Belief::default();
        belief.friends.push(friend(who, point, t, FriendStatus::Down));
        let obs = Observation { t, me: &me, percepts: &[], inbox: &[], belief: &belief, billet: &billet,
            map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        let mut plan = util::Plan::default();
        ind.personal(&obs, &sit, &mut plan);
        (plan.motion, plan.treat)
    };
    let go = (Some((util::Motion::Go(pos, Pace::Quick), 45)), None);
    assert_eq!(step(1.0, 5.2, Some(pos), 14, pos), (None, None));
    assert_eq!(step(2.0, 4.9, None, 14, pos), go);
    assert_eq!(step(3.0, 5.2, Some(pos), 14, pos), go);
    assert_eq!(step(4.0, 5.2, Some(pos), 15, pos), (None, None));
    assert_eq!(step(5.0, 4.9, None, 14, pos), go);
    assert_eq!(step(6.0, 5.2, Some(pos), 14, pos - V2::new(4.0, 0.0)), (None, None));
    assert_eq!(step(7.0, 4.9, None, 14, pos), go);
    assert_eq!(step(8.0, 5.2, None, 14, pos), (None, None));
    assert_eq!(step(9.0, 1.0, None, 14, pos).1, Some(PersonId(14)));
}

#[test]
fn rifleman_keeps_formation_on_leader() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, us());
    let me = me_at(12, V2::new(400.0, 100.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Move { to: V2::new(500.0, 600.0), formation: Formation::Wedge, pace: Pace::Walk }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(500.0, 300.0), 10.0, FriendStatus::Ok));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1, "{acts:?}");
    let slot = mv[0].0;
    // behind the leader (heading north) and within a few intervals
    assert!(slot.y < 300.0 && slot.dist(V2::new(500.0, 300.0)) < 4.0 * 8.0, "{slot:?}");
    assert_eq!(mv[0].1, Pace::Quick, "far from the slot: hurry");
}

#[test]
fn squad_leader_with_assault_order_moves_and_commands() {
    let fx = Fx::new();
    let mut c = explaining_controller_for(Billet::SquadLeader, us());
    let mut me = me_at(10, V2::new(500.0, 200.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::SquadLeader, true);
    let obj = V2::new(500.0, 600.0);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj }, Trigger::Now));
    belief.friends.push(friend(1, V2::new(500.0, 150.0), 0.0, FriendStatus::Ok));
    // no contact: approach march and brief the squad
    let acts = fx.step(c.as_mut(), 1.0, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1, "{acts:?}");
    assert!(mv[0].0.dist(obj) < 1.0);
    assert!(acts.iter().any(|a| matches!(a, Act::Say { to: Addressee::Unit(UnitId(1)), content: Content::Order(_), .. })), "{acts:?}");

    // contact: incoming fire from a visible enemy at 200 m
    me.pos = V2::new(500.0, 300.0);
    me.busy = Busy::Free;
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), 5.0, true, true));
    belief.under_fire_at = Some(5.0);
    let mut said = vec![];
    let mut advanced_moves = vec![];
    for i in 0..40 {
        let t = 5.0 + 0.5 * i as f64;
        let percepts: Vec<Percept> = if i < 2 { vec![Percept::NearMiss { miss_m: 3.0, from_bearing: Some(std::f64::consts::FRAC_PI_2), supersonic: true }] } else { vec![] };
        belief.contacts[0].last_seen = t;
        let acts = fx.step(c.as_mut(), t, &me, &percepts, &[], &belief, &billet);
        for a in &acts {
            if let Act::Say { channel, to, content: Content::Command(cmd) } = a {
                assert_eq!(*channel, Channel::Voice { shout: true });
                assert_eq!(*to, Addressee::Unit(UnitId(1)));
                said.push(*cmd);
            }
        }
        advanced_moves.extend(moves(&acts));
    }
    assert!(said.contains(&Command::GetDown), "{said:?}");
    assert!(said.iter().any(|c| matches!(c, Command::Enemy { .. })), "{said:?}");
    assert!(said.contains(&Command::Advance), "{said:?}");
    assert!(advanced_moves.iter().any(|(to, p)| to.y > 300.0 && *p == Pace::Rush), "leader bounds forward: {advanced_moves:?}");
}

#[test]
fn support_squad_occupies_position_and_reports() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::SquadLeader, german());
    let mut me = me_at(10, V2::new(300.0, 200.0), Some(WeaponClass::Smg));
    let billet = squad_billet(Billet::SquadLeader, true);
    let pos = V2::new(300.0, 250.0);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::SupportByFire { pos, target: V2::new(400.0, 600.0) }, Trigger::Now));
    belief.friends.push(friend(1, V2::new(310.0, 240.0), 0.0, FriendStatus::Ok));
    let acts = fx.step(c.as_mut(), 1.0, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).iter().any(|(to, _)| to.dist(pos) < 1.0), "{acts:?}");
    me.pos = pos;
    let mut out = vec![];
    for i in 0..10 {
        out.extend(fx.step(c.as_mut(), 20.0 + 0.5 * i as f64, &me, &[], &[], &belief, &billet));
    }
    assert!(out.iter().any(|a| matches!(a, Act::Say { content: Content::Command(Command::OpenFire), .. })), "{out:?}");
    assert!(out.iter().any(|a| matches!(a, Act::Say { to: Addressee::Person(PersonId(1)), content: Content::Report(rb_core::c2::Report::InPosition), .. })), "{out:?}");
}

#[test]
fn competing_attention_delays_a_status_update_once_and_lets_urgent_reports_pass() {
    use rb_core::belief::{Attention, AttentionKind, Focus};
    use rb_core::c2::Report;

    let fx = Fx::new();
    let billet = squad_billet(Billet::SquadLeader, true);
    let mut me = me_at(10, V2::new(300., 200.), None);
    let mut b = Belief::default();
    b.friends.push(friend(1, V2::new(301., 200.), 1., FriendStatus::Ok));
    b.friends.push(friend(11, V2::new(315., 200.), 1., FriendStatus::Wounded));
    b.under_fire_at = Some(5.);
    let report = |c: &mut Soldier, t, me: &SelfView, b: &Belief| {
        fx.step(c, t, me, &[], &[], b, &billet).into_iter().find(|a| matches!(a, Act::Say { .. }))
    };
    let to_superior = |r| Act::Say {
        channel: Channel::Voice { shout: false }, to: Addressee::Person(PersonId(1)), content: Content::Report(r),
    };
    let count = to_superior(Report::Casualties { wounded: 1, killed: 0 });
    let mut normal = Soldier::new(billet.role, us());
    assert_eq!(report(&mut normal, 11.5, &me, &b), Some(count.clone()));

    b.attention = Some(Box::new(Attention {
        focus: Some(Focus { since: 11., until: 14., kind: AttentionKind::Visual, sector: Some(0) }),
        ..Default::default()
    }));
    let mut leader = Soldier::new(billet.role, us());
    assert_eq!(report(&mut leader, 11.5, &me, &b), None);
    assert!(leader.reason().contains("status report"), "{}", leader.reason());
    // A fresh report that half the squad is pinned gets through first.
    for i in 12..18 {
        b.friends.push(friend(i, V2::new(300., 200. + i as f64), 12., FriendStatus::Pinned));
    }
    assert_eq!(report(&mut leader, 12., &me, &b), Some(to_superior(Report::Pinned)));
    // Still occupied, but a full second has passed since preparation.
    assert_eq!(report(&mut leader, 12.5, &me, &b), Some(count.clone()));
    me.refused.push((count.clone(), "busy"));
    assert_eq!(report(&mut leader, 13., &me, &b), Some(count));
    me.refused.clear();
    assert_eq!(report(&mut leader, 13.5, &me, &b), None);
    assert!(!leader.reason().contains("status report"));
}

#[test]
fn a_status_update_waits_for_focus_to_clear_or_the_original_deadline() {
    use rb_core::belief::{Attention, AttentionKind, Focus};
    use rb_core::c2::Report;

    let fx = Fx::new();
    let mut billet = squad_billet(Billet::SquadLeader, true);
    // A single remaining member has no squad briefing to give first.
    billet.unit_members.truncate(1);
    billet.member_roles.truncate(1);
    let mut me = me_at(10, V2::new(300., 200.), None);
    let mut b = Belief::default();
    b.orders.push(order(1, 1, Task::Move { to: me.pos, pace: Pace::Walk, formation: Formation::Wedge }, Trigger::Now));
    b.friends.push(friend(1, V2::new(301., 200.), 1., FriendStatus::Ok));
    let focused_until = |until| Some(Box::new(Attention {
        focus: Some(Focus { since: 1., until, kind: AttentionKind::Visual, sector: Some(0) }),
        ..Default::default()
    }));
    for (until, speaking, send_at) in [(2., None, 2.), (4., Some(2.5), 2.5)] {
        let mut leader = Soldier::new(billet.role, us());
        b.attention = focused_until(until);
        me.speaking_until = speaking;
        let first = fx.step(&mut leader, 1.5, &me, &[], &[], &b, &billet);
        assert!(!first.iter().any(|a| matches!(a, Act::Say { .. })));
        assert_eq!(leader.reason().contains("status report"), speaking.is_none(), "{}", leader.reason());
        me.speaking_until = None;
        let next = fx.step(&mut leader, send_at, &me, &[], &[], &b, &billet);
        assert!(next.iter().any(|a| matches!(a, Act::Say { content: Content::Report(Report::Complete), .. })), "{next:?}");
    }

    // On reaching a defensive position, the drill command goes out
    // immediately. Only the subsequent report to the platoon waits.
    let mut leader = Soldier::new(billet.role, us());
    b.attention = focused_until(4.);
    b.orders[0].task = Task::Defend { pos: me.pos, facing: me.facing };
    let mut step = |t| fx.step(&mut leader, t, &me, &[], &[], &b, &billet);
    assert!(step(1.5).iter().any(|a| matches!(a, Act::Say { content: Content::Command(Command::GetDown), .. })));
    assert!(!step(2.).iter().any(|a| matches!(a, Act::Say { .. })));
    assert!(step(2.5).iter().any(|a| matches!(a, Act::Say { content: Content::Report(Report::InPosition), .. })));
}

#[test]
fn platoon_leader_assault_orders_three_squads() {
    let fx = Fx::new();
    let mut c = explaining_controller_for(Billet::PlatoonLeader, us());
    let me = me_at(1, V2::new(500.0, 100.0), Some(WeaponClass::Carbine));
    let billet = platoon_billet();
    let obj = V2::new(500.0, 500.0);
    let mut belief = Belief::default();
    belief.orders.push(order(100, 0, Task::Assault { obj }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(470.0, 110.0), 0.0, FriendStatus::Ok));
    belief.friends.push(friend(30, V2::new(500.0, 120.0), 0.0, FriendStatus::Ok));
    belief.friends.push(friend(50, V2::new(530.0, 110.0), 0.0, FriendStatus::Ok));
    let mut orders: Vec<(PersonId, Channel, Order)> = vec![];
    let mut whistles = vec![];
    for i in 0..200 {
        let t = 0.5 * i as f64;
        let acts = fx.step(c.as_mut(), t, &me, &[], &[], &belief, &billet);
        for a in acts {
            match a {
                Act::Say { channel, to: Addressee::Person(p), content: Content::Order(o) } => orders.push((p, channel, o)),
                Act::Say { channel: Channel::Whistle, content: Content::Code(k), .. } => whistles.push((t, k)),
                _ => {}
            }
        }
    }
    assert_eq!(orders.len(), 3, "{orders:?}");
    let units: std::collections::BTreeSet<u32> = orders.iter().map(|o| o.2.to.0).collect();
    assert_eq!(units.len(), 3);
    for (p, ch, o) in &orders {
        assert!(matches!(ch, Channel::Voice { .. }), "squad leaders within voice reach");
        let expect = billet.subordinates.iter().find(|s| s.0 == o.to).unwrap().1.unwrap();
        assert_eq!(*p, expect);
        assert_eq!(o.issuer, PersonId(1));
    }
    let sbf: Vec<_> = orders.iter().filter(|o| matches!(o.2.task, Task::SupportByFire { .. })).collect();
    let asl: Vec<_> = orders.iter().filter(|o| matches!(o.2.task, Task::Assault { .. })).collect();
    assert_eq!(sbf.len(), 1);
    assert_eq!(asl.len(), 2);
    if let Task::SupportByFire { target, pos } = sbf[0].2.task {
        assert_eq!(target, obj);
        assert!(pos.dist(obj) > 150.0, "support from a standoff");
    }
    for a in &asl {
        assert_eq!(a.2.trigger, Trigger::OnCode(2), "assault on the whistle");
    }
    // no InPosition report came: released on timeout with the advance code
    assert!(whistles.iter().any(|w| w.1 == 2), "{whistles:?}");
    assert!(c.reason().len() > 3);
}

#[test]
fn platoon_leader_uses_runners_for_distant_squads_and_releases_on_report() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::PlatoonLeader, german());
    let me = me_at(1, V2::new(500.0, 100.0), Some(WeaponClass::Smg));
    let billet = platoon_billet();
    let obj = V2::new(500.0, 700.0);
    let mut belief = Belief::default();
    belief.orders.push(order(100, 0, Task::Assault { obj }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(300.0, 110.0), 0.0, FriendStatus::Ok));
    belief.friends.push(friend(30, V2::new(500.0, 105.0), 0.0, FriendStatus::Ok));
    belief.friends.push(friend(50, V2::new(800.0, 110.0), 0.0, FriendStatus::Ok));
    belief.friends.push(friend(4, V2::new(505.0, 95.0), 0.0, FriendStatus::Ok));
    belief.friends.push(friend(5, V2::new(495.0, 95.0), 0.0, FriendStatus::Ok));
    let mut runner = 0;
    let mut voice = 0;
    let mut support_unit = None;
    let mut whistle_t = None;
    for i in 0..120 {
        let t = 0.5 * i as f64;
        // the support squad leader reports in position at t = 50
        let inbox = if i == 100 {
            let leader = billet.subordinates.iter().find(|s| Some(s.0) == support_unit).unwrap().1.unwrap();
            vec![heard(900, leader.0, t, Content::Report(rb_core::c2::Report::InPosition))]
        } else {
            vec![]
        };
        let acts = fx.step(c.as_mut(), t, &me, &[], &inbox, &belief, &billet);
        for a in acts {
            match a {
                Act::Say { channel: Channel::Runner { messenger }, content: Content::Order(o), .. } => {
                    assert!(messenger == PersonId(4) || messenger == PersonId(5));
                    runner += 1;
                    if matches!(o.task, Task::SupportByFire { .. }) {
                        support_unit = Some(o.to);
                    }
                }
                Act::Say { channel: Channel::Voice { .. }, content: Content::Order(o), .. } => {
                    voice += 1;
                    if matches!(o.task, Task::SupportByFire { .. }) {
                        support_unit = Some(o.to);
                    }
                }
                Act::Say { channel: Channel::Whistle, content: Content::Code(2), .. } if whistle_t.is_none() => whistle_t = Some(t),
                _ => {}
            }
        }
    }
    assert_eq!(runner, 2, "two distant squads get runners");
    assert_eq!(voice, 1, "the close squad gets the order by voice");
    let wt = whistle_t.expect("assault released after the InPosition report");
    assert!((50.0..52.0).contains(&wt), "{wt}");
}

#[test]
fn platoon_leader_defend_spreads_squads_along_a_line() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::PlatoonLeader, us());
    let me = me_at(1, V2::new(500.0, 300.0), Some(WeaponClass::Carbine));
    let billet = platoon_billet();
    let mut belief = Belief::default();
    belief.orders.push(order(100, 0, Task::Defend { pos: V2::new(500.0, 320.0), facing: std::f64::consts::FRAC_PI_2 }, Trigger::Now));
    for (w, x) in [(10, 480.0), (30, 500.0), (50, 520.0)] {
        belief.friends.push(friend(w, V2::new(x, 310.0), 0.0, FriendStatus::Ok));
    }
    let mut pos = vec![];
    for i in 0..120 {
        for a in fx.step(c.as_mut(), 0.5 * i as f64, &me, &[], &[], &belief, &billet) {
            if let Act::Say { content: Content::Order(Order { task: Task::Defend { pos: p, .. }, .. }), .. } = a {
                pos.push(p);
            }
        }
    }
    assert_eq!(pos.len(), 3);
    pos.sort_by(|a, b| a.x.total_cmp(&b.x));
    assert!((pos[2].x - pos[0].x - 2.0 * 70.0).abs() < 1.0, "{pos:?}");
    assert!(pos.iter().all(|p| (p.y - 320.0).abs() < 1e-6));
}

#[test]
fn messenger_walks_to_the_addressee() {
    let fx = Fx::new();
    let mut c = explaining_controller_for(Billet::Messenger, us());
    let mut me = me_at(4, V2::new(0.0, 0.0), Some(WeaponClass::Rifle));
    me.carrying_message = true;
    me.carry_to = Some(PersonId(30));
    let mut billet = platoon_billet();
    billet.role = Billet::Messenger;
    billet.is_leader = false;
    let mut belief = Belief::default();
    belief.friends.push(friend(30, V2::new(100.0, 0.0), 0.0, FriendStatus::Ok));
    belief.friends.push(friend(1, V2::new(0.0, -10.0), 0.0, FriendStatus::Ok));
    let acts = fx.step(c.as_mut(), 1.0, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1, "{acts:?}");
    assert!(mv[0].0.dist(V2::new(100.0, 0.0)) < 1e-6);
    assert_eq!(mv[0].1, Pace::Quick);
    assert!(c.reason().contains("runner"));
    // pinned runner crawls on
    me.nerve = NerveState::Pinned;
    me.moving_to = Some(V2::new(100.0, 0.0));
    let acts = fx.step(c.as_mut(), 1.5, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).iter().any(|m| m.1 == Pace::Crawl), "{acts:?}");
    // not carrying: stays near the platoon leader
    let mut me2 = me_at(4, V2::new(60.0, 0.0), Some(WeaponClass::Rifle));
    me2.carrying_message = false;
    let mut c2 = controller_for(Billet::Messenger, us());
    let acts = fx.step(c2.as_mut(), 1.0, &me2, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1);
    assert!(mv[0].0.dist(V2::new(0.0, -10.0)) < 12.0, "{mv:?}");
}

#[test]
fn whistle_code_triggers_held_assault() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::SquadLeader, us());
    let me = me_at(10, V2::new(500.0, 200.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::SquadLeader, true);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 600.0) }, Trigger::OnCode(2)));
    let mut me_busy = me.clone();
    me_busy.busy = Busy::Speaking { until: 100.0 }; // suppress the order briefing in this test
    let acts = fx.step(c.as_mut(), 1.0, &me_busy, &[], &[], &belief, &billet);
    assert!(moves(&acts).is_empty(), "waits for the signal: {acts:?}");
    assert_eq!(c.active_order(), None);
    let mut whistle = heard(77, 1, 2.0, Content::Code(2));
    whistle.msg.channel = Channel::Whistle;
    let acts = fx.step(c.as_mut(), 2.0, &me_busy, &[], &[whistle], &belief, &billet);
    assert!(moves(&acts).iter().any(|m| m.0.y > 200.0), "{acts:?}");
    assert_eq!(c.active_order(), Some(5));
}

#[test]
fn a_waiting_infantry_order_is_not_reported_active_before_its_trigger() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let me = me_at(12, V2::new(200.0, 200.0), None);
    let line = Trigger::OnLine { unit: billet.unit, a: V2::new(230.0, 300.0), b: V2::new(230.0, 100.0) };
    for trigger in [Trigger::AtTime(10.0), line] {
        let mut c = controller_for(billet.role, us());
        let mut b = Belief::default();
        b.orders.push(order(3, 1, Task::Defend { pos: me.pos, facing: 0.0 }, trigger));
        fx.step(c.as_mut(), 9.5, &me, &[], &[], &b, &billet);
        assert_eq!(c.active_order(), None);
        b.friends.push(friend(10, V2::new(235.0, 200.0), 10.0, FriendStatus::Ok));
        fx.step(c.as_mut(), 10.0, &me, &[], &[], &b, &billet);
        assert_eq!(c.active_order(), Some(3));
    }
}

#[test]
fn controllers_are_deterministic() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::MgGunner, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 700.0), 10.0, true, true));
    belief.friends.push(friend(10, V2::new(505.0, 310.0), 10.0, FriendStatus::Ok));
    belief.under_fire_at = Some(9.0);
    let run = || {
        let mut c = controller_for(Billet::MgGunner, german());
        let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Gpmg));
        me.capacity = 50;
        me.loaded = 50;
        me.posture = Posture::Prone;
        let mut log = vec![];
        for i in 0..30 {
            let t = 10.0 + 0.5 * i as f64;
            if i > 0 {
                me.aiming = Some(AimPoint::Contact(ContactKey(7)));
            }
            log.push(fx.step(c.as_mut(), t, &me, &[], &[], &belief, &billet));
        }
        log
    };
    let a = run();
    let b = run();
    assert_eq!(a, b);
    let bursts: Vec<u32> = a.iter().flatten().filter_map(|x| if let Act::Fire { rounds, .. } = x { Some(*rounds) } else { None }).collect();
    assert!(!bursts.is_empty(), "MG engages at 400 m");
    assert!(bursts.iter().all(|r| (5..=10).contains(r)), "{bursts:?}");
}

#[test]
fn rifleman_holds_fire_beyond_his_opening_range_unless_fired_on() {
    // The rule, not a number: each army's rifleman opens on his own initiative just inside the
    // opening range its doctrine data gives (no order: the attacking value), holds his fire just
    // beyond it, and fires there too once he is fired on (docs/31 §8.4; data/eras/1944/doctrine).
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let fires = |era: Arc<DoctrineParams>, range: f64, fired_on: bool| {
        let mut belief = Belief::default();
        belief.contacts.push(enemy(7, V2::new(500.0, 300.0 + range), 10.0, true, false));
        if fired_on {
            belief.under_fire_at = Some(10.0);
            belief.threat_bearing = Some(crate::util::bearing(V2::new(500.0, 300.0), V2::new(500.0, 300.0 + range)));
        }
        let mut c = controller_for(Billet::Rifleman, era);
        let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
        me.posture = Posture::Prone;
        let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
        acts.iter().any(|a| matches!(a, Act::Aim(_) | Act::Fire { .. }))
    };
    for (name, era) in [("US", us()), ("German", german())] {
        let open = era.open_range_m(WeaponClass::Rifle, false);
        assert!(open + 40.0 < era.max_range_m(WeaponClass::Rifle), "{name}: the test needs room beyond the opening range");
        assert!(fires(era.clone(), open - 20.0, false), "{name} rifleman opens just inside {open} m");
        assert!(!fires(era.clone(), open + 40.0, false), "{name} rifleman holds his fire beyond {open} m");
        assert!(fires(era.clone(), open + 40.0, true), "{name} rifleman fired on returns fire beyond {open} m");
    }
}

// ---------------------------------------------------------------------------------------------
// German Gruppe on a defence line behind a wall

/// German Gruppe 10..=19: leader 10, the MG gunner deliberately not right before his numbers.
fn german_squad_billet(role: Billet, leader: bool) -> BilletView {
    use Billet::*;
    let roles = vec![SquadLeader, AsstSquadLeader, MgAssistant, Rifleman, Rifleman, MgAmmo, MgGunner, Rifleman, Rifleman, Rifleman];
    let mut b = squad_billet(role, leader);
    b.unit_members = (10..20).map(PersonId).collect();
    b.member_roles = (10..20).map(PersonId).zip(roles).collect();
    b.formation = Formation::Line;
    b.interval_m = 6.0;
    b
}

/// The wall runs east-west at y = 500; the enemy is to the south; the Gruppe stands 6 m behind
/// (north of) the wall, strung out east-west.
fn wall_fx() -> Fx {
    let mut fx = Fx::new();
    fx.map.walls.push(Wall { a: V2::new(380.0, 500.0), b: V2::new(620.0, 500.0), height_m: 0.8, thickness_m: 0.5, material: Material::Stone });
    fx
}

fn german_line_belief(t: f64) -> Belief {
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Defend { pos: V2::new(500.0, 506.0), facing: -std::f64::consts::FRAC_PI_2 }, Trigger::Now));
    for (i, who) in (10..20).enumerate() {
        belief.friends.push(friend(who, V2::new(473.0 + 6.0 * i as f64, 506.0), t, FriendStatus::Ok));
    }
    belief
}

fn first_move(acts: &[Act]) -> Option<V2> { moves(acts).first().map(|m| m.0) }

#[test]
fn defenders_spread_across_the_facing_behind_the_wall_and_kneel() {
    let fx = wall_fx();
    let belief = german_line_belief(1.0);
    let mut spots = vec![];
    for (i, who) in (10..20).enumerate() {
        let role = german_squad_billet(Billet::Rifleman, false).member_roles[i].1;
        if who == 10 || matches!(role, Billet::MgAssistant | Billet::MgAmmo) {
            continue;
        }
        let billet = german_squad_billet(role, false);
        let mut c = controller_for(role, german());
        let me = me_at(who, V2::new(473.0 + 6.0 * i as f64, 506.0), Some(WeaponClass::Rifle));
        let acts = fx.step(c.as_mut(), 1.0, &me, &[], &[], &belief, &billet);
        let to = first_move(&acts).unwrap_or_else(|| panic!("{who} should move to the wall: {acts:?}"));
        assert!((to.y - 500.85).abs() < 0.2, "{who}: behind the wall on the friendly side: {to:?}");
        spots.push((who, to));
        // once there: kneels to see and fire over the 0.8 m wall
        let mut me2 = me.clone();
        me2.pos = to;
        let acts = fx.step(c.as_mut(), 2.0, &me2, &[], &[], &belief, &billet);
        assert!(moves(&acts).is_empty(), "{acts:?}");
        assert!(acts.contains(&Act::Posture(Posture::Kneeling)), "{who}: {acts:?}");
    }
    // spread along the wall (across the facing), nobody on the same spot, in their standing order
    let xs: Vec<f64> = spots.iter().map(|s| s.1.x).collect();
    let span = xs.iter().cloned().fold(f64::MIN, f64::max) - xs.iter().cloned().fold(f64::MAX, f64::min);
    assert!(span > 30.0, "{spots:?}");
    for a in 0..xs.len() {
        for b in a + 1..xs.len() {
            assert!((xs[a] - xs[b]).abs() > 2.5, "{spots:?}");
        }
    }
    // the MG (id 16) stands next to the leader's place at the centre
    let mg = spots.iter().find(|s| s.0 == 16).unwrap().1;
    assert!((mg.x - 500.0).abs() < 10.0, "{mg:?}");
}

#[test]
fn defending_squad_leader_takes_the_wall_and_holds_without_bunching() {
    let fx = wall_fx();
    let belief = german_line_belief(1.0);
    let mut c = controller_for(Billet::SquadLeader, german());
    let mut me = me_at(10, V2::new(500.0, 506.0), Some(WeaponClass::Smg));
    let billet = german_squad_billet(Billet::SquadLeader, true);
    let acts = fx.step(c.as_mut(), 1.0, &me, &[], &[], &belief, &billet);
    let to = first_move(&acts).expect("to the wall");
    assert!((to.y - 500.85).abs() < 0.2 && (to.x - 500.0).abs() < 1.0, "{to:?}");
    me.pos = to;
    let mut out = vec![];
    for i in 0..6 {
        out.extend(fx.step(c.as_mut(), 2.0 + 0.5 * i as f64, &me, &[], &[], &belief, &billet));
    }
    assert!(moves(&out).is_empty(), "{out:?}");
    assert!(out.contains(&Act::Posture(Posture::Kneeling)), "{out:?}");
}

#[test]
fn gun_numbers_find_their_gunner_by_billet() {
    let fx = wall_fx();
    let belief = german_line_belief(1.0);
    // MgAssistant is id 12; the gunner is id 16 at (509, 506)
    let billet = german_squad_billet(Billet::MgAssistant, false);
    let mut c = controller_for(Billet::MgAssistant, german());
    let me = me_at(12, V2::new(485.0, 506.0), Some(WeaponClass::Rifle));
    let acts = fx.step(c.as_mut(), 1.0, &me, &[], &[], &belief, &billet);
    let to = first_move(&acts).expect("to the gun");
    assert!(to.dist(V2::new(509.0, 506.0)) < 6.0, "next to the gunner, not to the man before him in the list: {to:?}");
}

#[test]
fn turning_around_a_wall_does_not_reinstate_the_previous_station() {
    let mut fx = Fx::new();
    fx.map.rules.walls_block = true;
    fx.map.walls.push(Wall { a: V2::new(470.0, 450.0), b: V2::new(515.0, 450.0),
        height_m: 2.0, thickness_m: 0.5, material: Material::Stone });
    let billet = squad_billet(Billet::Rifleman, false);
    let obj = V2::new(500.0, 500.0);
    let mut belief = Belief::default();
    belief.orders.push(order(1, 1, Task::Assault { obj }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(500.0, 460.0), 10.0, FriendStatus::Ok));
    let inbox = [heard(1, 10, 10.0, Content::Command(Command::FollowMe))];
    let mut ind = Individual::new(billet.role, us());
    let mut destination = |t, pos, moving_to| {
        let mut me = me_at(14, pos, None);
        me.moving_to = moving_to;
        let obs = Observation { t, me: &me, percepts: &[], inbox: if t == 10.0 { &inbox } else { &[] },
            belief: &belief, billet: &billet, map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        let mut plan = util::Plan::default();
        ind.tasking(&obs, &sit, &mut plan);
        let Some((util::Motion::Go(to, _), _)) = plan.motion else { panic!("{plan:?}") };
        to
    };
    assert_eq!(destination(10.0, V2::new(500.0, 440.0), None), obj);
    let around = V2::new(550.0, 445.0);
    assert_eq!(destination(11.0, around, Some(obj)), obj);
    assert_ne!(destination(12.0, around, None), obj);
    assert_ne!(destination(13.0, V2::new(500.0, 496.0), Some(obj)), obj);
}

#[test]
fn lower_priority_moves_cannot_undo_catching_up() {
    let fx = wall_fx();
    let obj = V2::new(500.0, 800.0);
    let billet = squad_billet(Billet::Scout, false);
    let doc = us();
    let limit_y = 505.0;
    let leader_y = limit_y + doc.base_displace_m;
    let mut ind = Individual::new(billet.role, doc);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj }, Trigger::Now));
    let inbox = [heard(1, 10, 20.0, Content::Command(Command::Advance))];
    let mut step = |t, y, lead| {
        let me = me_at(12, V2::new(500.0, y), None);
        belief.friends = vec![friend(10, V2::new(500.0, lead), t, FriendStatus::Ok)];
        let obs = Observation { t, me: &me, percepts: &[], inbox: if t == 20.0 { &inbox } else { &[] }, belief: &belief,
            billet: &billet, map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        let mut plan = util::Plan::default();
        ind.tasking(&obs, &sit, &mut plan);
        first_move(&ind.finish(&obs, &sit, plan))
    };
    assert!(step(20.0, limit_y - 1.0, leader_y).unwrap().y > limit_y);
    // The nearest local point falls behind the boundary we just crossed.
    for i in 1..=8 {
        assert_eq!(step(20.0 + i as f64 / 2.0, limit_y + 0.5, leader_y), None);
    }
    assert!(step(25.0, limit_y + 0.5, leader_y + 5.0).unwrap().y > limit_y);
    // With room to spare, that same local point is now legitimate.
    assert!(step(26.0, limit_y + 0.5, leader_y - 20.0).unwrap().y < limit_y);
}

#[test]
fn a_changing_bearing_cannot_change_the_gap_on_an_assigned_journey() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Scout, false);
    let mut ind = Individual::new(billet.role, us());
    let me = me_at(12, V2::new(500.0, 500.0), None);
    let to = V2::new(500.0, 900.0);
    let mut belief = Belief::default();
    belief.orders.push(order(1, 1, Task::Move { to, formation: Formation::Wedge, pace: Pace::Walk }, Trigger::Now));
    let inbox = [heard(1, 10, 10.0, Content::Command(Command::Advance))];
    let mut step = |t, leader, bearing| {
        belief.friends = vec![friend(10, leader, t, FriendStatus::Ok)];
        let obs = Observation { t, me: &me, percepts: &[], inbox: if t == 10.0 { &inbox } else { &[] },
            belief: &belief, billet: &billet, map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let mut sit = ind.assess(&obs);
        sit.threat = Some(bearing);
        let mut plan = util::Plan::default();
        ind.tasking(&obs, &sit, &mut plan);
        first_move(&ind.finish(&obs, &sit, plan))
    };
    let side = V2::new(900.0, 500.0);
    let level = V2::new(610.0, 500.0);
    assert_eq!(step(10.0, level, to), None);
    assert_eq!(step(11.0, level, side), None);
    let ahead = V2::new(500.0, 610.0);
    assert_eq!(step(12.0, ahead, side), step(13.0, ahead, to));
    assert!(step(14.0, ahead, side).is_some());
}

fn separated_steps(trigger: Trigger) -> impl FnMut(f64, f64, FriendMark, u64, bool) -> Option<V2> {
    let fx = Fx::new();
    let mut billet = squad_billet(Billet::Scout, false);
    let mut ind = Individual::new(billet.role, us());
    let obj = V2::new(500.0, 900.0);
    move |t, y, mark, oid, start| {
        let me = me_at(12, V2::new(500.0, y), None);
        let mut belief = Belief::default();
        belief.orders.push(order(oid, 1, Task::Assault { obj }, trigger.clone()));
        billet.unit_leader = Some(mark.who);
        let command = [heard(oid, mark.who.0, t, Content::Command(Command::Advance))];
        belief.friends.push(mark);
        let obs = Observation { t, me: &me, percepts: &[], inbox: if start { &command } else { &[] },
            belief: &belief, billet: &billet, map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        let mut plan = util::Plan::default();
        ind.tasking(&obs, &sit, &mut plan);
        first_move(&ind.finish(&obs, &sit, plan))
    }
}

#[test]
fn lost_contact_closes_only_on_observed_progress_and_stops_there() {
    let mut step = separated_steps(Trigger::Now);
    let lead = |t, y| friend(10, V2::new(500.0, y), t, FriendStatus::Ok);
    assert_eq!(step(10.0, 500.0, lead(10.0, 505.0), 1, true), None);
    assert_eq!(step(35.0, 500.0, lead(35.0, 565.0), 1, false), None);
    assert_eq!(step(41.0, 500.0, lead(35.0, 565.0), 1, false), None);
    let to = step(41.5, 500.0, lead(35.0, 565.0), 1, false).unwrap();
    assert_eq!(to, V2::new(500.0, 540.0));
    // A fresh update takes precedence, even before reaching the old place.
    assert_eq!(step(97.0, 510.0, lead(97.0, 565.0), 1, false), None);
    assert_eq!(step(160.0, 510.0, lead(97.0, 565.0), 1, false), Some(to));
    for t in [175.0, 200.0, 3600.0] {
        assert_eq!(step(t, to.y, lead(97.0, 565.0), 1, false), None);
    }
}

#[test]
fn lost_contact_does_not_invent_a_departure_or_carry_it_into_another_journey() {
    let here = friend(10, V2::new(500.0, 500.0), 10.0, FriendStatus::Ok);
    let ahead = friend(10, V2::new(500.0, 560.0), 30.0, FriendStatus::Ok);
    let mut step = separated_steps(Trigger::Now);
    step(30.0, 500.0, ahead.clone(), 1, true);
    assert_eq!(step(100.0, 500.0, ahead.clone(), 1, false), None);
    for (trigger, last, oid) in [
        (Trigger::AtTime(120.0), ahead.clone(), 1),
        (Trigger::Now, friend(11, ahead.pos, 30.0, FriendStatus::Ok), 1),
        (Trigger::Now, friend(10, ahead.pos, 30.0, FriendStatus::Pinned), 1),
        (Trigger::Now, ahead.clone(), 2),
    ] {
        let mut step = separated_steps(trigger);
        step(10.0, 500.0, here.clone(), 1, true);
        step(30.0, 500.0, ahead.clone(), 1, false);
        assert_eq!(step(100.0, 500.0, last, oid, oid == 2), None);
    }
}

fn station_steps() -> impl FnMut(f64, V2, &Belief, Option<V2>) -> Option<V2> {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut ind = Individual::new(billet.role, us());
    move |t, pos, b, adjust| {
        let me = me_at(14, pos, None);
        let obs = Observation { t, me: &me, percepts: &[], inbox: &[], belief: b, billet: &billet,
            map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        let mut plan = util::Plan::default();
        ind.tasking(&obs, &sit, &mut plan);
        if let Some(to) = adjust {
            plan.adjust(to, Pace::Quick, 60, "local adjustment");
        }
        first_move(&ind.finish(&obs, &sit, plan))
    }
}

#[test]
fn only_an_occupied_local_alternative_counts_for_the_current_assignment() {
    let at = V2::new(500.0, 500.0);
    let task = Task::Defend { pos: at, facing: 0.0 };
    let mut belief = Belief::default();
    belief.friends.push(friend(10, at, 1.0, FriendStatus::Ok));
    belief.orders.push(order(1, 1, task.clone(), Trigger::Now));
    let mut step = station_steps();
    let slot = step(1.0, at - V2::new(12.0, 0.0), &belief, None).unwrap();
    let local = slot + V2::new(6.0, 0.0);
    assert_eq!(step(2.0, local, &belief, None), Some(slot));
    assert_eq!(step(3.0, slot, &belief, Some(local)), Some(local));
    // Still short of the requested point. A one-step lapse must not send
    // me straight back, but the request alone never completes the move.
    let short = slot + V2::new(2.0, 0.0);
    assert_eq!(step(4.0, short, &belief, None), None);
    assert_eq!(step(7.0, short, &belief, None), Some(slot));
    assert_eq!(step(8.0, slot, &belief, Some(local)), Some(local));
    assert_eq!(step(13.0, local, &belief, None), None);
    let neighbour = local + V2::new(2.0, 0.0);
    assert_eq!(step(14.0, local, &belief, Some(neighbour)), None);
    let farther = local + V2::new(4.0, 0.0);
    assert_eq!(step(15.0, local, &belief, Some(farther)), Some(farther));
    assert_eq!(step(20.0, farther, &belief, None), Some(slot));
    assert_eq!(step(21.0, slot, &belief, Some(local)), Some(local));
    belief.orders.push(Order { issued_at: 22.0, ..order(2, 1, task, Trigger::Now) });
    assert_eq!(step(22.0, local, &belief, None), Some(slot));
}

#[test]
fn a_brief_interruption_does_not_reverse_the_last_step_at_a_fixed_place() {
    let at = V2::new(500.0, 500.0);
    let mut belief = Belief::default();
    belief.friends.push(friend(10, at, 1.0, FriendStatus::Ok));
    belief.orders.push(order(1, 1, Task::Defend { pos: at, facing: 0.0 }, Trigger::Now));
    belief.under_fire_at = Some(1.0);
    let mut step = station_steps();
    let slot = step(1.0, at - V2::new(12.0, 0.0), &belief, None).unwrap();
    let local = slot + V2::new(10.0, 0.0);
    let short = slot + V2::new(8.0, 0.0);
    assert_eq!(step(2.0, slot, &belief, Some(local)), Some(local));
    assert_eq!(step(5.0, short, &belief, None), None);
    assert_eq!(step(5.5, short, &belief, Some(local)), None);
    assert_eq!(step(10.0, short, &belief, None), None);
    assert_eq!(step(32.0, short, &belief, None), Some(slot));
}

#[test]
fn a_nearby_station_can_wait_but_a_moving_group_is_still_followed() {
    let mut belief = Belief::default();
    let to = V2::new(500.0, 800.0);
    let lead = V2::new(500.0, 300.0);
    belief.orders.push(order(1, 1, Task::Move { to, formation: Formation::Wedge, pace: Pace::Walk }, Trigger::Now));
    belief.under_fire_at = Some(10.0);
    for moves_away in [false, true] {
        let mut belief = belief.clone();
        belief.friends.push(friend(10, lead, 10.0, FriendStatus::Ok));
        let mut step = station_steps();
        let slot = step(10.0, lead - V2::new(70.0, 0.0), &belief, None).unwrap();
        let local = slot + V2::new(8.0, 0.0);
        assert_eq!(step(11.0, slot, &belief, Some(local)), Some(local));
        if moves_away {
            let delta = V2::new(0.0, 30.0);
            belief.friends[0] = friend(10, lead + delta, 11.5, FriendStatus::Ok);
            assert_eq!(step(11.5, local, &belief, None), None);
            assert!(step(17.0, local, &belief, None).unwrap().dist(slot + delta) < 0.01);
        } else {
            assert_eq!(step(16.0, local, &belief, None), None);
            belief.friends[0] = friend(10, lead, 41.0, FriendStatus::Ok);
            assert_eq!(step(41.0, local, &belief, None), Some(slot));
        }
    }
}

#[test]
fn a_remembered_station_can_wait_without_delaying_the_ordered_route() {
    let mut step = station_steps();
    let mut belief = Belief::default();
    let to = V2::new(500.0, 800.0);
    let last = V2::new(500.0, 300.0);
    let local = last + V2::new(7.0, 0.0);
    belief.orders.push(order(1, 1, Task::Move { to, formation: Formation::Wedge, pace: Pace::Walk }, Trigger::Now));
    for id in 10..14 { belief.friends.push(friend(id, last, 0.0, FriendStatus::Ok)); }
    assert_eq!(step(10.0, local, &belief, None), Some(last));
    assert_eq!(step(11.0, last, &belief, Some(local)), Some(local));
    assert_eq!(step(11.5, local, &belief, None), None);
    assert_eq!(step(15.0, local, &belief, None), Some(last));
    // After a minute out of touch the ordered route replaces the stale mark.
    assert_eq!(step(69.5, last, &belief, Some(local)), Some(local));
    assert_eq!(step(70.0, local, &belief, None), Some(to));
}

#[test]
fn an_interrupted_approach_does_not_report_arrival() {
    use crate::squad::Phase;
    let fx = Fx::new();
    let billet = squad_billet(Billet::SquadLeader, true);
    let mut ind = Individual::new(billet.role, us());
    let mut drill = SquadLeaderDrill::new(us());
    let pos = V2::new(500.0, 500.0);
    let mut belief = Belief::default();
    belief.orders.push(order(1, 1, Task::Defend { pos, facing: 0.0 }, Trigger::Now));
    let mut step = |t, at, pause| {
        let me = me_at(10, at, None);
        let obs = Observation { t, me: &me, percepts: &[], inbox: &[], belief: &belief, billet: &billet,
            map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        let mut plan = util::Plan::default();
        drill.step(&obs, &sit, &mut ind, &mut plan);
        if pause { plan.divert(util::Motion::Stay, 60, "interrupt"); }
        (drill.phase(), first_move(&ind.finish(&obs, &sit, plan)))
    };
    let short = pos - V2::new(12.0, 0.0);
    assert_eq!(step(1.0, short, false), (Phase::Occupy, Some(pos)));
    assert_eq!(step(2.0, short, true), (Phase::Occupy, None));
    assert_eq!(step(3.0, short, false), (Phase::Occupy, None));
    assert_eq!(step(6.0, short, false), (Phase::Occupy, Some(pos)));
    assert_eq!(step(10.0, pos, false), (Phase::Holding, None));
}

#[test]
fn local_adjustment_belongs_only_to_the_winning_move() {
    let mut plan = util::Plan::default();
    plan.adjust(V2::ZERO, Pace::Quick, 60, "local");
    plan.stay(30, "lower");
    assert_eq!(plan.motion_kind, util::MotionKind::Adjustment);
    plan.go(V2::ZERO, Pace::Walk, 60, "equal");
    assert_eq!(plan.motion_kind, util::MotionKind::Ordinary);
    plan.adjust(V2::ZERO, Pace::Quick, 50, "lower");
    assert_eq!(plan.motion_kind, util::MotionKind::Ordinary);
    plan.adjust(V2::ZERO, Pace::Quick, 60, "equal");
    assert_eq!(plan.motion_kind, util::MotionKind::Adjustment);
    plan.stay(70, "higher");
    assert_eq!(plan.motion_kind, util::MotionKind::Ordinary);
}

#[test]
fn arriving_once_completes_a_journey_until_a_new_order() {
    let fx = Fx::new();
    let at = V2::new(500.0, 500.0);
    let billet = squad_billet(Billet::SquadLeader, true);
    for task in [Task::Rally { at }, Task::Withdraw { to: at }] {
        let mut controller = controller_for(Billet::SquadLeader, us());
        let mut belief = Belief::default();
        belief.orders.push(order(1, 1, task.clone(), Trigger::Now));
        let mut step = |t, offset, b: &Belief| {
            let me = me_at(10, at + V2::new(offset, 0.0), None);
            moves(&fx.step(controller.as_mut(), t, &me, &[], &[], b, &billet))
        };
        assert!(!step(0.0, 10.0, &belief).is_empty(), "{task:?}");
        assert!(step(5.0, 5.0, &belief).is_empty(), "{task:?}");
        assert!(step(12.0, 11.0, &belief).is_empty(), "{task:?}");
        // The same destination can be assigned again explicitly.
        belief.orders.push(Order { issued_at: 20.0, ..order(2, 1, task.clone(), Trigger::Now) });
        assert!(!step(20.0, 11.0, &belief).is_empty(), "{task:?}");
    }
}

#[test]
fn coordinated_travel_requires_an_order_in_force() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let me = me_at(12, V2::new(200.0, 200.0), None);
    let mut ind = Individual::new(billet.role, us());
    let mut goal = |t, belief: &Belief| {
        let obs = Observation { t, me: &me, percepts: &[], inbox: &[], belief, billet: &billet,
            map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        ind.assess(&obs).advancing_to
    };
    let mut b = Belief::default();
    assert_eq!(goal(0.0, &b), None);
    let to = V2::new(200.0, 300.0);
    b.orders.push(order(2, 1, Task::Move { to, formation: Formation::Column, pace: Pace::Walk }, Trigger::AtTime(10.0)));
    assert_eq!(goal(1.0, &b), None);
    b.orders.push(order(1, 1, Task::Defend { pos: me.pos, facing: 0.0 }, Trigger::Now));
    assert_eq!(goal(9.5, &b), None);
    assert_eq!(goal(10.0, &b), Some(to));
    b.orders.push(Order { issued_at: 12.0, ..order(3, 1, Task::Halt, Trigger::Now) });
    assert_eq!(goal(12.0, &b), None);
}

#[test]
fn men_without_orders_hold_their_places_until_the_leader_moves() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, german());
    let billet = german_squad_billet(Billet::Rifleman, false);
    let me = me_at(15, V2::new(530.0, 506.0), Some(WeaponClass::Rifle));
    let mut belief = Belief::default();
    belief.friends.push(friend(10, V2::new(500.0, 506.0), 0.0, FriendStatus::Ok));
    for i in 0..4 {
        let acts = fx.step(c.as_mut(), 0.5 * i as f64, &me, &[], &[], &belief, &billet);
        assert!(moves(&acts).is_empty(), "converged on the leader: {acts:?}");
    }
    // the leader walks off 40 m: now the man follows
    belief.friends[0].pos = V2::new(500.0, 546.0);
    let acts = fx.step(c.as_mut(), 3.0, &me, &[], &[], &belief, &billet);
    assert!(!moves(&acts).is_empty(), "{acts:?}");
}

#[test]
fn defenders_grenade_attackers_who_reach_the_wall() {
    let fx = wall_fx();
    let mut belief = german_line_belief(30.0);
    let billet = german_squad_billet(Billet::Rifleman, false);
    let mut c = controller_for(Billet::Rifleman, german());
    let mut me = me_at(13, V2::new(497.0, 500.85), Some(WeaponClass::Rifle));
    me.posture = Posture::Kneeling;
    // an attacker 25 m short of the wall
    belief.contacts.push(enemy(7, V2::new(497.0, 475.0), 30.0, true, true));
    let acts = fx.step(c.as_mut(), 30.0, &me, &[], &[], &belief, &billet);
    assert!(acts.iter().any(|a| matches!(a, Act::ThrowGrenade { at } if at.dist(V2::new(497.0, 475.0)) < 1.0)), "{acts:?}");
}

#[test]
fn assault_grenades_an_enemy_behind_a_wall_out_of_sight() {
    let fx = wall_fx();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut c = controller_for(Billet::Rifleman, us());
    let mut me = me_at(12, V2::new(500.0, 480.0), Some(WeaponClass::Rifle));
    me.posture = Posture::Kneeling;
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 502.0) }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(510.0, 478.0), 40.0, FriendStatus::Ok));
    // seen 6 s ago ducking behind the wall, 22 m away, not firing now
    let mut e = enemy(7, V2::new(500.0, 502.0), 34.0, false, false);
    e.err_m = 3.0;
    belief.contacts.push(e);
    let acts = fx.step(c.as_mut(), 40.0, &me, &[], &[], &belief, &billet);
    assert!(acts.iter().any(|a| matches!(a, Act::ThrowGrenade { .. })), "{acts:?}");
    // lying down 22 m is too far: he comes up on a knee first
    let mut c2 = controller_for(Billet::Rifleman, us());
    me.posture = Posture::Prone;
    let acts = fx.step(c2.as_mut(), 40.0, &me, &[], &[], &belief, &billet);
    assert!(acts.contains(&Act::Posture(Posture::Kneeling)) && !acts.iter().any(|a| matches!(a, Act::ThrowGrenade { .. })), "{acts:?}");
}

// ---------------------------------------------------------------------------------------------
// Platoon leader: weapons and ground

#[test]
fn platoon_leader_gives_support_by_fire_to_the_squad_with_the_automatic_weapon() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::PlatoonLeader, us());
    let me = me_at(1, V2::new(500.0, 100.0), Some(WeaponClass::Carbine));
    let mut billet = platoon_billet();
    // the BARs of squads 1 and 2 are out of action; squad 3 keeps its BAR
    let no_bar: Vec<Billet> = us_squad_billets().into_iter().filter(|b| *b != Billet::AutoRifleman).collect();
    billet.subordinate_roles = vec![(UnitId(1), no_bar.clone()), (UnitId(2), no_bar), (UnitId(3), us_squad_billets())];
    let mut belief = Belief::default();
    belief.orders.push(order(100, 0, Task::Assault { obj: V2::new(500.0, 500.0) }, Trigger::Now));
    for (w, x) in [(10, 470.0), (30, 500.0), (50, 530.0)] {
        belief.friends.push(friend(w, V2::new(x, 110.0), 0.0, FriendStatus::Ok));
    }
    let mut sbf = vec![];
    for i in 0..20 {
        for a in fx.step(c.as_mut(), 0.5 * i as f64, &me, &[], &[], &belief, &billet) {
            if let Act::Say { content: Content::Order(o @ Order { task: Task::SupportByFire { .. }, .. }), .. } = a {
                sbf.push(o.to);
            }
        }
    }
    assert_eq!(sbf, vec![UnitId(3)]);
}

#[test]
fn platoon_leader_sends_the_assault_along_a_covered_approach_then_assaults() {
    let mut fx = Fx::new();
    // a high wall on the west flank hides the ground behind it from the objective
    fx.map.walls.push(Wall { a: V2::new(320.0, 250.0), b: V2::new(320.0, 780.0), height_m: 2.5, thickness_m: 0.6, material: Material::Stone });
    let mut c = explaining_controller_for(Billet::PlatoonLeader, us());
    let me = me_at(1, V2::new(450.0, 200.0), Some(WeaponClass::Carbine));
    let billet = platoon_billet();
    let obj = V2::new(500.0, 900.0);
    let mut belief = Belief::default();
    belief.orders.push(order(100, 0, Task::Assault { obj }, Trigger::Now));
    for (w, x) in [(10, 430.0), (30, 450.0), (50, 470.0)] {
        belief.friends.push(friend(w, V2::new(x, 210.0), 0.0, FriendStatus::Ok));
    }
    let mut first: Vec<Order> = vec![];
    for i in 0..10 {
        for a in fx.step(c.as_mut(), 0.5 * i as f64, &me, &[], &[], &belief, &billet) {
            if let Act::Say { content: Content::Order(o), .. } = a {
                first.push(o);
            }
        }
    }
    assert_eq!(first.len(), 3, "{first:?}");
    let mv: Vec<&Order> = first.iter().filter(|o| matches!(o.task, Task::Move { .. })).collect();
    assert!(!mv.is_empty(), "at least one assault squad moves by the covered approach: {first:?}");
    let Task::Move { to, .. } = mv[0].task else { unreachable!() };
    assert!(to.x < 325.0, "waypoint behind the flank wall: {to:?}");
    // that squad reports at the waypoint: it gets the assault order, on the whistle
    let u = mv[0].to;
    let leader = billet.subordinates.iter().find(|s| s.0 == u).unwrap().1.unwrap();
    let mut assault = None;
    for i in 0..40 {
        let t = 5.0 + 0.5 * i as f64;
        let inbox = if i == 0 { vec![heard(901, leader.0, t, Content::Report(rb_core::c2::Report::Complete))] } else { vec![] };
        for a in fx.step(c.as_mut(), t, &me, &[], &inbox, &belief, &billet) {
            if let Act::Say { to: Addressee::Person(p), content: Content::Order(o), .. } = a {
                if p == leader {
                    assault.get_or_insert(o);
                }
            }
        }
    }
    let o = assault.expect("next order to the staged squad");
    match o.task {
        Task::Move { to, .. } => assert!(to.x < 325.0 || to.dist(obj) > 100.0, "second waypoint {to:?}"),
        Task::Assault { .. } => assert_eq!(o.trigger, Trigger::OnCode(2)),
        ref t => panic!("{t:?}"),
    }
}

#[test]
fn refused_runner_order_goes_again_by_another_messenger() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::PlatoonLeader, german());
    let mut me = me_at(1, V2::new(500.0, 100.0), Some(WeaponClass::Smg));
    let mut billet = platoon_billet();
    billet.subordinates = vec![(UnitId(1), Some(PersonId(10)))];
    billet.subordinate_roles = vec![];
    let mut belief = Belief::default();
    belief.orders.push(order(100, 0, Task::Defend { pos: V2::new(500.0, 600.0), facing: std::f64::consts::FRAC_PI_2 }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(500.0, 400.0), 0.0, FriendStatus::Ok));
    let mut sent = vec![];
    for i in 0..6 {
        let acts = fx.step(c.as_mut(), 0.5 * i as f64, &me, &[], &[], &belief, &billet);
        me.refused.clear();
        for a in acts {
            if let Act::Say { channel: Channel::Runner { messenger }, content: Content::Order(_), .. } = &a {
                sent.push(*messenger);
                if sent.len() == 1 {
                    me.refused.push((a.clone(), "messenger not within call"));
                }
            }
        }
    }
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert_ne!(sent[0], sent[1], "another messenger the second time");
}

#[test]
fn refused_move_is_not_repeated_at_once() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut c = controller_for(Billet::Rifleman, us());
    let mut me = me_at(12, V2::new(400.0, 100.0), Some(WeaponClass::Rifle));
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Move { to: V2::new(500.0, 600.0), formation: Formation::Wedge, pace: Pace::Walk }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(500.0, 300.0), 10.0, FriendStatus::Ok));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    let mv = acts.iter().find(|a| matches!(a, Act::Move { .. })).cloned().expect("moves");
    me.refused = vec![(mv, "shaken: will not advance")];
    let acts = fx.step(c.as_mut(), 10.5, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).is_empty(), "{acts:?}");
    me.refused.clear();
    let acts = fx.step(c.as_mut(), 11.0, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).is_empty(), "{acts:?}");
    let acts = fx.step(c.as_mut(), 16.0, &me, &[], &[], &belief, &billet);
    assert!(!moves(&acts).is_empty(), "tries again later: {acts:?}");
}

// ---------------------------------------------------------------------------------------------
// Smoke, voice reach, eavesdropping

fn bounding_leader(fx: &Fx, smoke: u32, under_fire: bool) -> Vec<Act> {
    let mut c = controller_for(Billet::SquadLeader, us());
    let mut me = me_at(10, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    me.smoke_grenades = smoke;
    let billet = squad_billet(Billet::SquadLeader, true);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 600.0) }, Trigger::Now));
    belief.friends.push(friend(1, V2::new(500.0, 150.0), 0.0, FriendStatus::Ok));
    belief.contacts.push(enemy(7, V2::new(500.0, 600.0), 5.0, true, under_fire));
    let mut out = vec![];
    for i in 0..40 {
        let t = 5.0 + 0.5 * i as f64;
        belief.contacts[0].last_seen = t;
        let percepts = if under_fire {
            belief.under_fire_at = Some(t);
            belief.contacts[0].last_fired = t - 0.5;
            vec![Percept::NearMiss { miss_m: 2.0, from_bearing: Some(std::f64::consts::FRAC_PI_2), supersonic: true }]
        } else {
            vec![]
        };
        me.busy = Busy::Free;
        out.extend(fx.step(c.as_mut(), t, &me, &percepts, &[], &belief, &billet));
    }
    out
}

#[test]
fn assault_leader_screens_the_bound_with_smoke_upwind_only_under_fire() {
    let fx = Fx::new(); // wind 3 m/s toward the east
    let acts = bounding_leader(&fx, 2, true);
    let smokes: Vec<V2> = acts.iter().filter_map(|a| if let Act::ThrowSmoke { at } = a { Some(*at) } else { None }).collect();
    assert_eq!(smokes.len(), 1, "one grenade, not the whole pouch: {smokes:?}");
    let at = smokes[0];
    let me = V2::new(500.0, 300.0);
    assert!(at.dist(me) <= 28.0 + 1e-6, "{at:?}");
    assert!(at.y > me.y + 5.0, "toward the enemy: {at:?}");
    assert!(at.x < me.x - 3.0, "upwind (west) of the line of sight, to drift across it: {at:?}");
    // no fire: no smoke; no grenades: no smoke
    assert!(!bounding_leader(&fx, 2, false).iter().any(|a| matches!(a, Act::ThrowSmoke { .. })));
    assert!(!bounding_leader(&fx, 0, true).iter().any(|a| matches!(a, Act::ThrowSmoke { .. })));
}

#[test]
fn voice_reach_follows_the_noise() {
    use crate::util::*;
    let quiet = voice_reach(SHOUT_DB, 40.0, ORDER_MARGIN_DB);
    let loud = voice_reach(SHOUT_DB, 70.0, ORDER_MARGIN_DB);
    assert!((60.0..90.0).contains(&quiet), "{quiet}");
    assert!(loud < 5.0, "{loud}");
    assert!(voice_reach(SHOUT_DB, 55.0, COMMAND_MARGIN_DB) > voice_reach(SHOUT_DB, 55.0, ORDER_MARGIN_DB));
    // the platoon leader shouts an order 40 m in quiet, sends a runner in the din of a firefight
    let send = |noise: f64| {
        let fx = Fx::new();
        let mut c = controller_for(Billet::PlatoonLeader, us());
        let mut me = me_at(1, V2::new(500.0, 100.0), Some(WeaponClass::Carbine));
        me.noise_db = noise;
        let mut billet = platoon_billet();
        billet.subordinates = vec![(UnitId(1), Some(PersonId(10)))];
        let mut belief = Belief::default();
        belief.orders.push(order(100, 0, Task::Defend { pos: V2::new(500.0, 200.0), facing: std::f64::consts::FRAC_PI_2 }, Trigger::Now));
        belief.friends.push(friend(10, V2::new(500.0, 140.0), 0.0, FriendStatus::Ok));
        let acts = fx.step(c.as_mut(), 0.0, &me, &[], &[], &belief, &billet);
        acts.iter().find_map(|a| if let Act::Say { channel, content: Content::Order(_), .. } = a { Some(*channel) } else { None })
    };
    assert_eq!(send(40.0), Some(Channel::Voice { shout: true }));
    assert!(matches!(send(65.0), Some(Channel::Runner { .. })));
}

#[test]
fn overheard_whistle_of_another_platoon_is_ignored() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 600.0) }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(500.0, 320.0), 20.0, FriendStatus::Ok));
    let run = |sender: u32, to: Addressee| {
        let mut c = controller_for(Billet::Rifleman, us());
        let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
        let mut w = heard(70, sender, 20.0, Content::Code(2));
        w.msg.channel = Channel::Whistle;
        w.msg.to = to;
        let mut all = vec![];
        for i in 0..20 {
            let t = 20.0 + 0.5 * i as f64;
            let ib = if i == 0 { vec![w.clone()] } else { vec![] };
            all.extend(fx.step(c.as_mut(), t, &me, &[], &ib, &belief, &billet));
        }
        moves(&all).into_iter().any(|(to, p)| to.y > 305.0 && p == Pace::Rush)
    };
    assert!(!run(99, Addressee::Unit(UnitId(7))), "another platoon's Advance");
    assert!(!run(99, Addressee::All), "a stranger's whistle to all");
    assert!(run(1, Addressee::Unit(UnitId(0))), "my platoon leader's Advance to my platoon");
    // an overheard order to another unit is not held either
    let mut c = controller_for(Billet::Rifleman, us());
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let mut b2 = Belief::default();
    b2.friends.push(friend(10, V2::new(500.0, 320.0), 20.0, FriendStatus::Ok));
    let mut o = heard(71, 1, 1.0, Content::Order(order(9, 1, Task::Withdraw { to: V2::new(500.0, 0.0) }, Trigger::Now)));
    o.msg.to = Addressee::Person(PersonId(30));
    fx.step(c.as_mut(), 1.0, &me, &[], &[o], &b2, &billet);
    let acts = fx.step(c.as_mut(), 1.5, &me, &[], &[], &b2, &billet);
    assert!(moves(&acts).iter().all(|(to, _)| to.y > 250.0), "{acts:?}");
}

// ---------------------------------------------------------------------------------------------
// Aid, fire control, meeting engagement, duck and pop up

#[test]
fn no_more_treating_a_comrade_the_kernel_says_needs_nothing() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, us());
    let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.friends.push(friend(14, V2::new(501.0, 301.0), 10.0, FriendStatus::Down));
    belief.friends.push(friend(10, V2::new(520.0, 300.0), 10.0, FriendStatus::Ok));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    assert!(acts.contains(&Act::Treat(PersonId(14))), "{acts:?}");
    me.refused = vec![(Act::Treat(PersonId(14)), "nothing to treat")];
    me.busy = Busy::Free;
    let acts = fx.step(c.as_mut(), 10.5, &me, &[], &[], &belief, &billet);
    assert!(!acts.iter().any(|a| matches!(a, Act::Treat(_))), "{acts:?}");
    me.refused.clear();
    let acts = fx.step(c.as_mut(), 11.0, &me, &[], &[], &belief, &billet);
    assert!(!acts.iter().any(|a| matches!(a, Act::Treat(_))), "{acts:?}");
}

fn defender_engages(fire_at_will: bool, enemy_y: f64, fired_on: bool, open_fire: bool) -> bool { defender_engages_n(fire_at_will, enemy_y, if fired_on { 2 } else { 0 }, open_fire) }

/// As `defender_engages`, with `near` supersonic near misses at 2 m this step.
fn defender_engages_n(fire_at_will: bool, enemy_y: f64, near: usize, open_fire: bool) -> bool {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, us());
    let billet = squad_billet(Billet::Rifleman, false);
    let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    me.posture = Posture::Prone;
    let mut belief = Belief::default();
    let mut o = order(5, 1, Task::Defend { pos: V2::new(500.0, 300.0), facing: std::f64::consts::FRAC_PI_2 }, Trigger::Now);
    o.fire_at_will = fire_at_will;
    belief.orders.push(o);
    belief.friends.push(friend(10, V2::new(500.0, 300.0), 10.0, FriendStatus::Ok));
    // stand in my fighting position first
    let slot = first_move(&fx.step(c.as_mut(), 9.0, &me, &[], &[], &belief, &billet)).expect("to my place on the line");
    me.pos = slot;
    belief.contacts.push(enemy(7, V2::new(slot.x, enemy_y), 10.0, true, false));
    if near > 0 {
        belief.under_fire_at = Some(10.0);
    }
    let percepts = vec![Percept::NearMiss { miss_m: 2.0, from_bearing: None, supersonic: true }; near];
    let inbox = if open_fire { vec![heard(5, 10, 10.0, Content::Command(Command::OpenFire))] } else { vec![] };
    let acts = fx.step(c.as_mut(), 10.0, &me, &percepts, &inbox, &belief, &billet);
    assert!(moves(&acts).is_empty(), "{acts:?}");
    acts.iter().any(|a| matches!(a, Act::Aim(_) | Act::Fire { .. }))
}

#[test]
fn hold_fire_until_close_range_fired_upon_or_ordered() {
    assert!(defender_engages(true, 550.0, false, false), "fire at will: opens at the doctrinal range");
    assert!(!defender_engages(false, 550.0, false, false), "hold fire at 250 m");
    assert!(defender_engages(false, 420.0, false, false), "enemy at 120 m: close range");
    assert!(defender_engages(false, 550.0, true, false), "fired upon (effective fire: several near misses)");
    assert!(!defender_engages_n(false, 550.0, 1, false), "one stray round does not release the hold");
    assert!(defender_engages(false, 550.0, false, true), "the leader's 'open fire'");
}

#[test]
fn defending_leader_opens_fire_at_close_range() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::SquadLeader, german());
    let me = me_at(10, V2::new(500.0, 300.0), Some(WeaponClass::Smg));
    let billet = squad_billet(Billet::SquadLeader, true);
    let mut belief = Belief::default();
    let mut o = order(5, 1, Task::Defend { pos: V2::new(500.0, 300.0), facing: std::f64::consts::FRAC_PI_2 }, Trigger::Now);
    o.fire_at_will = false;
    belief.orders.push(o);
    belief.contacts.push(enemy(7, V2::new(500.0, 700.0), 1.0, true, false));
    let mut said = vec![];
    for i in 0..30 {
        let t = 1.0 + 0.5 * i as f64;
        if i == 10 {
            belief.contacts[0].pos = V2::new(500.0, 420.0);
        }
        belief.contacts[0].last_seen = t;
        for a in fx.step(c.as_mut(), t, &me, &[], &[], &belief, &billet) {
            if let Act::Say { content: Content::Command(cmd), .. } = a {
                said.push((t, cmd));
            }
        }
    }
    let open: Vec<_> = said.iter().filter(|s| s.1 == Command::OpenFire).collect();
    assert!(!open.is_empty() && open[0].0 >= 6.0, "{said:?}");
}

#[test]
fn on_the_march_an_enemy_in_sight_brings_the_men_down_to_engage() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut c = controller_for(Billet::Rifleman, us());
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Move { to: V2::new(500.0, 900.0), formation: Formation::Wedge, pace: Pace::Walk }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(530.0, 310.0), 10.0, FriendStatus::Ok));
    belief.contacts.push(enemy(7, V2::new(510.0, 480.0), 10.0, true, false));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).is_empty(), "{acts:?}");
    assert!(acts.contains(&Act::Posture(Posture::Prone)), "{acts:?}");
    assert!(acts.iter().any(|a| matches!(a, Act::Aim(_) | Act::Fire { .. })), "{acts:?}");

    // the squad leader halts and shouts "get down" before any shot is fired
    let mut sl = controller_for(Billet::SquadLeader, us());
    let me = me_at(10, V2::new(530.0, 310.0), Some(WeaponClass::Rifle));
    let lb = squad_billet(Billet::SquadLeader, true);
    let mut out = vec![];
    for i in 0..4 {
        out.extend(fx.step(sl.as_mut(), 10.0 + 0.5 * i as f64, &me, &[], &[], &belief, &lb));
    }
    assert!(out.iter().any(|a| matches!(a, Act::Say { content: Content::Command(Command::GetDown), .. })), "{out:?}");
    assert!(!moves(&out[out.len().saturating_sub(3)..]).iter().any(|m| m.0.y > 330.0), "halted: {out:?}");
}

#[test]
fn behind_a_parapet_under_fire_he_ducks_and_pops_up_to_fire() {
    let fx = wall_fx();
    let billet = german_squad_billet(Billet::Rifleman, false);
    let mut c = controller_for(Billet::Rifleman, german());
    let mut belief = german_line_belief(1.0);
    // place on the line: find it, then stand there
    let mut me = me_at(13, V2::new(491.0, 506.0), Some(WeaponClass::Rifle));
    let spot = first_move(&fx.step(c.as_mut(), 1.0, &me, &[], &[], &belief, &billet)).expect("to the wall");
    me.pos = spot;
    me.posture = Posture::Kneeling;
    belief.contacts.push(enemy(7, V2::new(spot.x, 350.0), 2.0, true, true));
    let mut fired_prone = false;
    let mut postures = vec![];
    let mut fires = 0;
    for i in 0..40 {
        let t = 2.0 + 0.5 * i as f64;
        belief.contacts[0].last_seen = t;
        belief.contacts[0].last_fired = t - 0.5;
        belief.under_fire_at = Some(t);
        let percepts = [Percept::NearMiss { miss_m: 3.0, from_bearing: Some(-std::f64::consts::FRAC_PI_2), supersonic: true }];
        let acts = fx.step(c.as_mut(), t, &me, &percepts, &[], &belief, &billet);
        for a in &acts {
            match a {
                Act::Posture(p) => {
                    postures.push(*p);
                    me.posture = *p; // instant posture change in this test
                }
                Act::Aim(at) => me.aiming = Some(*at),
                Act::Fire { .. } => {
                    fires += 1;
                    if me.posture == Posture::Prone {
                        fired_prone = true;
                    }
                }
                _ => {}
            }
        }
        assert!(moves(&acts).is_empty(), "stays in his fighting position: {acts:?}");
    }
    assert!(fires >= 2, "{fires}");
    assert!(!fired_prone, "never fires into the wall lying down");
    let downs = postures.iter().filter(|p| **p == Posture::Prone).count();
    let ups = postures.iter().filter(|p| **p == Posture::Kneeling).count();
    assert!(downs >= 2 && ups >= 2, "ducks between shots and comes up to fire: {postures:?}");
}

#[test]
fn platoon_leader_passes_hold_fire_down_to_the_squads() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::PlatoonLeader, us());
    let me = me_at(1, V2::new(500.0, 300.0), Some(WeaponClass::Carbine));
    let billet = platoon_billet();
    let mut belief = Belief::default();
    let mut o = order(100, 0, Task::Defend { pos: V2::new(500.0, 320.0), facing: std::f64::consts::FRAC_PI_2 }, Trigger::Now);
    o.fire_at_will = false;
    belief.orders.push(o);
    for (w, x) in [(10, 480.0), (30, 500.0), (50, 520.0)] {
        belief.friends.push(friend(w, V2::new(x, 310.0), 0.0, FriendStatus::Ok));
    }
    let mut out = vec![];
    for i in 0..20 {
        for a in fx.step(c.as_mut(), 0.5 * i as f64, &me, &[], &[], &belief, &billet) {
            if let Act::Say { content: Content::Order(o), .. } = a {
                out.push(o.fire_at_will);
            }
        }
    }
    assert_eq!(out, vec![false; 3]);
}

#[test]
fn a_man_in_his_foxhole_stays_in_it_when_the_line_is_resited() {
    // A foxhole (as in the Lanzerath vignette) 40 m to the side of the ordered position: the man
    // stays in it instead of walking to a computed place on the line, and stands in it to watch.
    let mut fx = Fx::new();
    let hole = V2::new(540.0, 300.0);
    fx.map.excavations.push(rb_core::terrain::Excavation::foxhole(hole, 0.3));
    let mut c = controller_for(Billet::Rifleman, us());
    let billet = squad_billet(Billet::Rifleman, false);
    let mut me = me_at(12, hole, Some(WeaponClass::Rifle));
    me.posture = Posture::Kneeling;
    let mut belief = Belief::default();
    let mut o = order(5, 1, Task::Defend { pos: V2::new(500.0, 300.0), facing: std::f64::consts::FRAC_PI_2 }, Trigger::Now);
    o.fire_at_will = false;
    belief.orders.push(o);
    belief.friends.push(friend(10, V2::new(500.0, 300.0), 10.0, FriendStatus::Ok));
    let mut stood = false;
    for i in 0..6 {
        let acts = fx.step(c.as_mut(), 9.0 + i as f64, &me, &[], &[], &belief, &billet);
        assert!(moves(&acts).is_empty(), "left his hole: {acts:?}");
        stood |= acts.contains(&Act::Posture(Posture::Standing));
    }
    assert!(stood, "stands in his hole to watch his sector");
    // without the hole the same order sends him to his place on the line
    let fx2 = Fx::new();
    let mut c2 = controller_for(Billet::Rifleman, us());
    assert!(first_move(&fx2.step(c2.as_mut(), 9.0, &me, &[], &[], &belief, &billet)).is_some());
}

// ---------------------------------------------------------------------------------------------
// Grenade warning and trench clearing

/// A straight fire trench along y = 500 from x = 400 to x = 700 (core `Excavation::trench`).
fn trench_fx() -> Fx {
    let mut fx = Fx::new();
    fx.map.excavations.push(rb_core::terrain::Excavation::trench(vec![V2::new(400.0, 500.0), V2::new(700.0, 500.0)]));
    fx
}

fn grenade_shout(acts: &[Act]) -> Option<V2> {
    acts.iter().find_map(|a| match a {
        Act::Say { channel: Channel::Voice { shout: true }, content: Content::Command(Command::Grenade { at }), .. } => Some(*at),
        _ => None,
    })
}

#[test]
fn thrower_shouts_grenade_as_the_grenade_leaves_his_hand() {
    let fx = wall_fx();
    let mut belief = german_line_belief(30.0);
    let billet = german_squad_billet(Billet::Rifleman, false);
    let mut c = controller_for(Billet::Rifleman, german());
    let mut me = me_at(13, V2::new(497.0, 500.85), Some(WeaponClass::Rifle));
    me.posture = Posture::Kneeling;
    belief.contacts.push(enemy(7, V2::new(497.0, 475.0), 30.0, true, true));
    let acts = fx.step(c.as_mut(), 30.0, &me, &[], &[], &belief, &billet);
    let at = acts.iter().find_map(|a| if let Act::ThrowGrenade { at } = a { Some(*at) } else { None }).expect("throws");
    // the kernel accepted the throw: he is busy throwing, and shouts while he does
    me.busy = Busy::Throwing { until: 32.0 };
    let acts = fx.step(c.as_mut(), 30.5, &me, &[], &[], &belief, &billet);
    assert_eq!(grenade_shout(&acts), Some(at), "{acts:?}");
    // a refused throw is not announced
    let mut c2 = controller_for(Billet::Rifleman, german());
    me.busy = Busy::Free;
    let acts = fx.step(c2.as_mut(), 30.0, &me, &[], &[], &belief, &billet);
    let at = acts.iter().find_map(|a| if let Act::ThrowGrenade { at } = a { Some(*at) } else { None }).unwrap();
    me.refused = vec![(Act::ThrowGrenade { at }, "friend near grenade target")];
    let acts = fx.step(c2.as_mut(), 30.5, &me, &[], &[], &belief, &billet);
    assert_eq!(grenade_shout(&acts), None, "{acts:?}");
}

#[test]
fn comrade_hearing_grenade_keeps_clear_of_the_burst_until_it_has_gone_off() {
    // A rifleman following his leader in formation toward the spot a comrade has just grenaded.
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let me = me_at(13, V2::new(500.0, 440.0), Some(WeaponClass::Rifle));
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Move { to: V2::new(500.0, 700.0), formation: Formation::Wedge, pace: Pace::Quick }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(500.0, 500.0), 10.0, FriendStatus::Ok));
    let into = |acts: &[Act], at: V2| moves(acts).iter().any(|(to, _)| rb_core::geom::point_segment(at, me.pos, *to).0 < 15.0);
    let at = V2::new(500.0, 480.0);
    // without the warning he walks on toward his slot by the leader, through the burst area
    let mut c0 = controller_for(Billet::Rifleman, us());
    let acts = fx.step(c0.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    assert!(into(&acts, at), "{acts:?}");
    // "Grenade!" from comrade 12 (thrown at t = 9.5): he holds for the fuse delay
    let mut c = controller_for(Billet::Rifleman, us());
    let mut warn = heard(90, 12, 10.0, Content::Command(Command::Grenade { at }));
    warn.msg.to = Addressee::All;
    warn.msg.emitted_at = 9.5;
    let mut acts = fx.step(c.as_mut(), 10.0, &me, &[], &[warn], &belief, &billet);
    for t in [11.0, 12.0, 14.0] {
        assert!(!into(&acts, at), "t {t}: {acts:?}");
        acts = fx.step(c.as_mut(), t, &me, &[], &[], &belief, &billet);
    }
    assert!(!into(&acts, at), "{acts:?}");
    // once it has burst (5 s fuse) he goes on
    let acts = fx.step(c.as_mut(), 15.5, &me, &[], &[], &belief, &billet);
    assert!(into(&acts, at), "{acts:?}");
}

/// The assault squad (unit 1, leader 10) has broken into the western end of the trench at
/// x = 410; enemy riflemen are strung along it to the east.
fn clearing_belief(t: f64, leader_x: f64) -> Belief {
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(410.0, 500.0) }, Trigger::Now));
    belief.friends.push(friend(10, V2::new(leader_x, 500.0), t, FriendStatus::Ok));
    // seen a moment ago down in the trench (not in view now: no aimed grenade at a man in sight)
    for (i, x) in [445.0, 460.0, 480.0, 520.0].iter().enumerate() {
        belief.contacts.push(enemy(20 + i as u32, V2::new(*x, 500.0), t - 2.0, false, false));
    }
    belief
}

#[test]
fn clearing_drill_lead_pair_grenades_the_next_stretch_then_rushes_it() {
    let fx = trench_fx();
    // 12 (a scout) is the first man of the roster after the leader, the assistant squad leader
    // being kept at the rear (`clear_roster`, af929be): lead pair, front
    let billet = squad_billet(Billet::Scout, false);
    let mut c = explaining_controller_for(Billet::Scout, us());
    let mut me = me_at(12, V2::new(406.0, 500.0), Some(WeaponClass::Rifle));
    me.grenades = 4;
    let belief = clearing_belief(20.0, 410.0);
    // he moves up along the trench floor to his place ahead of the leader (410 + 5 + 3.5)
    let acts = fx.step(c.as_mut(), 20.0, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert!(mv.iter().any(|(to, _)| (to.x - 418.5).abs() < 1.0 && (to.y - 500.0).abs() < 0.5), "{acts:?}");
    // there, he throws into the stretch 18 m ahead of him (beyond the fragments' reach of him)
    me.pos = V2::new(418.5, 500.0);
    me.posture = Posture::Kneeling;
    let _ = fx.step(c.as_mut(), 21.0, &me, &[], &[], &belief, &billet);
    let acts = fx.step(c.as_mut(), 22.5, &me, &[], &[], &belief, &billet);
    let at = acts.iter().find_map(|a| if let Act::ThrowGrenade { at } = a { Some(*at) } else { None }).expect(&format!("throws: {acts:?} {}", c.reason()));
    assert!((at.x - 436.5).abs() < 1.0 && (at.y - 500.0).abs() < 0.5, "{at:?}");
    me.busy = Busy::Throwing { until: 24.0 };
    let acts = fx.step(c.as_mut(), 23.0, &me, &[], &[], &belief, &billet);
    assert_eq!(grenade_shout(&acts), Some(at));
    // he waits for the burst ...
    me.busy = Busy::Free;
    let acts = fx.step(c.as_mut(), 25.0, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).is_empty(), "{acts:?}");
    // ... and then rushes to just short of where it burst
    let acts = fx.step(c.as_mut(), 28.5, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert!(mv.iter().any(|(to, p)| (to.x - 434.5).abs() < 1.0 && *p == Pace::Rush), "{acts:?}");
}

#[test]
fn clearing_drill_second_man_of_the_pair_waits_for_his_partners_grenade_and_rushes_with_him() {
    let fx = trench_fx();
    let billet = squad_billet(Billet::Scout, false); // 13: second of the roster (the ASL kept at the rear), lead pair, rear
    let mut c = controller_for(Billet::Scout, us());
    let mut me = me_at(13, V2::new(415.0, 500.0), Some(WeaponClass::Rifle));
    me.posture = Posture::Kneeling;
    me.grenades = 0;
    let belief = clearing_belief(20.0, 410.0);
    let acts = fx.step(c.as_mut(), 20.0, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).is_empty() && !acts.iter().any(|a| matches!(a, Act::ThrowGrenade { .. })), "holds at his place: {acts:?}");
    // his partner shouts "Grenade!" into the stretch ahead
    let at = V2::new(436.5, 500.0);
    let mut warn = heard(91, 12, 21.0, Content::Command(Command::Grenade { at }));
    warn.msg.to = Addressee::All;
    warn.msg.emitted_at = 20.5;
    let acts = fx.step(c.as_mut(), 21.0, &me, &[], &[warn], &belief, &billet);
    assert!(moves(&acts).is_empty(), "{acts:?}");
    let acts = fx.step(c.as_mut(), 26.5, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).iter().any(|(to, p)| (to.x - 431.0).abs() < 1.0 && *p == Pace::Rush), "rushes 3.5 m behind the front man: {acts:?}");
}

#[test]
fn clearing_drill_the_others_follow_the_leader_in_file_along_the_trench() {
    let fx = trench_fx();
    let billet = squad_billet(Billet::Rifleman, false);
    // 14 is the first man of the roster after the lead pair (12, 13; the assistant squad leader
    // goes last): first man of the file behind the leader
    let mut c = controller_for(Billet::Rifleman, us());
    let me = me_at(14, V2::new(395.0, 470.0), Some(WeaponClass::Rifle));
    // the leader reached the objective, then moved on along the trench behind the lead pair
    let _ = fx.step(c.as_mut(), 19.0, &me, &[], &[], &clearing_belief(19.0, 410.0), &billet);
    let belief = clearing_belief(20.0, 430.0);
    let acts = fx.step(c.as_mut(), 20.0, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert!(mv.iter().any(|(to, _)| (to.x - 426.0).abs() < 1.0 && (to.y - 500.0).abs() <= 0.25), "{acts:?}");
}

#[test]
fn clearing_drill_queues_the_file_short_of_the_mouth_until_there_is_room() {
    let fx = trench_fx();
    let billet = squad_billet(Billet::Rifleman, false);
    let mouth = V2::new(400.0, 500.0);
    for (id, approach, gap) in [(14, V2::new(375.0, 500.0), 4.0), (15, V2::new(400.0, 475.0), 8.0)] {
        let mut c = controller_for(Billet::Rifleman, us());
        let mut me = me_at(id, approach, Some(WeaponClass::Rifle));
        let acts = fx.step(c.as_mut(), 19.0, &me, &[], &[], &clearing_belief(19.0, 402.0), &billet);
        let to = first_move(&acts).unwrap_or_else(|| panic!("{acts:?}"));
        assert!(to.dist(mouth + (approach - mouth).norm() * gap) < 0.01, "{acts:?}");
        me.pos = to;
        let waiting = fx.step(c.as_mut(), 20.0, &me, &[], &[], &clearing_belief(20.0, 402.0), &billet);
        assert!(first_move(&waiting).is_none(), "{waiting:?}");
        let acts = fx.step(c.as_mut(), 21.0, &me, &[], &[], &clearing_belief(21.0, 414.0), &billet);
        let to = first_move(&acts).unwrap_or_else(|| panic!("{acts:?}"));
        assert!((to.x - (414.0 - gap)).abs() < 0.01 && (to.y - 500.0).abs() <= 0.25, "{acts:?}");
    }
}

#[test]
fn clearing_drill_waiting_file_keeps_cover_and_does_not_backtrack_to_a_slot() {
    let mut fx = trench_fx();
    fx.map.walls.push(Wall { a: V2::new(380.0, 490.0), b: V2::new(380.0, 510.0), height_m: 1.2, thickness_m: 0.5, material: Material::Stone });
    let billet = squad_billet(Billet::Rifleman, false);
    for x in [379.0, 398.0] {
        let mut c = controller_for(Billet::Rifleman, us());
        let mut me = me_at(14, V2::new(x, 500.0), Some(WeaponClass::Rifle));
        me.moving_to = Some(V2::new(400.0, 500.0));
        let acts = fx.step(c.as_mut(), 19.0, &me, &[], &[], &clearing_belief(19.0, 402.0), &billet);
        assert!(first_move(&acts).is_none() && acts.iter().any(|a| matches!(a, Act::Stop)), "{acts:?}");
    }
}

#[test]
fn clearing_drill_never_sends_a_waiting_follower_back_out_of_the_trench() {
    let fx = trench_fx();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut c = controller_for(Billet::Rifleman, us());
    let mut me = me_at(15, V2::new(400.5, 500.0), Some(WeaponClass::Rifle));
    me.moving_to = Some(V2::new(390.0, 500.0));
    let acts = fx.step(c.as_mut(), 19.0, &me, &[], &[], &clearing_belief(19.0, 402.0), &billet);
    assert!(first_move(&acts).is_none() && acts.iter().any(|a| matches!(a, Act::Stop)), "{acts:?}");
    assert!(acts.iter().any(|a| matches!(a, Act::Posture(Posture::Kneeling))), "{acts:?}");
}

#[test]
fn clearing_drill_file_takes_the_last_step_from_the_lip_into_the_cut() {
    let fx = trench_fx();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut c = controller_for(Billet::Rifleman, us());
    let mut me = me_at(14, V2::new(406.0, 500.7), Some(WeaponClass::Rifle));
    me.moving_to = Some(V2::new(406.0, 500.65));
    me.pace = Pace::Quick;
    let acts = fx.step(c.as_mut(), 19.0, &me, &[], &[], &clearing_belief(19.0, 410.0), &billet);
    let to = first_move(&acts).unwrap_or_else(|| panic!("{acts:?}"));
    assert!(me.pos.dist(to) < 1.0 && fx.map.excavation_at(to).is_some(), "{acts:?}");
}

#[test]
fn clearing_drill_file_stays_in_the_cut_around_traverses_in_either_trace_order() {
    for reverse in [false, true] {
        let mut fx = Fx::new();
        let a = V2::new(410.0, 502.0);
        let b = V2::new(420.0, 500.0);
        let mut trace = vec![V2::new(400.0, 500.0), a, b, V2::new(430.0, 502.0), V2::new(700.0, 500.0)];
        if reverse { trace.reverse(); }
        fx.map.excavations.push(rb_core::terrain::Excavation::trench(trace));
        let cut = &fx.map.excavations[0];
        let billet = squad_billet(Billet::Rifleman, false);
        let mut c = controller_for(Billet::Rifleman, us());
        let start = if reverse { V2::new(409.2, 501.84) } else { V2::new(403.0, 500.6) };
        let mut me = me_at(14, start, Some(WeaponClass::Rifle));
        let _ = fx.step(c.as_mut(), 19.0, &me, &[], &[], &clearing_belief(19.0, 410.0), &billet);
        for (t, x) in [(20.0, a.x), (21.0, b.x), (22.0, 426.0)] {
            let acts = fx.step(c.as_mut(), t, &me, &[], &[], &clearing_belief(t, 430.0), &billet);
            let to = first_move(&acts).unwrap_or_else(|| panic!("{acts:?}"));
            assert!((to.x - x).abs() < 0.5, "{acts:?}");
            assert!((0..=40).all(|k| cut.contains(me.pos.lerp(to, k as f64 / 40.0))), "{acts:?}");
            me.pos = to + (me.pos - to).norm() * 0.3; // arrival margin
        }
    }
}

#[test]
fn squad_leader_entering_the_trench_calls_the_shift_of_supporting_fire_and_follows_the_pair() {
    let fx = trench_fx();
    let billet = squad_billet(Billet::SquadLeader, true);
    let mut c = controller_for(Billet::SquadLeader, us());
    let mut me = me_at(10, V2::new(410.0, 500.0), Some(WeaponClass::Rifle));
    me.posture = Posture::Kneeling;
    let mut belief = clearing_belief(1.0, 410.0);
    belief.friends.clear();
    let mut whistled = false;
    for i in 0..30 {
        let t = 1.0 + 0.5 * i as f64;
        for e in belief.contacts.iter_mut() {
            e.last_seen = t;
        }
        let acts = fx.step(c.as_mut(), t, &me, &[], &[], &belief, &billet);
        whistled |= acts.iter().any(|a| matches!(a, Act::Say { channel: Channel::Whistle, to: Addressee::Unit(UnitId(0)), content: Content::Code(3) }));
    }
    assert!(whistled, "shift-fire whistle (code 3 in this signal plan) to the platoon");
    // the lead pair (11, 12) has rushed 20 m on: he follows to 5 m behind the rear man
    belief.friends.push(friend(11, V2::new(438.0, 500.0), 16.0, FriendStatus::Ok));
    belief.friends.push(friend(12, V2::new(434.5, 500.0), 16.0, FriendStatus::Ok));
    let acts = fx.step(c.as_mut(), 16.5, &me, &[], &[], &belief, &billet);
    assert!(moves(&acts).iter().any(|(to, _)| (to.x - 429.5).abs() < 1.0), "{acts:?}");
}

#[test]
fn base_of_fire_shifts_ahead_of_the_clearing_party_along_the_trench() {
    let fx = trench_fx();
    // the support squad's leader in position 200 m south, target the trench at x = 430
    let billet = squad_billet(Billet::SquadLeader, true);
    let pos = V2::new(450.0, 300.0);
    let target = V2::new(430.0, 500.0);
    let mut c = controller_for(Billet::SquadLeader, us());
    let mut t0 = 10.0;
    let mut area_aim = |friends: &[(u32, f64)]| -> Option<V2> {
        let mut me = me_at(10, pos, Some(WeaponClass::Rifle));
        me.posture = Posture::Prone;
        let mut belief = Belief::default();
        belief.orders.push(order(5, 1, Task::SupportByFire { pos, target }, Trigger::Now));
        for (who, x) in friends {
            belief.friends.push(friend(*who, V2::new(*x, 500.0), t0, FriendStatus::Ok));
        }
        let aim = (0..12).find_map(|i| {
            let acts = fx.step(c.as_mut(), t0 + 0.5 * i as f64, &me, &[], &[], &belief, &billet);
            acts.iter().find_map(|a| if let Act::Fire { at: AimPoint::Area(p), .. } = a { Some(*p) } else { None })
        });
        t0 += 10.0;
        aim
    };
    // nobody in the trench yet: traversing fire along the trench over the stretch round the
    // target (distributed fire on a linear target)
    assert!(area_aim(&[]).is_some_and(|p| (p.y - 500.0).abs() < 1.0 && (p.x - target.x).abs() <= 25.5), "on the trench round the target");
    // the clearing party (another squad, men 30, 31) at x = 415 and 440: fire lands 35 m ahead of
    // its front, on the trench line, never on the stretch being cleared
    let p = area_aim(&[(30, 415.0), (31, 440.0)]).expect("keeps firing ahead of the party");
    assert!((p.x - 475.0).abs() < 1.0 && (p.y - 500.0).abs() < 0.5, "{p:?}");
    // the fire rolls on with the party
    let p = area_aim(&[(30, 520.0), (31, 545.0)]).expect("keeps firing ahead of the party");
    assert!((p.x - 580.0).abs() < 1.0, "{p:?}");
    // the party at the far end of the trench: nothing left to fire on along it
    assert_eq!(area_aim(&[(30, 680.0), (31, 690.0)]), None);
}

// ---------------------------------------------------------------------------------------------
// Fighting from a dug position

/// A man in a foxhole under fire with an enemy in sight: he crouches in it (never lies down),
/// stays in it, and stands up to fire; he never fires from the crouch over the parapet.
#[test]
fn a_man_in_a_foxhole_crouches_under_fire_and_stands_to_fire_never_prone() {
    let mut fx = Fx::new();
    let hole = V2::new(500.0, 300.0);
    fx.map.excavations.push(rb_core::terrain::Excavation::foxhole(hole, 0.0));
    let mut c = controller_for(Billet::Rifleman, us());
    let billet = squad_billet(Billet::Rifleman, false);
    let mut me = me_at(12, hole, Some(WeaponClass::Rifle));
    me.posture = Posture::Standing;
    let mut fired_standing = 0;
    let mut crouched = false;
    for i in 0..60 {
        let t = 10.0 + 0.5 * i as f64;
        let mut belief = Belief::default();
        belief.contacts.push(enemy(7, V2::new(500.0, 450.0), t, true, true));
        belief.friends.push(friend(10, V2::new(510.0, 300.0), t, FriendStatus::Ok));
        belief.under_fire_at = Some(t);
        let percepts = [Percept::NearMiss { miss_m: 2.0, from_bearing: Some(std::f64::consts::FRAC_PI_2), supersonic: true }];
        let acts = fx.step(c.as_mut(), t, &me, &percepts, &[], &belief, &billet);
        assert!(!acts.contains(&Act::Posture(Posture::Prone)), "went prone in his hole: {acts:?}");
        assert!(moves(&acts).is_empty(), "left his hole: {acts:?}");
        if acts.iter().any(|a| matches!(a, Act::Fire { .. })) {
            assert_eq!(me.posture, Posture::Standing, "fired from the crouch: {acts:?}");
            fired_standing += 1;
        }
        // apply the posture the controller asks for (the kernel's job)
        for a in &acts {
            if let Act::Posture(p) = a {
                crouched |= *p == Posture::Kneeling;
                me.posture = *p;
            }
            if let Act::Aim(at) = a { me.aiming = Some(*at); me.aim_since = Some(t); }
            if let Act::Fire { .. } = a { me.loaded = me.loaded.saturating_sub(1).max(1); }
        }
    }
    assert!(crouched, "never crouched under fire");
    assert!(fired_standing > 0, "never fired");
}

/// Same man in a trench: when the clearing drill or a "get down" would put him flat, he crouches.
#[test]
fn a_man_in_a_trench_never_goes_prone() {
    let fx = trench_fx();
    let mut c = controller_for(Billet::Rifleman, us());
    let billet = squad_billet(Billet::Rifleman, false);
    let mut me = me_at(12, V2::new(450.0, 500.0), Some(WeaponClass::Rifle));
    me.posture = Posture::Standing;
    for i in 0..20 {
        let t = 10.0 + 0.5 * i as f64;
        let mut belief = Belief::default();
        belief.friends.push(friend(10, V2::new(460.0, 500.0), t, FriendStatus::Ok));
        belief.under_fire_at = Some(t);
        let percepts = [Percept::NearMiss { miss_m: 1.0, from_bearing: Some(-std::f64::consts::FRAC_PI_2), supersonic: true }];
        let acts = fx.step(c.as_mut(), t, &me, &percepts, &[], &belief, &billet);
        assert!(!acts.contains(&Act::Posture(Posture::Prone)), "{acts:?}");
        for a in &acts { if let Act::Posture(p) = a { me.posture = *p; } }
    }
    assert_eq!(me.posture, Posture::Kneeling, "crouched in the trench");
}

fn incoming_shout(acts: &[Act]) -> bool {
    acts.iter().any(|a| matches!(a, Act::Say { content: Content::Command(Command::Incoming { .. }), .. }))
}

/// An enemy grenade seen lying 2 m off in the open: he goes on as he was while he takes it in
/// (the reaction time), then shouts "Grenade!" and drops flat, head away from it.
#[test]
fn enemy_grenade_seen_close_in_the_open_sends_him_flat_after_his_reaction_time() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, us());
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let at = V2::new(502.0, 300.0);
    let mut belief = Belief::default();
    belief.incoming.push(rb_core::belief::IncomingMark { at, landed: true, noticed_at: 10.0, seen_at: 10.0 });
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    assert!(!acts.contains(&Act::Posture(Posture::Prone)) && !incoming_shout(&acts), "not yet: {acts:?}");
    // the slowest green reaction is 2.5 s (us.toml); trained men are quicker
    let acts = fx.step(c.as_mut(), 12.6, &me, &[], &[], &belief, &billet);
    assert!(acts.contains(&Act::Posture(Posture::Prone)), "{acts:?}");
    assert!(incoming_shout(&acts), "{acts:?}");
    let away = acts.iter().find_map(|a| if let Act::Face(b) = a { Some(*b) } else { None });
    assert!(away.is_some_and(|b| rb_core::geom::angle_diff(b, std::f64::consts::PI).abs() < 0.2), "head away from the grenade: {acts:?}");
}

/// A grenade in his trench bay: he runs along the trench round the traverse when that is close,
/// else lies flat on the floor (not the usual crouch of a man in a trench).
#[test]
fn enemy_grenade_in_the_bay_he_gets_round_the_traverse_or_lies_flat() {
    let mut fx = Fx::new();
    // a bay along y = 500 from x 400 to 420, the next bay turning north at x = 420
    fx.map.excavations.push(rb_core::terrain::Excavation::trench(vec![V2::new(400.0, 500.0), V2::new(420.0, 500.0), V2::new(423.0, 504.0), V2::new(440.0, 504.0)]));
    let billet = squad_billet(Billet::Rifleman, false);
    let react = |c: &mut dyn Controller, me: &SelfView, at: V2| {
        let mut belief = Belief::default();
        belief.incoming.push(rb_core::belief::IncomingMark { at, landed: true, noticed_at: 10.0, seen_at: 10.0 });
        fx.step(c, 10.0, me, &[], &[], &belief, &billet);
        fx.step(c, 13.0, me, &[], &[], &belief, &billet)
    };
    // 2 m from the corner, the grenade 2 m behind him: out round the corner
    let mut me = me_at(12, V2::new(418.0, 500.0), Some(WeaponClass::Rifle));
    me.posture = Posture::Kneeling;
    let mut c = controller_for(Billet::Rifleman, us());
    let acts = react(c.as_mut(), &me, V2::new(416.0, 500.0));
    assert!(moves(&acts).iter().any(|(to, p)| *p == Pace::Rush && to.x > 419.0), "{acts:?}");
    // in the middle of the bay, 10 m from either end: flat where he is
    me.pos = V2::new(410.0, 500.0);
    let mut c = controller_for(Billet::Rifleman, us());
    let acts = react(c.as_mut(), &me, V2::new(411.5, 500.0));
    assert!(acts.contains(&Act::Posture(Posture::Prone)) && moves(&acts).is_empty(), "{acts:?}");
}

// ---------------------------------------------------------------------------------------------
// An order in execution passes with the command (docs/31 §9.1)

#[test]
fn successor_takes_up_the_order_he_heard_given_to_his_fallen_leader() {
    // the rule is behind a switch, off by default (docs/31 §10.7); on for its own tests
    crate::util::I5_PLAN_PASSES.set(1.0);
    // The assistant squad leader overhears the platoon leader's order to his squad leader; when
    // he comes to lead the squad he holds it as his own. Without having heard it he holds none.
    let fx = Fx::new();
    let me = me_at(11, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let run = |hear: bool| {
        let mut c = controller_for(Billet::AsstSquadLeader, us());
        let mut billet = squad_billet(Billet::AsstSquadLeader, false);
        let mut belief = Belief::default();
        belief.friends.push(friend(10, V2::new(505.0, 300.0), 1.0, FriendStatus::Ok));
        let mut o = heard(80, 1, 1.0, Content::Order(order(42, 1, Task::Assault { obj: V2::new(500.0, 600.0) }, Trigger::Now)));
        o.msg.to = Addressee::Person(PersonId(10));
        fx.step(c.as_mut(), 1.0, &me, &[], if hear { std::slice::from_ref(&o) } else { &[] }, &belief, &billet);
        assert_eq!(c.active_order(), None, "not his while his leader leads");
        billet.is_leader = true;
        billet.unit_leader = Some(PersonId(11));
        belief.friends[0].status = FriendStatus::Down;
        fx.step(c.as_mut(), 5.0, &me, &[], &[], &belief, &billet);
        c.active_order()
    };
    assert_eq!(run(true), Some(42));
    assert_eq!(run(false), None);
}

/// Company HQ (unit 0): commander 1, second-in-command 2; platoons 1 and 2 (leaders 10, 30).
fn company_billet(me: Billet, leader: bool) -> BilletView {
    let mut b = platoon_billet();
    b.echelon = Echelon::Company;
    b.role = me;
    b.is_leader = leader;
    b.unit_leader = Some(PersonId(if leader { 2 } else { 1 }));
    b.subordinates = vec![(UnitId(1), Some(PersonId(10))), (UnitId(2), Some(PersonId(30)))];
    b.subordinate_roles = vec![(UnitId(1), us_squad_billets()), (UnitId(2), us_squad_billets())];
    b
}

#[test]
fn overheard_move_orders_only_pass_from_a_predecessor() {
    // the rule is behind a switch, off by default (docs/31 §10.7); on for its own tests
    crate::util::I5_PLAN_PASSES.set(1.0);
    let fx = Fx::new();
    let me = me_at(2, V2::new(500.0, 205.0), None);
    let billet = company_billet(Billet::PlatoonSergeant, true);
    let mut belief = Belief::default();
    let mut individual = crate::individual::Individual::new(Billet::PlatoonSergeant, us());
    let mut movement = order(42, 1, Task::Move {
        to: V2::new(500.0, 600.0), formation: Formation::Column, pace: Pace::Walk,
    }, Trigger::Now);
    let holds_plan = |individual: &crate::individual::Individual, belief: &Belief, billet: &BilletView| {
        crate::company::holds_plan(&Observation {
            t: 1.0, me: &me, percepts: &[], inbox: &[], belief, billet, map: &fx.map,
            seed: 1, wind: fx.wind, vehicle: None,
        }, individual)
    };

    movement.issuer = PersonId(10);
    individual.noted = vec![movement.clone()];
    assert!(!holds_plan(&individual, &belief, &billet), "a subordinate's relay does not create a plan");

    movement.issuer = me.id;
    individual.noted = vec![movement.clone()];
    assert!(!holds_plan(&individual, &belief, &billet), "a leader cannot be his own predecessor");

    movement.issuer = PersonId(1);
    individual.noted = vec![movement.clone()];
    let mut original = billet.clone();
    original.unit_members.swap(0, 1);
    assert!(!holds_plan(&individual, &belief, &original), "the original leader does not inherit a plan");
    assert!(holds_plan(&individual, &belief, &billet), "a successor can inherit a predecessor's order");

    belief.orders.push(movement);
    assert!(holds_plan(&individual, &belief, &original), "a directly held plan remains eligible");
}

#[test]
fn second_in_command_goes_on_with_the_company_plan_from_the_rally() {
    // the rule is behind a switch, off by default (docs/31 §10.7); on for its own tests
    crate::util::I5_PLAN_PASSES.set(1.0);
    // He heard the commander send both platoons in (t = 10) and call them back to the rally
    // (t = 200). The commander falls; he takes over at 300: he gives no order again at once
    // (they were given), reorganises at the rally point, and renews the attack (the company's
    // second of its three) once the reorganising time is up: he does not "await orders".
    let fx = Fx::new();
    let obj = V2::new(500.0, 800.0);
    let rally = V2::new(500.0, 200.0);
    let mut c = explaining_controller_for(Billet::PlatoonSergeant, us());
    let me = me_at(2, V2::new(505.0, 205.0), Some(WeaponClass::Rifle));
    let mut belief = Belief::default();
    for (who, x) in [(10u32, 490.0), (30, 520.0), (1, 500.0)] {
        belief.friends.push(friend(who, V2::new(x, 210.0), 0.0, FriendStatus::Ok));
    }
    // the men of the platoons he sees at the rally (his losses seen: the commander, 1 of 23)
    for k in 0..20u32 {
        belief.friends.push(friend(11 + k, V2::new(480.0 + 3.0 * k as f64, 215.0), 0.0, FriendStatus::Ok));
    }
    let say = |id: u64, t: f64, to: u32, leader: u32, task: Task| {
        let mut o = order(id, to, task, Trigger::Now);
        o.issued_at = t - 1.0;
        let mut r = heard(id, 1, t, Content::Order(o));
        r.msg.to = Addressee::Person(PersonId(leader));
        r
    };
    let billet = company_billet(Billet::PlatoonSergeant, false);
    let heard_all = [
        say(501, 10.0, 1, 10, Task::Assault { obj }),
        say(502, 10.0, 2, 30, Task::Assault { obj: obj + V2::new(80.0, 0.0) }),
        say(503, 200.0, 1, 10, Task::Rally { at: rally }),
        say(504, 201.0, 2, 30, Task::Rally { at: rally }),
    ];
    for r in &heard_all {
        fx.step(c.as_mut(), r.at, &me, &[], std::slice::from_ref(r), &belief, &billet);
    }
    let billet = company_billet(Billet::PlatoonSergeant, true);
    belief.friends[2].status = FriendStatus::Down;
    let mut orders: Vec<(f64, Task)> = vec![];
    let mut t = 300.0;
    while t < 900.0 {
        for f in belief.friends.iter_mut() {
            f.at = t;
        }
        for a in fx.step(c.as_mut(), t, &me, &[], &[], &belief, &billet) {
            if let Act::Say { content: Content::Order(o), .. } = a {
                orders.push((t, o.task));
            }
        }
        assert_ne!(c.reason(), "platoon leader: awaiting orders", "t = {t}");
        t += 1.0;
    }
    let first = orders.first().expect("he renews the attack");
    assert!(first.0 >= 500.0, "not before the reorganising time from the rally at 200 s: {orders:?}");
    assert!(orders.iter().all(|(_, task)| matches!(task, Task::Assault { .. })), "{orders:?}");
    assert!(orders.iter().any(|(_, task)| *task == Task::Assault { obj }), "{orders:?}");
}

// ---------------------------------------------------------------------------------------------
// After a check: fire superiority won over the one position holding the section (docs/31 §9.2)

#[test]
fn checked_squad_goes_on_at_the_position_it_has_silenced() {
    let fx = Fx::new();
    let obj = V2::new(500.0, 700.0);
    let holder = V2::new(500.0, 420.0);
    let run = |silent_s: f64| {
        let mut c = crate::Soldier::new(Billet::SquadLeader, us());
        let me = me_at(10, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
        let billet = squad_billet(Billet::SquadLeader, true);
        let mut belief = Belief::default();
        belief.orders.push(order(5, 1, Task::Assault { obj }, Trigger::Now));
        for who in 11..22 {
            belief.friends.push(friend(who, V2::new(480.0 + 4.0 * (who - 11) as f64, 295.0), 0.0, FriendStatus::Ok));
        }
        fx.step(&mut c, 1.0, &me, &[], &[], &belief, &billet);
        c.squad.phase = crate::squad::Phase::Checked;
        c.squad.checked_at = Some(2.0);
        let mut said = vec![];
        let mut t = 100.0;
        while t < 130.0 {
            for f in belief.friends.iter_mut() {
                f.at = t;
            }
            belief.under_fire_at = Some(t - 5.0); // far fire still comes in (fire_recent)
            let mut e = enemy(7, holder, t, true, false);
            e.last_fired = t - silent_s;
            belief.contacts = vec![e];
            for a in fx.step(&mut c, t, &me, &[], &[], &belief, &billet) {
                if let Act::Say { content: Content::Order(o), to, .. } = a {
                    said.push((o.task, to));
                }
            }
            t += 1.0;
        }
        said
    };
    let gone = run(45.0);
    assert!(gone.iter().any(|(task, to)| *task == Task::Assault { obj: holder } && *to == Addressee::Unit(UnitId(1))), "{gone:?}");
    let firing = run(5.0);
    assert!(!firing.iter().any(|(task, _)| *task == Task::Assault { obj: holder }), "the position still fires: {firing:?}");
}

// ---------------------------------------------------------------------------------------------
// A post gives itself up as a body (docs/31 §9.4)

#[test]
fn post_leader_gives_the_post_up_and_his_men_follow_the_word() {
    let fx = Fx::new();
    let defend = order(5, 1, Task::Defend { pos: V2::new(500.0, 300.0), facing: std::f64::consts::FRAC_PI_2 }, Trigger::Now);
    let run = |enemy_m: f64, hit: usize| {
        let mut c = controller_for(Billet::SquadLeader, us());
        let mut me = me_at(10, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
        me.posture = Posture::Prone;
        let billet = squad_billet(Billet::SquadLeader, true);
        let mut belief = Belief::default();
        belief.orders.push(defend.clone());
        for (k, who) in (11..22).enumerate() {
            let st = if k < hit { FriendStatus::Down } else { FriendStatus::Ok };
            belief.friends.push(friend(who, V2::new(490.0 + 2.0 * k as f64, 300.0), 10.0, st));
        }
        belief.contacts.push(enemy(7, V2::new(500.0, 300.0 + enemy_m), 10.0, true, true));
        let a1 = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
        let a2 = fx.step(c.as_mut(), 10.5, &me, &[], &[], &belief, &billet);
        let word = a1.iter().any(|a| matches!(a, Act::Say { content: Content::Order(o), .. } if o.task == Task::Word { word: "surrender" }));
        (word, a2.contains(&Act::Surrender))
    };
    assert_eq!(run(20.0, 6), (true, true), "enemy on the post, half of it hit, no way back");
    assert_eq!(run(80.0, 6), (false, false), "the enemy is not on the post");
    assert_eq!(run(20.0, 1), (false, false), "the post can still fight");
    // a man of the post who hears the word gives himself up (no way along a work)
    let mut c = controller_for(Billet::Rifleman, us());
    let me = me_at(12, V2::new(495.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.orders.push(defend);
    let mut w = order(6, 1, Task::Word { word: "surrender" }, Trigger::Now);
    w.issuer = PersonId(10);
    belief.orders.push(w);
    belief.contacts.push(enemy(7, V2::new(500.0, 340.0), 10.0, true, true));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    assert!(acts.contains(&Act::Surrender), "{acts:?}");
}

/// Giving up whatever the order (docs/65 §65.18.3): an attacker in the open whose nerve has
/// gone, with an enemy he sees within grenade range, gives himself up; not with the enemy at
/// 30 m, and not while steady.
#[test]
fn shaken_man_in_the_open_gives_up_to_an_enemy_on_him_whatever_his_order() {
    let fx = Fx::new();
    let run = |enemy_m: f64, nerve: NerveState| {
        let mut c = controller_for(Billet::Rifleman, us());
        let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
        me.nerve = nerve;
        me.posture = Posture::Prone;
        let billet = squad_billet(Billet::Rifleman, false);
        let mut belief = Belief::default();
        belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 600.0) }, Trigger::Now));
        belief.contacts.push(enemy(7, V2::new(500.0, 300.0 + enemy_m), 10.0, true, true));
        fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet).contains(&Act::Surrender)
    };
    assert!(run(6.0, NerveState::Broken), "routed, enemy on him in the open");
    assert!(run(6.0, NerveState::Shaken), "shaken, enemy on him in the open");
    assert!(!run(30.0, NerveState::Broken), "the enemy is not on him");
    assert!(!run(6.0, NerveState::Steady), "steady: he fights");
}

/// Launchers against works (docs/31 §10.5): a rifleman with a slung shoulder launcher, under
/// fire from an enemy he sees firing out of a trench 120 m off, takes the launcher up, aims and
/// fires it at him; not at a man in the open, not with enemy armour about, not within 15 m, and
/// he puts the spent launcher away for his rifle.
#[test]
fn launcher_is_fired_at_the_work_holding_him() {
    let fx = trench_fx();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut me = me_at(12, V2::new(500.0, 380.0), Some(WeaponClass::Rifle));
    me.second = Some(WeaponClass::AntiTank);
    me.second_rounds = 1;
    me.second_range_m = 200.0;
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 500.0) }, Trigger::Now));
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), 10.0, true, true));
    belief.under_fire_at = Some(9.0);
    let run = |ind: &mut Individual, me: &SelfView, belief: &Belief, t: f64| {
        let obs = Observation { t, me, percepts: &[], inbox: &[], belief, billet: &billet, map: &fx.map, seed: 1, wind: fx.wind, vehicle: None };
        let sit = ind.assess(&obs);
        ind.launcher_on_work(&obs, &sit, 2.0)
    };
    let mut ind = Individual::new(Billet::Rifleman, us());
    let (acts, _) = run(&mut ind, &me, &belief, 10.0).expect("takes the launcher up");
    assert_eq!(acts, vec![Act::SwitchWeapon]);
    // launcher in hand: aim, then fire after the aim time
    me.weapon = Some(WeaponClass::AntiTank);
    me.second = Some(WeaponClass::Rifle);
    me.loaded = 1;
    me.spare = 0;
    me.weapon_range_m = 200.0;
    me.second_range_m = 300.0;
    let (acts, _) = run(&mut ind, &me, &belief, 10.5).expect("aims");
    assert!(acts.contains(&Act::Aim(AimPoint::Contact(ContactKey(7)))), "{acts:?}");
    me.aiming = Some(AimPoint::Contact(ContactKey(7)));
    let (acts, _) = run(&mut ind, &me, &belief, 13.0).expect("fires");
    assert!(acts.contains(&Act::Fire { at: AimPoint::Contact(ContactKey(7)), rounds: 1 }), "{acts:?}");
    // spent: the rifle back in hand
    me.loaded = 0;
    let (acts, _) = run(&mut ind, &me, &belief, 14.0).expect("puts it away");
    assert_eq!(acts, vec![Act::SwitchWeapon]);
    // an enemy in the open, or one within 15 m, is not a work target
    let mut me2 = me_at(12, V2::new(500.0, 380.0), Some(WeaponClass::Rifle));
    me2.second = Some(WeaponClass::AntiTank);
    me2.second_rounds = 1;
    me2.second_range_m = 200.0;
    let mut open = belief.clone();
    open.contacts = vec![enemy(8, V2::new(500.0, 450.0), 10.0, true, true)];
    assert!(run(&mut Individual::new(Billet::Rifleman, us()), &me2, &open, 10.0).is_none());
    let mut close = belief.clone();
    me2.pos = V2::new(500.0, 490.0);
    close.contacts = vec![enemy(9, V2::new(505.0, 500.0), 10.0, true, true)];
    assert!(run(&mut Individual::new(Billet::Rifleman, us()), &me2, &close, 10.0).is_none());
}

/// The attack renewed after a hold (docs/31 §12.2, `I8_RENEW`): the second-in-command took over
/// a company holding at its rally point after its repulses (he heard both platoons ordered to
/// hold, t = 200). Nothing fires from the objective: once the reorganising time is up he sends
/// both platoons in again; with the switch off he holds to the end.
#[test]
fn a_company_holding_renews_the_attack_when_the_fire_on_its_front_has_died() {
    crate::util::I5_PLAN_PASSES.set(1.0);
    let fx = Fx::new();
    let obj = V2::new(500.0, 800.0);
    let rally = V2::new(500.0, 200.0);
    let run = |renew: bool| {
        crate::util::I8_RENEW.set(if renew { 1.0 } else { 0.0 });
        let mut c = explaining_controller_for(Billet::PlatoonSergeant, us());
        let me = me_at(2, V2::new(505.0, 205.0), Some(WeaponClass::Rifle));
        let mut belief = Belief::default();
        for (who, x) in [(10u32, 490.0), (30, 520.0), (1, 500.0)] {
            belief.friends.push(friend(who, V2::new(x, 210.0), 0.0, FriendStatus::Ok));
        }
        for k in 0..20u32 {
            belief.friends.push(friend(11 + k, V2::new(480.0 + 3.0 * k as f64, 215.0), 0.0, FriendStatus::Ok));
        }
        let say = |id: u64, t: f64, to: u32, leader: u32, task: Task| {
            let mut o = order(id, to, task, Trigger::Now);
            o.issued_at = t - 1.0;
            let mut r = heard(id, 1, t, Content::Order(o));
            r.msg.to = Addressee::Person(PersonId(leader));
            r
        };
        let billet = company_billet(Billet::PlatoonSergeant, false);
        let facing = std::f64::consts::FRAC_PI_2;
        let heard_all = [
            say(501, 10.0, 1, 10, Task::Assault { obj }),
            say(502, 10.0, 2, 30, Task::Assault { obj: obj + V2::new(80.0, 0.0) }),
            say(503, 200.0, 1, 10, Task::Defend { pos: rally, facing }),
            say(504, 201.0, 2, 30, Task::Defend { pos: rally, facing }),
        ];
        for r in &heard_all {
            fx.step(c.as_mut(), r.at, &me, &[], std::slice::from_ref(r), &belief, &billet);
        }
        let billet = company_billet(Billet::PlatoonSergeant, true);
        belief.friends[2].status = FriendStatus::Down;
        let mut orders: Vec<(f64, Task)> = vec![];
        let mut t = 300.0;
        while t < 1200.0 {
            for f in belief.friends.iter_mut() {
                f.at = t;
            }
            for a in fx.step(c.as_mut(), t, &me, &[], &[], &belief, &billet) {
                if let Act::Say { content: Content::Order(o), .. } = a {
                    orders.push((t, o.task));
                }
            }
            t += 1.0;
        }
        orders
    };
    let renewed = run(true);
    let held = run(false);
    crate::util::I8_RENEW.set(0.0);
    let first = renewed.first().expect("he renews the attack");
    assert!(first.0 >= 300.0 + 600.0, "not before the reorganising time from the hold: {renewed:?}");
    assert!(renewed.iter().any(|(_, task)| *task == Task::Assault { obj }), "{renewed:?}");
    assert!(held.is_empty(), "off: he holds: {held:?}");
}
