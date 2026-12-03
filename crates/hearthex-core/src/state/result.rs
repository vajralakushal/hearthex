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

    /// Each player's points right now: their scored cards plus each unspent coin (law L13).
    pub fn scores(&self) -> [usize; PLAYER_COUNT] {
        Player::ALL.map(|player| {
            let card_points: usize = self
                .scored(player)
                .iter()
                .map(|&card| usize::from(goal_card(card).points))
                .sum();
            card_points + self.coins(player) * components().coin_value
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
