//! The position builder: what it fills in, what it refuses, and that every position it builds
//! obeys laws L1 to L4.

mod common;
#[path = "common/sketch.rs"]
mod sketch;

use common::laws::check_all;
use hearthex_core::{
    components, Action, CardId, Color, GameState, Phase, Player, Position, PositionError, SpaceId,
    TokenId, TokenKind, CARD_COUNT, SPACE_COUNT,
};
use sketch::{apply_all, at, card, solid};
use Color::{Green, Navy, Red, Yellow};
use Player::{One, Two};

fn kinds_on(state: &GameState, space: SpaceId) -> Vec<TokenKind> {
    state
        .stack(space)
        .tokens()
        .iter()
        .map(|t| t.kind())
        .collect()
}

fn kinds_of(tokens: &[TokenId]) -> Vec<TokenKind> {
    tokens.iter().map(|t| t.kind()).collect()
}

fn count(kinds: &[TokenKind], wanted: TokenKind) -> usize {
    kinds.iter().filter(|&&k| k == wanted).count()
}

#[test]
fn an_empty_builder_gives_the_defaults() {
    let state = Position::new().build().unwrap();
    check_all(&state);

    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.to_move(), One);
    assert!((0..SPACE_COUNT).all(|i| state.stack(SpaceId::new(i).unwrap()).is_empty()));
    for player in Player::ALL {
        assert!(state.hand(player).is_empty());
        assert!(state.scored(player).is_empty());
        assert_eq!(state.coins(player), components().coins_per_player);
        assert_eq!(state.coins_spent(player), 0);
    }
    assert!(state.held().is_empty());
    assert!(!state.end_triggered());

    // The deck is every card, in id order.
    let ids: Vec<usize> = state.deck().iter().map(|c| c.number()).collect();
    assert_eq!(ids, (1..=CARD_COUNT).collect::<Vec<_>>());

    // The extras are one solid of each color, and the bag is every other token.
    let extras = kinds_of(state.extras());
    for color in Color::ALL {
        assert_eq!(count(&extras, solid(color)), 1);
    }
    assert_eq!(extras.len(), 6);
    assert_eq!(state.bag().len(), 36);
}

#[test]
fn stacks_are_given_by_kind_bottom_to_top() {
    let hybrid = TokenKind::hybrid(3).unwrap();
    let state = Position::new()
        .stack(at(0, 0), &[solid(Green), hybrid, solid(Navy)])
        .stack(at(1, 0), &[solid(Red)])
        .build()
        .unwrap();
    check_all(&state);
    assert_eq!(
        kinds_on(&state, at(0, 0)),
        [solid(Green), hybrid, solid(Navy)]
    );
    assert_eq!(kinds_on(&state, at(1, 0)), [solid(Red)]);
    assert_eq!(state.stack(at(0, 0)).top().unwrap().kind(), solid(Navy));
    assert!(state.stack(at(-1, 0)).is_empty());
}

#[test]
fn the_bag_defaults_to_every_token_not_on_the_board_or_in_the_extras() {
    // All 6 yellow solids on the board: no yellow solid is left for the extras or the bag.
    let on_board = [solid(Yellow); 6];
    let state = Position::new()
        .stack(at(-2, 0), &on_board[..3])
        .stack(at(-1, 0), &on_board[3..])
        .build()
        .unwrap();
    check_all(&state);
    assert_eq!(count(&kinds_of(state.extras()), solid(Yellow)), 0);
    assert_eq!(state.extras().len(), 5);
    assert_eq!(count(&kinds_of(state.bag()), solid(Yellow)), 0);
    assert_eq!(state.bag().len(), 42 - 6 - 5);
}

#[test]
fn an_explicit_bag_and_extras_are_used_as_given() {
    // Park the other tokens in 3-high stacks so that every token is somewhere (law L1).
    let bag = [solid(Red), solid(Red), solid(Navy)];
    let extras = [solid(Green)];
    let mut leftover: Vec<TokenKind> = TokenId::all().map(|t| t.kind()).collect();
    for kind in bag.iter().chain(&extras) {
        let at = leftover.iter().position(|k| k == kind).unwrap();
        leftover.remove(at);
    }
    let mut position = Position::new().bag(&bag).extras(&extras);
    for (i, kinds) in leftover.chunks(3).enumerate() {
        position = position.stack(SpaceId::new(i).unwrap(), kinds);
    }
    let state = position.build().unwrap();
    check_all(&state);
    assert_eq!(kinds_of(state.bag()), bag);
    assert_eq!(kinds_of(state.extras()), extras);
}

#[test]
fn the_deck_order_is_from_the_top_and_the_rest_go_underneath_in_id_order() {
    let state = Position::new()
        .deck(&[card(10), card(3)])
        .hand(One, &[card(1), card(2)])
        .scored(Two, &[card(4)])
        .build()
        .unwrap();
    check_all(&state);
    let ids: Vec<usize> = state.deck().iter().map(|c| c.number()).collect();
    let mut expected = vec![10, 3];
    expected.extend((5..=CARD_COUNT).filter(|n| *n != 10 && *n != 3));
    assert_eq!(ids, expected);
    assert_eq!(state.hand(One), [card(1), card(2)]);
    assert_eq!(state.scored(Two), [card(4)]);
}

#[test]
fn coins_player_phase_and_seed_are_set() {
    let state = Position::new()
        .coins(One, 1)
        .coins(Two, 0)
        .to_move(Two)
        .phase(Phase::Score)
        .build()
        .unwrap();
    check_all(&state);
    assert_eq!((state.coins(One), state.coins_spent(One)), (1, 2));
    assert_eq!((state.coins(Two), state.coins_spent(Two)), (0, 3));
    assert_eq!(state.to_move(), Two);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.scores(), [1, 0]);
}

#[test]
fn the_same_position_and_seed_pull_the_same_token() {
    let pulled = |seed| {
        let mut state = Position::new().seed(seed).build().unwrap();
        apply_all(&mut state, &[Action::Pull]);
        state
    };
    assert_eq!(pulled(5), pulled(5));
    let tokens: std::collections::BTreeSet<_> =
        (0..40).map(|seed| pulled(seed).held().to_vec()).collect();
    assert!(tokens.len() > 5, "the seed should change the pull");
}

#[test]
fn an_end_trigger_is_derived_from_an_empty_deck_for_score_and_last_chance() {
    let all: Vec<CardId> = (1..=CARD_COUNT).filter_map(CardId::new).collect();
    let state = Position::new()
        .phase(Phase::Score)
        .scored(One, &all)
        .build()
        .unwrap();
    check_all(&state);
    assert!(state.deck().is_empty());
    assert!(state.end_triggered());

    let state = Position::new().phase(Phase::LastChance).build().unwrap();
    assert!(state.end_triggered());
}

// ---- What it refuses -------------------------------------------------------------------------

#[test]
fn more_tokens_of_a_kind_than_exist_is_an_error() {
    let seven = [solid(Red); 7];
    let result = Position::new()
        .stack(at(0, 0), &seven[..3])
        .stack(at(1, 0), &seven[3..6])
        .stack(at(2, 0), &seven[6..])
        .build();
    assert_eq!(
        result.unwrap_err(),
        PositionError::TooManyTokens {
            kind: solid(Red),
            wanted: 7,
            available: 6
        }
    );

    // Only one of each hybrid exists.
    let hybrid = TokenKind::hybrid(0).unwrap();
    let result = Position::new().bag(&[hybrid, hybrid]).build();
    assert_eq!(
        result.unwrap_err(),
        PositionError::TooManyTokens {
            kind: hybrid,
            wanted: 2,
            available: 1
        }
    );

    // The bag, the extras and the board count together.
    let result = Position::new()
        .stack(at(0, 0), &[solid(Red); 3])
        .bag(&[solid(Red); 3])
        .extras(&[solid(Red)])
        .build();
    assert!(matches!(
        result,
        Err(PositionError::TooManyTokens { wanted: 7, .. })
    ));
}

#[test]
fn a_stack_above_the_limit_is_an_error() {
    let result = Position::new()
        .stack(
            at(1, 1),
            &[solid(Red), solid(Red), solid(Navy), solid(Navy)],
        )
        .build();
    assert_eq!(
        result.unwrap_err(),
        PositionError::StackTooHigh {
            space: at(1, 1),
            height: 4
        }
    );
}

#[test]
fn a_card_in_two_places_is_an_error() {
    let in_two_hands = Position::new()
        .hand(One, &[card(1)])
        .hand(Two, &[card(1)])
        .build();
    assert_eq!(
        in_two_hands.unwrap_err(),
        PositionError::CardInTwoPlaces(card(1))
    );
    let hand_and_deck = Position::new()
        .hand(One, &[card(4)])
        .deck(&[card(4)])
        .build();
    assert_eq!(
        hand_and_deck.unwrap_err(),
        PositionError::CardInTwoPlaces(card(4))
    );
    let hand_and_scored = Position::new()
        .hand(Two, &[card(9)])
        .scored(Two, &[card(9)])
        .build();
    assert_eq!(
        hand_and_scored.unwrap_err(),
        PositionError::CardInTwoPlaces(card(9))
    );
    let twice_in_one_hand = Position::new().hand(One, &[card(2), card(2)]).build();
    assert_eq!(
        twice_in_one_hand.unwrap_err(),
        PositionError::CardInTwoPlaces(card(2))
    );
}

#[test]
fn tokens_that_are_nowhere_are_an_error() {
    // 36 tokens are on neither the board, nor in this bag, nor in the extras.
    let result = Position::new().bag(&[solid(Red)]).extras(&[]).build();
    assert_eq!(result.unwrap_err(), PositionError::TokensLeftOver(41));
}

#[test]
fn more_coins_than_a_player_starts_with_is_an_error() {
    let result = Position::new().coins(Two, 4).build();
    assert_eq!(
        result.unwrap_err(),
        PositionError::TooManyCoins {
            player: Two,
            coins: 4
        }
    );
}

#[test]
fn only_the_phases_a_test_can_start_in_can_be_built() {
    let held = solid(Red);
    for phase in Phase::ALL {
        let without_held = Position::new().phase(phase).build();
        match phase {
            Phase::TurnStart | Phase::Score | Phase::LastChance => {
                assert!(without_held.is_ok(), "{phase:?}")
            }
            // A pulled token is part of the position, so `Place` needs one.
            Phase::Place => assert_eq!(without_held.unwrap_err(), PositionError::NoHeldToken),
            other => assert_eq!(
                without_held.unwrap_err(),
                PositionError::UnsupportedPhase(other)
            ),
        }
        let with_held = Position::new().phase(phase).held(held).build();
        match phase {
            Phase::Place => assert!(with_held.is_ok()),
            Phase::TurnStart | Phase::Score | Phase::LastChance => {
                assert_eq!(with_held.unwrap_err(), PositionError::HeldTokenOutsidePlace)
            }
            other => assert_eq!(
                with_held.unwrap_err(),
                PositionError::UnsupportedPhase(other)
            ),
        }
    }
}

#[test]
fn a_held_token_is_in_the_players_hand_and_nowhere_else() {
    let hybrid = TokenKind::hybrid(0).unwrap();
    let state = Position::new()
        .phase(Phase::Place)
        .to_move(Two)
        .held(hybrid)
        .stack(at(0, 0), &[solid(Navy)])
        .build()
        .unwrap();
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.to_move(), Two);
    assert_eq!(kinds_of(state.held()), [hybrid]);
    // The only copy of the hybrid is held, so the bag, the board and the extras have none.
    let elsewhere: Vec<TokenKind> = kinds_of(state.bag())
        .into_iter()
        .chain(kinds_of(state.extras()))
        .chain(kinds_on(&state, at(0, 0)))
        .collect();
    assert_eq!(count(&elsewhere, hybrid), 0);
    assert_eq!(state.bag().len(), 42 - 6 - 1 - 1);
    check_all(&state);
}

#[test]
fn a_held_token_counts_against_the_tokens_that_exist() {
    let result = Position::new()
        .phase(Phase::Place)
        .held(solid(Red))
        .stack(at(0, 0), &[solid(Red); 3])
        .stack(at(1, 0), &[solid(Red); 3])
        .build();
    assert_eq!(
        result.unwrap_err(),
        PositionError::TooManyTokens {
            kind: solid(Red),
            wanted: 7,
            available: 6
        }
    );
}

#[test]
fn a_held_token_that_was_the_last_in_the_bag_has_triggered_the_end() {
    // The held token was the last one in the bag, so the end is already triggered.
    let kept = [solid(Yellow)];
    let extras = Color::ALL.map(solid);
    let mut leftover: Vec<TokenKind> = TokenId::all().map(TokenId::kind).collect();
    for kind in kept.iter().chain(&extras) {
        let at = leftover.iter().position(|k| k == kind).unwrap();
        leftover.remove(at);
    }
    let mut position = Position::new()
        .phase(Phase::Place)
        .held(solid(Yellow))
        .bag(&[])
        .extras(&extras);
    for (i, kinds) in leftover.chunks(3).enumerate() {
        position = position.stack(SpaceId::new(i).unwrap(), kinds);
    }
    let state = position.build().unwrap();
    assert!(state.bag().is_empty());
    assert!(state.end_triggered());
}

#[test]
fn a_new_turn_cannot_start_after_the_end_was_triggered() {
    let all: Vec<CardId> = (1..=CARD_COUNT).filter_map(CardId::new).collect();
    let result = Position::new().scored(One, &all).build();
    assert_eq!(result.unwrap_err(), PositionError::NewTurnAfterEnd);
}

#[test]
fn every_built_position_obeys_l1_to_l4() {
    for seed in 0..50 {
        let state = Position::new()
            .stack(at(0, 0), &[solid(Red), solid(Green)])
            .stack(at(1, 0), &[TokenKind::hybrid(2).unwrap()])
            .hand(One, &[card(1 + seed % 40)])
            .scored(Two, &[card(41), card(42)])
            .coins(One, seed % 4)
            .phase(Phase::Score)
            .seed(seed as u64)
            .build()
            .unwrap();
        check_all(&state);
    }
}
