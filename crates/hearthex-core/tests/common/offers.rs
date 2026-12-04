//! What a state offers apart from `SpendCoin`.
//!
//! The coin can be spent in every phase before REFRESH, so `legal_actions()` lists `SpendCoin` in
//! almost every state. The ability and turn tests are about what a phase offers apart from the
//! coin, so they ask [`Offers::offers`], which leaves `SpendCoin` out. When the coin is legal, and
//! what it does, is judged in `tests/coin.rs` and in the random-game checker.
//!
//! Declared with `#[path = "common/offers.rs"] mod offers;` and `use offers::Offers;`. Each test
//! file declares only the helper files it uses, because an unused helper is a dead-code warning
//! in that test binary.

use hearthex_core::{Action, GameState};

pub trait Offers {
    /// Every legal action but `SpendCoin`, lowest [`Action::index`] first.
    fn offers(&self) -> Vec<Action>;
}

impl Offers for GameState {
    fn offers(&self) -> Vec<Action> {
        self.legal_actions()
            .into_iter()
            .filter(|&action| action != Action::SpendCoin)
            .collect()
    }
}
