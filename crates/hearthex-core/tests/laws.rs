//! Conservation laws L1 to L4 on every freshly set-up game, and proof that each checker can fail.

mod common;

use common::laws::{
    assert_coins, assert_color_counts, assert_each_card_once, assert_each_token_once, check_all,
    tokens_in_play,
};
use hearthex_core::{CardId, Color, GameState, TokenId, TokenKind};

#[test]
fn laws_l1_to_l4_hold_after_setup_for_10_000_seeds() {
    for seed in 0..10_000 {
        check_all(&GameState::new(seed));
    }
}

/// The kind of each of the 42 tokens, as a correct game holds them.
fn every_kind() -> Vec<TokenKind> {
    TokenId::all().map(|t| t.kind()).collect()
}

// Each checker is shown failing on data that breaks its law. These are the messages to expect.

#[test]
#[should_panic(expected = "L1: token 7 is in 2 places, not 1")]
fn l1_fails_when_a_token_is_in_two_places() {
    let mut tokens: Vec<TokenId> = TokenId::all().collect();
    tokens[41] = TokenId::new(7).unwrap(); // token 7 now appears twice, and token 41 is gone
    assert_each_token_once(&tokens);
}

#[test]
#[should_panic(expected = "L1: wrong number of tokens in play")]
fn l1_fails_when_a_token_is_lost() {
    let mut tokens = tokens_in_play(&GameState::new(0));
    tokens.pop();
    assert_each_token_once(&tokens);
}

#[test]
#[should_panic(expected = "L2: 7 solids of Yellow, not 6")]
fn l2_fails_when_a_color_has_7_solids() {
    let mut kinds = every_kind();
    let green = kinds
        .iter()
        .position(|&k| k == TokenKind::solid(Color::Green))
        .unwrap();
    kinds[green] = TokenKind::solid(Color::Yellow);
    assert_color_counts(&kinds);
}

#[test]
#[should_panic(expected = "L2: the hybrids are not the 6 pairings")]
fn l2_fails_when_a_hybrid_pairing_is_repeated() {
    let mut kinds = every_kind();
    let first_hybrid = kinds.iter().position(|k| k.colors().len() == 2).unwrap();
    let second_hybrid = kinds.iter().rposition(|k| k.colors().len() == 2).unwrap();
    kinds[second_hybrid] = kinds[first_hybrid];
    assert_color_counts(&kinds);
}

#[test]
#[should_panic(expected = "L3: card 5 is in 2 places, not 1")]
fn l3_fails_when_a_card_is_in_two_places() {
    let mut cards: Vec<CardId> = (1..=42).filter_map(CardId::new).collect();
    cards[41] = CardId::new(5).unwrap(); // card 5 now appears twice, and card 42 is gone
    assert_each_card_once(&cards);
}

#[test]
#[should_panic(expected = "L3: wrong number of cards in play")]
fn l3_fails_when_a_card_is_lost() {
    let mut cards: Vec<CardId> = (1..=42).filter_map(CardId::new).collect();
    cards.pop();
    assert_each_card_once(&cards);
}

#[test]
#[should_panic(expected = "L4: 7 coins exist, not 6")]
fn l4_fails_when_a_coin_appears() {
    assert_coins(&[3, 4], &[0, 0]);
}

#[test]
#[should_panic(expected = "L4: 5 coins exist, not 6")]
fn l4_fails_when_a_spent_coin_is_not_counted() {
    assert_coins(&[3, 2], &[0, 0]);
}

#[test]
fn the_coin_checker_accepts_spent_coins() {
    assert_coins(&[2, 3], &[1, 0]);
}
