//! Arrivals and cued orders (rb-core `arrival`, docs/11 §2.7): every tick, the cues not yet met
//! are checked against the field; a met cue puts its waiting men and vehicles on the field where
//! the file built them and gives its orders. Nothing here runs in a world without cues.
use super::Sim;
use rb_core::arrival::HOLD_OFFSET_M;
use rb_core::events::Event;
use rb_core::V2;

impl Sim {
    /// Remember unread events before a tick or before a streaming host frees the log.
    /// Cue timing and the presence of people on the field change only in `arrivals`.
    pub(crate) fn latch_arrival_events(&mut self) {
        // Conditions read from the event log (`fired_on`, `breached`, K7): the events since the
        // last tick, each latched once seen.
        let n = self.w.log.events.len();
        if self.w.arrivals.log_seen > n { self.w.arrivals.log_seen = 0; } // (a streaming host cleared the log)
        if self.w.arrivals.log_seen < n {
            let from = self.w.arrivals.log_seen;
            self.w.arrivals.log_seen = n;
            let mut cues = std::mem::take(&mut self.w.arrivals.cues);
            for q in cues.iter_mut().filter(|q| q.met_at.is_none() && q.when.iter().any(|c| c.from_log())) {
                q.seen.resize(q.when.len(), false);
                for e in &self.w.log.events[from..n] {
                    for (j, c) in q.when.iter().enumerate() {
                        if !q.seen[j] && c.from_log() && c.seen_in(e, &self.w) { q.seen[j] = true; }
                    }
                }
            }
            self.w.arrivals.cues = cues;
        }
    }

    pub(crate) fn arrivals(&mut self) {
        let t = self.w.t;
        let mut met = false;
        self.latch_arrival_events();
        for k in 0..self.w.arrivals.cues.len() {
            if self.w.arrivals.cues[k].met_at.is_some() { continue }
            let q = &self.w.arrivals.cues[k];
            if q.when.iter().enumerate().all(|(j, c)| if c.from_log() { q.seen.get(j).copied().unwrap_or(false) } else { c.holds(&self.w) }) {
                self.w.arrivals.cues[k].met_at = Some(t);
                met = true;
            }
        }
        // A waiting man stays where he is held: nothing that moves men in bulk (a coarse
        // element's members put in their slots, a formation closing up) brings him on early.
        for a in &self.w.arrivals.list {
            if a.arrived_at.is_some() { continue }
            for &(id, at) in &a.persons {
                let p = &mut self.w.persons[id.0 as usize];
                p.pos = at + V2::new(HOLD_OFFSET_M, HOLD_OFFSET_M);
                p.vel = V2::ZERO;
                p.move_to = None;
            }
            for &(id, at) in &a.platforms { self.w.platforms[id.0 as usize].pos = at + V2::new(HOLD_OFFSET_M, HOLD_OFFSET_M); }
        }
        if !met { return }
        let cues: Vec<bool> = self.w.arrivals.cues.iter().map(|c| c.met_at.is_some()).collect();
        // The waiting men and vehicles enter, each exactly where the file put him.
        for k in 0..self.w.arrivals.list.len() {
            let a = &self.w.arrivals.list[k];
            if a.arrived_at.is_some() || !cues[a.cue] { continue }
            let (ps, pls) = (a.persons.clone(), a.platforms.clone());
            self.w.arrivals.list[k].arrived_at = Some(t);
            for (id, at) in ps {
                let p = self.w.person_mut(id);
                p.pos = at;
                p.vel = V2::ZERO;
                p.move_to = None;
                self.w.arrivals.held[id.0 as usize] = false;
            }
            for (id, at) in pls { self.w.platform_mut(id).pos = at; }
        }
        // Orders on a cue: issued now, so the latest in force (rb-doctrine `util::effective`).
        for k in 0..self.w.arrivals.orders.len() {
            let o = &self.w.arrivals.orders[k];
            if o.given_at.is_some() || !cues[o.cue] { continue }
            let (mut ord, holders) = (o.order.clone(), o.holders.clone());
            self.w.arrivals.orders[k].given_at = Some(t);
            ord.issued_at = t;
            self.w.unit_mut(ord.to).orders.push(ord.clone());
            for h in holders {
                self.w.person_mut(h).belief.orders.push(ord.clone());
                self.w.log.push(Event::OrderGivenOnCue { t, who: h, order: ord.id, task: ord.task.describe() });
            }
        }
    }
}
