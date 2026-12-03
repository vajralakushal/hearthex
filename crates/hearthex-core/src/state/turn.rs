//! The turn: which actions are legal, and what each one does (`RULES.md` §4, §7 and §9).
//!
//! This covers a game whose only ability is Red's, without coins, so it offers `Fire` only for
//! Red and no `SpendCoin`, `BottomCard` or `PickToken`.
//!
//! Firing is built for every ability to share. `firing` is the token whose ability is on offer,
//! `can_fire` says whether a color's `Fire` is offered for it, and `fired` is the list that keeps
//! a token from firing twice (R-14). A later ability adds its own arm to `can_fire` and its own
//! phases, and a Green will point `firing` at the token it fires.

use super::{pull, GameState, StackFull};
use crate::action::Action;
use crate::data::components;
use crate::geometry::neighbours;
use crate::ids::{Color, SpaceId, SPACE_COUNT};
use crate::matcher::find_match;
use crate::phase::Phase;
use std::array;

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
            (Phase::AfterPlace | Phase::Score | Phase::LastChance, Action::Done) => true,
            (Phase::AfterPlace, Action::Fire(color)) => self.can_fire(color),
            (Phase::RedSource, Action::Space(space)) => self
                .firing_space()
                .is_some_and(|firing| self.occupied_neighbours(firing).any(|n| n == space)),
            (Phase::RedDestination, Action::Space(space)) => {
                self.source != Some(space)
                    && self.stack(space).len() < components().max_stack_height
            }
            (Phase::Score | Phase::LastChance, Action::ScoreCard(card)) => {
                self.hand(self.to_move).contains(&card)
                    && find_match(card, &self.top_tokens()).is_some()
            }
            _ => false,
        }
    }

    /// Whether `Fire(color)` is offered for the token in `firing` (`RULES.md` §5.3, R-20): it
    /// has that color, it has not fired this turn (R-14), and the ability would do something.
    fn can_fire(&self, color: Color) -> bool {
        let Some(token) = self.firing else {
            return false;
        };
        let has_color = token.kind().colors().contains(&color);
        let unfired = !self.fired.contains(&token);
        let has_effect = color == Color::Red
            && self
                .firing_space()
                .is_some_and(|space| self.occupied_neighbours(space).next().is_some());
        has_color && unfired && has_effect
    }

    /// The space the firing token is on. It may be anywhere in its stack, since a token can
    /// land on top of it.
    fn firing_space(&self) -> Option<SpaceId> {
        let token = self.firing?;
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
        self.phase = Phase::Score;
    }

    /// Do `action` for the player to move. If it is not legal, return an error and change nothing.
    pub fn apply(&mut self, action: Action) -> Result<(), IllegalAction> {
        if !self.is_legal(action) {
            return Err(IllegalAction);
        }
        match (self.phase, action) {
            (Phase::TurnStart, Action::Pull) => {
                let token = pull(&mut self.rng, &mut self.bag);
                self.held.push(token);
                if self.bag.is_empty() {
                    self.end_triggered = true;
                }
                self.phase = Phase::Place;
            }
            (Phase::Place, Action::Space(space)) => {
                let token = *self.held.last().ok_or(IllegalAction)?;
                self.board[space.index()]
                    .push(token)
                    .map_err(|StackFull| IllegalAction)?;
                self.held.pop();
                self.firing = Some(token);
                self.phase = Phase::AfterPlace;
            }
            (Phase::AfterPlace, Action::Done) => self.start_scoring(),
            (Phase::AfterPlace, Action::Fire(Color::Red)) => {
                let token = self.firing.ok_or(IllegalAction)?;
                self.fired.push(token);
                self.phase = Phase::RedSource;
            }
            (Phase::RedSource, Action::Space(space)) => {
                self.source = Some(space);
                self.phase = Phase::RedDestination;
            }
            (Phase::RedDestination, Action::Space(destination)) => {
                let source = self.source.ok_or(IllegalAction)?;
                let token = self.board[source.index()].pop().ok_or(IllegalAction)?;
                self.board[destination.index()]
                    .push(token)
                    .map_err(|StackFull| IllegalAction)?;
                self.start_scoring();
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
            (Phase::Score, Action::Done) => {
                self.fired.clear();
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
