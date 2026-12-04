//! The screens: a decision (board, status, goal cards, question, menu) and the game-over screen.
//!
//! Everything here is a function of an [`Observation`], so a screen can show only what the
//! viewer may know (`RULES.md` §8, law L18).

use crate::board_view::board_lines;
use crate::menu::Menu;
use crate::prompt::prompt;
use crate::style::Style;
use crate::text::{card_letters, card_points, card_words, coord, kind_letters, kind_list};
use hearthex_core::{
    find_match, Action, CardId, HeldTokens, Observation, Outcome, Player, TokenKind, TopTokens,
    PLAYER_COUNT, SPACE_COUNT, TOKEN_KIND_COUNT,
};

/// Screens are written for terminals at least this wide.
const WIDTH: usize = 100;

const LEGEND: &str = "Legend: Y=yellow S=sky R=red N=navy P=purple G=green | R/G hybrid | top CAPS, under lower | *=fired";

/// The whole decision screen: legend, board, status, the viewer's goal cards, what is being
/// asked, and the menu of `legal` actions. It ends with a line saying what to type. The prompt
/// itself is left to the caller.
pub fn render(obs: &Observation, legal: &[Action], color: bool) -> String {
    compose(obs, legal, color, &mut Shown::default(), true)
}

/// The last text printed for each section of the screen, so a section is printed again only when
/// it has changed since.
#[derive(Debug, Clone, Default)]
pub struct Shown {
    board: Option<String>,
    status: Option<String>,
    cards: Option<String>,
    legend: bool,
}

impl Shown {
    /// Forget the sections, so the next screen prints them all. The legend stays printed once.
    pub fn reprint_all(&mut self) {
        self.board = None;
        self.status = None;
        self.cards = None;
    }
}

/// The next screen of a game. A section (board, status, goal cards with the scored piles) is
/// printed only if its text differs from what `shown` last printed, except that a choice between
/// spaces always prints the board, because the board carries the numbers. The legend is printed
/// the first time only. What is always printed: the held tokens, the question, the menu and the
/// hint. `shown` is updated to match.
pub fn render_step(obs: &Observation, legal: &[Action], color: bool, shown: &mut Shown) -> String {
    compose(obs, legal, color, shown, !shown.legend)
}

fn compose(
    obs: &Observation,
    legal: &[Action],
    color: bool,
    shown: &mut Shown,
    legend: bool,
) -> String {
    let style = Style::new(color);
    let menu = Menu::new(obs, legal);
    let mut numbers = [None; SPACE_COUNT];
    for (i, entry) in menu.entries().iter().enumerate() {
        if let Action::Space(space) = entry.action {
            numbers[space.index()] = Some(i + 1);
        }
    }
    let choosing_a_space = numbers.iter().any(Option::is_some);

    let board = board_lines(obs, &[None; SPACE_COUNT], style).join("\n");
    let status = status_lines(obs, style).join("\n");
    let cards = [goal_card_lines(obs, style), scored_lines(obs)]
        .concat()
        .join("\n");
    let print_board = choosing_a_space || shown.board.as_ref() != Some(&board);
    let print_status = shown.status.as_ref() != Some(&status);
    let print_cards = shown.cards.as_ref() != Some(&cards);

    let mut lines = Vec::new();
    if print_board || print_status || print_cards {
        lines.push(String::new());
    }
    if print_board {
        lines.extend(board_lines(obs, &numbers, style));
    }
    if legend {
        lines.push(style.dim(LEGEND));
    }
    if print_status {
        lines.push(status.clone());
    }
    if print_cards {
        lines.push(cards.clone());
    }
    if !lines.is_empty() {
        lines.push(String::new());
    }
    match &obs.held {
        HeldTokens::Seen(kinds) if kinds.is_empty() => {}
        HeldTokens::Seen(kinds) => lines.push(format!("Holding: {}", kind_list(kinds))),
        HeldTokens::Hidden(count) => lines.push(format!("Holding: {count} tokens (hidden)")),
    }
    lines.push(style.bold(&prompt(obs)));
    lines.extend(menu_lines(&menu, choosing_a_space));
    lines.push(style.dim(&hint(&menu, choosing_a_space)));

    shown.board = Some(board);
    shown.status = Some(status);
    shown.cards = Some(cards);
    shown.legend = true;
    finish(lines)
}

/// The final screen: the board, each player's score broken down, and who won.
pub fn render_game_over(obs: &Observation, outcome: Outcome, replay: &str, color: bool) -> String {
    let style = Style::new(color);
    let viewer = obs.viewer;
    let mut lines = vec![String::new(), style.alert("=== GAME OVER ===")];
    lines.extend(board_lines(obs, &[None; SPACE_COUNT], style));
    lines.push("Final scores (card points + 1 per unspent coin):".to_string());
    for (player, name) in [(viewer, "You"), (viewer.other(), "Bot")] {
        let i = player.index();
        let coins = obs.coins[i];
        lines.push(format!(
            "  {name}: {} = {} card points + {} coin{}",
            obs.scores[i],
            obs.card_points[i],
            coins,
            if coins == 1 { "" } else { "s" }
        ));
    }
    lines.extend(scored_lines(obs));
    let [mine, theirs] = [viewer, viewer.other()].map(|p| obs.scores[p.index()]);
    let [my_cards, their_cards] = [viewer, viewer.other()].map(|p| obs.scored[p.index()].len());
    let verdict = match outcome {
        Outcome::SharedWin => format!(
            "Same score ({mine}) and the same number of scored cards ({my_cards}): it is a shared win."
        ),
        Outcome::Win(winner) => {
            let who = if winner == viewer { "You win" } else { "Bot wins" };
            if mine == theirs {
                format!(
                    "{who}. The scores are tied at {mine}, so the tiebreak goes to more scored cards ({} to {}).",
                    my_cards.max(their_cards),
                    my_cards.min(their_cards)
                )
            } else {
                format!("{who}, {} to {}.", mine.max(theirs), mine.min(theirs))
            }
        }
    };
    lines.push(String::new());
    lines.push(style.alert(&verdict));
    lines.push(format!("Replay: {replay}"));
    finish(lines)
}

/// The text `?` prints: how to type, what the symbols mean.
pub fn help_text() -> String {
    [
        "How to play this screen:",
        "  Type the number of an option and press Enter.",
        "  When the choices are spaces, each one shows its number on the board, like 3:2,-2.",
        "  Type that number, or the coordinate itself (2,-2).",
        "  Enter on its own picks the option marked [Enter], when there is one.",
        "  c spends a coin. b shows the whole screen again. ? shows this help. q quits (it asks first).",
        "  Points read 6(7): 6 on scored cards, 7 if the game ended now with your unspent coins.",
        "  A turn: pull a token, place it, fire it if you like, then score cards that match.",
        "  Parts of the screen that have not changed are left out. Type b to see them.",
        LEGEND,
    ]
    .join("\n")
}

fn finish(lines: Vec<String>) -> String {
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

fn status_lines(obs: &Observation, style: Style) -> Vec<String> {
    let you = obs.viewer;
    let bot = you.other();
    let pair = |values: [String; PLAYER_COUNT]| {
        format!("You {}  Bot {}", values[you.index()], values[bot.index()])
    };
    let points = pair(Player::ALL.map(|p| obs.score_text(p)));
    let coins = pair(obs.coins.map(|c| c.to_string()));
    let hands = pair(obs.hand_sizes.map(|c| c.to_string()));
    let top = format!(
        "Points {points}   Coins {coins}   Hands {hands}   Deck {}",
        obs.deck_size
    );

    let bag_total: usize = obs.bag.iter().sum();
    let counts: Vec<String> = (0..TOKEN_KIND_COUNT)
        .filter_map(TokenKind::from_index)
        .map(|kind| {
            let letters = style_letters(kind, style);
            format!("{letters}{}", obs.bag[kind.index()])
        })
        .collect();
    let bag = format!(
        "Bag {bag_total}: {} | {}",
        counts[..6].join(" "),
        counts[6..].join(" ")
    );

    let end = if obs.end_triggered {
        "Game end: TRIGGERED, the last turns are being played"
    } else {
        "Game end: not triggered"
    };
    vec![top, bag, end.to_string()]
}

/// The letters of a token kind, in its colours.
fn style_letters(kind: TokenKind, style: Style) -> String {
    let plain = kind_letters(kind);
    let parts = plain.split('/').zip(kind.colors());
    parts
        .map(|(part, &color)| style.token(part, color, true))
        .collect::<Vec<_>>()
        .join("/")
}

fn goal_card_lines(obs: &Observation, style: Style) -> Vec<String> {
    let tops: TopTokens = std::array::from_fn(|i| obs.board[i].last().map(|t| t.kind));
    let mut lines = vec!["Your goal cards:".to_string()];
    if obs.hand.is_empty() {
        lines.push("  (none)".to_string());
    }
    for &card in &obs.hand {
        let text = format!(
            "  #{}  {} pts  {}",
            card.number(),
            card_points(card),
            card_words(card)
        );
        if find_match(card, &tops).is_some() {
            let padded = format!("{text:<44}");
            lines.push(format!("{padded}{}", style.alert("<== MATCHES NOW")));
        } else {
            lines.push(text);
        }
    }
    lines
}

fn scored_lines(obs: &Observation) -> Vec<String> {
    let viewer = obs.viewer;
    let mut lines = Vec::new();
    for (player, name) in [(viewer, "You"), (viewer.other(), "Bot")] {
        let cards: Vec<String> = obs.scored[player.index()]
            .iter()
            .map(|&card: &CardId| format!("#{} {}", card.number(), card_letters(card)))
            .collect();
        let prefix = format!("Scored  {name}:");
        if cards.is_empty() {
            lines.push(format!("{prefix} none"));
        } else {
            lines.extend(wrap(&prefix, &cards));
        }
    }
    lines
}

/// `prefix` and the `items` joined by commas, continued on indented lines past `WIDTH`.
fn wrap(prefix: &str, items: &[String]) -> Vec<String> {
    let indent = " ".repeat(prefix.chars().count());
    let mut lines = Vec::new();
    let mut line = prefix.to_string();
    for (i, item) in items.iter().enumerate() {
        let piece = if i + 1 < items.len() {
            format!(" {item},")
        } else {
            format!(" {item}")
        };
        if line.chars().count() + piece.chars().count() > WIDTH && line.trim() != prefix.trim() {
            lines.push(line);
            line = indent.clone();
        }
        line.push_str(&piece);
    }
    lines.push(line);
    lines
}

/// The menu, one entry per line. When the choices are spaces they are numbered on the board
/// instead, so only the other options (Done, Stop, the coin) are listed, with the numbers that
/// follow the spaces.
fn menu_lines(menu: &Menu, spaces_are_on_the_board: bool) -> Vec<String> {
    menu.entries()
        .iter()
        .enumerate()
        .filter(|(_, entry)| !(spaces_are_on_the_board && matches!(entry.action, Action::Space(_))))
        .map(|(i, entry)| {
            let marker = if menu.default_index() == Some(i) {
                "  [Enter]"
            } else {
                ""
            };
            format!("  {:>2}) {}{marker}", i + 1, entry.text)
        })
        .collect()
}

/// What to type, for this menu.
fn hint(menu: &Menu, spaces_are_on_the_board: bool) -> String {
    let count = menu.entries().len();
    let first_space = menu.entries().iter().find_map(|e| match e.action {
        Action::Space(space) => Some(coord(space)),
        _ => None,
    });
    let mut parts = vec![match first_space {
        Some(example) if spaces_are_on_the_board => {
            format!("Type the number shown on a space (or its coordinate: {example})")
        }
        _ => format!("Type a number 1-{count}"),
    }];
    if let Some(default) = menu.default_index() {
        parts.push(format!("Enter = {}", default + 1));
    }
    if menu.entries().iter().any(|e| e.action == Action::SpendCoin) {
        parts.push("c coin".to_string());
    }
    parts.push("b board".to_string());
    parts.push("? help".to_string());
    parts.push("q quit".to_string());
    parts.join(" | ")
}
