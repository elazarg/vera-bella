//! Component checks of the napoleonic pack (docs/07 §1.1, §8.3): the round ball's drag against
//! the Graz deceleration, and the pack's muzzle-loader facts as the catalogue reads them.
use rb_core::data::{Drag, WeaponType};

fn napoleonic(name: &str) -> WeaponType {
    let pack = rb_data::builtin("napoleonic").expect("built-in napoleonic pack");
    let model = |n: &str| rb_effects::params::all().into_iter().find(|(k, _)| *k == n).map(|(_, p)| p);
    let cat = rb_data::catalogue::catalogue(pack, &model).expect("catalogue");
    cat.weapons.iter().find(|w| w.name == name).unwrap_or_else(|| panic!("no weapon {name}")).clone()
}

/// Graz (Krenn, Kalaus & Hall 1995 ¶20, grade A): a round ball from an original musket at
/// ~454 m/s loses ~2.5 m/s per metre over the first 24 m, ~60 m/s. The sphere drag law must
/// give a loss of that order (40-75 m/s) for both service balls, and the ball must go subsonic
/// within the fighting ranges (docs/06 §2.2 guessed 50-100 m; here an output, kept within
/// 30-200 m).
#[test]
fn round_ball_decelerates_as_at_graz() {
    for name in ["Brown Bess India Pattern", "Charleville 1777 AN IX"] {
        let w = napoleonic(name);
        assert!(matches!(w.extra.drag, Drag::Sphere { .. }), "{name}: sphere drag");
        let v0 = w.muzzle_v.v();
        let loss = v0 - rb_effects::ballistics::flat_fire(&w, 24.0).velocity;
        assert!((40.0..=75.0).contains(&loss), "{name}: loss over 24 m {loss:.1} m/s");
        let sub = (1..400).map(|r| r as f64).find(|&r| rb_effects::ballistics::flat_fire(&w, r).velocity < 340.0).expect("goes subsonic");
        assert!((30.0..=200.0).contains(&sub), "{name}: subsonic at {sub} m");
    }
}

#[test]
fn muzzle_loaders_misfire_foul_smoke_and_carry_bayonets() {
    for name in ["Brown Bess India Pattern", "Charleville 1777 AN IX", "Baker rifle"] {
        let w = napoleonic(name);
        assert_eq!(w.capacity, 1, "{name}");
        assert!(w.extra.misfire && w.extra.fouling_per_round.is_some() && w.extra.smoke_kg.is_some() && w.extra.bayonet.is_some(), "{name}");
        assert!(w.extra.muzzle_ahead_m.is_some_and(|m| m.v() > 0.76), "{name}: muzzle past the front rank");
    }
}
