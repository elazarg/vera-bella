//! Selection and observation boundaries must survive the actual CLI.
use std::process::Command;

fn run(args: &str, expected: i32) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_rb"))
        .args(args.split_whitespace())
        .env_remove("RB_WIP")
        .env("RB_THREADS", "1")
        .output()
        .unwrap();
    let err = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(expected), "{args}: {err}");
    let text = String::from_utf8(output.stdout).unwrap();
    if expected != 0 {
        assert!(!text.contains("# options"), "{text}");
        return err;
    }
    text
}

#[test]
fn trace_identifies_an_order_given_on_cue_without_a_message() {
    let args = "trace --scenario drill-kit-arrival --seed 1";
    assert!(!run(&format!("{args} --limit 89"), 0).contains("Withdraw to"));
    let trace = run(&format!("{args} --limit 600"), 0);
    let issued = trace
        .lines()
        .find(|line| line.contains("ADOPTED  order ") && line.contains("Withdraw to (100, 10)"))
        .expect("the withdrawal appears at issue");
    assert!(issued.contains("on cue") && !issued.contains("msg"), "{issued}");
    assert!(!trace.contains("Germans close"));
}

#[test]
fn ambiguous_or_empty_selection_never_becomes_an_experiment() {
    for command in ["run", "replay", "ab --b"] {
        assert!(
            run(&format!("{command} --scenario all --limit 1"), 2).contains("one named scenario")
        );
    }
    assert!(run("run --era 1863 --limit 1", 2).contains("hedgerow"));
    for era in ["1863", "classical", "1943-pacific", "1991"] {
        assert!(run(
            &format!("batch --scenario all --era {era} --limit 1 --runs 1"),
            2
        )
        .contains("no registry scenarios"));
    }
}

#[test]
fn batch_reports_effective_fidelity() {
    let out = run(
        "batch --scenario drill-team-patient-transfer --runs 1 --limit 1",
        0,
    );
    assert!(
        out.contains("lod false") && out.contains(r#""lod":false"#),
        "{out}"
    );
}

#[test]
fn short_observation_retains_evidence_without_grading() {
    let out = run("validate --only la-fiere --runs 2 --limit 1 --stats", 0);
    assert_eq!(out.matches(r#""observation":"short_deadline""#).count(), 2);
    assert!(out.contains(r#""reference_limit_s":1800"#));
    assert!(out.contains("hint  held-out") && out.contains("#stat "));
    assert!(!out.contains(" MISS") && !out.contains(" ok "));
}

#[test]
fn quick_uses_every_requested_whole_chunk() {
    let out = run(
        "validate-quick --only la-fiere --limit 1 --chunk 1 --max-runs 4 --no-cache",
        0,
    );
    assert!(
        out.contains("4 chunks") && out.contains("short_deadline"),
        "{out}"
    );
    assert!(!out.contains("verdict") && !out.contains("MISS"));
}

#[test]
fn named_event_at_deadline_and_completed_follow_up_are_distinct() {
    let command = "batch --scenario drill-team-patient-transfer --runs 1 --seed0 1";
    let cut = run(&format!("{command} --limit 31"), 0);
    assert!(
        cut.contains("Aid Post arrival · follow_up_cut × 1 · median event 31 s · median stop 31 s"),
        "{cut}"
    );
    let full = run(&format!("{command} --limit 40"), 0);
    assert!(
        full.contains("Aid Post arrival · rule × 1 · median event 31 s · median stop 35 s"),
        "{full}"
    );
}

#[test]
fn one_run_exports_the_same_chronology_and_replay_as_separate_runs() {
    let dir = std::env::temp_dir().join(format!("rb-paired-review-{}", std::process::id()));
    let capture = |command: &str, extra: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_rb"))
            .arg(command)
            .args([
                "--scenario",
                "drill-team-patient-transfer",
                "--seed",
                "1",
                "--limit",
                "40",
                "--no-legacy",
                "--hz",
                "1",
                "--thin",
                "10",
            ])
            .args(extra)
            .env("RB_THREADS", "1")
            .current_dir(&dir)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        out.stdout
    };
    std::fs::create_dir(&dir).unwrap();
    let paired = capture("chronology", &["--replay-out", "paired/replay.json"]);
    let single = capture("chronology", &[]);
    let sampled = capture(
        "chronology",
        &[
            "--leader-every",
            "12",
            "--surrender-views",
            "--motion-of",
            "0",
            "--replay-out",
            "sampled.json",
        ],
    );
    capture("replay", &["--out", "single.json"]);
    let combined_replay = std::fs::read(dir.join("paired/replay.json")).unwrap();
    let separate_replay = std::fs::read(dir.join("single.json")).unwrap();
    let sampled_replay = std::fs::read(dir.join("sampled.json")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(String::from_utf8_lossy(&paired).contains(r#""end_s":35."#));
    assert_eq!(paired, single);
    assert!(combined_replay == separate_replay, "different replay bytes");
    assert!(
        combined_replay == sampled_replay,
        "sampling changed the replay"
    );
    let sampled = String::from_utf8(sampled).unwrap();
    let (normal, extra) = sampled
        .split_once(r#","leader_every_s":12,"leader_samples":["#)
        .unwrap();
    assert_eq!(
        normal,
        String::from_utf8_lossy(&single)
            .trim_end()
            .strip_suffix('}')
            .unwrap()
    );
    assert_eq!(extra.matches(r#""people":["#).count(), 3);
    assert!(extra.contains(r#""surrender_views":[]"#));
    assert!(extra.contains(r#""decisions":["#));
    assert!(extra.contains(r#""refusals":["#));
    for t in [12, 24, 35] {
        assert!(extra.contains(&format!(r#""t":{t}.000000,"people":["#)));
    }
}

#[test]
fn leader_history_reports_only_once_at_the_deadline() {
    let args = "chronology --scenario hedgerow --limit 2 --leader-every";
    let text = run(&format!("{args} 1"), 0);
    let (_, history) = text.split_once(r#""leader_samples":["#).unwrap();
    assert_eq!(history.matches(r#""people":["#).count(), 2);
    assert!(history.contains(r#""mark_s":"#) && history.contains(r#""error_m":"#));
    for invalid in ["0", "0.1", "NaN"] {
        assert!(run(&format!("{args} {invalid}"), 2).contains("positive whole seconds"));
    }
}

#[test]
fn motion_follows_one_person_without_changing_the_run() {
    let args = "chronology --scenario hedgerow --limit 2 --travel-from 1";
    let plain = run(args, 0);
    let watched = run(&format!("{args} --motion-of 0"), 0);
    let (rest, log) = watched
        .split_once(r#","motion":{"person":0,"samples":["#)
        .unwrap();
    assert_eq!(rest, plain.trim_end().strip_suffix('}').unwrap());
    assert!(log.starts_with(r#"{"t":0.000000,"present":true,"pos":["#));
    for field in [
        "reason",
        "posture",
        "activity",
        "busy_until_s",
        "in_square",
        "out_of_action",
    ] {
        assert!(log.contains(&format!(r#""{field}":"#)), "{field}");
    }
    assert_eq!(log.matches(r#""t":2.000000,"#).count(), 1);
    assert!(log.contains(r#""decisions":[{"t":0.000000,"posture":"#));
    assert!(log.contains(r#""requests":["#));
    for invalid in ["-1", "1.5", "7000000"] {
        assert!(run(&format!("{args} --motion-of {invalid}"), 2).contains("person ID"));
    }
}

#[test]
fn leader_observations_distinguish_sharing_a_vehicle() {
    let text = run(
        "chronology --scenario singling --limit 2 --leader-every 1",
        0,
    );
    let (_, samples) = text.split_once(r#""leader_samples":["#).unwrap();
    assert!(samples.contains(r#""shared_platform":0"#));
    let foot = run(
        "chronology --scenario hedgerow --limit 2 --leader-every 1",
        0,
    );
    assert!(!foot.contains("shared_platform"));
}
