//! A game as one player sees it, with everything they cannot see dealt again (`RULES.md` §8, law
//! L17). Search bots use it to try out possible hidden worlds.

use super::GameState;
use crate::ids::{CardId, Player};
use crate::rng::{seeded, shuffle};
use crate::token::TokenId;

impl GameState {
    /// A copy of the game that `viewer` cannot tell from this one, with every hidden part dealt
    /// again from `seed`:
    ///
    /// - the opponent's hand and the deck are pooled, shuffled, and dealt out again in the same
    ///   sizes;
    /// - the bag is shuffled;
    /// - if the opponent's Sky is waiting to pick, its pulled tokens go back into the bag pool
    ///   and the same number are pulled again.
    ///
    /// The viewer's own hand, the board, the scored piles, the coins and the extras are left
    /// alone, and so is the history of bottomed cards (it is not in the viewer's observation).
    /// The game's own random number generator is replaced by the stream the shuffles came from, so
    /// the new game's future pulls depend only on `seed`, never on the generator of the true game.
    /// `observation(viewer)` is equal before and after, and laws L1 to L4 still hold.
    pub fn with_hidden_reshuffled(&self, viewer: Player, seed: u64) -> GameState {
        let mut state = self.clone();
        let mut rng = seeded(seed);
        let opponent = viewer.other().index();

        let hand_size = state.hands[opponent].len();
        let mut cards: Vec<CardId> = state.hands[opponent]
            .drain(..)
            .chain(state.deck.drain(..))
            .collect();
        shuffle(&mut rng, &mut cards);
        state.hands[opponent] = cards.drain(..hand_size).collect();
        state.deck = cards;

        let held_size = if state.sky_pick_pending() && viewer != state.to_move {
            state.held.len()
        } else {
            0
        };
        let mut tokens: Vec<TokenId> = std::mem::take(&mut state.bag);
        tokens.extend(state.held.drain(..held_size));
        shuffle(&mut rng, &mut tokens);
        state.held.extend(tokens.drain(..held_size));
        state.bag = tokens;

        state.rng = rng;
        state
    }
}
