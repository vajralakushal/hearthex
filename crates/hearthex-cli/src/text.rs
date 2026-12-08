//! Names, letters and plain-words descriptions shared by every screen.
//!
//! The words come from the glossary in `RULES.md` §1: colors by name, never the names of the
//! original game.

use hearthex_core::{
    board, goal_card, Axial, CardId, Color, Observation, Shape, SpaceId, TokenKind,
};

pub fn color_name(color: Color) -> &'static str {
    match color {
        Color::Yellow => "Yellow",
        Color::Sky => "Sky",
        Color::Red => "Red",
        Color::Navy => "Navy",
        Color::Purple => "Purple",
        Color::Green => "Green",
    }
}

/// One letter per color. All six are different, so a board with colour off is still readable.
pub fn color_letter(color: Color) -> char {
    match color {
        Color::Yellow => 'Y',
        Color::Sky => 'S',
        Color::Red => 'R',
        Color::Navy => 'N',
        Color::Purple => 'P',
        Color::Green => 'G',
    }
}

/// `Red` for a solid token, `Red/Green` for a hybrid.
pub fn kind_name(kind: TokenKind) -> String {
    kind.colors()
        .iter()
        .map(|&c| color_name(c))
        .collect::<Vec<_>>()
        .join("/")
}

/// `R` for a solid token, `R/G` for a hybrid.
pub fn kind_letters(kind: TokenKind) -> String {
    kind.colors()
        .iter()
        .map(|&c| color_letter(c).to_string())
        .collect::<Vec<_>>()
        .join("/")
}

/// A space as `data/board.toml` and `docs/board.svg` write it: `q,r`.
pub fn coord(space: SpaceId) -> String {
    let Axial { q, r } = board().axial(space);
    format!("{q},{r}")
}

/// `a Red`, `a Red/Green`.
pub fn a_kind(kind: TokenKind) -> String {
    format!("a {}", kind_name(kind))
}

/// The tokens `kinds` as a list in words: `Red`, `Red and Navy`, `Red, Navy and Green`.
pub fn kind_list(kinds: &[TokenKind]) -> String {
    let names: Vec<String> = kinds.iter().map(|&k| kind_name(k)).collect();
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// The top token of the stack on `space`.
pub fn top_kind(obs: &Observation, space: SpaceId) -> Option<TokenKind> {
    obs.board[space.index()].last().map(|t| t.kind)
}

/// The name of the top token on `space`, or `token` if the space is empty or unknown.
pub fn top_name(obs: &Observation, space: Option<SpaceId>) -> String {
    space
        .and_then(|s| top_kind(obs, s))
        .map_or_else(|| "token".to_string(), kind_name)
}

/// A space's coordinate, or `?` where an observation does not say which space.
pub fn coord_or_unknown(space: Option<SpaceId>) -> String {
    space.map_or_else(|| "?".to_string(), coord)
}

/// What a goal card asks for, in plain words: `Red Red Green in a line`, `3 Red in a triangle`.
pub fn card_words(card: CardId) -> String {
    let card = goal_card(card);
    let [a, b, c] = card.colors;
    let shape = match card.shape {
        Shape::Line => "line",
        Shape::Triangle => "triangle",
    };
    if a == b && b == c {
        format!("3 {} in a {shape}", color_name(a))
    } else {
        format!(
            "{} {} {} in a {shape}",
            color_name(a),
            color_name(b),
            color_name(c)
        )
    }
}

/// A goal card in a few letters, for the scored piles: `NNS`, `tri YYY`.
pub fn card_letters(card: CardId) -> String {
    let card = goal_card(card);
    let letters: String = card.colors.iter().map(|&c| color_letter(c)).collect();
    match card.shape {
        Shape::Line => letters,
        Shape::Triangle => format!("tri {letters}"),
    }
}

pub fn card_points(card: CardId) -> usize {
    usize::from(goal_card(card).points)
}

/// What a color's ability does, from `RULES.md` §1.
pub fn ability_words(color: Color) -> &'static str {
    match color {
        Color::Yellow => "pull another token, place it, may fire it",
        Color::Sky => "pull 3 tokens, place 1, return 2",
        Color::Red => "move 1 adjacent token anywhere",
        Color::Navy => "move 1 or 2 adjacent tokens 1 space each",
        Color::Purple => "swap any 2 tokens",
        Color::Green => "fire 1 adjacent token",
    }
}

/// `1 card` or `2 cards`.
pub fn cards(count: usize) -> String {
    if count == 1 {
        "1 card".to_string()
    } else {
        format!("{count} cards")
    }
}
