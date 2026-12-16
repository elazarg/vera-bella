//! The captor's half of being taken (docs/65 §65.18.3): a man who cannot resist is taken by an
//! enemy who reaches him.
//!
//! Giving up is a man's own act (`Act::Surrender`, rb-doctrine `Individual::give_up`), and a
//! man who cannot act cannot give up. Before this, a crewman lying hit beside his tank, or
//! unconscious in it, with the enemy's infantry at his side, was never anybody's prisoner: at
//! El Firdan none of the Israeli crewmen was taken, where the record has four (docs/65 §65.10
//! row 8). The sources count the wounded among the prisoners: "twice as many defenders
//! surrendered, or surrendered wounded, as were killed" (ROW89 p. 589, B); "60 % captured (incl.
//! wounded)" when surrounded (docs/42 §20.1, D); the man who lies still "is taken when the enemy
//! reaches his hole" (docs/42 §20.4, after SJ48 p. 283, A/B). True of any army and any era: the
//! wounded left on ground the enemy holds fall into his hands.
//!
//! The rule: every `CAPTURE_PERIOD_S`, a living man not yet out of the fight who cannot act or
//! cannot walk (a casualty: `Person::is_casualty`), on foot or in a knocked-out vehicle that is
//! neither burning nor a wreck and has no able man aboard, is taken prisoner
//! (`Person::out_of_action`, `Event::Surrendered`) when an able enemy not aboard a vehicle is
//! within `CAPTURE_REACH_M` of him and the ground about him is the enemy's: no able man of his
//! own side within `CAPTURE_HELD_M` of him (his comrades there fight over him and carry him off;
//! he is taken when they have gone). Able: conscious, not a casualty, not running or falling
//! back. From then on the
//! enemy's senses take him as out of the fight (`present`, as a man who gave himself up) and
//! nobody aims at him.
use super::*;
use rb_core::person::Person;

/// The enemy is at his side: the distance at which the fight round a man in a trench is decided
/// (`CLOSE_ASSAULT_ENEMY_M` in rb-doctrine, FM 21-100, 1941, bays of ~10 m), m. Grade D.
pub const CAPTURE_REACH_M: f64 = 10.0;
/// The ground about him is the enemy's when no able man of his side is within this, m: grenade
/// range of the place, the enemy "in the position or at grenade range of it" (docs/42 §20.4,
/// `enemy_in_position_m` 30, range 15-50; grade D).
pub const CAPTURE_HELD_M: f64 = 30.0;
/// How often the rule is read, s (grade D: model cadence; a man is not taken in less).
pub const CAPTURE_PERIOD_S: f64 = 5.0;

fn able(p: &Person) -> bool {
    p.can_act() && !p.is_casualty() && !p.out_of_action && !matches!(p.nerve.state, NerveState::FallingBack | NerveState::Broken)
}

impl Sim {
    /// Take the helpless men the enemy has reached (see the module).
    pub(crate) fn captures(&mut self) {
        let period = ((CAPTURE_PERIOD_S / self.w.dt).round() as u64).max(1);
        if self.w.tick % period != 0 { return }
        let w = &self.w;
        let helpless: Vec<PersonId> = w.persons.iter().filter(|p| !p.body.dead && !p.out_of_action && p.is_casualty() && w.mounted(p.id).is_none()).filter(|p| match w.aboard_of(p.id) {
            None => true,
            Some(a) => {
                let pl = w.platform(a.platform);
                pl.knocked_out && !pl.destroyed && pl.burning.is_none() && !pl.crew.iter().flatten().any(|&c| w.aboard_of(c).is_some() && able(w.person(c)))
            }
        }).map(|p| p.id).collect();
        if helpless.is_empty() { return }
        // the able men on the ground, by cell of CAPTURE_HELD_M (>= CAPTURE_REACH_M)
        let r = CAPTURE_HELD_M.max(CAPTURE_REACH_M);
        let cell = |v: V2| ((v.x / r).floor() as i64, (v.y / r).floor() as i64);
        let mut grid: std::collections::HashMap<(i64, i64), Vec<u32>> = std::collections::HashMap::new();
        for p in w.persons.iter().filter(|p| able(p)) {
            grid.entry(cell(p.pos)).or_default().push(p.id.0);
        }
        let mut taken: Vec<(PersonId, PersonId)> = vec![];
        for &h in &helpless {
            let hp = w.person(h);
            let (cx, cy) = cell(hp.pos);
            let mut enemy: Option<(f64, PersonId)> = None;
            let mut friend = f64::INFINITY;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let Some(v) = grid.get(&(cx + dx, cy + dy)) else { continue };
                    for &i in v {
                        let q = &w.persons[i as usize];
                        let d = q.pos.dist(hp.pos);
                        if q.side == hp.side {
                            if d <= CAPTURE_HELD_M { friend = friend.min(d); }
                        } else if d <= CAPTURE_REACH_M && w.aboard_of(q.id).is_none() && enemy.is_none_or(|(e, _)| d < e) {
                            enemy = Some((d, q.id));
                        }
                    }
                }
            }
            if let (Some((_, by)), true) = (enemy, friend.is_infinite()) {
                taken.push((h, by));
            }
        }
        let t = self.w.t;
        for (who, by) in taken {
            let pm = self.w.person_mut(who);
            pm.out_of_action = true;
            pm.move_to = None; pm.vel = V2::ZERO; pm.busy = Busy::Free; pm.aim = None;
            self.w.log.push(Event::Surrendered { t, who });
            self.w.log.push(Event::Note { t, who: Some(who), text: format!("taken prisoner by #{}", by.0) });
        }
    }
}
