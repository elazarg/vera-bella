//! One scheduled report per minute, rotating among four local offices.
//! An office keeps its book and one set across the change of personnel.
use super::{site, Link, Reading, Report, Role, Shift, Variant, HQ, LENDER, RELIEF, STEP};
use rb_core::{
    c2::{Addressee, Channel, Content, Message, Net, Reception},
    ports::CommsModel,
    MsgId,
};

impl Shift {
    pub(super) fn take_watch(&mut self) {
        for home in 0..=HQ {
            let c = self
                .run
                .crews
                .iter()
                .enumerate()
                .filter(|(_, crew)| crew.role == Role::Watch && crew.home == home)
                .nth(usize::from(self.at == RELIEF))
                .unwrap()
                .0;
            let crew = &self.run.crews[c];
            let officer = crew.members[0];
            let operator = crew.members[1];
            let w = &mut self.run.world;
            let unit = w.person(officer).unit;
            // The relieved staff remain available. Adjust succession order
            // locally, without calling them casualties or changing person IDs.
            w.unit_mut(unit).members.sort_by_key(|&p| p != officer);
            if !matches!(self.run.variant, Variant::Messengers | Variant::Detailed) {
                let net = if self.at == 0 {
                    Some(Net::Infantry)
                } else {
                    let old = self.run.crews[self.watch[home]].members[1];
                    w.person_mut(old).kit.radio.take()
                };
                w.person_mut(operator).kit.radio = net;
            }
            self.watch[home] = c;
            self.assign(c, site(home), RELIEF, 0, vec![], None);
        }
    }

    /// Both directions reference the same immutable slip. A request from
    /// HQ has its own sender sequence, leaving company transmissions paired.
    pub(super) fn transmit(&mut self, from: usize, to: usize, paper: usize) -> bool {
        let sender = self.run.crews[self.watch[from]].members[1];
        let receiver = self.run.crews[self.watch[to]].members[1];
        let w = &mut self.run.world;
        let Some(net) = w
            .person(sender)
            .kit
            .radio
            .filter(|_| w.person(sender).can_act())
        else {
            return false;
        };
        let sequence = &mut self.sequences[sender.0 as usize];
        // The code refers to one immutable company slip. No look-up of
        // the company's current state at the time of reception.
        let msg = Message {
            id: MsgId(w.next_msg),
            sequence: *sequence,
            sender,
            sender_side: w.person(sender).side,
            channel: Channel::Radio { net },
            to: Addressee::Person(receiver),
            content: Content::Code(u8::try_from(paper).expect("120 reports in a shift")),
            emitted_at: w.t,
            origin: w.person(sender).pos,
            duration_s: STEP as f64,
        };
        w.next_msg += 1;
        *sequence += 1;
        self.comms.emit(w, msg);
        true
    }

    pub(super) fn report(&mut self, company: usize) {
        let reading = Reading {
            company,
            at: self.at,
            stock: self.stock[company],
            waiting: self.service[company].len(),
            awaiting_ride: self.rides.get(company).map_or(0, |queue| queue.len()),
            promised: company == LENDER
                && self.run.loan.as_ref().is_some_and(|l| l.accepted.is_some()),
            received: self.received[company],
        };
        let crew = &self.run.crews[self.watch[company]];
        let author = crew.members[0];
        let i = self.run.reports.len();
        let link = if self.transmit(company, HQ, i) {
            Link::Radio
        } else if let Some(c) = self.free(company, Role::Runner) {
            let out = self.walking_time(c, site(HQ));
            self.assign(c, site(HQ), out, out, vec![], Some(i));
            Link::Runner(c)
        } else {
            Link::NoCourier
        };
        self.run.reports.push(Report {
            reading,
            author,
            link,
            arrived: None,
            accepted: false,
        });
    }

    pub(super) fn receive(&mut self) {
        for d in self.comms.step(&mut self.run.world, STEP as f64) {
            let rx = d.received.receipt();
            if rx.quality != Reception::Clear {
                continue;
            }
            let Content::Code(code) = rx.understood else {
                continue;
            };
            let i = usize::from(code);
            let hq = self.run.crews[self.watch[HQ]].members[1];
            if d.receiver == hq {
                let report = &mut self.run.reports[i];
                report.arrived = Some(self.at);
                report.accepted = self.desk.file(i, report.reading);
                if report.accepted {
                    let reading = report.reading;
                    self.consider_loan(i, reading);
                }
            } else if rx.msg.sender == hq
                && d.receiver == self.run.crews[self.watch[LENDER]].members[1]
            {
                self.accept_request(i);
            }
        }
    }
}
