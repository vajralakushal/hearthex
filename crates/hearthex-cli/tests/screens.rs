//! Whole screens and the one-line stories that tell the player what happened.

use hearthex_cli::{narrate, render, render_game_over, Menu, Options, Session, BOT, HUMAN};
use hearthex_core::{
    board, new_game, play_game, Action, Axial, Bot, CardId, Color, GameState, Observation, Outcome,
    Phase, Player, Position, RandomBot, SpaceId, TokenKind,
};
use std::io::Cursor;
use std::path::PathBuf;

fn at(q: i32, r: i32) -> SpaceId {
    board().space_at(Axial { q, r }).unwrap()
}

fn solid(color: Color) -> TokenKind {
    TokenKind::solid(color)
}

fn card(number: usize) -> CardId {
    CardId::new(number).unwrap()
}

// ---- The opening screen, as a snapshot -------------------------------------------------------

/// A seed where the human goes first, so the first screen is the first decision of the game.
const OPENING_SEED: u64 = 2;

fn check_snapshot(name: &str, text: &str) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots")
        .join(name);
    if std::env::var_os("UPDATE_SNAPSHOT").is_some() {
        std::fs::write(&path, text).unwrap();
    }
    let saved = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("no snapshot {name} yet: run with UPDATE_SNAPSHOT=1\n{text}"));
    assert_eq!(
        text, saved,
        "the layout changed. If that is intended, rerun with UPDATE_SNAPSHOT=1 and review the diff"
    );
}

#[test]
fn the_opening_screen_has_not_changed() {
    let state = new_game(OPENING_SEED);
    assert_eq!(state.first_player(), HUMAN, "pick another OPENING_SEED");
    let obs = state.observation(HUMAN);
    let text = render(&obs, &state.legal_actions(), false);
    check_snapshot("opening.txt", &text);
}

/// The text printed by the step at which the human is first asked to score, after pulling,
/// placing on (0,0) and not firing. Nothing on the board, in the status or in the cards changed
/// since the last screen, so it is the short form.
fn short_form_step() -> String {
    let options = Options {
        color: false,
        ..Options::new(OPENING_SEED)
    };
    let mut session = Session::new(options);
    for _ in 0..40 {
        let state = session.state().clone();
        let legal = state.legal_actions();
        let phase = state.phase();
        let menu = Menu::new(&state.observation(HUMAN), &legal);
        let wanted = match phase {
            Phase::TurnStart => Action::Pull,
            Phase::Place => Action::Space(at(0, 0)),
            Phase::AfterPlace => Action::Done,
            Phase::Score => Action::Done,
            _ => panic!("the script did not expect {phase:?}"),
        };
        let number = menu
            .entries()
            .iter()
            .position(|e| e.action == wanted)
            .unwrap()
            + 1;
        let mut out = Vec::new();
        session
            .step(
                &mut Cursor::new(format!("{number}\n").into_bytes()),
                &mut out,
            )
            .unwrap();
        if phase == Phase::Score {
            return String::from_utf8(out).unwrap();
        }
    }
    panic!("never reached the SCORE step");
}

#[test]
fn the_short_form_has_not_changed() {
    let text = short_form_step();
    assert!(!text.contains("Points "), "{text}");
    assert!(!text.contains("Legend:"), "{text}");
    check_snapshot("short_step.txt", &text);
}

// ---- Stories -----------------------------------------------------------------------------------

fn story(actor: Player, action: Action, before: &GameState, after: &GameState) -> String {
    narrate(
        actor,
        action,
        &before.observation(HUMAN),
        &after.observation(HUMAN),
    )
    .unwrap_or_default()
}

fn apply(state: &GameState, action: Action) -> GameState {
    let mut next = state.clone();
    next.apply(action).unwrap();
    next
}

#[test]
fn a_pull_says_what_was_pulled() {
    let before = Position::new().seed(4).build().unwrap();
    let after = apply(&before, Action::Pull);
    let held = after.held()[0].kind();
    let text = story(HUMAN, Action::Pull, &before, &after).to_lowercase();
    assert!(text.starts_with("you pull"), "{text}");
    for color in held.colors() {
        assert!(text.contains(color.name()), "{text}");
    }
    let bot = story(BOT, Action::Pull, &before, &after);
    assert!(bot.starts_with("Bot pulls"), "{bot}");
}

#[test]
fn placing_and_scoring_are_told_in_plain_sentences() {
    let state = Position::new()
        .phase(Phase::Place)
        .held(solid(Color::Sky))
        .build()
        .unwrap();
    let placed = apply(&state, Action::Space(at(1, 0)));
    assert_eq!(
        story(HUMAN, Action::Space(at(1, 0)), &state, &placed),
        "You place a Sky on 1,0."
    );
    assert_eq!(
        story(BOT, Action::Space(at(1, 0)), &state, &placed),
        "Bot places a Sky on 1,0."
    );

    let scoring = Position::new()
        .phase(Phase::Score)
        .stack(at(-1, 0), &[solid(Color::Red)])
        .stack(at(0, 0), &[solid(Color::Red)])
        .stack(at(1, 0), &[solid(Color::Green)])
        .hand(Player::One, &[card(1)])
        .build()
        .unwrap();
    let scored = apply(&scoring, Action::ScoreCard(card(1)));
    assert_eq!(
        story(HUMAN, Action::ScoreCard(card(1)), &scoring, &scored),
        "You score card #1 for 2 points."
    );
    assert_eq!(
        story(BOT, Action::ScoreCard(card(1)), &scoring, &scored),
        "Bot scores card #1 for 2 points."
    );
}

#[test]
fn a_coin_tells_the_player_the_cards_it_drew_and_the_opponent_only_a_count() {
    let state = |mover| {
        Position::new()
            .phase(Phase::Score)
            .to_move(mover)
            .hand(Player::One, &[card(2), card(12)])
            .hand(Player::Two, &[card(3), card(13)])
            .deck(&[card(5), card(9)])
            .build()
            .unwrap()
    };
    let human = state(Player::One);
    let after = apply(&human, Action::SpendCoin);
    let text = story(HUMAN, Action::SpendCoin, &human, &after);
    assert!(text.contains("#5") && text.contains("#9"), "{text}");

    let bot = state(Player::Two);
    let after = apply(&bot, Action::SpendCoin);
    let text = story(BOT, Action::SpendCoin, &bot, &after);
    assert!(!text.contains("#5") && !text.contains("#9"), "{text}");
    assert!(text.contains("2 cards"), "{text}");
}

#[test]
fn a_bot_sky_does_not_reveal_the_tokens_it_pulled_or_the_one_it_keeps() {
    let mut checked = 0;
    for seed in 0..40 {
        let place = Position::new()
            .seed(seed)
            .to_move(Player::Two)
            .phase(Phase::Place)
            .held(solid(Color::Sky))
            .build()
            .unwrap();
        let fired = apply(
            &apply(&place, Action::Space(at(0, 0))),
            Action::Fire(Color::Sky),
        );
        assert_eq!(fired.phase(), Phase::SkyPick);
        let text = story(
            BOT,
            Action::Fire(Color::Sky),
            &apply(&place, Action::Space(at(0, 0))),
            &fired,
        );
        assert!(text.contains("3 tokens"), "{text}");
        for pick in fired.legal_actions() {
            let Action::PickToken(kind) = pick else {
                continue;
            };
            let picked = apply(&fired, pick);
            let text = story(BOT, pick, &fired, &picked);
            for color in kind.colors() {
                let name = format!("{color:?}");
                // The bot's own Sky is already on the board, so "Sky" may appear in a word like
                // "Sky token"; every other color of the pick must stay hidden.
                if *color != Color::Sky {
                    assert!(!text.contains(&name), "seed {seed}: {text}");
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 20, "{checked}");
}

#[test]
fn every_action_in_a_whole_game_has_a_story_or_is_a_step_inside_one() {
    // Walk a bot-vs-bot game and narrate each action from the human's side. No action may panic,
    // and the sentences are never empty when there is one.
    for seed in 0..5 {
        let mut state = new_game(seed);
        let mut one = RandomBot::new(seed);
        let mut two = RandomBot::new(seed + 100);
        let mut told = 0;
        while !state.is_terminal() {
            let mover = state.to_move();
            let legal = state.legal_actions();
            let action = if mover == Player::One {
                one.choose(&state.observation(Player::One), &legal)
            } else {
                two.choose(&state.observation(Player::Two), &legal)
            };
            let before = state.observation(HUMAN);
            let mut next = state.clone();
            next.apply(action).unwrap();
            let after = next.observation(HUMAN);
            if let Some(line) = narrate(mover, action, &before, &after) {
                assert!(
                    !line.trim().is_empty() && !line.contains('\n'),
                    "{action:?}: {line:?}"
                );
                told += 1;
            }
            state = next;
        }
        assert!(told > 50, "seed {seed}: only {told} sentences");
    }
}

// ---- Game over -------------------------------------------------------------------------------

fn finished(seed: u64) -> (GameState, Observation) {
    let mut one = RandomBot::new(seed);
    let mut two = RandomBot::new(seed + 1);
    let state = play_game(seed, &mut one, &mut two);
    let obs = state.observation(HUMAN);
    (state, obs)
}

#[test]
fn the_game_over_screen_has_scores_the_winner_and_the_replay_command() {
    for seed in 0..10 {
        let (state, obs) = finished(seed);
        let outcome = state.outcome().unwrap();
        let text = render_game_over(&obs, outcome, "cargo play --seed 5", false);
        assert!(text.contains("GAME OVER"), "{text}");
        assert!(text.contains("Replay: cargo play --seed 5"), "{text}");
        let [one, two] = state.scores();
        assert!(text.contains(&format!("You: {one}")), "{text}");
        assert!(text.contains(&format!("Bot: {two}")), "{text}");
        assert!(text.contains("card points"), "{text}");
        assert!(text.contains("coin"), "{text}");
        let verdict = match outcome {
            Outcome::Win(Player::One) => "You win",
            Outcome::Win(Player::Two) => "Bot wins",
            Outcome::SharedWin => "shared win",
        };
        assert!(text.contains(verdict), "{verdict}:\n{text}");
        assert_eq!(
            text.contains("tiebreak"),
            one == two && outcome != Outcome::SharedWin
        );
    }
}

#[test]
fn a_shared_win_and_a_tiebreak_are_explained() {
    // 6 points from 3 cards against 6 points from 2 cards, with no coins left: the same score,
    // so more scored cards wins.
    let tie = |one: &[CardId], two: &[CardId]| {
        let mut state = Position::new()
            .phase(Phase::LastChance)
            .to_move(Player::Two)
            .scored(Player::One, one)
            .scored(Player::Two, two)
            .coins(Player::One, 0)
            .coins(Player::Two, 0)
            .build()
            .unwrap();
        state.apply(Action::Done).unwrap();
        assert!(state.is_terminal());
        let outcome = state.outcome().unwrap();
        render_game_over(
            &state.observation(HUMAN),
            outcome,
            "cargo play --seed 5",
            false,
        )
    };
    let by_cards = tie(&[card(1), card(2), card(3)], &[card(31), card(32)]);
    assert!(by_cards.contains("tiebreak"), "{by_cards}");
    assert!(by_cards.contains("You win"), "{by_cards}");
    let shared = tie(&[card(1), card(2)], &[card(3), card(4)]);
    assert!(shared.contains("shared win"), "{shared}");
}
