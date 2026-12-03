//! Whole games played at random from setup to the final scores, with every law checked after
//! every action: L1 to L7 and L9 to L15, plus a replica that replays each action (L16).
//!
//! Abilities exist for Red, Navy, Purple and Green so far, so L6, L7 and L9 are checked for their
//! moves, swaps and target choices and for the one-fire-per-token bookkeeping. L8 is about the
//! coin, which does not exist yet. L17 and L18 are about `observation`, which does not exist yet.

mod common;
#[path = "common/lcg.rs"]
mod lcg;
#[path = "common/naive_matcher.rs"]
mod naive_matcher;
#[path = "common/play.rs"]
mod play;
#[path = "common/turn_laws.rs"]
mod turn_laws;

use common::laws::check_all;
use hearthex_core::{GameState, Outcome, Player};
use lcg::Lcg;
use turn_laws::{check_state, GameChecker, GameReport, Trigger};

const GAMES: u64 = 2_000;

/// Play one game from `seed` with every law checked after every action.
fn checked_random_game(seed: u64) -> (GameState, GameReport) {
    let start = GameState::new(seed);
    check_all(&start);
    check_state(&start);

    // The policy has its own generator, so the choices do not depend on the engine's.
    let mut rng = Lcg(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32);
    let mut checker = GameChecker::default();
    // L16: a second game fed the same actions stays equal to the first after every step.
    let mut replica = GameState::new(seed);
    let (last, _) = play::play(seed, play::uniform(&mut rng), |before, action, after| {
        check_all(after);
        check_state(after);
        checker.check_step(before, action, after);
        replica
            .apply(action)
            .unwrap_or_else(|_| panic!("seed {seed}: the replica rejected {action:?}"));
        assert_eq!(&replica, after, "L16: seed {seed} replayed differently");
    });
    let report = checker.finish(&last);
    (last, report)
}

#[test]
fn random_games_obey_every_law_after_every_action() {
    let (mut actions, mut score_cards) = (0, 0);
    let (mut by_bag, mut by_deck) = (0, 0);
    let mut games_with_last_chance_scoring = 0;
    let (mut one_wins, mut two_wins, mut shared) = (0, 0, 0);
    let (mut fewest_turns, mut most_turns) = (usize::MAX, 0);
    let (mut fire_reds, mut red_onto_firing) = (0, 0);
    let mut games_scoring_after_a_red_move = 0;
    let (mut fire_navys, mut fire_purples, mut fire_greens) = (0, 0, 0);
    let (mut navy_second_moves, mut navy_second_uncovered) = (0, 0);
    let (mut green_chains_of_two, mut longest_green_chain) = (0, 0);
    let (mut hybrid_choices, mut green_fires_with_nothing) = (0, 0);

    for seed in 0..GAMES {
        let (last, report) = checked_random_game(seed);
        actions += report.actions;
        score_cards += report.score_cards;
        fire_reds += report.fire_reds;
        red_onto_firing += report.red_onto_firing;
        fire_navys += report.fire_navys;
        fire_purples += report.fire_purples;
        fire_greens += report.fire_greens;
        navy_second_moves += report.navy_second_moves;
        navy_second_uncovered += report.navy_second_uncovered;
        green_chains_of_two += report.green_chains_of_two;
        longest_green_chain = longest_green_chain.max(report.longest_green_chain);
        hybrid_choices += report.hybrid_choices;
        green_fires_with_nothing += report.green_fires_with_nothing;
        if report.scored_after_red_move > 0 {
            games_scoring_after_a_red_move += 1;
        }
        match report.trigger {
            Trigger::Bag => by_bag += 1,
            Trigger::Deck => by_deck += 1,
        }
        if report.last_chance_score_cards > 0 {
            games_with_last_chance_scoring += 1;
        }
        match last.outcome().expect("a finished game has an outcome") {
            Outcome::Win(Player::One) => one_wins += 1,
            Outcome::Win(Player::Two) => two_wins += 1,
            Outcome::SharedWin => shared += 1,
        }
        fewest_turns = fewest_turns.min(report.turns);
        most_turns = most_turns.max(report.turns);
    }

    println!(
        "{GAMES} games, {actions} actions, {score_cards} ScoreCard actions\n\
         ended by the bag: {by_bag}, by the deck: {by_deck}\n\
         games with last-chance scoring: {games_with_last_chance_scoring}\n\
         wins: One {one_wins}, Two {two_wins}, shared {shared}\n\
         turns per game: {fewest_turns} to {most_turns}\n\
         Fire(Red): {fire_reds}, Red moves onto the firing token: {red_onto_firing}\n\
         games that scored a card after a Red move: {games_scoring_after_a_red_move}\n\
         Fire(Navy): {fire_navys}, Fire(Purple): {fire_purples}, Fire(Green): {fire_greens}\n\
         Navy second moves: {navy_second_moves}, of the uncovered token: \
         {navy_second_uncovered}\n\
         Green chains of 2 or more: {green_chains_of_two}, longest: {longest_green_chain}\n\
         hybrid ability choices: {hybrid_choices}, Green fires that did nothing: \
         {green_fires_with_nothing}"
    );

    // The run only means something if the games were varied.
    assert!(score_cards >= 1_000, "only {score_cards} cards were scored");
    assert!(fire_reds >= 5_000, "only {fire_reds} Fire(Red) actions");
    assert!(
        red_onto_firing >= 100,
        "only {red_onto_firing} Red moves landed on the firing token"
    );
    assert!(
        games_scoring_after_a_red_move >= 100,
        "only {games_scoring_after_a_red_move} games scored a card after a Red move"
    );
    assert!(fire_navys >= 3_000, "only {fire_navys} Fire(Navy) actions");
    assert!(
        fire_purples >= 3_000,
        "only {fire_purples} Fire(Purple) actions"
    );
    assert!(
        fire_greens >= 3_000,
        "only {fire_greens} Fire(Green) actions"
    );
    assert!(
        navy_second_moves >= 300,
        "only {navy_second_moves} Navy second moves"
    );
    assert!(
        navy_second_uncovered >= 50,
        "only {navy_second_uncovered} Navy second moves of the uncovered token"
    );
    assert!(
        green_chains_of_two >= 300,
        "only {green_chains_of_two} Green chains of 2 or more"
    );
    assert!(
        hybrid_choices >= 100,
        "only {hybrid_choices} hybrid ability choices"
    );
    assert!(
        green_fires_with_nothing >= 100,
        "only {green_fires_with_nothing} Green fires did nothing"
    );
    assert!(by_bag > 0, "no game ended by emptying the bag");
    // The other trigger, drawing the last goal card, is asserted only in `tests/turn_rules.rs`,
    // on built positions. It is not asserted here because it has never happened in these games,
    // and I cannot prove it is impossible. Without coins the deck of 38 only shrinks when a
    // player scores (REFRESH draws back up to 2), so it needs 38 scored cards within the 30
    // turns of a game, and a turn scores at most 2. That is allowed on paper (up to 60) but far
    // from play: random play scores about 1.8 cards a game, and a greedy player that picks each
    // placement to make the most held cards scorable reached at most 20 in 300 games.
    assert!(
        games_with_last_chance_scoring > 0,
        "no game scored a card on the last chance"
    );
    assert!(one_wins > 0 && two_wins > 0, "one player never won");
}
