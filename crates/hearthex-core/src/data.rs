//! The files in `data/`, embedded in the binary and parsed once into typed values.
//!
//! The core crate does no I/O, so `include_str!` copies each file into the compiled code.
//! The files are checked while parsing. A bad file is a bug in the repo, not a runtime
//! condition, so the accessors panic with the parse error. `tests/data_files.rs` runs them.

use crate::ids::{
    CardId, Color, SpaceId, TokenKind, CARD_COUNT, COLOR_COUNT, HYBRID_COUNT, SPACE_COUNT,
};
use serde::Deserialize;
use std::sync::LazyLock;

const BOARD_TOML: &str = include_str!("../../../data/board.toml");
const COMPONENTS_TOML: &str = include_str!("../../../data/components.toml");
const GOAL_CARDS_CSV: &str = include_str!("../../../data/goal_cards.csv");

/// Axial hex coordinates `(q, r)`, as in `data/README.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Axial {
    pub q: i32,
    pub r: i32,
}

/// `data/board.toml`.
#[derive(Debug)]
pub struct Board {
    /// Indexed by [`SpaceId::index`].
    pub spaces: [Axial; SPACE_COUNT],
    pub center: SpaceId,
    /// The ring around the center, where one token of each color starts (`RULES.md` §3).
    pub starting_spaces: [SpaceId; COLOR_COUNT],
}

impl Board {
    pub fn axial(&self, space: SpaceId) -> Axial {
        self.spaces[space.index()]
    }

    pub fn space_at(&self, at: Axial) -> Option<SpaceId> {
        self.spaces
            .iter()
            .position(|&a| a == at)
            .and_then(SpaceId::new)
    }
}

/// `data/components.toml`.
#[derive(Debug)]
pub struct Components {
    pub solids_per_color: usize,
    /// Indexed by hybrid position, as in [`TokenKind::hybrid`].
    pub hybrids: [[Color; 2]; HYBRID_COUNT],
    pub coins_per_player: usize,
    /// Points an unspent coin is worth at game end.
    pub coin_value: usize,
    pub hand_size: usize,
    pub max_stack_height: usize,
    /// The Fire Up Chart, highest first. It is [`Color::ALL`].
    pub fire_up_order: [Color; COLOR_COUNT],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Line,
    Triangle,
}

/// One row of `data/goal_cards.csv`.
///
/// For a line, `colors` run end to end, so a mixed line is `[a, a, b]`. For a triangle they run
/// clockwise from the top.
#[derive(Debug, PartialEq, Eq)]
pub struct GoalCard {
    pub id: CardId,
    pub shape: Shape,
    pub colors: [Color; 3],
    pub points: u8,
}

static BOARD: LazyLock<Board> = LazyLock::new(|| {
    parse_board(BOARD_TOML).unwrap_or_else(|e| panic!("data/board.toml is invalid: {e}"))
});
static COMPONENTS: LazyLock<Components> = LazyLock::new(|| {
    parse_components(COMPONENTS_TOML)
        .unwrap_or_else(|e| panic!("data/components.toml is invalid: {e}"))
});
static GOAL_CARDS: LazyLock<[GoalCard; CARD_COUNT]> = LazyLock::new(|| {
    parse_goal_cards(GOAL_CARDS_CSV)
        .unwrap_or_else(|e| panic!("data/goal_cards.csv is invalid: {e}"))
});

pub fn board() -> &'static Board {
    &BOARD
}

pub fn components() -> &'static Components {
    &COMPONENTS
}

/// All 42 cards, ordered by id: `goal_cards()[id.number() - 1]`.
pub fn goal_cards() -> &'static [GoalCard; CARD_COUNT] {
    &GOAL_CARDS
}

pub fn goal_card(id: CardId) -> &'static GoalCard {
    &GOAL_CARDS[id.number() - 1]
}

static SOLID_COLORS: [Color; COLOR_COUNT] = Color::ALL;

impl TokenKind {
    /// The colors this token counts as: one for a solid, two for a hybrid.
    pub fn colors(self) -> &'static [Color] {
        match self.index().checked_sub(COLOR_COUNT) {
            None => &SOLID_COLORS[self.index()..=self.index()],
            Some(position) => &components().hybrids[position],
        }
    }
}

type ParseResult<T> = Result<T, String>;

fn color_named(name: &str) -> ParseResult<Color> {
    Color::ALL
        .into_iter()
        .find(|c| c.name() == name)
        .ok_or_else(|| format!("unknown color {name:?}"))
}

fn parse_board(text: &str) -> ParseResult<Board> {
    #[derive(Deserialize)]
    struct File {
        spaces: Vec<[i32; 2]>,
        center: [i32; 2],
        starting_spaces: Vec<[i32; 2]>,
    }
    let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
    let axial = |[q, r]: [i32; 2]| Axial { q, r };

    let spaces: [Axial; SPACE_COUNT] = file
        .spaces
        .iter()
        .copied()
        .map(axial)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|v: Vec<Axial>| format!("expected {SPACE_COUNT} spaces, found {}", v.len()))?;
    for (i, space) in spaces.iter().enumerate() {
        if spaces[..i].contains(space) {
            return Err(format!("space {space:?} is listed twice"));
        }
    }

    let find = |at: [i32; 2]| {
        spaces
            .iter()
            .position(|&s| s == axial(at))
            .and_then(SpaceId::new)
            .ok_or_else(|| format!("{at:?} is not one of the spaces"))
    };
    let starting_spaces = file
        .starting_spaces
        .iter()
        .map(|&at| find(at))
        .collect::<ParseResult<Vec<_>>>()?
        .try_into()
        .map_err(|v: Vec<SpaceId>| {
            format!("expected {COLOR_COUNT} starting spaces, found {}", v.len())
        })?;

    Ok(Board {
        spaces,
        center: find(file.center)?,
        starting_spaces,
    })
}

fn parse_components(text: &str) -> ParseResult<Components> {
    #[derive(Deserialize)]
    struct File {
        solid_tokens: SolidTokens,
        hybrid_tokens: Vec<Hybrid>,
        coins: Coins,
        hand: Hand,
        stack: Stack,
        fire_up_chart: Chart,
    }
    #[derive(Deserialize)]
    struct SolidTokens {
        per_color: usize,
    }
    #[derive(Deserialize)]
    struct Hybrid {
        colors: [String; 2],
    }
    #[derive(Deserialize)]
    struct Coins {
        per_player: usize,
        value_at_end: usize,
    }
    #[derive(Deserialize)]
    struct Hand {
        size: usize,
    }
    #[derive(Deserialize)]
    struct Stack {
        max_height: usize,
    }
    #[derive(Deserialize)]
    struct Chart {
        order: Vec<String>,
    }
    let file: File = toml::from_str(text).map_err(|e| e.to_string())?;

    let hybrids = file
        .hybrid_tokens
        .iter()
        .map(|h| Ok([color_named(&h.colors[0])?, color_named(&h.colors[1])?]))
        .collect::<ParseResult<Vec<_>>>()?
        .try_into()
        .map_err(|v: Vec<_>| format!("expected {HYBRID_COUNT} hybrids, found {}", v.len()))?;
    let fire_up_order: [Color; COLOR_COUNT] = file
        .fire_up_chart
        .order
        .iter()
        .map(|name| color_named(name))
        .collect::<ParseResult<Vec<_>>>()?
        .try_into()
        .map_err(|v: Vec<_>| {
            format!(
                "expected {COLOR_COUNT} colors in the chart, found {}",
                v.len()
            )
        })?;
    if fire_up_order != Color::ALL {
        return Err("the Fire Up Chart must list the colors in Color::ALL order".to_string());
    }

    Ok(Components {
        solids_per_color: file.solid_tokens.per_color,
        hybrids,
        coins_per_player: file.coins.per_player,
        coin_value: file.coins.value_at_end,
        hand_size: file.hand.size,
        max_stack_height: file.stack.max_height,
        fire_up_order,
    })
}

fn parse_goal_cards(text: &str) -> ParseResult<[GoalCard; CARD_COUNT]> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default();
    if header != "id,shape,a,b,c,points,notes" {
        return Err(format!("unexpected header {header:?}"));
    }

    let mut cards = Vec::new();
    for line in lines.filter(|l| !l.trim().is_empty()) {
        cards.push(parse_card_row(line).map_err(|e| format!("row {line:?}: {e}"))?);
    }
    cards.sort_by_key(|card| card.id);
    for (card, expected) in cards.iter().zip(1..) {
        if card.id.number() != expected {
            return Err(format!("card ids must be 1 to {CARD_COUNT}, each once"));
        }
    }
    cards
        .try_into()
        .map_err(|v: Vec<_>| format!("expected {CARD_COUNT} cards, found {}", v.len()))
}

fn parse_card_row(line: &str) -> ParseResult<GoalCard> {
    // The last column, `notes`, is free text and may hold commas, so it is never split.
    let fields: Vec<&str> = line.splitn(7, ',').collect();
    let [id, shape, a, b, c, points, _notes] = fields[..] else {
        return Err("expected 7 columns".to_string());
    };
    let id = id
        .parse()
        .ok()
        .and_then(CardId::new)
        .ok_or_else(|| format!("bad id {id:?}"))?;
    let shape = match shape {
        "line" => Shape::Line,
        "triangle" => Shape::Triangle,
        other => return Err(format!("unknown shape {other:?}")),
    };
    let points = points
        .parse()
        .map_err(|_| format!("bad points {points:?}"))?;
    Ok(GoalCard {
        id,
        shape,
        colors: [color_named(a)?, color_named(b)?, color_named(c)?],
        points,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_files_parse() {
        assert!(parse_board(BOARD_TOML).is_ok());
        assert!(parse_components(COMPONENTS_TOML).is_ok());
        assert!(parse_goal_cards(GOAL_CARDS_CSV).is_ok());
    }

    #[test]
    fn a_missing_card_is_rejected() {
        let short: String = GOAL_CARDS_CSV
            .lines()
            .take(42)
            .collect::<Vec<_>>()
            .join("\n");
        let error = parse_goal_cards(&short).unwrap_err();
        assert!(error.contains("expected 42 cards, found 41"), "{error}");
    }

    #[test]
    fn an_unknown_color_is_rejected() {
        let bad = GOAL_CARDS_CSV.replacen("red,red,green", "red,red,orange", 1);
        let error = parse_goal_cards(&bad).unwrap_err();
        assert!(error.contains("unknown color"), "{error}");
    }

    #[test]
    fn a_duplicate_space_is_rejected() {
        let bad = BOARD_TOML.replacen("[-2, 1]", "[-2, 0]", 1);
        let error = parse_board(&bad).unwrap_err();
        assert!(error.contains("listed twice"), "{error}");
    }

    #[test]
    fn a_missing_hybrid_is_rejected() {
        let bad = COMPONENTS_TOML.replacen(
            "[[hybrid_tokens]]\ncolors = [\"purple\", \"green\"]\n",
            "",
            1,
        );
        let error = parse_components(&bad).unwrap_err();
        assert!(error.contains("expected 6 hybrids, found 5"), "{error}");
    }
}
