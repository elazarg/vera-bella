//! Destroying an enemy gun with a demolition charge (Brécourt, docs/03 V2): a man carrying a
//! charge goes to an enemy gun once no enemy he knows of is left about it, sets the charge in it
//! (some seconds at the gun) and goes back to his rifle.
//!
//! The guns are platforms of class `Gun` (rb-core `PlatformClass`): seen and remembered like
//! vehicles, destroyed by a charge that defeats their steel (rb-effects `armour`). The charge is
//! any hand-placed anti-tank weapon (battle range of `PLACED_M` or less) slung or in hand.
//! Order: before the anti-tank man's stalk (`tank::TankHunt`, which ignores guns); a man who is
//! pinned, falling back or broken does not go.
use rb_core::belief::ContactKey;
use rb_core::control::{Act, AimPoint, Observation};
use rb_core::data::WeaponClass;
use rb_core::person::{Busy, NerveState, Pace, Posture};
use rb_core::platform::PlatformClass;
use rb_core::Time;

/// A charge is a weapon placed by hand: battle range this or less, m (as `tank::PLACED_M`).
pub const PLACED_M: f64 = 5.0;
/// He goes for a gun within this of him, m (along the trench he is clearing; grade D).
pub const SEEK_M: f64 = 120.0;
/// ... once no able enemy he has seen in the last `CLEAR_SEEN_S` is within this of it, m: the
/// crew killed, taken or driven off (grade D). 120 s, not 30: a crew that ducked into its
/// trench is still there (Brécourt seed 1: both charge men ran 60 m ahead of the clearing
/// party across the open at 100 s, toward gun 1, whose section they had not seen for 30 s, and
/// were shot down from its trench at 20 m).
pub const CLEAR_M: f64 = 20.0;
pub const CLEAR_SEEN_S: f64 = 120.0;
/// ... and once the gun is in our hands: he is himself this close to it, or a comrade he has
/// seen in the last minute is (the charge is set in a gun the assault has reached, by a man
/// following it; FM 5-25, 1943, demolition parties with the assault; grade D).
pub const HELD_M: f64 = 25.0;
pub const HELD_SEEN_S: f64 = 60.0;
/// He sets the charge from this close, m, and takes this long at the gun to set it: open the
/// breech or find the bore, put the block in, fit and light the fuse (grade D: FM 5-25, 1943,
/// gun destruction with a TNT block in the breech; seconds to a minute by the accounts).
pub const AT_GUN_M: f64 = 2.5;
pub const SET_S: f64 = 20.0;

#[derive(Default)]
pub struct Demolition {
    pub why: &'static str,
    /// Setting a charge in this gun since.
    setting: Option<(ContactKey, Time)>,
}

impl Demolition {
    pub fn step(&mut self, obs: &Observation) -> Option<Vec<Act>> {
        let me = obs.me;
        let t = obs.t;
        let in_hand = me.weapon == Some(WeaponClass::AntiTank) && me.weapon_range_m <= PLACED_M && me.loaded + me.spare > 0;
        let slung = me.second == Some(WeaponClass::AntiTank) && me.second_range_m <= PLACED_M && me.second_rounds > 0;
        if !in_hand && !slung { self.setting = None; return None }
        if matches!(me.nerve, NerveState::Pinned | NerveState::FallingBack | NerveState::Broken) { self.setting = None; return None }
        let enemy: Vec<rb_core::V2> = obs.belief.contacts.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && !c.down && t - c.last_seen < CLEAR_SEEN_S).map(|c| c.pos).collect();
        let (r, key, pos) = obs.belief.vehicles.iter()
            .filter(|c| c.side.is_some_and(|s| s != me.side) && c.class == Some(PlatformClass::Gun) && !c.knocked_out)
            .map(|c| (c.pos.dist(me.pos), c.key, c.pos))
            .filter(|x| x.0 < SEEK_M && !enemy.iter().any(|e| e.dist(x.2) < CLEAR_M))
            .filter(|x| x.0 <= HELD_M || obs.belief.friends.iter().any(|f| f.who != me.id && t - f.at <= HELD_SEEN_S && matches!(f.status, rb_core::belief::FriendStatus::Ok | rb_core::belief::FriendStatus::Pinned) && f.pos.dist(x.2) <= HELD_M))
            .min_by(|a, b| a.0.total_cmp(&b.0))?;
        if r > AT_GUN_M + 1.0 {
            self.setting = None;
            self.why = "to the gun with a charge";
            let to = obs.map.clamp(pos + (me.pos - pos).norm() * AT_GUN_M);
            if me.moving_to.is_some_and(|m| m.dist(to) < 1.5) { return Some(vec![]) }
            let pace = if obs.belief.under_fire_at.is_some_and(|u| t - u < 5.0) { Pace::Rush } else { Pace::Quick };
            return Some(vec![Act::Move { to, pace }]);
        }
        // At the gun: the charge in hand, then set it.
        if !in_hand {
            if me.busy != Busy::Free { return Some(vec![]) }
            self.why = "taking out the charge";
            return Some(vec![Act::SwitchWeapon]);
        }
        if me.loaded == 0 { self.why = "making the charge ready"; return Some(vec![Act::Reload]) }
        let at = AimPoint::Contact(key);
        let mut acts = vec![];
        if me.posture == Posture::Standing { acts.push(Act::Posture(Posture::Kneeling)); }
        match self.setting {
            Some((k, since)) if k == key && me.aiming == Some(at) && t - since >= SET_S => {
                acts.push(Act::Fire { at, rounds: 1 });
                self.setting = None;
                self.why = "charge set: the gun destroyed";
            }
            Some((k, _)) if k == key && me.aiming == Some(at) => { self.why = "setting the charge in the gun"; }
            _ => { acts.push(Act::Aim(at)); self.setting = Some((key, t)); self.why = "setting the charge in the gun"; }
        }
        Some(acts)
    }
}
