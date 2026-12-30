use rb_core::PersonId;
use rb_sim::battalion::relief::{Policy, Record, Watch};
use rb_sim::{
    experiment::Experiment,
    scenario::{find, ScenarioConfig},
    Sim,
};

fn exercise(name: &str, seed: u64, variant: &str) -> (Experiment, Sim) {
    let sc = find(name).unwrap();
    let mut cfg = ScenarioConfig { seed, time_limit_s: sc.gallery_limit_s, ..Default::default() };
    if !variant.is_empty() {
        cfg.set_variant(variant);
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
