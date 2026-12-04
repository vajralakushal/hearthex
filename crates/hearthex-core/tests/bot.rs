//! Law L18: a bot is given `observation(player)` and the legal actions, and nothing else.
//!
//! The `Bot` trait has no way to receive a `GameState`, so the type system keeps a bot honest.
//! These tests check the rest: `play_game` gives each bot only the observation of the player it
//! plays, only at that player's turns, with the true legal actions, and the games it plays are
//! deterministic and obey the laws.

mod common;

use common::laws::check_all;
use hearthex_core::{
    play_game, Action, Bot, GameState, Observation, Outcome, Player, RandomBot, PLAYER_COUNT,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Everything `play_game` handed to a bot, in order: who it asked, what it showed, what it chose.
type Log = Rc<RefCell<Vec<(Observation, Vec<Action>, Action)>>>;

/// A random bot that writes down what it was given, and checks what it can by itself.
struct Recorder {
    inner: RandomBot,
    plays: Player,
    log: Log,
}

impl Recorder {
    fn new(plays: Player, seed: u64, log: &Log) -> Recorder {
        Recorder {
            inner: RandomBot::new(seed),
            plays,
            log: Rc::clone(log),
        }
    }
}

impl Bot for Recorder {
    fn choose(&mut self, observation: &Observation, legal: &[Action]) -> Action {
        assert!(!legal.is_empty(), "a bot is never asked with nothing legal");
        assert_eq!(observation.viewer, self.plays, "wrong player's observation");
        assert_eq!(
            observation.viewer, observation.to_move,
            "a bot is asked only on its own turn, and sees its own view"
        );
        let action = self.inner.choose(observation, legal);
        assert!(legal.contains(&action), "{action:?} is not legal");
        self.log
            .borrow_mut()
            .push((observation.clone(), legal.to_vec(), action));
        action
    }
}

fn scores_and_state(game: u64, bots: [u64; PLAYER_COUNT]) -> GameState {
    play_game(
        game,
        &mut RandomBot::new(bots[0]),
        &mut RandomBot::new(bots[1]),
    )
}

#[test]
fn two_random_bots_with_the_same_seeds_play_the_same_game() {
    for game in 0..20 {
        let a = scores_and_state(game, [1, 2]);
        let b = scores_and_state(game, [1, 2]);
        assert_eq!(a, b, "game {game}");
        assert_eq!(a.scores(), b.scores());
    }
}

#[test]
fn different_bot_seeds_play_different_games() {
    let mut distinct = std::collections::HashSet::new();
    for bot_seed in 0..10 {
        let state = scores_and_state(7, [bot_seed, 100 + bot_seed]);
        distinct.insert(format!("{state:?}"));
    }
    assert_eq!(
        distinct.len(),
        10,
        "the same game seed, ten different games"
    );
}

#[test]
fn the_game_seed_still_decides_the_deal() {
    let a = scores_and_state(1, [5, 6]);
    let b = scores_and_state(2, [5, 6]);
    assert_ne!(a, b);
}

#[test]
fn a_bot_that_picks_the_first_legal_action_plays_the_one_game_every_time() {
    struct First;
    impl Bot for First {
        fn choose(&mut self, _: &Observation, legal: &[Action]) -> Action {
            legal[0]
        }
    }
    let a = play_game(4, &mut First, &mut First);
    let b = play_game(4, &mut First, &mut First);
    assert!(a.is_terminal());
    assert_eq!(a, b);
}

#[test]
fn finished_games_are_terminal_obey_the_laws_and_have_an_outcome() {
    let mut outcomes = std::collections::HashSet::new();
    for game in 0..50 {
        let state = scores_and_state(game, [game, game + 1000]);
        assert!(state.is_terminal(), "game {game}");
        assert!(state.legal_actions().is_empty());
        check_all(&state);
        let outcome = state.outcome().expect("a finished game has an outcome");
        outcomes.insert(match outcome {
            Outcome::Win(player) => format!("{player:?}"),
            Outcome::SharedWin => "shared".to_string(),
        });
    }
    assert!(outcomes.len() >= 2, "both players should win some games");
}

#[test]
fn bots_see_their_own_view_at_their_own_turns_only_and_the_true_legal_actions() {
    for game in 0..15 {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let mut one = Recorder::new(Player::One, 3 + game, &log);
        let mut two = Recorder::new(Player::Two, 4 + game, &log);
        let last = play_game(game, &mut one, &mut two);
        assert!(last.is_terminal());

        // Replay the actions the bots chose on a fresh game, and compare each thing the bot was
        // given with what the engine says at that point.
        let mut replica = GameState::new(game);
        let log = log.borrow();
        for (step, (observation, legal, action)) in log.iter().enumerate() {
            let mover = replica.to_move();
            assert_eq!(
                observation,
                &replica.observation(mover),
                "game {game}, step {step}: not the mover's observation"
            );
            assert_eq!(legal, &replica.legal_actions(), "game {game}, step {step}");
            replica.apply(*action).unwrap();
        }
        assert_eq!(replica, last, "the bots' choices are the whole game");
    }
}

#[test]
fn each_bot_is_asked_at_its_own_turns() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut one = Recorder::new(Player::One, 1, &log);
    let mut two = Recorder::new(Player::Two, 2, &log);
    play_game(9, &mut one, &mut two);
    let log = log.borrow();
    let by = |player| log.iter().filter(|(o, _, _)| o.viewer == player).count();
    assert!(by(Player::One) > 20 && by(Player::Two) > 20);
    assert!(log.iter().all(|(o, _, _)| o.viewer == o.to_move));
}

#[test]
fn a_random_bot_picks_every_legal_action_sooner_or_later() {
    let state = GameState::new(0);
    let legal = state.legal_actions();
    assert!(legal.len() >= 2);
    let observation = state.observation(state.to_move());
    let mut bot = RandomBot::new(12);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..200 {
        let action = bot.choose(&observation, &legal);
        assert!(legal.contains(&action));
        seen.insert(action);
    }
    assert_eq!(seen.len(), legal.len());
}

#[test]
fn a_random_bot_has_its_own_stream_per_seed() {
    let state = GameState::new(0);
    let legal = state.legal_actions();
    let observation = state.observation(state.to_move());
    let draw = |seed| {
        let mut bot = RandomBot::new(seed);
        (0..50)
            .map(|_| bot.choose(&observation, &legal))
            .collect::<Vec<_>>()
    };
    assert_eq!(draw(3), draw(3));
    assert_ne!(draw(3), draw(4));
}
