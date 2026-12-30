//! One rifleman is available on loan for the first issue. Neither the
//! reserve nor the desk gets a remote picture of the run. Both travellers
//! know the exchange point and the time to abandon a missed rendezvous.
use super::transport::{Job, Stage};
use super::*;
use rb_core::control::Controller;
use rb_core::person::{NerveState, Posture};

pub(super) struct Detail {
    escort: PersonId,
    at: V2,
    /// Effective only once a serving officer made the decision.
    pub(super) withheld: bool,
    first: Option<Slip>,
    reserve: Option<Box<dyn Controller>>,
    lost: bool,
    returning: Option<PersonId>,
    held: [bool; 2],
}

fn exposed(w: &World, id: PersonId) -> bool {
    let nerve = &w.person(id).nerve;
    nerve.state != NerveState::Steady || w.t - nerve.last_struck_t < 3.0
}

impl Detail {
    pub(super) fn new(escort: PersonId, at: V2) -> Self {
        Self {
            escort,
            at,
            withheld: false,
            first: None,
            reserve: None,
            lost: false,
            returning: None,
            held: [false; 2],
        }
    }

    pub(super) fn detached(&self, id: PersonId) -> bool {
        self.escort == id && self.reserve.is_some()
    }

    pub(super) fn paired(&self, slip: Slip) -> bool {
        self.first == Some(slip) && self.reserve.is_some() && !self.lost
    }

    pub(super) fn attach(&mut self, watch: &mut Watch, sim: &mut Sim, slip: Slip) {
        if self.first.is_some() {
            return;
        }
        self.first = Some(slip);
        let (q, e) = (watch.stores, self.escort);
        // This is a restriction on the loan. The scout still needs to
        // hear the squad's order and the carrier keeps all safety checks.
        if self.withheld {
            watch.record(
                sim.w.t,
                "scout_kept",
                watch.desk.officer,
                Some(e),
                Some(slip),
                0,
                "Kept the scout with the reserve. The carrier has the full run",
            );
            return;
        }
        if !together(&sim.w, q, e) || !free(&sim.w, e) {
            watch.record(
                sim.w.t,
                "escort_lost",
                e,
                Some(q),
                Some(slip),
                0,
                "No escort available at stores. The carrier has the full run",
            );
            return;
        }
        self.reserve = Some(duties::suspend(sim, e, "Reporting for the ammunition relay"));
        watch.record(
            sim.w.t,
            "escort",
            q,
            Some(e),
            Some(slip),
            0,
            "Quartermaster drew one rifleman from the reserve for this trip",
        );
    }

    pub(super) fn depart(&self, sim: &mut Sim, carrier: PersonId) -> Stage {
        let distance = sim.w.person(carrier).pos.dist(self.at);
        duty(sim, carrier, "Bringing the load to the exchange", Some(self.at));
        duty(sim, self.escort, "Escorting the load to the exchange", Some(self.escort_at()));
        Stage::Exchange { deadline: sim.w.t + distance / 1.7 + 14.0, handover: None }
    }

    fn escort_at(&self) -> V2 {
        self.at + V2::new(1.3, 0.0)
    }

    // Each member stops and restarts independently on their own nerve
    // and nearby impacts. An observer can see the halt in the duty log.
    fn hold(
        &mut self,
        watch: &mut Watch,
        sim: &mut Sim,
        who: PersonId,
        slip: Slip,
        task: &'static str,
        to: Option<V2>,
    ) -> bool {
        if !present(&sim.w, who) {
            return false;
        }
        let held = &mut self.held[(who == self.escort) as usize];
        if exposed(&sim.w, who) {
            if !*held {
                *held = true;
                sim.apply(who, Act::Stop);
                duty(sim, who, "Taking cover under fire", None);
                watch.record(sim.w.t, "halt", who, None, Some(slip), 0, "Under fire. Took cover");
            }
            if free(&sim.w, who) && sim.w.person(who).posture != Posture::Prone {
                sim.apply(who, Act::Posture(Posture::Prone));
            }
        } else if *held && free(&sim.w, who) {
            *held = false;
            duty(sim, who, task, to);
            watch.record(sim.w.t, "continue", who, None, Some(slip), 0, "Resumed the ammunition run");
        }
        *held
    }

    pub(super) fn check_trip(&mut self, watch: &mut Watch, sim: &mut Sim, job: &mut Job) -> bool {
        let (c, slip) = (job.bearer, job.slip);
        let (task, to) = match job.stage {
            Stage::Loading(_) => ("Collecting the load", None),
            Stage::Exchange { .. } => ("Bringing the load to the exchange", Some(self.at)),
            Stage::ToPost { .. } => {
                ("Bringing rounds to the post", Some(watch.posts[slip.post].rendezvous()))
            }
            Stage::Issuing(_) => ("Passing rounds to the post leader", None),
            Stage::Returning { .. } => ("Returning to headquarters", Some(watch.home)),
            Stage::Missing => return false,
        };
        let held = self.hold(watch, sim, c, slip, task, to);
        // An officer can reserve the detail while it is sheltering. The
        // quartermaster needs four clear seconds together to pack and issue.
        match &mut job.stage {
            Stage::Exchange { .. } => {
                self.exchange(watch, sim, job, held);
                true
            }
            Stage::Loading(ready) => {
                let (q, e) = (watch.stores, self.escort);
                let backup = c != e && self.paired(slip);
                let waiting = backup && self.hold(watch, sim, e, slip, "Preparing to escort the load", None);
                if !present(&sim.w, q) {
                    job.stage = Stage::Missing;
                    watch.record(
                        sim.w.t,
                        "interrupted",
                        q,
                        Some(c),
                        Some(slip),
                        0,
                        "Quartermaster unavailable. No rounds left stores",
                    );
                } else if held || waiting || exposed(&sim.w, q) {
                    *ready = sim.w.t + sim.w.dt + 4.0;
                } else if backup
                    && !present(&sim.w, c)
                    && together(&sim.w, e, q)
                    && free(&sim.w, e)
                    && free(&sim.w, q)
                {
                    // The carrier failed to collect the issue. There is
                    // still no stock on the road, so restart at stores.
                    job.bearer = e;
                    *ready = sim.w.t + 4.0;
                    duty(sim, e, "Collecting the load in place of the carrier", None);
                    watch.record(
                        sim.w.t,
                        "takeover",
                        e,
                        Some(c),
                        Some(slip),
                        0,
                        "Quartermaster reassigned the unissued load to the escort",
                    );
                } else {
                    return false;
                }
                true
            }
            Stage::Issuing(ready) if held => {
                *ready = sim.w.t + sim.w.dt + 3.0;
                true
            }
            _ => held,
        }
    }

    fn exchange(&mut self, watch: &mut Watch, sim: &mut Sim, job: &mut Job, held: bool) {
        let Stage::Exchange { deadline, handover } = &mut job.stage else { return };
        let (t, e, c, slip) = (sim.w.t, self.escort, job.bearer, job.slip);
        let waiting =
            self.hold(watch, sim, e, slip, "Escorting the load to the exchange", Some(self.escort_at()));
        let post = watch.posts[slip.post].rendezvous();
        if t >= *deadline {
            // A late escort does not follow a remote position or receive
            // an invented report about the carrier. Each has a fallback.
            if present(&sim.w, c) && !held {
                duty(sim, c, "Taking the load straight to the post", Some(post));
            }
            if present(&sim.w, e) && !waiting {
                duty(sim, e, "Missed the exchange. Returning to stores", Some(watch.home));
            }
            self.returning = Some(e);
            job.stage = Stage::ToPost { deadline: None };
            watch.record(
                t,
                "interrupted",
                c,
                Some(e),
                Some(slip),
                job.quantity,
                "Exchange closed without a handover. No change of custody",
            );
            return;
        }
        let carrier = sim.w.person(c);
        let near = carrier.pos.dist_le(sim.w.person(e).pos, 2.5);
        // A casualty's personal clip stays put. Captured or absent men
        // cannot be searched, even if their last position is in reach.
        let rescue = near && carrier.is_casualty() && !carrier.out_of_action;
        let meeting = near && carrier.pos.dist_le(self.at, 2.5) && free(&sim.w, c);
        if waiting || held || !free(&sim.w, e) || !(meeting || rescue) {
            *handover = None;
            return;
        }
        if handover.is_none_or(|(_, was_rescue)| was_rescue != rescue) {
            sim.apply(e, Act::Stop);
            duty(sim, e, "Collecting the forward load", None);
            if !rescue {
                sim.apply(c, Act::Stop);
                duty(sim, c, "Passing the load to the reserve escort", None);
            }
            *handover = Some((t + if rescue { 5.0 } else { 3.0 }, rescue));
            return;
        }
        if t < handover.unwrap().0 || spare(&sim.w, c) < job.quantity {
            return;
        }
        let n = job.quantity;
        let before = spare(&sim.w, e);
        if rescue {
            sim.apply(e, Act::TakeRounds { from: c, n, s: 0.0 });
        } else {
            sim.apply(c, Act::GiveRounds { to: e, n, s: 0.0 });
        }
        if spare(&sim.w, e).saturating_sub(before) != n {
            return;
        }
        job.bearer = e;
        job.stage = Stage::ToPost { deadline: None };
        duty(sim, e, "Carrying the forward load to the post", Some(post));
        if !rescue {
            self.returning = Some(c);
            duty(sim, c, "Returning from the exchange", Some(watch.home));
        }
        let (kind, text) = if rescue {
            ("takeover", "Escort recovered the assigned load beside the fallen carrier")
        } else {
            ("relay", "Escort took the load for the forward leg")
        };
        watch.record(t, kind, e, Some(c), Some(slip), n, text);
    }

    pub(super) fn check_return(&mut self, watch: &mut Watch, sim: &mut Sim) {
        let Some(slip) = self.first else { return };
        let (q, e) = (watch.stores, self.escort);
        if self.detached(e) && !self.lost && !present(&sim.w, e) {
            self.lost = true;
            watch.record(sim.w.t, "escort_lost", e, None, Some(slip), 0, "Reserve escort out of action");
        }
        // The unloaded member has an independent trip back. A halt on
        // that leg cannot hold up a receipt brought by the other member.
        if let Some(id) = self.returning {
            let held = self.hold(watch, sim, id, slip, "Returning to stores", Some(watch.home));
            if id != e && !held && together(&sim.w, q, id) && free(&sim.w, id) {
                self.returning = None;
                sim.apply(id, Act::Stop);
                duty(sim, id, "Back at stores", None);
            }
        }
        let finished = self.returning == Some(e) || watch.desk.outstanding != Some(slip);
        if self.reserve.is_some()
            && finished
            && together(&sim.w, q, e)
            && free(&sim.w, e)
            && free(&sim.w, q)
            && !exposed(&sim.w, e)
            && !exposed(&sim.w, q)
        {
            if self.returning == Some(e) {
                sim.apply(e, Act::Stop);
                self.returning = None;
            }
            sim.controllers[e.0 as usize] = self.reserve.take().unwrap();
            watch.record(
                sim.w.t,
                "escort_released",
                q,
                Some(e),
                Some(slip),
                0,
                "Quartermaster released the escort back to the reserve",
            );
        }
    }
}
