//! Whole games played at random from setup to the final scores, with every law checked after
//! every action: L1 to L7 and L9 to L15, plus a replica that replays each action (L16).
//!
//! Abilities exist for all six colors, so L6, L7 and L9 are checked for their moves, swaps, pulls
//! and target choices and for the one-fire-per-token bookkeeping. A Yellow pulls one token
//! mid-turn and a Sky pulls three and returns two, so L1 is checked with 1 or 3 tokens in hand and
//! with the extras moved into the bag, and the checker counts where the extras are and when the
//! end should trigger. L8 is about the coin, which does not exist yet. L17 and L18 are about `observation`, which does not exist yet.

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
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use turn_laws::{check_state, GameChecker, GameReport, Trigger};

/// The games to play. It was 2,000 until the Yellow ability: a Green can now target a Yellow, so
/// fewer Green chains dead-end, and the check below that some Green fires do nothing needed more
/// games to be sure of seeing enough of them. The Sky ability made those rarer still (see below).
const GAMES: u64 = 3_000;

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
    let (mut fire_yellows, mut yellows_by_green, mut yellow_chain_turns) = (0, 0, 0);
    let mut games_shorter_than_30 = 0;
    let (mut most_pulls_in_turn, mut games_with_extras_in_the_bag) = (0, 0);
    let mut games_ended_by_a_yellow_pull = 0;
    let (mut fire_skys, mut skys_by_green, mut sky_picks_with_repeats) = (0, 0, 0);
    let (mut sky_fires_short_bag, mut sky_fires_exact_three) = (0, 0);

    for seed in 0..GAMES {
        // A failure names the seed, so it can be replayed on its own.
        let (last, report) = catch_unwind(AssertUnwindSafe(|| checked_random_game(seed)))
            .unwrap_or_else(|panic| {
                eprintln!("the random game with seed {seed} failed");
                resume_unwind(panic)
            });
        actions += report.actions;
        fire_yellows += report.fire_yellows;
        fire_skys += report.fire_skys;
        skys_by_green += report.skys_by_green;
        sky_picks_with_repeats += report.sky_picks_with_repeats;
        sky_fires_short_bag += report.sky_fires_short_bag;
        sky_fires_exact_three += report.sky_fires_exact_three;
        yellows_by_green += report.yellows_by_green;
        yellow_chain_turns += report.yellow_chain_turns;
        most_pulls_in_turn = most_pulls_in_turn.max(report.most_pulls_in_turn);
        games_with_extras_in_the_bag += usize::from(report.extras_entered);
        games_ended_by_a_yellow_pull += usize::from(report.ended_by_a_yellow_pull);
        games_shorter_than_30 += usize::from(report.turns < 30);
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
         Fire(Yellow) after placing: {fire_yellows}, Yellows fired by a Green: {yellows_by_green}\n\
         turns with 2 or more Yellow pulls: {yellow_chain_turns}, most tokens pulled in one \
         turn: {most_pulls_in_turn}\n\
         Fire(Sky) after placing: {fire_skys}, Skys fired by a Green: {skys_by_green}\n\
         Sky picks with fewer than 3 different kinds: {sky_picks_with_repeats}\n\
         Sky fires with fewer than 3 in the bag: {sky_fires_short_bag}, with exactly 3: \
         {sky_fires_exact_three}\n\
         games shorter than 30 turns: {games_shorter_than_30}\n\
         games where the extras entered the bag: {games_with_extras_in_the_bag}, games ended by \
         a Yellow's pull: {games_ended_by_a_yellow_pull}\n\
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
    // Measured over these 3,000 games: 40 Green fires did nothing. It was 115 before the Sky
    // ability: a Green can now fire a Sky too, which always has something to do, and Skys take
    // tokens from the bag, so fewer Green chains dead-end. The floor is about 80% of 40.
    assert!(
        green_fires_with_nothing >= 32,
        "only {green_fires_with_nothing} Green fires did nothing"
    );
    assert!(
        fire_yellows >= 3_000,
        "only {fire_yellows} Fire(Yellow) actions after placing"
    );
    assert!(
        yellow_chain_turns >= 300,
        "only {yellow_chain_turns} turns with 2 or more Yellow pulls"
    );
    assert!(
        yellows_by_green >= 300,
        "only {yellows_by_green} Yellows fired by a Green"
    );
    assert!(
        fire_skys >= 3_000,
        "only {fire_skys} Fire(Sky) actions after placing"
    );
    assert!(
        skys_by_green >= 300,
        "only {skys_by_green} Skys fired by a Green"
    );
    assert!(
        sky_picks_with_repeats >= 100,
        "only {sky_picks_with_repeats} Sky picks with fewer than 3 different kinds"
    );
    assert!(
        games_shorter_than_30 > 0,
        "every game lasted 30 turns, so no Yellow ever shortened one"
    );
    // Measured over these 3,000 games: the extras entered the bag in 1,008 (329 before the Sky
    // ability, when only a Yellow could bring them in, and the floor of 260 is that old one), and a
    // Yellow's pull took the last token in 250 (358 before the Sky ability: a Sky or the turn's own
    // pull now takes it first more often). The floor for the second is about 80% of 250.
    assert!(
        games_with_extras_in_the_bag >= 260,
        "the extras entered the bag in only {games_with_extras_in_the_bag} games"
    );
    assert!(
        games_ended_by_a_yellow_pull >= 200,
        "a Yellow's pull took the last token in only {games_ended_by_a_yellow_pull} games"
    );
    // Measured over these 3,000 games: 783 Skys fired with fewer than 3 tokens in the bag, so the
    // extras went in first (R-29), and 310 fired with exactly 3. The floors are about 80% of those.
    assert!(
        sky_fires_short_bag >= 620,
        "only {sky_fires_short_bag} Skys were fired with fewer than 3 in the bag"
    );
    assert!(
        sky_fires_exact_three >= 245,
        "only {sky_fires_exact_three} Skys were fired with exactly 3 in the bag"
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
