use rb_core::belief::{Belief, Contact, ContactKey, FriendMark, FriendStatus};
use rb_core::body::{Capacities, Consciousness};
use rb_core::c2::{Addressee, Channel, Command, Content, Message, Order, Reception, Received, SignalPlan, Task, Trigger};
use rb_core::control::{Act, AimPoint, BilletView, Controller, Observation, SelfView};
use rb_core::data::WeaponClass;
use rb_core::org::{Billet, Echelon, Formation};
use rb_core::person::{Busy, NerveState, Pace, Posture};
use rb_core::ports::Percept;
use rb_core::terrain::{Material, Terrain, Wall};
use rb_core::{MsgId, PersonId, Side, UnitId, V2};

use crate::*;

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
        fatigue: 0.0,
        weapon,
        loaded: 8,
        spare: 80,
        capacity: 8,
        stoppage: false,
        grenades: 2,
        busy: Busy::Free,
        aiming: None,
        carrying_message: false,
        carry_to: None,
    }
}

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
        signals: SignalPlan { whistle: vec![(1, Command::OpenFire), (2, Command::Advance), (3, Command::ShiftFire)] },
        messengers: vec![],
        proficiency: 0.7,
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
        signals: SignalPlan { whistle: vec![(1, Command::OpenFire), (2, Command::Advance), (3, Command::ShiftFire)] },
        messengers: vec![PersonId(4), PersonId(5)],
        proficiency: 0.7,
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
    }
}

fn friend(who: u32, pos: V2, t: f64, status: FriendStatus) -> FriendMark { FriendMark { who: PersonId(who), pos, at: t, status } }

fn order(id: u64, to: u32, task: Task, trigger: Trigger) -> Order {
    Order { id, issuer: PersonId(1), to: UnitId(to), task, trigger, fire_at_will: true, issued_at: 0.0 }
}

fn heard(id: u64, sender: u32, t: f64, content: Content) -> Received {
    let msg = Message {
        id: MsgId(id),
        sender: PersonId(sender),
        sender_side: Side(0),
        channel: Channel::Voice { shout: true },
        to: Addressee::Unit(UnitId(1)),
        content: content.clone(),
        emitted_at: t - 1.0,
        origin: V2::ZERO,
        duration_s: 1.0,
    };
    Received { msg, at: t, quality: Reception::Clear, understood: content }
}

struct Fx {
    map: Terrain,
}
impl Fx {
    fn new() -> Fx { Fx { map: Terrain::flat(1000.0, 1000.0, 2.0) } }
    #[allow(clippy::too_many_arguments)]
    fn step(&self, c: &mut dyn Controller, t: f64, me: &SelfView, percepts: &[Percept], inbox: &[Received], belief: &Belief, billet: &BilletView) -> Vec<Act> {
        let obs = Observation { t, me, percepts, inbox, belief, billet, map: &self.map };
        c.step(&obs)
    }
}

fn moves(acts: &[Act]) -> Vec<(V2, Pace)> {
    acts.iter().filter_map(|a| if let Act::Move { to, pace } = a { Some((*to, *pace)) } else { None }).collect()
}

#[test]
fn rifleman_under_near_miss_goes_prone_and_returns_fire() {
    let fx = Fx::new();
    let mut c = explaining_controller_for(Billet::Rifleman, Doctrine::Us1944);
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let t = 10.0;
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), t, true, true));
    belief.friends.push(friend(10, V2::new(505.0, 310.0), t, FriendStatus::Ok));
    belief.under_fire_at = Some(t);
    let percepts = [Percept::NearMiss { miss_m: 1.5, from_bearing: Some(std::f64::consts::FRAC_PI_2) }];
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
    let mut c = controller_for(Billet::Rifleman, Doctrine::Us1944);
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), 10.0, true, true));
    belief.under_fire_at = Some(10.0);
    let acts = fx.step(c.as_mut(), 10.0, &me, &[Percept::NearMiss { miss_m: 2.0, from_bearing: None }], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1, "{acts:?}");
    assert_eq!(mv[0].1, Pace::Rush);
    assert!(mv[0].0.y < 306.0 && mv[0].0.dist(me.pos) < 15.0, "cover on the near side of the wall: {:?}", mv[0].0);
}

#[test]
fn pinned_rifleman_does_not_advance() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, Doctrine::Us1944);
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
        let ib: &[Received] = if i == 0 { &inbox } else { &[] };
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
        let mut c = controller_for(Billet::Rifleman, Doctrine::Us1944);
        let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
        me.nerve = nerve;
        let mut all = vec![];
        for i in 0..20 {
            let t = 20.0 + 0.5 * i as f64;
            let ib: &[Received] = if i == 0 { &inbox } else { &[] };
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
fn broken_man_runs_away_from_threat() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, Doctrine::German1944);
    let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    me.nerve = NerveState::Broken;
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 500.0), 10.0, true, true));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1);
    assert_eq!(mv[0].1, Pace::Rush);
    assert!(mv[0].0.y < 300.0 - 30.0);
    assert!(!acts.iter().any(|a| matches!(a, Act::Fire { .. } | Act::Aim(_))));
}

#[test]
fn reload_stoppage_and_bursts() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::AutoRifleman, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 380.0), 10.0, true, true));
    belief.under_fire_at = Some(10.0);
    let mut c = controller_for(Billet::AutoRifleman, Doctrine::Us1944);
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
    let mut c = explaining_controller_for(Billet::Rifleman, Doctrine::Us1944);
    let me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.friends.push(friend(14, V2::new(501.0, 301.0), 10.0, FriendStatus::Wounded));
    belief.friends.push(friend(10, V2::new(520.0, 300.0), 10.0, FriendStatus::Ok));
    let acts = fx.step(c.as_mut(), 10.0, &me, &[Percept::SawFriend { who: PersonId(14), pos: V2::new(501.0, 301.0), down: true }], &[], &belief, &billet);
    assert!(acts.contains(&Act::Treat(PersonId(14))), "{acts:?}");
    assert!(c.reason().contains("aid"), "{}", c.reason());
}

#[test]
fn rifleman_keeps_formation_on_leader() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::Rifleman, Doctrine::Us1944);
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
    let mut c = explaining_controller_for(Billet::SquadLeader, Doctrine::Us1944);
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
        let percepts: Vec<Percept> = if i < 2 { vec![Percept::NearMiss { miss_m: 3.0, from_bearing: Some(std::f64::consts::FRAC_PI_2) }] } else { vec![] };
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
    let mut c = controller_for(Billet::SquadLeader, Doctrine::German1944);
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
fn platoon_leader_assault_orders_three_squads() {
    let fx = Fx::new();
    let mut c = explaining_controller_for(Billet::PlatoonLeader, Doctrine::Us1944);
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
    let mut c = controller_for(Billet::PlatoonLeader, Doctrine::German1944);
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
    let mut c = controller_for(Billet::PlatoonLeader, Doctrine::Us1944);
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
    let mut c = explaining_controller_for(Billet::Messenger, Doctrine::Us1944);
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
    let mut c2 = controller_for(Billet::Messenger, Doctrine::Us1944);
    let acts = fx.step(c2.as_mut(), 1.0, &me2, &[], &[], &belief, &billet);
    let mv = moves(&acts);
    assert_eq!(mv.len(), 1);
    assert!(mv[0].0.dist(V2::new(0.0, -10.0)) < 12.0, "{mv:?}");
}

#[test]
fn whistle_code_triggers_held_assault() {
    let fx = Fx::new();
    let mut c = controller_for(Billet::SquadLeader, Doctrine::Us1944);
    let me = me_at(10, V2::new(500.0, 200.0), Some(WeaponClass::Rifle));
    let billet = squad_billet(Billet::SquadLeader, true);
    let mut belief = Belief::default();
    belief.orders.push(order(5, 1, Task::Assault { obj: V2::new(500.0, 600.0) }, Trigger::OnCode(2)));
    let mut me_busy = me.clone();
    me_busy.busy = Busy::Speaking { until: 100.0 }; // suppress the order briefing in this test
    let acts = fx.step(c.as_mut(), 1.0, &me_busy, &[], &[], &belief, &billet);
    assert!(moves(&acts).is_empty(), "waits for the signal: {acts:?}");
    let mut whistle = heard(77, 1, 2.0, Content::Code(2));
    whistle.msg.channel = Channel::Whistle;
    let acts = fx.step(c.as_mut(), 2.0, &me_busy, &[], &[whistle], &belief, &billet);
    assert!(moves(&acts).iter().any(|m| m.0.y > 200.0), "{acts:?}");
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
        let mut c = controller_for(Billet::MgGunner, Doctrine::German1944);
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
fn german_rifleman_holds_fire_beyond_200m_unless_fired_on() {
    let fx = Fx::new();
    let billet = squad_billet(Billet::Rifleman, false);
    let mut belief = Belief::default();
    belief.contacts.push(enemy(7, V2::new(500.0, 550.0), 10.0, true, false));
    let fires = |era: Doctrine| {
        let mut c = controller_for(Billet::Rifleman, era);
        let mut me = me_at(12, V2::new(500.0, 300.0), Some(WeaponClass::Rifle));
        me.posture = Posture::Prone;
        let acts = fx.step(c.as_mut(), 10.0, &me, &[], &[], &belief, &billet);
        acts.iter().any(|a| matches!(a, Act::Aim(_) | Act::Fire { .. }))
    };
    assert!(fires(Doctrine::Us1944), "US rifleman opens at 250 m");
    assert!(!fires(Doctrine::German1944), "German rifleman lets the MG lead");
}
