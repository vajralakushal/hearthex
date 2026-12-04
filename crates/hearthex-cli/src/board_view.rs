//! The board as rows of hexes, laid out like `docs/board.svg`: rows of 3, 4, 5, 4 and 3 spaces,
//! each row shifted half a cell, with `r = -2` at the top.
//!
//! Each space takes two lines. The first is its coordinate, the second its stack from the bottom
//! (left) to the top (right). The top token is a capital letter, covered tokens are lowercase,
//! and a token that fired this turn has a `*` after it. A space the player can choose now shows
//! its menu number in front of the coordinate, as `3:2,-2`.

use crate::style::Style;
use crate::text::{coord, kind_letters};
use hearthex_core::{board, Axial, Observation, SeenToken, SpaceId, SPACE_COUNT};

/// Width of one space in characters. Wide enough for a stack of three hybrids, all fired.
pub const CELL: usize = 16;
const MARGIN: usize = 2;

/// Text with its colour codes left out, so it can be measured and centred.
struct Piece {
    plain: String,
    styled: String,
}

impl Piece {
    fn centred(&self) -> String {
        let room = CELL.saturating_sub(self.plain.chars().count());
        let left = room / 2;
        format!(
            "{}{}{}",
            " ".repeat(left),
            self.styled,
            " ".repeat(room - left)
        )
    }
}

fn label(space: SpaceId, number: Option<usize>, style: Style) -> Piece {
    let name = coord(space);
    match number {
        Some(number) => {
            let plain = format!("{number}:{name}");
            let styled = style.bold(&plain);
            Piece { plain, styled }
        }
        None => {
            let styled = style.dim(&name);
            Piece {
                plain: name,
                styled,
            }
        }
    }
}

fn stack(tokens: &[SeenToken], style: Style) -> Piece {
    if tokens.is_empty() {
        return Piece {
            plain: ".".to_string(),
            styled: style.dim("."),
        };
    }
    let mut plain = Vec::new();
    let mut styled = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let top = i + 1 == tokens.len();
        let letters = kind_letters(token.kind);
        let letters = if top { letters } else { letters.to_lowercase() };
        let mark = if token.fired_this_turn { "*" } else { "" };
        plain.push(format!("{letters}{mark}"));
        let colours = token.kind.colors();
        let mut text = String::new();
        for (part, &color) in letters.split('/').zip(colours) {
            if !text.is_empty() {
                text.push('/');
            }
            text.push_str(&style.token(part, color, top));
        }
        styled.push(format!("{text}{}", style.bold(mark)));
    }
    Piece {
        plain: plain.join(" "),
        styled: styled.join(" "),
    }
}

/// The board, two lines per row. `numbers[i]` is the menu number of space `i` when the player can
/// choose it now.
pub fn board_lines(
    obs: &Observation,
    numbers: &[Option<usize>; SPACE_COUNT],
    style: Style,
) -> Vec<String> {
    let mut lines = Vec::new();
    for r in -2i32..=2 {
        let indent = " ".repeat(MARGIN + r.unsigned_abs() as usize * CELL / 2);
        let mut labels = indent.clone();
        let mut stacks = indent;
        for q in (-2i32).max(-2 - r)..=2i32.min(2 - r) {
            let space = board()
                .space_at(Axial { q, r })
                .expect("every (q, r) in a radius-2 hexagon is a space");
            labels.push_str(&label(space, numbers[space.index()], style).centred());
            stacks.push_str(&stack(&obs.board[space.index()], style).centred());
        }
        lines.push(labels.trim_end().to_string());
        lines.push(stacks.trim_end().to_string());
    }
    lines
}
