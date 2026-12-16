//! The nerve of a man in a formed body in contact (docs/41 §12-§13, agent N2): what his place
//! in the body lets him do when he would break, and what he sees of his body's order when
//! horsemen come. His beliefs only (P3). Called from `integrate::update_nerve` and
//! `integrate::cavalry_fear` behind the switches CO_CONTACT_HOLD and CAV_SQUARE_ORDER.
use rb_core::belief::{Belief, FriendStatus};
use rb_core::{PersonId, Side, Time, V2};

/// How recent a sighting must be to hold him (s): what he sees now, not what he saw.
const RECENT_S: f64 = 2.0;

/// A man in contact cannot turn (CO_CONTACT_HOLD): he believes an enemy on foot, up, seen in
/// the last RECENT_S, within `hold_m` of him, and a friend up (not down or wounded), seen in the
/// last RECENT_S, within `behind_m` of him on the side away from that enemy (further from the
/// enemy than he is by more than a fifth of a metre: the next rank, not the man at his
/// shoulder). Such a man is held between the enemy at his face and the rank at his back.
pub fn held_in_contact(b: &Belief, me: PersonId, side: Side, pos: V2, t: Time, hold_m: f64, behind_m: f64) -> bool {
    let enemy = b.contacts.iter()
        .filter(|c| c.side.is_some_and(|s| s != side) && !c.down && !c.mounted && !c.heard_only && t - c.last_seen <= RECENT_S && c.pos.dist_le(pos, hold_m))
        .min_by(|a, c| a.pos.dist(pos).total_cmp(&c.pos.dist(pos)));
    let Some(e) = enemy else { return false };
    let u = (e.pos - pos).norm();
    b.friends.iter().any(|f| f.who != me && matches!(f.status, FriendStatus::Ok | FriendStatus::Pinned) && t - f.at <= RECENT_S
        && f.pos.dist_le(pos, behind_m) && (f.pos - pos).dot(u) < -0.2)
}

/// What he believes can close with him now (CO_BREAK_CLOSING), 0 to 1: 1 for an enemy on foot,
/// up, within `r_m` (seen in the last 10 s, or placed by his fire within `heard_err_m`) or for
/// horsemen he fears (`horse`); else the larger of the evidence of being rushed (`evidence`,
/// 0..1) and the share of the friends round him seen fleeing (`fleeing`). Missiles from men who
/// stand further off are not a threat that can close, from the front or the flank alike (the
/// peltasts on the mora's unshielded side, Xenophon Hell. 4.5.13-16): under them a man in the
/// ranks is shaken but stays (4.5.16-17; Thucydides 4.34-36; docs/42 §33). An enemy on his flank
/// still adds ROUT_K_FLANK to the drive, as before.
#[allow(clippy::too_many_arguments)]
pub fn closing(b: &Belief, side: Side, pos: V2, t: Time, r_m: f64, heard_err_m: f64, horse: bool, fleeing: f64, evidence: f64) -> f64 {
    if horse { return 1.0 }
    let near = b.contacts.iter().any(|c| c.side.is_some_and(|s| s != side) && !c.down && !c.mounted && c.pos.dist_le(pos, r_m)
        && ((!c.heard_only && t - c.last_seen <= 10.0) || (t - c.last_fired <= 10.0 && c.err_m <= heard_err_m)));
    if near { return 1.0 }
    evidence.max(fleeing).clamp(0.0, 1.0)
}

/// An enemy body able to charge him (CO_CLOSE_CHARGE, docs/41 §15.2): an enemy on foot, up, seen
/// in the last 10 s within `reach_m` of him, who stands in a body (at least `formed_n` others of
/// his side, up and seen in the last 10 s, within `formed_r_m` of him), and whose key is not in
/// `giving` (sorted: the enemies he sees this step going from him or fleeing). A formed line can
/// charge; a chain of skirmishers, or men giving ground, cannot.
#[allow(clippy::too_many_arguments)]
pub fn charge_threat(b: &Belief, side: Side, pos: V2, t: Time, reach_m: f64, formed_r_m: f64, formed_n: f64, giving: &[u32]) -> bool {
    let up = |c: &&rb_core::belief::Contact| c.side.is_some_and(|s| s != side) && !c.down && !c.mounted && !c.heard_only && t - c.last_seen <= 10.0;
    let near: Vec<&rb_core::belief::Contact> = b.contacts.iter().filter(up).collect();
    near.iter().filter(|c| c.pos.dist_le(pos, reach_m) && giving.binary_search(&c.key.0).is_err()).any(|c| {
        let k = near.iter().filter(|o| o.key != c.key && o.side == c.side && o.pos.dist_le(c.pos, formed_r_m)).take(formed_n.ceil().max(0.0) as usize).count();
        k as f64 >= formed_n
    })
}

/// His face closed round him (CAV_SQUARE_ORDER): at least `n` friends up (not down or
/// wounded), seen in the last 10 s, within `r_m` of him.
pub fn face_closed(b: &Belief, me: PersonId, pos: V2, t: Time, r_m: f64, n: f64) -> bool {
    let k = b.friends.iter().filter(|f| f.who != me && matches!(f.status, FriendStatus::Ok | FriendStatus::Pinned) && t - f.at <= 10.0 && f.pos.dist_le(pos, r_m)).count();
    k as f64 >= n
}

/// The enemies screened from him by nearer enemies (CONTACT_SCREEN): of the points `pts` (key,
/// believed place), those that stand behind a nearer one as he sees them: within the nearer
/// man's half-width `half_w` of the line to him and more than a body's depth (0.3 m) further.
/// A man behind the enemy's front cannot come at him until the man in front of him has gone
/// (docs/41 §12.1). Keys sorted.
pub fn screened(me: V2, pts: &[(u32, V2)], half_w: f64) -> Vec<u32> {
    let mut v: Vec<(f64, f64, u32)> = pts.iter().map(|(k, q)| (q.dist(me), (*q - me).angle(), *k)).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
    let mut front: Vec<(f64, f64, f64)> = vec![];
    let mut out = vec![];
    for (d, a, key) in v {
        let hid = front.iter().any(|&(df, af, wf)| d > df + 0.3 && rb_core::geom::angle_diff(a, af).abs() < wf);
        if hid { out.push(key) } else { front.push((d, a, (half_w / d.max(0.3)).atan())) }
    }
    out.sort_unstable();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rb_core::belief::{Contact, ContactKey, ContactSource, FriendMark};

    fn enemy(key: u32, pos: V2, t: Time) -> Contact {
        Contact { key: ContactKey(key), pos, err_m: 0.5, last_seen: t, visible: true, side: Some(Side(1)), class: None, last_fired: -1e9, down: false, heard_only: false, source: ContactSource::Seen, mounted: false }
    }
    fn friend(id: u32, pos: V2, t: Time, status: FriendStatus) -> FriendMark { FriendMark { who: PersonId(id), pos, at: t, status, aboard: false } }

    #[test]
    fn front_rank_with_a_rank_behind_is_held() {
        let me = PersonId(0);
        let mut b = Belief::default();
        b.contacts.push(enemy(9, V2::new(1.0, 0.0), 10.0));
        b.friends.push(friend(1, V2::new(-0.9, 0.0), 10.0, FriendStatus::Ok));
        assert!(held_in_contact(&b, me, Side(0), V2::ZERO, 10.0, 2.5, 1.5));
        // the man at his shoulder does not hold him
        b.friends[0].pos = V2::new(0.0, 0.6);
        assert!(!held_in_contact(&b, me, Side(0), V2::ZERO, 10.0, 2.5, 1.5));
        // the rank behind has gone (down, or out of reach)
        b.friends[0] = friend(1, V2::new(-0.9, 0.0), 10.0, FriendStatus::Down);
        assert!(!held_in_contact(&b, me, Side(0), V2::ZERO, 10.0, 2.5, 1.5));
        b.friends[0] = friend(1, V2::new(-3.0, 0.0), 10.0, FriendStatus::Ok);
        assert!(!held_in_contact(&b, me, Side(0), V2::ZERO, 10.0, 2.5, 1.5));
    }

    #[test]
    fn no_enemy_at_his_face_no_hold() {
        let me = PersonId(0);
        let mut b = Belief::default();
        b.friends.push(friend(1, V2::new(-0.9, 0.0), 10.0, FriendStatus::Ok));
        b.contacts.push(enemy(9, V2::new(4.0, 0.0), 10.0));
        assert!(!held_in_contact(&b, me, Side(0), V2::ZERO, 10.0, 2.5, 1.5), "enemy beyond reach");
        b.contacts[0].pos = V2::new(1.0, 0.0);
        b.contacts[0].last_seen = 5.0;
        assert!(!held_in_contact(&b, me, Side(0), V2::ZERO, 10.0, 2.5, 1.5), "an old sighting");
        b.contacts[0].last_seen = 10.0;
        b.contacts[0].mounted = true;
        assert!(!held_in_contact(&b, me, Side(0), V2::ZERO, 10.0, 2.5, 1.5), "horse is the cavalry rule");
    }

    #[test]
    fn the_ranks_behind_the_enemy_front_are_screened() {
        // a file of four enemies straight ahead, one off to the side
        let pts = vec![(1, V2::new(1.0, 0.0)), (2, V2::new(1.9, 0.0)), (3, V2::new(2.8, 0.05)), (4, V2::new(3.7, 0.0)), (5, V2::new(2.0, 2.0))];
        assert_eq!(screened(V2::ZERO, &pts, 0.25), vec![2, 3, 4]);
        // two men side by side at the front: neither screens the other
        let pts = vec![(1, V2::new(1.0, 0.0)), (2, V2::new(1.0, 0.6))];
        assert!(screened(V2::ZERO, &pts, 0.25).is_empty());
    }

    #[test]
    fn missiles_from_men_standing_off_are_no_closing_threat() {
        let mut b = Belief::default();
        // javelin men at 40 m: nothing can close
        b.contacts.push(enemy(9, V2::new(40.0, 0.0), 10.0));
        assert_eq!(closing(&b, Side(0), V2::ZERO, 10.0, 30.0, 8.0, false, 0.0, 0.0), 0.0);
        // the evidence of being rushed, or friends round him fleeing, count as they stand
        assert_eq!(closing(&b, Side(0), V2::ZERO, 10.0, 30.0, 8.0, false, 0.25, 0.5), 0.5);
        // horsemen, or an enemy on foot within the close-assault distance: the full threat
        assert_eq!(closing(&b, Side(0), V2::ZERO, 10.0, 30.0, 8.0, true, 0.0, 0.0), 1.0);
        b.contacts[0].pos = V2::new(20.0, 0.0);
        assert_eq!(closing(&b, Side(0), V2::ZERO, 10.0, 30.0, 8.0, false, 0.0, 0.0), 1.0);
        // ... but not one long out of sight, nor one down
        b.contacts[0].last_seen = -5.0;
        assert_eq!(closing(&b, Side(0), V2::ZERO, 10.0, 30.0, 8.0, false, 0.0, 0.0), 0.0);
        b.contacts[0].last_seen = 10.0;
        b.contacts[0].down = true;
        assert_eq!(closing(&b, Side(0), V2::ZERO, 10.0, 30.0, 8.0, false, 0.0, 0.0), 0.0);
    }

    #[test]
    fn a_formed_body_can_charge_a_chain_cannot() {
        let mut b = Belief::default();
        // a line of five at 0.7 m intervals, 60 m off
        for i in 0..5 { b.contacts.push(enemy(i, V2::new(60.0, i as f64 * 0.7), 10.0)); }
        assert!(charge_threat(&b, Side(0), V2::ZERO, 10.0, 100.0, 1.5, 2.0, &[]));
        // beyond its reach
        assert!(!charge_threat(&b, Side(0), V2::ZERO, 10.0, 50.0, 1.5, 2.0, &[]));
        // a chain of skirmishers 4 m apart at 40 m: no body
        let mut c = Belief::default();
        for i in 0..5 { c.contacts.push(enemy(i, V2::new(40.0, i as f64 * 4.0), 10.0)); }
        assert!(!charge_threat(&c, Side(0), V2::ZERO, 10.0, 100.0, 1.5, 2.0, &[]));
        // the line seen going from him (every key giving ground): no threat
        assert!(!charge_threat(&b, Side(0), V2::ZERO, 10.0, 100.0, 1.5, 2.0, &[0, 1, 2, 3, 4]));
        // ... one of them standing, with his neighbours beside him (giving or not, they stand in a body)
        assert!(charge_threat(&b, Side(0), V2::ZERO, 10.0, 100.0, 1.5, 2.0, &[0, 1, 3, 4]));
        // down, or long unseen, they do not count
        for x in b.contacts.iter_mut() { x.last_seen = -5.0; }
        assert!(!charge_threat(&b, Side(0), V2::ZERO, 10.0, 100.0, 1.5, 2.0, &[]));
    }

    #[test]
    fn a_closed_face_and_an_open_one() {
        let me = PersonId(0);
        let mut b = Belief::default();
        for (i, p) in [(0.6, 0.0), (-0.6, 0.0), (0.0, -0.65), (0.6, -0.65)].iter().enumerate() {
            b.friends.push(friend(i as u32 + 1, V2::new(p.0, p.1), 100.0, FriendStatus::Ok));
        }
        assert!(face_closed(&b, me, V2::ZERO, 100.0, 2.0, 4.0));
        b.friends[3].status = FriendStatus::Down;
        assert!(!face_closed(&b, me, V2::ZERO, 100.0, 2.0, 4.0));
    }
}
