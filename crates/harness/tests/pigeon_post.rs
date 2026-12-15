//! Verify the offline book is produced by the seedable CLI, with no scenario load.
use std::process::Command;

fn post(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_rb"))
        .arg("pigeon-post")
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn offline_game_embeds_the_same_rust_ledgers_as_the_export() {
    let output = post(&["--seed", "18446744073709551615", "--json"]);
    assert!(output.status.success());
    let json = String::from_utf8(output.stdout).unwrap();
    assert_eq!(json.matches(r#""plans":["#).count(), 12);
    assert!(json.contains(r#""seed":"18446744073709551615""#));
    assert!(json.contains(r#""seed":"0""#));
    let game = post(&["--html", "--seed", "18446744073709551615"]);
    assert!(game.status.success());
    let html = String::from_utf8(game.stdout).unwrap();
    assert!(html.contains(&json.trim().replace('<', r"\u003c")));
    assert!(!html.contains("POST_LEDGER"));
}

#[test]
fn comparison_includes_every_shift_even_when_no_birds_return() {
    let output = post(&["--compare"]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<_> = text.lines().skip(2).collect();
    assert_eq!(rows.len(), 3);
    for row in rows {
        let fields: Vec<_> = row.split_whitespace().collect();
        assert_eq!(
            fields[6..9]
                .iter()
                .map(|n| n.parse::<u32>().unwrap())
                .sum::<u32>(),
            1024
        );
        assert!(fields[3].ends_with("/1024") && fields[4].ends_with("/1024"));
        if fields[0] == "Squalls" {
            assert_ne!(fields[5], "0");
        }
    }
    for args in [
        ["--compare", "--html"],
        ["--seed", "?"],
        ["--json", "--json"],
    ] {
        let bad = post(&args);
        assert!(!bad.status.success() && bad.stdout.is_empty());
    }
}
