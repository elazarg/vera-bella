//! Close-combat test beds (rb-sim `exercises`): the robust parts of the expectations stated
//! before the beds were first run (`exercises::EXPECT`), checked over a fixed seed set.
use rb_sim::exercises::{batch, median};

const RUNS: usize = 24;
const LIMIT_S: f64 = 180.0;

/// Two alert men 10 m apart in the open see each other at a glance and the first shot comes
/// within a couple of seconds; neither rifle dominates.
#[test]
fn duel_open_is_quick_and_even() {
    let s = batch("cqb-duel-open", RUNS, 1, LIMIT_S);
    assert!(median(&s.first_seen_s) <= 0.5, "first sighting median {}", median(&s.first_seen_s));
    assert!(median(&s.first_shot_s) <= 2.0, "first shot median {}", median(&s.first_shot_s));
    assert!(s.us_wins * 10 <= s.runs * 7 && s.ger_wins * 10 <= s.runs * 7, "US {} German {} of {}", s.us_wins, s.ger_wins, s.runs);
}

/// The man waiting in the bay sees the man rounding the corner first more often than not.
#[test]
fn traverse_waiting_man_sees_first() {
    let s = batch("cqb-traverse", RUNS, 1, LIMIT_S);
    assert!(s.ger_saw_first * 2 >= s.runs, "German saw first {} of {}", s.ger_saw_first, s.runs);
    assert!(s.ger_saw_first > s.us_saw_first);
}

/// Grenades first make the pair's assault on the bay succeed more often than without. Over 48
/// seeds: since the defender sees, hears and ducks enemy grenades (2026-12-08) the margin is
/// ~15 points (88 % against 73 %), within the seed noise of 24 runs.
#[test]
fn grenades_help_the_pair() {
    const RUNS: usize = 48;
    let bare = batch("cqb-pair", RUNS, 1, LIMIT_S);
    let gren = batch("cqb-pair-grenade", RUNS, 1, LIMIT_S);
    assert!(gren.us_wins > bare.us_wins, "with grenades {} without {} of {}", gren.us_wins, bare.us_wins, RUNS);
    assert!(gren.grenades[0] > 0);
}

/// A fire team gets into the trench end in most runs.
#[test]
fn team_gets_into_the_trench() {
    let s = batch("cqb-team", RUNS, 1, LIMIT_S);
    assert!(s.entered_any * 10 >= s.runs * 6, "entered in {} of {}", s.entered_any, s.runs);
}
