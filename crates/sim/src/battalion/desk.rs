//! The desk only sees received reports and its own dispatch book.
//! It has no World reference or access to the companies' live accounts.
use super::{CLEAR, COMPANIES, LOAD};
use rb_core::PersonId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reading {
    pub company: usize,
    pub at: u32,
    pub stock: u32,
    pub waiting: usize,
    pub awaiting_ride: usize,
    /// Lender has committed to the first-watch request, even if still waiting for a crew.
    pub promised: bool,
    pub received: u32, // cumulative receipts signed for at the company
}

#[derive(Debug, PartialEq, Eq)]
pub enum Link {
    Radio,
    Runner(usize),
    NoCourier,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub reading: Reading,
    pub author: PersonId,
    pub link: Link,
    pub arrived: Option<u32>,
    pub accepted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry {
    paper: usize,
    reading: Reading,
}

#[derive(Default)]
pub(super) struct Desk {
    written: [Option<Entry>; COMPANIES],
    pub sent: [u32; COMPANIES],
}

impl Desk {
    pub fn file(&mut self, paper: usize, reading: Reading) -> bool {
        let slot = &mut self.written[reading.company];
        if slot.is_some_and(|prev| prev.reading.at >= reading.at) {
            return false;
        }
        *slot = Some(Entry { paper, reading });
        true
    }

    pub fn promised(&self, lender: usize) -> bool {
        self.written[lender].is_some_and(|entry| entry.reading.promised)
    }

    pub fn papers(&self) -> [Option<usize>; COMPANIES] {
        self.written.map(|slot| slot.map(|entry| entry.paper))
    }

    /// One load per decision. Include consignments already sent even if news
    /// confirming them is still on its way. No remote stock is read here.
    pub fn choose(&self) -> Option<(usize, usize)> {
        self.written
            .iter()
            .flatten()
            .filter_map(|entry| {
                let r = entry.reading;
                let cover = r.stock + (self.sent[r.company] - r.received);
                let reserve = if r.company == CLEAR { LOAD * 2 } else { LOAD };
                let need = reserve as i64 + r.waiting as i64 - cover as i64;
                (need > 0).then_some(((need, std::cmp::Reverse(r.at)), (r.company, entry.paper)))
            })
            .max_by_key(|x| x.0)
            .map(|x| x.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_late_slip_cannot_reopen_a_replenished_request() {
        let mut d = Desk::default();
        let old = Reading {
            company: 0,
            at: 60,
            stock: 3,
            waiting: 2,
            awaiting_ride: 0,
            promised: false,
            received: 0,
        };
        assert_eq!(d.choose(), None);
        assert!(d.file(0, old));
        assert_eq!(d.choose(), Some((0, 0)));
        d.sent[0] += LOAD;
        assert_eq!(d.choose(), None);
        let recent = Reading {
            at: 90,
            stock: LOAD + 3,
            received: LOAD,
            ..old
        };
        assert!(d.file(2, recent));
        assert!(!d.file(
            1,
            Reading {
                at: 80,
                waiting: 100,
                ..old
            }
        ));
        assert_eq!(d.papers()[0], Some(2));
        assert_eq!(d.choose(), None);
    }
}
