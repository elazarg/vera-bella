//! 1944 doctrine parameters (docs/06 §3.5, step 2): the numbers the drills in rb-doctrine read
//! for the US rifle squad and platoon (FM 7-10, 1942/1944; FM 21-100, 1941) and the German
//! Gruppe and Zug (H.Dv. 130/2a). Grade D unless stated. Weapon tables are in `WeaponClass`
//! order: Rifle, Carbine, Smg, Lmg, Gpmg, Pistol, Grenade.
//!
//! (rb-doctrine's tests include this file by path, so it names only rb-core and rb-doctrine.)
use rb_core::org::Billet;
use rb_doctrine::{DoctrineParams, GunnerSlot, LeaderPlace};

/// US rifle squad (FM 7-10, 1944): BAR as the base, semi-automatic riflemen, scouts lead,
/// teams Able (scouts), Baker (BAR, base of fire), Charlie (manoeuvre and assault).
pub fn us() -> DoctrineParams {
    DoctrineParams {
        name: "US 1944",
        // Fire at will: the MG opens at long range, the BAR at 400 m, the riflemen at 300 m.
        open_range_m: [(300.0, 300.0), (200.0, 200.0), (100.0, 100.0), (400.0, 400.0), (500.0, 600.0), (30.0, 30.0), (0.0, 0.0)],
        max_range_m: [500.0, 250.0, 150.0, 600.0, 1000.0, 40.0, 0.0],
        // Sustained aimed rates from the 1944 manuals (M1 semi-automatic faster than the Kar 98k
        // bolt); MG bursts every 2-3 s in sustained fire.
        fire_interval_s: [(2.0, 4.0), (2.0, 4.0), (1.5, 3.0), (2.5, 3.5), (2.0, 2.5), (2.0, 4.0), (8.0, 8.0)],
        // BAR 3-7, MG 5-10, SMG 3-5, single shots otherwise.
        burst: [(1, 1), (1, 1), (3, 5), (3, 7), (5, 10), (1, 1), (1, 1)],
        support_standoff_m: 250.0,
        squad_frontage_m: 70.0,
        base_displace_m: 100.0,
        scouts_lead: true,
        scout_team: true,
        react_range_m: 300.0,
        // Among his squads, just behind the centre of their leaders, where he can see and signal
        // to all of them (FM 7-10, 1944: the platoon leader places himself where he can best
        // control the platoon; grade C).
        leader_place: LeaderPlace::Behind(10.0),
        gunner_slot: vec![(Billet::AutoRifleman, GunnerSlot::Last)],
        // Hand grenades lying down and standing, m (the kernel's limits are ~18 / 33); entry
        // grenades from at most 25 m (the Mk II and the M24 were thrown 30-35 m standing, docs/03
        // row 25; an aimed throw into a 1.2 m cut from behind cover is shorter).
        prone_throw_m: 17.0,
        standing_throw_m: 32.0,
        entry_throw_m: 25.0,
        // docs/04 §6.4 (grade D): latency to start a drill step after its cue, green 3-8 s,
        // trained 1-3 s, veteran 0.5-2 s.
        signal_latency_s: [(3.0, 8.0), (1.0, 3.0), (0.5, 2.0)],
        // docs/04 §6.4 (grade D, after Marshall and Rowland): green men bunch at 0.4-0.6 of the
        // doctrinal interval, trained keep 0.8-1.0, veterans 1.0; midpoints taken.
        interval_kept: [0.5, 0.9, 1.0],
    }
}

/// German Gruppe (H.Dv. 130/2a): fights around the MG; MG-Trupp and Schützentrupp; the MG
/// opens at long range and leads the fire, riflemen protect and feed it.
pub fn german() -> DoctrineParams {
    let us = us();
    let (mut open_range_m, mut fire_interval_s) = (us.open_range_m, us.fire_interval_s);
    open_range_m[0] = (200.0, 200.0); // riflemen hold their fire and let the MG lead
    fire_interval_s[0] = (3.0, 5.0); // Kar 98k bolt action
    DoctrineParams {
        name: "German 1944",
        open_range_m,
        fire_interval_s,
        support_standoff_m: 400.0,
        squad_frontage_m: 60.0,
        base_displace_m: 80.0,
        scouts_lead: false,
        scout_team: false,
        // The Gruppe reacts to what its MG can reach.
        react_range_m: 400.0,
        // At the head of the Zug, 10 m ahead of the leading Gruppenführer (H.Dv. 130/2a: the
        // Zugführer leads from in front; grade C, not checked).
        leader_place: LeaderPlace::AheadOfFront(10.0),
        gunner_slot: vec![(Billet::MgGunner, GunnerSlot::CentrePlus1)],
        ..us
    }
}
