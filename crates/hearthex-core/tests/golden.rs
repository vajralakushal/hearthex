//! The scenarios of `GOLDEN_SCENARIOS.md` that this engine can play so far. Kushal wrote the
//! expected outcomes. Never change them to make a test pass: if the engine disagrees, ask.
//!
//! G-06 Part A is here. G-06 Part B needs the Green ability, and G-01, G-02, G-03 and G-05 need
//! abilities or coins, so they are not written yet.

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

/// G-06 Part A: "Start: (2,-2), (1,-2), (1,-1), (2,-1) are all empty. P1 has pulled a solid Red.
/// Action: P1 places the Red at (2,-2). Expected: placing is legal. Fire is not offered, because
/// no token is adjacent to the Red."
#[test]
fn g06_part_a_a_red_with_no_neighbour_can_be_placed_but_not_fired() {
    let mut state = Position::new()
        .phase(Phase::Place)
        .to_move(Player::One)
        .held(solid(Color::Red))
        .build()
        .expect("G-06 Part A start is a valid position");
    for (q, r) in [(2, -2), (1, -2), (1, -1), (2, -1)] {
        assert!(state.stack(at(q, r)).is_empty(), "({q},{r}) starts empty");
    }
    assert_eq!(state.held().len(), 1);
    assert_eq!(state.held()[0].kind(), solid(Color::Red));

    // Placing is legal.
    assert!(state.legal_actions().contains(&Action::Space(at(2, -2))));
    apply_all(&mut state, &[Action::Space(at(2, -2))]);
    assert_eq!(
        state.stack(at(2, -2)).top().map(|t| t.kind()),
        Some(solid(Color::Red))
    );

    // Fire is not offered: the player may only decline.
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert_eq!(state.legal_actions(), [Action::Done]);
    for color in Color::ALL {
        assert!(!state.legal_actions().contains(&Action::Fire(color)));
    }
}
