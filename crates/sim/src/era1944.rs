//! 1944 data pack: weapons, organisations, signal plans, doctrine parameters (P5: era is data).
//!
//! Values marked grade A are engineering figures as commonly published for these weapons;
//! they are entered from general references and still need checking against the cited
//! manuals before calibration (framework section 14). Grade D values are estimates.
use rb_core::c2::{Command, SignalPlan};
use rb_core::data::{Catalogue, Grade::*, Param, ThrowableKind, ThrowableType, WeaponClass, WeaponType};
use rb_core::world::SmokeKind;
use rb_core::Side;

pub mod doctrine;

pub fn catalogue() -> Catalogue {
    let w = |name, class, bullet_kg, mv, bc, disp, cap, rpm, intv, reload, mass, auto, bipod, db, zero| WeaponType {
        name, class,
        bullet_kg: Param::new(bullet_kg, "kg", A, "bullet mass, published ammunition data; verify vs TM"),
        muzzle_v: Param::new(mv, "m/s", A, "muzzle velocity, published; verify vs TM / firing table"),
        bc_g1: Param::new(bc, "lb/in2", B, "G1 ballistic coefficient, commonly quoted; verify"),
        dispersion_mrad: Param::new(disp, "mrad", D, "weapon+ammunition dispersion 1 sd, estimate from typical group sizes"),
        capacity: cap,
        cyclic_rpm: Param::new(rpm, "rounds/min", A, "cyclic rate, published"),
        min_interval_s: Param::new(intv, "s", D, "manipulation interval between aimed shots, estimate"),
        reload_s: Param::new(reload, "s", D, "trained reload time, estimate"),
        mass_kg: Param::new(mass, "kg", A, "loaded weapon mass, published"),
        automatic: auto, bipod,
        report_db: Param::new(db, "dB SPL @1m", D, "muzzle report, estimate for full-power rifle cartridges"),
        battle_zero_m: Param::new(zero, "m", D, "battle-sight zero, estimate from period sight settings; verify vs FM 23-5 / H.Dv."),
        tracer_ratio: 0.0,
        stoppage_per_round: Param::new(1.0 / 3000.0, "1/round", D, "stoppage rate of a serviceable weapon with good ammunition, estimate"),
        // One figure for every weapon (a .30-06 ball round is ~27 g, 7.92 mm ~26 g, 9 mm ~12 g,
        // .45 ACP ~21 g): a placeholder until each cartridge is entered from its TM.
        cartridge_kg: Param::new(0.025, "kg", D, "mass per round carried, one estimate for all calibres; verify per cartridge"),
    };
    // Weapons that stopped more often than the default (grade D estimates).
    let stoppage = |wt: WeaponType, rounds_per_stoppage: f64| WeaponType {
        stoppage_per_round: Param::new(1.0 / rounds_per_stoppage, "1/round", D, "stoppage rate, estimate"),
        ..wt
    };
    // Belted MG ammunition carried tracer for observing fire: US .30 belts were commonly linked
    // 4 ball (or AP) : 1 tracer, and German MG belts carried a Leuchtspur round every 3rd-5th
    // round (grade D: period practice as usually described; verify vs FM 23-45 and H.Dv. 73).
    // Rifle and BAR magazines: ball, occasionally a tracer marker, treated as none here.
    let tracer = |wt: WeaponType, r: f64| WeaponType { tracer_ratio: r, ..wt };
    Catalogue { throwables: throwables(), weapons: vec![
        w("M1 rifle", WeaponClass::Rifle, 0.00972, 853.0, 0.39, 0.30, 8, 0.0, 0.35, 3.0, 4.9, false, false, 160.0, 275.0),
        w("M1 carbine", WeaponClass::Carbine, 0.00713, 600.0, 0.17, 0.60, 15, 0.0, 0.30, 3.0, 2.6, false, false, 152.0, 140.0),
        stoppage(w("M1918A2 BAR", WeaponClass::Lmg, 0.00972, 853.0, 0.39, 0.45, 20, 450.0, 0.5, 4.0, 9.0, true, true, 160.0, 275.0), 1500.0),
        w("Kar 98k", WeaponClass::Rifle, 0.0128, 760.0, 0.58, 0.30, 5, 0.0, 1.6, 3.5, 4.1, false, false, 160.0, 100.0),
        stoppage(tracer(w("MG 42", WeaponClass::Gpmg, 0.0128, 755.0, 0.58, 0.60, 50, 1200.0, 0.3, 6.0, 11.6, true, true, 162.0, 200.0), 0.2), 2000.0),
        tracer(w("M1919A4", WeaponClass::Gpmg, 0.00972, 853.0, 0.39, 0.45, 250, 450.0, 0.3, 8.0, 14.0, true, true, 162.0, 275.0), 0.2),
        stoppage(w("MP 40", WeaponClass::Smg, 0.0080, 395.0, 0.15, 1.20, 32, 500.0, 0.25, 3.0, 4.7, true, false, 150.0, 100.0), 1000.0),
        // .45 ACP M1911 ball, 230 gr (14.9 g) at ~280 m/s (TM 9-1215 / TM 9-1904 ammunition data; BC
        // ~0.16 G1 commonly quoted); M1A1 cyclic ~700 rpm, 20- or 30-round box (30 here, the usual
        // airborne load in 1944); ~4.8 kg empty + ~0.7 kg loaded 30-rd magazine (FM 23-40, 1942/1944).
        w("M1A1 Thompson", WeaponClass::Smg, 0.0149, 280.0, 0.16, 1.20, 30, 700.0, 0.25, 3.0, 5.5, true, false, 155.0, 90.0),
    ]}
}

/// Hand grenades and smoke grenades. The US Mk II and the German M24 (Stielhandgranate 24)
/// share every figure here: both were thrown 30-35 m standing (docs/03 row 25), both had a
/// 4-5 s fuse (US Mk II 4-5 s; German M24 4-5 s; grade A/D), both weighed ~0.6 kg.
fn throwables() -> Vec<ThrowableType> {
    let throw_s = Param::new(1.5, "s", D, "time to take, arm and throw a hand grenade, estimate");
    let frag = |name, mass_kg| ThrowableType {
        name, kind: ThrowableKind::Frag,
        mass_kg: Param::new(mass_kg, "kg", A, "grenade mass, published; verify vs TM / H.Dv."),
        throw_s,
        fuse_s: Param::new(3.5, "s", D, "fuse after release (~5 s from arming: 4-5 s fuse, grade A, less ~1.5 s for the throw), estimate"),
        max_range_standing_m: Param::new(33.0, "m", D, "longest throw standing or kneeling, ~0.6 kg grenade (30-35 m, docs/03 row 25)"),
        max_range_prone_m: Param::new(18.0, "m", D, "longest throw lying down, estimate"),
        burst_db: Param::new(165.0, "dB SPL @1m", D, "burst level of a ~50-170 g TNT filling, estimate"),
        // The radius beyond which rb-effects ignores fragment hits: one figure for both.
        danger_radius_m: rb_effects::params::FRAG_RADIUS,
    };
    let smoke = |name, kind, mass_kg| ThrowableType {
        name, kind: ThrowableKind::Smoke(kind),
        mass_kg: Param::new(mass_kg, "kg", D, "smoke grenade mass, estimate; verify vs TM / H.Dv. (not yet in the carried load)"),
        throw_s,
        fuse_s: Param::new(0.0, "s", D, "the smoke source starts where it lands, at release (no delay modelled)"),
        max_range_standing_m: Param::new(30.0, "m", D, "longest throw standing or kneeling, estimate"),
        max_range_prone_m: Param::new(15.0, "m", D, "longest throw lying down, estimate"),
        burst_db: Param::new(0.0, "dB SPL @1m", D, "no burst"),
        danger_radius_m: Param::new(0.0, "m", D, "no burst"),
    };
    vec![
        frag("Mk II", 0.6),
        frag("M24", 0.6),
        smoke("M8 HC", SmokeKind::Hc, 0.7),
        smoke("Nb.Hgr. 39", SmokeKind::Nb39, 0.5),
    ]
}

/// Hand grenade and smoke grenade types issued to a side: (grenade, smoke). The side decides
/// here, in the force tables, until the organisation tables become data (docs/06 step 5).
pub fn throwables_of(side: Side) -> (&'static str, &'static str) {
    if side.0 == 1 { ("M24", "Nb.Hgr. 39") } else { ("Mk II", "M8 HC") }
}

pub fn us_signals() -> SignalPlan {
    SignalPlan { whistle: vec![(1, Command::OpenFire), (2, Command::Advance), (3, Command::CeaseFire), (4, Command::ShiftFire), (5, Command::Rally)] }
}
pub fn german_signals() -> SignalPlan {
    SignalPlan { whistle: vec![(1, Command::OpenFire), (2, Command::Advance), (3, Command::CeaseFire), (4, Command::ShiftFire), (5, Command::FallBack)] }
}
