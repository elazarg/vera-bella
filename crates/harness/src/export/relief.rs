//! Timed observer record, including the prefix needed by each live window.
//! The duty officer has the narrower Desk input in rb_sim::battalion::relief.
use super::json_str;
use rb_sim::battalion::relief::Watch;
use std::fmt::Write;

pub(super) fn write(s: &mut String, watch: &Watch) {
    let def = watch.spec;
    write!(
        s,
        r#","relief":{{"decision_s":{},"relief_s":{},"wait_s":{},"policy":"{}","stock":{},"load":{}"#,
        def.decision_s,
        def.relief_s,
        def.wait_s,
        watch.policy.name(),
        watch.initial_stock,
        def.load
    )
    .unwrap();
    if def.relay.is_some() {
        write!(s, r#","keep_scout":{}"#, watch.keep_scout).unwrap();
    }
    s.push_str(r#","roles":["#);
    for (i, (id, role, unit)) in watch.roles.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        write!(s, "[{},{},{}]", id.0, json_str(role), json_str(unit)).unwrap();
    }
    s.push_str(r#"],"events":["#);
    for (i, e) in watch.events.iter().enumerate() {
        if i > 0 {
            s.push(',');
        }
        write!(
            s,
            r#"[{:.1},"{}",{},{},{},{},{},{}]"#,
            e.t,
            e.kind,
            e.actor.0,
            e.other.map_or(-1, |p| p.0 as i64),
            e.slip.map_or(-1, |p| p.post as i64),
            e.slip.map_or(-1, |p| p.id as i64),
            e.rounds,
            json_str(&e.text)
        )
        .unwrap();
    }
    s.push_str("]}");
}

#[test]
fn relief_journal_survives_window_cuts_without_announcing_the_next_trip() {
    use super::replay::Recorder;
    use crate::opts::{experiment, parse, scenario};
    let (o, _) =
        parse(&["--scenario", "drill-battalion-relief", "--variant", "relief_right"].map(str::to_owned));
    let sc = scenario(&o);
    let e = experiment(&o, &sc, 1);
    let mut sim = e.sim(&(sc.terrain)(), true);
    let mut r = Recorder::new(&o, &e, &sim, sc.name, sc.summary);
    r.start(&sim);
    for limit in [49.0, 55.0, 96.0, 150.0] {
        while sim.w.t < limit {
            let outcome = e.advance(&mut sim);
            r.observe(&sim, outcome);
        }
        let doc = r.emit(&sim, "");
        let mut prefix = String::new();
        write(&mut prefix, sim.relief.as_deref().unwrap());
        assert!(doc.contains(&prefix));
        assert!(prefix.contains(r#""policy":"right""#));
        assert!(prefix.contains(r#""handover""#));
        assert_eq!(prefix.contains(r#""assigned""#), limit > 50.0);
        assert_eq!(prefix.contains(r#""delivered""#), limit > 55.0);
        r.restart_in_place(&e, &sim);
        assert!(r.emit(&sim, "").contains(&prefix));
    }
}

#[test]
fn relief_roles_round_trip_through_the_standalone_export() {
    use super::replay::replay_run;
    use crate::opts::parse;
    let (o, _) = parse(
        &["--scenario", "drill-battalion-relief", "--variant", "relief_wait", "--limit", "190"]
            .map(str::to_owned),
    );
    let (doc, sim, _) = replay_run(&o);
    let mut recorded = String::new();
    write(&mut recorded, sim.relief.as_deref().unwrap());
    assert!(doc.contains(&recorded));
    assert!(recorded.contains(r#""policy":"wait""#));
    assert!(!recorded.contains("keep_scout"));
    assert!(recorded.contains(r#"[50.0,"wait","#));
    assert!(recorded.contains(r#"[75.0,"assigned","#));
    assert_eq!(recorded.matches(r#""receipt""#).count(), 2);
}

#[test]
fn relief_medical_and_ammunition_journals_match_between_file_and_live_windows() {
    use super::replay::{replay_run, Recorder};
    use crate::opts::{experiment, parse, scenario};
    let (o, _) = parse(&["--scenario", "drill-battalion-watch", "--limit", "210"].map(str::to_owned));
    let sc = scenario(&o);
    let e = experiment(&o, &sc, 1);
    let mut sim = e.sim(&(sc.terrain)(), true);
    let mut r = Recorder::new(&o, &e, &sim, sc.name, sc.summary);
    r.start(&sim);
    while sim.w.t < 210.0 {
        let result = e.advance(&mut sim);
        r.observe(&sim, result);
        if [84.0, 100.0, 150.0].contains(&sim.w.t) {
            r.restart_in_place(&e, &sim);
            let doc = r.emit(&sim, "");
            assert!(doc.contains(r#""aid_request""#));
            assert_eq!(doc.contains(r#""aid_authorized""#), sim.w.t > 84.0);
            assert_eq!(doc.contains(r#""aid_lift""#), sim.w.t > 100.0);
            assert!(!doc.contains(r#""aid_delivered""#));
        }
    }
    let mut journal = String::new();
    write(&mut journal, sim.relief.as_deref().unwrap());
    assert!(journal.contains(r#""aid_delivered""#));
    assert!(journal.contains(r#""receipt""#));
    assert!(r.emit(&sim, "TimeLimit").contains(&journal));
    let (doc, standalone, _) = replay_run(&o);
    assert!(doc.contains(&journal));
    assert_eq!(standalone.relief.unwrap().events, sim.relief.unwrap().events);
}

#[test]
fn engagement_cuts_keep_the_current_bearer_and_never_announce_the_receipt_early() {
    use super::replay::Recorder;
    use crate::opts::{experiment, parse, scenario};
    let (o, _) = parse(&["--scenario", "battalion-crossroads", "--limit", "190"].map(str::to_owned));
    let sc = scenario(&o);
    let e = experiment(&o, &sc, 1);
    let mut sim = e.sim(&(sc.terrain)(), true);
    let mut file = Recorder::new(&o, &e, &sim, sc.name, sc.summary);
    file.start(&sim);
    let mut live = file.clone();
    // The scout delivers at 134.6. Keep a cut on either side of the
    // receipt at 180.9 so a delivery alone cannot release the escort.
    for limit in [64.0, 82.0, 110.0, 145.0, 180.0, 181.0] {
        while sim.w.t < limit {
            let end = e.advance(&mut sim);
            file.observe(&sim, end);
            live.observe(&sim, end);
        }
        let mut prefix = String::new();
        write(&mut prefix, sim.relief.as_deref().unwrap());
        assert!(prefix.contains(r#""Quartermaster""#));
        assert!(prefix.contains(r#""Reserve escort""#));
        assert!(prefix.contains(r#""keep_scout":false"#));
        assert_eq!(prefix.contains(r#""escort","#), limit > 65.0);
        assert_eq!(prefix.contains(r#""relay","#), limit >= 110.0);
        assert_eq!(prefix.contains(r#""delivered","#), limit >= 145.0);
        assert_eq!(prefix.contains(r#""receipt","#), limit >= 181.0);
        assert_eq!(prefix.contains(r#""escort_released","#), limit >= 181.0);
        assert!(file.emit(&sim, "").contains(&prefix));
        live.restart_in_place(&e, &sim);
        assert!(live.emit(&sim, "").contains(&prefix));
    }
}

#[test]
fn the_scout_choice_is_metadata_until_the_first_commitment() {
    use super::replay::Recorder;
    use crate::opts::{experiment, parse, scenario};
    let args = [
        "--scenario", "battalion-crossroads", "--variant", "relief_keep_scout",
        "--variant", "relief_wait", "--limit", "100",
    ];
    let (o, _) = parse(&args.map(str::to_owned));
    let sc = scenario(&o);
    let e = experiment(&o, &sc, 1);
    let mut sim = e.sim(&(sc.terrain)(), true);
    let mut live = Recorder::new(&o, &e, &sim, sc.name, sc.summary);
    live.start(&sim);
    for limit in [64.0, 89.0, 94.0] {
        while sim.w.t < limit {
            let end = e.advance(&mut sim);
            live.observe(&sim, end);
        }
        let mut prefix = String::new();
        write(&mut prefix, sim.relief.as_deref().unwrap());
        assert!(prefix.contains(r#""keep_scout":true"#));
        assert!(prefix.contains(r#""policy":"wait""#));
        assert_eq!(prefix.contains(r#"[90.0,"scout_kept","#), limit > 90.0);
        assert!(!prefix.contains(r#""escort","#));
        assert!(live.emit(&sim, "").contains(&prefix));
        live.restart_in_place(&e, &sim);
        assert!(live.emit(&sim, "").contains(&prefix));
    }
}
