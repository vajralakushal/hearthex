//! Plays whole games for the tests: from a seed to the final state, one legal action at a time.
//!
//! Declared with `#[path = "common/play.rs"] mod play;`, next to `#[path = "common/lcg.rs"] mod
//! lcg;`. Each test file declares only the helper files it fully uses, because an unused helper
//! is a dead-code warning in that test binary.

use crate::lcg::Lcg;
use hearthex_core::{Action, GameState};

/// Play a game from `seed` until it is over. `choose` picks one of the legal actions, and
/// `observe` sees every step: the state before, the action, and the state after.
/// Returns the final state and every action taken, in order.
pub fn play(
    seed: u64,
    mut choose: impl FnMut(&GameState, &[Action]) -> Action,
    mut observe: impl FnMut(&GameState, Action, &GameState),
) -> (GameState, Vec<Action>) {
    // A real game is far shorter. The bound only stops a broken engine from looping forever.
    const MOST_ACTIONS: usize = 10_000;
    let mut state = GameState::new(seed);
    let mut taken = Vec::new();
    while !state.is_terminal() {
        let legal = state.legal_actions();
        assert!(
            !legal.is_empty(),
            "seed {seed}: no legal action in phase {:?}, but the game is not over",
            state.phase()
        );
        assert!(
            taken.len() < MOST_ACTIONS,
            "seed {seed}: the game never ends"
        );
        let action = choose(&state, &legal);
        let before = state.clone();
        state
            .apply(action)
            .unwrap_or_else(|_| panic!("seed {seed}: legal action {action:?} was rejected"));
        observe(&before, action, &state);
        taken.push(action);
    }
    (state, taken)
}

/// A policy that picks uniformly among the legal actions.
pub fn uniform(rng: &mut Lcg) -> impl FnMut(&GameState, &[Action]) -> Action + '_ {
    move |_, legal| legal[rng.below(legal.len() as u64) as usize]
}
