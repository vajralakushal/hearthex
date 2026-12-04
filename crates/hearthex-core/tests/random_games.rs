//! Whole games played at random from setup to the final scores, with every law checked after
//! every action: L1 to L15, plus a replica that replays each action (L16).
//!
//! Abilities exist for all six colors, so L6, L7 and L9 are checked for their moves, swaps, pulls
//! and target choices and for the one-fire-per-token bookkeeping. A Yellow pulls one token
//! mid-turn and a Sky pulls three and returns two, so L1 is checked with 1 or 3 tokens in hand and
//! with the extras moved into the bag, and the checker counts where the extras are and when the
//! end should trigger.
//!
//! The coin is spent by the same uniform policy as every other action, so it is spent early and
//! often. L8 (one coin per turn, the last chance counting as a turn) is checked for every coin,
//! and L3 and L4 are checked through `Bottom` against the checker's own model of the deck order,
//! the hands and the coins. L17 (no peeking) is checked at every state of 300 further random
//! games, for both players. L18 is checked in `tests/bot.rs`.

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
use hearthex_core::{
    components, goal_card, Action, CardId, GameState, HeldTokens, Observation, Outcome, Phase,
    Player, SpaceId, TokenKind, CARD_COUNT, PLAYER_COUNT, SPACE_COUNT, TOKEN_KIND_COUNT,
};
use lcg::Lcg;
use std::collections::HashSet;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use turn_laws::{check_state, GameChecker, GameReport, Trigger};

/// The games to play. It was 2,000 until the Yellow ability: a Green can now target a Yellow, so
/// fewer Green chains dead-end, and the check below that some Green fires do nothing needed more
/// games to be sure of seeing enough of them. The Sky ability made those rarer still (see below).
const GAMES: u64 = 3_000;

/// The policy's own generator, so the choices do not depend on the engine's.
fn policy_rng(seed: u64) -> Lcg {
    Lcg(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32)
}

/// Play one game from `seed`, choosing actions with `choose`, with every law checked after every
/// action.
fn checked_game(
    seed: u64,
    choose: impl FnMut(&GameState, &[Action]) -> Action,
) -> (GameState, GameReport) {
    let start = GameState::new(seed);
    check_all(&start);
    check_state(&start);

    let mut checker = GameChecker::default();
    checker.check_coin_offers(&start);
    // L16: a second game fed the same actions stays equal to the first after every step.
    let mut replica = GameState::new(seed);
    let (last, _) = play::play(seed, choose, |before, action, after| {
        check_all(after);
        check_state(after);
        checker.check_step(before, action, after);
        checker.check_coin_offers(after);
        replica
            .apply(action)
            .unwrap_or_else(|_| panic!("seed {seed}: the replica rejected {action:?}"));
        assert_eq!(&replica, after, "L16: seed {seed} replayed differently");
    });
    let report = checker.finish(&last);
    (last, report)
}

/// A game played by the uniform policy.
fn checked_random_game(seed: u64) -> (GameState, GameReport) {
    let mut rng = policy_rng(seed);
    checked_game(seed, play::uniform(&mut rng))
}

/// A game played by the coin-shy policy: uniform, except that `SpendCoin` is left out of the
/// choices 39 times in 40, and never left out in the last chance, and left out only 2 times in 3
/// in SCORE. The uniform policy spends all 6 coins in every game, long before the last chance, so
/// only this policy plays the last chance with a coin in hand, and scores cards with coins still to
/// spend and then spends one with a hand below 2.
fn checked_coin_shy_game(seed: u64) -> (GameState, GameReport) {
    let mut rng = policy_rng(seed);
    checked_game(seed, |state, legal| {
        let keeps_coin = match state.phase() {
            Phase::LastChance => true,
            Phase::Score => rng.below(3) == 0,
            _ => rng.below(40) == 0,
        };
        let choices: Vec<Action> = legal
            .iter()
            .copied()
            .filter(|&action| keeps_coin || action != Action::SpendCoin)
            .collect();
        choices[rng.below(choices.len() as u64) as usize]
    })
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
    let (mut coins_spent, mut coins_in_last_chance) = (0, 0);
    let (mut coins_with_small_hand, mut coins_emptying_deck) = (0, 0);
    let mut coin_phases: HashSet<Phase> = HashSet::new();
    let mut final_points = 0;

    for seed in 0..GAMES {
        // A failure names the seed, so it can be replayed on its own.
        let (last, report) = catch_unwind(AssertUnwindSafe(|| checked_random_game(seed)))
            .unwrap_or_else(|panic| {
                eprintln!("the random game with seed {seed} failed");
                resume_unwind(panic)
            });
        actions += report.actions;
        coins_spent += report.coins_spent;
        coins_in_last_chance += report.coins_in_last_chance;
        coins_with_small_hand += report.coins_with_small_hand;
        coins_emptying_deck += report.coins_emptying_deck;
        coin_phases.extend(report.coin_phases.iter().copied());
        final_points += last.scores().iter().sum::<usize>();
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
         {green_fires_with_nothing}\n\
         SpendCoin: {coins_spent} ({:.2} per game), in {} different phases, in the last chance: \
         {coins_in_last_chance}\n\
         coins spent with a hand below 2: {coins_with_small_hand}, coins whose draw emptied the \
         deck: {coins_emptying_deck}\n\
         average final score per player: {:.2}",
        coins_spent as f64 / GAMES as f64,
        coin_phases.len(),
        final_points as f64 / (2 * GAMES) as f64,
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
    assert!(coins_spent >= 5_000, "only {coins_spent} SpendCoin actions");
    assert!(
        coin_phases.len() >= 12,
        "SpendCoin was seen in only {} different phases",
        coin_phases.len()
    );
    // Measured over these 3,000 games: all 6 coins are spent in every game (18,000), in 15 phases.
    // None is spent in the last chance, because by then both players have spent every coin, and
    // only 49 are spent with a hand below 2. Those two are asserted in the coin-shy test below.
    assert!(by_bag > 0, "no game ended by emptying the bag");
    // The other trigger, drawing the last goal card, is asserted only in `tests/turn_rules.rs` and
    // `tests/coin.rs`, on built positions. It is not asserted here because it has never happened
    // in these games (0 games ended by the deck, and 0 coins drew the last card), and I cannot
    // prove it is impossible. The deck of 38 only shrinks when a player draws more than they
    // bottom: a REFRESH after scoring, or a coin with a hand below 2. It needs about 38 such
    // cards within the 30 turns of a game, and random play scores about 1.7 cards a game.
    assert!(
        games_with_last_chance_scoring > 0,
        "no game scored a card on the last chance"
    );
    assert!(one_wins > 0 && two_wins > 0, "one player never won");
}

/// The games the coin-shy policy plays. Fewer than the uniform test, as it exists to reach the
/// states the uniform policy cannot: a coin in hand on the last chance.
const SHY_GAMES: u64 = 1_500;

#[test]
fn coin_shy_random_games_obey_every_law_and_spend_coins_late() {
    let mut coins_spent = 0;
    let (mut coins_in_last_chance, mut coins_with_small_hand) = (0, 0);
    let mut coins_emptying_deck = 0;
    let (mut games_ended_by_the_deck, mut games_with_unspent_coins) = (0, 0);
    let mut coin_phases: HashSet<Phase> = HashSet::new();
    for seed in 0..SHY_GAMES {
        let (last, report) = catch_unwind(AssertUnwindSafe(|| checked_coin_shy_game(seed)))
            .unwrap_or_else(|panic| {
                eprintln!("the coin-shy random game with seed {seed} failed");
                resume_unwind(panic)
            });
        coins_spent += report.coins_spent;
        coins_in_last_chance += report.coins_in_last_chance;
        coins_with_small_hand += report.coins_with_small_hand;
        coins_emptying_deck += report.coins_emptying_deck;
        coin_phases.extend(report.coin_phases.iter().copied());
        games_ended_by_the_deck += usize::from(report.trigger == Trigger::Deck);
        games_with_unspent_coins +=
            usize::from(last.coins(Player::One) + last.coins(Player::Two) > 0);
    }
    println!(
        "{SHY_GAMES} coin-shy games\n\
         SpendCoin: {coins_spent} ({:.2} per game), in {} different phases, in the last chance: \
         {coins_in_last_chance}\n\
         coins spent with a hand below 2: {coins_with_small_hand}, coins whose draw emptied the \
         deck: {coins_emptying_deck}, games ended by the deck: {games_ended_by_the_deck}\n\
         games that ended with a coin unspent: {games_with_unspent_coins}",
        coins_spent as f64 / SHY_GAMES as f64,
        coin_phases.len(),
    );
    // Measured over these 1,500 games: 6,564 coins (4.38 per game) in 16 phases, 441 in the last
    // chance and 328 with a hand below 2. No coin drew the last card and no game ended by the deck,
    // as in the uniform games, so those two are not asserted. The floors are the 100 asked for.
    assert!(
        coins_in_last_chance >= 100,
        "only {coins_in_last_chance} coins were spent in the last chance"
    );
    assert!(
        coins_with_small_hand >= 100,
        "only {coins_with_small_hand} coins were spent with a hand below 2"
    );
    assert!(
        games_with_unspent_coins > 0,
        "every game spent every coin, so this policy is not shy"
    );
}

// ---- L17 and the observation, at every state of random games ---------------------------------

/// The games played for the L17 checks. Each state of each game is checked for both players and
/// for two reshuffle seeds, so this is far fewer than the games above.
const L17_GAMES: u64 = 300;

/// What the L17 checker keeps track of by watching the actions, without asking the engine: the
/// cards each player has put on the bottom, in order, and whether the player to move has spent a
/// coin this turn.
#[derive(Default)]
struct Watched {
    bottomed: [Vec<CardId>; PLAYER_COUNT],
    coin_spent: bool,
}

impl Watched {
    fn watch(&mut self, before: &GameState, action: Action) {
        match action {
            Action::BottomCard(card) => self.bottomed[before.to_move().index()].push(card),
            Action::SpendCoin => self.coin_spent = true,
            Action::Done if before.phase() == Phase::Score => self.coin_spent = false,
            _ => {}
        }
    }
}

fn board_kinds(state: &GameState) -> Vec<Vec<TokenKind>> {
    (0..SPACE_COUNT)
        .map(|i| {
            let space = SpaceId::new(i).unwrap();
            let tokens = state.stack(space).tokens();
            tokens.iter().map(|t| t.kind()).collect()
        })
        .collect()
}

/// The points on a player's scored cards, coins left out.
fn points_on_cards(state: &GameState, player: Player) -> usize {
    state
        .scored(player)
        .iter()
        .map(|&card| usize::from(goal_card(card).points))
        .sum()
}

/// Everything the observation of `viewer` should say, worked out from the accessors and from what
/// was watched, and compared field by field with what the engine produced.
fn assert_observation_is_right(state: &GameState, viewer: Player, watched: &Watched) {
    let o: Observation = state.observation(viewer);
    assert_eq!(o.viewer, viewer);
    assert_eq!(o.to_move, state.to_move());
    assert_eq!(o.first_player, state.first_player());
    assert_eq!(o.phase, state.phase());
    assert_eq!(o.end_triggered, state.end_triggered());
    assert_eq!(o.coin_spent_this_turn, watched.coin_spent);

    // The board, with a token's fired flag read from the list of tokens fired this turn.
    for (index, stack) in o.board.iter().enumerate() {
        let tokens = state.stack(SpaceId::new(index).unwrap()).tokens();
        assert_eq!(stack.len(), tokens.len());
        for (seen, token) in stack.iter().zip(tokens) {
            assert_eq!(seen.kind, token.kind());
            assert_eq!(
                seen.fired_this_turn,
                state.fired_this_turn().contains(token)
            );
        }
    }

    // A Sky's three tokens, while it is to pick, are hidden from the other player, and counted in
    // that player's bag.
    let three_hidden = state.held().len() == 3 && state.to_move() != viewer;
    let mut held: Vec<TokenKind> = state.held().iter().map(|t| t.kind()).collect();
    let mut bag = [0; TOKEN_KIND_COUNT];
    for token in state.bag() {
        bag[token.kind().index()] += 1;
    }
    if three_hidden {
        assert_eq!(o.held, HeldTokens::Hidden(3));
        for kind in &held {
            bag[kind.index()] += 1;
        }
    } else {
        held.sort();
        assert_eq!(o.held, HeldTokens::Seen(held));
    }
    assert_eq!(o.bag, bag);
    let mut extras = [0; TOKEN_KIND_COUNT];
    for token in state.extras() {
        extras[token.kind().index()] += 1;
    }
    assert_eq!(o.extras, extras);

    for player in Player::ALL {
        let i = player.index();
        let points = points_on_cards(state, player);
        assert_eq!(o.coins[i], state.coins(player));
        assert_eq!(o.coins_spent[i], state.coins_spent(player));
        assert_eq!(o.hand_sizes[i], state.hand(player).len());
        assert_eq!(o.scored[i], state.scored(player));
        assert_eq!(o.card_points[i], points);
        let total = points + state.coins(player) * components().coin_value;
        assert_eq!(o.scores[i], total);
        assert_eq!(o.score_text(player), format!("{points}({total})"));
    }
    assert_eq!(o.deck_size, state.deck().len());
    assert_eq!(o.hand, state.hand(viewer));
    assert_eq!(o.bottomed, watched.bottomed[viewer.index()]);

    // Goal cards not yet seen: all 42, less the viewer's hand, both scored piles, and the cards
    // the viewer put on the bottom.
    let mut seen = [false; CARD_COUNT + 1];
    for &card in state.hand(viewer) {
        seen[card.number()] = true;
    }
    for player in Player::ALL {
        for &card in state.scored(player) {
            seen[card.number()] = true;
        }
    }
    for &card in &watched.bottomed[viewer.index()] {
        seen[card.number()] = true;
    }
    let unseen: Vec<CardId> = (1..=CARD_COUNT)
        .filter(|&n| !seen[n])
        .filter_map(CardId::new)
        .collect();
    assert_eq!(o.unseen_cards(), unseen);
}

/// How often the reshuffles changed what they are meant to change, and how often they could have.
#[derive(Default)]
struct Changes {
    hand_chances: usize,
    hand_changed: usize,
    deck_chances: usize,
    deck_changed: usize,
    bag_chances: usize,
    bag_changed: usize,
    sky_chances: usize,
    sky_changed: usize,
    checked_states: usize,
}

/// L17 at one state: for both viewers, a state reshuffled from two different seeds gives the same
/// observation, still obeys L1 to L4, and shows the viewer the same public facts. Also checks
/// that the observation itself is right.
fn check_no_peeking(state: &GameState, watched: &Watched, salt: u64, changes: &mut Changes) {
    for viewer in Player::ALL {
        let opponent = viewer.other();
        assert_observation_is_right(state, viewer, watched);
        let seen = state.observation(viewer);
        for k in 0..2 {
            let again = state.with_hidden_reshuffled(viewer, salt * 2 + k);
            changes.checked_states += 1;
            assert_eq!(
                again.observation(viewer),
                seen,
                "L17: the viewer saw a change"
            );
            check_all(&again);
            assert_eq!(board_kinds(&again), board_kinds(state));
            assert_eq!(again.hand(viewer), state.hand(viewer));
            for player in Player::ALL {
                assert_eq!(again.scored(player), state.scored(player));
                assert_eq!(again.coins(player), state.coins(player));
                assert_eq!(again.coins_spent(player), state.coins_spent(player));
                assert_eq!(again.hand(player).len(), state.hand(player).len());
            }
            assert_eq!(again.deck().len(), state.deck().len());
            assert_eq!(again.bag().len(), state.bag().len());
            assert_eq!(again.extras(), state.extras());
            assert_eq!(again.phase(), state.phase());
            assert_eq!(again.fired_this_turn(), state.fired_this_turn());
            if state.to_move() == viewer {
                assert_eq!(again.legal_actions(), state.legal_actions());
            }

            // Does the reshuffle really deal the hidden things again? Count the times it could
            // have, and the times it did.
            if !state.hand(opponent).is_empty() && !state.deck().is_empty() {
                changes.hand_chances += 1;
                changes.hand_changed += usize::from(again.hand(opponent) != state.hand(opponent));
            }
            if state.deck().len() >= 2 {
                changes.deck_chances += 1;
                changes.deck_changed += usize::from(again.deck() != state.deck());
            }
            if state.bag().len() >= 2 {
                changes.bag_chances += 1;
                changes.bag_changed += usize::from(again.bag() != state.bag());
            }
            if state.held().len() == 3 && state.to_move() != viewer {
                changes.sky_chances += 1;
                changes.sky_changed += usize::from(again.held() != state.held());
            }
        }
    }
}

#[test]
fn l17_hidden_information_never_changes_what_a_player_sees() {
    let mut changes = Changes::default();
    let started = std::time::Instant::now();
    for seed in 0..L17_GAMES {
        let mut rng = policy_rng(seed ^ 0x17);
        let mut watched = Watched::default();
        let mut step = 0;
        let start = GameState::new(seed);
        check_no_peeking(&start, &watched, seed * 100_000, &mut changes);
        // A failure names the seed, so it can be replayed on its own.
        let played = catch_unwind(AssertUnwindSafe(|| {
            play::play(seed, play::uniform(&mut rng), |before, action, after| {
                step += 1;
                watched.watch(before, action);
                check_no_peeking(after, &watched, seed * 100_000 + step, &mut changes);
            })
        }));
        if let Err(panic) = played {
            eprintln!("the L17 game with seed {seed} failed at step {step}");
            resume_unwind(panic);
        }
    }
    println!(
        "{L17_GAMES} games, {} reshuffled states checked in {:.1?}\n\
         opponent's hand changed in {} of {}, deck in {} of {}, bag in {} of {}, a Sky's three \
         in {} of {}",
        changes.checked_states,
        started.elapsed(),
        changes.hand_changed,
        changes.hand_chances,
        changes.deck_changed,
        changes.deck_chances,
        changes.bag_changed,
        changes.bag_chances,
        changes.sky_changed,
        changes.sky_chances,
    );
    // The reshuffle must really change what is hidden, or the checks above prove nothing. A
    // reshuffle can leave a small pool as it was by chance, so the floor is half the chances.
    for (what, changed, chances) in [
        (
            "opponent's hand",
            changes.hand_changed,
            changes.hand_chances,
        ),
        ("deck", changes.deck_changed, changes.deck_chances),
        ("bag", changes.bag_changed, changes.bag_chances),
    ] {
        assert!(
            chances >= 10_000,
            "only {chances} states could change the {what}"
        );
        assert!(
            changed * 2 >= chances,
            "the {what} changed in only {changed} of {chances} reshuffles"
        );
    }
    assert!(
        changes.sky_chances >= 500,
        "only {} states held a Sky's hidden three",
        changes.sky_chances
    );
    assert!(
        changes.sky_changed * 2 >= changes.sky_chances,
        "a Sky's three changed in only {} of {} reshuffles",
        changes.sky_changed,
        changes.sky_chances
    );
}
