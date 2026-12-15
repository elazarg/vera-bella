//! Reports about an exact point in the exercise. Only the words as understood
//! can name a witness. A relay sends the claim again, never its local receipt.
use crate::c2::{Content, Receipt, Reception, Report};
use crate::{PersonId, Time, V2};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceState {
    Clear,
    Blocked,
    Unclear,
}

/// Who the words credit with seeing the place, and when. Attribution can
/// be mistaken. No check against the named person's private state is made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Source {
    pub witness: PersonId,
    pub observed_at: Time,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaceClaim {
    pub at: V2,
    pub state: PlaceState,
    pub source: Option<Source>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Account {
    pub claim: PlaceClaim,
    pub speaker: PersonId,
    pub sent_at: Time,
    pub received_at: Time,
    pub quality: Reception,
}

/// Counts of distinct named witnesses at a point. A witness credited with
/// both descriptions at the same time contributes only to 'disputed'.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Witnesses {
    pub clear: usize,
    pub blocked: usize,
    pub disputed: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaceReports(Vec<Account>);

impl PlaceReports {
    pub fn is_empty(&self) -> bool { self.0.is_empty() }

    /// Remember the latest observation per witness and site. Retain distinct
    /// speakers quoting it, even if their versions disagree. An unattributed
    /// statement can only update that speaker's other unattributed statement.
    pub fn hear(&mut self, receipt: &Receipt) {
        let Content::Report(Report::Place(claim)) = receipt.understood else { return };
        let speaker = receipt.msg.sender;
        let sent_at = receipt.msg.emitted_at;
        if claim.state == PlaceState::Unclear || receipt.quality == Reception::Garbled
            || !claim.at.x.is_finite() || !claim.at.y.is_finite()
            || !sent_at.is_finite() || !receipt.at.is_finite() || sent_at > receipt.at {
            return
        }
        if let Some(source) = claim.source {
            if !source.observed_at.is_finite() || source.observed_at > sent_at { return }
            let from_witness = |a: &Account| a.claim.at == claim.at
                && a.claim.source.is_some_and(|s| s.witness == source.witness);
            if let Some(old) = self.0.iter().find(|a| from_witness(a)) {
                let previous = old.claim.source.unwrap().observed_at;
                if previous > source.observed_at { return }
                if previous < source.observed_at { self.0.retain(|a| !from_witness(a)); }
            }
        }
        let account = Account { claim, speaker, sent_at, received_at: receipt.at, quality: receipt.quality };
        let prior = self.0.iter_mut().find(|a| a.speaker == speaker && a.claim.at == claim.at
            && a.claim.source == claim.source && (claim.source.is_none() || a.claim.state == claim.state));
        match prior {
            Some(old) if (sent_at, receipt.at) > (old.sent_at, old.received_at) => *old = account,
            Some(_) => {}
            None => self.0.push(account),
        }
    }

    pub fn at(&self, at: V2) -> impl Iterator<Item = &Account> {
        self.0.iter().filter(move |a| a.claim.at == at)
    }

    pub fn witnesses(&self, at: V2) -> Witnesses {
        let mut named = BTreeMap::new();
        for a in self.at(at) {
            let Some(source) = a.claim.source else { continue };
            let state = named.entry(source.witness).or_insert(a.claim.state);
            if *state != a.claim.state { *state = PlaceState::Unclear; }
        }
        let mut counts = Witnesses::default();
        for state in named.into_values() {
            match state {
                PlaceState::Clear => counts.clear += 1,
                PlaceState::Blocked => counts.blocked += 1,
                PlaceState::Unclear => counts.disputed += 1,
            }
        }
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::c2::{Addressee, Channel, MessageHeader};
    use crate::{MsgId, Side};
    use PlaceState::{Blocked, Clear};

    fn receipt(speaker: u32, state: PlaceState, source: Option<(u32, Time)>, sent: Time, heard: Time) -> Receipt {
        let source = source.map(|(id, observed_at)| Source { witness: PersonId(id), observed_at });
        Receipt {
            msg: MessageHeader { id: MsgId(0), sender: PersonId(speaker), sender_side: Side(0),
                channel: Channel::Voice { shout: false }, to: Addressee::All, emitted_at: sent },
            at: heard, quality: Reception::Clear,
            understood: Content::Report(Report::Place(PlaceClaim { at: V2::ZERO, state, source })),
        }
    }

    #[test]
    fn speakers_and_witnesses_are_different_counts() {
        let mut reports = PlaceReports::default();
        for via in [0, 1, 1] {
            reports.hear(&receipt(via, Blocked, Some((0, 1.0)), 3.0, 5.0));
        }
        assert_eq!(reports.at(V2::ZERO).count(), 2);
        assert_eq!(reports.witnesses(V2::ZERO), Witnesses { blocked: 1, ..Default::default() });
        reports.hear(&receipt(1, Blocked, Some((1, 1.0)), 5.0, 7.0));
        assert_eq!(reports.witnesses(V2::ZERO).blocked, 2);
        reports.hear(&receipt(2, Clear, Some((0, 1.0)), 7.0, 9.0));
        assert_eq!(reports.witnesses(V2::ZERO), Witnesses { blocked: 1, disputed: 1, clear: 0 });
        reports.hear(&receipt(2, Clear, Some((0, 7.0)), 10.0, 12.0));
        assert_eq!(reports.witnesses(V2::ZERO), Witnesses { blocked: 1, disputed: 0, clear: 1 });
        assert_eq!(reports.at(V2::ZERO).count(), 2);
    }

    #[test]
    fn a_late_retelling_does_not_refresh_what_was_seen() {
        let old = receipt(1, Blocked, Some((0, 1.0)), 8.0, 15.0);
        let current = receipt(0, Clear, Some((0, 4.0)), 5.0, 7.0);
        for pair in [[&old, &current], [&current, &old]] {
            let mut reports = PlaceReports::default();
            for r in pair { reports.hear(r); }
            let account = reports.at(V2::ZERO).next().unwrap();
            assert_eq!(account.claim.state, Clear);
            assert_eq!(account.claim.source.unwrap().observed_at, 4.0);
            assert_eq!((account.sent_at, account.received_at), (5.0, 7.0));
            assert_eq!(reports.at(V2::ZERO).count(), 1);
            let mut elsewhere = old.clone();
            let Content::Report(Report::Place(c)) = &mut elsewhere.understood else { unreachable!() };
            c.at = V2::new(1.0, 1.0);
            reports.hear(&elsewhere);
            assert_eq!(reports.witnesses(V2::new(1.0, 1.0)).blocked, 1);
            assert_eq!(reports.witnesses(V2::ZERO).clear, 1);
        }
    }

    #[test]
    fn anonymous_speech_cannot_add_support_or_overwrite_a_witness() {
        let mut reports = PlaceReports::default();
        reports.hear(&receipt(1, Clear, Some((1, 1.0)), 2.0, 3.0));
        reports.hear(&receipt(1, Blocked, None, 5.0, 6.0));
        reports.hear(&receipt(1, Clear, None, 4.0, 7.0));
        assert_eq!(reports.at(V2::ZERO).count(), 2);
        let anon = reports.at(V2::ZERO).find(|a| a.claim.source.is_none()).unwrap();
        assert_eq!(anon.claim.state, Blocked);
        assert_eq!(reports.witnesses(V2::ZERO), Witnesses { clear: 1, ..Default::default() });
    }

    #[test]
    fn an_impossible_timestamp_cannot_displace_a_valid_account() {
        let mut reports = PlaceReports::default();
        reports.hear(&receipt(0, Clear, Some((0, 1.0)), 2.0, 3.0));
        let before = reports.clone();
        for (observed, sent, heard) in [(9.0, 6.0, 7.0), (5.0, 7.0, 6.0), (Time::NAN, 6.0, 7.0)] {
            reports.hear(&receipt(0, Blocked, Some((0, observed)), sent, heard));
        }
        assert_eq!(reports, before);
    }
}
