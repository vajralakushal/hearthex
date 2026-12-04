//! The Sky ability of `RULES.md` §5, §5.2, §5.3 and §7 (R-14, R-15, R-16, R-20, R-29, R-32): when
//! `Fire(Sky)` is offered, the pull of exactly 3 tokens, the choice of which kind to keep, what goes
//! back in the bag, where the kept token may go, and how a Sky with few tokens in the bag brings in
//! the extras and triggers the end. Every test starts from a hand-made position.
//!
//! Coordinates are written out by hand from the diagram in `README.md`, whose six touching hexes
//! of `(q, r)` are `(q+1, r)`, `(q-1, r)`, `(q, r+1)`, `(q, r-1)`, `(q+1, r-1)`, `(q-1, r+1)`.
//!
//! Pulls are random. A test that needs a particular token tries `Position::seed` values 0, 1, 2,
//! ... until the pull comes out right (`find_seed`). A test that needs the three pulled tokens to
//! be known puts exactly those three in the bag.

#[path = "common/sketch.rs"]
mod sketch;

use hearthex_core::{
    Action, Color, GameState, IllegalAction, Phase, Player, Position, SpaceId, TokenId, TokenKind,
    SPACE_COUNT, TOKEN_KIND_COUNT,
};
use sketch::{apply_all, at, card, solid};
use Color::{Green, Navy, Purple, Red, Sky, Yellow};

const YELLOW_RED: usize = 0;
const YELLOW_SKY: usize = 1;
const RED_GREEN: usize = 2;
const NAVY_PURPLE: usize = 3;
const SKY_NAVY: usize = 4;
const PURPLE_GREEN: usize = 5;

/// How many seeds a test tries before it gives up looking for the pulls it needs.
const SEED_BOUND: u64 = 2_000;

fn hybrid(position: usize) -> TokenKind {
    TokenKind::hybrid(position).expect("there are 6 hybrids")
}

fn every_kind() -> Vec<TokenKind> {
    (0..TOKEN_KIND_COUNT)
        .filter_map(TokenKind::from_index)
        .collect()
}

fn spaces(list: &[SpaceId]) -> Vec<Action> {
    let mut actions: Vec<Action> = list.iter().map(|&s| Action::Space(s)).collect();
    actions.sort_by_key(|a| a.index());
    actions
}

/// Every space of the board except `left_out`, as `Space` actions in numbering order.
fn every_space_except(left_out: &[SpaceId]) -> Vec<Action> {
    let all: Vec<SpaceId> = (0..SPACE_COUNT)
        .filter_map(SpaceId::new)
        .filter(|s| !left_out.contains(s))
        .collect();
    spaces(&all)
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

/// A copy of `state` after `actions`, which must all be legal.
fn after(state: &GameState, actions: &[Action]) -> GameState {
    let mut copy = state.clone();
    apply_all(&mut copy, actions);
    copy
}

/// The ids in `lists`, put together and sorted.
fn sorted_ids(lists: &[&[TokenId]]) -> Vec<TokenId> {
    let mut ids: Vec<TokenId> = lists.iter().flat_map(|l| l.iter().copied()).collect();
    ids.sort();
    ids
}

/// How many tokens are on the board, in the bag, in the extras and in hand, all together (L1).
fn tokens_everywhere(state: &GameState) -> usize {
    let on_board: usize = board_of(state).iter().map(Vec::len).sum();
    on_board + state.bag().len() + state.extras().len() + state.held().len()
}

/// The `PickToken` actions the state offers.
fn picks(state: &GameState) -> Vec<Action> {
    state
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::PickToken(_)))
        .collect()
}

/// The first state `build` makes, over seeds 0, 1, 2, ..., that `wanted` accepts.
fn find_seed(build: impl Fn(u64) -> GameState, wanted: impl Fn(&GameState) -> bool) -> GameState {
    (0..SEED_BOUND)
        .map(build)
        .find(|state| wanted(state))
        .unwrap_or_else(|| panic!("no seed below {SEED_BOUND} pulls the tokens the test needs"))
}

/// Player One holds `firing`, places it on `place_at`, and is now in `Phase::AfterPlace`.
/// `others` are the stacks already on the board. The bag is the default: every token not on the
/// board, in hand or in the extras.
fn placed_with_seed(
    seed: u64,
    firing: TokenKind,
    place_at: SpaceId,
    others: &[(SpaceId, &[TokenKind])],
) -> GameState {
    let mut position = Position::new().phase(Phase::Place).held(firing).seed(seed);
    for &(space, kinds) in others {
        position = position.stack(space, kinds);
    }
    let mut state = position.build().expect("a valid position");
    apply_all(&mut state, &[Action::Space(place_at)]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    state
}

fn after_placing(
    firing: TokenKind,
    place_at: SpaceId,
    others: &[(SpaceId, &[TokenKind])],
) -> GameState {
    placed_with_seed(0, firing, place_at, others)
}

/// A position with exactly this `bag`, `extras`, token in hand and stacks. The 42 tokens have to
/// be somewhere (law L1), so every token not named is parked on the board, three to a space, on
/// spaces that are neither in `on_board` nor in `keep_empty`. With a held token the phase is
/// `Place`.
fn parked_position(
    bag: &[TokenKind],
    extras: &[TokenKind],
    held: Option<TokenKind>,
    on_board: &[(SpaceId, &[TokenKind])],
    keep_empty: &[SpaceId],
) -> Position {
    let mut leftover: Vec<TokenKind> = TokenId::all().map(TokenId::kind).collect();
    let named = bag
        .iter()
        .chain(extras)
        .chain(held.iter())
        .chain(on_board.iter().flat_map(|(_, kinds)| kinds.iter()));
    for kind in named {
        let at = leftover
            .iter()
            .position(|k| k == kind)
            .expect("each named token exists");
        leftover.remove(at);
    }
    let used: Vec<SpaceId> = keep_empty
        .iter()
        .copied()
        .chain(on_board.iter().map(|&(space, _)| space))
        .collect();
    let parking: Vec<SpaceId> = (0..SPACE_COUNT)
        .filter_map(SpaceId::new)
        .filter(|space| !used.contains(space))
        .collect();
    assert!(
        leftover.len() <= 3 * parking.len(),
        "{} tokens do not fit on {} spaces",
        leftover.len(),
        parking.len()
    );

    let mut position = Position::new().bag(bag).extras(extras);
    if let Some(kind) = held {
        position = position.phase(Phase::Place).held(kind);
    }
    for &(space, kinds) in on_board {
        position = position.stack(space, kinds);
    }
    for (space, kinds) in parking.into_iter().zip(leftover.chunks(3)) {
        position = position.stack(space, kinds);
    }
    position
}

/// The spaces left empty by [`placed_sky`], so there is room to place and the Sky has neighbours.
fn empty_spaces() -> Vec<SpaceId> {
    vec![at(0, 0), at(1, 0), at(2, 0)]
}

/// Player One holds a solid Sky and places it on (0,0). The bag holds exactly `bag`, the extras
/// are `extras`, and every other token is parked on the board. The state is in `AfterPlace`.
fn placed_sky(bag: &[TokenKind], extras: &[TokenKind]) -> GameState {
    let mut state = parked_position(bag, extras, Some(solid(Sky)), &[], &empty_spaces())
        .build()
        .expect("a valid position");
    apply_all(&mut state, &[Action::Space(at(0, 0))]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    state
}

/// The same, then `Fire(Sky)`: now in `Phase::SkyPick`.
fn fired_sky(bag: &[TokenKind], extras: &[TokenKind]) -> GameState {
    let mut state = placed_sky(bag, extras);
    apply_all(&mut state, &[Action::Fire(Sky)]);
    assert_eq!(state.phase(), Phase::SkyPick);
    state
}

fn all_extras() -> Vec<TokenKind> {
    Color::ALL.map(solid).to_vec()
}

// ---- When Fire(Sky) is offered (§5.3) -------------------------------------------------------

#[test]
fn a_solid_sky_offers_fire_sky_with_or_without_neighbours() {
    let alone = after_placing(solid(Sky), at(0, 0), &[]);
    assert_eq!(alone.legal_actions(), [Action::Done, Action::Fire(Sky)]);

    let beside = after_placing(solid(Sky), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(beside.legal_actions(), [Action::Done, Action::Fire(Sky)]);
}

#[test]
fn the_yellow_sky_hybrid_offers_both_fire_yellow_and_fire_sky_with_or_without_neighbours() {
    for others in [
        &[][..],
        &[(at(1, 0), &[solid(Navy)][..])][..],
        &[(at(1, 0), &[solid(Yellow)][..])][..],
    ] {
        let state = after_placing(hybrid(YELLOW_SKY), at(0, 0), others);
        assert_eq!(
            state.legal_actions(),
            [Action::Done, Action::Fire(Yellow), Action::Fire(Sky)],
            "{others:?}"
        );
    }
}

#[test]
fn the_sky_navy_hybrid_offers_fire_sky_always_and_fire_navy_only_with_something_to_move() {
    // Alone, a Navy has nothing to move, but a Sky always has something to do.
    let alone = after_placing(hybrid(SKY_NAVY), at(0, 0), &[]);
    assert_eq!(alone.legal_actions(), [Action::Done, Action::Fire(Sky)]);

    let beside = after_placing(hybrid(SKY_NAVY), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(
        beside.legal_actions(),
        [Action::Done, Action::Fire(Sky), Action::Fire(Navy)]
    );
}

#[test]
fn a_token_without_sky_never_offers_fire_sky() {
    let without_sky = [
        solid(Yellow),
        solid(Red),
        solid(Navy),
        solid(Purple),
        solid(Green),
        hybrid(YELLOW_RED),
        hybrid(RED_GREEN),
        hybrid(NAVY_PURPLE),
        hybrid(PURPLE_GREEN),
    ];
    for kind in without_sky {
        let state = after_placing(kind, at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
        assert!(!state.legal_actions().contains(&Action::Fire(Sky)));
        assert_rejected_and_unchanged(&state, Action::Fire(Sky));
    }
}

#[test]
fn fire_sky_is_rejected_when_nothing_has_just_been_placed() {
    let at_start = Position::new().build().unwrap();
    assert_rejected_and_unchanged(&at_start, Action::Fire(Sky));

    let holding = Position::new()
        .phase(Phase::Place)
        .held(solid(Sky))
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&holding, Action::Fire(Sky));

    let scoring = Position::new()
        .phase(Phase::Score)
        .stack(at(0, 0), &[solid(Sky)])
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&scoring, Action::Fire(Sky));
}

// ---- Firing: the pull of 3 (§5, §5.2) --------------------------------------------------------

#[test]
fn firing_marks_the_sky_fired_and_puts_exactly_three_bag_tokens_in_hand() {
    let mut state = after_placing(solid(Sky), at(0, 0), &[]);
    let sky = top(&state, at(0, 0));
    let bag_before = state.bag().to_vec();
    let extras_before = state.extras().to_vec();
    let board_before = board_of(&state);
    assert_eq!(bag_before.len(), 35);
    assert!(state.fired_this_turn().is_empty());

    apply_all(&mut state, &[Action::Fire(Sky)]);

    assert_eq!(state.fired_this_turn(), [sky]);
    assert_eq!(state.held().len(), 3);
    assert!(
        state.held().iter().all(|t| bag_before.contains(t)),
        "the tokens in hand came from the bag"
    );
    assert_eq!(state.bag().len(), 32);
    assert!(state.held().iter().all(|t| !state.bag().contains(t)));
    assert_eq!(
        state.extras(),
        extras_before,
        "a bag of 3 or more leaves the extras alone"
    );
    assert_eq!(board_of(&state), board_before, "firing moves nothing");
    assert_eq!(state.phase(), Phase::SkyPick);
    assert_eq!(state.to_move(), Player::One);
    assert!(!state.end_triggered(), "32 tokens are left in the bag");
    assert_eq!(tokens_everywhere(&state), 42);
}

#[test]
fn the_three_pulled_tokens_are_distinct_tokens() {
    for seed in 0..50 {
        let mut state = placed_with_seed(seed, solid(Sky), at(0, 0), &[]);
        apply_all(&mut state, &[Action::Fire(Sky)]);
        let ids = sorted_ids(&[state.held()]);
        let mut unique = ids.clone();
        unique.dedup();
        assert_eq!(ids, unique, "seed {seed}");
    }
}

#[test]
fn firing_the_yellow_sky_hybrid_as_a_sky_marks_it_fired_and_pulls_three() {
    let mut state = after_placing(hybrid(YELLOW_SKY), at(0, 0), &[]);
    let hybrid_token = top(&state, at(0, 0));
    apply_all(&mut state, &[Action::Fire(Sky)]);
    assert_eq!(state.fired_this_turn(), [hybrid_token]);
    assert_eq!(state.held().len(), 3);
    assert_eq!(state.phase(), Phase::SkyPick);
}

#[test]
fn firing_the_sky_navy_hybrid_as_a_sky_pulls_three_and_as_a_navy_does_not() {
    let others = [(at(1, 0), &[solid(Navy)][..])];
    let start = after_placing(hybrid(SKY_NAVY), at(0, 0), &others);
    let as_sky = after(&start, &[Action::Fire(Sky)]);
    assert_eq!(as_sky.phase(), Phase::SkyPick);
    assert_eq!(as_sky.held().len(), 3);

    let as_navy = after(&start, &[Action::Fire(Navy)]);
    assert_eq!(as_navy.phase(), Phase::NavyFirstSource);
    assert!(as_navy.held().is_empty());
}

// ---- The choice: which kind to keep ----------------------------------------------------------

#[test]
fn three_different_kinds_give_three_choices() {
    let state = fired_sky(&[solid(Red), solid(Navy), solid(Green)], &all_extras());
    assert_eq!(
        state.legal_actions(),
        [
            Action::PickToken(solid(Red)),
            Action::PickToken(solid(Navy)),
            Action::PickToken(solid(Green)),
        ]
    );

    // A hybrid is a kind of its own, apart from either of its colors.
    let with_hybrid = fired_sky(
        &[hybrid(RED_GREEN), solid(Red), solid(Green)],
        &all_extras(),
    );
    assert_eq!(
        with_hybrid.legal_actions(),
        [
            Action::PickToken(solid(Red)),
            Action::PickToken(solid(Green)),
            Action::PickToken(hybrid(RED_GREEN)),
        ]
    );
}

#[test]
fn two_tokens_of_the_same_kind_give_two_choices() {
    let state = fired_sky(&[solid(Red), solid(Red), solid(Navy)], &all_extras());
    assert_eq!(
        state.legal_actions(),
        [
            Action::PickToken(solid(Red)),
            Action::PickToken(solid(Navy))
        ]
    );
}

#[test]
fn three_tokens_of_the_same_kind_give_one_choice() {
    let state = fired_sky(&[solid(Red), solid(Red), solid(Red)], &all_extras());
    assert_eq!(state.legal_actions(), [Action::PickToken(solid(Red))]);
}

#[test]
fn a_kind_that_is_not_held_is_rejected_and_so_is_everything_else() {
    let state = fired_sky(&[solid(Red), solid(Red), solid(Navy)], &all_extras());
    for kind in every_kind() {
        if kind != solid(Red) && kind != solid(Navy) {
            assert_rejected_and_unchanged(&state, Action::PickToken(kind));
        }
    }
    assert_rejected_and_unchanged(&state, Action::Done);
    assert_rejected_and_unchanged(&state, Action::Pull);
    for color in Color::ALL {
        assert_rejected_and_unchanged(&state, Action::Fire(color));
    }
    for index in 0..SPACE_COUNT {
        let space = SpaceId::new(index).unwrap();
        assert_rejected_and_unchanged(&state, Action::Space(space));
    }
    assert_eq!(picks(&state).len(), state.legal_actions().len());
}

#[test]
fn pick_token_is_rejected_outside_the_sky_pick() {
    let placed = placed_sky(&[solid(Red), solid(Red), solid(Navy)], &all_extras());
    assert_rejected_and_unchanged(&placed, Action::PickToken(solid(Red)));
    let holding = Position::new()
        .phase(Phase::Place)
        .held(solid(Red))
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&holding, Action::PickToken(solid(Red)));
}

#[test]
fn after_picking_one_token_of_that_kind_is_held_and_the_other_two_are_back_in_the_bag() {
    let start = fired_sky(&[solid(Red), solid(Red), solid(Navy)], &all_extras());
    let pulled = sorted_ids(&[start.held()]);
    let reds: Vec<TokenId> = pulled
        .iter()
        .copied()
        .filter(|t| t.kind() == solid(Red))
        .collect();
    let navy: Vec<TokenId> = pulled
        .iter()
        .copied()
        .filter(|t| t.kind() == solid(Navy))
        .collect();
    assert_eq!((reds.len(), navy.len()), (2, 1));
    let bag_before = start.bag().to_vec();

    // Picking Red keeps one Red, the one with the lowest id, and returns the other Red and the Navy.
    let picked_red = after(&start, &[Action::PickToken(solid(Red))]);
    assert_eq!(picked_red.held(), [reds[0]]);
    assert_eq!(picked_red.phase(), Phase::Place);
    assert_eq!(picked_red.bag().len(), bag_before.len() + 2);
    assert_eq!(
        sorted_ids(&[picked_red.bag()]),
        sorted_ids(&[&bag_before, &[reds[1], navy[0]]])
    );
    assert_eq!(picked_red.extras(), start.extras());
    assert_eq!(tokens_everywhere(&picked_red), 42);

    // Picking Navy keeps the Navy and returns both Reds.
    let picked_navy = after(&start, &[Action::PickToken(solid(Navy))]);
    assert_eq!(picked_navy.held(), [navy[0]]);
    assert_eq!(
        sorted_ids(&[picked_navy.bag()]),
        sorted_ids(&[&bag_before, &reds])
    );
}

#[test]
fn picking_from_three_of_one_kind_keeps_the_lowest_id() {
    let start = fired_sky(&[solid(Red), solid(Red), solid(Red)], &all_extras());
    let lowest = *sorted_ids(&[start.held()]).first().unwrap();
    let state = after(&start, &[Action::PickToken(solid(Red))]);
    assert_eq!(state.held(), [lowest]);
    assert_eq!(
        state.bag().len(),
        2,
        "the bag was emptied, and two went back"
    );
    assert_eq!(tokens_everywhere(&state), 42);
}

// ---- Placing the kept token (§5, §5.2) -------------------------------------------------------

#[test]
fn the_legal_places_are_every_space_with_room_including_the_skys_own() {
    // (0,0) holds the Sky alone, (1,0) is full, (2,0) holds two tokens, (-1,0) holds one.
    let others = [
        (at(1, 0), &[solid(Red), solid(Navy), solid(Purple)][..]),
        (at(2, 0), &[solid(Red), solid(Navy)][..]),
        (at(-1, 0), &[solid(Green)][..]),
    ];
    let mut state = after_placing(solid(Sky), at(0, 0), &others);
    apply_all(&mut state, &[Action::Fire(Sky)]);
    let first_pick = picks(&state)[0];
    apply_all(&mut state, &[first_pick]);

    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.legal_actions(), every_space_except(&[at(1, 0)]));
    assert!(state.legal_actions().contains(&Action::Space(at(0, 0))));
    assert_rejected_and_unchanged(&state, Action::Space(at(1, 0)));
}

#[test]
fn a_full_stack_is_not_a_legal_place_even_when_the_sky_is_on_it() {
    // (0,0) holds [Red, Navy, Sky]: the Sky was placed on a stack of two.
    let mut state = after_placing(
        solid(Sky),
        at(0, 0),
        &[(at(0, 0), &[solid(Red), solid(Navy)])],
    );
    apply_all(&mut state, &[Action::Fire(Sky)]);
    let first_pick = picks(&state)[0];
    apply_all(&mut state, &[first_pick]);
    assert_eq!(state.legal_actions(), every_space_except(&[at(0, 0)]));
}

#[test]
fn done_pull_fire_and_picks_are_not_legal_while_placing_the_kept_token() {
    let mut state = fired_sky(&[solid(Red), solid(Navy), solid(Green)], &all_extras());
    apply_all(&mut state, &[Action::PickToken(solid(Red))]);
    assert_eq!(state.phase(), Phase::Place);

    assert_rejected_and_unchanged(&state, Action::Done);
    assert_rejected_and_unchanged(&state, Action::Pull);
    assert_rejected_and_unchanged(&state, Action::PickToken(solid(Navy)));
    for color in Color::ALL {
        assert_rejected_and_unchanged(&state, Action::Fire(color));
    }
    assert!(state
        .legal_actions()
        .iter()
        .all(|a| matches!(a, Action::Space(_))));
}

#[test]
fn placing_the_kept_token_goes_straight_to_score_and_it_is_not_fired() {
    // Whatever kind is kept, nothing is on offer to fire afterwards, though plenty of tokens
    // (parked all round) touch it.
    for kind in every_kind() {
        let mut state = fired_sky(&[kind, solid(Navy), solid(Navy)], &all_extras());
        let sky = top(&state, at(0, 0));
        apply_all(&mut state, &[Action::PickToken(kind)]);
        let kept = state.held()[0];
        assert_eq!(kept.kind(), kind);

        apply_all(&mut state, &[Action::Space(at(1, 0))]);

        assert_eq!(state.stack(at(1, 0)).tokens(), [kept], "{kind:?}");
        assert_eq!(state.phase(), Phase::Score, "{kind:?}");
        assert_eq!(state.to_move(), Player::One);
        assert_eq!(state.firing(), None, "{kind:?}");
        assert!(state.held().is_empty());
        assert_eq!(
            state.fired_this_turn(),
            [sky],
            "{kind:?}: the placed token must not be marked fired"
        );
        assert_eq!(state.legal_actions(), [Action::Done], "{kind:?}");
        for color in Color::ALL {
            assert_rejected_and_unchanged(&state, Action::Fire(color));
        }
    }
}

#[test]
fn a_yellow_sky_or_green_placed_by_a_sky_beside_other_tokens_cannot_fire() {
    // The Sky on (0,0) fired. The kept token goes on (1,0), beside the fired Sky and a Navy on
    // (2,0). The same token placed from a normal pull would offer Fire there.
    for kind in [
        solid(Yellow),
        solid(Sky),
        solid(Green),
        hybrid(YELLOW_SKY),
        hybrid(SKY_NAVY),
    ] {
        let normal = after_placing(
            kind,
            at(1, 0),
            &[(at(0, 0), &[solid(Red)]), (at(2, 0), &[solid(Navy)])],
        );
        assert!(!fire_actions(&normal).is_empty(), "{kind:?}: control case");

        let mut state = parked_position(
            &[kind, solid(Navy), solid(Navy)],
            &all_extras(),
            Some(solid(Sky)),
            &[(at(2, 0), &[solid(Navy)])],
            &[at(0, 0), at(1, 0)],
        )
        .build()
        .unwrap();
        apply_all(
            &mut state,
            &[
                Action::Space(at(0, 0)),
                Action::Fire(Sky),
                Action::PickToken(kind),
                Action::Space(at(1, 0)),
            ],
        );
        assert_eq!(state.phase(), Phase::Score, "{kind:?}");
        assert!(fire_actions(&state).is_empty(), "{kind:?}");
        assert_eq!(state.fired_this_turn().len(), 1, "{kind:?}");
    }
}

#[test]
fn the_kept_token_can_go_on_top_of_the_sky_itself() {
    let mut state = fired_sky(&[solid(Red), solid(Navy), solid(Green)], &all_extras());
    let sky = top(&state, at(0, 0));
    apply_all(
        &mut state,
        &[Action::PickToken(solid(Navy)), Action::Space(at(0, 0))],
    );
    let kept = top(&state, at(0, 0));
    assert_eq!(state.stack(at(0, 0)).tokens(), [sky, kept]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.fired_this_turn(), [sky]);
}

// ---- A Sky fired by a Green, or in a chain (R-15) ---------------------------------------------

/// Player One holds a Green and places it on (0,0). The `others` are on the board.
fn green_placed(others: &[(SpaceId, &[TokenKind])]) -> GameState {
    after_placing(solid(Green), at(0, 0), others)
}

#[test]
fn a_green_with_only_a_sky_beside_it_may_fire_it() {
    let state = green_placed(&[(at(1, 0), &[solid(Sky)])]);
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Green)]);
}

#[test]
fn a_green_may_target_every_kind_of_adjacent_top_token() {
    let mut state = green_placed(&[
        (at(1, 0), &[solid(Sky)]),
        (at(-1, 0), &[hybrid(YELLOW_SKY)]),
        (at(0, 1), &[hybrid(SKY_NAVY)]),
        (at(0, -1), &[solid(Yellow)]),
    ]);
    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(
        state.legal_actions(),
        spaces(&[at(1, 0), at(-1, 0), at(0, 1), at(0, -1)])
    );
}

#[test]
fn a_green_firing_a_solid_sky_pulls_three_and_the_chain_ends_there() {
    let mut state = green_placed(&[(at(1, 0), &[solid(Sky)])]);
    let green = top(&state, at(0, 0));
    let sky = top(&state, at(1, 0));
    let bag_before = state.bag().to_vec();

    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(state.legal_actions(), spaces(&[at(1, 0)]));
    apply_all(&mut state, &[Action::Space(at(1, 0))]);

    // The Sky fires at once: no choice of ability for a solid token.
    assert_eq!(state.phase(), Phase::SkyPick);
    assert_eq!(state.fired_this_turn(), [green, sky]);
    assert_eq!(state.held().len(), 3);
    assert!(state.held().iter().all(|t| bag_before.contains(t)));
    assert_eq!(
        state.bag().len(),
        31,
        "34 were in the bag, and the Sky took 3"
    );
    assert_rejected_and_unchanged(&state, Action::Done);

    // The kept token may be placed anywhere, and then the turn goes to scoring: the chain is over.
    let first_pick = picks(&state)[0];
    apply_all(&mut state, &[first_pick]);
    apply_all(&mut state, &[Action::Space(at(2, 0))]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.fired_this_turn(), [green, sky]);
    assert_eq!(state.firing(), None);
}

#[test]
fn a_green_targeting_the_sky_navy_hybrid_is_asked_which_ability_and_both_are_offered() {
    let others = [
        (at(1, 0), &[hybrid(SKY_NAVY)][..]),
        (at(2, 0), &[solid(Red)][..]),
    ];
    let mut start = green_placed(&others);
    apply_all(&mut start, &[Action::Fire(Green), Action::Space(at(1, 0))]);
    assert_eq!(start.phase(), Phase::GreenAbility);
    assert_eq!(
        start.legal_actions(),
        [Action::Fire(Sky), Action::Fire(Navy)]
    );
    assert_rejected_and_unchanged(&start, Action::Fire(Yellow));

    let as_sky = after(&start, &[Action::Fire(Sky)]);
    assert_eq!(as_sky.phase(), Phase::SkyPick);
    assert_eq!(as_sky.held().len(), 3);

    let as_navy = after(&start, &[Action::Fire(Navy)]);
    assert_eq!(as_navy.phase(), Phase::NavyFirstSource);
    assert!(as_navy.held().is_empty());
}

#[test]
fn a_green_targeting_the_yellow_sky_hybrid_is_offered_both_abilities() {
    let mut state = green_placed(&[(at(1, 0), &[hybrid(YELLOW_SKY)])]);
    apply_all(&mut state, &[Action::Fire(Green), Action::Space(at(1, 0))]);
    assert_eq!(state.phase(), Phase::GreenAbility);
    assert_eq!(
        state.legal_actions(),
        [Action::Fire(Yellow), Action::Fire(Sky)]
    );

    let as_sky = after(&state, &[Action::Fire(Sky)]);
    assert_eq!(as_sky.phase(), Phase::SkyPick);
    let as_yellow = after(&state, &[Action::Fire(Yellow)]);
    assert_eq!(as_yellow.phase(), Phase::Place);
    assert_eq!(as_yellow.held().len(), 1);
}

#[test]
fn a_yellow_pulling_a_sky_can_fire_it() {
    let start = find_seed(
        |seed| placed_with_seed(seed, solid(Yellow), at(0, 0), &[]),
        |s| after(s, &[Action::Fire(Yellow)]).held()[0].kind() == solid(Sky),
    );
    let yellow = top(&start, at(0, 0));
    let mut state = after(&start, &[Action::Fire(Yellow), Action::Space(at(1, 0))]);
    let sky = top(&state, at(1, 0));
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Sky)]);

    apply_all(&mut state, &[Action::Fire(Sky)]);
    assert_eq!(state.phase(), Phase::SkyPick);
    assert_eq!(state.fired_this_turn(), [yellow, sky]);
    assert_eq!(state.held().len(), 3);
}

#[test]
fn a_sky_that_fired_cannot_be_fired_again_by_a_green_the_sky_kept() {
    // The Sky on (1,0) fires. The kept token is a Green, placed on (0,0), touching the fired Sky.
    let mut state = parked_position(
        &[solid(Green), solid(Green), solid(Green)],
        &all_extras(),
        Some(solid(Sky)),
        &[],
        &[at(0, 0), at(1, 0), at(2, 0)],
    )
    .build()
    .unwrap();
    apply_all(
        &mut state,
        &[
            Action::Space(at(1, 0)),
            Action::Fire(Sky),
            Action::PickToken(solid(Green)),
            Action::Space(at(0, 0)),
        ],
    );
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.legal_actions(), [Action::Done]);
}

// ---- The bag runs low (§7, R-29) ---------------------------------------------------------------

/// Play the rest of the turn after a Sky fired: keep the first kind offered, place it on the first
/// space offered, and finish the score phase.
fn finish_turn(state: &GameState) -> GameState {
    let mut state = state.clone();
    let first_pick = picks(&state)[0];
    apply_all(&mut state, &[first_pick]);
    let first_space = state.legal_actions()[0];
    apply_all(&mut state, &[first_space]);
    assert_eq!(state.phase(), Phase::Score);
    apply_all(&mut state, &[Action::Done]);
    state
}

#[test]
fn with_exactly_three_in_the_bag_the_sky_pulls_them_and_the_end_triggers() {
    let bag = [solid(Red), solid(Navy), solid(Green)];
    let before = placed_sky(&bag, &all_extras());
    assert!(!before.end_triggered());
    let extras_before = before.extras().to_vec();
    let bag_before = before.bag().to_vec();

    let state = after(&before, &[Action::Fire(Sky)]);

    assert!(state.bag().is_empty(), "the Sky took all three");
    assert!(state.end_triggered(), "the bag was emptied");
    assert_eq!(state.extras(), extras_before, "the extras were not needed");
    assert_eq!(
        sorted_ids(&[state.held()]),
        sorted_ids(&[&bag_before]),
        "the three in hand are exactly the three that were in the bag"
    );
    assert_eq!(state.phase(), Phase::SkyPick);

    // Two go back, but the end stays triggered.
    let picked = after(&state, &[Action::PickToken(solid(Navy))]);
    assert_eq!(picked.bag().len(), 2);
    assert!(picked.end_triggered());
    assert_eq!(tokens_everywhere(&picked), 42);
}

#[test]
fn with_exactly_three_in_the_bag_the_opponent_gets_the_last_chance_after_this_turn() {
    let bag = [solid(Red), solid(Navy), solid(Green)];
    let fired = fired_sky(&bag, &all_extras());
    let mut state = finish_turn(&fired);

    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Player::Two);
    assert_eq!(
        state.bag().len(),
        2,
        "the two returned tokens stay in the bag"
    );
    assert!(!state.legal_actions().contains(&Action::Pull));
    apply_all(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
}

#[test]
fn with_fewer_than_three_in_the_bag_the_six_extras_go_in_first_and_the_end_triggers() {
    let bags: [&[TokenKind]; 3] = [&[solid(Red), solid(Purple)], &[solid(Red)], &[]];
    for bag in bags {
        let before = placed_sky(bag, &all_extras());
        let extras_before = before.extras().to_vec();
        assert_eq!(extras_before.len(), 6);
        let everything = sorted_ids(&[before.bag(), &extras_before]);

        let state = after(&before, &[Action::Fire(Sky)]);

        assert!(state.extras().is_empty(), "{} in the bag", bag.len());
        assert!(state.end_triggered(), "{} in the bag", bag.len());
        assert_eq!(state.held().len(), 3);
        assert_eq!(state.bag().len(), bag.len() + 6 - 3);
        assert_eq!(
            sorted_ids(&[state.bag(), state.held()]),
            everything,
            "{} in the bag: the pull is from the old bag and the six extras together",
            bag.len()
        );
        assert_eq!(state.phase(), Phase::SkyPick);
        assert_eq!(tokens_everywhere(&state), 42);
    }
}

#[test]
fn bringing_in_the_extras_is_what_triggers_the_end_when_the_bag_was_not_empty() {
    // Nothing had triggered the end: the bag held tokens. Only the Sky's need for the extras does.
    for bag in [&[solid(Red), solid(Purple)][..], &[solid(Red)][..]] {
        let before = placed_sky(bag, &all_extras());
        assert!(!before.end_triggered(), "{} in the bag", bag.len());
        let state = after(&before, &[Action::Fire(Sky)]);
        assert!(state.end_triggered(), "{} in the bag", bag.len());
        assert!(
            !state.bag().is_empty(),
            "the end did not come from an empty bag"
        );
    }
}

#[test]
fn a_sky_that_brings_in_the_extras_ends_the_game_after_this_turn_with_a_bag_that_is_not_empty() {
    let fired = fired_sky(&[solid(Red), solid(Purple)], &all_extras());
    let state = finish_turn(&fired);
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Player::Two);
    assert_eq!(state.bag().len(), 8 - 3 + 2);
    assert!(!state.legal_actions().contains(&Action::Pull));
}

#[test]
fn with_four_in_the_bag_nothing_triggers_and_the_extras_stay_put() {
    let bag = [solid(Red), solid(Red), solid(Navy), solid(Green)];
    let before = placed_sky(&bag, &all_extras());
    let extras_before = before.extras().to_vec();
    let state = after(&before, &[Action::Fire(Sky)]);
    assert_eq!(state.bag().len(), 1);
    assert_eq!(state.held().len(), 3);
    assert!(!state.end_triggered());
    assert_eq!(state.extras(), extras_before);

    let picked = after(&state, &[picks(&state)[0]]);
    assert_eq!(picked.bag().len(), 3, "two went back");
    assert!(!picked.end_triggered());
    assert_eq!(picked.extras(), extras_before);
}

#[test]
fn the_turns_own_pull_that_empties_the_bag_then_a_sky_brings_in_the_extras() {
    // The bag holds only a Sky. The turn's pull takes it (triggering the end), and the Sky fires
    // with an empty bag: the extras go in and three are pulled from them.
    let extras = all_extras();
    let mut state = parked_position(&[solid(Sky)], &extras, None, &[], &empty_spaces())
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Pull]);
    assert!(state.end_triggered());
    assert!(state.bag().is_empty());
    apply_all(&mut state, &[Action::Space(at(0, 0)), Action::Fire(Sky)]);
    assert!(state.extras().is_empty());
    assert_eq!(state.bag().len(), 3);
    assert_eq!(state.held().len(), 3);
    assert!(state.end_triggered());
    assert_eq!(state.phase(), Phase::SkyPick);
}

#[test]
#[should_panic(expected = "fewer than 3")]
fn a_sky_that_finds_fewer_than_three_tokens_even_with_the_extras_is_a_bug_not_a_legal_no_op() {
    // Not reachable in a real game: the extras are already used up and only 2 are in the bag.
    let mut state = parked_position(
        &[solid(Red), solid(Navy)],
        &[],
        Some(solid(Sky)),
        &[],
        &empty_spaces(),
    )
    .build()
    .unwrap();
    apply_all(&mut state, &[Action::Space(at(0, 0)), Action::Fire(Sky)]);
}

// ---- Scoring after a Sky (§4.2) ----------------------------------------------------------------

#[test]
fn a_card_whose_pattern_exists_after_a_sky_placement_can_be_scored() {
    // Card 1 is red, red, green in a line: Reds on (-1,0) and (0,0). The Sky goes on (0,-2), and the
    // kept Green goes on (1,0).
    let build = || {
        parked_position(
            &[solid(Green), solid(Navy), solid(Navy)],
            &all_extras(),
            Some(solid(Sky)),
            &[(at(-1, 0), &[solid(Red)]), (at(0, 0), &[solid(Red)])],
            &[at(0, -2), at(1, 0)],
        )
        .hand(Player::One, &[card(1)])
        .build()
        .unwrap()
    };
    let to_pick = [Action::Space(at(0, -2)), Action::Fire(Sky)];

    // Placing the Green somewhere else does not make the line.
    let mut elsewhere = build();
    apply_all(&mut elsewhere, &to_pick);
    apply_all(
        &mut elsewhere,
        &[Action::PickToken(solid(Green)), Action::Space(at(0, -2))],
    );
    assert_eq!(elsewhere.legal_actions(), [Action::Done]);

    let mut state = build();
    apply_all(&mut state, &to_pick);
    apply_all(
        &mut state,
        &[Action::PickToken(solid(Green)), Action::Space(at(1, 0))],
    );
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(
        state.legal_actions(),
        [Action::Done, Action::ScoreCard(card(1))]
    );
    apply_all(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.scored(Player::One), [card(1)]);
}
