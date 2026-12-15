//! A prearranged first-watch loan. Headquarters can ask only on receipt
//! of a fresh reading. The lender owns the commitment and vehicle choice.
//! The terms are exercise assumptions (docs/research/battalion/loan-protocol.md).
use super::{site, Reading, Role, Shift, HQ, RELIEF, STEP};

pub const BORROWER: usize = 0;
pub const LENDER: usize = 2;
pub const TRANSFER: u32 = 480;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Loan {
    pub requests: Vec<Request>,
    /// First clear receipt at the lender. Confirmation travels separately.
    pub accepted: Option<u32>,
    pub crew: Option<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub paper: usize,
    pub sent: u32,
    pub arrived: Option<u32>,
}

impl Shift {
    /// Called once per newly filed reading. Only the desk's copy of the
    /// lender's last report can suppress another request.
    pub(super) fn consider_loan(&mut self, paper: usize, reading: Reading) {
        if self.run.loan.is_none()
            || reading.company != BORROWER
            || reading.awaiting_ride < 4
            || self.at + STEP + TRANSFER >= RELIEF
            || self.desk.promised(LENDER)
        {
            return;
        }
        if self.transmit(HQ, LENDER, paper) {
            self.run.loan.as_mut().unwrap().requests.push(Request {
                paper,
                sent: self.at,
                arrived: None,
            });
        }
    }

    pub(super) fn accept_request(&mut self, paper: usize) {
        let Some(loan) = &mut self.run.loan else {
            return;
        };
        let Some(request) = loan.requests.iter_mut().find(|r| r.paper == paper) else {
            return;
        };
        request.arrived.get_or_insert(self.at);
        loan.accepted.get_or_insert(self.at);
    }

    /// Reassignment takes precedence over a new local trip. Never recall
    /// anyone mid-duty, even on the relief tick. The original office is
    /// retained throughout each crossing, while neither queue can use it.
    pub(super) fn change_offices(&mut self) {
        let Some(loan) = &self.run.loan else { return };
        if loan.accepted.is_none() {
            return;
        }
        let (crew, dest) = match loan.crew {
            None if self.at + TRANSFER < RELIEF => {
                let Some(c) = self.free(LENDER, Role::Ambulance) else {
                    return;
                };
                self.run.loan.as_mut().unwrap().crew = Some(c);
                (c, BORROWER)
            }
            Some(c)
                if self.at >= RELIEF && self.run.crews[c].office == BORROWER && self.ready(c) =>
            {
                (c, LENDER)
            }
            _ => return,
        };
        self.assign(crew, site(dest), TRANSFER, 0, vec![], None)
            .transfer_to = Some(dest);
    }
}
