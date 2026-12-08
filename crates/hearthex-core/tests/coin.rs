//! Spending a coin: `RULES.md` §4.4 and §9, rulings R-11, R-12, R-13, R-22, R-23, R-27, R-28 and R-34.
//!
//! Each test starts from a hand-made position. Positions that sit in the middle of an ability are
//! reached by playing real actions from a built position. After every action the tests run the
//! conservation laws L1 to L4, so cards and coins are counted through `Bottom` as well.
//!
//! The board for scoring is the row `r = 0`: Red at (-1,0) and (0,0) with Green at (1,0) is card 1
//! (red, red, green). Red at (0,-1), (0,0) and (0,1) is card 32 (red, red, red). Card 2 (yellow,
//! yellow, navy) and card 12 (navy, navy, sky) are never on these boards.

mod common;
#[path = "common/sketch.rs"]
mod sketch;

use common::laws::check_all;
use hearthex_core::{
    components, goal_card, Action, ActionKind, CardId, Color, GameState, IllegalAction, Phase,
    Player, Position, SpaceId, TokenId, TokenKind, SPACE_COUNT,
};
use sketch::{apply_all, at, card, solid};
use Color::{Green, Navy, Purple, Red, Sky, Yellow};
use Player::{One, Two};

const RED_GREEN_HYBRID: usize = 2;

// ---- Helpers ---------------------------------------------------------------------------------

fn cards(numbers: &[usize]) -> Vec<CardId> {
    numbers.iter().map(|&n| card(n)).collect()
}

fn bottom(number: usize) -> Action {
    Action::BottomCard(card(number))
}

/// Every goal card except `kept`.
fn all_cards_but(kept: &[CardId]) -> Vec<CardId> {
    (1..=42)
        .filter_map(CardId::new)
        .filter(|c| !kept.contains(c))
        .collect()
}

/// `position` with exactly these hands and exactly this deck, from the top. The other cards sit
/// in the scored pile of `parked_with`, which keeps the deck as short as a test needs.
fn deal(
    position: Position,
    parked_with: Player,
    hands: [&[CardId]; 2],
    deck: &[CardId],
) -> Position {
    let kept: Vec<CardId> = hands
        .iter()
        .flat_map(|hand| hand.iter())
        .chain(deck)
        .copied()
        .collect();
    position
        .hand(One, hands[0])
        .hand(Two, hands[1])
        .deck(deck)
        .scored(parked_with, &all_cards_but(&kept))
}

/// Like [`deal`], and Player One's scored pile is `one_scored`. The rest are parked with Player Two.
fn deal_with_scored(
    position: Position,
    hands: [&[CardId]; 2],
    deck: &[CardId],
    one_scored: &[CardId],
) -> Position {
    let kept: Vec<CardId> = hands
        .iter()
        .flat_map(|hand| hand.iter())
        .chain(deck)
        .chain(one_scored)
        .copied()
        .collect();
    position
        .hand(One, hands[0])
        .hand(Two, hands[1])
        .deck(deck)
        .scored(One, one_scored)
        .scored(Two, &all_cards_but(&kept))
}

/// Apply the actions in order, each of which must be legal, and check L1 to L4 after every one.
fn go(state: &mut GameState, actions: &[Action]) {
    for action in actions {
        apply_all(state, std::slice::from_ref(action));
        check_all(state);
    }
}

fn assert_rejected_and_unchanged(state: &GameState, action: Action) {
    let mut copy = state.clone();
    assert_eq!(copy.apply(action), Err(IllegalAction), "{action:?}");
    assert_eq!(&copy, state, "{action:?} changed the state");
}

fn legal_without_coin(state: &GameState) -> Vec<Action> {
    state
        .legal_actions()
        .into_iter()
        .filter(|&action| action != Action::SpendCoin)
        .collect()
}

fn can_spend(state: &GameState) -> bool {
    state.legal_actions().contains(&Action::SpendCoin)
}

fn space(q: i32, r: i32) -> Action {
    Action::Space(at(q, r))
}

fn board_of(state: &GameState) -> Vec<Vec<TokenId>> {
    (0..SPACE_COUNT)
        .map(|i| state.stack(SpaceId::new(i).unwrap()).tokens().to_vec())
        .collect()
}

fn hybrid(position: usize) -> TokenKind {
    TokenKind::hybrid(position).expect("there are 6 hybrids")
}

/// Card 1 (red, red, green) is on the board.
fn red_red_green(position: Position) -> Position {
    position
        .stack(at(-1, 0), &[solid(Red)])
        .stack(at(0, 0), &[solid(Red)])
        .stack(at(1, 0), &[solid(Green)])
}

/// Card 1 and card 32 (red, red, red on (0,-1), (0,0), (0,1)) are both on the board.
fn red_red_green_and_red_red_red(position: Position) -> Position {
    red_red_green(position)
        .stack(at(0, -1), &[solid(Red)])
        .stack(at(0, 1), &[solid(Red)])
}

fn score_phase() -> Position {
    Position::new().phase(Phase::Score).to_move(One)
}

/// Whether `Phase::action_kinds` lists `SpendCoin` for the phase.
fn lists_coin(phase: Phase) -> bool {
    phase.action_kinds().contains(&ActionKind::SpendCoin)
}

/// A state in `phase`, reached by playing real actions, with Player One's hand 1 and 2, Player
/// Two's hand 3 and 4, the deck 5, 6, 7, ... and every player holding `coins` coins. The player
/// to move is Player One, or Player Two in the last chance.
fn reach(phase: Phase, coins: usize) -> GameState {
    let base = || {
        Position::new()
            .hand(One, &[card(1), card(2)])
            .hand(Two, &[card(3), card(4)])
            .coins(One, coins)
            .coins(Two, coins)
    };
    // One holds `held`, places it on (0,0) among `others`, and is in `AfterPlace`.
    let after_placing = |held: TokenKind, others: &[(SpaceId, &[TokenKind])]| {
        let mut position = base().phase(Phase::Place).held(held);
        for &(at_space, kinds) in others {
            position = position.stack(at_space, kinds);
        }
        let mut state = position.build().expect("a valid position");
        go(&mut state, &[space(0, 0)]);
        assert_eq!(state.phase(), Phase::AfterPlace);
        state
    };
    let then = |mut state: GameState, actions: &[Action]| {
        go(&mut state, actions);
        state
    };
    let navy_others = [
        (at(1, 0), &[solid(Green)][..]),
        (at(-1, 0), &[solid(Red)][..]),
    ];
    let state = match phase {
        Phase::TurnStart => base().build().unwrap(),
        Phase::Place => base().phase(Phase::Place).held(solid(Red)).build().unwrap(),
        Phase::AfterPlace => after_placing(solid(Red), &[(at(1, 0), &[solid(Green)][..])]),
        Phase::SkyPick => then(after_placing(solid(Sky), &[]), &[Action::Fire(Sky)]),
        Phase::RedSource => then(
            after_placing(solid(Red), &[(at(1, 0), &[solid(Navy)][..])]),
            &[Action::Fire(Red)],
        ),
        Phase::RedDestination => then(
            after_placing(solid(Red), &[(at(1, 0), &[solid(Navy)][..])]),
            &[Action::Fire(Red), space(1, 0)],
        ),
        Phase::NavyFirstSource => then(
            after_placing(solid(Navy), &navy_others),
            &[Action::Fire(Navy)],
        ),
        Phase::NavyFirstDestination => then(
            after_placing(solid(Navy), &navy_others),
            &[Action::Fire(Navy), space(1, 0)],
        ),
        Phase::NavySecondSource => then(
            after_placing(solid(Navy), &navy_others),
            &[Action::Fire(Navy), space(1, 0), space(1, -1)],
        ),
        Phase::NavySecondDestination => then(
            after_placing(solid(Navy), &navy_others),
            &[Action::Fire(Navy), space(1, 0), space(1, -1), space(-1, 0)],
        ),
        Phase::PurpleFirst => then(
            after_placing(solid(Purple), &[(at(1, 0), &[solid(Red)][..])]),
            &[Action::Fire(Purple)],
        ),
        Phase::PurpleSecond => then(
            after_placing(solid(Purple), &[(at(1, 0), &[solid(Red)][..])]),
            &[Action::Fire(Purple), space(1, 0)],
        ),
        Phase::GreenTarget => then(
            after_placing(solid(Green), &[(at(1, 0), &[solid(Red)][..])]),
            &[Action::Fire(Green)],
        ),
        Phase::GreenAbility => then(
            after_placing(solid(Green), &[(at(1, 0), &[hybrid(RED_GREEN_HYBRID)][..])]),
            &[Action::Fire(Green), space(1, 0)],
        ),
        Phase::Score => then(after_placing(solid(Red), &[]), &[Action::Done]),
        Phase::LastChance => base()
            .phase(Phase::LastChance)
            .to_move(Two)
            .build()
            .unwrap(),
        Phase::Bottom => then(reach(Phase::Score, coins), &[Action::SpendCoin]),
        Phase::GameOver => then(reach(Phase::LastChance, coins), &[Action::Done]),
    };
    assert_eq!(state.phase(), phase);
    check_all(&state);
    state
}

// ---- The eight cases of the §4.4 walkthrough --------------------------------------------------

#[test]
fn case_1_a_coin_before_pulling() {
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12]),
    )
    .build()
    .unwrap();
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(
        state.legal_actions(),
        [Action::Pull, Action::SpendCoin],
        "the start of a turn offers Pull and Spend coin"
    );

    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.phase(), Phase::Bottom);
    assert_eq!(state.hand(One), cards(&[1, 2, 10, 11]));
    assert_eq!(state.deck(), cards(&[12]));
    assert_eq!(state.coins(One), 2);

    go(&mut state, &[bottom(10), bottom(11)]);
    assert_eq!(state.hand(One), cards(&[1, 2]));
    assert_eq!(state.deck(), cards(&[12, 10, 11]));
    // The turn goes on at its start: pulling is still to come, and no second coin.
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.legal_actions(), [Action::Pull]);
    go(&mut state, &[Action::Pull]);
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.to_move(), One);
}

#[test]
fn case_2_a_coin_after_a_sky_pulls_three_before_placing() {
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12, 13]),
    )
    .phase(Phase::Place)
    .held(solid(Sky))
    .build()
    .unwrap();
    go(&mut state, &[space(0, 0), Action::Fire(Sky)]);
    assert_eq!(state.phase(), Phase::SkyPick);
    let held = state.held().to_vec();
    assert_eq!(held.len(), 3);
    let bag = state.bag().to_vec();
    let picks = legal_without_coin(&state);
    assert!(can_spend(&state));

    go(&mut state, &[Action::SpendCoin, bottom(10), bottom(11)]);
    assert_eq!(state.phase(), Phase::SkyPick, "back to the pick");
    assert_eq!(state.held(), held, "the three pulled tokens are untouched");
    assert_eq!(state.bag(), bag, "the bag is untouched");
    assert_eq!(legal_without_coin(&state), picks);
    assert!(!can_spend(&state));

    // The Sky finishes as always: keep one, place it, and it is not fired. No more coin.
    let kind = held[0].kind();
    go(&mut state, &[Action::PickToken(kind)]);
    assert_eq!(state.phase(), Phase::Place);
    assert!(!can_spend(&state));
    go(&mut state, &[space(1, 0)]);
    assert_eq!(state.phase(), Phase::Score, "the Sky's token is not fired");
    assert_eq!(state.fired_this_turn().len(), 1);
}

#[test]
fn case_2_a_coin_after_a_yellow_pulls_its_extra_token_before_placing() {
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12, 13]),
    )
    .phase(Phase::Place)
    .held(solid(Yellow))
    .build()
    .unwrap();
    go(&mut state, &[space(0, 0), Action::Fire(Yellow)]);
    assert_eq!(
        state.phase(),
        Phase::Place,
        "the Yellow's pull is to be placed"
    );
    let held = state.held().to_vec();
    assert_eq!(held.len(), 1);
    assert_eq!(state.fired_this_turn().len(), 1);

    go(&mut state, &[Action::SpendCoin, bottom(10), bottom(11)]);
    assert_eq!(state.phase(), Phase::Place);
    assert_eq!(state.held(), held, "the pulled token is still in hand");
    assert_eq!(state.fired_this_turn().len(), 1);
    assert!(!can_spend(&state));

    go(&mut state, &[space(1, 0)]);
    assert_eq!(
        state.phase(),
        Phase::AfterPlace,
        "the pulled token may fire"
    );
}

#[test]
fn case_3_a_coin_between_navys_two_moves() {
    // The Navy is placed on (0,0). The Green on (1,0) moves to (1,-1), which still touches the
    // Navy. The Red on (-1,0) is the only token the second move may take (R-17).
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12, 13]),
    )
    .phase(Phase::Place)
    .held(solid(Navy))
    .stack(at(1, 0), &[solid(Green)])
    .stack(at(-1, 0), &[solid(Red)])
    .build()
    .unwrap();
    go(
        &mut state,
        &[space(0, 0), Action::Fire(Navy), space(1, 0), space(1, -1)],
    );
    assert_eq!(state.phase(), Phase::NavySecondSource);
    let navy = state.firing();
    assert_eq!(legal_without_coin(&state), [space(-1, 0), Action::Done]);
    assert!(can_spend(&state));

    go(&mut state, &[Action::SpendCoin, bottom(10), bottom(11)]);
    assert_eq!(state.phase(), Phase::NavySecondSource);
    assert_eq!(state.firing(), navy);
    assert!(!can_spend(&state));
    // The Green that moved first is still not on offer: the Navy remembers it.
    assert_eq!(state.legal_actions(), [space(-1, 0), Action::Done]);

    // The second move finishes as always.
    go(&mut state, &[space(-1, 0)]);
    assert_eq!(state.phase(), Phase::NavySecondDestination);
    go(&mut state, &[space(-2, 0)]);
    assert_eq!(state.phase(), Phase::Score);
    assert!(state.stack(at(-1, 0)).is_empty());
    assert_eq!(
        state.stack(at(-2, 0)).top().map(TokenId::kind),
        Some(solid(Red))
    );
    assert_eq!(
        state.stack(at(1, -1)).top().map(TokenId::kind),
        Some(solid(Green))
    );
}

#[test]
fn case_3_a_coin_between_links_of_a_green_chain() {
    // Green A is placed on (0,0) and fires Green B on (1,0), which fires the Navy on (2,0).
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12, 13]),
    )
    .phase(Phase::Place)
    .held(solid(Green))
    .stack(at(1, 0), &[solid(Green)])
    .stack(at(2, 0), &[solid(Navy)])
    .build()
    .unwrap();
    go(&mut state, &[space(0, 0), Action::Fire(Green), space(1, 0)]);
    assert_eq!(state.phase(), Phase::GreenTarget, "the second link");
    let green_b = state.firing();
    let fired = state.fired_this_turn().to_vec();
    assert_eq!(fired.len(), 2);
    // Green A, on (0,0), is already fired, so the Navy is the only target.
    assert_eq!(legal_without_coin(&state), [space(2, 0)]);
    assert!(can_spend(&state));

    go(&mut state, &[Action::SpendCoin, bottom(10), bottom(11)]);
    assert_eq!(state.phase(), Phase::GreenTarget);
    assert_eq!(state.firing(), green_b);
    assert_eq!(state.fired_this_turn(), fired);
    assert_eq!(state.legal_actions(), [space(2, 0)]);

    // The chain finishes: the Navy moves the Green on (1,0) one hex.
    go(&mut state, &[space(2, 0)]);
    assert_eq!(state.phase(), Phase::NavyFirstSource);
    go(&mut state, &[space(1, 0), space(1, 1)]);
    assert_eq!(state.phase(), Phase::NavySecondSource);
    go(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.fired_this_turn().len(), 3);
}

#[test]
fn case_4_a_coin_during_score_then_a_newly_drawn_card_that_already_matches() {
    // Hold 1 after scoring card 1, draw 2, hold 3, bottom 1, hold 2. Card 32 is drawn and
    // matches at once (the Red on (0,0) serves both cards); card 2 is not on the board.
    let build = || {
        deal(
            both_cards_on_the_score_board(),
            Two,
            [&cards(&[1, 2]), &[]],
            &cards(&[32, 12, 13]),
        )
        .build()
        .unwrap()
    };
    // Bottoming the old card 2.
    let mut state = build();
    go(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.hand(One), cards(&[2]));
    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.hand(One), cards(&[2, 32, 12]));
    assert_eq!(state.phase(), Phase::Bottom);
    go(&mut state, &[bottom(2)]);
    assert_eq!(state.hand(One), cards(&[32, 12]));
    assert_eq!(state.phase(), Phase::Score);
    assert!(state.legal_actions().contains(&Action::ScoreCard(card(32))));
    go(&mut state, &[Action::ScoreCard(card(32))]);
    assert_eq!(state.scored(One), cards(&[1, 32]));
    assert_eq!(state.hand(One), cards(&[12]));
    assert_eq!(state.deck().last(), Some(&card(2)));

    // The player chooses what to bottom: the drawn card 12 instead.
    let mut state = build();
    go(
        &mut state,
        &[Action::ScoreCard(card(1)), Action::SpendCoin, bottom(12)],
    );
    assert_eq!(state.hand(One), cards(&[2, 32]));
    assert_eq!(state.deck().last(), Some(&card(12)));
    go(&mut state, &[Action::ScoreCard(card(32))]);
    assert_eq!(state.hand(One), cards(&[2]));
}

/// Cards 1 and 32 are both on the board: the Red on (0,0) is in both patterns.
fn both_cards_on_the_score_board() -> Position {
    red_red_green_and_red_red_red(score_phase())
}

#[test]
fn case_5_a_coin_that_draws_the_last_card_triggers_the_end() {
    // Deck of 2, hand of 2: the coin draws both cards, the deck is empty, the end is triggered.
    let mut state = deal(
        score_phase(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11]),
    )
    .build()
    .unwrap();
    assert!(!state.end_triggered());
    go(&mut state, &[Action::SpendCoin]);
    assert!(state.end_triggered(), "the draw took the last card (R-23)");
    assert!(state.deck().is_empty());
    assert_eq!(state.phase(), Phase::Bottom);

    // Bottoming refills the deck, and the end stays triggered.
    go(&mut state, &[bottom(10), bottom(11)]);
    assert_eq!(state.deck(), cards(&[10, 11]));
    assert!(state.end_triggered(), "the end stays triggered");

    // The player finishes the turn (scoring is still theirs) and REFRESH draws nothing: the hand
    // is back at 2.
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.to_move(), One);
    go(&mut state, &[Action::Done]);
    assert_eq!(state.hand(One), cards(&[1, 2]));
    assert_eq!(state.deck(), cards(&[10, 11]));
    // The opponent gets the last chance.
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Two);
    go(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
}

#[test]
fn case_5_the_turn_finishes_after_the_coin_took_the_last_card_in_the_middle_of_play() {
    // A coin before the pull: the end is triggered, but the player still pulls, places and scores.
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11]),
    )
    .build()
    .unwrap();
    go(&mut state, &[Action::SpendCoin, bottom(1), bottom(2)]);
    assert!(state.end_triggered());
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.hand(One), cards(&[10, 11]));
    go(&mut state, &[Action::Pull, space(0, 0), Action::Done]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.to_move(), One);
    go(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Two);
}

#[test]
fn case_5_refresh_after_a_coin_draws_from_whatever_the_deck_holds() {
    // The reading to confirm with Kushal: §4.4 says REFRESH "draws nothing" after the coin took
    // the last card. That is the usual result, as the hand is back at 2. Here P1 scores a card
    // after the coin, so the hand is at 1 and REFRESH draws up to 2 from the bottomed cards, as
    // §4.3 says, whatever the deck holds.
    let mut state = deal(
        red_red_green(score_phase()),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11]),
    )
    .build()
    .unwrap();
    go(
        &mut state,
        &[
            Action::SpendCoin,
            bottom(10),
            bottom(11),
            Action::ScoreCard(card(1)),
        ],
    );
    assert_eq!(state.hand(One), cards(&[2]));
    assert_eq!(state.deck(), cards(&[10, 11]));
    go(&mut state, &[Action::Done]);
    assert_eq!(state.hand(One), cards(&[2, 10]));
    assert_eq!(state.deck(), cards(&[11]));
    assert!(state.end_triggered());
}

#[test]
fn r35_refresh_may_draw_back_a_card_the_player_bottomed() {
    // R-35: a coin draws the last card of the deck, the player bottoms a card and scores a card,
    // and REFRESH draws the card just bottomed back, because the bottom is now the whole deck.
    // The hand is 2 at the start, the coin makes it 3, bottoming makes it 2, scoring makes it 1.
    let mut state = deal(
        red_red_green(score_phase()),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10]),
    )
    .build()
    .unwrap();
    go(&mut state, &[Action::SpendCoin]);
    assert!(state.deck().is_empty(), "the coin drew the last card");
    assert!(state.end_triggered(), "so the end is triggered (R-23)");

    // Card 2 does not match the board. It goes to the bottom, and card 1 scores.
    go(&mut state, &[bottom(2), Action::ScoreCard(card(1))]);
    assert_eq!(state.hand(One), cards(&[10]));
    assert_eq!(
        state.deck(),
        cards(&[2]),
        "the bottomed card is the whole deck"
    );

    // REFRESH draws up to 2, and the only card there is is the one just bottomed.
    go(&mut state, &[Action::Done]);
    assert_eq!(state.hand(One), cards(&[10, 2]));
    assert!(state.deck().is_empty());
    assert_eq!(
        state.phase(),
        Phase::LastChance,
        "the opponent's last chance"
    );
    assert_eq!(state.to_move(), Two);
}

#[test]
fn case_5_with_cards_bottomed_the_opponent_may_spend_a_coin_on_the_last_chance() {
    let mut state = deal(
        score_phase(),
        One,
        [&cards(&[1, 2]), &cards(&[3, 4])],
        &cards(&[10, 11]),
    )
    .build()
    .unwrap();
    go(
        &mut state,
        &[Action::SpendCoin, bottom(10), bottom(11), Action::Done],
    );
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Two);
    assert_eq!(state.deck(), cards(&[10, 11]));
    assert_eq!(
        state.legal_actions(),
        [Action::Done, Action::SpendCoin],
        "the deck is not empty, so the opponent may spend a coin"
    );

    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.coins(Two), 2);
    assert_eq!(state.hand(Two), cards(&[3, 4, 10, 11]));
    go(&mut state, &[bottom(10), bottom(3)]);
    assert_eq!(state.hand(Two), cards(&[4, 11]));
    assert_eq!(state.deck(), cards(&[10, 3]));
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.legal_actions(), [Action::Done], "one coin only");
    go(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
    assert_eq!(state.coins(One), 2);
    assert_eq!(state.coins(Two), 2);
}

#[test]
fn case_6_a_deck_of_one_draws_one_and_bottoms_one() {
    let mut state = deal(score_phase(), Two, [&cards(&[1, 2]), &[]], &cards(&[10]))
        .build()
        .unwrap();
    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(
        state.hand(One),
        cards(&[1, 2, 10]),
        "drew the 1 card there was"
    );
    assert!(state.deck().is_empty());
    assert!(state.end_triggered(), "it was the last card (R-23)");
    assert_eq!(state.phase(), Phase::Bottom);
    assert_eq!(
        state.legal_actions(),
        [bottom(1), bottom(2), bottom(10)],
        "one card has to be bottomed, and any of the three may be"
    );
    go(&mut state, &[bottom(2)]);
    assert_eq!(state.hand(One), cards(&[1, 10]), "keeps 2");
    assert_eq!(state.deck(), cards(&[2]));
    assert_eq!(state.phase(), Phase::Score);
}

#[test]
fn case_7_never_on_the_opponents_turn() {
    // Player One to move with no coin, Player Two with 3: One cannot spend, and Two's coins are
    // not touched by anything One does.
    let state = score_phase().coins(One, 0).coins(Two, 3).build().unwrap();
    assert!(!can_spend(&state));
    assert_rejected_and_unchanged(&state, Action::SpendCoin);

    // When One spends, only One's coins move.
    let mut state = score_phase().coins(One, 3).coins(Two, 3).build().unwrap();
    go(&mut state, &[Action::SpendCoin]);
    assert_eq!((state.coins(One), state.coins(Two)), (2, 3));
    assert_eq!((state.coins_spent(One), state.coins_spent(Two)), (1, 0));

    // Player Two to move with no coin cannot spend, whatever One holds.
    let state = score_phase()
        .to_move(Two)
        .coins(One, 3)
        .coins(Two, 0)
        .build()
        .unwrap();
    assert!(!can_spend(&state));
}

#[test]
fn case_7_the_opponents_hand_and_cards_are_not_touched_by_a_coin() {
    let mut state = deal(
        score_phase(),
        One,
        [&cards(&[1, 2]), &cards(&[3, 4])],
        &cards(&[10, 11, 12]),
    )
    .build()
    .unwrap();
    let opponent_scored = state.scored(Two).to_vec();
    go(&mut state, &[Action::SpendCoin, bottom(10), bottom(11)]);
    assert_eq!(state.hand(Two), cards(&[3, 4]));
    assert_eq!(state.scored(Two), opponent_scored);
    assert_eq!(state.coins(Two), 3);
    assert_eq!(state.coins_spent(Two), 0);
}

#[test]
fn case_8_never_with_an_empty_deck() {
    // The case that can occur: REFRESH drew the last card, and the opponent's last chance starts
    // with an empty deck. A coin would draw nothing, so it is not legal (R-28).
    let mut state = deal(score_phase(), Two, [&[], &cards(&[3, 4])], &cards(&[10]))
        .build()
        .unwrap();
    go(&mut state, &[Action::Done]);
    assert_eq!(state.phase(), Phase::LastChance);
    assert!(state.deck().is_empty());
    assert_eq!(state.coins(Two), 3);
    assert_eq!(state.legal_actions(), [Action::Done]);
    assert_rejected_and_unchanged(&state, Action::SpendCoin);

    // The same on a position built straight into the last chance, and in SCORE of the final turn.
    let last_chance = deal(
        Position::new().phase(Phase::LastChance).to_move(Two),
        Two,
        [&[], &cards(&[3, 4])],
        &[],
    )
    .build()
    .unwrap();
    assert!(!can_spend(&last_chance));
    let final_score = deal(score_phase(), Two, [&cards(&[1, 2]), &[]], &[])
        .build()
        .unwrap();
    assert!(final_score.end_triggered());
    assert!(!can_spend(&final_score));
    assert_rejected_and_unchanged(&final_score, Action::SpendCoin);

    // Mid-ability with an empty deck.
    let placing = deal(
        Position::new().phase(Phase::Place).held(solid(Red)),
        Two,
        [&cards(&[1, 2]), &[]],
        &[],
    )
    .build()
    .unwrap();
    assert!(!can_spend(&placing));
}

// ---- When a coin is legal ---------------------------------------------------------------------

#[test]
fn a_coin_is_legal_in_every_phase_that_lists_it_and_never_in_bottom_or_game_over() {
    let mut seen = 0;
    for phase in Phase::ALL {
        let state = reach(phase, 3);
        assert_eq!(
            can_spend(&state),
            lists_coin(phase),
            "{phase:?}: SpendCoin legal is not what Phase::action_kinds says"
        );
        if lists_coin(phase) {
            seen += 1;
            let mut copy = state.clone();
            go(&mut copy, &[Action::SpendCoin]);
        } else {
            assert_rejected_and_unchanged(&state, Action::SpendCoin);
        }
    }
    assert_eq!(seen, 16, "all 16 phases that list SpendCoin were reached");
    assert!(!lists_coin(Phase::Bottom));
    assert!(!lists_coin(Phase::GameOver));
}

#[test]
fn a_coin_returns_to_exactly_the_phase_it_interrupted() {
    for phase in Phase::ALL.into_iter().filter(|&p| lists_coin(p)) {
        let before = reach(phase, 3);
        let mover = before.to_move();
        let drawn = [before.deck()[0], before.deck()[1]];

        let mut state = before.clone();
        go(&mut state, &[Action::SpendCoin]);
        assert_eq!(state.phase(), Phase::Bottom, "{phase:?}");
        let mut hand_with_drawn = before.hand(mover).to_vec();
        hand_with_drawn.extend(drawn);
        assert_eq!(state.hand(mover), hand_with_drawn, "{phase:?}");
        go(
            &mut state,
            &[Action::BottomCard(drawn[0]), Action::BottomCard(drawn[1])],
        );

        assert_eq!(state.phase(), phase, "back in the interrupted phase");
        assert_eq!(state.to_move(), mover, "{phase:?}");
        assert_eq!(state.hand(mover), before.hand(mover), "{phase:?}");
        assert_eq!(state.held(), before.held(), "{phase:?}: held tokens");
        assert_eq!(state.firing(), before.firing(), "{phase:?}: firing token");
        assert_eq!(
            state.source(),
            before.source(),
            "{phase:?}: selected source"
        );
        assert_eq!(
            state.fired_this_turn(),
            before.fired_this_turn(),
            "{phase:?}: fired tokens"
        );
        assert_eq!(board_of(&state), board_of(&before), "{phase:?}: board");
        assert_eq!(state.bag(), before.bag(), "{phase:?}: bag");
        assert_eq!(state.extras(), before.extras(), "{phase:?}: extras");
        assert_eq!(
            state.end_triggered(),
            before.end_triggered(),
            "{phase:?}: end trigger"
        );
        // Everything else on offer is exactly what was on offer, and the coin is spent.
        assert_eq!(
            legal_without_coin(&state),
            legal_without_coin(&before),
            "{phase:?}: the offers changed"
        );
        assert!(!can_spend(&state), "{phase:?}: a second coin was offered");
        let mut deck_after = before.deck()[2..].to_vec();
        deck_after.extend(drawn);
        assert_eq!(state.deck(), deck_after, "{phase:?}: deck");
    }
}

#[test]
fn a_coin_is_not_legal_with_no_coins_in_any_phase() {
    for phase in Phase::ALL.into_iter().filter(|&p| lists_coin(p)) {
        let state = reach(phase, 0);
        assert!(!can_spend(&state), "{phase:?}");
        assert_rejected_and_unchanged(&state, Action::SpendCoin);
    }
}

#[test]
fn one_coin_per_turn_and_again_on_the_players_next_turn() {
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &cards(&[3, 4])],
        &cards(&[10, 11, 12, 13, 14]),
    )
    .build()
    .unwrap();
    assert!(can_spend(&state));
    go(&mut state, &[Action::SpendCoin]);
    assert!(
        !state.legal_actions().contains(&Action::SpendCoin),
        "not while bottoming"
    );
    go(&mut state, &[bottom(10), bottom(11)]);

    // Through the rest of the turn the coin is never offered again.
    for action in [Action::Pull, space(2, -2), Action::Done] {
        assert!(!can_spend(&state), "{:?}", state.phase());
        assert_rejected_and_unchanged(&state, Action::SpendCoin);
        go(&mut state, &[action]);
    }
    assert_eq!(state.phase(), Phase::Score);
    assert!(!can_spend(&state));
    assert_rejected_and_unchanged(&state, Action::SpendCoin);
    go(&mut state, &[Action::Done]);

    // Player Two's turn: Two has not spent, so Two may.
    assert_eq!(state.to_move(), Two);
    assert!(can_spend(&state));
    go(&mut state, &[Action::Pull, space(2, -1), Action::Done]);
    assert!(can_spend(&state), "Two has not spent a coin this turn");
    go(&mut state, &[Action::Done]);

    // Player One's next turn: the limit is per turn, so One may spend again.
    assert_eq!(state.to_move(), One);
    assert_eq!(state.phase(), Phase::TurnStart);
    assert_eq!(state.coins(One), 2);
    assert!(can_spend(&state));
    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.coins(One), 1);
}

#[test]
fn a_coin_spent_on_the_opponents_turn_does_not_count_against_the_players_own_turn() {
    // Both players spend a coin in the same round, each once.
    let mut state = deal(
        score_phase(),
        One,
        [&cards(&[1, 2]), &cards(&[3, 4])],
        &cards(&[10, 11, 12, 13, 14, 15]),
    )
    .build()
    .unwrap();
    go(
        &mut state,
        &[Action::SpendCoin, bottom(10), bottom(11), Action::Done],
    );
    assert_eq!(state.to_move(), Two);
    go(&mut state, &[Action::SpendCoin, bottom(12), bottom(13)]);
    assert_eq!((state.coins(One), state.coins(Two)), (2, 2));
}

#[test]
fn the_last_chance_is_a_turn_of_its_own_for_the_coin_limit() {
    // P2 spends a coin on their turn, P1 pulls the last token, and P2 may spend another coin on
    // the last chance: it is a turn of its own.
    let bag = [solid(Yellow), solid(Red)];
    let extras = Color::ALL.map(solid);
    let mut leftover: Vec<TokenKind> = TokenId::all().map(TokenId::kind).collect();
    for kind in bag.iter().chain(&extras) {
        let found = leftover.iter().position(|k| k == kind).unwrap();
        leftover.remove(found);
    }
    let mut position = deal(
        Position::new().to_move(Two).bag(&bag).extras(&extras),
        One,
        [&cards(&[1, 2]), &cards(&[3, 4])],
        &cards(&[10, 11, 12, 13, 14]),
    );
    for (i, kinds) in leftover.chunks(components().max_stack_height).enumerate() {
        position = position.stack(SpaceId::new(i).unwrap(), kinds);
    }
    let mut state = position.build().unwrap();
    let free = |n: usize| Action::Space(SpaceId::new(n).unwrap());

    go(&mut state, &[Action::SpendCoin, bottom(10), bottom(11)]);
    go(
        &mut state,
        &[Action::Pull, free(15), Action::Done, Action::Done],
    );
    assert_eq!(state.to_move(), One);
    assert!(!state.end_triggered());
    go(&mut state, &[Action::Pull, free(16)]);
    assert!(state.bag().is_empty());
    assert!(state.end_triggered());
    go(&mut state, &[Action::Done, Action::Done]);
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.to_move(), Two);
    assert!(can_spend(&state), "a fresh turn for the coin limit");
    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.coins(Two), 1);
    go(&mut state, &[bottom(12), bottom(13)]);
    assert!(!can_spend(&state), "one coin on the last chance");
}

// ---- What a coin does -------------------------------------------------------------------------

#[test]
fn a_coin_draws_up_to_two_and_bottoms_what_is_above_the_hand_size() {
    // Hand of 0, 1 and 2 against decks of 0, 1, 2 and 3 cards.
    let hand_cards = [1, 2];
    let deck_cards = [10, 11, 12];
    let two = components().hand_size;
    for hand_len in 0..=2 {
        for deck_len in 0..=3 {
            let hand = cards(&hand_cards[..hand_len]);
            let deck = cards(&deck_cards[..deck_len]);
            let context = format!("hand {hand_len}, deck {deck_len}");
            let mut state = deal(score_phase(), Two, [&hand, &[]], &deck)
                .build()
                .unwrap();

            if deck_len == 0 {
                assert!(!can_spend(&state), "{context}: nothing to draw (R-28)");
                continue;
            }
            let drawn = deck_len.min(2);
            let mut held = hand.clone();
            held.extend(&deck[..drawn]);
            let to_bottom = held.len().saturating_sub(two);

            go(&mut state, &[Action::SpendCoin]);
            assert_eq!(state.hand(One), held, "{context}: the hand after drawing");
            assert_eq!(state.coins(One), 2, "{context}");
            assert_eq!(state.coins_spent(One), 1, "{context}");
            assert_eq!(
                state.end_triggered(),
                drawn == deck_len,
                "{context}: the end triggers exactly when the draw empties the deck"
            );
            assert_eq!(
                state.phase() == Phase::Bottom,
                to_bottom > 0,
                "{context}: Bottom exactly when the hand is above {two}"
            );

            // Bottom the first cards in the hand, one at a time.
            let mut expected_deck: Vec<CardId> = deck[drawn..].to_vec();
            for (step, &card_to_bottom) in held.iter().take(to_bottom).enumerate() {
                assert_eq!(state.phase(), Phase::Bottom, "{context}: step {step}");
                go(&mut state, &[Action::BottomCard(card_to_bottom)]);
                expected_deck.push(card_to_bottom);
            }
            assert_eq!(state.phase(), Phase::Score, "{context}");
            assert_eq!(state.hand(One).len(), held.len() - to_bottom, "{context}");
            assert_eq!(state.hand(One), &held[to_bottom..], "{context}");
            assert_eq!(state.deck(), expected_deck, "{context}: the deck");
        }
    }
}

#[test]
fn the_player_loses_exactly_one_coin_and_it_counts_as_spent() {
    let mut state = score_phase().build().unwrap();
    assert_eq!((state.coins(One), state.coins_spent(One)), (3, 0));
    go(&mut state, &[Action::SpendCoin]);
    assert_eq!((state.coins(One), state.coins_spent(One)), (2, 1));
    assert_eq!((state.coins(Two), state.coins_spent(Two)), (3, 0));
    // The hand was empty, so nothing is to be bottomed.
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.hand(One).len(), 2);
}

#[test]
fn bottoming_shows_only_the_cards_in_hand_and_nothing_else() {
    let mut state = deal(
        red_red_green(score_phase()),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12]),
    )
    .build()
    .unwrap();
    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.phase(), Phase::Bottom);
    let in_hand = cards(&[1, 2, 10, 11]);
    let expected: Vec<Action> = in_hand.iter().map(|&c| Action::BottomCard(c)).collect();
    assert_eq!(state.legal_actions(), expected, "ascending card numbers");
    assert_eq!(state.legal_mask().iter().filter(|&&m| m).count(), 4);

    // Every other action is rejected and changes nothing: Done, ScoreCard (even for card 1, which
    // matches the board), SpendCoin, Pull, spaces, and cards that are not in hand.
    for index in 0..Action::COUNT {
        let action = Action::from_index(index).unwrap();
        if !expected.contains(&action) {
            assert_rejected_and_unchanged(&state, action);
        }
    }
    assert_rejected_and_unchanged(&state, Action::Done);
    assert_rejected_and_unchanged(&state, Action::ScoreCard(card(1)));
    assert_rejected_and_unchanged(&state, Action::SpendCoin);
    assert_rejected_and_unchanged(&state, bottom(12));
}

#[test]
fn bottomed_cards_go_to_the_very_bottom_so_earlier_ones_are_drawn_earlier() {
    let start = || {
        deal(
            score_phase(),
            Two,
            [&cards(&[1, 2]), &[]],
            &cards(&[10, 11, 12, 13]),
        )
        .build()
        .unwrap()
    };
    // Bottoming A then B leaves the deck ending A, B.
    let mut state = start();
    go(&mut state, &[Action::SpendCoin, bottom(1), bottom(2)]);
    assert_eq!(state.deck(), cards(&[12, 13, 1, 2]));
    // B then A leaves it ending B, A.
    let mut state = start();
    go(&mut state, &[Action::SpendCoin, bottom(2), bottom(1)]);
    assert_eq!(state.deck(), cards(&[12, 13, 2, 1]));
    // An old card and a drawn card may both be bottomed, in either order.
    let mut state = start();
    go(&mut state, &[Action::SpendCoin, bottom(11), bottom(2)]);
    assert_eq!(state.hand(One), cards(&[1, 10]));
    assert_eq!(state.deck(), cards(&[12, 13, 11, 2]));
    let mut state = start();
    go(&mut state, &[Action::SpendCoin, bottom(1), bottom(10)]);
    assert_eq!(state.hand(One), cards(&[2, 11]));
    assert_eq!(state.deck(), cards(&[12, 13, 1, 10]));
    // And the cards bottomed first are drawn first: the next draw takes them after the deck's own.
    let mut state = deal(
        score_phase(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11]),
    )
    .build()
    .unwrap();
    go(
        &mut state,
        &[Action::SpendCoin, bottom(2), bottom(1), Action::Done],
    );
    assert_eq!(state.deck(), cards(&[2, 1]));
}

#[test]
fn after_each_bottomed_card_the_player_is_still_bottoming_until_the_hand_is_down_to_two() {
    let mut state = deal(
        score_phase(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12]),
    )
    .build()
    .unwrap();
    go(&mut state, &[Action::SpendCoin, bottom(10)]);
    assert_eq!(state.phase(), Phase::Bottom, "3 cards in hand: one to go");
    assert_eq!(
        state.legal_actions(),
        [bottom(1), bottom(2), bottom(11)],
        "the bottomed card is no longer on offer"
    );
    assert_rejected_and_unchanged(&state, bottom(10));
    go(&mut state, &[bottom(2)]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.hand(One), cards(&[1, 11]));
}

#[test]
fn r34_after_spending_a_coin_a_player_can_score_only_once_the_hand_is_back_to_two_or_fewer() {
    // Card 1 is in hand and on the board, so it is scoreable until the coin is spent.
    let mut state = deal(
        red_red_green(score_phase()),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12]),
    )
    .build()
    .unwrap();
    assert!(state.legal_actions().contains(&Action::ScoreCard(card(1))));

    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(state.hand(One).len(), 4);
    for hand_size in [4, 3] {
        assert_eq!(state.hand(One).len(), hand_size);
        assert_eq!(state.phase(), Phase::Bottom);
        assert!(
            state
                .legal_actions()
                .iter()
                .all(|action| matches!(action, Action::BottomCard(_))),
            "with {hand_size} cards in hand only BottomCard is offered, not scoring or Done"
        );
        assert_rejected_and_unchanged(&state, Action::ScoreCard(card(1)));
        assert_rejected_and_unchanged(&state, Action::Done);
        go(&mut state, &[bottom(if hand_size == 4 { 10 } else { 11 })]);
    }

    assert_eq!(state.hand(One), cards(&[1, 2]));
    assert_eq!(
        state.phase(),
        Phase::Score,
        "back to 2 cards: scoring is open"
    );
    assert!(state.legal_actions().contains(&Action::ScoreCard(card(1))));
    go(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.scored(One), cards(&[1]));
}

#[test]
fn the_interrupted_ability_finishes_normally_for_a_sky_holding_three_tokens() {
    // The Sky pulls 3, the coin is spent, and the Sky still keeps one and returns two.
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12]),
    )
    .phase(Phase::Place)
    .held(solid(Sky))
    .build()
    .unwrap();
    go(&mut state, &[space(0, 0), Action::Fire(Sky)]);
    let held = state.held().to_vec();
    let bag_before = state.bag().len();
    go(&mut state, &[Action::SpendCoin, bottom(1), bottom(2)]);
    let kind = held[0].kind();
    go(&mut state, &[Action::PickToken(kind)]);
    assert_eq!(state.bag().len(), bag_before + 2, "two tokens go back");
    assert_eq!(state.held().len(), 1);
    go(&mut state, &[space(2, -2)]);
    assert_eq!(state.phase(), Phase::Score);
    assert_eq!(state.stack(at(2, -2)).top().map(TokenId::kind), Some(kind));
}

#[test]
fn a_coin_while_the_sky_token_waits_to_be_placed_still_ends_in_scoring() {
    // The Sky's kept token is not fired, even after a coin was spent in between.
    let mut state = deal(
        Position::new(),
        Two,
        [&cards(&[1, 2]), &[]],
        &cards(&[10, 11, 12]),
    )
    .phase(Phase::Place)
    .held(solid(Sky))
    .build()
    .unwrap();
    go(&mut state, &[space(0, 0), Action::Fire(Sky)]);
    let kind = state.held()[0].kind();
    go(&mut state, &[Action::PickToken(kind)]);
    assert_eq!(state.phase(), Phase::Place);
    go(&mut state, &[Action::SpendCoin, bottom(1), bottom(2)]);
    assert_eq!(state.phase(), Phase::Place);
    go(&mut state, &[space(2, -2)]);
    assert_eq!(
        state.phase(),
        Phase::Score,
        "not AfterPlace: the Sky's token is not fired"
    );
    assert_eq!(state.firing(), None);
}

// ---- Scores -----------------------------------------------------------------------------------

#[test]
fn an_unspent_coin_is_worth_one_coin_value_and_spending_one_lowers_the_score_by_it() {
    let coin_value = components().coin_value;
    assert_eq!(coin_value, 1);
    // P1 has scored card 31 (3 points) and holds cards 1 and 2. The deck's top two are card 32
    // and card 12; cards 1 and 32 match the board.
    let mut state = deal_with_scored(
        both_cards_on_the_score_board(),
        [&cards(&[1, 2]), &[]],
        &cards(&[32, 12, 13]),
        &[card(31)],
    )
    .build()
    .unwrap();
    let points = |c: usize| usize::from(goal_card(card(c)).points);
    let mine = |state: &GameState| state.scores()[One.index()];
    assert_eq!(mine(&state), points(31) + 3 * coin_value);
    let opponent_before = state.scores()[Two.index()];

    go(&mut state, &[Action::SpendCoin]);
    assert_eq!(
        mine(&state),
        points(31) + 2 * coin_value,
        "spending a coin lowers the score by exactly one coin"
    );
    go(&mut state, &[bottom(2), bottom(12)]);
    assert_eq!(
        mine(&state),
        points(31) + 2 * coin_value,
        "bottoming does not score"
    );

    // A card scored after the coin raises it by that card's points.
    go(&mut state, &[Action::ScoreCard(card(32))]);
    assert_eq!(mine(&state), points(31) + points(32) + 2 * coin_value);
    go(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(
        mine(&state),
        points(31) + points(32) + points(1) + 2 * coin_value
    );
    assert_eq!(
        state.scores()[Two.index()],
        opponent_before,
        "the opponent's score"
    );
}

#[test]
fn a_spent_coin_is_not_counted_in_the_final_score() {
    // Player Two's last chance: one coin spent, two kept. Final score: card points + 2.
    let mut state = deal_with_scored(
        Position::new().phase(Phase::LastChance).to_move(Two),
        [&[], &cards(&[3, 4])],
        &cards(&[10, 11, 12]),
        &[],
    )
    .build()
    .unwrap();
    assert_eq!(state.scores()[Two.index()], 3 + points_scored(&state, Two));
    go(
        &mut state,
        &[Action::SpendCoin, bottom(10), bottom(11), Action::Done],
    );
    assert!(state.is_terminal());
    assert_eq!(state.coins(Two), 2);
    assert_eq!(state.scores()[Two.index()], 2 + points_scored(&state, Two));
}

/// The points on Player's scored cards, coins left out.
fn points_scored(state: &GameState, player: Player) -> usize {
    state
        .scored(player)
        .iter()
        .map(|&c| usize::from(goal_card(c).points))
        .sum()
}

// ---- The last chance (R-22) --------------------------------------------------------------------

/// The opponent's last chance: Player Two to move holding cards 1 and 2, the board holds card 1's
/// pattern, and the deck is 10, 11, 12, ...
fn last_chance() -> Position {
    deal(
        red_red_green(Position::new().phase(Phase::LastChance).to_move(Two)),
        One,
        [&[], &cards(&[1, 2])],
        &cards(&[10, 11, 12, 13]),
    )
}

#[test]
fn last_chance_score_then_coin() {
    let mut state = last_chance().build().unwrap();
    assert_eq!(
        state.legal_actions(),
        [Action::Done, Action::SpendCoin, Action::ScoreCard(card(1))]
    );
    // Hold 1 after scoring, so the coin draws 2 and bottoms 1.
    go(&mut state, &[Action::ScoreCard(card(1)), Action::SpendCoin]);
    assert_eq!(state.hand(Two), cards(&[2, 10, 11]));
    assert_eq!(state.phase(), Phase::Bottom);
    go(&mut state, &[bottom(11)]);
    assert_eq!(state.phase(), Phase::LastChance, "back in the last chance");
    assert_eq!(state.hand(Two), cards(&[2, 10]));
    assert_eq!(state.deck(), cards(&[12, 13, 11]));
    assert_eq!(state.legal_actions(), [Action::Done], "only one coin");
    go(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
    assert_eq!(
        state.hand(Two),
        cards(&[2, 10]),
        "no REFRESH on the last chance"
    );
    assert_eq!(state.scored(Two), cards(&[1]));
    assert_eq!(state.coins(Two), 2);
}

#[test]
fn last_chance_coin_then_score() {
    let mut state = last_chance().build().unwrap();
    go(&mut state, &[Action::SpendCoin, bottom(10), bottom(11)]);
    assert_eq!(state.phase(), Phase::LastChance);
    assert_eq!(state.hand(Two), cards(&[1, 2]));
    assert!(!can_spend(&state), "only one coin");
    go(&mut state, &[Action::ScoreCard(card(1))]);
    assert_eq!(state.scored(Two), cards(&[1]));
    assert_eq!(state.phase(), Phase::LastChance, "scoring does not end it");
    assert!(!can_spend(&state));
    go(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
}

#[test]
fn last_chance_coin_then_done() {
    let mut state = last_chance().build().unwrap();
    go(&mut state, &[Action::SpendCoin, bottom(10), bottom(11)]);
    assert_eq!(state.phase(), Phase::LastChance);
    go(&mut state, &[Action::Done]);
    assert!(state.is_terminal());
    assert_eq!(state.coins(Two), 2);
    assert_eq!(
        state.coins(One),
        3,
        "the other player's coins are untouched"
    );
}

#[test]
fn last_chance_a_drawn_card_can_be_scored_on_the_same_chance() {
    // Hold 2 (cards 2 and 12), neither on the board. The deck's top is card 1, which is. The coin
    // draws it, the player bottoms the two old cards, and scores the drawn card.
    let mut state = deal(
        red_red_green(Position::new().phase(Phase::LastChance).to_move(Two)),
        One,
        [&[], &cards(&[2, 12])],
        &cards(&[1, 10, 11]),
    )
    .build()
    .unwrap();
    assert!(!state.legal_actions().contains(&Action::ScoreCard(card(1))));
    go(&mut state, &[Action::SpendCoin, bottom(2), bottom(12)]);
    assert_eq!(state.hand(Two), cards(&[1, 10]));
    assert!(state.legal_actions().contains(&Action::ScoreCard(card(1))));
    go(&mut state, &[Action::ScoreCard(card(1)), Action::Done]);
    assert!(state.is_terminal());
}

#[test]
fn a_coin_is_never_legal_after_the_game_is_over() {
    let state = reach(Phase::GameOver, 3);
    assert!(state.legal_actions().is_empty());
    assert_rejected_and_unchanged(&state, Action::SpendCoin);
    assert_rejected_and_unchanged(&state, bottom(1));
}
