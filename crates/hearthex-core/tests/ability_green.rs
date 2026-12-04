//! The Green ability of `RULES.md` §5, §5.1 and §5.3: when `Fire(Green)` is offered, which token it
//! fires (R-14, R-15), how a chain continues from the fired token's own position, and what
//! happens when the fired token has nothing to do (R-30). Every test starts from a hand-made
//! position.
//!
//! Coordinates are written out by hand from the diagram in `README.md`, whose six touching hexes
//! of `(q, r)` are `(q+1, r)`, `(q-1, r)`, `(q, r+1)`, `(q, r-1)`, `(q+1, r-1)`, `(q-1, r+1)`.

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

/// The same with a solid Green, then `Fire(Green)`: now in `Phase::GreenTarget`.
fn green_fired(place_at: SpaceId, others: &[(SpaceId, &[TokenKind])]) -> GameState {
    let mut state = after_placing(solid(Green), place_at, others);
    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(state.phase(), Phase::GreenTarget);
    state
}

/// The same, then a target chosen.
fn target_chosen(
    place_at: SpaceId,
    target: SpaceId,
    others: &[(SpaceId, &[TokenKind])],
) -> GameState {
    let mut state = green_fired(place_at, others);
    apply_all(&mut state, &[Action::Space(target)]);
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

fn top(state: &GameState, space: SpaceId) -> TokenId {
    state.stack(space).top().expect("the space is occupied")
}

// ---- When Fire is offered (§5.3) ----------------------------------------------------------

#[test]
fn a_green_with_an_adjacent_unfired_token_offers_fire_green_or_done() {
    let state = after_placing(solid(Green), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Green)]);
}

#[test]
fn a_green_with_no_adjacent_token_offers_no_fire() {
    // Tokens on (2,-2), (-2,0), (1,1), (2,0) and (0,2) are all two steps or more from (0,0).
    let far = [
        (at(2, -2), &[solid(Navy)][..]),
        (at(-2, 0), &[solid(Navy)][..]),
        (at(1, 1), &[solid(Navy)][..]),
        (at(2, 0), &[solid(Navy)][..]),
        (at(0, 2), &[solid(Navy)][..]),
    ];
    let state = after_placing(solid(Green), at(0, 0), &far);
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::Fire(Green));
}

#[test]
fn the_hybrids_with_green_offer_fire_green() {
    for kind in [hybrid(RED_GREEN), hybrid(PURPLE_GREEN)] {
        let state = after_placing(kind, at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
        assert!(
            fire_actions(&state).contains(&Action::Fire(Green)),
            "{kind:?}"
        );
    }
}

#[test]
fn a_token_without_green_never_offers_fire_green() {
    let without_green = [
        solid(Yellow),
        solid(Sky),
        solid(Red),
        solid(Navy),
        solid(Purple),
        hybrid(YELLOW_RED),
        hybrid(YELLOW_SKY),
        hybrid(NAVY_PURPLE),
        hybrid(SKY_NAVY),
    ];
    for kind in without_green {
        let state = after_placing(kind, at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
        assert_rejected_and_unchanged(&state, Action::Fire(Green));
    }
}

#[test]
fn fire_green_is_rejected_when_nothing_has_just_been_placed() {
    let at_start = Position::new().build().unwrap();
    assert_rejected_and_unchanged(&at_start, Action::Fire(Green));

    let scoring = Position::new()
        .phase(Phase::Score)
        .stack(at(0, 0), &[solid(Green)])
        .stack(at(1, 0), &[solid(Navy)])
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&scoring, Action::Fire(Green));
}

// ---- The target (§5, R-14) ----------------------------------------------------------------

#[test]
fn the_targets_are_exactly_the_occupied_spaces_touching_the_green() {
    // Green on (0,0), which touches (1,0) (1,-1) (0,-1) (-1,0) (-1,1) (0,1).
    // Occupied and touching: (1,0) (-1,0) (0,1) (0,-1), the last holding two tokens.
    // Empty but touching: (1,-1) (-1,1). Occupied but not touching: (2,0) (2,-2) (-2,0).
    let others = [
        (at(1, 0), &[solid(Navy)][..]),
        (at(-1, 0), &[solid(Red)][..]),
        (at(0, 1), &[solid(Purple)][..]),
        (at(0, -1), &[solid(Red), solid(Navy)][..]),
        (at(2, 0), &[solid(Navy)][..]),
        (at(2, -2), &[solid(Navy)][..]),
        (at(-2, 0), &[solid(Navy)][..]),
    ];
    let state = green_fired(at(0, 0), &others);
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(1, 0), at(-1, 0), at(0, 1), at(0, -1)])
    );
    for far in [
        at(2, 0),
        at(2, -2),
        at(-2, 0),
        at(1, -1),
        at(-1, 1),
        at(0, 0),
    ] {
        assert_rejected_and_unchanged(&state, Action::Space(far));
    }
}

#[test]
fn firing_marks_the_green_and_asks_for_a_target() {
    let mut state = after_placing(solid(Green), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    let green = top(&state, at(0, 0));
    assert!(state.fired_this_turn().is_empty(), "nothing is fired yet");
    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(state.phase(), Phase::GreenTarget);
    assert_eq!(state.to_move(), Player::One);
    assert_eq!(state.fired_this_turn(), [green]);
    assert_eq!(state.firing(), Some(green));
    assert_eq!(state.source(), None);
}

#[test]
fn there_is_no_declining_once_firing_has_begun() {
    let state = green_fired(at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_rejected_and_unchanged(&state, Action::Done);
    assert!(state
        .legal_actions()
        .iter()
        .all(|a| matches!(a, Action::Space(_))));
}

#[test]
fn done_after_placing_skips_firing() {
    let mut state = after_placing(solid(Green), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    let board = board_of(&state);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(board_of(&state), board);
    assert!(state.fired_this_turn().is_empty());
}

#[test]
fn the_target_becomes_the_firing_token_and_is_marked_fired_at_once() {
    let state = target_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Red)])]);
    let red = top(&state, at(1, 0));
    let green = top(&state, at(0, 0));
    assert_eq!(state.firing(), Some(red));
    assert_eq!(state.fired_this_turn(), [green, red]);
}

#[test]
fn only_the_top_token_of_a_stack_is_the_target() {
    // (1,0) holds [Navy, Red]. The Red on top is fired, the Navy underneath is not.
    let state = target_chosen(
        at(0, 0),
        at(1, 0),
        &[(at(1, 0), &[solid(Navy), solid(Red)])],
    );
    let red = top(&state, at(1, 0));
    let navy = state.stack(at(1, 0)).tokens()[0];
    assert_eq!(state.fired_this_turn().last(), Some(&red));
    assert!(!state.fired_this_turn().contains(&navy));
    assert_eq!(state.phase(), Phase::RedSource, "the Red is what fires");
}

#[test]
fn firing_a_target_moves_nothing_by_itself() {
    let mut state = green_fired(
        at(0, 0),
        &[(at(1, 0), &[solid(Red)]), (at(-1, 0), &[solid(Navy)])],
    );
    let board = board_of(&state);
    apply_all(&mut state, &[Action::Space(at(1, 0))]);
    assert_eq!(board_of(&state), board);
}

// ---- Chains (§5.1, R-14, R-15) ------------------------------------------------------------

#[test]
fn a_green_targeting_a_green_continues_the_chain_from_that_greens_position() {
    // A on (0,0) fires B on (1,0). B's neighbours are (0,0) (fired), (2,0) and (1,-1). The Navy
    // on (-1,0) touches only A, so B cannot reach it.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(2, 0), &[solid(Navy)][..]),
        (at(1, -1), &[solid(Red)][..]),
        (at(-1, 0), &[solid(Navy)][..]),
    ];
    let state = target_chosen(at(0, 0), at(1, 0), &others);
    let (a, b) = (top(&state, at(0, 0)), top(&state, at(1, 0)));
    assert_eq!(state.phase(), Phase::GreenTarget);
    assert_eq!(state.firing(), Some(b));
    assert_eq!(state.fired_this_turn(), [a, b]);
    assert_eq!(state.legal_actions(), spaces(&[at(2, 0), at(1, -1)]));
}

#[test]
fn a_green_cannot_fire_a_token_already_fired_so_a_chain_cannot_loop() {
    // A -> B -> A is impossible: A is fired, so it is not among B's targets.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(2, 0), &[solid(Red)][..]),
    ];
    let state = target_chosen(at(0, 0), at(1, 0), &others);
    assert_eq!(state.legal_actions(), spaces(&[at(2, 0)]));
    assert_rejected_and_unchanged(&state, Action::Space(at(0, 0)));
}

#[test]
fn a_green_whose_neighbours_are_all_fired_ends_the_chain_with_no_effect() {
    // B's only neighbour is A, which is fired.
    let state = target_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[solid(Green)])]);
    let (a, b) = (top(&state, at(0, 0)), top(&state, at(1, 0)));
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.to_move(), Player::One);
    assert_eq!(state.fired_this_turn(), [a, b]);
    assert_eq!(state.firing(), None);
    assert_eq!(state.legal_actions(), [Action::Done]);
}

#[test]
fn a_chain_may_have_three_greens_and_still_ends() {
    // A (0,0) -> B (1,0) -> C (2,0), and C's only neighbour is B, which is fired.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(2, 0), &[solid(Green)][..]),
    ];
    let mut state = target_chosen(at(0, 0), at(1, 0), &others);
    assert_eq!(state.phase(), Phase::GreenTarget);
    apply_all(&mut state, &[Action::Space(at(2, 0))]);
    assert_eq!(state.fired_this_turn().len(), 3);
    assert_eq!(state.phase(), Phase::Score);
}

#[test]
fn a_chain_of_greens_into_a_navy_works_from_the_navy() {
    // A (0,0) -> B (1,0) -> C (2,0) -> Navy (2,-1). The Navy touches (2,-2) (1,-1) (1,0) (2,0).
    // It does not touch A on (0,0), the Green's starting place.
    let others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(2, 0), &[solid(Green)][..]),
        (at(2, -1), &[solid(Navy)][..]),
        (at(2, -2), &[solid(Red)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let mut state = target_chosen(at(0, 0), at(1, 0), &others);
    apply_all(
        &mut state,
        &[Action::Space(at(2, 0)), Action::Space(at(2, -1))],
    );
    assert_eq!(state.phase(), Phase::NavyFirstSource);
    let navy = top(&state, at(2, -1));
    assert_eq!(state.firing(), Some(navy));
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(2, -2), at(1, 0), at(2, 0)])
    );
}

#[test]
fn a_green_firing_a_red_runs_the_red_from_the_reds_position() {
    // Red on (1,0) touches (0,0) the Green and (2,0). The Purple on (-1,0) touches only the Green.
    let others = [
        (at(1, 0), &[solid(Red)][..]),
        (at(2, 0), &[solid(Navy)][..]),
        (at(-1, 0), &[solid(Purple)][..]),
    ];
    let mut state = target_chosen(at(0, 0), at(1, 0), &others);
    assert_eq!(state.phase(), Phase::RedSource);
    assert_eq!(state.legal_actions(), spaces(&[at(0, 0), at(2, 0)]));

    // It plays out as a Red: move the Navy to (-2,2), and the turn goes to scoring.
    apply_all(
        &mut state,
        &[Action::Space(at(2, 0)), Action::Space(at(-2, 2))],
    );
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.stack(at(-2, 2)).len(), 1);
    assert!(state.stack(at(2, 0)).is_empty());
}

#[test]
fn a_green_firing_a_navy_runs_the_navy_from_the_navys_position() {
    // Navy on (1,0) touches (0,0) the Green and (2,0). The Red on (-1,0) touches only the Green.
    let others = [
        (at(1, 0), &[solid(Navy)][..]),
        (at(2, 0), &[solid(Red)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let mut state = target_chosen(at(0, 0), at(1, 0), &others);
    assert_eq!(state.phase(), Phase::NavyFirstSource);
    assert_eq!(state.legal_actions(), spaces(&[at(0, 0), at(2, 0)]));

    // It plays out as a Navy: the Red moves from (2,0) to (2,-1), then the Navy stops.
    apply_all(
        &mut state,
        &[Action::Space(at(2, 0)), Action::Space(at(2, -1))],
    );
    assert_eq!(state.phase(), Phase::NavySecondSource);
    // The second token is measured from the Navy on (1,0): the Green on (0,0) may go, the Red
    // on (-1,0) is two steps away.
    assert_eq!(
        state.legal_actions(),
        [Action::Space(at(0, 0)), Action::Done]
    );
}

#[test]
fn a_green_firing_a_purple_lets_the_purple_swap_any_two_tokens() {
    let others = [
        (at(1, 0), &[solid(Purple)][..]),
        (at(2, -2), &[solid(Red)][..]),
        (at(-2, 2), &[solid(Navy)][..]),
    ];
    let mut state = target_chosen(at(0, 0), at(1, 0), &others);
    assert_eq!(state.phase(), Phase::PurpleFirst);
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(0, 0), at(1, 0), at(2, -2), at(-2, 2)])
    );

    // The Purple may be one of the two tokens swapped.
    let purple = top(&state, at(1, 0));
    let red = top(&state, at(2, -2));
    apply_all(
        &mut state,
        &[Action::Space(at(1, 0)), Action::Space(at(2, -2))],
    );
    assert_eq!(state.stack(at(2, -2)).tokens(), [purple]);
    assert_eq!(state.stack(at(1, 0)).tokens(), [red]);
    assert_eq!(state.phase(), Phase::Score);
}

// ---- A target that has nothing to act on (R-30, R-20) -------------------------------------

/// A filler token for the boxed-in positions below. Which color does not matter to them.
fn filler(index: usize) -> TokenKind {
    solid(Color::ALL[index % 6])
}

/// The stacks of the boxed-in corner. The Navy goes on `(2,-2)`, on a stack that already holds two
/// tokens, so that stack is full once it is placed. Every space that could take a token from
/// `(1,-2)`, `(1,-1)` or `(2,-1)`, the spaces touching the Navy, is full as well: `(0,-2)`,
/// `(0,-1)`, `(0,0)`, `(1,0)` and `(2,0)`. `held_height` tokens are on `(2,-1)` before the
/// token in hand goes there.
fn corner_stacks(held_height: usize) -> Vec<(SpaceId, Vec<TokenKind>)> {
    let mut stacks = vec![(at(2, -2), vec![filler(0), filler(1)])];
    let spaces = [
        at(1, -2),
        at(1, -1),
        at(0, -2),
        at(0, -1),
        at(0, 0),
        at(1, 0),
        at(2, 0),
    ];
    for (i, &space) in spaces.iter().enumerate() {
        stacks.push((space, (0..3).map(|k| filler(2 + 3 * i + k)).collect()));
    }
    stacks.push((
        at(2, -1),
        (0..held_height).map(|k| filler(30 + k)).collect(),
    ));
    stacks
}

fn as_others(stacks: &[(SpaceId, Vec<TokenKind>)]) -> Vec<(SpaceId, &[TokenKind])> {
    stacks.iter().map(|(s, k)| (*s, k.as_slice())).collect()
}

#[test]
fn a_green_may_fire_a_navy_that_has_nothing_to_move_but_a_navy_placed_there_may_not() {
    // The Navy sits on (2,-2) on top of two tokens. Every token touching it is boxed in by full
    // stacks, and so is the Green that is placed on (2,-1), on top of two tokens.
    let mut stacks = corner_stacks(2);
    stacks[0].1.push(solid(Navy));
    let mut state = after_placing(solid(Green), at(2, -1), &as_others(&stacks));
    assert!(state.legal_actions().contains(&Action::Fire(Green)));
    let green = top(&state, at(2, -1));
    let navy = top(&state, at(2, -2));
    let board = board_of(&state);

    // The Green may fire the Navy, which does nothing: the board is unchanged and the turn
    // moves on to scoring.
    apply_all(&mut state, &[Action::Fire(Green), Action::Space(at(2, -2))]);
    assert_eq!(state.fired_this_turn(), [green, navy]);
    assert_eq!(board_of(&state), board);
    assert_eq!(state.phase(), Phase::Score);

    // The same Navy placed directly, on the same boxed-in corner, is not offered Fire (R-20).
    let corner = corner_stacks(3);
    let placed = after_placing(solid(Navy), at(2, -2), &as_others(&corner));
    assert_eq!(placed.stack(at(2, -2)).len(), 3);
    assert_eq!(placed.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&placed, Action::Fire(Navy));
}

#[test]
fn a_green_may_fire_a_green_that_has_no_unfired_neighbour_but_a_green_with_no_neighbour_is_not_offered_fire(
) {
    // G-06 Part B in short: the placed Green fires the Green beside it, which has nothing to fire.
    let mut state = after_placing(solid(Green), at(2, -1), &[(at(2, -2), &[solid(Green)])]);
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Green)]);
    apply_all(&mut state, &[Action::Fire(Green), Action::Space(at(2, -2))]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.fired_this_turn().len(), 2);

    // Placed with no neighbour, the same Green is not offered Fire.
    let alone = after_placing(solid(Green), at(2, -1), &[]);
    assert_eq!(alone.legal_actions(), [Action::Done]);
}

// ---- Hybrid targets: GreenAbility ---------------------------------------------------------

#[test]
fn a_hybrid_target_asks_which_of_its_two_abilities_to_use() {
    for (kind, colors) in [
        (hybrid(NAVY_PURPLE), [Navy, Purple]),
        (hybrid(PURPLE_GREEN), [Purple, Green]),
        (hybrid(RED_GREEN), [Red, Green]),
    ] {
        let state = target_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[kind])]);
        assert_eq!(state.phase(), Phase::GreenAbility, "{kind:?}");
        let expected: Vec<Action> = colors.into_iter().map(Action::Fire).collect();
        assert_eq!(state.legal_actions(), expected, "{kind:?}");
        // It is the hybrid that is firing, and it is already marked fired.
        let hybrid_token = top(&state, at(1, 0));
        assert_eq!(state.firing(), Some(hybrid_token));
        assert_eq!(
            state.fired_this_turn(),
            [top(&state, at(0, 0)), hybrid_token]
        );
    }
}

#[test]
fn a_hybrid_target_offers_both_abilities_whether_or_not_they_would_do_anything() {
    // The Red/Green hybrid on (1,0) has the fired Green as its only neighbour. As a Red it could
    // move that Green. As a Green it has nothing unfired to fire. Both are offered.
    let state = target_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[hybrid(RED_GREEN)])]);
    assert_eq!(
        state.legal_actions(),
        [Action::Fire(Red), Action::Fire(Green)]
    );
}

#[test]
fn choosing_an_ability_that_has_nothing_to_do_moves_on_to_scoring() {
    let mut state = target_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[hybrid(RED_GREEN)])]);
    let board = board_of(&state);
    let fired = state.fired_this_turn().to_vec();
    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(board_of(&state), board);
    assert_eq!(
        state.fired_this_turn(),
        fired,
        "the hybrid is not fired twice"
    );
    assert_eq!(state.firing(), None);
}

#[test]
fn choosing_a_hybrids_ability_runs_it_from_the_hybrids_position() {
    // Navy/Purple hybrid on (1,0), as a Navy: it touches (0,0) the Green and (2,0).
    let others = [
        (at(1, 0), &[hybrid(NAVY_PURPLE)][..]),
        (at(2, 0), &[solid(Red)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let mut as_navy = target_chosen(at(0, 0), at(1, 0), &others);
    apply_all(&mut as_navy, &[Action::Fire(Navy)]);
    assert_eq!(as_navy.phase(), Phase::NavyFirstSource);
    assert_eq!(as_navy.legal_actions(), spaces(&[at(0, 0), at(2, 0)]));

    // As a Purple it swaps any two tokens.
    let mut as_purple = target_chosen(at(0, 0), at(1, 0), &others);
    apply_all(&mut as_purple, &[Action::Fire(Purple)]);
    assert_eq!(as_purple.phase(), Phase::PurpleFirst);
    assert_eq!(as_purple.legal_actions().len(), 4);
}

#[test]
fn a_hybrid_used_as_a_green_continues_the_chain_from_its_own_position() {
    // Purple/Green hybrid on (1,0), used as a Green: its neighbours are (0,0) (fired), (2,0).
    let others = [
        (at(1, 0), &[hybrid(PURPLE_GREEN)][..]),
        (at(2, 0), &[solid(Red)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let mut state = target_chosen(at(0, 0), at(1, 0), &others);
    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(state.phase(), Phase::GreenTarget);
    assert_eq!(state.firing(), Some(top(&state, at(1, 0))));
    assert_eq!(state.legal_actions(), spaces(&[at(2, 0)]));
}

#[test]
fn only_the_hybrids_own_colors_can_be_chosen_in_green_ability() {
    let state = target_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[hybrid(NAVY_PURPLE)])]);
    for color in [Yellow, Sky, Red, Green] {
        assert_rejected_and_unchanged(&state, Action::Fire(color));
    }
    assert_rejected_and_unchanged(&state, Action::Done);
    assert_rejected_and_unchanged(&state, Action::Space(at(1, 0)));
}

#[test]
fn after_choosing_a_hybrids_ability_the_other_one_is_not_offered() {
    let mut state = target_chosen(
        at(0, 0),
        at(1, 0),
        &[
            (at(1, 0), &[hybrid(NAVY_PURPLE)]),
            (at(2, 0), &[solid(Red)]),
        ],
    );
    apply_all(&mut state, &[Action::Fire(Navy)]);
    assert_eq!(state.phase(), Phase::NavyFirstSource);
    assert_rejected_and_unchanged(&state, Action::Fire(Purple));
}

// ---- Scoring after a chain (§4.2) ---------------------------------------------------------

/// Card 1 is red, red, green in a line: Reds on (-1,0) and (0,0), a Navy on (1,0) where the Green
/// should be, a Green on (0,1), a Purple on (-1,1), and the Green placed on (-2,2).
fn card_1_start() -> GameState {
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Green))
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Navy)])
        .stack(at(0, 1), &[solid(Green)])
        .stack(at(-1, 1), &[solid(Purple)])
        .hand(Player::One, &[card(1)])
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Space(at(-2, 2))]);
    state
}

#[test]
fn a_card_whose_pattern_only_exists_after_a_chain_can_be_scored() {
    let mut skipped = card_1_start();
    apply_all(&mut skipped, &[Action::Done]);
    assert_eq!(skipped.legal_actions(), [Action::Done], "no pattern yet");

    // The placed Green on (-2,2) fires the Purple on (-1,1), which swaps the Navy on (1,0) with
    // the Green on (0,1): the line (-1,0) (0,0) (1,0) is then Red, Red, Green.
    let mut state = card_1_start();
    apply_all(
        &mut state,
        &[
            Action::Fire(Green),
            Action::Space(at(-1, 1)),
            Action::Space(at(1, 0)),
            Action::Space(at(0, 1)),
        ],
    );
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(
        state.legal_actions(),
        [Action::Done, Action::ScoreCard(card(1))]
    );
}

// ---- Sky is not available yet ------------------------------------------------------------

/// The Sky ability comes in a later pull request. Until then no token can fire it, and a Green
/// may not target a token none of whose colors is available. The Yellow ability exists, so a
/// Yellow and the Yellow/Sky hybrid (through its Yellow) can fire and can be targeted. This test
/// says so, so the pull request that adds the Sky sees it fail and knows to change it.
#[test]
fn sky_is_not_available_yet() {
    // A placed Sky cannot fire, even beside a token.
    let sky = after_placing(solid(Sky), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(sky.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&sky, Action::Fire(Sky));

    // A hybrid with Sky offers only its other color.
    let yellow_sky = after_placing(hybrid(YELLOW_SKY), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(fire_actions(&yellow_sky), [Action::Fire(Yellow)]);
    assert_rejected_and_unchanged(&yellow_sky, Action::Fire(Sky));
    let sky_navy = after_placing(hybrid(SKY_NAVY), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(fire_actions(&sky_navy), [Action::Fire(Navy)]);
    assert_rejected_and_unchanged(&sky_navy, Action::Fire(Sky));

    // A Green cannot target a solid Sky, and is not offered Fire if that is all there is.
    let only_sky = after_placing(solid(Green), at(0, 0), &[(at(1, 0), &[solid(Sky)])]);
    assert_eq!(only_sky.legal_actions(), [Action::Done]);
    let mut state = after_placing(
        solid(Green),
        at(0, 0),
        &[
            (at(1, 0), &[solid(Sky)]),
            (at(-1, 0), &[solid(Yellow)]),
            (at(0, 1), &[hybrid(YELLOW_SKY)]),
            (at(0, -1), &[solid(Navy)]),
        ],
    );
    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(-1, 0), at(0, 1), at(0, -1)])
    );

    // A Green may target a hybrid with one available color, and only that color is offered.
    for (kind, color) in [(hybrid(YELLOW_SKY), Yellow), (hybrid(SKY_NAVY), Navy)] {
        let state = target_chosen(at(0, 0), at(1, 0), &[(at(1, 0), &[kind])]);
        assert_eq!(state.phase(), Phase::GreenAbility, "{kind:?}");
        assert_eq!(state.legal_actions(), [Action::Fire(color)], "{kind:?}");
    }
}
