//! Checkers for the laws that concern turns, scoring and the end of the game (`LAWS.md`):
//! L5, L6, L7, L8, L9, L10, L11, L12, L13, L14 and L15. The conservation laws L1 to L4 are in
//! `laws.rs`, and L3 and L4 are checked again here through the coin with a model of the deck.
//!
//! [`check_state`] judges one state. [`GameChecker::check_step`] judges one action by comparing
//! the state before and after, and keeps what it needs to remember between steps. A test calls
//! both after every action of a game.
//!
//! These read a `GameState` through its public accessors only. Law L14 uses the naive matcher
//! and never `find_match`. What each ability phase should offer is worked out here from the board
//! alone, with the naive geometry, and never by asking the engine. The same goes for the coin:
//! [`CardModel`] keeps the deck order, both hands and the coins, applies the rules of `RULES.md`
//! §4.3 and §4.4 to every action, and the engine must agree with it after every action.
//!
//! Declared with `#[path = "common/turn_laws.rs"] mod turn_laws;`, next to
//! `#[path = "common/naive_matcher.rs"] mod naive_matcher;`.

use crate::naive_matcher::{naive_match, naive_touch};
use hearthex_core::{
    components, goal_card, Action, CardId, Color, GameState, Phase, Player, SpaceId, TokenId,
    TokenKind, TopTokens, SPACE_COUNT,
};

/// Law L12 allows this many turns: the bag holds 30 tokens and every turn pulls at least one.
/// A game can be shorter, because a Yellow's and a Sky's pulls take tokens too.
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
    /// The most tokens pulled in one turn, the turn's own pull included. A Sky pulls 3.
    pub most_pulls_in_turn: usize,
    /// The extras went into the bag during this game.
    pub extras_entered: bool,
    /// A Yellow's pull, not the turn's own, took the last token from the bag.
    pub ended_by_a_yellow_pull: bool,
    /// `Fire(Sky)` taken right after placing a token.
    pub fire_skys: usize,
    /// Skys fired by a Green: the target was a solid Sky, or a hybrid whose Sky was chosen.
    pub skys_by_green: usize,
    /// `SkyPick` decisions where the three tokens in hand were of fewer than 3 different kinds.
    pub sky_picks_with_repeats: usize,
    /// Skys fired, by any route, with fewer than 3 tokens in the bag (the extras went in first),
    /// and with exactly 3.
    pub sky_fires_short_bag: usize,
    pub sky_fires_exact_three: usize,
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
    /// `SpendCoin` actions taken, by both players.
    pub coins_spent: usize,
    /// The phases in which a coin was spent, each once.
    pub coin_phases: Vec<Phase>,
    /// Coins spent in the opponent's `LastChance`.
    pub coins_in_last_chance: usize,
    /// Coins spent while the hand held fewer than 2 cards.
    pub coins_with_small_hand: usize,
    /// Coins whose draw took the last card from the deck, which triggers the end (R-23).
    pub coins_emptying_deck: usize,
}

/// The test's own picture of the goal cards and the coins. It is built from the first state of a
/// game and then changed by the rules of `RULES.md` §4.3 and §4.4 only, never by reading the
/// engine, and the engine is compared with it after every action.
#[derive(Debug, Clone)]
struct CardModel {
    /// Top card first.
    deck: Vec<CardId>,
    hands: [Vec<CardId>; 2],
    coins: [usize; 2],
}

impl CardModel {
    fn of(state: &GameState) -> CardModel {
        CardModel {
            deck: state.deck().to_vec(),
            hands: Player::ALL.map(|p| state.hand(p).to_vec()),
            coins: Player::ALL.map(|p| state.coins(p)),
        }
    }

    /// The mover draws `most` cards from the top of the deck, or as many as it has.
    fn draw(&mut self, mover: Player, most: usize) {
        let count = most.min(self.deck.len());
        let drawn: Vec<CardId> = self.deck.drain(..count).collect();
        self.hands[mover.index()].extend(drawn);
    }

    /// What `action` does to the cards and coins. `phase` is the phase it was taken in.
    fn apply(&mut self, mover: Player, phase: Phase, action: Action) {
        let hand = &mut self.hands[mover.index()];
        match (phase, action) {
            (Phase::Score | Phase::LastChance, Action::ScoreCard(card)) => {
                let at = hand.iter().position(|&c| c == card).expect("a held card");
                hand.remove(at);
            }
            // REFRESH: draw up to the hand size from whatever the deck holds.
            (Phase::Score, Action::Done) => {
                let missing = components().hand_size.saturating_sub(hand.len());
                self.draw(mover, missing);
            }
            // The coin: lose it, draw 2.
            (_, Action::SpendCoin) => {
                self.coins[mover.index()] -= 1;
                self.draw(mover, 2);
            }
            // A bottomed card goes to the very bottom of the deck at that moment.
            (Phase::Bottom, Action::BottomCard(card)) => {
                let at = hand.iter().position(|&c| c == card).expect("a held card");
                hand.remove(at);
                self.deck.push(card);
            }
            _ => {}
        }
    }
}

/// Whether the action is one the coin brings: spending it, or bottoming after it.
fn is_coin_action(action: Action) -> bool {
    matches!(action, Action::SpendCoin | Action::BottomCard(_))
}

/// The legal actions with `SpendCoin` left out. What each ability phase offers is worked out
/// without the coin, which is checked on its own by [`GameChecker`].
fn legal_without_coin(state: &GameState) -> Vec<Action> {
    state
        .legal_actions()
        .into_iter()
        .filter(|&action| action != Action::SpendCoin)
        .collect()
}

/// The points on a player's scored cards, coins left out.
fn card_points(state: &GameState, player: Player) -> usize {
    state
        .scored(player)
        .iter()
        .map(|&card| usize::from(goal_card(card).points))
        .sum()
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

/// The pulls a turn can make.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PullKind {
    /// The turn's own `Pull`.
    Turn,
    /// A Yellow's pull of one token.
    Yellow,
    /// A Sky's pull of three.
    Sky,
}

impl PullKind {
    fn tokens(self) -> usize {
        match self {
            PullKind::Turn | PullKind::Yellow => 1,
            PullKind::Sky => 3,
        }
    }
}

/// The pull `action` makes, worked out from the state before it: the turn's own `Pull`, a
/// `Fire(Yellow)` or `Fire(Sky)` right after placing, one chosen from a hybrid a Green targeted,
/// or a Green targeting a solid Yellow or Sky (a solid token fires at once).
fn pull_kind(before: &GameState, action: Action) -> Option<PullKind> {
    match (before.phase(), action) {
        (Phase::TurnStart, Action::Pull) => Some(PullKind::Turn),
        (Phase::AfterPlace | Phase::GreenAbility, Action::Fire(Color::Yellow)) => {
            Some(PullKind::Yellow)
        }
        (Phase::AfterPlace | Phase::GreenAbility, Action::Fire(Color::Sky)) => Some(PullKind::Sky),
        (Phase::GreenTarget, Action::Space(target)) => {
            match top_of(before, target.index()).map(|token| token.kind()) {
                Some(kind) if kind == TokenKind::solid(Color::Yellow) => Some(PullKind::Yellow),
                Some(kind) if kind == TokenKind::solid(Color::Sky) => Some(PullKind::Sky),
                _ => None,
            }
        }
        _ => None,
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

/// The occupied spaces touching the Green on `green_space` whose top token is unfired.
fn green_targets(state: &GameState, green_space: usize) -> Vec<usize> {
    occupied_touching(state, green_space)
        .into_iter()
        .filter(|&space| {
            let token = top_of(state, space).expect("an occupied space has a top token");
            !state.fired_this_turn().contains(&token)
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
        Color::Yellow | Color::Sky => true,
    }
}

/// What every ability phase offers, worked out here from the board alone (`RULES.md` §5, §5.3,
/// R-17 to R-20, R-30). `AfterPlace` offers `Fire` for exactly the colors of the token that are
/// unfired and have something to act on. Sources, destinations and targets follow
/// each ability's rule. `NavySecondSource` needs the token the first move took, which only
/// [`GameChecker`] knows, so it is checked there.
fn check_ability_offers(state: &GameState) {
    let legal = legal_without_coin(state);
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
            let expected: Vec<Action> = colors.into_iter().map(Action::Fire).collect();
            assert!(!expected.is_empty(), "a hybrid with no ability was fired");
            assert_eq!(legal, expected, "the hybrid's abilities are wrong");
        }
        Phase::SkyPick => {
            // One choice for each different kind among the three tokens in hand, in numbering
            // order.
            let mut kinds: Vec<TokenKind> = state.held().iter().map(|t| t.kind()).collect();
            kinds.sort_by_key(|kind| kind.index());
            kinds.dedup();
            let expected: Vec<Action> = kinds.into_iter().map(Action::PickToken).collect();
            assert_eq!(
                legal, expected,
                "the Sky offers one pick for each different kind in hand"
            );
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
/// be placed (the turn's pull, a Yellow's pull, or the token a Sky kept), 3 are in hand while a
/// Sky's pick is to be made, and the extras are either all there or all
/// moved into the bag, which only happens once the end has been triggered. Where the extras
/// should be, and when the end should trigger, is judged by [`GameChecker`], which counts.
fn check_tokens_in_hand_and_extras(state: &GameState) {
    let in_hand = state.held().len();
    let expected_in_hand = match state.phase() {
        Phase::Place => Some(1),
        Phase::SkyPick => Some(3),
        // While cards are bottomed, the tokens in hand are whatever the interrupted phase held.
        // They cannot change in `Bottom`, which [`GameChecker`] checks step by step.
        Phase::Bottom => None,
        _ => Some(0),
    };
    if let Some(expected) = expected_in_hand {
        assert_eq!(
            in_hand,
            expected,
            "L1: {in_hand} tokens are in hand in phase {:?}",
            state.phase()
        );
    }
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
    /// The checker's own view of the end: a pull has emptied the bag, or a Sky has brought the
    /// extras into a bag of fewer than 3.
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
    fire_skys: usize,
    skys_by_green: usize,
    sky_picks_with_repeats: usize,
    sky_fires_short_bag: usize,
    sky_fires_exact_three: usize,
    /// A Sky has picked its token and the token is still to be placed. That placing goes straight
    /// to scoring.
    sky_placing: bool,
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
    /// The deck, hands and coins as the rules say they should be. Set from the first state.
    model: Option<CardModel>,
    /// The mover has spent a coin in the turn in progress (L8). The last chance is a turn.
    coin_spent_this_turn: bool,
    /// The phase the coin in progress interrupted, while cards are still to be bottomed.
    interrupted_phase: Option<Phase>,
    /// The deck has been empty at some point: a REFRESH or a coin drew the last card (R-23).
    deck_emptied: bool,
    /// A turn has begun and has not yet passed. A turn begins with its first action, which is the
    /// pull or a coin spent before it.
    turn_begun: bool,
    coins_spent: usize,
    coin_phases: Vec<Phase>,
    coins_in_last_chance: usize,
    coins_with_small_hand: usize,
    coins_emptying_deck: usize,
}

impl GameChecker {
    /// Check what `state` offers for the coin, from the checker's own count of the coins, the
    /// deck and the hands: `SpendCoin` is offered in every phase but `Bottom` and `GameOver` when
    /// the mover has a coin, has not spent one this turn (L8) and the deck is not empty (R-28),
    /// and `Bottom` offers exactly `BottomCard` for each card in hand, in numbering order. Call it
    /// on the first state of a game too, as `check_step` judges every state after it.
    pub fn check_coin_offers(&mut self, state: &GameState) {
        let model = self.model.get_or_insert_with(|| CardModel::of(state));
        let mover = state.to_move();
        let legal = state.legal_actions();

        let can_spend = !matches!(state.phase(), Phase::Bottom | Phase::GameOver)
            && model.coins[mover.index()] > 0
            && !self.coin_spent_this_turn
            && !model.deck.is_empty();
        assert_eq!(
            legal.contains(&Action::SpendCoin),
            can_spend,
            "SpendCoin is {}offered in phase {:?} with {} coins, {} coin spent this turn and \
             {} cards in the deck",
            if can_spend { "not " } else { "" },
            state.phase(),
            model.coins[mover.index()],
            if self.coin_spent_this_turn { "a" } else { "no" },
            model.deck.len()
        );

        let bottoms: Vec<Action> = legal
            .iter()
            .copied()
            .filter(|action| matches!(action, Action::BottomCard(_)))
            .collect();
        if state.phase() == Phase::Bottom {
            let mut hand = model.hands[mover.index()].clone();
            hand.sort_by_key(|card| card.number());
            let expected: Vec<Action> = hand.into_iter().map(Action::BottomCard).collect();
            assert_eq!(
                legal, expected,
                "Bottom must offer BottomCard for each card in hand, and nothing else"
            );
        } else {
            assert!(
                bottoms.is_empty(),
                "BottomCard is offered outside Bottom, in phase {:?}",
                state.phase()
            );
        }
    }

    /// The coin and the goal cards: the model applies the action, the engine must agree with it
    /// on the deck order, both hands and the coins (L3, L4), L8 holds, and a coin or a bottomed
    /// card changes nothing else. `before` is the state before `action`.
    fn check_cards_and_coins(&mut self, before: &GameState, action: Action, after: &GameState) {
        let mover = before.to_move();
        let model = self.model.get_or_insert_with(|| CardModel::of(before));
        let hand_before = model.hands[mover.index()].len();
        model.apply(mover, before.phase(), action);
        let model = model.clone();

        assert_eq!(
            after.deck(),
            model.deck,
            "the deck is not what the rules give"
        );
        for player in Player::ALL {
            assert_eq!(
                after.hand(player),
                model.hands[player.index()],
                "the hand of {player:?} is not what the rules give after {action:?}"
            );
            assert_eq!(
                after.coins(player),
                model.coins[player.index()],
                "the coins of {player:?} are not what the rules give after {action:?}"
            );
        }
        // L3 and L4 through `Bottom`: the model itself conserves the cards and the coins, which
        // the counts below confirm against the engine.
        let cards_in_play = after.deck().len()
            + Player::ALL
                .iter()
                .map(|&p| after.hand(p).len() + after.scored(p).len())
                .sum::<usize>();
        assert_eq!(cards_in_play, 42, "L3: {cards_in_play} cards are in play");
        let coins_in_play: usize = Player::ALL
            .iter()
            .map(|&p| after.coins(p) + after.coins_spent(p))
            .sum();
        assert_eq!(coins_in_play, 6, "L4: {coins_in_play} coins exist");
        if model.deck.is_empty() {
            self.deck_emptied = true;
        }

        match action {
            Action::SpendCoin => {
                // L8: at most one coin per turn.
                assert!(
                    !self.coin_spent_this_turn,
                    "L8: {mover:?} spent a second coin in one turn"
                );
                self.coin_spent_this_turn = true;
                self.coins_spent += 1;
                if !self.coin_phases.contains(&before.phase()) {
                    self.coin_phases.push(before.phase());
                }
                if before.phase() == Phase::LastChance {
                    self.coins_in_last_chance += 1;
                }
                if hand_before < components().hand_size {
                    self.coins_with_small_hand += 1;
                }
                if after.deck().is_empty() {
                    self.coins_emptying_deck += 1;
                }
                // The coin is lost and counted as spent.
                assert_eq!(after.coins(mover) + 1, before.coins(mover));
                assert_eq!(after.coins_spent(mover), before.coins_spent(mover) + 1);
                // The hand is above the hand size exactly when cards are to be bottomed.
                if model.hands[mover.index()].len() > components().hand_size {
                    assert_eq!(after.phase(), Phase::Bottom, "cards are to be bottomed");
                    self.interrupted_phase = Some(before.phase());
                } else {
                    assert_eq!(
                        after.phase(),
                        before.phase(),
                        "the coin did not return to the phase it interrupted"
                    );
                }
            }
            Action::BottomCard(_) => {
                if model.hands[mover.index()].len() > components().hand_size {
                    assert_eq!(
                        after.phase(),
                        Phase::Bottom,
                        "more cards are to be bottomed"
                    );
                } else {
                    let interrupted = self.interrupted_phase.take().expect("a coin came first");
                    assert_eq!(
                        after.phase(),
                        interrupted,
                        "after the last card was bottomed the game did not return to {interrupted:?}"
                    );
                }
            }
            _ => {}
        }

        if is_coin_action(action) {
            // Nothing else moves: not a token, not the mid-ability state, not the turn.
            assert_eq!(after.to_move(), before.to_move());
            assert_eq!(after.held(), before.held(), "a coin moved a held token");
            assert_eq!(after.bag(), before.bag(), "a coin touched the bag");
            assert_eq!(after.extras(), before.extras(), "a coin touched the extras");
            assert_eq!(
                after.firing(),
                before.firing(),
                "a coin changed the firing token"
            );
            assert_eq!(after.source(), before.source(), "a coin changed the source");
            assert_eq!(
                after.fired_this_turn(),
                before.fired_this_turn(),
                "a coin changed the fired tokens"
            );
            for player in Player::ALL {
                assert_eq!(after.scored(player), before.scored(player));
            }
        }
    }

    /// Check `action`, which took the game from `before` to `after`.
    pub fn check_step(&mut self, before: &GameState, action: Action, after: &GameState) {
        self.actions += 1;
        let mover = before.to_move();
        self.check_cards_and_coins(before, action, after);
        self.check_l6_board_changes(before, action, after);
        self.check_abilities(before, action, after);
        let pull = pull_kind(before, action);
        self.check_pulls(before, action, after, pull);
        self.check_sky_steps(before, action, after);
        if after.phase() == Phase::NavySecondSource {
            self.check_navy_second_offers(after);
        }

        // L12: every turn starts with a pull that takes a token, possibly after a coin, and the
        // game is short.
        if before.phase() == Phase::TurnStart {
            assert!(
                matches!(action, Action::Pull | Action::SpendCoin),
                "L12: a turn must begin with a pull, or with a coin before it"
            );
            if !self.turn_begun {
                self.turn_begun = true;
                self.turns += 1;
                self.pulls_this_turn = 0;
                self.yellow_pulls_this_turn = 0;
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
            if action == Action::Pull {
                assert!(
                    after.bag().len() < before.bag().len(),
                    "L12: the pull took no token from the bag"
                );
            }
        }
        if let Some(kind) = pull {
            self.pulls_this_turn += kind.tokens();
            self.most_pulls_in_turn = self.most_pulls_in_turn.max(self.pulls_this_turn);
            if kind == PullKind::Yellow {
                self.yellow_pulls_this_turn += 1;
                if self.yellow_pulls_this_turn == 2 {
                    self.yellow_chain_turns += 1;
                }
            }
            if kind != PullKind::Turn {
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
            // L8: the turn passes, and the next player (or the same player's last chance) may
            // spend a coin again.
            self.coin_spent_this_turn = false;
            self.turn_begun = false;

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
            // The checker's own count says whether the bag did it: the bag was emptied, or a Sky
            // brought the extras into a bag of fewer than 3, which leaves the bag not empty. Or
            // the deck did it: a REFRESH or a coin drew the last card.
            self.trigger = Some(match (self.bag_emptied, self.deck_emptied) {
                (true, false) => Trigger::Bag,
                (false, true) => Trigger::Deck,
                other => panic!("the end triggered but (bag trigger, deck trigger) is {other:?}"),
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

        // L15 (R-33): the score during a game is the points on the scored cards, and it never
        // decreases. The engine's `card_points()` is held to that, and to `card_points` above,
        // which adds the cards up by independent code. No card ever leaves a scored pile.
        for player in Player::ALL {
            let (was, now) = (
                before.card_points()[player.index()],
                after.card_points()[player.index()],
            );
            assert!(
                now >= was,
                "L15: the points on the scored cards of {player:?} went from {was} to {now}"
            );
            assert_eq!(now, card_points(after, player));
            assert_eq!(was, card_points(before, player));
            assert!(
                after.scored(player).starts_with(before.scored(player)),
                "L15: a card left the scored pile of {player:?}"
            );
            // `scores()` is the card points plus the unspent coins (the bracketed number of
            // R-33). It changes in exactly two ways: up, by a scored card, or down by one coin
            // value, by a spent coin.
            let (was, now) = (
                before.scores()[player.index()],
                after.scores()[player.index()],
            );
            if action == Action::SpendCoin && player == mover {
                assert_eq!(
                    now + components().coin_value,
                    was,
                    "a coin lowers the score by one coin"
                );
            } else {
                assert!(
                    now >= was,
                    "L15: the score of {player:?} went from {was} to {now}"
                );
            }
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
                    Color::Sky => self.fire_skys += 1,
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
                if token.kind() == TokenKind::solid(Color::Sky) {
                    self.skys_by_green += 1;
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
                if color == Color::Sky {
                    self.skys_by_green += 1;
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

    /// The pull bookkeeping. The checker counts the bag and the extras itself. A pull of one
    /// token while the bag is empty moves all the extras in first (R-32), and a pull that takes
    /// the last token from the bag triggers the end (R-23). A Sky pulls 3, and if the bag holds
    /// fewer than 3 the extras go in first, which triggers the end by itself (R-29). A Sky that
    /// takes exactly the last 3 triggers it too. When the Sky's pick is made, 2 tokens go back in
    /// the bag. The engine must agree after every action.
    fn check_pulls(
        &mut self,
        before: &GameState,
        action: Action,
        after: &GameState,
        pull: Option<PullKind>,
    ) {
        let (mut bag, mut extras) = *self.bag_and_extras.get_or_insert_with(|| {
            assert_eq!(
                before.bag().len(),
                BAG_AT_SETUP,
                "the game starts with 30 in the bag"
            );
            assert_eq!(before.extras().len(), EXTRAS_AT_SETUP);
            (BAG_AT_SETUP, EXTRAS_AT_SETUP)
        });

        if let Some(kind) = pull {
            let wanted = kind.tokens();
            let needs_extras = bag < wanted;
            let from: Vec<TokenId> = if needs_extras {
                before
                    .bag()
                    .iter()
                    .chain(before.extras())
                    .copied()
                    .collect()
            } else {
                before.bag().to_vec()
            };
            if kind == PullKind::Sky {
                if bag < wanted {
                    self.sky_fires_short_bag += 1;
                } else if bag == wanted {
                    self.sky_fires_exact_three += 1;
                }
            }
            if needs_extras {
                assert!(
                    extras > 0 && bag + extras >= wanted,
                    "a pull of {wanted} found fewer than {wanted} tokens anywhere"
                );
                bag += extras;
                extras = 0;
                self.extras_entered = true;
                // A Sky that needed the extras triggered the end by bringing them in, though the
                // bag is not empty. (A one-token pull that needed them found the bag already
                // empty, and the end was triggered then.)
                self.bag_emptied = true;
            }
            bag -= wanted;
            if bag == 0 {
                self.bag_emptied = true;
                self.ended_by_a_yellow_pull |= kind == PullKind::Yellow;
            }
            // The pulled tokens are the ones in hand, taken from where the checker says they were.
            assert!(before.held().is_empty(), "a pull while a token is in hand");
            assert_eq!(
                after.held().len(),
                wanted,
                "a pull of {wanted} puts exactly {wanted} in hand"
            );
            for (i, token) in after.held().iter().enumerate() {
                assert!(
                    from.contains(token),
                    "the pulled token did not come from the bag (or the extras, if the bag \
                     could not supply the pull)"
                );
                assert!(
                    !after.held()[..i].contains(token),
                    "the same token was pulled twice"
                );
            }
            let expected_phase = if kind == PullKind::Sky {
                Phase::SkyPick
            } else {
                Phase::Place
            };
            assert_eq!(
                after.phase(),
                expected_phase,
                "the pulled tokens must be dealt with"
            );
        } else if let (Phase::SkyPick, Action::PickToken(kind)) = (before.phase(), action) {
            // The two tokens that are not kept go back in the bag.
            bag += 2;
            assert_eq!(before.held().len(), 3);
            let kept = before
                .held()
                .iter()
                .copied()
                .filter(|token| token.kind() == kind)
                .min()
                .expect("a pick names a kind in hand");
            assert_eq!(
                after.held(),
                [kept],
                "the kept token is the lowest id of the picked kind"
            );
            let mut expected_bag = before.bag().to_vec();
            expected_bag.extend(before.held().iter().copied().filter(|&t| t != kept));
            expected_bag.sort();
            let mut bag_now = after.bag().to_vec();
            bag_now.sort();
            assert_eq!(
                bag_now, expected_bag,
                "the other two did not go back in the bag"
            );
            assert_eq!(after.extras(), before.extras(), "a pick touches the extras");
            assert_eq!(after.phase(), Phase::Place);
        } else if !is_coin_action(action) {
            // (A coin keeps the phase it interrupted, `Place` included, and moves no token. The
            // coin steps are judged in `check_cards_and_coins`.)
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
                || self.deck_emptied
                || after.phase() == Phase::LastChance
                || after.phase() == Phase::GameOver,
            "the end trigger does not match the pulls counted, the deck and the phase"
        );
        if self.bag_emptied && !before.end_triggered() {
            // The pull that triggered the end did it in the same step.
            assert!(after.end_triggered());
            assert!(pull.is_some(), "the bag triggered the end without a pull");
        }
    }

    /// The Sky's own steps: how many different kinds are in hand when the pick comes, and that the
    /// placing that follows the pick goes straight to scoring without fire on offer or any token
    /// marked fired (R-16). The fired list itself is checked against `self.fired` for every step.
    fn check_sky_steps(&mut self, before: &GameState, action: Action, after: &GameState) {
        // (A coin in `SkyPick` returns to it, which is not a new pick.)
        if after.phase() == Phase::SkyPick && !is_coin_action(action) {
            let mut kinds: Vec<TokenKind> = after.held().iter().map(|t| t.kind()).collect();
            kinds.sort_by_key(|kind| kind.index());
            kinds.dedup();
            if kinds.len() < 3 {
                self.sky_picks_with_repeats += 1;
            }
        }
        match (before.phase(), action) {
            (Phase::SkyPick, Action::PickToken(_)) => self.sky_placing = true,
            (Phase::Place, Action::Space(_)) if self.sky_placing => {
                self.sky_placing = false;
                assert_eq!(
                    after.phase(),
                    Phase::Score,
                    "the token a Sky kept must go straight to scoring"
                );
                assert_eq!(
                    after.firing(),
                    None,
                    "the token a Sky kept is on offer to fire"
                );
            }
            (Phase::Place, Action::Space(_)) => {
                assert_eq!(after.phase(), Phase::AfterPlace, "a placed token may fire");
            }
            _ => {}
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
            legal_without_coin(state),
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
            fire_skys: self.fire_skys,
            skys_by_green: self.skys_by_green,
            sky_picks_with_repeats: self.sky_picks_with_repeats,
            sky_fires_short_bag: self.sky_fires_short_bag,
            sky_fires_exact_three: self.sky_fires_exact_three,
            fire_navys: self.fire_navys,
            fire_purples: self.fire_purples,
            fire_greens: self.fire_greens,
            navy_second_moves: self.navy_second_moves,
            navy_second_uncovered: self.navy_second_uncovered,
            green_chains_of_two: self.green_chains_of_two,
            longest_green_chain: self.longest_green_chain,
            hybrid_choices: self.hybrid_choices,
            green_fires_with_nothing: self.green_fires_with_nothing,
            coins_spent: self.coins_spent,
            coin_phases: self.coin_phases,
            coins_in_last_chance: self.coins_in_last_chance,
            coins_with_small_hand: self.coins_with_small_hand,
            coins_emptying_deck: self.coins_emptying_deck,
        }
    }
}
