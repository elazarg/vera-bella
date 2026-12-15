use super::*;
use rb_core::org::Echelon;

#[test]
fn watches_really_exchange_the_offices_and_sets() {
    let r = run(1, Variant::Normal);
    assert_eq!(
        rb_data::org::echelon("battalion", "test").unwrap(),
        Echelon::Battalion
    );
    assert_eq!(r.world.persons.len(), 460);
    let staff = &r.world.units[0];
    assert_eq!(staff.echelon, Echelon::Battalion);
    assert_eq!(staff.members.len(), 42);
    let mut counts = vec![];
    for &company in &staff.children {
        let u = r.world.unit(company);
        assert_eq!(u.echelon, Echelon::Company);
        let mut n = u.members.len();
        for &child in &u.children {
            let p = r.world.unit(child);
            assert_eq!((p.parent, p.echelon), (Some(company), Echelon::Platoon));
            n += p.members.len();
        }
        counts.push(n);
    }
    assert_eq!(counts, [102, 102, 102, 112]);
    assert_ne!(r.frames[59].officer, r.frames[60].officer);
    assert_eq!(r.world.unit_leader(staff.id), Some(r.frames[60].officer));
    let mut roster = vec![0; 460];
    for c in &r.crews {
        for &id in &c.members {
            roster[id.0 as usize] += 1;
            let p = r.world.person(id);
            assert!(p.kit.weapon.is_none());
            assert!(p.physio.energy_kj > 0.);
            let watch = c.role == Role::Watch
                && id == c.members[1]
                && r.world.unit_leader(p.unit) == Some(c.members[0]);
            assert_eq!(p.kit.radio.is_some(), watch);
        }
    }
    assert_eq!(roster, vec![1; 460]);
    assert!(r.frames[60].papers.iter().all(Option::is_some));
    assert!(r.frames[60]
        .papers
        .iter()
        .flatten()
        .all(|&id| r.reports[id].reading.at < RELIEF));
}

#[test]
fn cases_crews_stores_and_reports_reconcile() {
    for variant in Variant::ALL {
        let r = run(1, variant);
        let mut free = vec![0; r.crews.len()];
        let mut work = vec![vec![]; r.cases.len()];
        for duty in &r.duties {
            let role = r.crews[duty.crew].role;
            assert!(
                free[duty.crew] <= duty.start
                    && duty.start < duty.turn.unwrap_or(u32::MAX)
                    && duty.turn.unwrap_or(u32::MAX) <= duty.end.unwrap_or(u32::MAX)
            );
            free[duty.crew] = duty.end.unwrap_or(u32::MAX);
            if role == Role::Ambulance && duty.transfer_to.is_none() {
                assert!((1..=4).contains(&duty.cases.len()));
            }
            if role == Role::Truck {
                let paper = &r.reports[duty.paper.unwrap()];
                assert!(paper.accepted && paper.arrived.unwrap() <= duty.start);
                assert_eq!(site(paper.reading.company), duty.to);
                assert_eq!(
                    r.frames[(duty.start / 60) as usize].papers[paper.reading.company],
                    duty.paper
                );
            }
            for &id in &duty.cases {
                let case = &r.cases[id];
                let k = work[id].len();
                assert_eq!(
                    role,
                    [Role::Bearer, Role::Intake, Role::Ambulance, Role::Clear][k]
                );
                assert_eq!(case.times[k * 2 + 1], duty.start);
                let t = if role == Role::Bearer {
                    duty.end.unwrap()
                } else {
                    duty.turn.unwrap()
                };
                assert_eq!(
                    case.times.get(k * 2 + 2).copied(),
                    (t <= CLOSE).then_some(t)
                );
                work[id].push(duty.crew);
            }
        }
        for (i, c) in r.cases.iter().enumerate() {
            assert!(c.times.is_sorted());
            assert_eq!(c.times.len() / 2, work[i].len());
        }
        for frame in &r.frames {
            let mut stock = INITIAL;
            let mut road = 0;
            let mut staff = 0;
            for d in r.duties.iter().filter(|d| d.start <= frame.at) {
                let crew = &r.crews[d.crew];
                if frame.at < d.end.unwrap_or(u32::MAX) {
                    staff += crew.members.len();
                }
                match crew.role {
                    Role::Truck => {
                        stock[HQ] -= LOAD;
                        if frame.at < d.turn.unwrap() {
                            road += LOAD;
                        } else {
                            stock[r.reports[d.paper.unwrap()].reading.company] += LOAD;
                        }
                    }
                    Role::Intake | Role::Clear => stock[crew.home] -= 1,
                    _ => {}
                }
            }
            assert_eq!(
                (frame.stock, frame.in_transit, frame.on_duty),
                (stock, road, staff)
            );
            assert_eq!(
                frame.stages.iter().sum::<usize>(),
                r.cases.iter().filter(|c| c.times[0] <= frame.at).count()
            );
            for (company, &paper) in frame.papers.iter().enumerate() {
                let latest = r.reports.iter().rposition(|p| {
                    p.reading.company == company && p.arrived.is_some_and(|t| t <= frame.at)
                });
                assert_eq!(paper, latest);
            }
        }
    }
}

#[test]
fn a_messenger_has_to_arrive_and_return() {
    let r = run(1, Variant::Messengers);
    assert!(r.frames[1].papers.iter().all(Option::is_none));
    assert!(r.frames[1].stages[1] > 0);
    assert!(r.reports.iter().any(|p| p.link == Link::NoCourier));
    for (i, p) in r.reports.iter().enumerate() {
        if let Link::Runner(c) = p.link {
            let d = r
                .duties
                .iter()
                .find(|d| d.crew == c && d.paper == Some(i))
                .unwrap();
            assert!(d.turn.unwrap() > d.start && d.end > d.turn);
            assert_eq!(p.arrived, d.turn.filter(|t| *t <= CLOSE));
        } else {
            assert!(p.arrived.is_none());
        }
    }
}

#[test]
fn workload_is_paired_and_the_full_ledger_replays() {
    let first = run(7, Variant::Normal);
    let repeat = run(7, Variant::Normal);
    assert_eq!(first.duties, repeat.duties);
    assert_eq!(first.reports, repeat.reports);
    assert_eq!(first.cases, repeat.cases);
    assert_eq!(first.frames, repeat.frames);
    let demand = |r: &Run| {
        r.cases
            .iter()
            .map(|c| (c.times[0], c.company))
            .collect::<Vec<_>>()
    };
    for variant in Variant::ALL {
        let r = run(7, variant);
        assert_eq!(demand(&first), demand(&r));
        if variant == Variant::NoDispatch {
            assert!(r.frames.iter().all(|f| f.stock[HQ] == INITIAL[HQ]));
            assert!(r.frames.last().unwrap().stages[8] <= INITIAL[CLEAR] as usize);
        }
    }
}

#[test]
fn detailed_couriers_use_their_own_round_trips() {
    let r = run(1, Variant::Detailed);
    let mut arrivals = [0; 4];
    for d in &r.duties {
        let crew = &r.crews[d.crew];
        if crew.role != Role::Runner {
            continue;
        }
        let report = &r.reports[d.paper.unwrap()];
        assert_eq!(report.link, Link::Runner(d.crew));
        assert_eq!(report.arrived, d.turn);
        if let Some(t) = d.turn {
            arrivals[crew.home] += 1;
            assert!(t > d.start && t <= CLOSE);
            assert!(d.end.is_none_or(|end| end > t && end <= CLOSE));
        } else {
            assert!(d.end.is_none());
        }
    }
    assert!(arrivals.iter().all(|&n| n > 2));
    for crew in r
        .crews
        .iter()
        .filter(|c| c.role == Role::Runner && c.active.is_none())
    {
        assert!(r.world.person(crew.members[0]).pos.dist(site(crew.home)) <= 1.);
    }
}

#[test]
fn loan_requires_a_queue_report_and_clear_receipt_and_preserves_radio_draws() {
    let mut exercised = (false, false, false);
    for seed in 1..=16 {
        let control = run(seed, Variant::HalfFleet);
        let r = run(seed, Variant::HalfLoan);
        let loan = r.loan.as_ref().unwrap();
        // Only HQ sends extra messages. The companies' clocks, operators and
        // reception draws must be paired, even when their queue lengths change.
        for (a, b) in r.reports.iter().zip(&control.reports) {
            assert_eq!(
                (a.author, a.reading.at, a.arrived),
                (b.author, b.reading.at, b.arrived)
            );
        }
        let first = loan.requests.iter().find_map(|q| q.arrived);
        assert_eq!(loan.accepted, first);
        let ack = r
            .reports
            .iter()
            .filter(|p| p.reading.promised)
            .find_map(|p| p.arrived);
        for q in &loan.requests {
            let p = &r.reports[q.paper];
            assert!(p.accepted && p.arrived == Some(q.sent) && p.reading.company == BORROWER);
            assert!(p.reading.awaiting_ride >= 4 && ack.is_none_or(|t| t > q.sent));
            if let Some(t) = q.arrived {
                assert_eq!(t, q.sent + STEP);
            } else {
                exercised.0 = true;
            }
        }
        for p in &r.reports {
            assert_eq!(
                p.reading.promised,
                p.reading.company == LENDER && first.is_some_and(|t| t <= p.reading.at)
            );
        }
        let trips: Vec<_> = r
            .duties
            .iter()
            .filter(|d| d.transfer_to.is_some())
            .collect();
        if let Some(c) = loan.crew {
            assert!(first.is_some_and(|t| t <= trips[0].start));
            let crew = &r.crews[c];
            assert!(crew.enabled && crew.home == LENDER && crew.office == LENDER);
            assert_eq!(crew.members, control.crews[c].members);
            assert_eq!(trips.len(), 2);
            for (d, (from, to)) in trips.iter().zip([(LENDER, BORROWER), (BORROWER, LENDER)]) {
                assert_eq!((d.crew, d.office, d.transfer_to), (c, from, Some(to)));
                assert_eq!(d.to, site(to));
                assert_eq!(d.turn, Some(d.start + TRANSFER));
                assert_eq!(d.end, d.turn);
                assert!(d.cases.is_empty());
            }
            let mut ready = RELIEF;
            for d in r
                .duties
                .iter()
                .filter(|d| d.crew == c && d.office == BORROWER && d.transfer_to.is_none())
            {
                assert!(d.start >= trips[0].end.unwrap() && d.start < RELIEF);
                assert!(d.cases.iter().all(|&id| r.cases[id].company == BORROWER));
                ready = ready.max(d.end.unwrap());
                exercised.1 = true;
            }
            assert_eq!(trips[1].start, ready);
            exercised.2 |= ready > RELIEF;
        } else {
            assert!(trips.is_empty());
        }
        for d in &r.duties {
            let c = &r.crews[d.crew];
            assert!(c.enabled);
            if c.home != d.office {
                assert_eq!(loan.crew, Some(d.crew));
            }
        }
    }
    assert_eq!(
        exercised,
        (true, true, true),
        "lost request, borrowed trip, deferred recall"
    );
}

#[test]
fn no_need_means_no_extra_trips_or_changes_in_custody() {
    // A few isolated jobs leave seats free. Being allowed to lend does
    // not itself mobilise anyone, even if the receiving office has work.
    let jobs = VecDeque::from([(0, BORROWER), (600, LENDER), (900, BORROWER)]);
    let r = run_jobs(1, Variant::Loan, jobs.clone());
    let base = run_jobs(1, Variant::Normal, jobs);
    assert!(r.loan.as_ref().unwrap().requests.is_empty());
    assert_eq!(r.duties, base.duties);
    assert_eq!(r.frames, base.frames);
    assert_eq!(r.cases, base.cases);
}

#[test]
fn the_borrowed_crew_uses_actual_stops_for_custody_and_return() {
    let reference = run(1, Variant::HalfLoan);
    let r = run_moving(1, Variant::HalfLoan);
    let j = r.journey.as_ref().unwrap();
    assert_eq!(reference.loan, r.loan);
    assert_eq!(Some(j.crew), r.loan.as_ref().unwrap().crew);
    assert_eq!(r.crews[j.crew].members, reference.crews[j.crew].members);
    assert_eq!(r.world.persons.len(), reference.world.persons.len());
    assert_ne!(r.frames[59].officer, r.frames[60].officer);
    assert_eq!(r.reports.len(), reference.reports.len());
    for (a, b) in r.reports.iter().zip(&reference.reports) {
        assert_eq!(
            (a.author, a.reading.at, a.arrived),
            (b.author, b.reading.at, b.arrived)
        );
    }
    let (first, last) = (j.legs.first().unwrap(), j.legs.last().unwrap());
    assert_eq!((first.to, last.to), (BORROWER, LENDER));
    assert_ne!(r.duties[first.duty].end, Some(first.start + TRANSFER));
    assert!(last.start >= RELIEF);
    assert!(j.legs.iter().any(|l| l.to == CLEAR));
    for pair in j.positions.windows(2) {
        let [(t, p), (next, q)] = pair else {
            unreachable!()
        };
        assert_eq!(*next, t + STEP);
        assert!(p.dist(*q) <= SPEED * STEP as f64 + 1e-6);
    }
    for leg in &j.legs {
        let d = &r.duties[leg.duty];
        assert_eq!(d.crew, j.crew);
        let time = if leg.to == CLEAR { d.turn } else { d.end }.unwrap();
        let stopped = leg.stopped.unwrap();
        assert!(((time - STEP) as f64) < stopped && stopped <= time as f64 + 1e-6);
        let (_, p) = j.positions.iter().find(|(t, _)| *t == time).unwrap();
        assert!(p.dist(site(leg.to)) <= 2.);
        if leg.to == CLEAR {
            assert!(d.start < RELIEF);
            for &id in &d.cases {
                assert_eq!(r.cases[id].times[5..7], [d.start, time]);
                assert_eq!(r.duties.iter().filter(|x| r.crews[x.crew].role == Role::Ambulance && x.cases.contains(&id)).count(), 1);
            }
        }
    }
    assert_eq!(
        j.positions.last().unwrap().0,
        r.duties[last.duty].end.unwrap()
    );
}
