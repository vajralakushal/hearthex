//! The 42 individual tokens.

use crate::data::components;
use crate::ids::{Color, TokenKind, COLOR_COUNT};

/// How many tokens exist: 6 solids of each color plus the 6 hybrids.
/// `tests/game_setup.rs` fails if this stops matching `data/components.toml`.
pub const TOKEN_COUNT: usize = 42;

/// One physical token, 0 to 41. Ids 0 to 35 are the solids, a color's tokens together in
/// [`Color::ALL`] order. Ids 36 to 41 are the hybrids in the order of `data/components.toml`.
/// A token's [`TokenKind`] never changes, and law L1 says every id is in exactly one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TokenId(u8);

impl TokenId {
    pub fn new(index: usize) -> Option<TokenId> {
        (index < TOKEN_COUNT).then_some(TokenId(index as u8))
    }

    pub const fn index(self) -> usize {
        self.0 as usize
    }

    /// Every token, lowest id first.
    pub fn all() -> impl Iterator<Item = TokenId> {
        (0..TOKEN_COUNT).filter_map(TokenId::new)
    }

    /// The `copy`-th solid token of `color` (counting from 0), if the color has that many.
    pub fn solid(color: Color, copy: usize) -> Option<TokenId> {
        let per_color = components().solids_per_color;
        if copy < per_color {
            TokenId::new(color.index() * per_color + copy)
        } else {
            None
        }
    }

    pub fn kind(self) -> TokenKind {
        let per_color = components().solids_per_color;
        match self.index().checked_sub(COLOR_COUNT * per_color) {
            None => TokenKind::solid(Color::ALL[self.index() / per_color]),
            Some(position) => {
                TokenKind::hybrid(position).expect("ids past the solids are the hybrids")
            }
        }
    }
}
