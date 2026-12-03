//! Checkers for the conservation laws L1 to L4 (`LAWS.md`).
//!
//! They read a [`GameState`] through its public accessors only, so later tests can call
//! [`check_all`] after every action of a random game. Each law has two layers. The `check_l*`
//! function gathers the facts from the state. The `assert_*` function judges plain data, so a
//! test can hand it a deliberately broken list and watch it fail.

use hearthex_core::{
    components, CardId, Color, GameState, Player, SpaceId, TokenId, TokenKind, CARD_COUNT,
    COLOR_COUNT, HYBRID_COUNT, SPACE_COUNT,
};

/// Run L1 to L4.
pub fn check_all(state: &GameState) {
    check_l1_tokens(state);
    check_l2_colors(state);
    check_l3_cards(state);
    check_l4_coins(state);
}

/// Every token in the game, gathered from every place a token can be: the board, the bag, the
/// extras, and the tokens held mid-ability.
pub fn tokens_in_play(state: &GameState) -> Vec<TokenId> {
    let mut found = Vec::new();
    for index in 0..SPACE_COUNT {
        let space = SpaceId::new(index).unwrap();
        found.extend_from_slice(state.stack(space).tokens());
    }
    found.extend_from_slice(state.bag());
    found.extend_from_slice(state.extras());
    found.extend_from_slice(state.held());
    found
}

/// Every goal card in the game: the deck, both hands and both scored piles.
pub fn cards_in_play(state: &GameState) -> Vec<CardId> {
    let mut found = state.deck().to_vec();
    for player in Player::ALL {
        found.extend_from_slice(state.hand(player));
        found.extend_from_slice(state.scored(player));
    }
    found
}

/// L1: board + bag + extras + held = 42 tokens, each id exactly once.
pub fn check_l1_tokens(state: &GameState) {
    assert_each_token_once(&tokens_in_play(state));
}

pub fn assert_each_token_once(tokens: &[TokenId]) {
    let expected = COLOR_COUNT * components().solids_per_color + components().hybrids.len();
    assert_eq!(tokens.len(), expected, "L1: wrong number of tokens in play");
    let mut times_seen = vec![0; expected];
    for token in tokens {
        times_seen[token.index()] += 1;
    }
    for (id, &times) in times_seen.iter().enumerate() {
        assert_eq!(times, 1, "L1: token {id} is in {times} places, not 1");
    }
}

/// L2: 6 solids of each color, and the 6 hybrids are the 6 pairings of `RULES.md` §2.
pub fn check_l2_colors(state: &GameState) {
    let kinds: Vec<TokenKind> = tokens_in_play(state).iter().map(|t| t.kind()).collect();
    assert_color_counts(&kinds);
}

/// `RULES.md` §2: yellow/red, yellow/sky, red/green, navy/purple, sky/navy, purple/green.
/// Written out here, not read from the data file, so the check does not trust what it checks.
const HYBRID_PAIRINGS: [[Color; 2]; HYBRID_COUNT] = [
    [Color::Yellow, Color::Red],
    [Color::Yellow, Color::Sky],
    [Color::Red, Color::Green],
    [Color::Navy, Color::Purple],
    [Color::Sky, Color::Navy],
    [Color::Purple, Color::Green],
];

pub fn assert_color_counts(kinds: &[TokenKind]) {
    for color in Color::ALL {
        let count = kinds
            .iter()
            .filter(|&&k| k == TokenKind::solid(color))
            .count();
        assert_eq!(count, 6, "L2: {} solids of {color:?}, not 6", count);
    }
    let mut pairings: Vec<[Color; 2]> = kinds
        .iter()
        .filter(|k| k.colors().len() == 2)
        .map(|k| [k.colors()[0], k.colors()[1]])
        .collect();
    let mut expected = HYBRID_PAIRINGS.to_vec();
    pairings.sort();
    expected.sort();
    assert_eq!(pairings, expected, "L2: the hybrids are not the 6 pairings");
}

/// L3: deck + both hands + both scored piles = 42 cards, each id exactly once.
pub fn check_l3_cards(state: &GameState) {
    assert_each_card_once(&cards_in_play(state));
}

pub fn assert_each_card_once(cards: &[CardId]) {
    assert_eq!(cards.len(), CARD_COUNT, "L3: wrong number of cards in play");
    let mut times_seen = [0; CARD_COUNT + 1];
    for card in cards {
        times_seen[card.number()] += 1;
    }
    for (number, &times) in times_seen.iter().enumerate().skip(1) {
        assert_eq!(times, 1, "L3: card {number} is in {times} places, not 1");
    }
}

/// L4: coins held by both players + coins spent = 6.
pub fn check_l4_coins(state: &GameState) {
    let held = Player::ALL.map(|p| state.coins(p));
    let spent = Player::ALL.map(|p| state.coins_spent(p));
    assert_coins(&held, &spent);
}

pub fn assert_coins(held: &[usize], spent: &[usize]) {
    let total: usize = held.iter().chain(spent).sum();
    let expected = Player::ALL.len() * components().coins_per_player;
    assert_eq!(total, expected, "L4: {total} coins exist, not {expected}");
}
