//! Checkers for the laws that concern turns, scoring and the end of the game (`LAWS.md`):
//! L5, L6, L7, L9, L10, L11, L12, L13, L14 and L15. The conservation laws L1 to L4 are in
//! `laws.rs`.
//!
//! [`check_state`] judges one state. [`GameChecker::check_step`] judges one action by comparing
//! the state before and after, and keeps what it needs to remember between steps. A test calls
//! both after every action of a game.
//!
//! These read a `GameState` through its public accessors only. Law L14 uses the naive matcher
//! and never `find_match`. What each ability phase should offer is worked out here from the board
//! alone, with the naive geometry, and never by asking the engine.
//!
//! Declared with `#[path = "common/turn_laws.rs"] mod turn_laws;`, next to
//! `#[path = "common/naive_matcher.rs"] mod naive_matcher;`.

use crate::naive_matcher::{naive_match, naive_touch};
use hearthex_core::{
    components, goal_card, Action, Color, GameState, Phase, Player, SpaceId, TokenId, TokenKind,
    TopTokens, SPACE_COUNT,
};

/// Law L12 allows this many turns: the bag holds 30 tokens and every turn pulls at least one.
/// A game can be shorter, because a Yellow's pulls take tokens too.
const MOST_TURNS: usize = 30;

/// The bag and the extras as a game is set up (`RULES.md` §3). The checker counts from here.
const BAG_AT_SETUP: usize = 30;
const EXTRAS_AT_SETUP: usize = 6;

/// Which end-of-game trigger fired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// The last token was pulled from the bag.
    Bag,
    /// The last goal card was drawn from the deck.
    Deck,
}

/// What a checked game did, for the tests that want to know the games were varied.
#[derive(Debug)]
pub struct GameReport {
    pub turns: usize,
    pub actions: usize,
    pub score_cards: usize,
    pub last_chance_score_cards: usize,
    pub trigger: Trigger,
    /// `Fire(Red)` actions taken.
    pub fire_reds: usize,
    /// Red moves that landed on the firing token.
    pub red_onto_firing: usize,
    /// `ScoreCard` actions on a turn in which a Red moved a token.
    pub scored_after_red_move: usize,
    /// `Fire(Yellow)` taken right after placing a token.
    pub fire_yellows: usize,
    /// Yellows fired by a Green: the target was a solid Yellow, or a hybrid whose Yellow was chosen.
    pub yellows_by_green: usize,
    /// Turns in which Yellows pulled two or more tokens (a Yellow chain).
    pub yellow_chain_turns: usize,
    /// The most tokens pulled in one turn, the turn's own pull included.
    pub most_pulls_in_turn: usize,
    /// The extras went into the bag during this game.
    pub extras_entered: bool,
    /// A Yellow's pull, not the turn's own, took the last token from the bag.
    pub ended_by_a_yellow_pull: bool,
    /// `Fire(Navy)`, `Fire(Purple)` and `Fire(Green)` taken right after placing a token.
    pub fire_navys: usize,
    pub fire_purples: usize,
    pub fire_greens: usize,
    /// Navy second moves, and those that moved the token the first move uncovered.
    pub navy_second_moves: usize,
    pub navy_second_uncovered: usize,
    /// Turns in which a Green chain fired a second token (two target choices in one turn).
    pub green_chains_of_two: usize,
    /// The longest run of Green target choices in one turn.
    pub longest_green_chain: usize,
    /// `Fire(color)` choices of a hybrid a Green had targeted.
    pub hybrid_choices: usize,
    /// Green fires that did nothing: the fired token had nothing to act on, so the turn went on
    /// to scoring (R-30).
    pub green_fires_with_nothing: usize,
}

/// The tokens on every space, bottom to top, read through the public accessors.
fn board_of(state: &GameState) -> Vec<Vec<TokenId>> {
    (0..SPACE_COUNT)
        .map(|i| state.stack(SpaceId::new(i).unwrap()).tokens().to_vec())
        .collect()
}

/// The space holding `token`, wherever it sits in the stack.
fn space_of(state: &GameState, token: TokenId) -> usize {
    board_of(state)
        .iter()
        .position(|stack| stack.contains(&token))
        .unwrap_or_else(|| panic!("{token:?} is not on the board"))
}

/// The occupied spaces touching `space`, lowest first, found by the naive test.
fn occupied_touching(state: &GameState, space: usize) -> Vec<usize> {
    (0..SPACE_COUNT)
        .filter(|&other| naive_touch(space, other))
        .filter(|&other| !state.stack(SpaceId::new(other).unwrap()).is_empty())
        .collect()
}

/// The top token of every space, read from the stacks. The checker builds this itself, apart
/// from the engine.
pub fn top_tokens(state: &GameState) -> TopTokens {
    std::array::from_fn(|i| {
        let space = SpaceId::new(i).unwrap();
        state.stack(space).top().map(|token| token.kind())
    })
}

/// Whether `action` pulls a token, worked out from the state before it: the turn's own `Pull`,
/// a `Fire(Yellow)` right after placing, a Yellow chosen from a hybrid a Green targeted, or a
/// Green targeting a solid Yellow (a solid token fires at once).
fn is_pull(before: &GameState, action: Action) -> bool {
    match (before.phase(), action) {
        (Phase::TurnStart, Action::Pull) => true,
        (Phase::AfterPlace | Phase::GreenAbility, Action::Fire(Color::Yellow)) => true,
        (Phase::GreenTarget, Action::Space(target)) => {
            top_of(before, target.index()).map(|token| token.kind())
                == Some(TokenKind::solid(Color::Yellow))
        }
        _ => false,
    }
}

/// Checks that hold in every state: L5, L11, L13, the tokens in hand and the extras, and what
/// each phase offers.
pub fn check_state(state: &GameState) {
    check_l5_stack_limit(state);
    check_l11_legal_moves(state);
    check_l13_score_is_the_sum(state);
    check_tokens_in_hand_and_extras(state);
    check_ability_offers(state);
}

/// Sky has no ability yet. The Sky pull request deletes this function and every use of it. It is
/// written out here on purpose, apart from the engine's own list.
fn available(color: Color) -> bool {
    color != Color::Sky
}

fn top_of(state: &GameState, space: usize) -> Option<TokenId> {
    state.stack(SpaceId::new(space).unwrap()).top()
}

fn height(state: &GameState, space: usize) -> usize {
    state.stack(SpaceId::new(space).unwrap()).len()
}

/// The spaces touching `space` that have room for one more token.
fn touching_with_room(state: &GameState, space: usize) -> Vec<usize> {
    (0..SPACE_COUNT)
        .filter(|&other| naive_touch(space, other))
        .filter(|&other| height(state, other) < 3)
        .collect()
}

/// The occupied spaces touching the Navy on `navy_space` whose top token can move one hex, leaving
/// out the top token `skip` (the one already moved).
fn navy_sources(state: &GameState, navy_space: usize, skip: Option<TokenId>) -> Vec<usize> {
    occupied_touching(state, navy_space)
        .into_iter()
        .filter(|&space| skip.is_none() || top_of(state, space) != skip)
        .filter(|&space| !touching_with_room(state, space).is_empty())
        .collect()
}

/// The occupied spaces touching the Green on `green_space` whose top token is unfired and has an
/// ability that exists.
fn green_targets(state: &GameState, green_space: usize) -> Vec<usize> {
    occupied_touching(state, green_space)
        .into_iter()
        .filter(|&space| {
            let token = top_of(state, space).expect("an occupied space has a top token");
            !state.fired_this_turn().contains(&token)
                && token.kind().colors().iter().any(|&c| available(c))
        })
        .collect()
}

fn occupied_count(state: &GameState) -> usize {
    (0..SPACE_COUNT)
        .filter(|&space| height(state, space) > 0)
        .count()
}

/// Whether `token`, wherever it is, has something to act on with the ability of `color`
/// (`RULES.md` §5.3).
fn has_target(state: &GameState, token: TokenId, color: Color) -> bool {
    let space = space_of(state, token);
    match color {
        Color::Red => !occupied_touching(state, space).is_empty(),
        Color::Navy => !navy_sources(state, space, None).is_empty(),
        Color::Purple => occupied_count(state) >= 2,
        Color::Green => !green_targets(state, space).is_empty(),
        Color::Yellow => true,
        Color::Sky => false,
    }
}

/// What every ability phase offers, worked out here from the board alone (`RULES.md` §5, §5.3,
/// R-17 to R-20, R-30). `AfterPlace` offers `Fire` for exactly the colors of the token that are
/// available, unfired and have something to act on. Sources, destinations and targets follow
/// each ability's rule. `NavySecondSource` needs the token the first move took, which only
/// [`GameChecker`] knows, so it is checked there.
fn check_ability_offers(state: &GameState) {
    let legal = state.legal_actions();
    let offered_spaces: Vec<usize> = legal
        .iter()
        .filter_map(|a| match a {
            Action::Space(space) => Some(space.index()),
            _ => None,
        })
        .collect();
    let only_spaces = |what: &str| {
        assert_eq!(
            legal.len(),
            offered_spaces.len(),
            "{what}: only spaces are offered"
        );
    };
    match state.phase() {
        Phase::Place => {
            let expected: Vec<usize> = (0..SPACE_COUNT).filter(|&i| height(state, i) < 3).collect();
            assert_eq!(
                offered_spaces, expected,
                "the places for a pulled token are not every space with room"
            );
            only_spaces("Place");
        }
        Phase::AfterPlace => {
            let token = state.firing().expect("after placing, a token may fire");
            let mut colors: Vec<Color> = token.kind().colors().to_vec();
            colors.sort();
            let mut expected = vec![Action::Done];
            expected.extend(
                colors
                    .into_iter()
                    .filter(|&color| available(color))
                    .filter(|_| !state.fired_this_turn().contains(&token))
                    .filter(|&color| has_target(state, token, color))
                    .map(Action::Fire),
            );
            assert_eq!(
                legal, expected,
                "the offers after placing {token:?} are wrong"
            );
        }
        Phase::RedSource => {
            let token = state.firing().expect("a Red is firing");
            assert_eq!(
                offered_spaces,
                occupied_touching(state, space_of(state, token)),
                "the Red sources are not the occupied neighbours"
            );
            only_spaces("Red source");
        }
        Phase::RedDestination => {
            let source = state.source().expect("a source was chosen").index();
            let expected: Vec<usize> = (0..SPACE_COUNT)
                .filter(|&i| i != source)
                .filter(|&i| height(state, i) < 3)
                .collect();
            assert_eq!(
                offered_spaces, expected,
                "the Red destinations are not every space but the source and full stacks"
            );
            only_spaces("Red destination");
        }
        Phase::NavyFirstSource => {
            let token = state.firing().expect("a Navy is firing");
            let expected = navy_sources(state, space_of(state, token), None);
            assert!(
                !expected.is_empty(),
                "a Navy was fired with nothing to move"
            );
            assert_eq!(offered_spaces, expected, "the first Navy sources are wrong");
            only_spaces("Navy first source");
        }
        Phase::NavyFirstDestination | Phase::NavySecondDestination => {
            let source = state.source().expect("a source was chosen").index();
            assert_eq!(
                offered_spaces,
                touching_with_room(state, source),
                "the Navy destinations are not the spaces touching the source with room"
            );
            only_spaces("Navy destination");
        }
        Phase::PurpleFirst => {
            let expected: Vec<usize> = (0..SPACE_COUNT).filter(|&i| height(state, i) > 0).collect();
            assert_eq!(
                offered_spaces, expected,
                "Purple must offer every occupied space"
            );
            only_spaces("Purple first");
        }
        Phase::PurpleSecond => {
            let source = state.source().expect("a first space was chosen").index();
            let expected: Vec<usize> = (0..SPACE_COUNT)
                .filter(|&i| i != source && height(state, i) > 0)
                .collect();
            assert_eq!(
                offered_spaces, expected,
                "Purple must offer every other occupied space"
            );
            only_spaces("Purple second");
        }
        Phase::GreenTarget => {
            let token = state.firing().expect("a Green is firing");
            let expected = green_targets(state, space_of(state, token));
            assert!(!expected.is_empty(), "a Green was fired with no target");
            assert_eq!(offered_spaces, expected, "the Green targets are wrong");
            only_spaces("Green target");
        }
        Phase::GreenAbility => {
            let token = state.firing().expect("a hybrid is being fired");
            let mut colors: Vec<Color> = token.kind().colors().to_vec();
            colors.sort();
            let expected: Vec<Action> = colors
                .into_iter()
                .filter(|&color| available(color))
                .map(Action::Fire)
                .collect();
            assert!(!expected.is_empty(), "a hybrid with no ability was fired");
            assert_eq!(legal, expected, "the hybrid's abilities are wrong");
        }
        _ => {}
    }
}

/// L5: no stack above 3.
pub fn check_l5_stack_limit(state: &GameState) {
    for index in 0..SPACE_COUNT {
        let height = state.stack(SpaceId::new(index).unwrap()).len();
        assert!(
            height <= 3,
            "L5: space {index} holds {height} tokens, not 3 or fewer"
        );
    }
}

/// L11: every listed action is accepted, every other action is rejected and changes nothing,
/// and the mask agrees with the list.
pub fn check_l11_legal_moves(state: &GameState) {
    let legal = state.legal_actions();
    assert!(
        legal.windows(2).all(|w| w[0].index() < w[1].index()),
        "L11: legal_actions is not in ascending order: {legal:?}"
    );
    assert_eq!(
        legal.is_empty(),
        state.is_terminal(),
        "L11: a game that is not over must have a legal action, and an over game none"
    );
    let mask = state.legal_mask();
    for (index, &masked) in mask.iter().enumerate() {
        let action = Action::from_index(index).unwrap();
        assert_eq!(
            masked,
            legal.contains(&action),
            "L11: legal_mask and legal_actions disagree about {action:?}"
        );
    }

    // One clone takes every rejected action in turn. A rejected action must leave it as it was.
    let mut probe = state.clone();
    for index in 0..Action::COUNT {
        let action = Action::from_index(index).unwrap();
        if legal.contains(&action) {
            let mut copy = state.clone();
            assert!(
                copy.apply(action).is_ok(),
                "L11: listed action {action:?} was rejected in phase {:?}",
                state.phase()
            );
        } else {
            assert!(
                probe.apply(action).is_err(),
                "L11: unlisted action {action:?} was accepted in phase {:?}",
                state.phase()
            );
        }
    }
    if &probe != state {
        let culprit = (0..Action::COUNT)
            .filter_map(Action::from_index)
            .filter(|a| !legal.contains(a))
            .find(|&action| {
                let mut copy = state.clone();
                let _ = copy.apply(action);
                &copy != state
            });
        panic!("L11: a rejected action changed the state: {culprit:?}");
    }
}

/// L13: each score equals the points on that player's scored cards plus their unspent coins.
pub fn check_l13_score_is_the_sum(state: &GameState) {
    let scores = state.scores();
    for player in Player::ALL {
        let card_points: usize = state
            .scored(player)
            .iter()
            .map(|&card| usize::from(goal_card(card).points))
            .sum();
        let expected = card_points + state.coins(player);
        assert_eq!(
            scores[player.index()],
            expected,
            "L13: {player:?} scores {}, but cards and coins add up to {expected}",
            scores[player.index()]
        );
    }
}

/// L1 mid-turn, for what a single state can show: a token is in hand exactly while it waits to
/// be placed (the turn's pull or a Yellow's pull), and the extras are either all there or all
/// moved into the bag, which only happens once the end has been triggered. Where the extras
/// should be, and when the end should trigger, is judged by [`GameChecker`], which counts.
fn check_tokens_in_hand_and_extras(state: &GameState) {
    let in_hand = state.held().len();
    assert_eq!(
        in_hand,
        usize::from(state.phase() == Phase::Place),
        "L1: {in_hand} tokens are in hand in phase {:?}",
        state.phase()
    );
    let extras = state.extras().len();
    assert!(
        extras == EXTRAS_AT_SETUP || extras == 0,
        "the extras were split: {extras} are left"
    );
    assert!(
        extras == EXTRAS_AT_SETUP || state.end_triggered(),
        "the extras went into the bag before the end was triggered"
    );
}

/// Remembers what a game has done so far, and checks each step against it.
#[derive(Default)]
pub struct GameChecker {
    turns: usize,
    pulls_this_turn: usize,
    yellow_pulls_this_turn: usize,
    most_pulls_in_turn: usize,
    /// Where the checker believes the tokens are: the bag and the extras. Counted here from
    /// every pull, apart from the engine, and compared with the engine after every action.
    bag_and_extras: Option<(usize, usize)>,
    extras_entered: bool,
    /// The checker's own view of the end: a pull has emptied the bag.
    bag_emptied: bool,
    /// The turn in which the end was first triggered.
    trigger_turn: Option<usize>,
    ended_by_a_yellow_pull: bool,
    fire_yellows: usize,
    yellows_by_green: usize,
    yellow_chain_turns: usize,
    actions: usize,
    score_cards: usize,
    last_chance_score_cards: usize,
    trigger: Option<Trigger>,
    fire_reds: usize,
    red_onto_firing: usize,
    red_moved_this_turn: bool,
    scored_after_red_move: usize,
    /// The tokens fired this turn, kept here so L9 does not rely on the engine's own list.
    fired: Vec<TokenId>,
    fire_navys: usize,
    fire_purples: usize,
    fire_greens: usize,
    /// The token a Navy moved first this turn, and the token that move uncovered, if any.
    navy_first_moved: Option<TokenId>,
    navy_uncovered: Option<TokenId>,
    navy_second_moves: usize,
    navy_second_uncovered: usize,
    /// Green target choices so far this turn.
    green_links: usize,
    green_chains_of_two: usize,
    longest_green_chain: usize,
    hybrid_choices: usize,
    green_fires_with_nothing: usize,
}

impl GameChecker {
    /// Check `action`, which took the game from `before` to `after`.
    pub fn check_step(&mut self, before: &GameState, action: Action, after: &GameState) {
        self.actions += 1;
        let mover = before.to_move();
        self.check_l6_board_changes(before, action, after);
        self.check_abilities(before, action, after);
        let pulls = is_pull(before, action);
        self.check_pulls(before, action, after, pulls);
        if after.phase() == Phase::NavySecondSource {
            self.check_navy_second_offers(after);
        }

        // L12: every turn starts with a pull that takes a token, and the game is short.
        if before.phase() == Phase::TurnStart {
            self.turns += 1;
            self.pulls_this_turn = 0;
            self.yellow_pulls_this_turn = 0;
            assert_eq!(action, Action::Pull, "L12: a turn must begin with a pull");
            assert!(
                after.bag().len() < before.bag().len(),
                "L12: the pull took no token from the bag"
            );
            assert!(
                !before.end_triggered(),
                "L12: a turn began after the end was triggered"
            );
            assert!(
                self.turns <= MOST_TURNS,
                "L12: turn {} is past the {MOST_TURNS} the game allows",
                self.turns
            );
        }
        if pulls {
            self.pulls_this_turn += 1;
            self.most_pulls_in_turn = self.most_pulls_in_turn.max(self.pulls_this_turn);
            if action != Action::Pull {
                self.yellow_pulls_this_turn += 1;
                if self.yellow_pulls_this_turn == 2 {
                    self.yellow_chain_turns += 1;
                }
                // A Green chain stops where a pull starts: the pulled token begins a new one.
                self.green_links = 0;
            }
        }

        // The turn ends with REFRESH, when Done is chosen in the score phase.
        if before.phase() == Phase::Score && action == Action::Done {
            assert!(
                self.pulls_this_turn >= 1,
                "L12: a turn ended without pulling a token"
            );

            // The fired list is cleared when the turn passes.
            self.fired.clear();
            self.red_moved_this_turn = false;
            self.navy_first_moved = None;
            self.navy_uncovered = None;
            self.green_links = 0;

            // L10: right after REFRESH the player holds a full hand, or the deck is empty.
            let hand = after.hand(mover).len();
            assert!(
                hand == components().hand_size || after.deck().is_empty(),
                "L10: after REFRESH {mover:?} holds {hand} cards and the deck holds {}",
                after.deck().len()
            );

            // The turn passes. If the end was triggered, the opponent gets the last chance.
            assert_eq!(after.to_move(), mover.other());
            let expected = if after.end_triggered() {
                Phase::LastChance
            } else {
                Phase::TurnStart
            };
            assert_eq!(after.phase(), expected, "the turn did not pass correctly");
        }
        if before.phase() == Phase::LastChance && action == Action::Done {
            assert_eq!(after.phase(), Phase::GameOver);
        }

        // Which trigger ended the game, the first time it fires.
        if !before.end_triggered() && after.end_triggered() {
            assert!(self.trigger.is_none());
            self.trigger_turn = Some(self.turns);
            self.trigger = Some(match (after.bag().is_empty(), after.deck().is_empty()) {
                (true, false) => Trigger::Bag,
                (false, true) => Trigger::Deck,
                other => panic!("the end triggered but (bag empty, deck empty) is {other:?}"),
            });
        }

        // L14: a card is scored only if its pattern was on the board just before, as the naive
        // matcher sees it. The card moves from the hand to the pile, and the tokens stay.
        if let Action::ScoreCard(card) = action {
            self.score_cards += 1;
            if self.red_moved_this_turn {
                self.scored_after_red_move += 1;
            }
            if before.phase() == Phase::LastChance {
                self.last_chance_score_cards += 1;
            }
            assert!(
                naive_match(goal_card(card), &top_tokens(before)),
                "L14: {card:?} was scored but its pattern was not on the board"
            );
            assert!(
                before.hand(mover).contains(&card),
                "{card:?} was not in the hand"
            );
            assert!(
                !after.hand(mover).contains(&card),
                "{card:?} is still in the hand"
            );
            assert_eq!(after.scored(mover).last(), Some(&card));
            assert_eq!(
                top_tokens(after),
                top_tokens(before),
                "scoring moved a token"
            );
        } else {
            assert_eq!(after.scored(Player::One), before.scored(Player::One));
            assert_eq!(after.scored(Player::Two), before.scored(Player::Two));
        }

        // L9: the engine's list of fired tokens is the one the checker kept, with no repeats.
        assert_eq!(
            after.fired_this_turn(),
            self.fired,
            "L9: the fired list does not match the Fire actions of this turn"
        );

        // L15: no score ever decreases.
        for player in Player::ALL {
            assert!(
                after.scores()[player.index()] >= before.scores()[player.index()],
                "L15: the score of {player:?} went from {} to {}",
                before.scores()[player.index()],
                after.scores()[player.index()]
            );
        }
    }

    /// L6: the only things an action does to the board are to place the held token on top of
    /// a stack, to move the top token of one stack onto the top of another (a Red's or a Navy's
    /// destination step), and to swap the top tokens of two stacks (Purple's second choice). The
    /// expected board is built from `before` alone.
    fn check_l6_board_changes(&self, before: &GameState, action: Action, after: &GameState) {
        let mut expected = board_of(before);
        match (before.phase(), action) {
            (Phase::Place, Action::Space(space)) => {
                let held = *before.held().last().expect("a token is held when placing");
                expected[space.index()].push(held);
            }
            (
                Phase::RedDestination | Phase::NavyFirstDestination | Phase::NavySecondDestination,
                Action::Space(destination),
            ) => {
                let source = before.source().expect("a destination follows a source");
                assert_ne!(source, destination, "L6: a token moved onto its own space");
                let moved = expected[source.index()]
                    .pop()
                    .expect("L6: a token was taken from an empty space");
                expected[destination.index()].push(moved);
            }
            (Phase::PurpleSecond, Action::Space(second)) => {
                let first = before.source().expect("a second space follows a first");
                assert_ne!(first, second, "L6: a token was swapped with itself");
                let a = expected[first.index()]
                    .pop()
                    .expect("L6: a token was taken from an empty space");
                let b = expected[second.index()]
                    .pop()
                    .expect("L6: a token was taken from an empty space");
                expected[first.index()].push(b);
                expected[second.index()].push(a);
            }
            _ => {}
        }
        assert_eq!(
            board_of(after),
            expected,
            "L6: {action:?} in {:?} changed the board in a way no rule allows",
            before.phase()
        );
    }

    /// L7 and L9 for the step that fires, targets or moves, plus the counts for the variety
    /// asserts.
    fn check_abilities(&mut self, before: &GameState, action: Action, after: &GameState) {
        match (before.phase(), action) {
            (Phase::AfterPlace, Action::Fire(color)) => {
                let token = before.firing().expect("a token is being fired");
                // L9: no token is fired twice in a turn.
                assert!(
                    !self.fired.contains(&token),
                    "L9: {token:?} was fired twice in one turn"
                );
                self.fired.push(token);
                match color {
                    Color::Red => self.fire_reds += 1,
                    Color::Navy => self.fire_navys += 1,
                    Color::Purple => self.fire_purples += 1,
                    Color::Green => self.fire_greens += 1,
                    Color::Yellow => self.fire_yellows += 1,
                    Color::Sky => panic!("{color:?} was fired, but it has no ability yet"),
                }
            }
            (Phase::GreenTarget, Action::Space(target)) => {
                let green = before.firing().expect("a Green is firing");
                // L7: the target was adjacent to the Green that fired it.
                assert!(
                    naive_touch(space_of(before, green), target.index()),
                    "L7: a Green fired the token on space {}, which is not adjacent to its own \
                     space",
                    target.index()
                );
                let token = top_of(before, target.index()).expect("a target is a token");
                // L9: the target had not been fired, and is fired from now on.
                assert!(
                    !self.fired.contains(&token),
                    "L9: {token:?} was fired twice in one turn"
                );
                self.fired.push(token);
                if token.kind() == TokenKind::solid(Color::Yellow) {
                    self.yellows_by_green += 1;
                }
                self.green_links += 1;
                self.longest_green_chain = self.longest_green_chain.max(self.green_links);
                if self.green_links == 2 {
                    self.green_chains_of_two += 1;
                }
                if after.phase() == Phase::Score {
                    self.green_fires_with_nothing += 1;
                }
            }
            (Phase::GreenAbility, Action::Fire(color)) => {
                self.hybrid_choices += 1;
                if color == Color::Yellow {
                    self.yellows_by_green += 1;
                }
                if after.phase() == Phase::Score {
                    self.green_fires_with_nothing += 1;
                }
            }
            (Phase::RedDestination, Action::Space(destination)) => {
                let token = before.firing().expect("a Red is firing");
                let firing_space = space_of(before, token);
                let source = before.source().expect("a source was chosen");
                // L7: the token that moves was adjacent to the firing token when chosen.
                assert!(
                    naive_touch(firing_space, source.index()),
                    "L7: a Red moved the token on space {}, which is not adjacent to its own \
                     space {firing_space}",
                    source.index()
                );
                self.red_moved_this_turn = true;
                if destination.index() == firing_space {
                    self.red_onto_firing += 1;
                }
            }
            (
                Phase::NavyFirstDestination | Phase::NavySecondDestination,
                Action::Space(destination),
            ) => {
                let first = before.phase() == Phase::NavyFirstDestination;
                let navy = before.firing().expect("a Navy is firing");
                let navy_space = space_of(before, navy);
                let source = before.source().expect("a source was chosen").index();
                // L7: the token was adjacent to the Navy, and it moves exactly one hex.
                assert!(
                    naive_touch(navy_space, source),
                    "L7: a Navy moved the token on space {source}, which is not adjacent to its \
                     own space {navy_space}"
                );
                assert!(
                    naive_touch(source, destination.index()),
                    "L7: a Navy moved a token from space {source} to space {}, which is not \
                     exactly one hex",
                    destination.index()
                );
                let stack = board_of(before)[source].clone();
                let moved = *stack.last().expect("a Navy moves a top token");
                if first {
                    self.navy_first_moved = Some(moved);
                    // The token under the one that moved, if any, is uncovered.
                    self.navy_uncovered = stack.len().checked_sub(2).map(|i| stack[i]);
                } else {
                    // R-17: never the same token twice.
                    assert_ne!(
                        Some(moved),
                        self.navy_first_moved,
                        "R-17: a Navy moved the same token twice"
                    );
                    self.navy_second_moves += 1;
                    if Some(moved) == self.navy_uncovered {
                        self.navy_second_uncovered += 1;
                    }
                }
            }
            _ => {}
        }
    }

    /// The pull bookkeeping. The checker counts the bag and the extras itself: a pull while the
    /// bag is empty moves all the extras in first (R-32), and a pull that takes the last token
    /// from the bag triggers the end (R-23). The engine must agree after every action.
    fn check_pulls(&mut self, before: &GameState, action: Action, after: &GameState, pulls: bool) {
        let (mut bag, mut extras) = *self.bag_and_extras.get_or_insert_with(|| {
            assert_eq!(
                before.bag().len(),
                BAG_AT_SETUP,
                "the game starts with 30 in the bag"
            );
            assert_eq!(before.extras().len(), EXTRAS_AT_SETUP);
            (BAG_AT_SETUP, EXTRAS_AT_SETUP)
        });

        if pulls {
            let from = if bag == 0 {
                before.extras()
            } else {
                before.bag()
            };
            if bag == 0 {
                assert!(extras > 0, "a pull found no token anywhere");
                bag = extras;
                extras = 0;
                self.extras_entered = true;
            }
            bag -= 1;
            if bag == 0 {
                self.bag_emptied = true;
                self.ended_by_a_yellow_pull |= action != Action::Pull;
            }
            // The pulled token is the one in hand, taken from where the checker says it was.
            assert!(before.held().is_empty(), "a pull while a token is in hand");
            assert_eq!(
                after.held().len(),
                1,
                "a pull puts exactly one token in hand"
            );
            assert!(
                from.contains(&after.held()[0]),
                "the pulled token did not come from the bag (or the extras, if the bag was empty)"
            );
            assert_eq!(after.phase(), Phase::Place, "a pulled token must be placed");
        } else {
            assert_ne!(
                after.phase(),
                Phase::Place,
                "a token was pulled without a pull"
            );
        }
        self.bag_and_extras = Some((bag, extras));

        assert_eq!(
            after.bag().len(),
            bag,
            "the bag holds a different number than counted"
        );
        assert_eq!(
            after.extras().len(),
            extras,
            "the extras are not where they were counted"
        );
        assert_eq!(
            after.end_triggered(),
            self.bag_emptied
                || after.deck().is_empty()
                || after.phase() == Phase::LastChance
                || after.phase() == Phase::GameOver,
            "the end trigger does not match the pulls counted, the deck and the phase"
        );
        if self.bag_emptied && !before.end_triggered() {
            // The pull that emptied the bag triggered the end in the same step.
            assert!(after.end_triggered());
            assert!(pulls, "the bag was emptied without a pull");
        }
    }

    /// What `NavySecondSource` offers: the adjacent top tokens that can move, except the one
    /// that moved first, then `Done`.
    fn check_navy_second_offers(&self, state: &GameState) {
        let navy = state.firing().expect("a Navy is firing");
        let first = self.navy_first_moved.expect("a first token has moved");
        let mut expected: Vec<Action> = navy_sources(state, space_of(state, navy), Some(first))
            .into_iter()
            .map(|i| Action::Space(SpaceId::new(i).unwrap()))
            .collect();
        expected.push(Action::Done);
        assert_eq!(
            state.legal_actions(),
            expected,
            "the second Navy sources are wrong"
        );
    }

    /// The report for a game that has ended. Panics if it has not.
    pub fn finish(self, last: &GameState) -> GameReport {
        assert!(last.is_terminal(), "the game did not end");
        assert!(
            self.turns <= MOST_TURNS,
            "L12: the game took {} turns",
            self.turns
        );
        // L12: the turn in which the end was triggered, the one in which the bag first became
        // empty if the bag did it, is the last full turn.
        assert_eq!(
            Some(self.turns),
            self.trigger_turn,
            "L12: the game ran past the turn that triggered the end"
        );
        GameReport {
            turns: self.turns,
            fire_yellows: self.fire_yellows,
            yellows_by_green: self.yellows_by_green,
            yellow_chain_turns: self.yellow_chain_turns,
            most_pulls_in_turn: self.most_pulls_in_turn,
            extras_entered: self.extras_entered,
            ended_by_a_yellow_pull: self.ended_by_a_yellow_pull,
            actions: self.actions,
            score_cards: self.score_cards,
            last_chance_score_cards: self.last_chance_score_cards,
            trigger: self.trigger.expect("a game ends only after a trigger"),
            fire_reds: self.fire_reds,
            red_onto_firing: self.red_onto_firing,
            scored_after_red_move: self.scored_after_red_move,
            fire_navys: self.fire_navys,
            fire_purples: self.fire_purples,
            fire_greens: self.fire_greens,
            navy_second_moves: self.navy_second_moves,
            navy_second_uncovered: self.navy_second_uncovered,
            green_chains_of_two: self.green_chains_of_two,
            longest_green_chain: self.longest_green_chain,
            hybrid_choices: self.hybrid_choices,
            green_fires_with_nothing: self.green_fires_with_nothing,
        }
    }
}
