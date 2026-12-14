//! Exercise the actual comparison CLI in separate processes (one pack per process).
use std::process::Command;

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
