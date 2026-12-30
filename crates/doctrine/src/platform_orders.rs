//! A vehicle crew or gun detachment runs its own drill instead of the infantry order layer.
//! Each man remembers signals he understood, including before he took command.
use crate::util::{current_order, trigger_met};
use rb_core::c2::{Addressee, Channel, Content, Order, Trigger};
use rb_core::control::Observation;

#[derive(Default)]
pub(super) struct PlatformOrders {
    /// A private copy of each signalled order with the time its holder heard the release.
    /// Keeping this by order id prevents an old whistle releasing a later task on the same code.
    released: Vec<Order>,
}

impl PlatformOrders {
    pub fn listen(&mut self, obs: &Observation) {
        let held = &obs.belief.orders;
        self.released.retain(|r| held.iter().any(|o| o.id == r.id));
        for receipt in obs.inbox {
            let Content::Code(code) = receipt.understood else { continue };
            let m = receipt.msg;
            if m.sender == obs.me.id || m.sender_side != obs.me.side || matches!(code, 0 | crate::company::ON_ORDER) { continue }
            // Same scope as the individual drill: a friendly flare, a signal from a leader,
            // or one addressed to our unit. Only the code the man made out can release him.
            let b = obs.billet;
            let leader = Some(m.sender) == b.unit_leader || Some(m.sender) == b.superior;
            let unit = matches!(m.to, Addressee::Unit(u) if u == b.unit || Some(u) == b.parent_unit);
            if m.channel != Channel::Flare && !leader && !unit { continue }
            for o in held {
                if o.trigger != Trigger::OnCode(code) || o.issued_at > m.emitted_at || self.released.iter().any(|r| r.id == o.id) { continue }
                // Rank by first hearing, just as current_order ranks a heard code. The original
                // order in belief and all other holders' copies keep their own trigger.
                self.released.push(Order { trigger: Trigger::AtTime(receipt.at), ..o.clone() });
            }
        }
    }

    /// The usual selector can return a pending order when none is active. Only the fact that
    /// the crew is waiting matters then. Its place, target and fire control are still dormant.
    pub fn select(&self, obs: &Observation) -> (Option<Order>, bool) {
        match current_order(obs, &[&obs.belief.orders, &self.released], &[]) {
            Some(o) if !trigger_met(&o, obs, &[]) => (None, true),
            order => (order, false),
        }
    }
}
