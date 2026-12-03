//! The Purple ability of `RULES.md` §5: when `Fire(Purple)` is offered (§5.3), which two tokens it
//! swaps (R-19, R-30). Every test starts from a hand-made position.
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

const NAVY_PURPLE: usize = 3;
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

/// The same with a solid Purple, then `Fire(Purple)`: now in `Phase::PurpleFirst`.
fn purple_fired(place_at: SpaceId, others: &[(SpaceId, &[TokenKind])]) -> GameState {
    let mut state = after_placing(solid(Purple), place_at, others);
    apply_all(&mut state, &[Action::Fire(Purple)]);
    assert_eq!(state.phase(), Phase::PurpleFirst);
    state
}

/// The same, then the first space chosen: now in `Phase::PurpleSecond`.
fn first_chosen(
    place_at: SpaceId,
    first: SpaceId,
    others: &[(SpaceId, &[TokenKind])],
) -> GameState {
    let mut state = purple_fired(place_at, others);
    apply_all(&mut state, &[Action::Space(first)]);
    assert_eq!(state.phase(), Phase::PurpleSecond);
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

/// A few tokens spread over the board, none touching `(-2,0)`.
fn spread() -> Vec<(SpaceId, Vec<TokenKind>)> {
    vec![
        (at(2, -2), vec![solid(Green)]),
        (at(1, 1), vec![solid(Red), solid(Sky)]),
        (at(0, -1), vec![solid(Navy)]),
    ]
}

/// The stacks as `after_placing` wants them.
fn refs(stacks: &[(SpaceId, Vec<TokenKind>)]) -> Vec<(SpaceId, &[TokenKind])> {
    stacks.iter().map(|(s, k)| (*s, k.as_slice())).collect()
}

// ---- When Fire is offered (§5.3, R-30) ----------------------------------------------------

#[test]
fn a_solid_purple_offers_fire_purple_or_done() {
    let state = after_placing(solid(Purple), at(-2, 0), &refs(&spread()));
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Purple)]);
}

#[test]
fn purple_is_offered_with_no_token_adjacent() {
    // Unlike Red and Navy, Purple needs no neighbour: (-2,0) touches none of the spread tokens.
    let state = after_placing(solid(Purple), at(-2, 0), &refs(&spread()));
    assert!(state.legal_actions().contains(&Action::Fire(Purple)));
}

#[test]
fn both_hybrids_with_purple_offer_fire_purple() {
    for kind in [hybrid(NAVY_PURPLE), hybrid(PURPLE_GREEN)] {
        let state = after_placing(kind, at(-2, 0), &refs(&spread()));
        assert!(
            fire_actions(&state).contains(&Action::Fire(Purple)),
            "{kind:?}"
        );
    }
}

#[test]
fn a_token_without_purple_never_offers_fire_purple() {
    for kind in [
        solid(Yellow),
        solid(Sky),
        solid(Red),
        solid(Navy),
        solid(Green),
    ] {
        let state = after_placing(kind, at(-2, 0), &refs(&spread()));
        assert_rejected_and_unchanged(&state, Action::Fire(Purple));
    }
}

#[test]
fn a_purple_alone_on_the_board_has_nothing_to_swap_so_fire_is_not_offered() {
    // Not reachable in a real game, which always starts with 6 tokens that never leave the board.
    // A built position can have it, and the engine must not offer a swap it cannot finish.
    let state = after_placing(solid(Purple), at(0, 0), &[]);
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::Fire(Purple));
}

#[test]
fn a_purple_with_one_other_token_can_swap_with_it() {
    let state = after_placing(solid(Purple), at(0, 0), &[(at(2, -2), &[solid(Green)])]);
    assert!(state.legal_actions().contains(&Action::Fire(Purple)));
}

#[test]
fn fire_purple_is_rejected_when_nothing_has_just_been_placed() {
    let at_start = Position::new().build().unwrap();
    assert_rejected_and_unchanged(&at_start, Action::Fire(Purple));

    let scoring = Position::new()
        .phase(Phase::Score)
        .stack(at(0, 0), &[solid(Purple)])
        .stack(at(1, 0), &[solid(Green)])
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&scoring, Action::Fire(Purple));
}

// ---- Firing ------------------------------------------------------------------------------

#[test]
fn firing_marks_the_token_and_asks_for_the_first_space() {
    let mut state = after_placing(solid(Purple), at(-2, 0), &refs(&spread()));
    let purple = state.stack(at(-2, 0)).top().unwrap();
    apply_all(&mut state, &[Action::Fire(Purple)]);
    assert_eq!(state.phase(), Phase::PurpleFirst);
    assert_eq!(state.to_move(), Player::One);
    assert_eq!(state.fired_this_turn(), [purple]);
    assert_eq!(state.firing(), Some(purple));
    assert_eq!(state.source(), None);
}

#[test]
fn done_is_not_legal_in_either_purple_phase() {
    for state in [
        purple_fired(at(-2, 0), &refs(&spread())),
        first_chosen(at(-2, 0), at(2, -2), &refs(&spread())),
    ] {
        assert_rejected_and_unchanged(&state, Action::Done);
        assert!(!state.legal_actions().contains(&Action::Done));
        assert!(state
            .legal_actions()
            .iter()
            .all(|a| matches!(a, Action::Space(_))));
        assert_rejected_and_unchanged(&state, Action::Fire(Purple));
    }
}

#[test]
fn done_after_placing_skips_firing() {
    let mut state = after_placing(solid(Purple), at(-2, 0), &refs(&spread()));
    let board = board_of(&state);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(board_of(&state), board);
    assert!(state.fired_this_turn().is_empty());
}

// ---- The two choices (R-19) ---------------------------------------------------------------

#[test]
fn the_first_choice_is_any_occupied_space_the_purple_included() {
    // Occupied: (-2,0) the Purple, (2,-2), (1,1), (0,-1). Every other space is empty.
    let state = purple_fired(at(-2, 0), &refs(&spread()));
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(-2, 0), at(2, -2), at(1, 1), at(0, -1)])
    );
}

#[test]
fn the_second_choice_is_any_other_occupied_space() {
    let state = first_chosen(at(-2, 0), at(2, -2), &refs(&spread()));
    assert_eq!(state.source(), Some(at(2, -2)));
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(-2, 0), at(1, 1), at(0, -1)])
    );
}

#[test]
fn an_empty_space_is_never_a_choice() {
    let first = purple_fired(at(-2, 0), &refs(&spread()));
    assert_rejected_and_unchanged(&first, Action::Space(at(0, 0)));
    assert_rejected_and_unchanged(&first, Action::Space(at(-1, 0)));

    let second = first_chosen(at(-2, 0), at(2, -2), &refs(&spread()));
    assert_rejected_and_unchanged(&second, Action::Space(at(0, 0)));
    assert_rejected_and_unchanged(&second, Action::Space(at(-1, 0)));
}

#[test]
fn the_same_space_cannot_be_chosen_twice() {
    let second = first_chosen(at(-2, 0), at(2, -2), &refs(&spread()));
    assert_rejected_and_unchanged(&second, Action::Space(at(2, -2)));
}

#[test]
fn choosing_the_first_space_remembers_it_and_moves_nothing() {
    let mut state = purple_fired(at(-2, 0), &refs(&spread()));
    let board = board_of(&state);
    apply_all(&mut state, &[Action::Space(at(1, 1))]);
    assert_eq!(state.phase(), Phase::PurpleSecond);
    assert_eq!(state.source(), Some(at(1, 1)));
    assert_eq!(board_of(&state), board);
}

#[test]
fn the_choices_are_not_limited_to_the_neighbours_of_the_purple() {
    // (2,-2) is four hexes from the Purple on (-2,0).
    let state = purple_fired(at(-2, 0), &refs(&spread()));
    assert!(state.legal_actions().contains(&Action::Space(at(2, -2))));
}

// ---- The swap (L6) ------------------------------------------------------------------------

#[test]
fn the_top_tokens_of_the_two_spaces_swap() {
    let mut state = first_chosen(at(-2, 0), at(2, -2), &refs(&spread()));
    let green = state.stack(at(2, -2)).top().unwrap();
    let navy = state.stack(at(0, -1)).top().unwrap();
    apply_all(&mut state, &[Action::Space(at(0, -1))]);
    assert_eq!(state.stack(at(2, -2)).tokens(), [navy]);
    assert_eq!(state.stack(at(0, -1)).tokens(), [green]);
}

#[test]
fn only_the_tops_swap_and_what_is_underneath_stays() {
    // (1,1) holds [Red, Sky] and (2,-2) holds [Green]. The Sky and the Green swap.
    let mut state = first_chosen(at(-2, 0), at(1, 1), &refs(&spread()));
    let red = state.stack(at(1, 1)).tokens()[0];
    let sky = state.stack(at(1, 1)).tokens()[1];
    let green = state.stack(at(2, -2)).top().unwrap();
    apply_all(&mut state, &[Action::Space(at(2, -2))]);
    assert_eq!(state.stack(at(1, 1)).tokens(), [red, green]);
    assert_eq!(state.stack(at(2, -2)).tokens(), [sky]);
}

#[test]
fn two_full_stacks_swap_their_tops_and_stay_full() {
    let others = [
        (at(1, 0), &[solid(Red), solid(Sky), solid(Green)][..]),
        (at(-1, 0), &[solid(Navy), solid(Yellow), solid(Red)][..]),
    ];
    let mut state = first_chosen(at(2, -2), at(1, 0), &others);
    let [a0, a1, a2]: [TokenId; 3] = state.stack(at(1, 0)).tokens().try_into().unwrap();
    let [b0, b1, b2]: [TokenId; 3] = state.stack(at(-1, 0)).tokens().try_into().unwrap();
    apply_all(&mut state, &[Action::Space(at(-1, 0))]);
    assert_eq!(state.stack(at(1, 0)).tokens(), [a0, a1, b2]);
    assert_eq!(state.stack(at(-1, 0)).tokens(), [b0, b1, a2]);
}

#[test]
fn the_purple_itself_may_be_swapped_as_the_first_choice() {
    let mut state = first_chosen(at(-2, 0), at(-2, 0), &refs(&spread()));
    let purple = state.stack(at(-2, 0)).top().unwrap();
    let green = state.stack(at(2, -2)).top().unwrap();
    apply_all(&mut state, &[Action::Space(at(2, -2))]);
    assert_eq!(state.stack(at(-2, 0)).tokens(), [green]);
    assert_eq!(state.stack(at(2, -2)).tokens(), [purple]);
}

#[test]
fn the_purple_itself_may_be_swapped_as_the_second_choice() {
    let mut state = first_chosen(at(-2, 0), at(2, -2), &refs(&spread()));
    let purple = state.stack(at(-2, 0)).top().unwrap();
    let green = state.stack(at(2, -2)).top().unwrap();
    apply_all(&mut state, &[Action::Space(at(-2, 0))]);
    assert_eq!(state.stack(at(-2, 0)).tokens(), [green]);
    assert_eq!(state.stack(at(2, -2)).tokens(), [purple]);
}

#[test]
fn the_purple_stays_the_firing_token_after_it_swaps_away() {
    let mut state = first_chosen(at(-2, 0), at(-2, 0), &refs(&spread()));
    let purple = state.stack(at(-2, 0)).top().unwrap();
    apply_all(&mut state, &[Action::Space(at(2, -2))]);
    assert_eq!(state.fired_this_turn(), [purple]);
}

#[test]
fn two_tokens_of_the_same_kind_may_be_swapped() {
    // R-30. Two Reds. The swap changes which token is where, so the token ids trade places.
    let others = [
        (at(1, 0), &[solid(Red)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let mut state = first_chosen(at(2, -2), at(1, 0), &others);
    assert!(state.legal_actions().contains(&Action::Space(at(-1, 0))));
    let red_a = state.stack(at(1, 0)).top().unwrap();
    let red_b = state.stack(at(-1, 0)).top().unwrap();
    assert_ne!(red_a, red_b);
    apply_all(&mut state, &[Action::Space(at(-1, 0))]);
    assert_eq!(state.stack(at(1, 0)).tokens(), [red_b]);
    assert_eq!(state.stack(at(-1, 0)).tokens(), [red_a]);
    assert_eq!(state.phase(), Phase::Score);
}

#[test]
fn a_swap_changes_nothing_else_on_the_board() {
    let mut state = first_chosen(at(-2, 0), at(2, -2), &refs(&spread()));
    let before = board_of(&state);
    apply_all(&mut state, &[Action::Space(at(1, 1))]);
    let after = board_of(&state);
    for index in 0..SPACE_COUNT {
        let swapped = index == at(2, -2).index() || index == at(1, 1).index();
        assert_eq!(before[index] == after[index], !swapped, "space {index}");
    }
}

#[test]
fn the_swap_ends_the_ability_and_the_swapped_tokens_are_not_fired() {
    let mut state = first_chosen(at(-2, 0), at(2, -2), &refs(&spread()));
    let purple = state.firing().unwrap();
    apply_all(&mut state, &[Action::Space(at(0, -1))]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(
        state.to_move(),
        Player::One,
        "scoring is part of the same turn"
    );
    assert_eq!(state.fired_this_turn(), [purple]);
    assert_eq!(state.firing(), None);
    assert_eq!(state.source(), None);
}

#[test]
fn a_purple_hybrid_fires_as_a_purple() {
    let mut state = after_placing(hybrid(PURPLE_GREEN), at(-2, 0), &refs(&spread()));
    apply_all(&mut state, &[Action::Fire(Purple)]);
    assert_eq!(state.phase(), Phase::PurpleFirst);
    assert_eq!(state.legal_actions().len(), 4);
}

// ---- Scoring after the swap (§4.2) --------------------------------------------------------

/// Card 1 is red, red, green in a line: Reds on (-1,0) and (0,0), a Navy on (1,0) where the
/// Green should be, a Green on (0,1), and the Purple placed on (-2,2).
fn card_1_start() -> GameState {
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Purple))
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Navy)])
        .stack(at(0, 1), &[solid(Green)])
        .hand(Player::One, &[card(1)])
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Space(at(-2, 2))]);
    state
}

#[test]
fn a_card_whose_pattern_only_exists_after_the_swap_can_be_scored() {
    let mut skipped = card_1_start();
    apply_all(&mut skipped, &[Action::Done]);
    assert_eq!(skipped.legal_actions(), [Action::Done], "no pattern yet");

    // Swapping the Navy on (1,0) with the Green on (0,1) gives (-1,0) (0,0) (1,0) = R, R, G.
    let mut state = card_1_start();
    apply_all(
        &mut state,
        &[
            Action::Fire(Purple),
            Action::Space(at(1, 0)),
            Action::Space(at(0, 1)),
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
fn a_card_whose_pattern_the_swap_destroyed_cannot_be_scored() {
    // The Green on (1,0) completes the line. Swapping it with the Navy on (0,1) breaks it.
    let start = || {
        let mut state = Position::new()
            .phase(Phase::Place)
            .held(solid(Purple))
            .stack(at(-1, 0), &[solid(Red)])
            .stack(at(0, 0), &[solid(Red)])
            .stack(at(1, 0), &[solid(Green)])
            .stack(at(0, 1), &[solid(Navy)])
            .hand(Player::One, &[card(1)])
            .build()
            .unwrap();
        apply_all(&mut state, &[Action::Space(at(-2, 2))]);
        state
    };
    let mut skipped = start();
    apply_all(&mut skipped, &[Action::Done]);
    assert_eq!(
        skipped.legal_actions(),
        [Action::Done, Action::ScoreCard(card(1))]
    );

    let mut state = start();
    apply_all(
        &mut state,
        &[
            Action::Fire(Purple),
            Action::Space(at(1, 0)),
            Action::Space(at(0, 1)),
        ],
    );
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::ScoreCard(card(1)));
}

#[test]
fn the_covered_tokens_do_not_count_after_a_swap() {
    // (1,0) holds [Green, Navy]: the Navy is on top. The Navy swaps with the Sky on (0,1), so the
    // Green is still covered, by the Sky, and the line needs the Green on top.
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Purple))
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Green), solid(Navy)])
        .stack(at(0, 1), &[solid(Sky)])
        .hand(Player::One, &[card(1)])
        .build()
        .unwrap();
    apply_all(
        &mut state,
        &[
            Action::Space(at(-2, 2)),
            Action::Fire(Purple),
            Action::Space(at(1, 0)),
            Action::Space(at(0, 1)),
        ],
    );
    assert_eq!(state.legal_actions(), [Action::Done]);
}

#[test]
fn the_fired_list_is_empty_when_the_next_turn_starts() {
    let mut state = first_chosen(at(-2, 0), at(2, -2), &refs(&spread()));
    apply_all(&mut state, &[Action::Space(at(0, -1)), Action::Done]);
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.to_move(), Player::Two);
    assert!(state.fired_this_turn().is_empty());
    assert_eq!(state.firing(), None);
    assert_eq!(state.source(), None);
}
