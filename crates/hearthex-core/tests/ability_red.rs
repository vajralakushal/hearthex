//! The Red ability of `RULES.md` §5: when `Fire(Red)` is offered (§5.3), which token it moves,
//! and where it may go (R-18). Every test starts from a hand-made position.
//!
//! Coordinates are written out by hand from the diagram in `README.md`. The six touching hexes
//! of `(q, r)` are `(q+1, r)`, `(q-1, r)`, `(q, r+1)`, `(q, r-1)`, `(q+1, r-1)`, `(q-1, r+1)`, and
//! no test here asks the engine's `neighbours` for them.

#[path = "common/sketch.rs"]
mod sketch;

use hearthex_core::{
    Action, Color, GameState, IllegalAction, Phase, Player, Position, SpaceId, TokenId, TokenKind,
    SPACE_COUNT,
};
use sketch::{apply_all, at, card, solid};
use Color::{Green, Navy, Purple, Red, Sky, Yellow};

const YELLOW_RED: usize = 0;
const YELLOW_SKY: usize = 1;
const RED_GREEN: usize = 2;
const NAVY_PURPLE: usize = 3;
const SKY_NAVY: usize = 4;
const PURPLE_GREEN: usize = 5;

fn hybrid(position: usize) -> TokenKind {
    TokenKind::hybrid(position).expect("there are 6 hybrids")
}

/// Player One holds a pulled `firing` token, places it on `place_at`, and is now in
/// `Phase::AfterPlace`. `others` are the stacks already on the board.
fn after_placing(
    firing: TokenKind,
    place_at: SpaceId,
    others: &[(SpaceId, &[TokenKind])],
) -> GameState {
    let mut position = Position::new().phase(Phase::Place).held(firing);
    for &(space, kinds) in others {
        position = position.stack(space, kinds);
    }
    let mut state = position.build().expect("a valid position");
    apply_all(&mut state, &[Action::Space(place_at)]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    state
}

/// The same, then `Fire(Red)`: now in `Phase::RedSource`.
fn red_fired(place_at: SpaceId, others: &[(SpaceId, &[TokenKind])]) -> GameState {
    let mut state = after_placing(solid(Red), place_at, others);
    apply_all(&mut state, &[Action::Fire(Red)]);
    assert_eq!(state.phase(), Phase::RedSource);
    state
}

/// The same, then a source chosen: now in `Phase::RedDestination`.
fn source_chosen(
    place_at: SpaceId,
    source: SpaceId,
    others: &[(SpaceId, &[TokenKind])],
) -> GameState {
    let mut state = red_fired(place_at, others);
    apply_all(&mut state, &[Action::Space(source)]);
    assert_eq!(state.phase(), Phase::RedDestination);
    state
}

fn spaces(list: &[SpaceId]) -> Vec<Action> {
    let mut actions: Vec<Action> = list.iter().map(|&s| Action::Space(s)).collect();
    actions.sort_by_key(|a| a.index());
    actions
}

fn board_of(state: &GameState) -> Vec<Vec<TokenId>> {
    (0..SPACE_COUNT)
        .map(|i| state.stack(SpaceId::new(i).unwrap()).tokens().to_vec())
        .collect()
}

fn assert_rejected_and_unchanged(state: &GameState, action: Action) {
    let mut copy = state.clone();
    assert_eq!(copy.apply(action), Err(IllegalAction), "{action:?}");
    assert_eq!(&copy, state, "{action:?} changed the state");
}

fn fire_actions(state: &GameState) -> Vec<Action> {
    state
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::Fire(_)))
        .collect()
}

// ---- When Fire is offered (§5.3, R-20) ----------------------------------------------------

#[test]
fn a_solid_red_with_an_adjacent_token_offers_fire_red_or_done() {
    // (1,0) touches (0,0).
    let state = after_placing(solid(Red), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Red)]);
}

#[test]
fn the_yellow_red_hybrid_offers_only_fire_red() {
    let state = after_placing(hybrid(YELLOW_RED), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(fire_actions(&state), [Action::Fire(Red)]);
    assert_rejected_and_unchanged(&state, Action::Fire(Yellow));
}

#[test]
fn the_red_green_hybrid_offers_only_fire_red() {
    let state = after_placing(hybrid(RED_GREEN), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(fire_actions(&state), [Action::Fire(Red)]);
    assert_rejected_and_unchanged(&state, Action::Fire(Green));
}

#[test]
fn no_color_but_red_is_offered_for_a_red_token() {
    let state = after_placing(solid(Red), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    for color in [Yellow, Sky, Navy, Purple, Green] {
        assert_rejected_and_unchanged(&state, Action::Fire(color));
    }
}

#[test]
fn a_token_without_red_offers_no_fire_even_with_neighbours() {
    let without_red = [
        solid(Yellow),
        solid(Sky),
        solid(Navy),
        solid(Purple),
        solid(Green),
        hybrid(YELLOW_SKY),
        hybrid(NAVY_PURPLE),
        hybrid(SKY_NAVY),
        hybrid(PURPLE_GREEN),
    ];
    for kind in without_red {
        let state = after_placing(kind, at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
        assert_eq!(state.legal_actions(), [Action::Done], "{kind:?}");
    }
}

#[test]
fn a_red_with_no_adjacent_token_offers_no_fire() {
    // The Red is on (0,0). Tokens on (2,-2), (-2,0), (1,1), (2,0) and (0,2) are all two steps
    // or more away, so none of them touches it.
    let far = [
        (at(2, -2), &[solid(Navy)][..]),
        (at(-2, 0), &[solid(Navy)][..]),
        (at(1, 1), &[solid(Navy)][..]),
        (at(2, 0), &[solid(Navy)][..]),
        (at(0, 2), &[solid(Navy)][..]),
    ];
    let state = after_placing(solid(Red), at(0, 0), &far);
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::Fire(Red));
}

#[test]
fn a_covered_token_beside_the_red_is_still_an_adjacent_top_token() {
    // The stack at (1,0) has two tokens. Its top token is adjacent to the Red.
    let state = after_placing(
        solid(Red),
        at(0, 0),
        &[(at(1, 0), &[solid(Navy), solid(Green)])],
    );
    assert!(state.legal_actions().contains(&Action::Fire(Red)));
}

#[test]
fn fire_red_is_rejected_when_nothing_has_just_been_placed() {
    let at_start = Position::new().build().unwrap();
    assert_rejected_and_unchanged(&at_start, Action::Fire(Red));

    let placing = Position::new()
        .phase(Phase::Place)
        .held(solid(Red))
        .stack(at(1, 0), &[solid(Navy)])
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&placing, Action::Fire(Red));

    let scoring = Position::new()
        .phase(Phase::Score)
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Navy)])
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&scoring, Action::Fire(Red));
}

// ---- Firing ------------------------------------------------------------------------------

#[test]
fn firing_marks_the_token_and_asks_for_a_source() {
    let mut state = after_placing(solid(Red), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    let red = state.stack(at(0, 0)).top().unwrap();
    assert_eq!(state.firing(), Some(red));
    assert!(state.fired_this_turn().is_empty(), "nothing is fired yet");

    apply_all(&mut state, &[Action::Fire(Red)]);
    assert_eq!(state.phase(), Phase::RedSource);
    assert_eq!(state.to_move(), Player::One);
    assert_eq!(state.fired_this_turn(), [red]);
    assert_eq!(state.firing(), Some(red));
    assert_eq!(state.source(), None);
}

#[test]
fn done_after_placing_skips_firing() {
    let mut state = after_placing(solid(Red), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    let board = board_of(&state);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(board_of(&state), board);
    assert!(state.fired_this_turn().is_empty());
    assert_eq!(state.firing(), None);
}

#[test]
fn done_is_not_legal_in_the_source_or_destination_phase() {
    let source = red_fired(at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert!(!source.legal_actions().contains(&Action::Done));
    assert_rejected_and_unchanged(&source, Action::Done);

    let destination = source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert!(!destination.legal_actions().contains(&Action::Done));
    assert_rejected_and_unchanged(&destination, Action::Done);
}

#[test]
fn only_a_space_is_legal_in_the_source_and_destination_phases() {
    let others = [(at(1, 0), &[solid(Navy)][..])];
    for state in [
        red_fired(at(0, 0), &others),
        source_chosen(at(0, 0), at(1, 0), &others),
    ] {
        assert!(
            state
                .legal_actions()
                .iter()
                .all(|a| matches!(a, Action::Space(_))),
            "{:?}",
            state.phase()
        );
        assert_rejected_and_unchanged(&state, Action::Pull);
        assert_rejected_and_unchanged(&state, Action::Fire(Red));
    }
}

// ---- The source (§5, L7) -----------------------------------------------------------------

#[test]
fn the_sources_are_exactly_the_occupied_spaces_touching_the_red() {
    // Red on (1,0), which touches (2,0) (2,-1) (1,-1) (0,0) (0,1) (1,1).
    // Occupied and touching: (2,0) (1,-1) (0,1) (0,0).
    // Empty but touching: (2,-1) (1,1).
    // Occupied but not touching: (-1,0) (0,-1) (2,-2) (-1,1).
    let others = [
        (at(2, 0), &[solid(Navy)][..]),
        (at(1, -1), &[solid(Green)][..]),
        (at(0, 1), &[solid(Sky), solid(Yellow)][..]),
        (at(0, 0), &[solid(Purple)][..]),
        (at(-1, 0), &[solid(Navy)][..]),
        (at(0, -1), &[solid(Navy)][..]),
        (at(2, -2), &[solid(Navy)][..]),
        (at(-1, 1), &[solid(Navy)][..]),
    ];
    let state = red_fired(at(1, 0), &others);
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(2, 0), at(1, -1), at(0, 1), at(0, 0)])
    );
}

#[test]
fn the_red_itself_is_never_a_source() {
    let state = red_fired(at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(state.legal_actions(), spaces(&[at(1, 0)]));
}

#[test]
fn a_centre_red_has_six_possible_sources() {
    let ring = [
        (at(1, 0), &[solid(Navy)][..]),
        (at(1, -1), &[solid(Navy)][..]),
        (at(0, -1), &[solid(Navy)][..]),
        (at(-1, 0), &[solid(Navy)][..]),
        (at(-1, 1), &[solid(Navy)][..]),
        (at(0, 1), &[solid(Navy)][..]),
        // Outside the ring: never a source.
        (at(2, 0), &[solid(Green)][..]),
    ];
    let state = red_fired(at(0, 0), &ring);
    assert_eq!(
        state.legal_actions(),
        spaces(&[
            at(1, 0),
            at(1, -1),
            at(0, -1),
            at(-1, 0),
            at(-1, 1),
            at(0, 1)
        ])
    );
}

#[test]
fn a_corner_red_has_only_three_places_to_look() {
    // (2,-2) touches (1,-2) (1,-1) (2,-1) and nothing else on the board.
    let others = [
        (at(1, -2), &[solid(Navy)][..]),
        (at(1, -1), &[solid(Navy)][..]),
        (at(2, -1), &[solid(Navy)][..]),
        (at(0, -1), &[solid(Navy)][..]),
        (at(2, 0), &[solid(Navy)][..]),
    ];
    let state = red_fired(at(2, -2), &others);
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(1, -2), at(1, -1), at(2, -1)])
    );
}

#[test]
fn a_source_that_is_empty_or_far_away_is_rejected() {
    let state = red_fired(
        at(0, 0),
        &[(at(1, 0), &[solid(Navy)]), (at(-2, 0), &[solid(Navy)])],
    );
    assert_rejected_and_unchanged(&state, Action::Space(at(-1, 0)));
    assert_rejected_and_unchanged(&state, Action::Space(at(-2, 0)));
    assert_rejected_and_unchanged(&state, Action::Space(at(0, 0)));
}

#[test]
fn choosing_a_source_remembers_it_and_moves_nothing() {
    let mut state = red_fired(at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    let board = board_of(&state);
    apply_all(&mut state, &[Action::Space(at(1, 0))]);
    assert_eq!(state.phase(), Phase::RedDestination);
    assert_eq!(state.source(), Some(at(1, 0)));
    assert_eq!(board_of(&state), board);
}

// ---- The destination (R-18, L5) -----------------------------------------------------------

#[test]
fn the_destinations_are_every_space_but_the_source_and_full_stacks() {
    // Red on (0,0), source (1,0), a full stack on (-1,0), a stack of 2 on (0,1).
    let others = [
        (at(1, 0), &[solid(Navy)][..]),
        (at(-1, 0), &[solid(Green), solid(Green), solid(Green)][..]),
        (at(0, 1), &[solid(Sky), solid(Sky)][..]),
    ];
    let state = source_chosen(at(0, 0), at(1, 0), &others);

    let excluded = [at(1, 0), at(-1, 0)];
    let expected: Vec<Action> = (0..SPACE_COUNT)
        .map(|i| SpaceId::new(i).unwrap())
        .filter(|s| !excluded.contains(s))
        .map(Action::Space)
        .collect();
    assert_eq!(expected.len(), 17);
    assert_eq!(state.legal_actions(), expected);
    assert_rejected_and_unchanged(&state, Action::Space(at(1, 0)));
    assert_rejected_and_unchanged(&state, Action::Space(at(-1, 0)));
}

#[test]
fn the_destination_may_be_the_red_itself() {
    let state = source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert!(state.legal_actions().contains(&Action::Space(at(0, 0))));
}

#[test]
fn a_red_in_a_full_stack_cannot_be_covered() {
    let others = [
        (at(0, 0), &[solid(Navy), solid(Green)][..]),
        (at(1, 0), &[solid(Navy)][..]),
    ];
    // The Red lands on top of two tokens, so (0,0) now holds 3.
    let state = source_chosen(at(0, 0), at(1, 0), &others);
    assert_eq!(state.stack(at(0, 0)).len(), 3);
    assert!(!state.legal_actions().contains(&Action::Space(at(0, 0))));
    assert_eq!(state.legal_actions().len(), 17);
}

#[test]
fn a_destination_next_to_nothing_in_particular_is_allowed() {
    // Red moves a token anywhere on the board, not one step (R-18): (2,-2) is far from (1,0).
    let state = source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert!(state.legal_actions().contains(&Action::Space(at(-2, 2))));
}

// ---- The move (L6) -----------------------------------------------------------------------

#[test]
fn only_the_top_token_of_the_source_moves() {
    let mut state = source_chosen(
        at(0, 0),
        at(1, 0),
        &[(at(1, 0), &[solid(Green), solid(Navy)])],
    );
    let navy = state.stack(at(1, 0)).top().unwrap();
    let green = state.stack(at(1, 0)).tokens()[0];
    apply_all(&mut state, &[Action::Space(at(-1, 1))]);

    assert_eq!(state.stack(at(-1, 1)).tokens(), [navy]);
    assert_eq!(state.stack(at(1, 0)).tokens(), [green]);
    assert_eq!(
        state.stack(at(1, 0)).top(),
        Some(green),
        "it is the top now"
    );
}

#[test]
fn the_moved_token_lands_on_top_of_the_destination() {
    let mut state = source_chosen(
        at(0, 0),
        at(1, 0),
        &[
            (at(1, 0), &[solid(Navy)]),
            (at(-1, 1), &[solid(Green), solid(Sky)]),
        ],
    );
    let navy = state.stack(at(1, 0)).top().unwrap();
    let below = state.stack(at(-1, 1)).tokens().to_vec();
    apply_all(&mut state, &[Action::Space(at(-1, 1))]);

    let mut expected = below;
    expected.push(navy);
    assert_eq!(state.stack(at(-1, 1)).tokens(), expected);
    assert!(state.stack(at(1, 0)).is_empty());
}

#[test]
fn a_move_changes_nothing_else_on_the_board() {
    let mut state = source_chosen(
        at(0, 0),
        at(1, 0),
        &[
            (at(1, 0), &[solid(Navy)]),
            (at(0, 1), &[solid(Green), solid(Sky)]),
            (at(-2, 2), &[solid(Purple)]),
        ],
    );
    let before = board_of(&state);
    apply_all(&mut state, &[Action::Space(at(2, -2))]);
    let after = board_of(&state);
    for index in 0..SPACE_COUNT {
        let moved = index == at(1, 0).index() || index == at(2, -2).index();
        assert_eq!(before[index] == after[index], !moved, "space {index}");
    }
}

#[test]
fn the_move_leaves_the_source_phase_data_behind() {
    let mut state = source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Navy)])]);
    apply_all(&mut state, &[Action::Space(at(-1, 1))]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.source(), None);
    assert_eq!(state.firing(), None);
    assert_eq!(
        state.to_move(),
        Player::One,
        "scoring is part of the same turn"
    );
}

#[test]
fn moving_a_token_does_not_fire_it() {
    // The Red-Green hybrid sits at (1,0). Moving it is not firing it.
    let mut state = source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[hybrid(RED_GREEN)])]);
    let red = state.firing().unwrap();
    apply_all(&mut state, &[Action::Space(at(-1, 1))]);
    assert_eq!(state.fired_this_turn(), [red]);
}

// ---- Covering the firing token (R-18) -----------------------------------------------------

#[test]
fn moving_onto_the_red_covers_it_but_it_still_counts_as_fired() {
    let mut state = source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Navy)])]);
    let red = state.stack(at(0, 0)).top().unwrap();
    let navy = state.stack(at(1, 0)).top().unwrap();
    apply_all(&mut state, &[Action::Space(at(0, 0))]);

    assert_eq!(state.stack(at(0, 0)).tokens(), [red, navy]);
    assert_eq!(
        state.stack(at(0, 0)).top(),
        Some(navy),
        "the Red is covered"
    );
    assert_eq!(
        state.fired_this_turn(),
        [red],
        "the Red is fired, the Navy is not"
    );
    assert!(state.stack(at(1, 0)).is_empty());
    assert_eq!(state.phase(), Phase::Score);
}

// ---- Scoring after the move (§4.2) --------------------------------------------------------

/// Card 1 is red, red, green in a line. The Red is placed on (-1,0), with a Red on (0,0).
fn card_1_after_move() -> GameState {
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Red))
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(-1, 1), &[solid(Green)])
        .hand(Player::One, &[card(1)])
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Space(at(-1, 0))]);
    state
}

#[test]
fn a_card_whose_pattern_only_exists_after_the_move_can_be_scored() {
    // The Green on (-1,1) touches the Red on (-1,0). Moving it to (1,0) makes the line
    // (-1,0) (0,0) (1,0) = Red, Red, Green.
    let mut skipped = card_1_after_move();
    apply_all(&mut skipped, &[Action::Done]);
    assert_eq!(skipped.legal_actions(), [Action::Done], "no pattern yet");

    let mut state = card_1_after_move();
    apply_all(
        &mut state,
        &[
            Action::Fire(Red),
            Action::Space(at(-1, 1)),
            Action::Space(at(1, 0)),
        ],
    );
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(
        state.legal_actions(),
        [Action::Done, Action::ScoreCard(card(1))]
    );
    apply_all(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.scored(Player::One), [card(1)]);
}

#[test]
fn a_card_whose_pattern_the_move_destroyed_cannot_be_scored() {
    // Red (-1,0), Red (0,0), Green (1,0) is card 1. The Red on (0,0) touches the placed Red,
    // and moving it away breaks the line.
    let start = || {
        let mut state = Position::new()
            .phase(Phase::Place)
            .held(solid(Red))
            .stack(at(0, 0), &[solid(Red)])
            .stack(at(1, 0), &[solid(Green)])
            .hand(Player::One, &[card(1)])
            .build()
            .unwrap();
        apply_all(&mut state, &[Action::Space(at(-1, 0))]);
        state
    };

    let mut skipped = start();
    apply_all(&mut skipped, &[Action::Done]);
    assert_eq!(
        skipped.legal_actions(),
        [Action::Done, Action::ScoreCard(card(1))],
        "the pattern is there before the move"
    );

    let mut state = start();
    apply_all(
        &mut state,
        &[
            Action::Fire(Red),
            Action::Space(at(0, 0)),
            Action::Space(at(2, 0)),
        ],
    );
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::ScoreCard(card(1)));
}

// ---- The end of the turn -----------------------------------------------------------------

#[test]
fn the_fired_list_is_empty_when_the_next_turn_starts() {
    let mut state = source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Navy)])]);
    apply_all(&mut state, &[Action::Space(at(0, 0))]);
    assert_eq!(state.fired_this_turn().len(), 1);

    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.to_move(), Player::Two);
    assert!(state.fired_this_turn().is_empty());
    assert_eq!(state.firing(), None);
    assert_eq!(state.source(), None);
}
