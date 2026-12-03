//! Identifiers for colors, spaces, goal cards and token kinds.
//!
//! The counts below size the action space, so they are compile-time constants.
//! `tests/data_files.rs` fails if they stop matching the files in `data/`.

pub const COLOR_COUNT: usize = 6;
pub const SPACE_COUNT: usize = 19;
pub const CARD_COUNT: usize = 42;
pub const HYBRID_COUNT: usize = 6;
pub const TOKEN_KIND_COUNT: usize = COLOR_COUNT + HYBRID_COUNT;

/// The six colors, in Fire Up Chart order (`data/components.toml`), highest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Color {
    Yellow,
    Sky,
    Red,
    Navy,
    Purple,
    Green,
}

impl Color {
    pub const ALL: [Color; COLOR_COUNT] = [
        Color::Yellow,
        Color::Sky,
        Color::Red,
        Color::Navy,
        Color::Purple,
        Color::Green,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub fn from_index(index: usize) -> Option<Color> {
        Self::ALL.get(index).copied()
    }

    pub const fn name(self) -> &'static str {
        match self {
            Color::Yellow => "yellow",
            Color::Sky => "sky",
            Color::Red => "red",
            Color::Navy => "navy",
            Color::Purple => "purple",
            Color::Green => "green",
        }
    }
}

/// A board space: its position in the `spaces` list of `data/board.toml`, 0 to 18.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SpaceId(u8);

impl SpaceId {
    pub fn new(index: usize) -> Option<SpaceId> {
        (index < SPACE_COUNT).then_some(SpaceId(index as u8))
    }

    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// A goal card: the `id` column of `data/goal_cards.csv`, 1 to 42.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CardId(u8);

impl CardId {
    pub fn new(number: usize) -> Option<CardId> {
        (1..=CARD_COUNT)
            .contains(&number)
            .then_some(CardId(number as u8))
    }

    pub const fn number(self) -> usize {
        self.0 as usize
    }
}

/// What a token looks like: one of the 6 solid colors, or one of the 6 hybrids.
///
/// Kinds 0 to 5 are the solids in [`Color::ALL`] order. Kinds 6 to 11 are the hybrids
/// in the order `data/components.toml` lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TokenKind(u8);

impl TokenKind {
    pub const fn solid(color: Color) -> TokenKind {
        TokenKind(color as u8)
    }

    /// `position` is the hybrid's place in `data/components.toml`, 0 to 5.
    pub fn hybrid(position: usize) -> Option<TokenKind> {
        (position < HYBRID_COUNT).then_some(TokenKind((COLOR_COUNT + position) as u8))
    }

    pub fn from_index(index: usize) -> Option<TokenKind> {
        (index < TOKEN_KIND_COUNT).then_some(TokenKind(index as u8))
    }

    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

pub const PLAYER_COUNT: usize = 2;

/// One of the two players.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Player {
    One,
    Two,
}

impl Player {
    pub const ALL: [Player; PLAYER_COUNT] = [Player::One, Player::Two];

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn other(self) -> Player {
        match self {
            Player::One => Player::Two,
            Player::Two => Player::One,
        }
    }
}
