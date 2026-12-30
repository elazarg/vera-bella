use rb_core::PersonId;
use rb_sim::battalion::relief::{validate_choices, Policy, Record, Watch, KEEP_SCOUT};
use rb_sim::{
    experiment::Experiment,
    scenario::{find, ScenarioConfig},
    Sim,
};

fn exercise(name: &str, seed: u64, variant: &str) -> (Experiment, Sim) {
    let sc = find(name).unwrap();
    let mut cfg = ScenarioConfig { seed, time_limit_s: sc.gallery_limit_s, ..Default::default() };
    for flag in variant.split_whitespace() {
        cfg.set_variant(flag);
    }
    let e = Experiment::resolve(&sc, &cfg, true, &Default::default());
    let sim = e.sim(&(sc.terrain)(), false);
    (e, sim)
}
fn drill(seed: u64, variant: &str) -> (Experiment, Sim) {
    exercise("drill-battalion-relief", seed, variant)
}
fn until(e: &Experiment, sim: &mut Sim, t: f64) {
    while sim.w.t < t {
        e.step(sim);
    }
}
fn run(seed: u64, variant: &str) -> Sim {
    let (e, mut sim) = drill(seed, variant);
    while e.advance(&mut sim).is_none() {}
    sim
}
fn watch(s: &Sim) -> &Watch {
    s.relief.as_deref().unwrap()
}
fn records<'a>(s: &'a Sim, kind: &'static str) -> Vec<&'a Record> {
    watch(s).events.iter().filter(|r| r.kind == kind).collect()
}
fn worker(s: &Sim, role: &str) -> PersonId {
    watch(s).roles.iter().find(|r| r.1 == role).unwrap().0
}
fn stock(s: &Sim, id: PersonId) -> u32 {
    s.w.person(id).kit.weapon.as_ref().unwrap().spare
}
fn ammunition(s: &Sim) -> u64 {
    s.w.persons
        .iter()
        .filter(|p| p.side.0 == 0)
        .filter_map(|p| p.kit.weapon.as_ref())
        .map(|w| (w.loaded + w.spare) as u64)
        .sum::<u64>()
        + s.stats.rounds[0].iter().sum::<u64>()
}

#[test]
fn handover_inherits_only_delivered_reports_and_changes_authority() {
    let (e, mut sim) = drill(2, "");
    let (old, new) = (worker(&sim, "Duty officer"), worker(&sim, "Relief officer"));
    let hq = sim.w.person(old).unit;
    until(&e, &mut sim, 39.9);
    let before = watch(&sim).desk.clone();
    assert_eq!(before.officer, old);
    assert_eq!(before.queue.len(), 1);
    assert_eq!(records(&sim, "request").len(), 2);
    assert!(before.choose(new, Policy::Left).is_err());
    until(&e, &mut sim, 40.1);
    let inherited = &watch(&sim).desk;
    assert_eq!(inherited.queue, before.queue);
    assert_eq!(inherited.officer, new);
    assert_eq!(sim.acting_leader(hq), Some(new));
    assert!(inherited.choose(old, Policy::Left).is_err());
    assert!(inherited.choose(new, Policy::Right).is_err());
    until(&e, &mut sim, 49.9);
    assert_eq!(watch(&sim).desk.queue.len(), 2);
    assert!(records(&sim, "assigned").is_empty());
    until(&e, &mut sim, 50.0);
    assert!(watch(&sim).desk.choose(new, Policy::Right).is_err(), "one carrier, no double booking");
}

#[test]
fn either_priority_and_wait_share_the_past_and_change_real_work() {
    let auto = run(1, "");
    assert_eq!(watch(&auto).events, watch(&run(1, "relief_left")).events);
    assert_eq!(records(&run(8, ""), "assigned")[0].slip.unwrap().post, 1, "oldest accepted, not always left");
    for (variant, first, at) in [("relief_left", 0, 50.0), ("relief_right", 1, 50.0), ("relief_wait", 0, 75.0)]
    {
        let s = run(1, variant);
        let prefix = |s: &Sim| watch(s).events.iter().take_while(|e| e.t < 50.0).cloned().collect::<Vec<_>>();
        assert_eq!(prefix(&s), prefix(&auto));
        let assigned = records(&s, "assigned");
        let delivered = records(&s, "delivered");
        let receipts = records(&s, "receipt");
        let resumed = records(&s, "resumed");
        assert_eq!(assigned[0].t, at);
        assert_eq!(assigned[0].slip.unwrap().post, first);
        assert_eq!(delivered.iter().map(|r| r.rounds).collect::<Vec<_>>(), [24, 8]);
        assert_eq!(records(&s, "reserve")[0].slip.unwrap().post, 1 - first);
        assert_eq!(records(&s, "joined").len(), 2);
        // A recipient still needs a firing opportunity. A reinforcement
        // order must never manufacture sight of a target.
        assert!(records(&s, "joined").iter().any(|r| s.w.person(r.actor).last_shot_t > r.t));
        for r in records(&s, "joined") {
            assert!(s.w.person(r.actor).belief.orders.iter().any(|o| o.issuer == worker(&s, "Relief officer")));
        }
        assert_eq!(records(&s, "released").len(), 2);
        assert_eq!(resumed.len(), 2);
        for i in 0..2 {
            assert!(assigned[i].t < delivered[i].t && delivered[i].t < receipts[i].t);
            assert_eq!(delivered[i].slip, receipts[i].slip);
            assert_eq!(delivered[i].other, Some(resumed[i].actor));
            assert!(resumed[i].t > delivered[i].t);
        }
        assert!(assigned[1].t > receipts[0].t);
        assert_eq!(watch(&s).desk.stock, 0);
        assert!(records(&s, "refused").iter().any(|r| r.slip.is_some()));
    }
}

#[test]
fn load_and_receipt_have_separate_custody_and_rounds_are_conserved() {
    let (e, mut sim) = drill(1, "");
    let (stores, carrier) = (worker(&sim, "Stores keeper"), worker(&sim, "Carrier"));
    let initial = ammunition(&sim);
    let mass = sim.w.person(carrier).kit.carried_kg;
    until(&e, &mut sim, 52.0);
    assert_eq!((stock(&sim, stores), stock(&sim, carrier)), (32, 0));
    until(&e, &mut sim, 55.0);
    assert_eq!((stock(&sim, stores), stock(&sim, carrier)), (8, 24));
    assert!(sim.w.person(carrier).kit.carried_kg > mass);
    assert_eq!(ammunition(&sim), initial);
    until(&e, &mut sim, 86.0);
    assert_eq!(stock(&sim, carrier), 0);
    assert!((sim.w.person(carrier).kit.carried_kg - mass).abs() < 1e-6);
    assert_eq!(records(&sim, "delivered").len(), 1);
    assert!(records(&sim, "receipt").is_empty());
    assert!(watch(&sim).desk.outstanding.is_some());
    until(&e, &mut sim, 190.0);
    assert_eq!(ammunition(&sim), initial);
    assert!(watch(&sim).desk.outstanding.is_none());
    assert_eq!(stock(&sim, stores), 0);
}

#[test]
fn a_lost_runner_cannot_summon_support_and_a_missing_carrier_stays_booked() {
    let (e, mut s) = drill(1, "relief_left");
    let runner = worker(&s, "Post runner");
    until(&e, &mut s, 12.0);
    assert!(s.w.person(runner).carrying.is_some());
    s.w.person_mut(runner).out_of_action = true;
    until(&e, &mut s, 64.0);
    assert_eq!(records(&s, "request_lost").len(), 1);
    assert!(records(&s, "refused").iter().any(|r| r.slip.is_none()));
    assert_eq!(records(&s, "accepted").len(), 1);
    assert_eq!(records(&s, "assigned")[0].slip.unwrap().post, 1);
    assert!(records(&s, "reserve").is_empty());
    let c = worker(&s, "Carrier");
    s.w.person_mut(c).out_of_action = true;
    until(&e, &mut s, 190.0);
    assert_eq!(stock(&s, c), 24);
    assert!(watch(&s).desk.outstanding.is_some());
    assert!(records(&s, "receipt").is_empty() && records(&s, "released").is_empty());
    assert_eq!(records(&s, "assigned").len(), 1);
}

#[test]
fn no_recipient_returns_the_real_load_before_reassignment() {
    let (e, mut s) = drill(1, "");
    until(&e, &mut s, 64.0);
    let leader = worker(&s, "Post leader");
    s.w.person_mut(leader).out_of_action = true;
    until(&e, &mut s, 185.0);
    let ret = records(&s, "returned");
    assert_eq!(ret.len(), 1);
    assert_eq!(ret[0].rounds, 24);
    assert!(records(&s, "assigned")[1].t > ret[0].t);
    assert_eq!(records(&s, "delivered").len(), 1);
    assert_eq!(records(&s, "delivered")[0].rounds, 24);
    assert_eq!(records(&s, "receipt").len(), 1);
}

const WATCH: &str = "drill-battalion-watch";

#[test]
fn company_groups_share_signals_and_the_officers_time_with_the_litter_party() {
    let (e, mut s) = exercise(WATCH, 1, "");
    let (medic, patient) = (worker(&s, "Medic"), worker(&s, "Practice patient"));
    let origin = s.w.person(patient).pos;
    let mass = s.w.person(medic).kit.carried_kg;
    assert!(s.w.persons.len() > 100);
    for post in watch(&s).roles.iter().filter(|r| r.1 == "Post leader") {
        let company = s.w.unit(s.w.unit(s.w.person(post.0).unit).parent.unwrap());
        assert_eq!(company.parent, Some(s.w.person(worker(&s, "Duty officer")).unit));
        assert!(company.children.iter().any(|u| s.w.unit(*u).children.len() >= 3));
    }
    until(&e, &mut s, 85.0);
    assert_eq!(records(&s, "accepted").len(), 2);
    assert_eq!(records(&s, "aid_received").len(), 1);
    assert!(records(&s, "aid_authorized").is_empty());
    assert_eq!(records(&s, "reserve").len(), 1);
    until(&e, &mut s, 100.0);
    let signed = records(&s, "aid_authorized")[0].t;
    assert_eq!(records(&s, "aid_wait").len(), 1);
    assert_eq!(s.w.person(patient).pos, origin, "clearance has not arrived");
    until(&e, &mut s, 140.0);
    assert_eq!(records(&s, "aid_lift").len(), 1);
    assert!(s.w.person(medic).kit.carried_kg > mass);
    assert!(s.w.person(patient).pos.dist(origin) > 1.0);
    while e.advance(&mut s).is_none() {}
    assert_eq!(records(&s, "aid_delivered").len(), 1);
    assert!(s.w.person(patient).pos.dist_le(e.sc.objective, 0.5));
    assert!((s.w.person(medic).kit.carried_kg - mass).abs() < 1e-6);
    assert_eq!(records(&s, "delivered").iter().map(|r| r.rounds).collect::<Vec<_>>(), [32, 16]);
    assert_eq!(records(&s, "receipt").len(), 2);
    let (other, mut wait) = exercise(WATCH, 1, "relief_wait");
    until(&other, &mut wait, 200.0);
    // With the officer free to sign, the same incoming slip leaves sooner.
    assert_eq!(records(&s, "aid_received"), records(&wait, "aid_received"));
    assert!(records(&wait, "aid_wait").is_empty());
    assert!(records(&wait, "aid_authorized")[0].t < signed);
    assert!(records(&wait, "aid_delivered")[0].t < records(&s, "aid_delivered")[0].t);
    assert!(records(&wait, "delivered")[0].t > records(&s, "delivered")[0].t);
}

#[test]
fn authorization_lost_on_the_return_leg_does_not_lift_the_patient() {
    let (e, mut s) = exercise(WATCH, 1, "relief_left");
    let patient = worker(&s, "Practice patient");
    let runner = worker(&s, "Aid runner");
    let start = s.w.person(patient).pos;
    until(&e, &mut s, 100.0);
    assert_eq!(records(&s, "aid_authorized").len(), 1);
    s.w.person_mut(runner).out_of_action = true;
    until(&e, &mut s, 150.0);
    assert_eq!(records(&s, "aid_interrupted").len(), 1);
    assert_eq!(s.w.person(patient).pos, start);
    assert!(records(&s, "aid_lift").is_empty());
    assert_eq!(records(&s, "delivered")[0].slip.unwrap().post, 0);
}

const CROSSROADS: &str = "battalion-crossroads";

#[test]
fn battalion_deployments_and_reinforcement_entries_fit_the_map() {
    for name in ["drill-battalion-relief", WATCH, CROSSROADS] {
        for seed in [1, 2, 3, 8, 14] {
            let (_, sim) = exercise(name, seed, "");
            let w = &sim.w;
            for (i, p) in w.persons.iter().enumerate() {
                if !w.arrivals.held(i) {
                    assert!(w.terrain.contains(p.pos), "{name} seed {seed}, person {i} at {:?}", p.pos);
                }
            }
            // Reinforcements wait outside the world until their cue.
            for (id, at) in w.arrivals.list.iter().flat_map(|a| &a.persons) {
                assert!(w.terrain.contains(*at), "{name} seed {seed}, arrival {id:?} at {at:?}");
            }
        }
    }
}

#[test]
fn withholding_the_scout_requires_an_escort_but_allows_each_priority() {
    let mut cfg = ScenarioConfig::default();
    cfg.set_variant(KEEP_SCOUT);
    for name in [WATCH, "drill-battalion-relief", "brecourt"] {
        assert!(validate_choices(find(name).unwrap().battalion_relief.as_ref(), &cfg).is_err());
    }
    let sc = find(CROSSROADS).unwrap();
    let watch = sc.battalion_relief.as_ref();
    assert!(validate_choices(watch, &cfg).is_ok());
    for priority in rb_sim::battalion::relief::VARIANTS {
        let mut combined = cfg.clone();
        combined.set_variant(priority);
        assert!(validate_choices(watch, &combined).is_ok());
    }
    cfg.set_variant("relief_left");
    cfg.set_variant("relief_right");
    assert!(validate_choices(watch, &cfg).is_err());
}

#[test]
fn keeping_the_scout_changes_only_the_loan_at_the_first_assignment() {
    let (e, mut s) = exercise(CROSSROADS, 1, KEEP_SCOUT);
    let (other, mut loan) = exercise(CROSSROADS, 1, "");
    let guard = worker(&s, "Reserve escort");
    let carrier = worker(&s, "Carrier");
    until(&e, &mut s, 64.9);
    until(&other, &mut loan, 64.9);
    assert_eq!(watch(&s).roles, watch(&loan).roles);
    assert_eq!(watch(&s).events, watch(&loan).events);
    assert_eq!(watch(&s).desk, watch(&loan).desk);
    for (p, q) in s.w.persons.iter().zip(&loan.w.persons) {
        assert_eq!((p.pos, p.facing, &p.belief.orders), (q.pos, q.facing, &q.belief.orders));
    }
    through(&e, &mut s, "loaded", 90.0);
    let kept = records(&s, "scout_kept")[0];
    let assigned = records(&s, "assigned")[0];
    assert_eq!((kept.t, kept.actor, kept.slip), (assigned.t, assigned.actor, assigned.slip));
    assert_eq!((kept.other, kept.rounds), (Some(guard), 0));
    assert_eq!(s.controllers[guard.0 as usize].kind(), "battalion reserve");
    assert!(records(&s, "halt").iter().any(|r| r.actor == carrier));
    assert_eq!(stock(&s, carrier), 24);
    until(&e, &mut s, 190.0);
    let joined = records(&s, "joined").into_iter().find(|r| r.actor == guard).unwrap();
    assert_ne!(joined.slip.unwrap().post, records(&s, "assigned")[0].slip.unwrap().post);
    assert!(joined.t < records(&s, "receipt")[0].t);
    assert_eq!(records(&s, "delivered")[0].actor, carrier);
    assert_eq!(records(&s, "receipt")[0].other, Some(carrier));
    assert_eq!(records(&s, "assigned").len(), 2);
    assert_eq!(records(&s, "scout_kept").len(), 1);
    for kind in ["escort", "escort_lost", "escort_released", "relay", "takeover"] {
        assert!(records(&s, kind).is_empty(), "{kind}");
    }
}

#[test]
fn waiting_then_keeping_the_scout_leaves_no_backup_even_at_stores() {
    let (e, mut s) = exercise(CROSSROADS, 1, "relief_wait relief_keep_scout");
    let carrier = worker(&s, "Carrier");
    until(&e, &mut s, 89.9);
    assert_eq!(records(&s, "wait")[0].t, 65.0);
    assert!(records(&s, "scout_kept").is_empty());
    through(&e, &mut s, "assigned", 91.0);
    assert_eq!(records(&s, "scout_kept")[0].t, 90.0);
    s.w.person_mut(carrier).body.dead = true;
    until(&e, &mut s, 110.0);
    assert_eq!(records(&s, "interrupted")[0].actor, carrier);
    assert!(records(&s, "takeover").is_empty());
    assert!(records(&s, "loaded").is_empty());
    assert_eq!(watch(&s).desk.stock, 40);
}

#[test]
fn an_absent_relief_officer_cannot_override_the_original_watch() {
    let (e, mut s) = exercise(CROSSROADS, 1, "relief_wait relief_keep_scout");
    let new = worker(&s, "Relief officer");
    s.w.person_mut(new).out_of_action = true;
    until(&e, &mut s, 72.0);
    assert!(records(&s, "handover").is_empty());
    assert_eq!(records(&s, "refused")[0].actor, new);
    assert!(records(&s, "wait").is_empty());
    assert!(records(&s, "scout_kept").is_empty());
    assert_eq!(records(&s, "escort").len(), 1);
}

fn through(e: &Experiment, s: &mut Sim, kind: &'static str, by: f64) {
    while s.w.t < by && !watch(s).events.iter().any(|r| r.kind == kind) {
        e.step(s);
    }
    assert!(!records(s, kind).is_empty(), "missing {kind} by {by}");
}

#[test]
fn crossroads_holds_the_issue_then_loans_a_rifleman_until_the_receipt() {
    let (e, mut s) = exercise(CROSSROADS, 1, "");
    let (q, c, guard) = (worker(&s, "Quartermaster"), worker(&s, "Carrier"), worker(&s, "Reserve escort"));
    let role = |s: &Sim| s.controllers[guard.0 as usize].kind();
    assert!(!s.w.blank_fire);
    assert_ne!(s.w.person(q).side, e.sc.attacker);
    let personal = stock(&s, guard);
    let own_load = s.w.person(guard).kit.carried_kg;
    through(&e, &mut s, "escort", 67.0);
    assert_eq!(records(&s, "accepted").len(), 2);
    assert_eq!(records(&s, "escort")[0].other, Some(guard));
    assert_eq!(records(&s, "escort")[0].actor, q);
    assert_eq!(role(&s), "battalion duty");
    through(&e, &mut s, "halt", 75.0);
    assert!(records(&s, "loaded").is_empty());
    assert_eq!((stock(&s, q), stock(&s, c)), (40, 0));
    through(&e, &mut s, "loaded", 90.0);
    assert!(records(&s, "continue").iter().all(|r| s.w.t >= r.t + 4.0));
    assert_eq!((stock(&s, q), stock(&s, c), stock(&s, guard)), (16, 24, personal));
    through(&e, &mut s, "relay", 120.0);
    let relay = records(&s, "relay")[0];
    assert_eq!((relay.actor, relay.other, relay.rounds), (guard, Some(c), 24));
    assert!(s.w.person(guard).pos.dist_le(s.w.person(c).pos, 2.5));
    assert!(s.w.person(c).pos.dist_le(watch(&s).spec.relay.unwrap().1, 2.5));
    assert_eq!((stock(&s, c), stock(&s, guard)), (0, personal + 24));
    assert!(s.w.person(guard).kit.carried_kg > own_load);
    through(&e, &mut s, "delivered", 150.0);
    assert_eq!(records(&s, "delivered")[0].actor, guard);
    assert_eq!(stock(&s, guard), personal);
    assert!((s.w.person(guard).kit.carried_kg - own_load).abs() < 1e-6);
    assert!(records(&s, "receipt").is_empty());
    assert!(watch(&s).desk.outstanding.is_some());
    assert!(records(&s, "joined").iter().all(|r| r.actor != guard));
    through(&e, &mut s, "escort_released", 190.0);
    assert_eq!(role(&s), "battalion reserve");
    assert!(s.w.person(guard).pos.dist_le(s.w.person(q).pos, 2.5));
    assert_eq!(records(&s, "receipt")[0].other, Some(guard));
    assert!(watch(&s).desk.outstanding.is_none());
    until(&e, &mut s, 240.0);
    assert!(records(&s, "joined").iter().any(|r| r.actor == guard));
    assert_eq!(records(&s, "escort").len(), 1);
    assert_eq!(records(&s, "loaded")[1].actor, c);
    assert_eq!(records(&s, "loaded")[1].rounds, 16);
}

#[test]
fn an_escort_recovers_only_the_physical_issue_after_a_local_delay() {
    let (e, mut s) = exercise(CROSSROADS, 2, "");
    let (c, guard) = (worker(&s, "Carrier"), worker(&s, "Reserve escort"));
    let personal = stock(&s, guard);
    through(&e, &mut s, "loaded", 95.0);
    let at = s.w.t;
    let clip = s.w.person(c).kit.weapon.as_ref().unwrap().loaded;
    s.w.person_mut(c).body.dead = true;
    until(&e, &mut s, at + 4.9);
    assert_eq!((stock(&s, c), stock(&s, guard)), (24, personal));
    through(&e, &mut s, "takeover", at + 12.0);
    assert!(s.w.person(guard).pos.dist_le(s.w.person(c).pos, 2.5));
    assert_eq!(s.w.person(c).kit.weapon.as_ref().unwrap().loaded, clip);
    assert_eq!((stock(&s, c), stock(&s, guard)), (0, personal + 24));
    assert_eq!(watch(&s).desk.stock, 16);
    assert_eq!(records(&s, "loaded").len(), 1);
    assert!(records(&s, "receipt").is_empty());
    assert!(watch(&s).desk.outstanding.is_some());
}

#[test]
fn a_distant_loss_does_not_transfer_the_load_or_send_an_instant_report() {
    let (e, mut s) = exercise(CROSSROADS, 2, "");
    let (c, guard) = (worker(&s, "Carrier"), worker(&s, "Reserve escort"));
    through(&e, &mut s, "loaded", 95.0);
    let personal = stock(&s, guard);
    s.w.person_mut(c).pos = rb_core::V2::new(76.0, 32.0);
    s.w.person_mut(c).body.dead = true;
    through(&e, &mut s, "escort_released", 160.0);
    assert_eq!((stock(&s, c), stock(&s, guard)), (24, personal));
    assert!(records(&s, "takeover").is_empty());
    assert!(records(&s, "delivered").is_empty());
    assert!(records(&s, "receipt").is_empty());
    assert!(records(&s, "released").is_empty());
    assert_eq!(records(&s, "assigned").len(), 1);
    assert!(watch(&s).desk.outstanding.is_some());
}

#[test]
fn losing_the_carrier_during_packing_requires_a_new_local_issue() {
    let (e, mut s) = exercise(CROSSROADS, 2, "");
    let (c, guard) = (worker(&s, "Carrier"), worker(&s, "Reserve escort"));
    let personal = stock(&s, guard);
    through(&e, &mut s, "assigned", 67.0);
    s.w.person_mut(c).body.dead = true;
    through(&e, &mut s, "takeover", 75.0);
    let reassigned = s.w.t;
    assert_eq!(records(&s, "takeover")[0].rounds, 0);
    assert_eq!((watch(&s).desk.stock, stock(&s, guard)), (40, personal));
    through(&e, &mut s, "loaded", 90.0);
    assert!(s.w.t >= reassigned + 4.0);
    assert_eq!(records(&s, "loaded")[0].actor, guard);
    assert_eq!((watch(&s).desk.stock, stock(&s, guard)), (16, personal + 24));
    through(&e, &mut s, "delivered", 155.0);
    assert_eq!(records(&s, "delivered")[0].actor, guard);
    assert!(records(&s, "relay").is_empty(), "the sole bearer cannot hand the load to himself");
}

#[test]
fn losing_the_signed_receipt_never_releases_the_second_load() {
    let (e, mut s) = exercise(CROSSROADS, 2, "");
    through(&e, &mut s, "delivered", 155.0);
    let guard = worker(&s, "Reserve escort");
    assert_eq!(records(&s, "delivered")[0].actor, guard);
    s.w.person_mut(guard).body.dead = true;
    until(&e, &mut s, 190.0);
    assert_eq!(records(&s, "escort_lost").len(), 1);
    assert!(stock(&s, guard) > 0);
    assert_eq!(records(&s, "interrupted")[0].rounds, 0, "only the receipt was lost");
    assert!(records(&s, "receipt").is_empty());
    assert!(records(&s, "escort_released").is_empty());
    assert_eq!(records(&s, "loaded").len(), 1);
    assert_eq!(watch(&s).desk.stock, 16);
    assert!(watch(&s).desk.outstanding.is_some());
}

#[test]
fn losing_an_escort_on_the_forward_leg_counts_only_the_issue() {
    let (e, mut s) = exercise(CROSSROADS, 2, "");
    let guard = worker(&s, "Reserve escort");
    let personal = stock(&s, guard);
    through(&e, &mut s, "relay", 120.0);
    let issue = records(&s, "loaded")[0].rounds;
    assert!(personal > 0);
    s.w.person_mut(guard).body.dead = true;
    through(&e, &mut s, "interrupted", 125.0);
    assert_eq!(stock(&s, guard), personal + issue);
    assert_eq!(records(&s, "interrupted")[0].rounds, issue);
    assert!(records(&s, "delivered").is_empty());
    assert!(watch(&s).desk.outstanding.is_some());
}

#[test]
fn reserve_breaks_off_a_standing_move_and_resumes_only_its_own_order() {
    use rb_core::c2::{Order, Task, Trigger};
    use rb_core::control::{Act, Observation, SelfView};
    use rb_core::person::{NerveState, Pace};

    let (_, mut s) = exercise(CROSSROADS, 2, "");
    let id = worker(&s, "Reserve escort");
    let mut me = s.self_view(id);
    let billet = s.billet_view(id);
    let mut belief = s.w.person(id).belief.clone();
    let order = Order {
        id: 123,
        issuer: worker(&s, "Relief officer"),
        to: billet.unit,
        task: Task::Defend { pos: rb_core::V2::new(136.0, 97.0), facing: 0.0 },
        trigger: Trigger::Now,
        issued_at: 0.0,
        fire_at_will: true,
    };
    let controller = &mut s.controllers[id.0 as usize];
    let mut decide = |t, me: &SelfView, belief: &rb_core::belief::Belief| {
        controller.step(&Observation {
            t, me, belief, billet: &billet, percepts: &[], inbox: &[], map: &s.w.terrain,
            seed: s.w.seed, wind: s.w.wind, vehicle: None,
        })
    };
    assert!(decide(0.0, &me, &belief).is_empty(), "no order received");
    belief.orders.push(order);
    let [Act::Move { to, pace: Pace::Quick }] = decide(1.0, &me, &belief)[..] else {
        panic!("reserve did not start");
    };
    me.moving_to = Some(to);
    me.pace = Pace::Quick;
    me.nerve = NerveState::Pinned;
    assert!(decide(2.0, &me, &belief).contains(&Act::Stop));
    me.nerve = NerveState::Steady;
    let mut casualty = me.clone();
    casualty.wounded = true;
    casualty.capacities.down(0.15);
    assert!(decide(3.0, &casualty, &belief).contains(&Act::Stop));
    me.moving_to = None;
    assert_eq!(decide(4.0, &me, &belief), [Act::Move { to, pace: Pace::Quick }]);
}
