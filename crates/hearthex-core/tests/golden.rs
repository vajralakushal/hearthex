//! The scenarios of `GOLDEN_SCENARIOS.md` that this engine can play so far. Kushal wrote the
//! expected outcomes. Never change them to make a test pass: if the engine disagrees, ask.
//!
//! G-01 to G-06 are all here.

#[path = "common/offers.rs"]
mod offers;
#[path = "common/sketch.rs"]
mod sketch;
use offers::Offers;

use hearthex_core::{
    components, goal_card, Action, Color, GameState, Phase, Player, Position, SpaceId, Stack,
    TokenId, TokenKind, SPACE_COUNT,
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
        state.offers(),
        [
            Action::Done,
            Action::ScoreCard(card(2)),
            Action::ScoreCard(card(8))
        ]
    );

    // 1. Card 2 on (-2,0), (-1,0), (0,0): the hybrid counts as Yellow, the Navy on top counts.
    apply_all(&mut state, &[Action::ScoreCard(card(2))]);
    // 2. Card 8 on (-1,-1), (-1,0), (-1,1): the same hybrid counts as Red.
    assert!(state.offers().contains(&Action::ScoreCard(card(8))));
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
    assert!(!state.offers().contains(&Action::ScoreCard(card(2))));
    // Card 8 does not depend on (0,0), so it is still scorable.
    assert!(state.offers().contains(&Action::ScoreCard(card(8))));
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
    assert!(state.offers().contains(&Action::Space(at(2, -2))));
    apply_all(&mut state, &[Action::Space(at(2, -2))]);
    assert_eq!(
        state.stack(at(2, -2)).top().map(|t| t.kind()),
        Some(solid(Color::Red))
    );

    // Fire is not offered: the player may only decline.
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert_eq!(state.offers(), [Action::Done]);
    for color in Color::ALL {
        assert!(!state.offers().contains(&Action::Fire(color)));
    }
}

/// G-06 Part B, built from its text. The Green is held and not yet placed.
fn g06_part_b_start() -> GameState {
    Position::new()
        .phase(Phase::Place)
        .to_move(Player::One)
        .stack(at(2, -2), &[solid(Color::Green)])
        .held(solid(Color::Green))
        .build()
        .expect("G-06 Part B start is a valid position")
}

/// G-06 Part B: "Start: Board: (2,-2)=[Green]. (1,-1), (1,0), (2,0) are empty. P1 has pulled a
/// solid Green. 1. P1 places the Green at (2,-1). Fire is offered, because the Green at (2,-2) is
/// adjacent and unfired. 2. P1 fires -> target the Green at (2,-2). That Green has no unfired
/// neighbour, so nothing happens. Expected: board unchanged. Both Greens count as fired this
/// turn. P1 moves on to SCORE."
#[test]
fn g06_part_b_a_green_may_fire_a_neighbour_that_has_nothing_to_do() {
    let mut state = g06_part_b_start();
    for (q, r) in [(1, -1), (1, 0), (2, 0)] {
        assert!(state.stack(at(q, r)).is_empty(), "({q},{r}) starts empty");
    }
    let old_green = state.stack(at(2, -2)).top().expect("a Green at (2,-2)");

    // 1. P1 places the Green at (2,-1). Fire is offered.
    apply_all(&mut state, &[Action::Space(at(2, -1))]);
    let placed = state.stack(at(2, -1)).top().expect("the placed Green");
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert_eq!(state.offers(), [Action::Done, Action::Fire(Color::Green)]);
    let board_before_firing = whole_board(&state);

    // 2. P1 fires and targets the Green at (2,-2). It is the only target. Nothing else happens.
    apply_all(&mut state, &[Action::Fire(Color::Green)]);
    assert_eq!(state.phase(), Phase::GreenTarget);
    assert_eq!(state.offers(), [Action::Space(at(2, -2))]);
    apply_all(&mut state, &[Action::Space(at(2, -2))]);

    // Expected: board unchanged, both Greens fired, P1 moves on to SCORE.
    assert_eq!(whole_board(&state), board_before_firing);
    assert_eq!(state.fired_this_turn(), [placed, old_green]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.to_move(), Player::One);
}

/// G-01: Green chain into a Navy that moves an uncovered token.
/// Board: (1,0)=[Green] (2,-1)=[Navy] (2,-2)=[Yellow, Red]. P1 has pulled a solid Green.
#[test]
fn g01_green_chain_into_a_navy_that_moves_an_uncovered_token() {
    let mut state = Position::new()
        .phase(Phase::Place)
        .to_move(Player::One)
        .stack(at(1, 0), &[solid(Color::Green)])
        .stack(at(2, -1), &[solid(Color::Navy)])
        .stack(at(2, -2), &[solid(Color::Yellow), solid(Color::Red)])
        .held(solid(Color::Green))
        .build()
        .expect("G-01 start is a valid position");
    let green_at_1_0 = state.stack(at(1, 0)).top().unwrap();
    let navy = state.stack(at(2, -1)).top().unwrap();
    let [yellow, red]: [TokenId; 2] = state.stack(at(2, -2)).tokens().try_into().unwrap();

    // 1. P1 places the Green at (0,0) and fires it -> target the Green at (1,0).
    apply_all(&mut state, &[Action::Space(at(0, 0))]);
    let placed_green = state.stack(at(0, 0)).top().unwrap();
    assert!(state.offers().contains(&Action::Fire(Color::Green)));
    apply_all(&mut state, &[Action::Fire(Color::Green)]);
    assert_eq!(state.phase(), Phase::GreenTarget);
    assert_eq!(state.offers(), [Action::Space(at(1, 0))]);
    apply_all(&mut state, &[Action::Space(at(1, 0))]);

    // 2. The Green at (1,0) fires -> target the Navy at (2,-1).
    assert_eq!(state.phase(), Phase::GreenTarget);
    assert_eq!(state.firing(), Some(green_at_1_0));
    // Not legal at step 2: targeting the Green at (0,0), which is already fired.
    assert!(!state.offers().contains(&Action::Space(at(0, 0))));
    assert_eq!(state.offers(), [Action::Space(at(2, -1))]);
    apply_all(&mut state, &[Action::Space(at(2, -1))]);

    // 3. The Navy moves the Red from (2,-2) to (1,-1). This uncovers the Yellow at (2,-2).
    assert_eq!(state.phase(), Phase::NavyFirstSource);
    assert_eq!(state.firing(), Some(navy));
    assert!(state.offers().contains(&Action::Space(at(2, -2))));
    apply_all(
        &mut state,
        &[Action::Space(at(2, -2)), Action::Space(at(1, -1))],
    );
    assert_eq!(
        state.stack(at(2, -2)).top(),
        Some(yellow),
        "the Yellow is uncovered"
    );

    // 4. The Navy moves the Yellow from (2,-2) to (2,-1), on top of the Navy itself.
    assert_eq!(state.phase(), Phase::NavySecondSource);
    // Not legal at step 4: moving the Red again, although it is still adjacent to the Navy.
    assert!(!state.offers().contains(&Action::Space(at(1, -1))));
    assert!(state.offers().contains(&Action::Space(at(2, -2))));
    apply_all(&mut state, &[Action::Space(at(2, -2))]);
    assert!(state.offers().contains(&Action::Space(at(2, -1))));
    apply_all(&mut state, &[Action::Space(at(2, -1))]);

    // Expected board: (0,0)=[Green] (1,0)=[Green] (2,-1)=[Navy, Yellow] (1,-1)=[Red], (2,-2) empty.
    assert_eq!(state.stack(at(0, 0)).tokens(), [placed_green]);
    assert_eq!(state.stack(at(1, 0)).tokens(), [green_at_1_0]);
    assert_eq!(state.stack(at(2, -1)).tokens(), [navy, yellow]);
    assert_eq!(state.stack(at(1, -1)).tokens(), [red]);
    assert!(state.stack(at(2, -2)).is_empty());
    let occupied = (0..SPACE_COUNT)
        .filter(|&i| !state.stack(SpaceId::new(i).unwrap()).is_empty())
        .count();
    assert_eq!(occupied, 4, "no other space holds a token");

    // Fired this turn: the placed Green, the Green at (1,0), the Navy. The Red and Yellow are not.
    assert_eq!(state.fired_this_turn(), [placed_green, green_at_1_0, navy]);
    assert!(!state.fired_this_turn().contains(&red));
    assert!(!state.fired_this_turn().contains(&yellow));
    assert_eq!(state.phase(), Phase::Score);
}

/// How many seeds G-05 tries before it gives up looking for the pulls the scenario names.
const G05_SEED_BOUND: u64 = 2_000;

/// G-05's start. The bag holds one solid Yellow and the extras are the default six. The other 35
/// tokens must be somewhere (law L1), and `GOLDEN_SCENARIOS.md` says they sit on spaces the
/// scenario does not name, so they are stacked three high on every space but (2,0), (2,-1)
/// and (2,-2). Which tokens the refilled bag pulls depends on the seed.
fn g05_start(seed: u64) -> GameState {
    let kept_free = [at(2, 0), at(2, -1), at(2, -2)];
    let extras = Color::ALL.map(solid);
    let bag = [solid(Color::Yellow)];
    let mut leftover: Vec<TokenKind> = TokenId::all().map(TokenId::kind).collect();
    for kind in bag.iter().chain(&extras) {
        let at = leftover.iter().position(|k| k == kind).unwrap();
        leftover.remove(at);
    }
    let parking: Vec<SpaceId> = (0..SPACE_COUNT)
        .filter_map(SpaceId::new)
        .filter(|space| !kept_free.contains(space))
        .collect();
    assert_eq!(leftover.len(), 35);
    let mut position = Position::new().bag(&bag).extras(&extras).seed(seed);
    let stacks = parking
        .into_iter()
        .zip(leftover.chunks(components().max_stack_height));
    for (space, kinds) in stacks {
        position = position.stack(space, kinds);
    }
    position.build().expect("G-05 start is a valid position")
}

/// G-05's actions up to the second Yellow's pull, spaces and fires as the scenario says.
/// Returns the kinds pulled by the first and by the second Yellow fire.
fn g05_pulls(seed: u64) -> [TokenKind; 2] {
    let mut state = g05_start(seed);
    apply_all(
        &mut state,
        &[
            Action::Pull,
            Action::Space(at(2, 0)),
            Action::Fire(Color::Yellow),
        ],
    );
    let first = state.held()[0].kind();
    if first != solid(Color::Yellow) {
        // The second Yellow fire is not offered, so this seed cannot play the scenario.
        return [first, first];
    }
    apply_all(
        &mut state,
        &[Action::Space(at(2, -1)), Action::Fire(Color::Yellow)],
    );
    [first, state.held()[0].kind()]
}

/// G-05: Yellow chain on the final turn. "Bag: 1 token, a solid Yellow. Extras: all 6, untouched.
/// Spaces (2,0), (2,-1), (2,-2) are empty." The scenario fixes which tokens the refilled bag
/// pulls: first the Yellow, then a Navy. Pulls are random, so the test tries seeds until they
/// come out that way.
#[test]
fn g05_yellow_chain_on_the_final_turn() {
    let seed = (0..G05_SEED_BOUND)
        .find(|&seed| g05_pulls(seed) == [solid(Color::Yellow), solid(Color::Navy)])
        .expect("some seed pulls the Yellow and then the Navy");

    let mut state = g05_start(seed);
    for space in [at(2, 0), at(2, -1), at(2, -2)] {
        assert!(state.stack(space).is_empty(), "{space:?} starts empty");
    }
    assert_eq!(state.bag().len(), 1);
    assert_eq!(state.bag()[0].kind(), solid(Color::Yellow));
    assert_eq!(state.extras().len(), 6);
    assert!(!state.end_triggered());
    let first_yellow = state.bag()[0];
    let old_extras = state.extras().to_vec();

    // 1. P1 pulls the Yellow. The bag is empty, so the game end is triggered. P1 places it at
    //    (2,0) and fires it.
    apply_all(&mut state, &[Action::Pull]);
    assert_eq!(state.held(), [first_yellow]);
    assert!(state.bag().is_empty());
    assert!(state.end_triggered());
    assert_eq!(state.phase(), Phase::Place);
    apply_all(&mut state, &[Action::Space(at(2, 0))]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert!(state.offers().contains(&Action::Fire(Color::Yellow)));
    apply_all(&mut state, &[Action::Fire(Color::Yellow)]);

    // 2. The 6 extras go in the bag. P1 pulls the Yellow among them, places it at (2,-1), and
    //    fires it.
    assert!(state.extras().is_empty());
    assert_eq!(state.bag().len(), 5);
    assert_eq!(state.held().len(), 1);
    let second_yellow = state.held()[0];
    assert_eq!(second_yellow.kind(), solid(Color::Yellow));
    assert!(
        old_extras.contains(&second_yellow),
        "it came from the extras"
    );
    assert!(state.end_triggered());
    apply_all(&mut state, &[Action::Space(at(2, -1))]);
    assert!(state.offers().contains(&Action::Fire(Color::Yellow)));
    apply_all(&mut state, &[Action::Fire(Color::Yellow)]);

    // 3. P1 pulls a Navy from the same bag, places it at (2,-2), and chooses not to fire it.
    assert_eq!(
        state.bag().len(),
        4,
        "the second pull came from the same bag"
    );
    let navy = state.held()[0];
    assert_eq!(navy.kind(), solid(Color::Navy));
    assert!(old_extras.contains(&navy), "it came from the extras");
    apply_all(&mut state, &[Action::Space(at(2, -2))]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert!(state.offers().contains(&Action::Done));
    apply_all(&mut state, &[Action::Done]);

    // Expected board: (2,0)=[Yellow] (2,-1)=[Yellow] (2,-2)=[Navy].
    assert_eq!(state.stack(at(2, 0)).tokens(), [first_yellow]);
    assert_eq!(state.stack(at(2, -1)).tokens(), [second_yellow]);
    assert_eq!(state.stack(at(2, -2)).tokens(), [navy]);
    // Bag: 4 tokens: Sky, Red, Purple, Green. Extras: empty.
    let mut bag_kinds: Vec<TokenKind> = state.bag().iter().map(|t| t.kind()).collect();
    bag_kinds.sort_by_key(|k| k.index());
    assert_eq!(
        bag_kinds,
        [Color::Sky, Color::Red, Color::Purple, Color::Green].map(solid)
    );
    assert!(state.extras().is_empty());

    // P1 does SCORE. Then P2 gets the last chance and pulls no token.
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.to_move(), Player::One);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Player::Two);
    assert!(!state.offers().contains(&Action::Pull));
    assert!(state.offers().contains(&Action::Done));
    assert_eq!(state.bag().len(), 4, "the last chance pulls nothing");

    // The game is over after P2's last chance.
    apply_all(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
    assert!(state.offers().is_empty());
    assert_eq!(state.bag().len(), 4);
}

/// How many seeds G-03 tries before it gives up looking for the pulls the scenario names.
const G03_SEED_BOUND: u64 = 5_000;

/// G-03's start. The bag holds a Sky, a Red and a Purple, and the extras are the default six. The
/// other 33 tokens must be somewhere (law L1), and `GOLDEN_SCENARIOS.md` says they sit on spaces
/// the scenario does not name, so they are stacked three high on every space but (2,0) and
/// (2,-1). Which tokens the Sky pulls depends on the seed.
fn g03_start(seed: u64) -> GameState {
    let kept_free = [at(2, 0), at(2, -1)];
    let extras = Color::ALL.map(solid);
    let bag = [solid(Color::Sky), solid(Color::Red), solid(Color::Purple)];
    let mut leftover: Vec<TokenKind> = TokenId::all().map(TokenId::kind).collect();
    for kind in bag.iter().chain(&extras) {
        let at = leftover.iter().position(|k| k == kind).unwrap();
        leftover.remove(at);
    }
    let parking: Vec<SpaceId> = (0..SPACE_COUNT)
        .filter_map(SpaceId::new)
        .filter(|space| !kept_free.contains(space))
        .collect();
    assert_eq!(leftover.len(), 33);
    let mut position = Position::new().bag(&bag).extras(&extras).seed(seed);
    let stacks = parking
        .into_iter()
        .zip(leftover.chunks(components().max_stack_height));
    for (space, kinds) in stacks {
        position = position.stack(space, kinds);
    }
    position.build().expect("G-03 start is a valid position")
}

/// The kinds, in `TokenKind` order.
fn sorted_kinds(tokens: &[TokenId]) -> Vec<TokenKind> {
    let mut kinds: Vec<TokenKind> = tokens.iter().map(|t| t.kind()).collect();
    kinds.sort_by_key(|k| k.index());
    kinds
}

/// The kinds G-03's Sky pulls with this seed, or `None` for a seed that cannot play the scenario
/// because the turn's own pull is not the Sky. The scenario's actions are played as far as the
/// Sky's pull.
fn g03_sky_pulls(seed: u64) -> Option<Vec<TokenKind>> {
    let mut state = g03_start(seed);
    state.apply(Action::Pull).ok()?;
    if state.held()[0].kind() != solid(Color::Sky) {
        return None;
    }
    state.apply(Action::Space(at(2, 0))).ok()?;
    state.apply(Action::Fire(Color::Sky)).ok()?;
    Some(sorted_kinds(state.held()))
}

/// G-03: Sky fired with 2 tokens left in the bag. The scenario fixes which tokens the Sky pulls:
/// a Yellow, a Red and a Green. Pulls are random, so the test tries seeds until they come out
/// that way (about 1 in 84).
#[test]
fn g03_sky_fired_with_two_tokens_left_in_the_bag() {
    let wanted = [Color::Yellow, Color::Red, Color::Green]
        .map(solid)
        .to_vec();
    let seed = (0..G03_SEED_BOUND)
        .find(|&seed| g03_sky_pulls(seed).as_ref() == Some(&wanted))
        .expect("some seed pulls the Sky, and then a Yellow, a Red and a Green");

    // Start: Bag: Sky, Red, Purple. Extras: all 6, untouched. (2,0) and (2,-1) are empty.
    let mut state = g03_start(seed);
    for space in [at(2, 0), at(2, -1)] {
        assert!(state.stack(space).is_empty(), "{space:?} starts empty");
    }
    assert_eq!(
        sorted_kinds(state.bag()),
        [Color::Sky, Color::Red, Color::Purple].map(solid)
    );
    assert_eq!(state.extras().len(), 6);
    assert!(!state.end_triggered());
    let old_extras = state.extras().to_vec();

    // 1. P1 pulls the Sky (bag now Red, Purple) and places it at (2,0).
    apply_all(&mut state, &[Action::Pull]);
    let sky = state.held()[0];
    assert_eq!(sky.kind(), solid(Color::Sky));
    assert_eq!(
        sorted_kinds(state.bag()),
        [Color::Red, Color::Purple].map(solid),
        "the bag is now Red, Purple"
    );
    assert!(!state.end_triggered(), "two tokens are left in the bag");
    apply_all(&mut state, &[Action::Space(at(2, 0))]);
    assert_eq!(state.phase(), Phase::AfterPlace);
    assert!(state.offers().contains(&Action::Fire(Color::Sky)));

    // 2. P1 fires the Sky. The bag holds fewer than 3, so the 6 extras go in: the bag holds 8.
    //    The pull of 3 happens in the same step, so the bag and the hand hold those 8 together.
    let two_left = state.bag().to_vec();
    apply_all(&mut state, &[Action::Fire(Color::Sky)]);
    assert!(state.extras().is_empty(), "the extras went into the bag");
    assert_eq!(state.bag().len() + state.held().len(), 8);
    let mut eight: Vec<TokenId> = two_left.iter().chain(&old_extras).copied().collect();
    eight.sort();
    let mut together: Vec<TokenId> = state.bag().iter().chain(state.held()).copied().collect();
    together.sort();
    assert_eq!(
        together, eight,
        "the bag of 8 is the 2 left plus the 6 extras"
    );
    assert!(state.end_triggered());
    assert_eq!(state.phase(), Phase::SkyPick);

    // 3. P1 pulls Yellow, Red, Green, places the Yellow at (2,-1), and returns the Red and the
    //    Green.
    assert_eq!(sorted_kinds(state.held()), wanted);
    let yellow = *state
        .held()
        .iter()
        .find(|t| t.kind() == solid(Color::Yellow))
        .expect("a Yellow was pulled");
    assert_eq!(
        state.offers(),
        [Color::Yellow, Color::Red, Color::Green]
            .map(|c| Action::PickToken(solid(c)))
            .to_vec()
    );
    apply_all(&mut state, &[Action::PickToken(solid(Color::Yellow))]);
    assert_eq!(state.held(), [yellow]);
    assert_eq!(state.phase(), Phase::Place);
    apply_all(&mut state, &[Action::Space(at(2, -1))]);

    // Expected board: (2,0)=[Sky] (2,-1)=[Yellow].
    assert_eq!(state.stack(at(2, 0)).tokens(), [sky]);
    assert_eq!(state.stack(at(2, -1)).tokens(), [yellow]);
    // Bag: 7 tokens: Red 2, Purple 2, Sky 1, Navy 1, Green 1. Extras: empty.
    assert_eq!(
        sorted_kinds(state.bag()),
        [
            Color::Sky,
            Color::Red,
            Color::Red,
            Color::Navy,
            Color::Purple,
            Color::Purple,
            Color::Green
        ]
        .map(solid)
    );
    assert!(state.extras().is_empty());
    assert!(state.held().is_empty());

    // Not legal after step 3: firing the placed Yellow.
    assert_eq!(state.phase(), Phase::Score);
    assert!(!state.offers().contains(&Action::Fire(Color::Yellow)));
    let mut copy = state.clone();
    assert!(copy.apply(Action::Fire(Color::Yellow)).is_err());
    assert_eq!(copy, state, "the rejected Fire(Yellow) changed the state");
    assert_eq!(state.fired_this_turn(), [sky], "only the Sky fired");

    // The game ends after this turn: P1 does SCORE, then P2 gets the last chance only and pulls
    // no token.
    assert_eq!(state.to_move(), Player::One);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Player::Two);
    assert!(!state.offers().contains(&Action::Pull));
    assert!(state.offers().contains(&Action::Done));
    assert_eq!(state.bag().len(), 7, "the last chance pulls nothing");
    apply_all(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
    assert!(state.offers().is_empty());
    assert_eq!(state.bag().len(), 7);
}

/// G-02: coin during SCORE, one token used by two cards.
///
/// Start: Board (-1,0)=[Red] (0,0)=[Red] (1,0)=[Green] (0,-1)=[Red] (0,1)=[Navy]. P1 is in SCORE
/// and has not spent a coin. P1 hand: card 1 (red, red, green) and card 12 (navy, navy, sky).
/// Deck, from the top: card 10 (red, red, navy), card 33 (sky, sky, sky), card 5 (purple, purple,
/// sky), and the rest. Coins 3 and 3. Both scored piles are empty. The scenario does not name
/// Player Two's hand, so it is empty here.
#[test]
fn g02_coin_during_score_one_token_used_by_two_cards() {
    use Color::{Green, Navy, Red};
    let mut state = Position::new()
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Green)])
        .stack(at(0, -1), &[solid(Red)])
        .stack(at(0, 1), &[solid(Navy)])
        .hand(Player::One, &[card(1), card(12)])
        .deck(&[card(10), card(33), card(5)])
        .coins(Player::One, 3)
        .coins(Player::Two, 3)
        .phase(Phase::Score)
        .to_move(Player::One)
        .build()
        .expect("G-02 start is a valid position");
    let board_before = whole_board(&state);
    let one = Player::One;
    let two = Player::Two;

    // "Not legal at any step: scoring card 12" (the Navy, Navy, Sky pattern is not on the board).
    let card_12_never_scorable = |state: &GameState, step: &str| {
        assert!(
            !state.legal_actions().contains(&Action::ScoreCard(card(12))),
            "card 12 was scorable {step}"
        );
        let mut copy = state.clone();
        assert!(
            copy.apply(Action::ScoreCard(card(12))).is_err(),
            "card 12 was scored {step}"
        );
    };

    // Before step 1: P1 may score card 1, spend a coin, or stop.
    assert_eq!(
        state.legal_actions(),
        [Action::Done, Action::SpendCoin, Action::ScoreCard(card(1))]
    );
    card_12_never_scorable(&state, "at the start");

    // 1. P1 scores card 1 on (-1,0), (0,0), (1,0).
    apply_all(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.scored(one), [card(1)]);
    assert_eq!(state.hand(one), [card(12)]);
    assert_eq!(state.phase(), Phase::Score);
    assert!(state.legal_actions().contains(&Action::SpendCoin));
    // Card 10 is not in P1's hand yet, so it cannot be scored although it matches the board.
    assert!(!state.legal_actions().contains(&Action::ScoreCard(card(10))));
    card_12_never_scorable(&state, "after step 1");

    // 2. P1 spends a coin: draws 10 and 33, now holds 12, 10, 33, and bottoms card 33.
    apply_all(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.hand(one), [card(12), card(10), card(33)]);
    assert_eq!(state.coins(one), 2);
    assert_eq!(state.coins(two), 3);
    assert_eq!(state.deck()[0], card(5), "card 5 is now on top");
    // Exactly one card has to be bottomed: the phase asks for it, and only for cards in hand.
    assert_eq!(state.phase(), Phase::Bottom);
    assert_eq!(
        state.legal_actions(),
        [
            Action::BottomCard(card(10)),
            Action::BottomCard(card(12)),
            Action::BottomCard(card(33)),
        ]
    );
    // Not legal at step 2: bottoming none. Neither `Done`, nor scoring, nor a second coin, nor
    // a card that is not in hand is offered while a card is to be bottomed.
    for action in [
        Action::Done,
        Action::SpendCoin,
        Action::ScoreCard(card(10)),
        Action::BottomCard(card(5)),
    ] {
        let mut copy = state.clone();
        assert!(
            copy.apply(action).is_err(),
            "{action:?} was legal in Bottom"
        );
    }
    card_12_never_scorable(&state, "while bottoming");
    apply_all(&mut state, &[Action::BottomCard(card(33))]);
    assert_eq!(state.hand(one), [card(12), card(10)]);
    assert_eq!(
        state.deck().last(),
        Some(&card(33)),
        "33 is the bottom card"
    );
    assert_eq!(state.phase(), Phase::Score, "back to scoring");
    // Not legal at step 2: bottoming 2 cards. A second card is rejected.
    for held in [card(12), card(10)] {
        let mut copy = state.clone();
        assert!(
            copy.apply(Action::BottomCard(held)).is_err(),
            "a second card could be bottomed"
        );
    }
    // Not legal after step 2: spending another coin this turn.
    assert!(!state.legal_actions().contains(&Action::SpendCoin));
    let mut copy = state.clone();
    assert!(copy.apply(Action::SpendCoin).is_err());
    card_12_never_scorable(&state, "after step 2");

    // 3. P1 scores card 10 on (0,-1), (0,0), (0,1). The Red at (0,0) is used a second time.
    assert!(state.legal_actions().contains(&Action::ScoreCard(card(10))));
    apply_all(&mut state, &[Action::ScoreCard(card(10))]);
    assert_eq!(state.scored(one), [card(1), card(10)]);
    assert_eq!(state.hand(one), [card(12)]);
    assert!(!state.legal_actions().contains(&Action::SpendCoin));
    card_12_never_scorable(&state, "after step 3");

    // 4. P1 ends scoring. REFRESH draws card 5.
    apply_all(&mut state, &[Action::Done]);

    // Expected: P1's scored pile is cards 1 and 10, 4 points. Coins: P1=2, P2=3.
    assert_eq!(state.scored(one), [card(1), card(10)]);
    let card_points: usize = state
        .scored(one)
        .iter()
        .map(|&c| usize::from(goal_card(c).points))
        .sum();
    assert_eq!(card_points, 4);
    assert_eq!((state.coins(one), state.coins(two)), (2, 3));
    // P1's hand is cards 12 and 5. Card 33 is the bottom card of the deck.
    assert_eq!(state.hand(one), [card(12), card(5)]);
    assert_eq!(state.deck().last(), Some(&card(33)));
    // The board is unchanged, and the turn has passed.
    assert_eq!(whole_board(&state), board_before);
    assert_eq!(state.to_move(), two);
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.scores(), [4 + 2, 3]);
}
