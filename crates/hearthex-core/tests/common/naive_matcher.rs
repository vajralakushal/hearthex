//! A deliberately naive goal card matcher, written apart from the engine's `find_match`.
//!
//! It tries every ordered triple of spaces and checks the shape from the board's coordinates.
//! It is slow and obviously correct, so it can judge the real matcher (`tests/goal_matcher.rs`)
//! and law L14 (`tests/random_games.rs`).
//!
//! Declared with `#[path = "common/naive_matcher.rs"] mod naive_matcher;`. Each test file
//! declares only the helper files it fully uses, because an unused helper is a dead-code
//! warning in that test binary.

use hearthex_core::{board, Color, GoalCard, Shape, SpaceId, TokenKind, TopTokens, SPACE_COUNT};

/// The six steps to a touching hex, written out again here on purpose.
const STEPS: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];

fn naive_position(index: usize) -> (i32, i32) {
    let a = board().axial(SpaceId::new(index).unwrap());
    (a.q, a.r)
}

pub fn naive_step(from: usize, to: usize) -> (i32, i32) {
    let (f, t) = (naive_position(from), naive_position(to));
    (t.0 - f.0, t.1 - f.1)
}

pub fn naive_touch(i: usize, j: usize) -> bool {
    STEPS.contains(&naive_step(i, j))
}

pub fn naive_has(token: Option<TokenKind>, color: Color) -> bool {
    token.is_some_and(|kind| kind.colors().contains(&color))
}

/// Tries every ordered triple of spaces: the card's `a`, `b`, `c` go on them in that order.
/// A triple is dropped as soon as one of its colors is wrong, which only saves time.
pub fn naive_match(card: &GoalCard, tops: &TopTokens) -> bool {
    let [a, b, c] = card.colors;
    for i in 0..SPACE_COUNT {
        if !naive_has(tops[i], a) {
            continue;
        }
        for j in 0..SPACE_COUNT {
            if i == j || !naive_has(tops[j], b) {
                continue;
            }
            for (k, &top) in tops.iter().enumerate() {
                if k == i || k == j || !naive_has(top, c) {
                    continue;
                }
                let shape_fits = match card.shape {
                    Shape::Line => naive_touch(i, j) && naive_step(i, j) == naive_step(j, k),
                    Shape::Triangle => naive_touch(i, j) && naive_touch(j, k) && naive_touch(i, k),
                };
                if shape_fits {
                    return true;
                }
            }
        }
    }
    false
}
