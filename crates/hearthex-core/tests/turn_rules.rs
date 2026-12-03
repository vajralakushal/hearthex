//! The turn rules of `RULES.md` §4 (a turn), §6 (scoring), §7 (end of game) and §9 (decision
//! points), each tested on a hand-made position from [`Position`].
//!
//! The board used for scoring in these tests is a line along the `r = 0` row. Red at (-1,0) and
//! (0,0) with Green at (1,0) is card 1 (red, red, green).

#[path = "common/offers.rs"]
mod offers;
#[path = "common/sketch.rs"]
mod sketch;
use offers::Offers;

use hearthex_core::{
    components, goal_card, Action, CardId, Color, GameState, IllegalAction, Outcome, Phase, Player,
    Position, SpaceId, TokenId, TokenKind, SPACE_COUNT,
};
use sketch::{apply_all, at, card, solid};
use Color::{Green, Navy, Red, Yellow};
use Player::{One, Two};

/// Card 1 (red, red, green) is on the board.
fn red_red_green(position: Position) -> Position {
    position
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Green)])
}

fn score_phase() -> Position {
    Position::new().phase(Phase::Score).to_move(One)
}

fn space(index: usize) -> Action {
    Action::Space(SpaceId::new(index).unwrap())
}

/// Every goal card except `kept`, to park somewhere so the deck is as short as a test needs.
fn all_cards_but(kept: &[CardId]) -> Vec<CardId> {
    (1..=42)
        .filter_map(CardId::new)
        .filter(|c| !kept.contains(c))
        .collect()
}

/// Every token kind once per token, minus `kept`, stacked 3 high from space 0 up. Tests that
/// want a nearly empty bag use this to put the other tokens on the board (law L1).
fn tokens_parked_on_board(kept: &[TokenKind]) -> Vec<(SpaceId, Vec<TokenKind>)> {
    let mut leftover: Vec<TokenKind> = TokenId::all().map(TokenId::kind).collect();
    for kind in kept {
        let at = leftover.iter().position(|k| k == kind).unwrap();
        leftover.remove(at);
    }
    leftover
        .chunks(components().max_stack_height)
        .enumerate()
        .map(|(i, kinds)| (SpaceId::new(i).unwrap(), kinds.to_vec()))
        .collect()
}

fn assert_rejected_and_unchanged(state: &GameState, action: Action) {
    let mut copy = state.clone();
    assert_eq!(copy.apply(action), Err(IllegalAction), "{action:?}");
    assert_eq!(&copy, state, "{action:?} changed the state");
}

// ---- Scoring (§6) ----------------------------------------------------------------------------

#[test]
fn a_card_whose_pattern_is_not_on_the_board_cannot_be_scored() {
    // Red, Red, Navy: the third token is the wrong color for card 1.
    let state = score_phase()
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Navy)])
        .hand(One, &[card(1)])
        .build()
        .unwrap();
    assert_eq!(state.offers(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::ScoreCard(card(1)));
}

#[test]
fn a_covered_token_does_not_count() {
    // Navy lies on the Green: the top of (1,0) is Navy.
    let covered = red_red_green(score_phase())
        .stack(at(1, 0), &[solid(Green), solid(Navy)])
        .hand(One, &[card(1)])
        .build()
        .unwrap();
    assert_eq!(covered.offers(), [Action::Done]);

    // With the Green on top, the Navy beneath does not matter.
    let uncovered = red_red_green(score_phase())
        .stack(at(1, 0), &[solid(Navy), solid(Green)])
        .hand(One, &[card(1)])
        .build()
        .unwrap();
    assert!(uncovered.offers().contains(&Action::ScoreCard(card(1))));
}

#[test]
fn a_card_in_the_opponents_hand_cannot_be_scored() {
    let state = red_red_green(score_phase())
        .hand(Two, &[card(1)])
        .build()
        .unwrap();
    assert_eq!(state.offers(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::ScoreCard(card(1)));
}

#[test]
fn a_card_that_is_in_no_hand_cannot_be_scored() {
    // Card 1 is in the deck.
    let state = red_red_green(score_phase()).build().unwrap();
    assert_eq!(state.offers(), [Action::Done]);
}

#[test]
fn scoring_is_optional() {
    let mut state = red_red_green(score_phase())
        .hand(One, &[card(1), card(2)])
        .build()
        .unwrap();
    assert!(state.offers().contains(&Action::ScoreCard(card(1))));
    assert!(state.offers().contains(&Action::Done));

    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.hand(One), [card(1), card(2)]);
    assert!(state.scored(One).is_empty());
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.to_move(), Two);
}

#[test]
fn scoring_moves_the_card_from_hand_to_scored_pile_and_leaves_the_tokens() {
    let mut state = red_red_green(score_phase())
        .hand(One, &[card(5), card(1)])
        .build()
        .unwrap();
    let board_before: Vec<_> = (0..SPACE_COUNT)
        .map(|i| state.stack(SpaceId::new(i).unwrap()).clone())
        .collect();
    apply_all(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.hand(One), [card(5)]);
    assert_eq!(state.scored(One), [card(1)]);
    assert_eq!(state.phase(), Phase::Score, "still scoring");
    assert_eq!(state.to_move(), One);
    let board_after: Vec<_> = (0..SPACE_COUNT)
        .map(|i| state.stack(SpaceId::new(i).unwrap()).clone())
        .collect();
    assert_eq!(board_after, board_before);
    // The card is gone from the hand, so it cannot be scored twice.
    assert_rejected_and_unchanged(&state, Action::ScoreCard(card(1)));
}

#[test]
fn one_arrangement_can_score_several_cards() {
    // R-24. The Red at (0,0) is in two patterns: card 1 (red, red, green) on (-1,0), (0,0),
    // (1,0), and card 32 (red, red, red) on (0,-1), (0,0), (0,1).
    let mut state = score_phase()
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Green)])
        .stack(at(0, -1), &[solid(Red)])
        .stack(at(0, 1), &[solid(Red)])
        .hand(One, &[card(1), card(32)])
        .build()
        .unwrap();
    apply_all(
        &mut state,
        &[Action::ScoreCard(card(1)), Action::ScoreCard(card(32))],
    );
    assert_eq!(state.scored(One), [card(1), card(32)]);
}

#[test]
fn a_pattern_the_opponent_made_can_be_scored_after_a_whole_turn() {
    // R-25. Player Two moves. The pattern is already on the board: Two did not make it.
    let mut state = red_red_green(Position::new().to_move(Two))
        .hand(Two, &[card(1)])
        .build()
        .unwrap();

    // Not before the turn is played: no scoring at the start or while placing.
    assert_eq!(state.offers(), [Action::Pull]);
    apply_all(&mut state, &[Action::Pull]);
    assert_eq!(state.phase(), Phase::Place);
    assert!(state.offers().iter().all(|a| matches!(a, Action::Space(_))));
    apply_all(&mut state, &[Action::Space(at(2, -2)), Action::Done]);
    assert_eq!(state.phase(), Phase::Score);

    assert!(state.offers().contains(&Action::ScoreCard(card(1))));
    apply_all(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.scored(Two), [card(1)]);
}

// ---- Placing (§4.1) --------------------------------------------------------------------------

#[test]
fn a_turn_offers_pull_then_places_then_done_then_scoring() {
    let mut state = Position::new().seed(7).build().unwrap();
    assert_eq!(state.offers(), [Action::Pull]);
    apply_all(&mut state, &[Action::Pull]);
    assert_eq!(state.held().len(), 1);
    assert_eq!(state.offers().len(), SPACE_COUNT);

    apply_all(&mut state, &[space(0)]);
    assert!(state.held().is_empty());
    assert_eq!(state.stack(SpaceId::new(0).unwrap()).len(), 1);
    assert_eq!(state.offers(), [Action::Done]);

    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.to_move(), One, "scoring is part of the same turn");
}

#[test]
fn a_full_stack_is_not_a_legal_place_and_the_other_18_spaces_are() {
    let full = at(0, 0);
    let mut state = Position::new()
        .stack(full, &[solid(Red), solid(Navy), solid(Yellow)])
        .stack(at(1, 0), &[solid(Red), solid(Navy)])
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Pull]);

    let expected: Vec<Action> = (0..SPACE_COUNT)
        .filter(|&i| i != full.index())
        .map(space)
        .collect();
    assert_eq!(expected.len(), 18);
    assert_eq!(state.offers(), expected);
    assert_rejected_and_unchanged(&state, Action::Space(full));

    // A stack of 2 takes a third token.
    apply_all(&mut state, &[Action::Space(at(1, 0))]);
    assert_eq!(state.stack(at(1, 0)).len(), 3);
}

// ---- REFRESH (§4.3) --------------------------------------------------------------------------

/// P1 is in SCORE holding `hand`, with exactly `deck` as the deck. The other cards are in
/// Player Two's scored pile.
fn refresh_position(hand: &[CardId], deck: &[CardId]) -> GameState {
    let mut kept = hand.to_vec();
    kept.extend_from_slice(deck);
    score_phase()
        .hand(One, hand)
        .deck(deck)
        .scored(Two, &all_cards_but(&kept))
        .build()
        .unwrap()
}

#[test]
fn refresh_draws_up_to_2_from_the_top_of_the_deck() {
    let deck = [card(10), card(20), card(30)];
    let mut empty_hand = refresh_position(&[], &deck);
    apply_all(&mut empty_hand, &[Action::Done]);
    assert_eq!(empty_hand.hand(One), [card(10), card(20)]);
    assert_eq!(empty_hand.deck(), [card(30)]);
    assert!(!empty_hand.end_triggered());
    assert_eq!(empty_hand.phase(), Phase::TurnStart);
    assert_eq!(empty_hand.to_move(), Two);

    let mut one_card = refresh_position(&[card(5)], &deck);
    apply_all(&mut one_card, &[Action::Done]);
    assert_eq!(one_card.hand(One), [card(5), card(10)]);
    assert_eq!(one_card.deck(), [card(20), card(30)]);

    let mut full_hand = refresh_position(&[card(5), card(6)], &deck);
    apply_all(&mut full_hand, &[Action::Done]);
    assert_eq!(full_hand.hand(One), [card(5), card(6)]);
    assert_eq!(full_hand.deck(), deck);
    assert!(!full_hand.end_triggered());
}

#[test]
fn refresh_draws_fewer_when_the_deck_runs_short() {
    let mut state = refresh_position(&[], &[card(10)]);
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.hand(One), [card(10)]);
    assert!(state.deck().is_empty());
}

#[test]
fn refresh_after_scoring_draws_replacements() {
    let mut state = red_red_green(score_phase())
        .hand(One, &[card(1), card(2)])
        .deck(&[card(10), card(20)])
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::ScoreCard(card(1)), Action::Done]);
    assert_eq!(state.hand(One), [card(2), card(10)]);
    assert_eq!(state.deck()[0], card(20));
}

// ---- End of game (§7) ------------------------------------------------------------------------

#[test]
fn the_turn_that_pulls_the_last_token_is_followed_by_a_last_chance_then_game_over() {
    let bag = [solid(Yellow)];
    let extras = Color::ALL.map(solid);
    let kept: Vec<TokenKind> = bag.iter().chain(&extras).copied().collect();
    let mut position = Position::new().bag(&bag).extras(&extras);
    for (space, kinds) in tokens_parked_on_board(&kept) {
        position = position.stack(space, &kinds);
    }
    let mut state = position.hand(Two, &[card(7)]).build().unwrap();
    assert!(!state.end_triggered());
    let opponent_hand = state.hand(Two).to_vec();

    // Player One pulls the last token. The end is triggered, and One still finishes the turn.
    apply_all(&mut state, &[Action::Pull]);
    assert!(state.bag().is_empty());
    assert!(state.end_triggered());
    assert_eq!(state.to_move(), One);
    assert_eq!(state.phase(), Phase::Place);
    let free_space = at(2, 0);
    assert!(state.stack(free_space).is_empty());
    apply_all(&mut state, &[Action::Space(free_space), Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.to_move(), One);

    // One's REFRESH draws up to 2, then the opponent gets the last chance.
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.hand(One).len(), 2);
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Two);
    assert!(!state.is_terminal());
    assert_eq!(state.outcome(), None);

    // The last chance has no pull and no REFRESH: scoring or Done, nothing else.
    assert!(!state.offers().contains(&Action::Pull));
    let deck_before = state.deck().to_vec();
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::GameOver);
    assert!(state.is_terminal());
    assert!(state.offers().is_empty());
    assert!(state.legal_mask().iter().all(|&legal| !legal));
    assert_eq!(
        state.hand(Two),
        opponent_hand,
        "no REFRESH on the last chance"
    );
    assert_eq!(state.deck(), deck_before);
    assert!(state.outcome().is_some());
    assert_eq!(state.extras().len(), 6, "the extras were never needed");
}

#[test]
fn pulling_a_token_that_leaves_the_bag_non_empty_does_not_end_the_game() {
    let bag = [solid(Yellow), solid(Red)];
    let extras = Color::ALL.map(solid);
    let kept: Vec<TokenKind> = bag.iter().chain(&extras).copied().collect();
    let mut position = Position::new().bag(&bag).extras(&extras);
    for (space, kinds) in tokens_parked_on_board(&kept) {
        position = position.stack(space, &kinds);
    }
    let mut state = position.build().unwrap();
    apply_all(&mut state, &[Action::Pull]);
    assert_eq!(state.bag().len(), 1);
    assert!(!state.end_triggered());
}

#[test]
fn refresh_drawing_the_last_card_triggers_the_end() {
    // Deck of 1, hand of 0: REFRESH draws the last card.
    let mut one_left = refresh_position(&[], &[card(10)]);
    apply_all(&mut one_left, &[Action::Done]);
    assert!(one_left.end_triggered());
    assert_eq!(one_left.phase(), Phase::LastChance);
    assert_eq!(one_left.to_move(), Two);

    // Deck of 2, hand of 0: draws both.
    let mut two_left = refresh_position(&[], &[card(10), card(20)]);
    apply_all(&mut two_left, &[Action::Done]);
    assert!(two_left.end_triggered());
    assert_eq!(two_left.hand(One), [card(10), card(20)]);
    assert_eq!(two_left.phase(), Phase::LastChance);

    // Deck of 3, hand of 0: draws 2, one card is left, no end.
    let mut three_left = refresh_position(&[], &[card(10), card(20), card(30)]);
    apply_all(&mut three_left, &[Action::Done]);
    assert!(!three_left.end_triggered());
    assert_eq!(three_left.phase(), Phase::TurnStart);
}

#[test]
fn the_last_chance_can_score_what_matches_but_cannot_refresh() {
    let mut state = red_red_green(Position::new().phase(Phase::LastChance).to_move(Two))
        .hand(Two, &[card(1), card(2)])
        .build()
        .unwrap();
    assert!(state.end_triggered());
    assert_eq!(state.offers(), [Action::Done, Action::ScoreCard(card(1))]);
    // Card 2 (yellow, yellow, navy) is not on the board.
    assert_rejected_and_unchanged(&state, Action::ScoreCard(card(2)));

    apply_all(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.scored(Two), [card(1)]);
    assert_eq!(state.phase(), Phase::LastChance, "scoring does not end it");
    apply_all(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::GameOver);
    assert_eq!(state.hand(Two), [card(2)], "no card is drawn to replace it");
}

#[test]
fn nothing_is_legal_after_the_game_is_over() {
    let mut state = Position::new()
        .phase(Phase::LastChance)
        .to_move(Two)
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Done]);
    for index in 0..Action::COUNT {
        assert_rejected_and_unchanged(&state, Action::from_index(index).unwrap());
    }
}

// ---- Results (§7) ----------------------------------------------------------------------------

/// A finished game: P1 and P2 hold the given scored cards and coins, and the last chance is over.
fn finished(one: (&[CardId], usize), two: (&[CardId], usize)) -> GameState {
    let mut state = Position::new()
        .phase(Phase::LastChance)
        .to_move(Two)
        .scored(One, one.0)
        .coins(One, one.1)
        .scored(Two, two.0)
        .coins(Two, two.1)
        .build()
        .unwrap();
    apply_all(&mut state, &[Action::Done]);
    state
}

#[test]
fn the_score_is_the_card_points_plus_one_per_unspent_coin() {
    // Card 31 is worth 3 and card 1 is worth 2.
    assert_eq!(goal_card(card(31)).points, 3);
    assert_eq!(goal_card(card(1)).points, 2);
    let state = Position::new()
        .scored(One, &[card(31), card(1)])
        .coins(One, 2)
        .coins(Two, 3)
        .build()
        .unwrap();
    assert_eq!(state.scores(), [3 + 2 + 2, 3]);
    assert_eq!(state.coins_spent(One), 1);
}

#[test]
fn the_higher_score_wins() {
    // One: 3 + 3 coins = 6. Two: 2 + 3 coins = 5.
    let state = finished((&[card(31)], 3), (&[card(1)], 3));
    assert_eq!(state.scores(), [6, 5]);
    assert_eq!(state.outcome(), Some(Outcome::Win(One)));

    let state = finished((&[card(1)], 3), (&[card(31)], 3));
    assert_eq!(state.outcome(), Some(Outcome::Win(Two)));
}

#[test]
fn a_tied_score_goes_to_the_player_with_more_scored_cards() {
    // Both score 6. Two scored 2 cards, One scored 1.
    let state = finished((&[card(31)], 3), (&[card(1), card(2)], 2));
    assert_eq!(state.scores(), [6, 6]);
    assert_eq!(state.outcome(), Some(Outcome::Win(Two)));

    let state = finished((&[card(1), card(2)], 2), (&[card(31)], 3));
    assert_eq!(state.outcome(), Some(Outcome::Win(One)));
}

#[test]
fn a_tie_in_score_and_in_scored_cards_is_a_shared_win() {
    let state = finished((&[card(1), card(2)], 3), (&[card(3), card(4)], 3));
    assert_eq!(state.scores(), [7, 7]);
    assert_eq!(state.outcome(), Some(Outcome::SharedWin));
}

#[test]
fn illegal_actions_are_rejected_and_change_nothing() {
    // Player One has no coin, so `SpendCoin` is illegal too. (With a coin it is legal in SCORE.)
    let state = score_phase()
        .hand(One, &[card(1)])
        .coins(One, 0)
        .build()
        .unwrap();
    for action in [
        Action::Pull,
        space(3),
        Action::SpendCoin,
        Action::Fire(Red),
        Action::ScoreCard(card(1)),
        Action::BottomCard(card(1)),
        Action::PickToken(solid(Red)),
    ] {
        assert_rejected_and_unchanged(&state, action);
    }
}
