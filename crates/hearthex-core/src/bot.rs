//! Bots, and a way to play two of them against each other (law L18).
//!
//! The [`Bot`] trait has no method that takes a [`GameState`], so a bot cannot be handed the
//! hidden parts of a game. [`play_game`] gives it its player's [`Observation`] and the legal
//! actions, and nothing else.

use crate::action::Action;
use crate::ids::Player;
use crate::rng::{index_below, seeded};
use crate::state::{GameState, Observation};
use rand_chacha::ChaCha8Rng;

/// Something that plays one side of a game.
pub trait Bot {
    /// Pick one of the `legal` actions (never empty) for the player in `observation`. Returning
    /// an action that is not in `legal` is a bug in the bot, and [`play_game`] panics on it.
    fn choose(&mut self, observation: &Observation, legal: &[Action]) -> Action;
}

/// Picks uniformly among the legal actions, from its own random stream.
pub struct RandomBot {
    rng: ChaCha8Rng,
}

impl RandomBot {
    /// The same seed gives the same choices on every build.
    pub fn new(seed: u64) -> RandomBot {
        RandomBot { rng: seeded(seed) }
    }
}

impl Bot for RandomBot {
    fn choose(&mut self, _observation: &Observation, legal: &[Action]) -> Action {
        legal[index_below(&mut self.rng, legal.len())]
    }
}

/// Play a whole game from `seed`: `one` plays Player One and `two` plays Player Two. Each turn
/// the player to move gets `observation(to_move)` and `legal_actions()`, and the game applies
/// what the bot chooses. Returns the finished game.
///
/// # Panics
///
/// If a bot returns an action that is not legal.
pub fn play_game(seed: u64, one: &mut dyn Bot, two: &mut dyn Bot) -> GameState {
    let mut state = GameState::new(seed);
    while !state.is_terminal() {
        let mover = state.to_move();
        let observation = state.observation(mover);
        let legal = state.legal_actions();
        let bot: &mut dyn Bot = match mover {
            Player::One => &mut *one,
            Player::Two => &mut *two,
        };
        let action = bot.choose(&observation, &legal);
        state
            .apply(action)
            .unwrap_or_else(|_| panic!("a bot chose {action:?}, which is not legal"));
    }
    state
}
