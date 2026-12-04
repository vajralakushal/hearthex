//! Whole games played through the screen: a script types, the session answers.
//!
//! Each game runs from the intro to the game-over screen. The checks are the ones a player
//! would notice: it ends, it never crashes, every legal action is on the menu once, nothing the
//! player may not see is printed, and with colour off the text is plain.

#[path = "common/drive.rs"]
mod drive;
#[path = "common/lcg.rs"]
mod lcg;

use drive::{drive, Script, Step};
use hearthex_cli::{parse, play, Choice, Menu, Options, Status, HUMAN};
use hearthex_core::{board, Action, Axial, CardId, Player};

/// At least 50 seeds, as the brief asks.
const SEEDS: std::ops::Range<u64> = 0..50;

fn scripts() -> Vec<(&'static str, Script)> {
    vec![
        ("first", Script::First),
        ("last", Script::Last),
        ("random", Script::Random(12345)),
    ]
}

fn finished(seed: u64, name: &str, script: &Script) -> drive::Run {
    let run = drive(seed, script, false, |_| {});
    assert_eq!(run.status, Status::GameOver, "seed {seed}, script {name}");
    assert!(run.steps > 20, "seed {seed}, script {name}: too short");
    assert!(
        run.output.contains("GAME OVER"),
        "seed {seed}, script {name}: no game-over screen"
    );
    assert!(
        run.output.contains(&format!("--seed {seed}")),
        "seed {seed}, script {name}: the replay command is missing"
    );
    run
}

#[test]
fn every_script_plays_every_seed_to_the_game_over_screen() {
    for seed in SEEDS {
        for (name, script) in scripts() {
            finished(seed, name, &script);
        }
    }
}

#[test]
fn blind_input_of_ones_plays_whole_games_through_play() {
    // `play` is what `main` runs. "1" is a valid answer to every menu, so a reader that only ever
    // says "1" finishes the game. It stops after 5000 lines, so a loop that never ends fails
    // here instead of hanging.
    for seed in 0..10 {
        let mut input = Ones { lines_left: 5_000 };
        let mut out = Vec::new();
        let status = play(Options::new(seed), &mut input, &mut out).unwrap();
        assert_eq!(status, Status::GameOver, "seed {seed}");
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("GAME OVER"), "seed {seed}");
    }
}

/// A reader that says "1" on every line until it has said it `lines_left` times, then ends.
struct Ones {
    lines_left: usize,
}

impl std::io::Read for Ones {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        use std::io::BufRead;
        let chunk = self.fill_buf()?;
        let n = chunk.len().min(buf.len());
        buf[..n].copy_from_slice(&chunk[..n]);
        self.consume(n);
        Ok(n)
    }
}

impl std::io::BufRead for Ones {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        Ok(if self.lines_left > 0 { b"1\n" } else { b"" })
    }
    fn consume(&mut self, amount: usize) {
        if amount > 0 {
            self.lines_left = self.lines_left.saturating_sub(1);
        }
    }
}

#[test]
fn every_menu_lists_each_legal_action_once_and_every_entry_parses_back() {
    for seed in SEEDS {
        for (name, script) in scripts() {
            let mut decisions = 0;
            drive(seed, &script, false, |step: &Step| {
                let Some(menu) = &step.menu else { return };
                decisions += 1;
                let legal = step.before.legal_actions();
                let listed: Vec<Action> = menu.entries().iter().map(|e| e.action).collect();
                for action in &legal {
                    let times = listed.iter().filter(|a| *a == action).count();
                    assert_eq!(
                        times, 1,
                        "seed {seed} {name}: {action:?} listed {times} times"
                    );
                }
                assert_eq!(
                    listed.len(),
                    legal.len(),
                    "seed {seed} {name}: extra entries"
                );
                for (i, entry) in menu.entries().iter().enumerate() {
                    assert!(!entry.text.is_empty());
                    let by_number = parse(&(i + 1).to_string(), menu);
                    assert_eq!(by_number, Ok(Choice::Action(entry.action)));
                    if let Action::Space(space) = entry.action {
                        let Axial { q, r } = board().axial(space);
                        for typed in [
                            format!("{q},{r}"),
                            format!("{q} {r}"),
                            format!("({q}, {r})"),
                        ] {
                            assert_eq!(
                                parse(&typed, menu),
                                Ok(Choice::Action(entry.action)),
                                "seed {seed} {name}: typed {typed:?}"
                            );
                        }
                    }
                }
                check_numbers_on_the_board(seed, name, menu, &step.text);
            });
            assert!(decisions > 5, "seed {seed} {name}: too few decisions");
        }
    }
}

/// The numbers drawn on the board (`3:2,-2`) in `text`, as (number, q, r).
fn numbers_on_the_board(text: &str) -> Vec<(usize, i32, i32)> {
    text.split_whitespace()
        .filter_map(|word| {
            let (number, at) = word.split_once(':')?;
            let (q, r) = at.split_once(',')?;
            Some((number.parse().ok()?, q.parse().ok()?, r.parse().ok()?))
        })
        .collect()
}

/// A menu with spaces in it is answered from the board: each space shows its number, that number
/// parses to the space, and only the other options are listed as lines.
fn check_numbers_on_the_board(seed: u64, name: &str, menu: &Menu, text: &str) {
    let spaces: Vec<(usize, Action)> = menu
        .entries()
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e.action, Action::Space(_)))
        .map(|(i, e)| (i + 1, e.action))
        .collect();
    let mut shown = numbers_on_the_board(text);
    shown.sort();
    let mut expected: Vec<(usize, i32, i32)> = spaces
        .iter()
        .map(|&(number, action)| {
            let Action::Space(space) = action else {
                unreachable!()
            };
            let Axial { q, r } = board().axial(space);
            (number, q, r)
        })
        .collect();
    expected.sort();
    assert_eq!(
        shown, expected,
        "seed {seed} {name}: the board's numbers\n{text}"
    );
    for &(number, action) in &spaces {
        assert_eq!(parse(&number.to_string(), menu), Ok(Choice::Action(action)));
    }
    let listed = text
        .lines()
        .filter(|l| {
            let head = l.trim_start().split(") ").next().unwrap_or("");
            l.contains(") ") && !head.is_empty() && head.chars().all(|c| c.is_ascii_digit())
        })
        .count();
    assert_eq!(
        listed,
        menu.entries().len() - spaces.len(),
        "seed {seed} {name}: only the options that are not spaces are listed\n{text}"
    );
    if !spaces.is_empty() {
        assert!(text.contains("Type the number"), "seed {seed} {name}");
    }
}

#[test]
fn the_screen_is_not_repeated_when_nothing_changed() {
    for seed in 0..10 {
        let mut decisions = 0;
        let mut cards = 0;
        let run = drive(seed, &Script::First, false, |step| {
            if step.menu.is_some() {
                decisions += 1;
                cards += step.text.matches("Your goal cards:").count();
            }
        });
        assert!(
            cards * 2 < decisions,
            "seed {seed}: {cards} card blocks in {decisions} decisions"
        );
        assert_eq!(
            run.output.matches("Legend:").count(),
            1,
            "seed {seed}: the legend is printed once"
        );
    }
}

#[test]
fn every_human_turn_starts_with_the_whole_screen() {
    for seed in 0..10 {
        drive(seed, &Script::First, false, |step| {
            if step.text.contains("=== Your turn ===") && step.menu.is_some() {
                for part in ["Points ", "Bag ", "Your goal cards:", "-2,2"] {
                    assert!(
                        step.text.contains(part),
                        "seed {seed}: {part}\n{}",
                        step.text
                    );
                }
            }
        });
    }
}

#[test]
fn the_typed_number_is_the_action_the_game_applies() {
    // A step is one action. For a human decision it is the action behind the typed number, and
    // nothing else (a bot's turn or a forced move is a step of its own).
    let mut checked = 0;
    for seed in 0..10 {
        drive(seed, &Script::Random(seed), false, |step| {
            let (Some(menu), Some(typed)) = (&step.menu, step.typed) else {
                return;
            };
            let mut expected = step.before.clone();
            expected.apply(menu.entries()[typed - 1].action).unwrap();
            assert_eq!(step.after, expected, "seed {seed}");
            checked += 1;
        });
    }
    assert!(checked > 50);
}

#[test]
fn forced_moves_are_taken_for_the_player_and_said_aloud() {
    let mut forced = 0;
    // Spending a coin is on nearly every menu, so a move is forced only once the coin is spent
    // (the "last option" script spends it whenever it can).
    for seed in 0..10 {
        drive(seed, &Script::Last, false, |step| {
            if step.before.to_move() == HUMAN && step.before.legal_actions().len() == 1 {
                forced += 1;
                assert!(step.menu.is_none());
                assert!(
                    step.text.contains("(only move)"),
                    "seed {seed}: {}",
                    step.text
                );
                assert!(!step.text.contains("\n> "), "a forced move asks nothing");
            }
        });
    }
    assert!(forced > 10, "forced moves were never exercised: {forced}");
}

/// A card number written as the screen writes it, `#17`, that is not part of a longer number.
fn mentions(text: &str, card: CardId) -> bool {
    let needle = format!("#{}", card.number());
    text.match_indices(&needle).any(|(at, _)| {
        !text[at + needle.len()..]
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    })
}

#[test]
fn the_bots_hand_is_never_printed_while_it_is_in_its_hand() {
    let mut checked = 0;
    for seed in SEEDS {
        for (name, script) in scripts() {
            drive(seed, &script, false, |step| {
                // A card the bot held at the start of the step and scored during it is public
                // from then on. Any other card of its hand must not be named.
                for &card in step.before.hand(Player::Two) {
                    if step.after.scored(Player::Two).contains(&card) {
                        continue;
                    }
                    checked += 1;
                    assert!(
                        !mentions(&step.text, card),
                        "seed {seed} {name}: the bot's card #{} is on screen:\n{}",
                        card.number(),
                        step.text
                    );
                }
            });
        }
    }
    assert!(checked > 1000, "too few checks to mean anything: {checked}");
}

#[test]
fn the_player_sees_their_own_hand() {
    // The check above would pass for a screen that printed no cards at all.
    drive(3, &Script::First, false, |step| {
        // The cards are on every whole screen: the first one of each human turn.
        if step.menu.is_some() && step.text.contains("=== Your turn ===") {
            for &card in step.before.hand(Player::One) {
                assert!(
                    mentions(&step.text, card),
                    "own card #{} missing",
                    card.number()
                );
            }
        }
    });
}

#[test]
fn with_colour_off_there_is_no_escape_byte() {
    for seed in 0..20 {
        for (name, script) in scripts() {
            let run = drive(seed, &script, false, |_| {});
            assert!(!run.output.contains('\x1b'), "seed {seed} {name}");
        }
    }
}

#[test]
fn with_colour_on_the_board_is_coloured_and_the_game_still_ends() {
    let run = drive(1, &Script::First, true, |_| {});
    assert!(run.output.contains("\x1b["));
    assert_eq!(run.status, Status::GameOver);
}

#[test]
fn a_game_ends_the_same_way_every_time_for_the_same_seed_and_input() {
    let a = drive(5, &Script::Random(9), false, |_| {});
    let b = drive(5, &Script::Random(9), false, |_| {});
    assert_eq!(a.output, b.output);
}

#[test]
fn the_intro_says_who_goes_first_and_the_seed() {
    let mut firsts = [0usize; 2];
    for seed in 0..20 {
        let session = hearthex_cli::Session::new(Options::new(seed));
        let mut out = Vec::new();
        session.intro(&mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains(&format!("Seed: {seed}")), "{text}");
        let first = session.state().first_player();
        let line = if first == HUMAN {
            "You go first"
        } else {
            "Bot goes first"
        };
        assert!(text.contains(line), "seed {seed}: {text}");
        firsts[first.index()] += 1;
    }
    assert!(firsts[0] > 0 && firsts[1] > 0, "both cases are exercised");
}

#[test]
fn no_line_of_any_game_is_wider_than_a_hundred_columns() {
    for seed in 0..20 {
        for (name, script) in scripts() {
            let run = drive(seed, &script, false, |_| {});
            for line in run.output.lines() {
                assert!(
                    line.chars().count() <= 100,
                    "seed {seed} {name}: {} columns: {line}",
                    line.chars().count()
                );
            }
        }
    }
}
