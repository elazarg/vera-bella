//! Exercise the actual comparison CLI in separate processes (one pack per process).
use std::process::Command;

#[test]
fn briefing_comparison_counts_storage_and_checks_the_whole_relay() {
    let result = Command::new(env!("CARGO_BIN_EXE_rb"))
        .args(["briefings", "--scenario", "relay2", "--seed", "1", "--compare"])
        .env("RB_THREADS", "2").output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let text = String::from_utf8(result.stdout).unwrap();
    let bytes = 6 * size_of::<rb_core::belief::FriendMark>();
    assert!(text.contains("# scenario relay2 initial_positions=Organization"), "{text}");
    assert!(text.contains(&format!("Organization people=3 marks=6 allocated_bytes={bytes}\n")), "{text}");
    assert!(text.contains("Unit people=3 marks=0 allocated_bytes=0\n"), "{text}");
    assert!(text.contains("None people=3 marks=0 allocated_bytes=0\n"), "{text}");
    let last = text.lines().last().unwrap();
    let (count, end) = last.strip_prefix("same decisions=").unwrap().split_once(" until=").unwrap();
    assert!(count.parse::<usize>().unwrap() > 0 && !end.contains("TimeLimit"), "{text}");
}

#[test]
fn briefing_comparison_finds_the_first_changed_request_even_when_the_reason_matches() {
    use std::fs;
    use std::path::Path;
    // Keep the standard relay intact. Move its first listener farther away
    // in an isolated pack and exercise scenario discovery in that pack.
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/eras/1944");
    let dir = std::env::temp_dir().join(format!("rb-relay-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for file in rb_data::parse_builtin("1944").unwrap().unwrap().files {
        if file.starts_with("scenarios/") { continue }
        let dest = dir.join(&file);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(src.join(file), dest).unwrap();
    }
    let relay = fs::read_to_string(src.join("scenarios/relay2.toml")).unwrap();
    let distant = relay.replace("at = [230, 100]", "at = [390, 100]");
    fs::create_dir(dir.join("scenarios")).unwrap();
    fs::write(dir.join("scenarios/relay2.toml"), format!("initial_positions = \"unit\"\n{distant}")).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_rb"))
        .arg("briefings").arg("--pack").arg(&dir)
        .args(["--scenario", "all", "--seed", "1", "--limit", "15", "--compare"])
        .env("RB_THREADS", "2").output().unwrap();
    fs::remove_dir_all(dir).unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(text.contains(r#""scenario":"relay2""#) && text.contains("initial_positions=Unit"), "{text}");
    let last = text.lines().last().unwrap();
    assert!(last.starts_with("first difference at 0.0s person=0 "), "{last}");
    let (org, others) = last.split_once(" Unit=").unwrap();
    let (unit, none) = others.split_once(" None=").unwrap();
    assert!(org.contains("pace: Quick") && unit.contains("pace: Walk"), "{last}");
    assert_eq!(unit, none);
    // Same utterance, reason and active order in all three runs.
    assert_eq!(org.split_once("Say {").unwrap().1, unit.split_once("Say {").unwrap().1);
}

#[test]
fn briefing_setup_counts_members_of_the_same_unit_without_running_the_exercise() {
    let result = Command::new(env!("CARGO_BIN_EXE_rb"))
        .args(["briefings", "--scenario", "drill-team-patient-transfer", "--seed", "1"])
        .output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(text.contains("Unit people=3 marks=6 "), "{text}");
    assert_eq!(text.lines().last(), Some("None people=3 marks=0 allocated_bytes=0"));
}

#[test]
fn comparisons_reject_a_shadow_seed_before_launching_children() {
    for cmd in ["fingerprint", "xab"] {
        let result = Command::new(env!("CARGO_BIN_EXE_rb"))
            .args([cmd, "--runs", "3", "--seed", "7", "--scenario", "missing"])
            .output().unwrap();
        assert_eq!(result.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&result.stderr).contains("--seed0"));
    }
}

#[test]
fn discovery_respects_era_and_directory_only_when_selected() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/eras/1973");
    for flags in [vec![], vec!["--era", "1973"], vec!["--pack", path]] {
        let result = Command::new(env!("CARGO_BIN_EXE_rb"))
            .args(["run", "--scenario", "?"]).args(&flags).output().unwrap();
        let err = String::from_utf8(result.stderr).unwrap();
        let roster = err.lines().find_map(|l| l.split_once("known: ")).expect(&err).1;
        assert!(roster.split(", ").any(|s| s == "valley-of-tears"));
        assert_eq!(roster.split(", ").any(|s| s == "hedgerow"), flags.is_empty());
    }
}

#[test]
fn validation_keeps_drill_options_and_evidence_in_seed_order() {
    let result = Command::new(env!("CARGO_BIN_EXE_rb"))
        .args(["validate", "--era", "1944", "--only", "drill-supp-trial-105",
            "--limit", "1", "--runs", "2", "--seed0", "12", "--stats"])
        .env("RB_THREADS", "2").output().unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let text = String::from_utf8(result.stdout).unwrap();
    let experiment = text.lines().find(|l| l.starts_with("#experiment-json ")).unwrap();
    assert!(experiment.contains(r#""scenario":"drill-supp-trial-105""#));
    assert!(experiment.contains(r#""time_limit_s":1,"#));
    assert!(experiment.contains(r#""lod":false"#));
    let evidence: Vec<_> = text.lines().filter(|l| l.starts_with("#evidence-json ")).collect();
    assert_eq!(evidence.len(), 3);
    for row in evidence.into_iter().chain([experiment]) {
        assert!(row.find(r#""seed":12,"#).unwrap() < row.find(r#""seed":13,"#).unwrap());
    }
}

#[test]
fn ordinary_validation_bands_expose_the_raw_contributions_before_division() {
    let run = |stats: bool| {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_rb"));
        cmd.args(["validate", "--era", "1944", "--only", "brecourt",
            "--limit", "1", "--runs", "2", "--seed0", "7"]).env("RB_THREADS", "2");
        if stats { cmd.arg("--stats"); }
        let result = cmd.output().unwrap();
        assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
        String::from_utf8(result.stdout).unwrap()
    };
    let text = run(true);
    let rows: Vec<_> = text.lines().filter(|l| l.starts_with("#evidence-json ")).collect();
    let losses = rows.iter().find(|l| l.contains(r#""metric":"attacker_incapacitated""#)).unwrap();
    assert_eq!(losses.matches(r#""value":0,"status":"observed","numerator":0,"denominator":1"#).count(), 2);
    assert!(losses.find(r#""seed":7,"#).unwrap() < losses.find(r#""seed":8,"#).unwrap());
    let ratios = rows.iter().find(|l| l.contains(r#""metric":"defender_attacker_losses""#)).unwrap();
    assert_eq!(ratios.matches(r#""numerator":0,"denominator":0,"runs":1"#).count(), 2);
    assert_eq!(run(false).lines().collect::<Vec<_>>(),
               text.lines().filter(|l| !l.starts_with('#')).collect::<Vec<_>>());
}

#[test]
fn listener_answers_two_sources_differently_from_two_voices() {
    let witnesses = |args: &[&str]| {
        let run = Command::new(env!("CARGO_BIN_EXE_rb"))
            .arg("witnesses").args(args).env("RB_SIM_THREADS", "1").output().unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        String::from_utf8(run.stdout).unwrap()
    };
    let text = witnesses(&["--seed", "1"]);
    assert_eq!(text.matches("listener saw partition = false").count(), 3, "{text}");
    let (retelling, rest) = text.split_once("Independent").unwrap();
    let (independent, recheck) = rest.split_once("Recheck").unwrap();
    for case in [retelling, independent, recheck] {
        assert!(case.contains("3.5 s  speaker 0 sent at 0.0 s   Blocked   witness 0 at 0.0 s"), "{case}");
        assert!(case.contains("7.0 s  speaker 1 sent at 3.5 s"), "{case}");
        assert!(case.contains("at 7.0 s   heard at 9.5 s"), "{case}");
    }
    assert!(retelling.contains("sent at 3.5 s   Blocked   witness 0 at 0.0 s"));
    assert!(retelling.contains("blocked=1 clear=0 disputed=0   sayagain"));
    assert!(independent.contains("sent at 3.5 s   Blocked   witness 1 at 0.0 s"));
    assert!(independent.contains("blocked=2 clear=0 disputed=0   ack"));
    assert!(recheck.contains("sent at 3.5 s   Clear   witness 1 at 3.5 s"));
    assert!(recheck.contains("blocked=1 clear=1 disputed=0   sayagain"));
    let json = witnesses(&["--json", "--seed", "2"]);
    let html = witnesses(&["--seed", "2", "--html"]);
    assert!(json.contains(r#""seed":"2""#));
    assert_eq!(json.matches(r#""delivered":9.5"#).count(), 3);
    assert!(html.contains(&json.trim().replace('<', r"\u003c")));
    assert!(!html.contains("WITNESS_RECORDS"));
}

#[test]
fn check_every_scheduled_entry_position_in_the_bridge_pack() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/eras/1944-british");
    let result = Command::new(env!("CARGO_BIN_EXE_rb"))
        .env("RB_WIP", "1").arg("check-pack").arg(dir).output().unwrap();
    let text = String::from_utf8(result.stdout).unwrap();
    assert!(result.status.success() && text.contains("benouville-canal-bridge 139"), "{text}");
    assert!(!text.contains("warn scenario benouville-canal-bridge"), "{text}");
}
