//! The turn: which actions are legal, and what each one does (`RULES.md` §4, §7 and §9).
//!
//! This covers a game without abilities and without coins, so it offers no `Fire`,
//! `SpendCoin`, `BottomCard` or `PickToken`.

use super::{pull, GameState, StackFull};
use crate::action::Action;
use crate::data::components;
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
            (Phase::Score | Phase::LastChance, Action::ScoreCard(card)) => {
                self.hand(self.to_move).contains(&card)
                    && find_match(card, &self.top_tokens()).is_some()
            }
            _ => false,
        }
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
                self.phase = Phase::AfterPlace;
            }
            (Phase::AfterPlace, Action::Done) => self.phase = Phase::Score,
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
