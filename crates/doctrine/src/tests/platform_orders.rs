use super::*;
use rb_core::control::{GunView, MountView, VehicleView};
use rb_core::platform::{GunMode, PlatformClass, PlatformId, RoundKind, RoundTypeId, SlotRole};

struct Drill {
    fx: Fx,
    me: SelfView,
    billet: BilletView,
    vehicle: VehicleView,
    belief: Belief,
    soldier: Soldier,
}

impl Drill {
    fn new(towed: bool) -> Self {
        let pos = V2::new(300.0, 400.0);
        let gun = towed.then_some(GunView {
            mode: GunMode::Limbered, dug_in: false, shifting: false, pushing: false, servers: 4,
            crew_full: 4, min_men: 2, arc_half: 0.5, post: pos, at_post: true, open_fire_m: 500.0,
            effective_m: 1000.0, last_fired: -1e9, min_m: 0.0, guiding: false, operator_sees: None,
        });
        let mount = MountView {
            name: "gun", gun: true, turret: !towed, operator: 0, operator_able: true, loaded: Some(RoundTypeId(0)),
            stowed: vec![(RoundTypeId(0), RoundKind::He, 5)], belt: 0, ready: true, arc: None, head_out: false,
            usable: true, elev: None, muzzle_h: 1.5,
        };
        let vehicle = VehicleView {
            platform: PlatformId(0), type_name: "test", class: if towed { PlatformClass::Gun } else { PlatformClass::Tank },
            slot: 0, role: SlotRole::Commander, pos, heading: 0.0, turret_bearing: 0.0, speed: 0.0, moving_to: None,
            hatch_open: false, has_hatch: false, can_move: true, gun_ok: true, burning: false, knocked_out: false,
            crew: vec![(SlotRole::Commander, true)], mounts: vec![mount], coarse: false, length_m: 5.0, width_m: 2.5,
            hit_at: None, perforated_at: None, turretless: towed, reversing: false, foes: vec![], gun,
        };
        Self { fx: Fx::new(), me: me_at(10, pos, None), billet: squad_billet(Billet::Commander, true), vehicle,
            belief: Belief::default(), soldier: Soldier::new(Billet::Commander, us()) }
    }

    fn step(&mut self, t: f64, inbox: &[Receipt]) -> Vec<Act> {
        self.soldier.step(&Observation { t, me: &self.me, percepts: &[], inbox, belief: &self.belief,
            billet: &self.billet, map: &self.fx.map, seed: 1, wind: self.fx.wind, vehicle: Some(&self.vehicle) })
    }
}

fn drives(acts: &[Act], point: V2) -> bool {
    acts.iter().any(|a| matches!(a, Act::Drive { to: Some(p), .. } if *p == point))
}

#[test]
fn a_future_fire_position_and_target_cannot_direct_a_tank() {
    let mut d = Drill::new(false);
    let pos = V2::new(450.0, 400.0);
    let target = V2::new(690.0, 410.0);
    d.belief.orders.push(order(1, 1, Task::SupportByFire { pos, target }, Trigger::AtTime(10.0)));
    let before = d.step(9.5, &[]);
    assert!(!before.iter().any(|a| matches!(a, Act::Drive { .. } | Act::Traverse(_) | Act::FireMount { .. })), "{before:?}");
    assert_eq!(d.soldier.active_order(), None);
    let due = d.step(10.0, &[]);
    assert!(drives(&due, pos), "{due:?}");
    assert!(due.iter().any(|a| matches!(a, Act::FireMount { at: AimPoint::Area(p), .. } if *p == target)), "{due:?}");
    assert_eq!(d.soldier.active_order(), Some(1));
}

#[test]
fn a_limbered_gun_waits_for_the_observed_phase_line_before_moving() {
    let mut d = Drill::new(true);
    let pos = V2::new(600.0, 400.0);
    let line = Trigger::OnLine { unit: UnitId(1), a: V2::new(420.0, 500.0), b: V2::new(420.0, 300.0) };
    d.belief.orders.push(order(1, 1, Task::Defend { pos, facing: 0.0 }, line));
    let before = d.step(1.0, &[]);
    assert!(!before.iter().any(|a| matches!(a, Act::Drive { .. } | Act::Emplace(_))), "{before:?}");
    d.belief.friends.push(friend(11, V2::new(430.0, 400.0), 2.0, FriendStatus::Ok));
    assert!(drives(&d.step(2.0, &[]), pos));
    assert_eq!(d.soldier.active_order(), Some(1));
    assert!(Drill::new(true).step(1.0, &[]).contains(&Act::Emplace(true)), "an unassigned gun still comes into action");
}

#[test]
fn a_code_releases_only_the_held_platform_order_that_the_man_heard_it_for() {
    for towed in [false, true] {
        let mut d = Drill::new(towed);
        let pos = V2::new(460.0, 400.0);
        d.belief.orders.push(order(1, 1, Task::Defend { pos, facing: 0.0 }, Trigger::OnCode(2)));
        let mut signal = heard(1, 1, 3.0, Content::Code(2));
        signal.msg.channel = Channel::Whistle;
        let mut stray = signal.clone();
        stray.msg.sender = PersonId(30);
        stray.msg.to = Addressee::Unit(UnitId(4));
        let mut enemy = signal.clone();
        enemy.msg.sender_side = Side(1);
        let mut wrong = signal.clone();
        wrong.understood = Content::Code(3);
        assert!(!drives(&d.step(3.0, &[stray, enemy, wrong]), pos));
        assert_eq!(d.soldier.active_order(), None);
        signal.at = 4.0;
        assert!(drives(&d.step(4.0, &[signal]), pos));
        assert!(drives(&d.step(5.0, &[]), pos));
        assert_eq!(d.soldier.active_order(), Some(1));
        let next = V2::new(470.0, 465.0);
        let mut replacement = order(2, 1, Task::Defend { pos: next, facing: 0.0 }, Trigger::OnCode(2));
        replacement.issued_at = 6.0;
        d.belief.orders = vec![replacement];
        let mut late = heard(2, 1, 6.5, Content::Code(2));
        late.msg.channel = Channel::Whistle; // sent at 5.5, before the new order was issued
        assert!(!drives(&d.step(6.5, &[late]), next));
        assert_eq!(d.soldier.active_order(), None);
        let mut release = heard(3, 1, 8.0, Content::Code(2));
        release.msg.channel = Channel::Whistle;
        assert!(drives(&d.step(8.0, &[release]), next));
        assert_eq!(d.soldier.active_order(), Some(2));
    }
}

#[test]
fn a_successor_can_use_only_a_signal_he_received_himself() {
    let pos = V2::new(590.0, 400.0);
    for heard_it in [false, true] {
        let mut d = Drill::new(false);
        d.vehicle.crew = vec![(SlotRole::Commander, true), (SlotRole::Gunner, true)];
        d.vehicle.role = SlotRole::Gunner;
        d.vehicle.slot = 1;
        d.billet.is_leader = false;
        d.belief.orders.push(order(1, 1, Task::Defend { pos, facing: 0.0 }, Trigger::OnCode(2)));
        let mut signal = heard(1, 1, 3.0, Content::Code(2));
        signal.msg.channel = Channel::Whistle;
        let receipts = if heard_it { std::slice::from_ref(&signal) } else { &[] };
        assert!(!drives(&d.step(3.0, receipts), pos));
        assert_eq!(d.soldier.active_order(), None);
        d.vehicle.crew[0].1 = false;
        d.billet.is_leader = true;
        assert_eq!(drives(&d.step(4.0, &[]), pos), heard_it);
        assert_eq!(d.soldier.active_order(), heard_it.then_some(1));
    }
}

#[test]
fn a_tank_keeps_the_current_order_until_the_signal_and_ignores_repeats() {
    let mut d = Drill::new(false);
    let pos = V2::new(400.0, 410.0);
    d.belief.orders.push(order(1, 1, Task::Withdraw { to: pos }, Trigger::OnCode(2)));
    let mut hold = order(2, 1, Task::Halt, Trigger::Now);
    hold.issued_at = 1.0;
    d.belief.orders.push(hold);
    assert!(!drives(&d.step(2.0, &[]), pos));
    assert_eq!(d.soldier.active_order(), Some(2));
    let mut signal = heard(3, 1, 4.0, Content::Code(2));
    signal.msg.channel = Channel::Whistle;
    assert!(drives(&d.step(4.0, &[signal.clone()]), pos));
    assert_eq!(d.soldier.active_order(), Some(1));
    d.belief.orders.push(order(3, 1, Task::Halt, Trigger::AtTime(5.0)));
    signal.at = 6.0;
    assert!(!drives(&d.step(6.0, &[signal]), pos));
    assert_eq!(d.soldier.active_order(), Some(3));
}
