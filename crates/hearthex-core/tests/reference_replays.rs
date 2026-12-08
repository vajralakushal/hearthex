//! Law L16: a seed plus the list of actions reproduces the exact same game on every build.
//!
//! `tests/replay.rs` replays games in the same run that played them. This file checks games
//! recorded earlier, in `tests/fixtures/reference_replays.txt`, so it also fails when a change to
//! the engine changes how a seed plays out. The WASM and Python builds will replay the same file.
//!
//! If one of these tests fails because a change is meant to change the games (a new ruling, say),
//! rewrite the file with `cargo run -p hearthex-core --example record_replays` in the same pull
//! request and say why in its description.

#[path = "common/reference.rs"]
mod reference;

use hearthex_core::{new_game, Action, ActionKind};
use reference::{parse, record, render, summary, Record, FILE, GAMES};

const TEXT: &str = include_str!("fixtures/reference_replays.txt");

fn records() -> Vec<Record> {
    parse(TEXT)
}

#[test]
fn the_file_holds_the_expected_games_and_is_written_the_way_the_recorder_writes_it() {
    let records = records();
    let seeds: Vec<u64> = records.iter().map(|r| r.seed).collect();
    assert_eq!(seeds, (0..GAMES).collect::<Vec<_>>(), "{FILE}: seeds");
    assert_eq!(
        render(&records),
        TEXT,
        "{FILE} is not exactly what `record_replays` writes. Was it edited by hand?"
    );
}

#[test]
fn the_recorded_actions_replay_to_the_recorded_end() {
    for record in records() {
        let seed = record.seed;
        let mut state = new_game(seed);
        for (step, &number) in record.actions.iter().enumerate() {
            assert!(
                !state.is_terminal(),
                "seed {seed}: the game ended after {step} actions, but {} were recorded",
                record.actions.len()
            );
            let action = Action::from_index(number)
                .unwrap_or_else(|| panic!("seed {seed} step {step}: no action number {number}"));
            state.apply(action).unwrap_or_else(|_| {
                panic!("seed {seed} step {step}: recorded {action:?} is no longer legal")
            });
        }
        assert!(
            state.is_terminal(),
            "seed {seed}: the game is not over after the {} recorded actions",
            record.actions.len()
        );
        for (got, want) in summary(&state).iter().zip(&record.end) {
            assert_eq!(got, want, "seed {seed}: the finished game differs");
        }
        assert_eq!(
            summary(&state).len(),
            record.end.len(),
            "seed {seed}: a different number of end lines"
        );
    }
}

#[test]
fn the_recorded_bots_still_choose_the_recorded_actions() {
    // The bots' choices come from their own seeded random streams, so this also checks that
    // `RandomBot` and the legal-action order are unchanged.
    for want in records() {
        let got = record(want.seed);
        let first_difference = got
            .actions
            .iter()
            .zip(&want.actions)
            .position(|(a, b)| a != b);
        assert_eq!(
            first_difference, None,
            "seed {}: the bots chose differently at step {first_difference:?}",
            want.seed
        );
        assert_eq!(
            got.actions.len(),
            want.actions.len(),
            "seed {}: a different number of actions",
            want.seed
        );
        for (got, want_line) in got.end.iter().zip(&want.end) {
            assert_eq!(
                got, want_line,
                "seed {}: the finished game differs",
                want.seed
            );
        }
        assert_eq!(got, want, "seed {}", want.seed);
    }
}

#[test]
fn the_games_use_every_kind_of_action() {
    // A file of games that never fire, spend a coin or score would check much less. This keeps
    // it from quietly shrinking to that.
    let mut seen = Vec::new();
    for record in records() {
        for &number in &record.actions {
            let kind = Action::from_index(number).expect("checked above").kind();
            if !seen.contains(&kind) {
                seen.push(kind);
            }
        }
    }
    use ActionKind::*;
    for kind in [
        Space, Pull, Done, SpendCoin, Fire, PickToken, ScoreCard, BottomCard,
    ] {
        assert!(seen.contains(&kind), "{FILE}: no game uses {kind:?}");
    }
}
