//! The turn: which actions are legal, and what each one does (`RULES.md` §4, §7 and §9).
//!
//! This covers the whole turn: all six abilities and the coin.
//!
//! A coin (`RULES.md` §4.4) can interrupt any phase before REFRESH. `spend_coin` takes the coin and
//! draws, and if the hand is then above the hand size the game moves to `Phase::Bottom`, remembering
//! the interrupted phase in `bottom_return`. It touches nothing else, so when the last card is
//! bottomed the game goes back to that phase with the ability's state as it was.
//!
//! Firing is shared by every ability. `firing` is the token whose ability is on offer or being
//! used, `has_effect` says whether a color's ability has anything to act on, `can_fire` says
//! whether `Fire` is offered for the token just placed, and `fired` is the list that keeps a
//! token from firing twice (R-14). A Green points `firing` at the token it fires, so the chain
//! carries on from that token's own position (§5.1).

use super::{pull, GameState, StackFull};
use crate::action::{Action, ActionKind};
use crate::data::components;
use crate::geometry::neighbours;
use crate::ids::{CardId, Color, SpaceId, TokenKind, SPACE_COUNT};
use crate::matcher::find_match;
use crate::phase::Phase;
use crate::token::TokenId;
use std::array;

/// How many tokens a Sky pulls, whatever the bag holds (`RULES.md` §5, R-16).
const SKY_PULL: usize = 3;

/// How many goal cards a coin draws, or as many as the deck has (`RULES.md` §4.4, R-12, R-27).
const COIN_DRAW: usize = 2;

/// `apply` was given an action that is not legal right now. The state was left as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllegalAction;

impl GameState {
    /// Every legal action for the player to move, lowest [`Action::index`] first.
    /// Empty only when the game is over.
    pub fn legal_actions(&self) -> Vec<Action> {
        (0..Action::COUNT)
            .filter_map(Action::from_index)
            .filter(|&action| self.is_legal(action))
            .collect()
    }

    /// `mask[i]` is true exactly when the action numbered `i` is legal.
    pub fn legal_mask(&self) -> [bool; Action::COUNT] {
        array::from_fn(|index| Action::from_index(index).is_some_and(|a| self.is_legal(a)))
    }

    /// The one place that says what is legal. `legal_actions`, `legal_mask` and `apply` all ask it.
    fn is_legal(&self, action: Action) -> bool {
        match (self.phase, action) {
            (Phase::TurnStart, Action::Pull) => !self.bag.is_empty(),
            (Phase::Place, Action::Space(space)) => {
                !self.held.is_empty() && self.stack(space).len() < components().max_stack_height
            }
            (
                Phase::AfterPlace | Phase::NavySecondSource | Phase::Score | Phase::LastChance,
                Action::Done,
            ) => true,
            (Phase::AfterPlace, Action::Fire(color)) => self.can_fire(color),
            (Phase::GreenAbility, Action::Fire(color)) => self
                .firing
                .is_some_and(|token| token.kind().colors().contains(&color)),
            (Phase::SkyPick, Action::PickToken(kind)) => {
                self.held.iter().any(|token| token.kind() == kind)
            }
            (Phase::RedSource, Action::Space(space)) => self
                .firing_space()
                .is_some_and(|firing| self.occupied_neighbours(firing).any(|n| n == space)),
            (Phase::RedDestination, Action::Space(space)) => {
                self.source != Some(space)
                    && self.stack(space).len() < components().max_stack_height
            }
            (Phase::NavyFirstSource, Action::Space(space)) => {
                self.navy_sources(None).any(|source| source == space)
            }
            (Phase::NavySecondSource, Action::Space(space)) => self
                .navy_sources(self.navy_moved)
                .any(|source| source == space),
            (Phase::NavyFirstDestination | Phase::NavySecondDestination, Action::Space(space)) => {
                self.source
                    .is_some_and(|source| self.navy_destinations(source).any(|d| d == space))
            }
            (Phase::PurpleFirst, Action::Space(space)) => !self.stack(space).is_empty(),
            (Phase::PurpleSecond, Action::Space(space)) => {
                self.source != Some(space) && !self.stack(space).is_empty()
            }
            (Phase::GreenTarget, Action::Space(space)) => {
                self.green_targets().any(|target| target == space)
            }
            (Phase::Score | Phase::LastChance, Action::ScoreCard(card)) => {
                self.hand(self.to_move).contains(&card)
                    && find_match(card, &self.top_tokens()).is_some()
            }
            (_, Action::SpendCoin) => self.can_spend_coin(),
            (Phase::Bottom, Action::BottomCard(card)) => self.hand(self.to_move).contains(&card),
            _ => false,
        }
    }

    /// Whether `SpendCoin` is legal (`RULES.md` §4.4): the phase offers it (every phase before
    /// REFRESH, `Bottom` and `GameOver` excepted), the player to move has a coin (R-11), has not
    /// spent one this turn (law L8), and the deck has a card to draw (R-28).
    fn can_spend_coin(&self) -> bool {
        self.phase.action_kinds().contains(&ActionKind::SpendCoin)
            && self.coins[self.to_move.index()] > 0
            && !self.coin_spent
            && !self.deck.is_empty()
    }

    /// Spend a coin: it is counted as spent, and the player draws up to `COIN_DRAW` cards from the
    /// top of the deck. If that takes the last card, the end is triggered (R-23). If the hand now
    /// holds more than the hand size, the player must bottom the extra cards before anything else,
    /// so the game moves to `Phase::Bottom` and remembers where to come back to. Otherwise the
    /// game stays in the phase it was in.
    fn spend_coin(&mut self) {
        let player = self.to_move.index();
        self.coins[player] -= 1;
        self.coins_spent[player] += 1;
        self.coin_spent = true;
        let drawn = COIN_DRAW.min(self.deck.len());
        self.hands[player].extend(self.deck.drain(..drawn));
        if drawn > 0 && self.deck.is_empty() {
            self.end_triggered = true;
        }
        if self.hands[player].len() > components().hand_size {
            self.bottom_return = Some(self.phase);
            self.phase = Phase::Bottom;
        }
    }

    /// Put `card` from the hand on the very bottom of the deck. Once the hand is down to the hand
    /// size, return to the phase the coin interrupted.
    fn bottom_card(&mut self, card: CardId) -> Result<(), IllegalAction> {
        let player = self.to_move.index();
        let return_to = self.bottom_return.ok_or(IllegalAction)?;
        let at = self.hands[player]
            .iter()
            .position(|&c| c == card)
            .ok_or(IllegalAction)?;
        self.hands[player].remove(at);
        self.deck.push(card);
        self.bottomed[player].push(card);
        if self.hands[player].len() <= components().hand_size {
            self.bottom_return = None;
            self.phase = return_to;
        }
        Ok(())
    }

    /// Whether `Fire(color)` is offered for the token just placed (`RULES.md` §5.3, R-20): it has
    /// that color, it has not fired this turn (R-14), and it would do something.
    fn can_fire(&self, color: Color) -> bool {
        let Some(token) = self.firing else {
            return false;
        };
        let has_color = token.kind().colors().contains(&color);
        let unfired = !self.fired.contains(&token);
        has_color && unfired && self.has_effect(color)
    }

    /// Whether the ability of `color`, used by the token in `firing`, has something to act on
    /// (`RULES.md` §5.3). A Green fires a token without asking whether that token has an effect
    /// (R-30), so this is not what limits a Green's targets.
    fn has_effect(&self, color: Color) -> bool {
        match color {
            Color::Red => self
                .firing_space()
                .is_some_and(|space| self.occupied_neighbours(space).next().is_some()),
            Color::Navy => self.navy_sources(None).next().is_some(),
            // The board always holds at least two tokens in a real game. A built position with
            // fewer has nothing to swap, so Purple is not offered there.
            Color::Purple => self.board.iter().filter(|stack| !stack.is_empty()).count() >= 2,
            Color::Green => self.green_targets().next().is_some(),
            Color::Yellow | Color::Sky => true,
        }
    }

    /// The spaces touching `source` with room for one more token (R-17).
    fn navy_destinations(&self, source: SpaceId) -> impl Iterator<Item = SpaceId> + '_ {
        neighbours(source)
            .iter()
            .copied()
            .filter(|&near| self.stack(near).len() < components().max_stack_height)
    }

    /// The occupied spaces touching the Navy whose top token has somewhere to go, leaving out the
    /// top token `moved` if there is one. Adjacency is measured from the Navy's own space, even
    /// when a token lies on top of it.
    fn navy_sources(&self, moved: Option<TokenId>) -> impl Iterator<Item = SpaceId> + '_ {
        self.firing_space()
            .into_iter()
            .flat_map(move |space| self.occupied_neighbours(space))
            .filter(move |&source| self.stack(source).top() != moved)
            .filter(|&source| self.navy_destinations(source).next().is_some())
    }

    /// The occupied spaces touching the Green whose top token is unfired (§5.1). What that token's
    /// ability could do is not asked (R-30).
    fn green_targets(&self) -> impl Iterator<Item = SpaceId> + '_ {
        self.firing_space()
            .into_iter()
            .flat_map(move |space| self.occupied_neighbours(space))
            .filter(|&target| {
                self.stack(target)
                    .top()
                    .is_some_and(|token| !self.fired.contains(&token))
            })
    }

    /// Start the ability of `color` for the token in `firing`, or move on to scoring if it has
    /// nothing to act on. A token the player placed only gets here when `Fire` was offered, so
    /// the second case is a Green's target with nothing to do (R-30).
    fn use_ability(&mut self, color: Color) {
        let first_phase = match color {
            Color::Yellow => return self.pull_into_hand(),
            Color::Sky => return self.pull_three_into_hand(),
            Color::Red => Phase::RedSource,
            Color::Navy => Phase::NavyFirstSource,
            Color::Purple => Phase::PurpleFirst,
            Color::Green => Phase::GreenTarget,
        };
        if self.has_effect(color) {
            self.phase = first_phase;
        } else {
            self.start_scoring();
        }
    }

    /// Pull one random token into hand, to be placed next. This is the turn's own pull and a
    /// Yellow's pull alike. If the bag is empty, the extras go in first (`RULES.md` §7, R-32), and
    /// later pulls in the same turn come from that same bag. Taking the last token from the bag
    /// triggers the end (R-23). The end stays triggered whatever the bag holds afterwards.
    fn pull_into_hand(&mut self) {
        if self.bag.is_empty() {
            self.bag.append(&mut self.extras);
        }
        assert!(
            !self.bag.is_empty(),
            "a pull found no token: the bag and the extras are both empty, which a real game cannot reach"
        );
        let token = pull(&mut self.rng, &mut self.bag);
        self.held.push(token);
        if self.bag.is_empty() {
            self.end_triggered = true;
        }
        self.firing = None;
        self.phase = Phase::Place;
    }

    /// A Sky's pull: three random tokens into hand, to be chosen from next (`RULES.md` §5, R-16).
    /// If the bag holds fewer than three, the extras go in first, and that triggers the end by
    /// itself (R-29), though the bag is not empty. If the bag holds exactly three, the pull takes
    /// the last token and triggers the end (R-23), though two of the three go back. The three are
    /// drawn one at a time, as every pull is.
    fn pull_three_into_hand(&mut self) {
        if self.bag.len() < SKY_PULL {
            self.bag.append(&mut self.extras);
            self.end_triggered = true;
        }
        assert!(
            self.bag.len() >= SKY_PULL,
            "a Sky found fewer than 3 tokens even with the extras in the bag, which a real game cannot reach"
        );
        for _ in 0..SKY_PULL {
            let token = pull(&mut self.rng, &mut self.bag);
            self.held.push(token);
        }
        if self.bag.is_empty() {
            self.end_triggered = true;
        }
        self.firing = None;
        self.phase = Phase::SkyPick;
    }

    /// Keep the lowest-numbered token of `kind` among the three in hand, and put the other two
    /// back in the bag. The kept token is then placed.
    fn keep_one_of(&mut self, kind: TokenKind) -> Result<(), IllegalAction> {
        let kept = self
            .held
            .iter()
            .copied()
            .filter(|token| token.kind() == kind)
            .min()
            .ok_or(IllegalAction)?;
        self.bag
            .extend(self.held.drain(..).filter(|&token| token != kept));
        self.held.push(kept);
        self.sky_placing = true;
        self.phase = Phase::Place;
        Ok(())
    }

    /// Take the top token off the stack in `source`, put it on top of `destination`, and forget
    /// `source`. Returns the token that moved.
    fn move_top(&mut self, destination: SpaceId) -> Result<TokenId, IllegalAction> {
        let source = self.source.take().ok_or(IllegalAction)?;
        let token = self.board[source.index()].pop().ok_or(IllegalAction)?;
        self.board[destination.index()]
            .push(token)
            .map_err(|StackFull| IllegalAction)?;
        Ok(token)
    }

    /// Swap the top tokens of the two stacks. Each stack keeps its height.
    fn swap_tops(&mut self, a: SpaceId, b: SpaceId) -> Result<(), IllegalAction> {
        let from_a = self.board[a.index()].pop().ok_or(IllegalAction)?;
        let from_b = self.board[b.index()].pop().ok_or(IllegalAction)?;
        self.board[a.index()]
            .push(from_b)
            .map_err(|StackFull| IllegalAction)?;
        self.board[b.index()]
            .push(from_a)
            .map_err(|StackFull| IllegalAction)
    }

    /// The space the firing token is on. It may be anywhere in its stack, since a token can
    /// land on top of it.
    pub(super) fn firing_space(&self) -> Option<SpaceId> {
        self.space_of(self.firing?)
    }

    /// The space whose stack holds `token`, wherever in the stack it sits. `None` if the token is
    /// not on the board.
    pub(super) fn space_of(&self, token: TokenId) -> Option<SpaceId> {
        (0..SPACE_COUNT)
            .filter_map(SpaceId::new)
            .find(|&space| self.stack(space).tokens().contains(&token))
    }

    /// The occupied spaces that share a side with `space`. Each one's top token is an adjacent
    /// token (`RULES.md` §5).
    fn occupied_neighbours(&self, space: SpaceId) -> impl Iterator<Item = SpaceId> + '_ {
        neighbours(space)
            .iter()
            .copied()
            .filter(|&near| !self.stack(near).is_empty())
    }

    /// The PLAY phase is over: no token is on offer to fire any more.
    fn start_scoring(&mut self) {
        self.firing = None;
        self.source = None;
        self.navy_moved = None;
        self.phase = Phase::Score;
    }

    /// Do `action` for the player to move. If it is not legal, return an error and change nothing.
    pub fn apply(&mut self, action: Action) -> Result<(), IllegalAction> {
        if !self.is_legal(action) {
            return Err(IllegalAction);
        }
        match (self.phase, action) {
            (Phase::TurnStart, Action::Pull) => self.pull_into_hand(),
            (Phase::Place, Action::Space(space)) => {
                let token = *self.held.last().ok_or(IllegalAction)?;
                self.board[space.index()]
                    .push(token)
                    .map_err(|StackFull| IllegalAction)?;
                self.held.pop();
                if self.sky_placing {
                    // The token a Sky kept is not fired, and nothing else is on offer to fire.
                    self.sky_placing = false;
                    self.start_scoring();
                } else {
                    self.firing = Some(token);
                    self.phase = Phase::AfterPlace;
                }
            }
            (Phase::SkyPick, Action::PickToken(kind)) => self.keep_one_of(kind)?,
            (Phase::AfterPlace, Action::Done) => self.start_scoring(),
            (Phase::AfterPlace, Action::Fire(color)) => {
                let token = self.firing.ok_or(IllegalAction)?;
                self.fired.push(token);
                self.use_ability(color);
            }
            (Phase::GreenAbility, Action::Fire(color)) => self.use_ability(color),
            (Phase::RedSource, Action::Space(space)) => {
                self.source = Some(space);
                self.phase = Phase::RedDestination;
            }
            (Phase::RedDestination, Action::Space(destination)) => {
                self.move_top(destination)?;
                self.start_scoring();
            }
            (Phase::NavyFirstSource, Action::Space(space)) => {
                self.source = Some(space);
                self.phase = Phase::NavyFirstDestination;
            }
            (Phase::NavyFirstDestination, Action::Space(destination)) => {
                self.navy_moved = Some(self.move_top(destination)?);
                self.phase = Phase::NavySecondSource;
            }
            (Phase::NavySecondSource, Action::Space(space)) => {
                self.source = Some(space);
                self.phase = Phase::NavySecondDestination;
            }
            (Phase::NavySecondDestination, Action::Space(destination)) => {
                self.move_top(destination)?;
                self.start_scoring();
            }
            (Phase::NavySecondSource, Action::Done) => self.start_scoring(),
            (Phase::PurpleFirst, Action::Space(space)) => {
                self.source = Some(space);
                self.phase = Phase::PurpleSecond;
            }
            (Phase::PurpleSecond, Action::Space(second)) => {
                let first = self.source.take().ok_or(IllegalAction)?;
                self.swap_tops(first, second)?;
                self.start_scoring();
            }
            (Phase::GreenTarget, Action::Space(target)) => {
                let token = self.stack(target).top().ok_or(IllegalAction)?;
                self.fired.push(token);
                self.firing = Some(token);
                match token.kind().colors() {
                    [color] => self.use_ability(*color),
                    _ => self.phase = Phase::GreenAbility,
                }
            }
            (Phase::Score | Phase::LastChance, Action::ScoreCard(card)) => {
                let player = self.to_move.index();
                let at = self.hands[player]
                    .iter()
                    .position(|&c| c == card)
                    .ok_or(IllegalAction)?;
                self.hands[player].remove(at);
                self.scored[player].push(card);
            }
            (_, Action::SpendCoin) => self.spend_coin(),
            (Phase::Bottom, Action::BottomCard(card)) => self.bottom_card(card)?,
            (Phase::Score, Action::Done) => {
                self.fired.clear();
                self.coin_spent = false;
                self.refresh();
                self.to_move = self.to_move.other();
                self.phase = if self.end_triggered {
                    Phase::LastChance
                } else {
                    Phase::TurnStart
                };
            }
            (Phase::LastChance, Action::Done) => self.phase = Phase::GameOver,
            _ => return Err(IllegalAction),
        }
        Ok(())
    }

    /// REFRESH (`RULES.md` §4.3): the player to move draws from the top of the deck until their
    /// hand is full or the deck is empty. Drawing the last card triggers the end (R-23).
    fn refresh(&mut self) {
        let hand = &mut self.hands[self.to_move.index()];
        let missing = components().hand_size.saturating_sub(hand.len());
        let drawn = missing.min(self.deck.len());
        hand.extend(self.deck.drain(..drawn));
        if drawn > 0 && self.deck.is_empty() {
            self.end_triggered = true;
        }
    }
}
