//! The Fire Up Chart, which picks the first player (`RULES.md` §3 step 6, R-07).

use crate::ids::{Color, TokenKind};
use std::cmp::Ordering;

/// Who is higher on the chart: `Greater` if `a` is, `Less` if `b` is, `Equal` for a tie.
///
/// Yellow, sky, red, navy, purple, green, highest first. A hybrid counts as its higher color. Of
/// two tokens with the same higher color, the hybrid wins, and between two hybrids the higher
/// other color wins. Only two solids of one color tie.
pub fn fire_up_cmp(a: TokenKind, b: TokenKind) -> Ordering {
    let (a_main, a_other) = main_and_other(a);
    let (b_main, b_other) = main_and_other(b);
    // A color earlier in `Color::ALL` is higher on the chart, so the order flips.
    b_main
        .cmp(&a_main)
        .then(a_other.is_some().cmp(&b_other.is_some()))
        .then(b_other.cmp(&a_other))
}

/// The higher color of a token, and for a hybrid its lower color.
fn main_and_other(kind: TokenKind) -> (Color, Option<Color>) {
    match *kind.colors() {
        [only] => (only, None),
        [x, y] => (x.min(y), Some(x.max(y))),
        _ => unreachable!("a token has one or two colors"),
    }
}
