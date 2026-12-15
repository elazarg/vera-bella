use super::*;

#[test]
fn both_parties_reach_the_pickup_before_the_case_changes_hands() {
    let f = simulate(1, Exercise::Relay, Detail::Entity, 120);
    let r = &f.run;
    assert_eq!(r.world.persons.len(), 516);
    assert_eq!(r.world.platforms.len(), 45);
    assert_eq!(r.world.tick, 240);
    assert!(r.world.persons.iter().all(|p| p.kit.weapon.is_none()));
    let duty = |role| {
        r.duties
            .iter()
            .enumerate()
            .find(|(_, d)| r.crews[d.crew].role == role && d.cases == [0])
            .unwrap()
    };
    let (i, aid) = duty(Role::Aid);
    let (j, bearer) = duty(Role::Bearer);
    let first_stop = |id| {
        f.legs
            .iter()
            .find(|l| l.duty == id)
            .unwrap()
            .stopped
            .unwrap()
    };
    assert!(first_stop(i) <= bearer.start as f64);
    assert!(first_stop(j) <= aid.turn.unwrap() as f64);
    assert_eq!(aid.turn, bearer.turn);
    assert_eq!(r.cases[0].times, [0, bearer.start]);
    assert_eq!(aid.end, None);
    assert_eq!(bearer.end, None);
}

#[test]
fn a_loan_uses_the_same_seats_after_relief() {
    let f = run(1, Exercise::Loan, Detail::Timetable);
    let r = &f.run;
    let c = r.loan.as_ref().unwrap().crew.unwrap();
    let trips: Vec<_> = r.duties.iter().filter(|d| d.crew == c).collect();
    assert_eq!(trips.first().unwrap().transfer_to, Some(BORROWER));
    assert!(trips
        .iter()
        .any(|d| d.office == BORROWER && !d.cases.is_empty()));
    assert_eq!(trips.last().unwrap().transfer_to, Some(r.crews[c].home));
    assert!(trips.last().unwrap().start >= RELIEF);
    assert_eq!(r.crews[c].office, r.crews[c].home);
    assert!(f.watches[0].iter().all(|c| !f.watches[1].contains(c)));
}

#[test]
fn transfer_retains_the_manifest_and_needs_onward_transport() {
    let f = run(1, Exercise::Relay, Detail::Timetable);
    let r = &f.run;
    let mut loads = vec![None; r.cases.len()];
    let mut delivered = 0;
    for d in &r.duties {
        match r.crews[d.crew].role {
            Role::Ambulance => {
                for &id in &d.cases {
                    loads[id] = Some(d);
                }
            }
            Role::Shuttle => {
                let first = loads[d.cases[0]].unwrap();
                assert_eq!(first.cases, d.cases);
                assert!(first.turn.unwrap() <= d.start);
                for &id in &d.cases {
                    assert_eq!(r.cases[id].times.get(6).copied(), d.turn);
                    delivered += usize::from(d.turn.is_some());
                }
            }
            _ => {}
        }
    }
    assert!(delivered > 0);
    assert!(r.cases.iter().any(|c| c.times.len() == 6));
    let without = run(1, Exercise::NoDispatch, Detail::Timetable).run;
    assert_eq!(r.cases.len(), without.cases.len());
    assert!(without
        .duties
        .iter()
        .all(|d| without.crews[d.crew].role != Role::Truck));
    assert!(without.frames.last().unwrap().stages[8] < r.frames.last().unwrap().stages[8]);
}

#[test]
fn parked_shuttles_leave_through_lanes_open() {
    let mut s = setup(1, Variant::HalfFleet);
    let places = layout::install(&mut s.run, false);
    for (crew, bay) in s.run.crews.iter().zip(&places) {
        if crew.role != Role::Shuttle {
            continue;
        }
        assert!((bay.start.x - LOAN_X).abs() >= 5.);
        for (other, start) in s.run.crews.iter().zip(&places) {
            if other.enabled && matches!(other.role, Role::Truck | Role::Ambulance) {
                assert!((bay.start.x - start.start.x).abs() >= 5.);
            }
        }
    }
}
