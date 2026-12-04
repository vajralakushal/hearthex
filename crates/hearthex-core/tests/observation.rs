//! `GameState::observation(viewer)`: exactly the "Visible to" column of `RULES.md` §8 (R-10), with
//! the scores written as in R-33 and the bottomed history of R-12.
//!
//! Every test starts from a hand-made position. Sky picks are reached by playing real actions:
//! place a Sky, fire it, and the three tokens it pulled are in hand. Each expected value is read
//! from the `GameState` accessors by code in this file, never from the observation under test.

mod common;
#[path = "common/sketch.rs"]
mod sketch;

use common::laws::check_all;
use hearthex_core::{
    goal_card, goal_cards, Action, CardId, Color, GameState, HeldTokens, Observation, Phase,
    Player, Position, SeenToken, SpaceId, TokenKind, CARD_COUNT, SPACE_COUNT, TOKEN_KIND_COUNT,
};
use sketch::{apply_all, at, card, solid};
use Color::{Navy, Red, Sky};
use Player::{One, Two};

// ---- Helpers ---------------------------------------------------------------------------------

fn cards(numbers: &[usize]) -> Vec<CardId> {
    numbers.iter().map(|&n| card(n)).collect()
}

fn bottom(number: usize) -> Action {
    Action::BottomCard(card(number))
}

/// How many tokens of each kind are in `tokens`.
fn counts_of(tokens: impl IntoIterator<Item = TokenKind>) -> [usize; TOKEN_KIND_COUNT] {
    let mut counts = [0; TOKEN_KIND_COUNT];
    for kind in tokens {
        counts[kind.index()] += 1;
    }
    counts
}

fn bag_counts(state: &GameState) -> [usize; TOKEN_KIND_COUNT] {
    counts_of(state.bag().iter().map(|t| t.kind()))
}

/// The bag as it was before a Sky pulled its three: the bag now plus the three in hand.
fn bag_counts_before_the_pull(state: &GameState) -> [usize; TOKEN_KIND_COUNT] {
    counts_of(state.bag().iter().chain(state.held()).map(|t| t.kind()))
}

fn held_kinds(state: &GameState) -> Vec<TokenKind> {
    let mut kinds: Vec<TokenKind> = state.held().iter().map(|t| t.kind()).collect();
    kinds.sort();
    kinds
}

/// The points on a player's scored cards, coins left out.
fn card_points(state: &GameState, player: Player) -> usize {
    state
        .scored(player)
        .iter()
        .map(|&c| usize::from(goal_card(c).points))
        .sum()
}

/// The first `count` goal cards worth `points`, lowest number first.
fn cards_worth(points: u8, count: usize) -> Vec<CardId> {
    goal_cards()
        .iter()
        .filter(|c| c.points == points)
        .map(|c| c.id)
        .take(count)
        .collect()
}

fn score_phase() -> Position {
    Position::new().phase(Phase::Score).to_move(One)
}

/// Player One holds cards 1 and 2 and Player Two holds 3 and 4. The deck runs 5, 6, 7, ...
fn hands() -> Position {
    Position::new()
        .hand(One, &cards(&[1, 2]))
        .hand(Two, &cards(&[3, 4]))
}

/// Player One has placed a Sky on the centre and fired it: three tokens are in hand, to pick from.
fn sky_pick(position: Position) -> GameState {
    let mut state = position
        .phase(Phase::Place)
        .held(solid(Sky))
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Space(at(0, 0)), Action::Fire(Sky)]);
    assert_eq!(state.phase(), Phase::SkyPick);
    assert_eq!(state.held().len(), 3);
    state
}

/// Compiles only if `T` borrows nothing.
fn assert_owned<T: 'static>(_: &T) {}

// ---- Plain facts both players see ------------------------------------------------------------

#[test]
fn an_observation_owns_its_data_and_outlives_the_state() {
    let state = GameState::new(5);
    let observation = state.observation(One);
    assert_owned(&observation);
    let copy: Observation = observation.clone();
    drop(state);
    assert_eq!(copy, observation);
}

#[test]
fn the_turn_facts_are_shown_to_both_players() {
    let state = score_phase().to_move(Two).build().unwrap();
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.viewer, viewer);
        assert_eq!(o.to_move, Two);
        assert_eq!(o.first_player, state.first_player());
        assert_eq!(o.phase, Phase::Score);
        assert!(!o.end_triggered);
        assert!(!o.coin_spent_this_turn);
        assert_eq!(o.bottom_return, None);
        assert!(!o.placing_kept_sky_token);
    }
    let last = Position::new().phase(Phase::LastChance).build().unwrap();
    assert!(last.observation(One).end_triggered);
    assert!(last.observation(Two).end_triggered);
}

#[test]
fn the_first_player_is_the_one_the_setup_chose() {
    for seed in 0..20 {
        let state = GameState::new(seed);
        for viewer in Player::ALL {
            assert_eq!(state.observation(viewer).first_player, state.first_player());
        }
    }
}

// ---- The board -------------------------------------------------------------------------------

#[test]
fn every_stack_is_shown_in_full_from_bottom_to_top_to_both_players() {
    let state = Position::new()
        .stack(at(0, 0), &[solid(Red), solid(Navy), solid(Sky)])
        .stack(at(1, 0), &[solid(Navy)])
        .stack(at(-1, 1), &[TokenKind::hybrid(3).unwrap(), solid(Red)])
        .build()
        .unwrap();
    let expect = |space: SpaceId| -> Vec<SeenToken> {
        state
            .stack(space)
            .tokens()
            .iter()
            .map(|t| SeenToken {
                kind: t.kind(),
                fired_this_turn: false,
            })
            .collect()
    };
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        for index in 0..SPACE_COUNT {
            let space = SpaceId::new(index).unwrap();
            assert_eq!(o.board[index], expect(space), "space {index}");
        }
        let centre: Vec<TokenKind> = o.board[at(0, 0).index()].iter().map(|t| t.kind).collect();
        assert_eq!(centre, [solid(Red), solid(Navy), solid(Sky)]);
        assert!(o.board[at(0, -1).index()].is_empty());
    }
}

#[test]
fn a_token_that_fired_this_turn_is_marked_for_both_players_until_the_turn_passes() {
    // A Red placed on (0,0) fires and moves the Navy at (1,0) to (1,-1).
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Red))
        .stack(at(1, 0), &[solid(Navy)])
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Space(at(0, 0))]);
    for viewer in Player::ALL {
        assert!(!state.observation(viewer).board[at(0, 0).index()][0].fired_this_turn);
    }
    apply_all(&mut state, &[Action::Fire(Red)]);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert!(o.board[at(0, 0).index()][0].fired_this_turn);
        assert!(!o.board[at(1, 0).index()][0].fired_this_turn);
    }
    apply_all(
        &mut state,
        &[Action::Space(at(1, 0)), Action::Space(at(1, -1))],
    );
    assert_eq!(state.phase(), Phase::Score);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        let flags = o
            .board
            .iter()
            .flatten()
            .filter(|t| t.fired_this_turn)
            .count();
        assert_eq!(flags, state.fired_this_turn().len());
        assert_eq!(flags, 1);
    }
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.to_move(), Two);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert!(o.board.iter().flatten().all(|t| !t.fired_this_turn));
    }
}

#[test]
fn the_firing_space_and_the_chosen_source_are_shown_to_both_players() {
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Red))
        .stack(at(1, 0), &[solid(Navy)])
        .build()
        .unwrap();
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!((o.firing_space, o.source), (None, None));
    }
    apply_all(&mut state, &[Action::Space(at(0, 0)), Action::Fire(Red)]);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.firing_space, Some(at(0, 0)));
        assert_eq!(o.source, None);
    }
    apply_all(&mut state, &[Action::Space(at(1, 0))]);
    assert_eq!(state.phase(), Phase::RedDestination);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.firing_space, Some(at(0, 0)));
        assert_eq!(o.source, Some(at(1, 0)));
    }
}

#[test]
fn navy_progress_shows_where_the_first_token_went() {
    // A Navy on (0,0) moves the Red at (1,0) to (1,-1). The second move may not take it again.
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Navy))
        .stack(at(1, 0), &[solid(Red)])
        .stack(at(-1, 0), &[solid(Sky)])
        .build()
        .unwrap();
    apply_all(
        &mut state,
        &[
            Action::Space(at(0, 0)),
            Action::Fire(Navy),
            Action::Space(at(1, 0)),
        ],
    );
    for viewer in Player::ALL {
        assert_eq!(state.observation(viewer).navy_moved, None);
    }
    apply_all(&mut state, &[Action::Space(at(1, -1))]);
    assert_eq!(state.phase(), Phase::NavySecondSource);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.navy_moved, Some(at(1, -1)));
        assert_eq!(o.firing_space, Some(at(0, 0)));
    }
    apply_all(&mut state, &[Action::Done]);
    for viewer in Player::ALL {
        assert_eq!(state.observation(viewer).navy_moved, None);
    }
}

// ---- The bag and the extras ------------------------------------------------------------------

#[test]
fn the_bag_and_the_extras_are_shown_as_counts_per_kind_to_both_players() {
    let state = GameState::new(11);
    let extras = counts_of(state.extras().iter().map(|t| t.kind()));
    assert_eq!(extras.iter().sum::<usize>(), 6, "setup sets 6 tokens aside");
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.bag, bag_counts(&state));
        assert_eq!(o.extras, extras);
    }
}

#[test]
fn the_bag_is_never_shown_in_order() {
    let kinds: Vec<TokenKind> = Color::ALL
        .iter()
        .flat_map(|&c| [solid(c); 5])
        .chain((0..6).map(|i| TokenKind::hybrid(i).unwrap()))
        .collect();
    let mut backwards = kinds.clone();
    backwards.reverse();
    let build = |bag: &[TokenKind]| Position::new().bag(bag).build().unwrap();
    let (forward, reversed) = (build(&kinds), build(&backwards));
    assert_ne!(
        forward.bag(),
        reversed.bag(),
        "the two bags are in different orders"
    );
    for viewer in Player::ALL {
        assert_eq!(forward.observation(viewer), reversed.observation(viewer));
    }
}

// ---- Tokens in hand --------------------------------------------------------------------------

#[test]
fn a_pulled_token_is_shown_to_both_players_and_the_bag_counts_drop_by_it() {
    let mut state = Position::new().build().unwrap();
    let before = bag_counts(&state);
    apply_all(&mut state, &[Action::Pull]);
    let pulled = state.held()[0].kind();
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.held, HeldTokens::Seen(vec![pulled]));
        assert_eq!(o.bag, bag_counts(&state));
        assert_eq!(o.bag[pulled.index()] + 1, before[pulled.index()]);
    }
}

#[test]
fn a_sky_shows_its_three_tokens_to_the_firing_player_and_only_the_count_to_the_opponent() {
    let state = sky_pick(hands());
    let firer = state.observation(One);
    let other = state.observation(Two);
    assert_eq!(firer.held, HeldTokens::Seen(held_kinds(&state)));
    assert_eq!(other.held, HeldTokens::Hidden(3));
    assert_eq!((firer.to_move, other.to_move), (One, One));
}

#[test]
fn the_opponents_bag_counts_still_include_the_three_tokens_a_sky_holds() {
    let state = sky_pick(Position::new());
    let before_pull = bag_counts_before_the_pull(&state);

    let opponent = state.observation(Two);
    assert_eq!(opponent.bag, before_pull, "nothing about the 3 leaks");
    assert_ne!(opponent.bag, bag_counts(&state));

    let firer = state.observation(One);
    assert_eq!(
        firer.bag,
        bag_counts(&state),
        "the firer sees them in hand instead"
    );
    let in_hand = counts_of(state.held().iter().map(|t| t.kind()));
    for (kind, &held) in in_hand.iter().enumerate() {
        assert_eq!(firer.bag[kind] + held, opponent.bag[kind]);
    }
}

#[test]
fn the_opponents_view_does_not_depend_on_which_three_tokens_the_sky_pulled() {
    // The same position pulls different tokens under different seeds. The opponent sees the same.
    let mut pulls = std::collections::HashSet::new();
    let mut opponent_views = std::collections::HashSet::new();
    for seed in 0..40 {
        let state = sky_pick(hands().seed(seed));
        pulls.insert(held_kinds(&state));
        opponent_views.insert(format!("{:?}", state.observation(Two)));
    }
    assert!(pulls.len() > 1, "the seeds pulled different tokens");
    assert_eq!(
        opponent_views.len(),
        1,
        "the opponent could not tell them apart"
    );
}

#[test]
fn the_three_stay_hidden_from_the_opponent_when_a_coin_interrupts_the_pick() {
    let mut state = sky_pick(hands());
    apply_all(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.phase(), Phase::Bottom);
    let firer = state.observation(One);
    let other = state.observation(Two);
    assert_eq!(firer.bottom_return, Some(Phase::SkyPick));
    assert_eq!(firer.held, HeldTokens::Seen(held_kinds(&state)));
    assert_eq!(other.held, HeldTokens::Hidden(3));
    assert_eq!(other.bag, bag_counts_before_the_pull(&state));
}

#[test]
fn after_the_pick_the_kept_token_is_shown_to_both_and_the_two_returned_are_in_the_bag_counts() {
    let mut state = sky_pick(hands());
    let before_pick = state.observation(Two).bag;
    let kept = state.held()[0].kind();
    apply_all(&mut state, &[Action::PickToken(kept)]);
    assert_eq!(state.phase(), Phase::Place);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.held, HeldTokens::Seen(vec![kept]));
        assert!(o.placing_kept_sky_token);
        assert_eq!(o.bag, bag_counts(&state));
        let mut expected = before_pick;
        expected[kept.index()] -= 1;
        assert_eq!(o.bag, expected, "only the kept token left the bag counts");
    }
}

// ---- Coins, hands, deck ----------------------------------------------------------------------

#[test]
fn coins_hand_sizes_and_deck_size_are_shown_to_both_players() {
    let state = hands()
        .coins(One, 2)
        .coins(Two, 3)
        .phase(Phase::Score)
        .build()
        .unwrap();
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.coins, [2, 3]);
        assert_eq!(o.coins_spent, [1, 0]);
        assert_eq!(o.hand_sizes, [2, 2]);
        assert_eq!(o.deck_size, state.deck().len());
        assert_eq!(o.deck_size, CARD_COUNT - 4);
    }
}

#[test]
fn the_coin_flag_is_shown_to_both_players_and_clears_when_the_turn_passes() {
    let mut state = hands().phase(Phase::Score).build().unwrap();
    for viewer in Player::ALL {
        assert!(!state.observation(viewer).coin_spent_this_turn);
    }
    apply_all(&mut state, &[Action::SpendCoin]);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert!(o.coin_spent_this_turn);
        assert_eq!(o.coins, [2, 3]);
        assert_eq!(o.coins_spent, [1, 0]);
        assert_eq!(o.hand_sizes, [4, 2]);
    }
    apply_all(&mut state, &[bottom(5), bottom(6), Action::Done]);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert!(
            !o.coin_spent_this_turn,
            "the next turn starts with no coin spent"
        );
        assert_eq!(o.hand_sizes, [2, 2]);
    }
}

// ---- Cards -----------------------------------------------------------------------------------

#[test]
fn the_own_hand_is_shown_to_its_owner_only() {
    let state = hands().build().unwrap();
    let one = state.observation(One);
    let two = state.observation(Two);
    assert_eq!(one.hand, cards(&[1, 2]));
    assert_eq!(two.hand, cards(&[3, 4]));
    assert_eq!(one.hand_sizes, two.hand_sizes);
    // Nothing else in the observation can carry the opponent's cards.
    assert!(one.unseen_cards().contains(&card(3)));
    assert!(two.unseen_cards().contains(&card(1)));
    for number in [3, 4] {
        assert!(!one.scored.iter().flatten().any(|&c| c == card(number)));
        assert!(!one.bottomed.contains(&card(number)));
    }
}

#[test]
fn both_scored_piles_are_shown_to_both_players_card_by_card() {
    let state = hands()
        .scored(One, &cards(&[7, 9]))
        .scored(Two, &cards(&[20]))
        .build()
        .unwrap();
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.scored[One.index()], cards(&[7, 9]));
        assert_eq!(o.scored[Two.index()], cards(&[20]));
    }
}

#[test]
fn card_points_is_the_running_score_and_scores_adds_the_unspent_coins() {
    // Two cards worth 3 each, and one coin: 6 on cards, 7 with the coin. R-33.
    let scored = cards_worth(3, 2);
    let state = score_phase()
        .scored(One, &scored)
        .coins(One, 1)
        .build()
        .unwrap();
    assert_eq!(card_points(&state, One), 6);
    assert_eq!(state.card_points(), [6, 0]);
    assert_eq!(state.scores(), [7, 3]);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.card_points, [6, 0]);
        assert_eq!(o.scores, [7, 3]);
    }
}

#[test]
fn card_points_ignores_coins_whatever_the_cards_are() {
    for coins in 0..=3 {
        let scored = cards_worth(2, 3);
        let state = score_phase()
            .scored(Two, &scored)
            .coins(Two, coins)
            .build()
            .unwrap();
        assert_eq!(state.card_points(), [0, 6]);
        assert_eq!(state.scores()[Two.index()], 6 + coins);
    }
}

#[test]
fn score_text_is_card_points_then_the_total_with_coins_in_brackets() {
    let scored = cards_worth(3, 2);
    let state = score_phase()
        .scored(One, &scored)
        .coins(One, 1)
        .build()
        .unwrap();
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.score_text(One), "6(7)");
        assert_eq!(o.score_text(Two), "0(3)", "no cards, all 3 coins");
    }
    let no_coins = score_phase()
        .scored(One, &scored)
        .coins(One, 0)
        .build()
        .unwrap();
    assert_eq!(
        no_coins.observation(Two).score_text(One),
        "6(6)",
        "always both numbers"
    );
}

#[test]
fn spending_a_coin_turns_6_9_into_6_8_and_the_card_points_stay_at_6() {
    let scored = cards_worth(3, 2);
    let mut state = score_phase()
        .scored(One, &scored)
        .coins(One, 3)
        .build()
        .unwrap();
    for viewer in Player::ALL {
        assert_eq!(state.observation(viewer).score_text(One), "6(9)");
    }
    apply_all(&mut state, &[Action::SpendCoin]);
    for viewer in Player::ALL {
        let o = state.observation(viewer);
        assert_eq!(o.score_text(One), "6(8)");
        assert_eq!(o.card_points[One.index()], 6);
    }
    assert_eq!(state.card_points()[One.index()], 6);
}

// ---- The cards a player put on the bottom ----------------------------------------------------

#[test]
fn the_bottomed_cards_are_shown_to_their_owner_in_order_and_not_to_the_opponent() {
    let mut state = hands().phase(Phase::Score).build().unwrap();
    for viewer in Player::ALL {
        assert!(state.observation(viewer).bottomed.is_empty());
    }
    apply_all(&mut state, &[Action::SpendCoin, bottom(5), bottom(1)]);
    assert_eq!(state.bottomed(One), cards(&[5, 1]));
    assert!(state.bottomed(Two).is_empty());
    assert_eq!(state.observation(One).bottomed, cards(&[5, 1]));
    assert!(state.observation(Two).bottomed.is_empty());
}

#[test]
fn each_player_sees_only_their_own_bottomed_cards() {
    let mut state = hands().phase(Phase::Score).build().unwrap();
    apply_all(
        &mut state,
        &[Action::SpendCoin, bottom(5), bottom(1), Action::Done],
    );
    assert_eq!(state.to_move(), Two);
    // Player Two holds 3 and 4 and draws the top two cards of the deck, 7 and 8.
    apply_all(&mut state, &[Action::SpendCoin, bottom(8), bottom(3)]);
    assert_eq!(state.observation(One).bottomed, cards(&[5, 1]));
    assert_eq!(state.observation(Two).bottomed, cards(&[8, 3]));
}

#[test]
fn the_bottomed_history_is_never_pruned_when_a_bottomed_card_is_drawn_again() {
    // The deck holds 10, 11, 12 and nothing else. Player One draws 10 and 11, bottoms 10 and 1,
    // so the deck is 12, 10, 1. Player Two then draws 12 and 10: card 10 is now in Two's hand.
    let parked: Vec<CardId> = (1..=CARD_COUNT)
        .filter(|n| ![1, 2, 3, 4, 10, 11, 12].contains(n))
        .map(card)
        .collect();
    let mut state = Position::new()
        .phase(Phase::Score)
        .hand(One, &cards(&[1, 2]))
        .hand(Two, &cards(&[3, 4]))
        .deck(&cards(&[10, 11, 12]))
        .scored(Two, &parked)
        .build()
        .unwrap();
    apply_all(
        &mut state,
        &[Action::SpendCoin, bottom(10), bottom(1), Action::Done],
    );
    assert_eq!(state.deck(), cards(&[12, 10, 1]));
    apply_all(&mut state, &[Action::SpendCoin]);
    assert!(
        state.hand(Two).contains(&card(10)),
        "Player Two drew the card One bottomed"
    );
    let one = state.observation(One);
    assert_eq!(
        one.bottomed,
        cards(&[10, 1]),
        "One's history still lists it"
    );
    assert!(!one.unseen_cards().contains(&card(10)));
    assert!(!one.unseen_cards().contains(&card(1)));
}

#[test]
fn unseen_cards_are_all_42_minus_own_hand_both_scored_piles_and_own_bottomed_cards() {
    let all_but = |left_out: &[usize]| -> Vec<CardId> {
        (1..=CARD_COUNT)
            .filter(|n| !left_out.contains(n))
            .map(card)
            .collect()
    };
    // One: hand 1, 2. Two: hand 3, 4. Scored: One has 6, Two has 7.
    let state = hands()
        .scored(One, &cards(&[6]))
        .scored(Two, &cards(&[7]))
        .build()
        .unwrap();
    assert_eq!(
        state.observation(One).unseen_cards(),
        all_but(&[1, 2, 6, 7])
    );
    assert_eq!(
        state.observation(Two).unseen_cards(),
        all_but(&[3, 4, 6, 7])
    );
    assert_eq!(state.observation(One).unseen_cards().len(), 38);

    // Own bottomed cards are seen. The opponent's are not.
    let mut state = hands().phase(Phase::Score).build().unwrap();
    apply_all(
        &mut state,
        &[Action::SpendCoin, bottom(5), bottom(1), Action::Done],
    );
    apply_all(&mut state, &[Action::SpendCoin, bottom(8), bottom(3)]);
    // One's hand is 2, 6 and Two's is 4, 7. Both scored piles are empty.
    assert_eq!(state.hand(One), cards(&[2, 6]));
    assert_eq!(state.hand(Two), cards(&[4, 7]));
    assert_eq!(
        state.observation(One).unseen_cards(),
        all_but(&[2, 6, 5, 1])
    );
    assert_eq!(
        state.observation(Two).unseen_cards(),
        all_but(&[4, 7, 8, 3])
    );
}

// ---- What is hidden --------------------------------------------------------------------------

#[test]
fn two_states_that_differ_only_in_hidden_information_give_identical_observations() {
    let base = |two_hand: &[CardId], deck_top: &[CardId]| {
        Position::new()
            .hand(One, &cards(&[1, 2]))
            .hand(Two, two_hand)
            .deck(deck_top)
            .build()
            .unwrap()
    };
    let a = base(&cards(&[3, 4]), &cards(&[5, 6, 7]));
    let b = base(&cards(&[7, 6]), &cards(&[4, 3, 5]));
    assert_ne!(a.hand(Two), b.hand(Two));
    assert_ne!(a.deck(), b.deck());
    assert_eq!(a.observation(One), b.observation(One));
    assert_ne!(
        a.observation(Two),
        b.observation(Two),
        "Two's own hand differs"
    );
    check_all(&a);
    check_all(&b);
}

#[test]
fn a_difference_in_what_the_viewer_can_see_gives_a_different_observation() {
    let a = hands().build().unwrap();
    let b = hands().coins(Two, 2).build().unwrap();
    assert_ne!(a.observation(One), b.observation(One), "coins are public");
    let c = hands().stack(at(0, 0), &[solid(Red)]).build().unwrap();
    assert_ne!(
        a.observation(One),
        c.observation(One),
        "the board is public"
    );
}
