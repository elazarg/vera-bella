//! One physical commitment. An unreturned carrier keeps the issue open,
//! even if an observer can see the load has already reached the post.
use super::*;

pub(super) struct Job {
    pub(super) slip: Slip,
    pub(super) quantity: u32,
    pub(super) bearer: PersonId,
    pub(super) stage: Stage,
}

pub(super) enum Stage {
    Loading(f64),
    Exchange { deadline: f64, handover: Option<(f64, bool)> },
    ToPost { deadline: Option<f64> },
    Issuing(f64),
    Returning { refused: bool },
    Missing,
}

impl Watch {
    pub(super) fn dispatch(&mut self, sim: &mut Sim) {
        let t = sim.w.t;
        if t < self.dispatch_after || self.desk.outstanding.is_some() {
            return;
        }
        let who = self.desk.officer;
        let mut choice = Policy::Oldest;
        if !self.decided {
            self.decided = true;
            if who == self.incoming && free(&sim.w, who) {
                choice = self.policy;
                if let Some(relay) = &mut self.relay {
                    relay.withheld = self.keep_scout;
                }
            } else {
                self.record(
                    t,
                    "refused",
                    self.incoming,
                    None,
                    None,
                    0,
                    "Relief missed the decision. The watch retains control",
                );
            }
        }
        if choice == Policy::Wait {
            self.dispatch_after = t + self.spec.wait_s as f64;
            self.record(
                t,
                "wait",
                who,
                None,
                None,
                0,
                format!("Held the load for {} seconds", self.spec.wait_s),
            );
            return;
        }
        if !free(&sim.w, who)
            || !together(&sim.w, who, self.stores)
            || !free(&sim.w, self.stores)
            || !free(&sim.w, self.carrier)
            || !together(&sim.w, self.carrier, self.stores)
        {
            return;
        }

        if self.desk.stock == 0 {
            while let Some(slip) = self.desk.queue.pop_front() {
                self.record(
                    t,
                    "refused",
                    who,
                    Some(self.stores),
                    Some(slip),
                    0,
                    "No stock left for this request",
                );
            }
            return;
        }
        let slip = match self.desk.choose(who, choice) {
            Ok(Some(slip)) => slip,
            _ if choice == Policy::Oldest => return,
            Err(reason) => {
                self.record(t, "refused", who, None, None, 0, reason);
                self.dispatch_after = t + 1.0;
                return;
            }
            Ok(None) => return,
        };
        let quantity = self.desk.stock.min(self.spec.load);
        self.desk.queue.retain(|s| s.id != slip.id);
        self.desk.outstanding = Some(slip);
        self.job = Some(Job { slip, quantity, bearer: self.carrier, stage: Stage::Loading(t + 4.0) });
        duty(sim, self.stores, "Packing the allocated rounds", None);
        duty(sim, self.carrier, "Collecting the load", None);
        self.record(
            t,
            "assigned",
            who,
            Some(self.carrier),
            Some(slip),
            quantity,
            if quantity < self.spec.load { "Assigned the last partial load" } else { "Assigned a full load" },
        );
        if let Some(mut relay) = self.relay.take() {
            relay.attach(self, sim, slip);
            self.relay = Some(relay);
        }
    }

    pub(super) fn advance_load(&mut self, sim: &mut Sim) {
        let Some(mut j) = self.job.take() else { return };
        let t = sim.w.t;
        if let Some(mut relay) = self.relay.take() {
            let held = relay.check_trip(self, sim, &mut j);
            self.relay = Some(relay);
            if held {
                self.job = Some(j);
                return;
            }
        }
        let (c, slip, n) = (j.bearer, j.slip, j.quantity);
        let post = &self.posts[slip.post];
        let leader = post.leader;
        if !matches!(j.stage, Stage::Missing) && !present(&sim.w, c) {
            // The escort carries personal ammunition too. An unissued load
            // is still at stores, and a signed receipt carries no rounds.
            let cargo = match j.stage {
                Stage::Loading(_) | Stage::Returning { refused: false } => 0,
                _ => n.min(spare(&sim.w, c)),
            };
            self.record(
                t,
                "interrupted",
                c,
                None,
                Some(slip),
                cargo,
                "Carrier lost. No receipt returned",
            );
            j.stage = Stage::Missing;
        } else {
            match j.stage {
                Stage::Loading(ready)
                    if t >= ready
                        && together(&sim.w, c, self.stores)
                        && free(&sim.w, self.stores)
                        && free(&sim.w, c) =>
                {
                    let before = spare(&sim.w, c);
                    sim.apply(self.stores, Act::GiveRounds { to: c, n, s: 0.0 });
                    let sent = spare(&sim.w, c).saturating_sub(before);
                    if sent == 0 {
                        self.record(
                            t,
                            "interrupted",
                            self.stores,
                            Some(c),
                            Some(slip),
                            0,
                            "Load could not be issued",
                        );
                        j.stage = Stage::Missing;
                    } else {
                        self.desk.stock -= sent;
                        j.quantity = sent;
                        j.stage = Stage::ToPost { deadline: None };
                        duty(sim, self.stores, "Guarding the ammunition stock", None);
                        if let Some(gate) =
                            self.relay.as_ref().filter(|r| c == self.carrier && r.paired(slip))
                        {
                            j.stage = gate.depart(sim, c);
                        } else {
                            duty(sim, c, "Bringing rounds to the post", Some(post.rendezvous()));
                        }
                        self.record(
                            t,
                            "loaded",
                            c,
                            Some(self.stores),
                            Some(slip),
                            sent,
                            "Loaded and left stores",
                        );
                    }
                }
                Stage::ToPost { .. } if together(&sim.w, c, leader) && free(&sim.w, c) => {
                    sim.apply(c, Act::Stop);
                    duty(sim, c, "Passing rounds to the post leader", None);
                    j.stage = Stage::Issuing(t + 3.0);
                }
                Stage::ToPost { deadline } if sim.w.person(c).pos.dist_le(post.at, 2.5) => {
                    // Neither the carrier nor HQ knows where an absent
                    // recipient has gone. Wait at the agreed rendezvous.
                    let until = deadline.unwrap_or(t + 8.0);
                    if t < until {
                        j.stage = Stage::ToPost { deadline: Some(until) };
                    } else {
                        j.stage = Stage::Returning { refused: true };
                        duty(sim, c, "Returning an unclaimed load", Some(self.home));
                        self.record(
                            t,
                            "interrupted",
                            c,
                            None,
                            Some(slip),
                            n,
                            "No handover at the post. Bringing the load back",
                        );
                    }
                }
                Stage::Issuing(_) if !together(&sim.w, c, leader) => {
                    // The handover has to start again when both are in reach.
                    j.stage = Stage::ToPost { deadline: None };
                    duty(sim, c, "Waiting at the rendezvous", Some(post.at));
                }
                Stage::Issuing(ready) if t >= ready && free(&sim.w, c) => {
                    let before = spare(&sim.w, c);
                    sim.apply(c, Act::GiveRounds { to: leader, n, s: 0.0 });
                    let given = before - spare(&sim.w, c);
                    if given > 0 {
                        j.stage = Stage::Returning { refused: false };
                        j.quantity = given;
                        let post = &mut self.posts[slip.post];
                        post.issued = post.empty.then_some((slip, t));
                        post.empty = false;
                        post.open = None;
                        duty(sim, c, "Returning the signed receipt", Some(self.home));
                        self.record(
                            t,
                            "delivered",
                            c,
                            Some(leader),
                            Some(slip),
                            given,
                            "Rounds handed over. Receipt signed at the post",
                        );
                    }
                }
                Stage::Returning { refused }
                    if together(&sim.w, c, self.clerk)
                        && together(&sim.w, self.clerk, self.desk.officer)
                        && together(&sim.w, c, self.stores)
                        && free(&sim.w, c)
                        && free(&sim.w, self.clerk) =>
                {
                    sim.apply(c, Act::Stop);
                    if refused {
                        let before = spare(&sim.w, self.stores);
                        sim.apply(c, Act::GiveRounds { to: self.stores, n, s: 0.0 });
                        let returned = spare(&sim.w, self.stores).saturating_sub(before);
                        if returned == 0 {
                            self.job = Some(j);
                            return;
                        }
                        self.desk.stock += returned;
                        self.record(
                            t,
                            "returned",
                            c,
                            Some(self.stores),
                            Some(slip),
                            returned,
                            "Unused rounds returned to stores",
                        );
                    } else {
                        self.record(
                            t,
                            "receipt",
                            self.clerk,
                            Some(c),
                            Some(slip),
                            n,
                            "Signed receipt entered at headquarters",
                        );
                    }
                    self.desk.outstanding = None;
                    duty(sim, c, "Ready for a load", None);
                    self.record(
                        t,
                        "released",
                        self.desk.officer,
                        Some(c),
                        Some(slip),
                        0,
                        "Carrier released for another task",
                    );
                    self.dispatch_after = t + 1.0;
                    return;
                }
                _ => {}
            }
        }
        self.job = Some(j);
    }

    pub(super) fn check_reserve(&mut self, sim: &mut Sim) {
        let t = sim.w.t;
        let unit = self.reserve.unit;
        if let Some((id, slip, pos)) = self.reserve.order {
            for (k, &member) in sim.w.unit(unit).members.iter().enumerate() {
                if self.relay.as_ref().is_some_and(|r| r.detached(member)) {
                    continue;
                }
                let p = sim.w.person(member);
                let station = duties::place(pos, self.posts[slip.post].facing, k);
                if !self.reserve.joined.contains(&member)
                    && present(&sim.w, member)
                    && p.pos.dist_le(station, 2.5)
                    && p.belief.orders.iter().any(|o| o.id == id)
                {
                    self.reserve.joined.push(member);
                    self.record(
                        t,
                        "joined",
                        member,
                        Some(self.posts[slip.post].leader),
                        Some(slip),
                        0,
                        "Reserve reached the post",
                    );
                }
            }
            return;
        }
        // A second, known need must exist before the officer commits the
        // reserve. The post is the briefed location, never a remote lookup.
        let Some(load) = self.desk.outstanding else { return };
        let Some(&slip) = self.desk.queue.iter().find(|s| s.post != load.post) else { return };
        let officer = self.desk.officer;
        if !free(&sim.w, officer) {
            return;
        }
        let post = &self.posts[slip.post];
        let facing = post.facing;
        let pos = post.at + V2::from_angle(facing + std::f64::consts::FRAC_PI_2) * 3.0;
        let id = 0xBA77_0000 + slip.id as u64;
        let order = Order {
            id,
            issuer: officer,
            to: unit,
            task: Task::Defend { pos, facing },
            trigger: Trigger::Now,
            issued_at: t,
            fire_at_will: true,
        };
        let before = sim.w.next_msg;
        sim.apply(
            officer,
            Act::Say {
                channel: Channel::Voice { shout: false },
                to: Addressee::Unit(unit),
                content: Content::Order(order),
            },
        );
        if before == sim.w.next_msg {
            return;
        }
        self.reserve.order = Some((id, slip, pos));
        self.record(
            t,
            "reserve",
            officer,
            Some(sim.w.unit(unit).members[0]),
            Some(slip),
            0,
            "Ordered the reserve to cover the waiting post",
        );
    }
}
