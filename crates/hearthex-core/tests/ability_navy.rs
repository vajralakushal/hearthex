//! The Navy ability of `RULES.md` §5: when `Fire(Navy)` is offered (§5.3), which tokens it moves,
//! and where they may go (R-17). Every test starts from a hand-made position.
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

const NAVY_PURPLE: usize = 3;
const SKY_NAVY: usize = 4;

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

/// The same with a solid Navy, then `Fire(Navy)`: now in `Phase::NavyFirstSource`.
fn navy_fired(place_at: SpaceId, others: &[(SpaceId, &[TokenKind])]) -> GameState {
    let mut state = after_placing(solid(Navy), place_at, others);
    apply_all(&mut state, &[Action::Fire(Navy)]);
    assert_eq!(state.phase(), Phase::NavyFirstSource);
    state
}

/// The same, then the first source chosen: now in `Phase::NavyFirstDestination`.
fn first_source_chosen(
    place_at: SpaceId,
    source: SpaceId,
    others: &[(SpaceId, &[TokenKind])],
) -> GameState {
    let mut state = navy_fired(place_at, others);
    apply_all(&mut state, &[Action::Space(source)]);
    assert_eq!(state.phase(), Phase::NavyFirstDestination);
    state
}

/// The same, then the first token moved: now in `Phase::NavySecondSource`.
fn first_moved(
    place_at: SpaceId,
    source: SpaceId,
    destination: SpaceId,
    others: &[(SpaceId, &[TokenKind])],
) -> GameState {
    let mut state = first_source_chosen(place_at, source, others);
    apply_all(&mut state, &[Action::Space(destination)]);
    assert_eq!(state.phase(), Phase::NavySecondSource);
    state
}

fn spaces(list: &[SpaceId]) -> Vec<Action> {
    let mut actions: Vec<Action> = list.iter().map(|&s| Action::Space(s)).collect();
    actions.sort_by_key(|a| a.index());
    actions
}

/// The spaces, then `Done`, which is numbered after every space.
fn spaces_and_done(list: &[SpaceId]) -> Vec<Action> {
    let mut actions = spaces(list);
    actions.push(Action::Done);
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

/// A Navy on a full stack in the corner `(2,-2)`, and every space that could take a token from
/// the three spaces touching it, full too. Nothing at all can move. The Navy is not yet placed:
/// `(2,-2)` holds two tokens, and the Navy goes on top of them.
///
/// The three neighbours `(1,-2)`, `(1,-1)`, `(2,-1)` have these neighbours between them:
/// `(0,-2)`, `(0,-1)`, `(0,0)`, `(1,0)`, `(2,0)`, and the Navy's own `(2,-2)`.
fn boxed_in_corner() -> Vec<(SpaceId, Vec<TokenKind>)> {
    let mut stacks = vec![(at(2, -2), vec![solid(Sky), solid(Yellow)])];
    let full_spaces = [
        at(1, -2),
        at(1, -1),
        at(2, -1),
        at(0, -2),
        at(0, -1),
        at(0, 0),
        at(1, 0),
        at(2, 0),
    ];
    // There are only 6 tokens of each color, so the fillers cycle through all six.
    for (i, &space) in full_spaces.iter().enumerate() {
        let colors = (0..3).map(|k| Color::ALL[(3 * i + k) % 6]);
        stacks.push((space, colors.map(solid).collect()));
    }
    stacks
}

fn as_others(stacks: &[(SpaceId, Vec<TokenKind>)]) -> Vec<(SpaceId, &[TokenKind])> {
    stacks.iter().map(|(s, k)| (*s, k.as_slice())).collect()
}

// ---- When Fire is offered (§5.3, R-20) ----------------------------------------------------

#[test]
fn a_navy_beside_a_token_that_can_move_offers_fire_navy_or_done() {
    // (1,0) touches (0,0), and has plenty of room around it.
    let state = after_placing(solid(Navy), at(0, 0), &[(at(1, 0), &[solid(Green)])]);
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Navy)]);
}

#[test]
fn a_navy_with_no_adjacent_token_offers_no_fire() {
    // Tokens on (2,-2), (-2,0), (1,1), (2,0) and (0,2) are all two steps or more from (0,0).
    let far = [
        (at(2, -2), &[solid(Green)][..]),
        (at(-2, 0), &[solid(Green)][..]),
        (at(1, 1), &[solid(Green)][..]),
        (at(2, 0), &[solid(Green)][..]),
        (at(0, 2), &[solid(Green)][..]),
    ];
    let state = after_placing(solid(Navy), at(0, 0), &far);
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::Fire(Navy));
}

#[test]
fn a_navy_whose_only_adjacent_tokens_are_boxed_in_offers_no_fire() {
    // Every token touching the Navy has only full stacks around it, so none can move, and the
    // Navy's own stack is full too. Fire is not offered, however many tokens are adjacent.
    let stacks = boxed_in_corner();
    let state = after_placing(solid(Navy), at(2, -2), &as_others(&stacks));
    assert_eq!(state.stack(at(2, -2)).len(), 3);
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::Fire(Navy));
}

#[test]
fn one_token_that_can_still_move_is_enough_to_offer_fire() {
    // The same boxed-in corner, but the stack on (0,0) holds two tokens, so (0,0) has room. The
    // only token that can use it is the one on (1,-1), which touches (0,0) and the Navy.
    let mut stacks = boxed_in_corner();
    for (space, kinds) in &mut stacks {
        if *space == at(0, 0) {
            kinds.pop();
        }
    }
    let state = after_placing(solid(Navy), at(2, -2), &as_others(&stacks));
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Navy)]);
}

#[test]
fn the_two_hybrids_with_navy_offer_fire_navy() {
    for kind in [hybrid(NAVY_PURPLE), hybrid(SKY_NAVY)] {
        let state = after_placing(kind, at(0, 0), &[(at(1, 0), &[solid(Green)])]);
        assert!(
            fire_actions(&state).contains(&Action::Fire(Navy)),
            "{kind:?}"
        );
    }
}

#[test]
fn a_token_without_navy_never_offers_fire_navy() {
    let without_navy = [
        solid(Yellow),
        solid(Sky),
        solid(Red),
        solid(Purple),
        solid(Green),
    ];
    for kind in without_navy {
        let state = after_placing(kind, at(0, 0), &[(at(1, 0), &[solid(Green)])]);
        assert_rejected_and_unchanged(&state, Action::Fire(Navy));
    }
}

#[test]
fn fire_navy_is_rejected_when_nothing_has_just_been_placed() {
    let at_start = Position::new().build().unwrap();
    assert_rejected_and_unchanged(&at_start, Action::Fire(Navy));

    let scoring = Position::new()
        .phase(Phase::Score)
        .stack(at(0, 0), &[solid(Navy)])
        .stack(at(1, 0), &[solid(Green)])
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&scoring, Action::Fire(Navy));
}

// ---- Firing ------------------------------------------------------------------------------

#[test]
fn firing_marks_the_token_and_asks_for_the_first_source() {
    let mut state = after_placing(solid(Navy), at(0, 0), &[(at(1, 0), &[solid(Green)])]);
    let navy = state.stack(at(0, 0)).top().unwrap();
    assert!(state.fired_this_turn().is_empty(), "nothing is fired yet");

    apply_all(&mut state, &[Action::Fire(Navy)]);
    assert_eq!(state.phase(), Phase::NavyFirstSource);
    assert_eq!(state.to_move(), Player::One);
    assert_eq!(state.fired_this_turn(), [navy]);
    assert_eq!(state.firing(), Some(navy));
    assert_eq!(state.source(), None);
}

#[test]
fn a_navy_purple_hybrid_fires_as_a_navy() {
    let mut state = after_placing(
        hybrid(NAVY_PURPLE),
        at(0, 0),
        &[(at(1, 0), &[solid(Green)])],
    );
    apply_all(&mut state, &[Action::Fire(Navy)]);
    assert_eq!(state.phase(), Phase::NavyFirstSource);
    assert_eq!(state.legal_actions(), spaces(&[at(1, 0)]));
}

#[test]
fn only_a_space_is_legal_in_the_first_source_and_destination_phases() {
    let others = [(at(1, 0), &[solid(Green)][..])];
    for state in [
        navy_fired(at(0, 0), &others),
        first_source_chosen(at(0, 0), at(1, 0), &others),
        first_moved(at(0, 0), at(1, 0), at(1, 1), &[(at(1, 0), &[solid(Green)])]),
    ] {
        assert!(
            state
                .legal_actions()
                .iter()
                .all(|a| matches!(a, Action::Space(_) | Action::Done)),
            "{:?}",
            state.phase()
        );
        assert_rejected_and_unchanged(&state, Action::Pull);
        assert_rejected_and_unchanged(&state, Action::Fire(Navy));
    }
}

#[test]
fn done_is_not_legal_in_the_first_source_or_either_destination_phase() {
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Green)][..]),
    ];
    let first_source = navy_fired(at(0, 0), &others);
    assert_rejected_and_unchanged(&first_source, Action::Done);
    assert!(!first_source.legal_actions().contains(&Action::Done));

    let first_destination = first_source_chosen(at(0, 0), at(1, 0), &others);
    assert_rejected_and_unchanged(&first_destination, Action::Done);
    assert!(!first_destination.legal_actions().contains(&Action::Done));

    let mut second_destination = first_moved(at(0, 0), at(1, 0), at(1, 1), &others);
    apply_all(&mut second_destination, &[Action::Space(at(-1, 0))]);
    assert_eq!(second_destination.phase(), Phase::NavySecondDestination);
    assert_rejected_and_unchanged(&second_destination, Action::Done);
    assert!(!second_destination.legal_actions().contains(&Action::Done));
}

#[test]
fn done_after_placing_skips_firing() {
    let mut state = after_placing(solid(Navy), at(0, 0), &[(at(1, 0), &[solid(Green)])]);
    let board = board_of(&state);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(board_of(&state), board);
    assert!(state.fired_this_turn().is_empty());
}

// ---- The first source (§5, L7) ------------------------------------------------------------

#[test]
fn the_first_sources_are_exactly_the_adjacent_tops_that_can_move() {
    // Navy on (1,0), which touches (2,0) (2,-1) (1,-1) (0,0) (0,1) (1,1).
    // Occupied and touching: (2,0) (1,-1) (0,1) (0,0).
    // Empty but touching: (2,-1) (1,1).
    // Occupied but not touching: (-1,0) (0,-1) (2,-2) (-1,1).
    let others = [
        (at(2, 0), &[solid(Green)][..]),
        (at(1, -1), &[solid(Green)][..]),
        (at(0, 1), &[solid(Sky), solid(Yellow)][..]),
        (at(0, 0), &[solid(Purple)][..]),
        (at(-1, 0), &[solid(Green)][..]),
        (at(0, -1), &[solid(Green)][..]),
        (at(2, -2), &[solid(Green)][..]),
        (at(-1, 1), &[solid(Green)][..]),
    ];
    let state = navy_fired(at(1, 0), &others);
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(2, 0), at(1, -1), at(0, 1), at(0, 0)])
    );
}

#[test]
fn the_navy_itself_is_never_a_source() {
    let state = navy_fired(at(0, 0), &[(at(1, 0), &[solid(Green)])]);
    assert_eq!(state.legal_actions(), spaces(&[at(1, 0)]));
}

#[test]
fn an_adjacent_token_boxed_in_by_full_stacks_is_not_a_source() {
    // Navy on (0,0), on a stack of two so that it is full. The Green on (1,0) is adjacent but
    // all of its neighbours are full: (0,0) with the Navy, (2,0), (1,1), (1,-1), (2,-1), (0,1).
    // The Green on (-1,0) is adjacent and has free neighbours. (1,-1) and (0,1) are full stacks
    // too, but they touch free spaces, so their tops can move.
    let others = [
        (at(0, 0), &[solid(Sky), solid(Yellow)][..]),
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Green)][..]),
        (at(2, 0), &[solid(Green), solid(Green), solid(Green)][..]),
        (at(1, 1), &[solid(Red), solid(Red), solid(Red)][..]),
        (
            at(1, -1),
            &[solid(Purple), solid(Purple), solid(Purple)][..],
        ),
        (
            at(2, -1),
            &[solid(Yellow), solid(Yellow), solid(Yellow)][..],
        ),
        (at(0, 1), &[solid(Sky), solid(Sky), solid(Sky)][..]),
    ];
    let state = navy_fired(at(0, 0), &others);
    assert_eq!(state.stack(at(0, 0)).len(), 3);
    // (1,0) is boxed in, so it is missing from this list.
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(-1, 0), at(1, -1), at(0, 1)])
    );
    assert_rejected_and_unchanged(&state, Action::Space(at(1, 0)));
}

#[test]
fn a_source_that_is_empty_or_far_away_is_rejected() {
    let state = navy_fired(
        at(0, 0),
        &[(at(1, 0), &[solid(Green)]), (at(-2, 0), &[solid(Green)])],
    );
    assert_rejected_and_unchanged(&state, Action::Space(at(-1, 0)));
    assert_rejected_and_unchanged(&state, Action::Space(at(-2, 0)));
    assert_rejected_and_unchanged(&state, Action::Space(at(0, 0)));
}

#[test]
fn choosing_a_first_source_remembers_it_and_moves_nothing() {
    let mut state = navy_fired(at(0, 0), &[(at(1, 0), &[solid(Green)])]);
    let board = board_of(&state);
    apply_all(&mut state, &[Action::Space(at(1, 0))]);
    assert_eq!(state.phase(), Phase::NavyFirstDestination);
    assert_eq!(state.source(), Some(at(1, 0)));
    assert_eq!(board_of(&state), board);
}

// ---- The first destination (R-17, L5) -----------------------------------------------------

#[test]
fn the_first_destinations_are_exactly_the_spaces_touching_the_source_that_have_room() {
    // Navy on (0,0), source (1,0). (1,0) touches (2,0) (0,0) (1,1) (1,-1) (2,-1) (0,1).
    // (2,0) is full, (1,1) holds two tokens, so it still has room.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(2, 0), &[solid(Red), solid(Red), solid(Red)][..]),
        (at(1, 1), &[solid(Sky), solid(Sky)][..]),
        // Not touching (1,0): never a destination.
        (at(-1, 0), &[solid(Purple)][..]),
    ];
    let state = first_source_chosen(at(0, 0), at(1, 0), &others);
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(0, 0), at(1, 1), at(1, -1), at(2, -1), at(0, 1)])
    );
    assert_rejected_and_unchanged(&state, Action::Space(at(2, 0)));
}

#[test]
fn a_destination_is_exactly_one_hex_from_the_source() {
    let state = first_source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Green)])]);
    // (2,-2) (-1,0) (0,-1) and (-1,1) are two hexes from (1,0), and (1,0) is the source itself.
    for space in [at(2, -2), at(-1, 0), at(0, -1), at(-1, 1), at(1, 0)] {
        assert_rejected_and_unchanged(&state, Action::Space(space));
    }
}

#[test]
fn the_first_destination_may_be_the_navy_itself() {
    let state = first_source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Green)])]);
    assert!(state.legal_actions().contains(&Action::Space(at(0, 0))));
}

#[test]
fn the_navy_itself_is_not_a_destination_when_its_stack_is_full() {
    let state = first_source_chosen(
        at(0, 0),
        at(1, 0),
        &[
            (at(0, 0), &[solid(Sky), solid(Yellow)]),
            (at(1, 0), &[solid(Green)]),
        ],
    );
    assert_eq!(state.stack(at(0, 0)).len(), 3);
    assert!(!state.legal_actions().contains(&Action::Space(at(0, 0))));
    assert_eq!(state.legal_actions().len(), 5);
}

#[test]
fn a_move_is_one_hex_and_puts_the_token_on_top_of_the_destination() {
    let mut state = first_source_chosen(
        at(0, 0),
        at(1, 0),
        &[
            (at(1, 0), &[solid(Green)]),
            (at(1, 1), &[solid(Sky), solid(Yellow)]),
        ],
    );
    let green = state.stack(at(1, 0)).top().unwrap();
    let below = state.stack(at(1, 1)).tokens().to_vec();
    apply_all(&mut state, &[Action::Space(at(1, 1))]);

    let mut expected = below;
    expected.push(green);
    assert_eq!(state.stack(at(1, 1)).tokens(), expected);
    assert!(state.stack(at(1, 0)).is_empty());
}

#[test]
fn a_token_landing_on_the_navy_covers_it_but_the_navy_stays_the_firing_token() {
    let mut state = first_source_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Green)])]);
    let navy = state.stack(at(0, 0)).top().unwrap();
    let green = state.stack(at(1, 0)).top().unwrap();
    apply_all(&mut state, &[Action::Space(at(0, 0))]);

    assert_eq!(state.stack(at(0, 0)).tokens(), [navy, green]);
    assert_eq!(
        state.stack(at(0, 0)).top(),
        Some(green),
        "the Navy is covered"
    );
    assert_eq!(state.firing(), Some(navy));
    assert_eq!(state.fired_this_turn(), [navy], "the Green is not fired");
    assert_eq!(state.phase(), Phase::NavySecondSource);
}

#[test]
fn only_the_top_token_of_the_source_moves() {
    let mut state = first_source_chosen(
        at(0, 0),
        at(1, 0),
        &[(at(1, 0), &[solid(Green), solid(Red)])],
    );
    let green = state.stack(at(1, 0)).tokens()[0];
    let red = state.stack(at(1, 0)).tokens()[1];
    apply_all(&mut state, &[Action::Space(at(1, 1))]);

    assert_eq!(state.stack(at(1, 1)).tokens(), [red]);
    assert_eq!(state.stack(at(1, 0)).tokens(), [green]);
}

#[test]
fn a_move_changes_nothing_else_on_the_board() {
    let mut state = first_source_chosen(
        at(0, 0),
        at(1, 0),
        &[
            (at(1, 0), &[solid(Green)]),
            (at(0, 1), &[solid(Sky), solid(Yellow)]),
            (at(-2, 2), &[solid(Purple)]),
        ],
    );
    let before = board_of(&state);
    apply_all(&mut state, &[Action::Space(at(1, -1))]);
    let after = board_of(&state);
    for index in 0..SPACE_COUNT {
        let moved = index == at(1, 0).index() || index == at(1, -1).index();
        assert_eq!(before[index] == after[index], !moved, "space {index}");
    }
}

// ---- Stopping after one move --------------------------------------------------------------

#[test]
fn done_after_the_first_move_stops_the_navy_and_moves_on_to_scoring() {
    let mut state = first_moved(at(0, 0), at(1, 0), at(1, 1), &[(at(1, 0), &[solid(Green)])]);
    let navy = state.firing().unwrap();
    let board = board_of(&state);
    assert!(state.legal_actions().contains(&Action::Done));

    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(
        state.to_move(),
        Player::One,
        "scoring is part of the same turn"
    );
    assert_eq!(board_of(&state), board, "stopping moves nothing");
    assert_eq!(state.fired_this_turn(), [navy]);
    assert_eq!(state.firing(), None);
    assert_eq!(state.source(), None);
}

// ---- The second source (R-17) -------------------------------------------------------------

#[test]
fn the_token_uncovered_by_the_first_move_may_be_the_second() {
    // (1,0) holds [Yellow, Red]. The Red moves to (2,-1), and the Yellow under it is a source.
    let state = first_moved(
        at(0, 0),
        at(1, 0),
        at(2, -1),
        &[(at(1, 0), &[solid(Yellow), solid(Red)])],
    );
    let yellow = state.stack(at(1, 0)).top().unwrap();
    assert_eq!(yellow.kind(), solid(Yellow));
    assert_eq!(state.legal_actions(), spaces_and_done(&[at(1, 0)]));
}

#[test]
fn the_same_token_cannot_move_twice_even_when_it_is_still_adjacent() {
    // The Navy is on (0,0). The Green on (1,0) moves to (1,-1), which touches (0,0) too, so it
    // is still an adjacent top token with places to go. It is the same token, so it is not a
    // source. The other Green, on (-1,0), is.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Green)][..]),
    ];
    let state = first_moved(at(0, 0), at(1, 0), at(1, -1), &others);
    assert_eq!(state.legal_actions(), spaces_and_done(&[at(-1, 0)]));
    assert_rejected_and_unchanged(&state, Action::Space(at(1, -1)));
}

#[test]
fn a_token_moved_onto_the_navy_cannot_be_moved_again() {
    // It lands on the Navy's own space. That space is not adjacent to itself, so this is not
    // even a candidate, and the other adjacent tokens are.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let state = first_moved(at(0, 0), at(1, 0), at(0, 0), &others);
    assert_eq!(state.legal_actions(), spaces_and_done(&[at(-1, 0)]));
}

#[test]
fn a_token_covered_by_the_first_token_is_no_longer_a_top_token() {
    // The Red moves from (1,0) onto the Green at (1,-1). The Green is covered, and the Red is
    // the token that moved, so (1,-1) is not a source. (1,0) is empty now.
    let others = [
        (at(1, 0), &[solid(Red)][..]),
        (at(1, -1), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Purple)][..]),
    ];
    let state = first_moved(at(0, 0), at(1, 0), at(1, -1), &others);
    assert_eq!(state.stack(at(1, -1)).len(), 2);
    assert_eq!(state.legal_actions(), spaces_and_done(&[at(-1, 0)]));
}

#[test]
fn any_other_adjacent_top_token_may_be_second_and_far_ones_may_not() {
    // Navy on (0,0). The Green on (1,0) moves first. Adjacent: (-1,0), (0,1), (0,-1), (-1,1).
    // Not adjacent: (2,0) and (-2,0), which touch only (1,0) and (-1,0).
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Red)][..]),
        (at(0, 1), &[solid(Purple)][..]),
        (at(0, -1), &[solid(Sky)][..]),
        (at(-1, 1), &[solid(Yellow)][..]),
        (at(2, 0), &[solid(Red)][..]),
        (at(-2, 0), &[solid(Red)][..]),
    ];
    let state = first_moved(at(0, 0), at(1, 0), at(1, 1), &others);
    assert_eq!(
        state.legal_actions(),
        spaces_and_done(&[at(-1, 0), at(0, 1), at(0, -1), at(-1, 1)])
    );
}

#[test]
fn the_second_source_is_measured_from_the_navy_even_when_a_token_covers_it() {
    // The Green moves onto the Navy, which sits at (0,0) with the Green on top of it. The next
    // token must still touch (0,0): (-1,0) does, (2,0) does not.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Red)][..]),
        (at(2, 0), &[solid(Purple)][..]),
    ];
    let mut state = first_moved(at(0, 0), at(1, 0), at(0, 0), &others);
    assert_eq!(state.legal_actions(), spaces_and_done(&[at(-1, 0)]));

    // Its destinations are the spaces touching (-1,0) with room, and that includes (0,0).
    apply_all(&mut state, &[Action::Space(at(-1, 0))]);
    assert!(state.legal_actions().contains(&Action::Space(at(0, 0))));
}

#[test]
fn when_no_token_can_be_the_second_only_done_is_legal() {
    // The only adjacent token moves away from the Navy, so nothing is left to move.
    let state = first_moved(at(0, 0), at(1, 0), at(2, 0), &[(at(1, 0), &[solid(Green)])]);
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::Space(at(2, 0)));
    assert_rejected_and_unchanged(&state, Action::Space(at(0, 1)));
}

#[test]
fn when_the_only_candidate_is_the_token_that_moved_only_done_is_legal() {
    // It moved to (1,-1), which still touches the Navy, but it may not move again.
    let state = first_moved(
        at(0, 0),
        at(1, 0),
        at(1, -1),
        &[(at(1, 0), &[solid(Green)])],
    );
    assert_eq!(state.legal_actions(), [Action::Done]);
}

#[test]
fn a_second_candidate_that_is_boxed_in_is_not_a_source() {
    // Navy on (2,-2), a corner touching (1,-2), (1,-1) and (2,-1), and its stack is full. The
    // Green on (2,-1) moves first. The Red on (1,-2) touches only (0,-2), (0,-1), (1,-1) and the
    // Navy's space, and all four are full, so it is boxed in.
    let others = [
        (at(2, -2), &[solid(Sky), solid(Yellow)][..]),
        (at(2, -1), &[solid(Green)][..]),
        (at(1, -2), &[solid(Red)][..]),
        (at(0, -2), &[solid(Sky), solid(Yellow), solid(Yellow)][..]),
        (at(0, -1), &[solid(Yellow), solid(Sky), solid(Sky)][..]),
        (at(1, -1), &[solid(Sky), solid(Yellow), solid(Purple)][..]),
    ];
    // The Green moves from (2,-1) to (2,0), away from the Navy.
    let mut state = after_placing(solid(Navy), at(2, -2), &others);
    apply_all(&mut state, &[Action::Fire(Navy), Action::Space(at(2, -1))]);
    apply_all(&mut state, &[Action::Space(at(2, 0))]);
    // The Purple on (1,-1) can move (to (1,0), (0,0) or (2,-1)), so it is a source. The Red on
    // (1,-2) cannot, so it is not.
    assert_eq!(state.phase(), Phase::NavySecondSource);
    assert_eq!(state.legal_actions(), spaces_and_done(&[at(1, -1)]));
}

// ---- The second destination ---------------------------------------------------------------

#[test]
fn the_second_destinations_are_the_spaces_touching_the_second_source_that_have_room() {
    // Navy on (0,0). The Green on (1,0) moves to (1,1). The Red on (-1,0) is the second token.
    // (-1,0) touches (0,0) (-2,0) (-1,1) (-1,-1) (0,-1) (-2,1). (-2,0) is full.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Red)][..]),
        (at(-2, 0), &[solid(Sky), solid(Sky), solid(Sky)][..]),
    ];
    let mut state = first_moved(at(0, 0), at(1, 0), at(1, 1), &others);
    apply_all(&mut state, &[Action::Space(at(-1, 0))]);
    assert_eq!(state.phase(), Phase::NavySecondDestination);
    assert_eq!(state.source(), Some(at(-1, 0)));
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(0, 0), at(-1, 1), at(-1, -1), at(0, -1), at(-2, 1)])
    );
    assert_rejected_and_unchanged(&state, Action::Space(at(-2, 0)));
    assert_rejected_and_unchanged(&state, Action::Space(at(1, 1)));
}

#[test]
fn the_second_move_ends_the_ability_and_neither_token_counts_as_fired() {
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let mut state = first_moved(at(0, 0), at(1, 0), at(1, 1), &others);
    let navy = state.firing().unwrap();
    let green = state.stack(at(1, 1)).top().unwrap();
    let red = state.stack(at(-1, 0)).top().unwrap();
    apply_all(
        &mut state,
        &[Action::Space(at(-1, 0)), Action::Space(at(-1, 1))],
    );

    assert_eq!(state.stack(at(1, 1)).tokens(), [green]);
    assert_eq!(state.stack(at(-1, 1)).tokens(), [red]);
    assert!(state.stack(at(-1, 0)).is_empty());
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.fired_this_turn(), [navy]);
    assert_eq!(state.firing(), None);
    assert_eq!(state.source(), None);
    assert_eq!(state.to_move(), Player::One);
}

#[test]
fn the_second_token_may_land_on_the_navy() {
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let mut state = first_moved(at(0, 0), at(1, 0), at(1, 1), &others);
    let navy = state.stack(at(0, 0)).top().unwrap();
    let red = state.stack(at(-1, 0)).top().unwrap();
    apply_all(
        &mut state,
        &[Action::Space(at(-1, 0)), Action::Space(at(0, 0))],
    );
    assert_eq!(state.stack(at(0, 0)).tokens(), [navy, red]);
}

#[test]
fn the_second_token_cannot_land_on_a_full_navy_stack() {
    // The first Green lands on the Navy and the Navy's stack already held one token: it is full.
    let others = [
        (at(0, 0), &[solid(Sky)][..]),
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let mut state = first_moved(at(0, 0), at(1, 0), at(0, 0), &others);
    assert_eq!(state.stack(at(0, 0)).len(), 3);
    apply_all(&mut state, &[Action::Space(at(-1, 0))]);
    assert!(!state.legal_actions().contains(&Action::Space(at(0, 0))));
}

// ---- Scoring after the move (§4.2) --------------------------------------------------------

/// Card 1 is red, red, green in a line. Reds on (-1,0) and (0,0), a Green on (1,1), and the Navy
/// placed on (0,1), which touches the Green.
fn card_1_start() -> GameState {
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Navy))
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 1), &[solid(Green)])
        .hand(Player::One, &[card(1)])
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Space(at(0, 1))]);
    state
}

#[test]
fn a_card_whose_pattern_only_exists_after_the_move_can_be_scored() {
    let mut skipped = card_1_start();
    apply_all(&mut skipped, &[Action::Done]);
    assert_eq!(skipped.legal_actions(), [Action::Done], "no pattern yet");

    // The Green moves from (1,1) to (1,0): the line (-1,0) (0,0) (1,0) is Red, Red, Green. The
    // Navy has several adjacent tokens, so the Green is chosen by its space.
    let mut state = card_1_start();
    apply_all(
        &mut state,
        &[
            Action::Fire(Navy),
            Action::Space(at(1, 1)),
            Action::Space(at(1, 0)),
            Action::Done,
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
fn the_fired_list_is_empty_when_the_next_turn_starts() {
    let mut state = first_moved(at(0, 0), at(1, 0), at(1, 1), &[(at(1, 0), &[solid(Green)])]);
    apply_all(&mut state, &[Action::Done, Action::Done]);
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.to_move(), Player::Two);
    assert!(state.fired_this_turn().is_empty());
    assert_eq!(state.firing(), None);
    assert_eq!(state.source(), None);
}
