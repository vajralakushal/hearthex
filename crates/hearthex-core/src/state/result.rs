//! Scores and the result of a finished game (`RULES.md` §7).

use super::GameState;
use crate::data::{components, goal_card};
use crate::ids::{Player, PLAYER_COUNT};
use crate::phase::Phase;
use std::cmp::Ordering;

/// How a finished game ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Win(Player),
    /// Same score and same number of scored cards.
    SharedWin,
}

impl GameState {
    /// The game is over and no action is legal.
    pub fn is_terminal(&self) -> bool {
        self.phase == Phase::GameOver
    }

    /// Each player's running score: the points on their scored cards, coins left out. It is the
    /// score during a game and it never decreases (`RULES.md` §7, R-33, law L15).
    pub fn card_points(&self) -> [usize; PLAYER_COUNT] {
        Player::ALL.map(|player| {
            self.scored(player)
                .iter()
                .map(|&card| usize::from(goal_card(card).points))
                .sum()
        })
    }

    /// Each player's final score: [`GameState::card_points`] plus each unspent coin (`RULES.md`
    /// §7, law L13). Once the game is over this is the result. During the game it is the number
    /// in brackets next to the running score (R-33), and it drops by one coin whenever a coin is
    /// spent.
    pub fn scores(&self) -> [usize; PLAYER_COUNT] {
        let card_points = self.card_points();
        Player::ALL.map(|player| {
            card_points[player.index()] + self.coins(player) * components().coin_value
        })
    }

    /// Who won, or `None` while the game is still going. The higher score wins. A tie goes
    /// to the player with more scored cards, and a tie after that is shared.
    pub fn outcome(&self) -> Option<Outcome> {
        if !self.is_terminal() {
            return None;
        }
        let scores = self.scores();
        let [one, two] =
            Player::ALL.map(|player| (scores[player.index()], self.scored(player).len()));
        Some(match one.cmp(&two) {
            Ordering::Greater => Outcome::Win(Player::One),
            Ordering::Less => Outcome::Win(Player::Two),
            Ordering::Equal => Outcome::SharedWin,
        })
    }
}
