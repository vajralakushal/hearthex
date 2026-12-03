//! Goal card matching (`RULES.md` §6).

use crate::data::{goal_card, Shape};
use crate::geometry::{lines, triangles};
use crate::ids::{CardId, Color, SpaceId, TokenKind, SPACE_COUNT};

/// The top token of every space, indexed by [`SpaceId::index`]. `None` is an empty space.
/// Covered tokens never count, so the caller passes only the tops.
pub type TopTokens = [Option<TokenKind>; SPACE_COUNT];

/// Which of a placement's three spaces gets the card's `a`, `b` and `c`.
/// A line reads in either direction, so a mixed line `a, a, b` can have its odd end on either side.
const LINE_ORDERS: [[usize; 3]; 2] = [[0, 1, 2], [2, 1, 0]];
/// A triangle has no direction, so every assignment is tried. The six triangle cards are
/// single-color, where all assignments are the same.
const TRIANGLE_ORDERS: [[usize; 3]; 6] = [
    [0, 1, 2],
    [0, 2, 1],
    [1, 0, 2],
    [1, 2, 0],
    [2, 0, 1],
    [2, 1, 0],
];

/// Finds where `card` is on the board, if anywhere.
///
/// The three spaces come back in the card's `a, b, c` order. When the card matches in several
/// places, the first one in [`lines`] or [`triangles`] order is returned.
pub fn find_match(card: CardId, tops: &TopTokens) -> Option<[SpaceId; 3]> {
    let card = goal_card(card);
    let (placements, orders): (&[[SpaceId; 3]], &[[usize; 3]]) = match card.shape {
        Shape::Line => (lines(), &LINE_ORDERS),
        Shape::Triangle => (triangles(), &TRIANGLE_ORDERS),
    };
    placements.iter().find_map(|placement| {
        orders.iter().find_map(|order| {
            let spaces = order.map(|i| placement[i]);
            let fits = spaces
                .iter()
                .zip(card.colors)
                .all(|(space, color)| shows(tops[space.index()], color));
            fits.then_some(spaces)
        })
    })
}

/// A token shows a color if it is that color, or a hybrid with that color. An empty space shows none.
fn shows(token: Option<TokenKind>, color: Color) -> bool {
    token.is_some_and(|kind| kind.colors().contains(&color))
}
