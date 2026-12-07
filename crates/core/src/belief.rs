//! A person's private picture of the world (framework section 7).
use crate::c2::Order;
use crate::data::WeaponClass;
use crate::{PersonId, Side, Time, V2};

/// Opaque handle for something perceived. Controllers must treat it as a label only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContactKey(pub u32);

#[derive(Clone, Debug)]
pub struct Contact {
    pub key: ContactKey,
    /// Believed position, m, and its 1-sd error radius, m.
    pub pos: V2,
    pub err_m: f64,
    pub last_seen: Time,
    /// Currently in view.
    pub visible: bool,
    pub side: Option<Side>,
    pub class: Option<WeaponClass>,
    /// Last time seen or heard firing.
    pub last_fired: Time,
    /// Believed hit or down.
    pub down: bool,
    /// Known only from sound (never seen).
    pub heard_only: bool,
    /// Where this belief came from most recently.
    pub source: ContactSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactSource { Seen, Heard, Reported(PersonId) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FriendStatus { Ok, Pinned, Wounded, Down }

#[derive(Clone, Debug)]
pub struct FriendMark {
    pub who: PersonId,
    pub pos: V2,
    pub at: Time,
    pub status: FriendStatus,
}

#[derive(Clone, Debug, Default)]
pub struct Belief {
    pub contacts: Vec<Contact>,
    pub friends: Vec<FriendMark>,
    /// Orders this person holds (as received, possibly incomplete).
    pub orders: Vec<Order>,
    /// Time of the last incoming fire noticed.
    pub under_fire_at: Option<Time>,
    /// Bearing of the most recent incoming fire, radians, if known.
    pub threat_bearing: Option<f64>,
}
impl Belief {
    pub fn contact(&self, k: ContactKey) -> Option<&Contact> { self.contacts.iter().find(|c| c.key == k) }
    pub fn friend(&self, who: PersonId) -> Option<&FriendMark> { self.friends.iter().find(|f| f.who == who) }
    /// Enemy contacts (known enemy side or unknown) not believed down.
    pub fn hostiles(&self, my_side: Side) -> impl Iterator<Item = &Contact> {
        self.contacts.iter().filter(move |c| c.side != Some(my_side) && !c.down)
    }
}
