//! Short names for building positions in tests.
//!
//! Declared with `#[path = "common/sketch.rs"] mod sketch;`. Each test file declares only the
//! helper files it fully uses, because an unused helper is a dead-code warning in that test
//! binary.

use hearthex_core::{board, Action, Axial, CardId, Color, GameState, SpaceId, TokenKind};

/// The space at axial coordinates `(q, r)`, as `GOLDEN_SCENARIOS.md` writes them.
pub fn at(q: i32, r: i32) -> SpaceId {
    board()
        .space_at(Axial { q, r })
        .unwrap_or_else(|| panic!("({q},{r}) is not a space"))
}

pub fn solid(color: Color) -> TokenKind {
    TokenKind::solid(color)
}

pub fn card(number: usize) -> CardId {
    CardId::new(number).unwrap_or_else(|| panic!("no card {number}"))
}

/// Apply the actions in order. Every one must be legal.
pub fn apply_all(state: &mut GameState, actions: &[Action]) {
    for &action in actions {
        state
            .apply(action)
            .unwrap_or_else(|_| panic!("{action:?} was illegal in phase {:?}", state.phase()));
    }
}
