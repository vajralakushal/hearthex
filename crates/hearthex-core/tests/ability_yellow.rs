//! The Yellow ability of `RULES.md` §5, §5.2, §5.3 and §7 (R-14, R-15, R-20, R-23, R-32): when
//! `Fire(Yellow)` is offered, what the pull and the placing that follow do, what happens when the
//! bag is empty, and how the end of the game is triggered. Every test starts from a hand-made
//! position.
//!
//! Coordinates are written out by hand from the diagram in `README.md`, whose six touching hexes
//! of `(q, r)` are `(q+1, r)`, `(q-1, r)`, `(q, r+1)`, `(q, r-1)`, `(q+1, r-1)`, `(q-1, r+1)`.
//!
//! Pulls are random. A test that needs a particular token tries `Position::seed` values 0, 1, 2,
//! ... until the pull comes out right (`find_seed`). A test that needs every pull to be the same
//! puts only that kind in the bag, or in the extras when the bag is empty.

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

/// How many seeds a test tries before it gives up looking for the pulls it needs.
const SEED_BOUND: u64 = 2_000;

fn hybrid(position: usize) -> TokenKind {
    TokenKind::hybrid(position).expect("there are 6 hybrids")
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

/// The only token in hand.
fn held(state: &GameState) -> TokenId {
    assert_eq!(state.held().len(), 1, "exactly one token is in hand");
    state.held()[0]
}

/// A copy of `state` after `actions`, which must all be legal.
fn after(state: &GameState, actions: &[Action]) -> GameState {
    let mut copy = state.clone();
    apply_all(&mut copy, actions);
    copy
}

/// The first state `build` makes, over seeds 0, 1, 2, ..., that `wanted` accepts. `wanted` plays
/// ahead on a copy to see which tokens the seed will pull.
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

// ---- When Fire(Yellow) is offered (§5.3) ---------------------------------------------------

#[test]
fn a_solid_yellow_offers_fire_yellow_with_or_without_neighbours() {
    let alone = after_placing(solid(Yellow), at(0, 0), &[]);
    assert_eq!(alone.legal_actions(), [Action::Done, Action::Fire(Yellow)]);

    let beside = after_placing(solid(Yellow), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(beside.legal_actions(), [Action::Done, Action::Fire(Yellow)]);
}

#[test]
fn the_yellow_red_hybrid_offers_fire_yellow_with_or_without_neighbours() {
    // Alone, only Yellow can do anything: a Red needs an adjacent token.
    let alone = after_placing(hybrid(YELLOW_RED), at(0, 0), &[]);
    assert_eq!(alone.legal_actions(), [Action::Done, Action::Fire(Yellow)]);

    let beside = after_placing(hybrid(YELLOW_RED), at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
    assert_eq!(
        beside.legal_actions(),
        [Action::Done, Action::Fire(Yellow), Action::Fire(Red)]
    );
}

#[test]
fn the_yellow_sky_hybrid_offers_fire_yellow_with_or_without_neighbours() {
    for others in [
        &[][..],
        &[(at(1, 0), &[solid(Navy)][..])][..],
        &[(at(1, 0), &[solid(Yellow)][..])][..],
    ] {
        let state = after_placing(hybrid(YELLOW_SKY), at(0, 0), others);
        assert!(
            fire_actions(&state).contains(&Action::Fire(Yellow)),
            "{others:?}"
        );
    }
}

#[test]
fn a_token_without_yellow_never_offers_fire_yellow() {
    let without_yellow = [
        solid(Sky),
        solid(Red),
        solid(Navy),
        solid(Purple),
        solid(Green),
        hybrid(RED_GREEN),
        hybrid(NAVY_PURPLE),
        hybrid(SKY_NAVY),
        hybrid(PURPLE_GREEN),
    ];
    for kind in without_yellow {
        let state = after_placing(kind, at(0, 0), &[(at(1, 0), &[solid(Navy)])]);
        assert!(!state.legal_actions().contains(&Action::Fire(Yellow)));
        assert_rejected_and_unchanged(&state, Action::Fire(Yellow));
    }
}

#[test]
fn fire_yellow_is_rejected_when_nothing_has_just_been_placed() {
    let at_start = Position::new().build().unwrap();
    assert_rejected_and_unchanged(&at_start, Action::Fire(Yellow));

    let holding = Position::new()
        .phase(Phase::Place)
        .held(solid(Yellow))
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&holding, Action::Fire(Yellow));

    let scoring = Position::new()
        .phase(Phase::Score)
        .stack(at(0, 0), &[solid(Yellow)])
        .build()
        .unwrap();
    assert_rejected_and_unchanged(&scoring, Action::Fire(Yellow));
}

#[test]
fn a_pulled_token_placed_on_the_yellow_hides_it_from_fire() {
    // The Yellow on (0,0) is fired. A Red then lands on top of it: the Red is what is on offer.
    let state = find_seed(
        |seed| placed_with_seed(seed, solid(Yellow), at(0, 0), &[]),
        |s| pulled_kind_after(s, &[Action::Fire(Yellow)]) == solid(Red),
    );
    let state = after(&state, &[Action::Fire(Yellow), Action::Space(at(0, 0))]);
    assert_eq!(state.stack(at(0, 0)).tokens().len(), 2);
    assert!(!state.legal_actions().contains(&Action::Fire(Yellow)));
}

/// The kind of token the player holds after `actions`.
fn pulled_kind_after(state: &GameState, actions: &[Action]) -> TokenKind {
    held(&after(state, actions)).kind()
}

// ---- Firing: the pull, and the compulsory placing (§5, §5.2) -----------------------------

#[test]
fn firing_marks_the_yellow_fired_and_puts_exactly_one_bag_token_in_hand() {
    let mut state = after_placing(solid(Yellow), at(0, 0), &[]);
    let yellow = top(&state, at(0, 0));
    let bag_before = state.bag().to_vec();
    let extras_before = state.extras().to_vec();
    let board_before = board_of(&state);
    assert_eq!(bag_before.len(), 35);
    assert!(state.fired_this_turn().is_empty());

    apply_all(&mut state, &[Action::Fire(Yellow)]);

    assert_eq!(state.fired_this_turn(), [yellow]);
    assert_eq!(state.held().len(), 1);
    assert!(
        bag_before.contains(&state.held()[0]),
        "the token in hand came from the bag"
    );
    assert_eq!(state.bag().len(), 34);
    assert!(!state.bag().contains(&state.held()[0]));
    assert_eq!(
        state.extras(),
        extras_before,
        "a non-empty bag leaves the extras alone"
    );
    assert_eq!(board_of(&state), board_before, "firing moves nothing");
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.to_move(), Player::One);
    assert!(!state.end_triggered(), "34 tokens are left in the bag");
}

#[test]
fn the_pulled_token_must_be_placed_and_done_is_not_legal() {
    let mut state = after_placing(solid(Yellow), at(0, 0), &[]);
    apply_all(&mut state, &[Action::Fire(Yellow)]);
    assert_eq!(state.phase(), Phase::Place);

    assert_rejected_and_unchanged(&state, Action::Done);
    assert_rejected_and_unchanged(&state, Action::Pull);
    for color in Color::ALL {
        assert_rejected_and_unchanged(&state, Action::Fire(color));
    }
    assert!(state
        .legal_actions()
        .iter()
        .all(|a| matches!(a, Action::Space(_))));
}

#[test]
fn the_legal_places_are_every_space_with_room_including_the_yellows_own() {
    // (0,0) holds the Yellow alone, (1,0) is full, (2,0) holds two tokens, (-1,0) holds one.
    let others = [
        (at(1, 0), &[solid(Red), solid(Navy), solid(Purple)][..]),
        (at(2, 0), &[solid(Red), solid(Navy)][..]),
        (at(-1, 0), &[solid(Green)][..]),
    ];
    let mut state = after_placing(solid(Yellow), at(0, 0), &others);
    apply_all(&mut state, &[Action::Fire(Yellow)]);

    assert_eq!(state.legal_actions(), every_space_except(&[at(1, 0)]));
    assert!(state.legal_actions().contains(&Action::Space(at(0, 0))));
    assert_rejected_and_unchanged(&state, Action::Space(at(1, 0)));
}

#[test]
fn a_full_stack_is_not_a_legal_place_even_when_the_yellow_is_on_it() {
    // (0,0) holds [Red, Navy, Yellow]: the Yellow was placed on a stack of two.
    let mut state = after_placing(
        solid(Yellow),
        at(0, 0),
        &[(at(0, 0), &[solid(Red), solid(Navy)])],
    );
    apply_all(&mut state, &[Action::Fire(Yellow)]);
    assert_eq!(state.legal_actions(), every_space_except(&[at(0, 0)]));
}

// ---- After placing the pulled token (§5, R-20, R-14) --------------------------------------

#[test]
fn placing_on_top_of_the_yellow_makes_the_new_token_the_one_on_offer() {
    let start = after_placing(solid(Yellow), at(0, 0), &[]);
    let yellow = top(&start, at(0, 0));
    let mut state = after(&start, &[Action::Fire(Yellow)]);
    let pulled = held(&state);
    apply_all(&mut state, &[Action::Space(at(0, 0))]);

    assert_eq!(state.stack(at(0, 0)).tokens(), [yellow, pulled]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert_eq!(state.firing(), Some(pulled));
    assert!(state.held().is_empty());
    assert_eq!(
        state.fired_this_turn(),
        [yellow],
        "the new token has not fired"
    );
    assert!(state.legal_actions().contains(&Action::Done));
}

#[test]
fn a_pulled_red_beside_a_token_offers_fire_red_and_with_none_beside_it_does_not() {
    let start = find_seed(
        |seed| placed_with_seed(seed, solid(Yellow), at(0, 0), &[]),
        |s| pulled_kind_after(s, &[Action::Fire(Yellow)]) == solid(Red),
    );
    let fired = after(&start, &[Action::Fire(Yellow)]);

    // Beside the Yellow on (0,0): Fire(Red) is offered, besides Done.
    let beside = after(&fired, &[Action::Space(at(1, 0))]);
    assert_eq!(beside.legal_actions(), [Action::Done, Action::Fire(Red)]);

    // Two steps away from the only token: only Done.
    let alone = after(&fired, &[Action::Space(at(2, 0))]);
    assert_eq!(alone.legal_actions(), [Action::Done]);
}

#[test]
fn a_pulled_green_can_fire_a_neighbour_but_not_the_yellow_that_pulled_it() {
    // A Navy on (2,0) and the Yellow on (0,0). The pulled Green is placed on (1,0), touching both.
    let others = [(at(2, 0), &[solid(Navy)][..])];
    let start = find_seed(
        |seed| placed_with_seed(seed, solid(Yellow), at(0, 0), &others),
        |s| pulled_kind_after(s, &[Action::Fire(Yellow)]) == solid(Green),
    );
    let mut state = after(&start, &[Action::Fire(Yellow), Action::Space(at(1, 0))]);
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Green)]);

    apply_all(&mut state, &[Action::Fire(Green)]);
    // The Yellow on (0,0) is fired, so the Navy is the only target.
    assert_eq!(state.legal_actions(), spaces(&[at(2, 0)]));
}

#[test]
fn a_pulled_green_with_only_the_fired_yellow_beside_it_offers_no_fire() {
    // The first Yellow cannot be fired again, not even by a Green.
    let start = find_seed(
        |seed| placed_with_seed(seed, solid(Yellow), at(0, 0), &[]),
        |s| pulled_kind_after(s, &[Action::Fire(Yellow)]) == solid(Green),
    );
    let state = after(&start, &[Action::Fire(Yellow), Action::Space(at(1, 0))]);
    assert_eq!(state.legal_actions(), [Action::Done]);
}

#[test]
fn declining_after_the_pulled_token_ends_the_play_in_score() {
    let mut state = after_placing(solid(Yellow), at(0, 0), &[]);
    apply_all(&mut state, &[Action::Fire(Yellow), Action::Space(at(2, 0))]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.to_move(), Player::One);
    assert_eq!(state.firing(), None);
    assert!(state.held().is_empty());
    assert_eq!(state.bag().len(), 34, "only one token was pulled");
}

// ---- Chains of Yellows (R-14) --------------------------------------------------------------

#[test]
fn a_pulled_yellow_can_fire_and_pull_again_in_the_same_turn() {
    let start = find_seed(
        |seed| placed_with_seed(seed, solid(Yellow), at(0, 0), &[]),
        |s| pulled_kind_after(s, &[Action::Fire(Yellow)]) == solid(Yellow),
    );
    let first = top(&start, at(0, 0));

    let mut state = after(&start, &[Action::Fire(Yellow)]);
    let second = held(&state);
    assert_eq!(second.kind(), solid(Yellow));
    apply_all(&mut state, &[Action::Space(at(1, 0))]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert_eq!(state.firing(), Some(second));
    assert_eq!(state.fired_this_turn(), [first]);

    // The second Yellow fires: a second pull from the same bag, and another placing.
    apply_all(&mut state, &[Action::Fire(Yellow)]);
    assert_eq!(state.fired_this_turn(), [first, second]);
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.bag().len(), 33, "two Yellow pulls took two tokens");
    let third = held(&state);
    apply_all(&mut state, &[Action::Space(at(2, 0))]);
    assert_eq!(state.firing(), Some(third));
    assert_ne!(third, first);
    assert_ne!(third, second);
}

#[test]
fn the_same_yellow_cannot_fire_twice_in_a_turn() {
    // A Yellow that fired has the pulled token placed on top of it. The pulled token is not a
    // Yellow, so after placing, nothing offers Fire(Yellow), though the fired Yellow is on the board.
    let start = find_seed(
        |seed| placed_with_seed(seed, solid(Yellow), at(0, 0), &[]),
        |s| pulled_kind_after(s, &[Action::Fire(Yellow)]) == solid(Navy),
    );
    let state = after(&start, &[Action::Fire(Yellow), Action::Space(at(1, 0))]);
    assert!(!state.legal_actions().contains(&Action::Fire(Yellow)));
    assert_rejected_and_unchanged(&state, Action::Fire(Yellow));
}

#[test]
fn a_hybrid_that_fired_its_yellow_stays_fired_under_the_pulled_token() {
    // A Yellow/Red hybrid fires its Yellow, and the pulled token is placed on top of it.
    let start = after_placing(hybrid(YELLOW_RED), at(0, 0), &[]);
    let hybrid_token = top(&start, at(0, 0));
    let mut state = after(&start, &[Action::Fire(Yellow)]);
    assert_eq!(state.fired_this_turn(), [hybrid_token]);
    apply_all(&mut state, &[Action::Space(at(0, 0))]);
    // The hybrid is covered and fired. Whatever now lies on top is a different token.
    assert_ne!(top(&state, at(0, 0)), hybrid_token);
    assert_eq!(state.fired_this_turn(), [hybrid_token]);
}

// ---- A Green firing a Yellow (R-15) --------------------------------------------------------

/// Player One holds a Green and places it on (0,0). The `others` are on the board.
fn green_placed(others: &[(SpaceId, &[TokenKind])]) -> GameState {
    after_placing(solid(Green), at(0, 0), others)
}

#[test]
fn a_green_with_only_a_yellow_beside_it_may_fire_it() {
    let state = green_placed(&[(at(1, 0), &[solid(Yellow)])]);
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Green)]);
}

#[test]
fn a_green_firing_a_solid_yellow_makes_the_player_pull_and_place() {
    let mut state = green_placed(&[(at(1, 0), &[solid(Yellow)])]);
    let green = top(&state, at(0, 0));
    let yellow = top(&state, at(1, 0));
    let bag_before = state.bag().to_vec();

    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(state.legal_actions(), spaces(&[at(1, 0)]));
    apply_all(&mut state, &[Action::Space(at(1, 0))]);

    // The Yellow fires at once: no choice of ability for a solid token.
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.fired_this_turn(), [green, yellow]);
    assert_eq!(state.held().len(), 1);
    assert!(bag_before.contains(&state.held()[0]));
    assert_eq!(state.bag().len(), 33);
    assert_rejected_and_unchanged(&state, Action::Done);
    assert_eq!(state.legal_actions(), every_space_except(&[]));

    // The pulled token is placed, and is on offer: neither Green nor Yellow is on offer again.
    let pulled = held(&state);
    apply_all(&mut state, &[Action::Space(at(2, 0))]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert_eq!(state.firing(), Some(pulled));
    assert_eq!(state.fired_this_turn(), [green, yellow]);
}

#[test]
fn a_green_firing_a_yellow_red_hybrid_chooses_yellow_then_pulls() {
    let mut state = green_placed(&[(at(1, 0), &[hybrid(YELLOW_RED)])]);
    apply_all(&mut state, &[Action::Fire(Green), Action::Space(at(1, 0))]);
    assert_eq!(state.phase(), Phase::GreenAbility);
    assert_eq!(
        state.legal_actions(),
        [Action::Fire(Yellow), Action::Fire(Red)]
    );

    apply_all(&mut state, &[Action::Fire(Yellow)]);
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.held().len(), 1);
    assert_eq!(state.bag().len(), 33);
}

#[test]
fn a_green_may_target_the_yellow_sky_hybrid_and_only_yellow_is_offered_for_now() {
    let mut state = green_placed(&[(at(1, 0), &[hybrid(YELLOW_SKY)])]);
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Green)]);
    apply_all(&mut state, &[Action::Fire(Green), Action::Space(at(1, 0))]);
    assert_eq!(state.phase(), Phase::GreenAbility);
    assert_eq!(state.legal_actions(), [Action::Fire(Yellow)]);
    assert_rejected_and_unchanged(&state, Action::Fire(Sky));

    apply_all(&mut state, &[Action::Fire(Yellow)]);
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.held().len(), 1);
}

#[test]
fn a_green_that_fired_a_yellow_that_pulled_a_green_can_start_a_second_chain() {
    // Green on (0,0) fires the Yellow on (1,0). The pulled Green goes on (2,-1), which touches
    // the fired Yellow on (1,0) and a Navy on (2,0).
    let others = [
        (at(1, 0), &[solid(Yellow)][..]),
        (at(2, 0), &[solid(Navy)][..]),
    ];
    let start = find_seed(
        |seed| placed_with_seed(seed, solid(Green), at(0, 0), &others),
        |s| pulled_kind_after(s, &[Action::Fire(Green), Action::Space(at(1, 0))]) == solid(Green),
    );
    let mut state = after(
        &start,
        &[
            Action::Fire(Green),
            Action::Space(at(1, 0)),
            Action::Space(at(2, -1)),
        ],
    );
    // (2,-1) touches (1,0) (fired) and (2,0) (the Navy, unfired).
    assert_eq!(state.legal_actions(), [Action::Done, Action::Fire(Green)]);
    apply_all(&mut state, &[Action::Fire(Green)]);
    assert_eq!(state.legal_actions(), spaces(&[at(2, 0)]));
}

#[test]
fn a_yellow_already_fired_cannot_be_targeted_by_a_green() {
    // The Yellow on (1,0) fires first. The pulled Green is placed on (0,0), touching it.
    let start = find_seed(
        |seed| placed_with_seed(seed, solid(Yellow), at(1, 0), &[]),
        |s| pulled_kind_after(s, &[Action::Fire(Yellow)]) == solid(Green),
    );
    let state = after(&start, &[Action::Fire(Yellow), Action::Space(at(0, 0))]);
    assert_eq!(state.legal_actions(), [Action::Done]);
}

// ---- Sky is the only ability not available yet ----------------------------------------------

#[test]
fn the_sky_ability_is_not_available_yet_and_nothing_else_is_limited() {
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
    let only_sky = green_placed(&[(at(1, 0), &[solid(Sky)])]);
    assert_eq!(only_sky.legal_actions(), [Action::Done]);
    let mut mixed = green_placed(&[
        (at(1, 0), &[solid(Sky)]),
        (at(-1, 0), &[solid(Yellow)]),
        (at(0, 1), &[hybrid(YELLOW_SKY)]),
    ]);
    apply_all(&mut mixed, &[Action::Fire(Green)]);
    assert_eq!(mixed.legal_actions(), spaces(&[at(-1, 0), at(0, 1)]));
}

// ---- Scoring after a chain (§4.2) ----------------------------------------------------------

/// Reds on (-1,0) and (0,0), and a Yellow in hand. Card 1 is red, red, green in a line, so the
/// line (-1,0) (0,0) (1,0) scores if a Green lands on (1,0).
fn card_1_position(seed: u64) -> GameState {
    Position::new()
        .phase(Phase::Place)
        .held(solid(Yellow))
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .hand(Player::One, &[card(1)])
        .seed(seed)
        .build()
        .unwrap()
}

#[test]
fn a_card_whose_pattern_only_exists_after_a_chain_can_be_scored() {
    // The Yellow goes on (0,-2). It pulls a Green, which goes on (1,0).
    let start = find_seed(card_1_position, |s| {
        pulled_kind_after(s, &[Action::Space(at(0, -2)), Action::Fire(Yellow)]) == solid(Green)
    });

    // Without the chain the line is Red, Red, empty: nothing can be scored.
    let skipped = after(&start, &[Action::Space(at(0, -2)), Action::Done]);
    assert_eq!(skipped.phase(), Phase::Score);
    assert_eq!(skipped.legal_actions(), [Action::Done]);

    let mut state = after(
        &start,
        &[
            Action::Space(at(0, -2)),
            Action::Fire(Yellow),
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

// ---- The bag runs out (§7, R-23, R-32) -----------------------------------------------------

#[test]
fn pulling_from_an_empty_bag_moves_all_six_extras_in_first_then_takes_one_of_them() {
    let extras = Color::ALL.map(solid);
    let mut state = parked_position(
        &[],
        &extras,
        Some(solid(Yellow)),
        &[],
        &[at(0, 0), at(1, 0)],
    )
    .build()
    .unwrap();
    assert!(state.bag().is_empty());
    let extras_before = state.extras().to_vec();
    assert_eq!(extras_before.len(), 6);

    apply_all(&mut state, &[Action::Space(at(0, 0)), Action::Fire(Yellow)]);

    // All six went into the bag, and one of them is in hand: 5 in the bag.
    assert!(state.extras().is_empty());
    assert_eq!(state.bag().len(), 5);
    assert_eq!(state.held().len(), 1);
    let mut together: Vec<TokenId> = state.bag().iter().chain(state.held()).copied().collect();
    together.sort();
    let mut expected = extras_before;
    expected.sort();
    assert_eq!(
        together, expected,
        "the bag and the hand hold exactly the old extras"
    );
    assert_eq!(state.phase(), Phase::Place);
}

#[test]
fn a_second_pull_in_the_same_turn_comes_from_that_same_bag() {
    // Every extra is a solid Yellow, so each pull is a Yellow and the chain can go on.
    let extras = [solid(Yellow); 6];
    let mut state = parked_position(
        &[],
        &extras,
        Some(hybrid(YELLOW_RED)),
        &[],
        &[at(0, 0), at(1, 0), at(2, 0)],
    )
    .build()
    .unwrap();
    let old_extras = state.extras().to_vec();

    apply_all(
        &mut state,
        &[
            Action::Space(at(0, 0)),
            Action::Fire(Yellow),
            Action::Space(at(1, 0)),
        ],
    );
    assert_eq!(state.bag().len(), 5);
    assert!(state.extras().is_empty());
    let first_pulled = top(&state, at(1, 0));
    assert!(old_extras.contains(&first_pulled));

    // The Yellow just placed fires: the second pull takes from the same five.
    let bag_before = state.bag().to_vec();
    apply_all(&mut state, &[Action::Fire(Yellow)]);
    assert_eq!(state.bag().len(), 4);
    assert!(
        state.extras().is_empty(),
        "the extras are not refilled or used twice"
    );
    assert!(bag_before.contains(&held(&state)));
    assert_ne!(held(&state), first_pulled);
    assert!(old_extras.contains(&held(&state)));

    // And a third pull the same way.
    apply_all(&mut state, &[Action::Space(at(2, 0)), Action::Fire(Yellow)]);
    assert_eq!(state.bag().len(), 3);
}

#[test]
fn a_yellows_pull_that_empties_the_bag_triggers_the_end_and_the_opponent_gets_the_last_chance() {
    // Two Yellows in the bag. The turn's own pull takes one. The placed Yellow fires and pulls the
    // last. The extras stay where they are: the end came from a pull that found a token.
    let bag = [solid(Yellow), solid(Yellow)];
    let extras = Color::ALL.map(solid);
    let mut state = parked_position(&bag, &extras, None, &[], &[at(0, 0), at(1, 0)])
        .hand(Player::Two, &[card(7)])
        .build()
        .unwrap();
    assert!(!state.end_triggered());
    let extras_before = state.extras().to_vec();
    let opponent_hand = state.hand(Player::Two).to_vec();

    apply_all(&mut state, &[Action::Pull, Action::Space(at(0, 0))]);
    assert_eq!(state.bag().len(), 1);
    assert!(!state.end_triggered(), "a token is still in the bag");

    apply_all(&mut state, &[Action::Fire(Yellow)]);
    assert!(state.bag().is_empty(), "the Yellow took the last token");
    assert!(state.end_triggered());
    assert_eq!(
        state.extras(),
        extras_before,
        "the extras were not needed yet"
    );
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.to_move(), Player::One);

    // The player finishes the turn, then the opponent gets the last chance and no pull.
    apply_all(&mut state, &[Action::Space(at(1, 0)), Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Player::Two);
    assert!(!state.legal_actions().contains(&Action::Pull));
    apply_all(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
    assert_eq!(state.hand(Player::Two), opponent_hand);
}

#[test]
fn the_end_stays_triggered_after_the_extras_go_in_and_the_game_still_ends_this_turn() {
    // The bag is empty, so the end is already triggered. The Yellow's pull puts the extras in, and
    // 5 tokens remain in the bag. The game still ends after this turn.
    let extras = [solid(Red); 6];
    let mut state = parked_position(
        &[],
        &extras,
        Some(hybrid(YELLOW_RED)),
        &[],
        &[at(0, 0), at(1, 0)],
    )
    .build()
    .unwrap();
    assert!(state.end_triggered());

    apply_all(&mut state, &[Action::Space(at(0, 0)), Action::Fire(Yellow)]);
    assert_eq!(state.bag().len(), 5, "tokens remain in the bag");
    assert!(state.end_triggered(), "the end is not undone by the extras");

    apply_all(&mut state, &[Action::Space(at(1, 0)), Action::Done]);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::LastChance, "no new turn starts");
    assert_eq!(state.to_move(), Player::Two);
    assert_eq!(state.bag().len(), 5, "no one pulls from the bag again");
    assert!(!state.legal_actions().contains(&Action::Pull));
}

#[test]
fn a_green_fired_yellow_with_an_empty_bag_also_brings_in_the_extras() {
    let extras = Color::ALL.map(solid);
    let mut state = parked_position(
        &[],
        &extras,
        Some(solid(Green)),
        &[(at(1, 0), &[solid(Yellow)])],
        &[at(0, 0), at(2, 0)],
    )
    .build()
    .unwrap();
    apply_all(
        &mut state,
        &[
            Action::Space(at(0, 0)),
            Action::Fire(Green),
            Action::Space(at(1, 0)),
        ],
    );
    assert_eq!(state.phase(), Phase::Place);
    assert!(state.extras().is_empty());
    assert_eq!(state.bag().len(), 5);
    assert_eq!(state.held().len(), 1);
    assert!(state.end_triggered());
}

#[test]
#[should_panic(expected = "no token")]
fn a_pull_that_finds_no_token_anywhere_is_a_bug_not_a_legal_no_op() {
    // Not reachable in a real game: the bag and the extras are both empty, so all 41 other tokens
    // sit on the board.
    let mut state = parked_position(&[], &[], Some(solid(Yellow)), &[], &[at(0, 0), at(1, 0)])
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Space(at(0, 0)), Action::Fire(Yellow)]);
}

#[test]
fn a_solid_pull_from_a_non_empty_bag_never_touches_the_extras() {
    let bag = [solid(Red), solid(Red), solid(Red)];
    let extras = Color::ALL.map(solid);
    let mut state = parked_position(
        &bag,
        &extras,
        Some(solid(Yellow)),
        &[],
        &[at(0, 0), at(1, 0)],
    )
    .build()
    .unwrap();
    let extras_before = state.extras().to_vec();
    apply_all(&mut state, &[Action::Space(at(0, 0)), Action::Fire(Yellow)]);
    assert_eq!(state.bag().len(), 2);
    assert_eq!(state.extras(), extras_before);
    assert!(!state.end_triggered());
}
