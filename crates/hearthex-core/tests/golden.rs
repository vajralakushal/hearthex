//! The scenarios of `GOLDEN_SCENARIOS.md` that this engine can play so far. Kushal wrote the
//! expected outcomes. Never change them to make a test pass: if the engine disagrees, ask.
//!
//! G-01, G-02, G-03, G-05 and G-06 need abilities or coins and are not written yet.

#[path = "common/sketch.rs"]
mod sketch;

use hearthex_core::{
    goal_card, Action, Color, GameState, Phase, Player, Position, SpaceId, Stack, TokenKind,
    SPACE_COUNT,
};
use sketch::{apply_all, at, card, solid};

fn whole_board(state: &GameState) -> Vec<Stack> {
    (0..SPACE_COUNT)
        .map(|i| state.stack(SpaceId::new(i).unwrap()).clone())
        .collect()
}

/// G-04: one hybrid counts as two different colors for two cards.
fn g04_start(top_of_center: [TokenKind; 2]) -> GameState {
    let yellow_red_hybrid = TokenKind::hybrid(0).expect("yellow/red is the first hybrid");
    Position::new()
        .stack(at(-2, 0), &[solid(Color::Yellow)])
        .stack(at(-1, 0), &[yellow_red_hybrid])
        .stack(at(0, 0), &top_of_center)
        .stack(at(-1, -1), &[solid(Color::Red)])
        .stack(at(-1, 1), &[solid(Color::Sky)])
        .hand(Player::One, &[card(2), card(8)])
        .phase(Phase::Score)
        .to_move(Player::One)
        .build()
        .expect("G-04 start is a valid position")
}

#[test]
fn g04_one_hybrid_counts_as_two_different_colors_for_two_cards() {
    // Board: (0,0)=[Green, Navy], so the Navy is on top.
    let mut state = g04_start([solid(Color::Green), solid(Color::Navy)]);
    let board_before = whole_board(&state);

    // P1 may score either card, or stop.
    assert_eq!(
        state.legal_actions(),
        [
            Action::Done,
            Action::ScoreCard(card(2)),
            Action::ScoreCard(card(8))
        ]
    );

    // 1. Card 2 on (-2,0), (-1,0), (0,0): the hybrid counts as Yellow, the Navy on top counts.
    apply_all(&mut state, &[Action::ScoreCard(card(2))]);
    // 2. Card 8 on (-1,-1), (-1,0), (-1,1): the same hybrid counts as Red.
    assert!(state.legal_actions().contains(&Action::ScoreCard(card(8))));
    apply_all(&mut state, &[Action::ScoreCard(card(8))]);

    // Expected: P1's scored pile is cards 2 and 8, worth 4 points. The board is unchanged.
    assert_eq!(state.scored(Player::One), [card(2), card(8)]);
    let card_points: usize = state
        .scored(Player::One)
        .iter()
        .map(|&c| usize::from(goal_card(c).points))
        .sum();
    assert_eq!(card_points, 4);
    assert!(state.hand(Player::One).is_empty());
    assert_eq!(whole_board(&state), board_before);
}

#[test]
fn g04_with_the_navy_covered_card_2_is_not_legal() {
    // "If (0,0) were [Navy, Green] instead, card 2 would not match: the Navy is covered."
    let state = g04_start([solid(Color::Navy), solid(Color::Green)]);
    assert!(!state.legal_actions().contains(&Action::ScoreCard(card(2))));
    // Card 8 does not depend on (0,0), so it is still scorable.
    assert!(state.legal_actions().contains(&Action::ScoreCard(card(8))));
}
