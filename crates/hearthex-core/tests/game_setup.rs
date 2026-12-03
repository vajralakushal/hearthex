//! Game setup (`RULES.md` §3): what a fresh game holds, that the same seed gives the same game,
//! and that the shuffles are not stuck.

use hearthex_core::{
    board, components, new_game, CardId, Color, GameState, Phase, Player, SpaceId, Stack, TokenId,
    TokenKind, CARD_COUNT, COLOR_COUNT, SPACE_COUNT, TOKEN_COUNT,
};
use std::collections::BTreeSet;

fn all_spaces() -> impl Iterator<Item = SpaceId> {
    (0..SPACE_COUNT).filter_map(SpaceId::new)
}

fn colors_of(tokens: &[TokenId]) -> Vec<Color> {
    tokens
        .iter()
        .map(|t| {
            let colors = t.kind().colors();
            assert_eq!(colors.len(), 1, "expected a solid token, got {t:?}");
            colors[0]
        })
        .collect()
}

/// The color on each starting space, in `starting_spaces` order.
fn ring_colors(state: &GameState) -> Vec<Color> {
    board()
        .starting_spaces
        .iter()
        .map(|&space| {
            let stack = state.stack(space);
            assert_eq!(stack.len(), 1, "a starting space holds exactly 1 token");
            colors_of(stack.tokens())[0]
        })
        .collect()
}

#[test]
fn the_token_count_matches_the_data_files() {
    let data = components();
    assert_eq!(
        TOKEN_COUNT,
        COLOR_COUNT * data.solids_per_color + data.hybrids.len()
    );
    assert_eq!(TokenId::all().count(), TOKEN_COUNT);
    assert!(TokenId::new(TOKEN_COUNT).is_none());
}

#[test]
fn token_ids_0_to_35_are_solids_by_color_and_36_to_41_are_the_hybrids() {
    for (index, token) in TokenId::all().enumerate() {
        assert_eq!(token.index(), index);
        let expected = if index < 36 {
            TokenKind::solid(Color::ALL[index / 6])
        } else {
            TokenKind::hybrid(index - 36).unwrap()
        };
        assert_eq!(token.kind(), expected, "token {index}");
    }
}

#[test]
fn a_new_game_has_the_setup_of_rules_section_3() {
    for seed in 0..10_000 {
        let state = GameState::new(seed);
        let context = format!("seed {seed}");

        // Step 3: one solid of each color on the 6 starting spaces, nothing elsewhere.
        let mut ring = ring_colors(&state);
        ring.sort();
        assert_eq!(ring, Color::ALL, "{context}: ring colors");
        for space in all_spaces().filter(|s| !board().starting_spaces.contains(s)) {
            assert!(state.stack(space).is_empty(), "{context}: {space:?}");
        }
        assert!(state.stack(board().center).is_empty(), "{context}");

        // Step 4: one more solid of each color set aside.
        let mut extras = colors_of(state.extras());
        extras.sort();
        assert_eq!(extras, Color::ALL, "{context}: extras");

        // Step 5: 24 solids (4 of each color) and the 6 hybrids in the bag.
        assert_eq!(state.bag().len(), 30, "{context}");
        let kinds: Vec<TokenKind> = state.bag().iter().map(|t| t.kind()).collect();
        for color in Color::ALL {
            let count = kinds
                .iter()
                .filter(|&&k| k == TokenKind::solid(color))
                .count();
            assert_eq!(count, 4, "{context}: {color:?} solids in the bag");
        }
        let hybrids: BTreeSet<TokenKind> = kinds
            .iter()
            .copied()
            .filter(|k| k.colors().len() == 2)
            .collect();
        assert_eq!(hybrids.len(), 6, "{context}: distinct hybrids in the bag");
        assert_eq!(kinds.len() - 24, 6, "{context}: hybrids in the bag");

        // Steps 1 and 2: coins and hands.
        for player in Player::ALL {
            assert_eq!(state.hand(player).len(), 2, "{context}");
            assert!(state.scored(player).is_empty(), "{context}");
            assert_eq!(state.coins(player), 3, "{context}");
            assert_eq!(state.coins_spent(player), 0, "{context}");
        }
        assert_eq!(state.deck().len(), 38, "{context}");
        assert!(state.held().is_empty(), "{context}");

        // Step 6 leaves the game ready for the first player's first pull.
        assert_eq!(state.phase(), Phase::TurnStart, "{context}");
        assert_eq!(state.to_move(), state.first_player(), "{context}");
    }
}

#[test]
fn new_game_is_game_state_new() {
    assert_eq!(new_game(11), GameState::new(11));
}

#[test]
fn the_same_seed_gives_the_same_game() {
    for seed in [0, 1, 2, 12345, u64::MAX] {
        assert_eq!(GameState::new(seed), GameState::new(seed), "seed {seed}");
    }
}

#[test]
fn different_seeds_give_different_games() {
    assert_ne!(GameState::new(1), GameState::new(2));
}

// THE PINNED GAME. If this test fails, setup now deals differently for the same seed, so every
// saved replay and every bot trained on the old deals breaks. Do not change the expected values
// to make it pass. Ask Kushal first.
#[test]
fn seed_1_deals_this_exact_game() {
    let state = GameState::new(1);

    assert_eq!(
        ring_colors(&state),
        [
            Color::Green,
            Color::Purple,
            Color::Navy,
            Color::Yellow,
            Color::Sky,
            Color::Red,
        ]
    );
    let numbers = |cards: &[CardId]| cards.iter().map(|c| c.number()).collect::<Vec<_>>();
    assert_eq!(numbers(state.hand(Player::One)), [27, 36]);
    assert_eq!(numbers(state.hand(Player::Two)), [18, 16]);
    assert_eq!(numbers(&state.deck()[..3]), [9, 30, 42]);
    assert_eq!(state.first_player(), Player::Two);
}

#[test]
fn every_color_lands_on_every_starting_space_across_seeds() {
    let mut seen = [[false; COLOR_COUNT]; COLOR_COUNT];
    for seed in 0..10_000 {
        for (slot, color) in ring_colors(&GameState::new(seed)).into_iter().enumerate() {
            seen[slot][color.index()] = true;
        }
    }
    assert_eq!(seen, [[true; COLOR_COUNT]; COLOR_COUNT]);
}

#[test]
fn both_players_go_first_across_seeds() {
    let first_players: BTreeSet<usize> = (0..10_000)
        .map(|seed| GameState::new(seed).first_player().index())
        .collect();
    assert_eq!(first_players, BTreeSet::from([0, 1]));
}

#[test]
fn at_least_100_different_ring_orders_occur() {
    let orders: BTreeSet<Vec<Color>> = (0..10_000)
        .map(|seed| ring_colors(&GameState::new(seed)))
        .collect();
    assert!(orders.len() >= 100, "only {} ring orders", orders.len());
}

#[test]
fn the_deck_and_hands_are_shuffled_across_seeds() {
    let top_cards: BTreeSet<usize> = (0..1_000)
        .map(|seed| GameState::new(seed).deck()[0].number())
        .collect();
    assert!(
        top_cards.len() >= 20,
        "only {} different top cards",
        top_cards.len()
    );
    assert!(top_cards.iter().all(|&n| (1..=CARD_COUNT).contains(&n)));
}

#[test]
fn a_stack_never_holds_more_than_the_maximum_height() {
    let max = components().max_stack_height;
    let mut stack = Stack::new();
    assert!(stack.is_empty());
    assert_eq!(stack.top(), None);
    for (i, token) in TokenId::all().take(max).enumerate() {
        assert!(stack.push(token).is_ok());
        assert_eq!(stack.len(), i + 1);
        assert_eq!(stack.top(), Some(token));
    }
    let extra = TokenId::new(max).unwrap();
    assert!(stack.push(extra).is_err());
    assert_eq!(stack.len(), max, "a refused token is not added");
    let expected: Vec<TokenId> = TokenId::all().take(max).collect();
    assert_eq!(stack.tokens(), expected, "bottom to top, in push order");
}
