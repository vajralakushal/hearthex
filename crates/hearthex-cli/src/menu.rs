//! The numbered menu of legal actions, what each entry says, and how typed input picks one.

use crate::text::{
    ability_words, card_points, card_words, color_name, coord, kind_name, top_kind, top_name,
};
use hearthex_core::{board, Action, Axial, Observation, Phase, SpaceId};

/// One line of the menu: an action and what it means in plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntry {
    pub action: Action,
    pub text: String,
}

/// The legal actions in the order they are shown, numbered from 1.
///
/// The main choices come first, then "Done", then "Spend a coin", so option 1 is always the
/// obvious move and the two ways of ending a step are never the first thing under the finger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    entries: Vec<MenuEntry>,
    default: Option<usize>,
}

/// What a typed line asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Action(Action),
    Help,
    Quit,
    /// Print the whole screen again.
    Board,
}

impl Menu {
    pub fn new(obs: &Observation, legal: &[Action]) -> Menu {
        let mut actions = legal.to_vec();
        actions.sort_by_key(|&a| (shown_order(a), reading_order(a, obs)));
        let entries: Vec<MenuEntry> = actions
            .into_iter()
            .map(|action| MenuEntry {
                action,
                text: describe(action, obs),
            })
            .collect();
        let default = default_entry(obs.phase, &entries);
        Menu { entries, default }
    }

    pub fn entries(&self) -> &[MenuEntry] {
        &self.entries
    }

    /// The entry that Enter alone picks, as an index into [`Menu::entries`].
    ///
    /// There is one only where it can skip nothing: pulling at the start of a turn, and
    /// finishing when no card in hand matches the board. Placing, firing, choosing a space or a
    /// card, and finishing while a card could still score never have one.
    pub fn default_index(&self) -> Option<usize> {
        self.default
    }

    fn position_of(&self, action: Action) -> Option<usize> {
        self.entries.iter().position(|e| e.action == action)
    }
}

/// Spaces in the order the board is read, top row first and left to right, as the board is
/// drawn. Cards in the order of the hand, as the hand is listed. Every other action keeps its
/// place in the action numbering.
fn reading_order(action: Action, obs: &Observation) -> usize {
    match action {
        Action::Space(space) => {
            let Axial { q, r } = board().axial(space);
            ((r + 10) * 100 + (q + 10)) as usize
        }
        Action::ScoreCard(card) | Action::BottomCard(card) => obs
            .hand
            .iter()
            .position(|&c| c == card)
            .unwrap_or(usize::MAX),
        other => other.index(),
    }
}

/// Main choices, then Done, then the coin.
fn shown_order(action: Action) -> u8 {
    match action {
        Action::Done => 1,
        Action::SpendCoin => 2,
        _ => 0,
    }
}

fn default_entry(phase: Phase, entries: &[MenuEntry]) -> Option<usize> {
    let find = |wanted: Action| entries.iter().position(|e| e.action == wanted);
    match phase {
        Phase::TurnStart => find(Action::Pull),
        Phase::Score | Phase::LastChance => {
            let a_card_scores = entries
                .iter()
                .any(|e| matches!(e.action, Action::ScoreCard(_)));
            if a_card_scores {
                None
            } else {
                find(Action::Done)
            }
        }
        Phase::Place
        | Phase::AfterPlace
        | Phase::SkyPick
        | Phase::RedSource
        | Phase::RedDestination
        | Phase::NavyFirstSource
        | Phase::NavyFirstDestination
        | Phase::NavySecondSource
        | Phase::NavySecondDestination
        | Phase::PurpleFirst
        | Phase::PurpleSecond
        | Phase::GreenTarget
        | Phase::GreenAbility
        | Phase::Bottom
        | Phase::GameOver => None,
    }
}

/// What an action means right now, in plain words. The phase decides what a space or a "Done"
/// means. The `match` has no catch-all arm, so a new kind of action does not compile until it
/// is described here.
pub fn describe(action: Action, obs: &Observation) -> String {
    match action {
        Action::Space(space) => describe_space(space, obs),
        Action::Pull => "Pull a token from the bag".to_string(),
        Action::Done => match obs.phase {
            Phase::AfterPlace => "Don't fire".to_string(),
            Phase::NavySecondSource => "Stop: no second move".to_string(),
            Phase::Score => "Done scoring (end your turn)".to_string(),
            Phase::LastChance => "Done (end the game)".to_string(),
            _ => "Done".to_string(),
        },
        Action::SpendCoin => {
            let drawn = obs.deck_size.min(2);
            let cards = if drawn == 1 { "1 card" } else { "2 cards" };
            format!("Spend a coin: draw {cards}, then bottom the extras (-1 point)")
        }
        Action::Fire(color) => {
            let placed = obs.firing_space.and_then(|s| top_kind(obs, s));
            let ability = ability_words(color);
            match placed {
                Some(kind) if kind.colors().len() == 2 => {
                    format!("Fire as {}: {ability}", color_name(color))
                }
                _ => format!("Fire the {}: {ability}", color_name(color)),
            }
        }
        Action::PickToken(kind) => format!("Keep the {}", kind_name(kind)),
        Action::ScoreCard(card) => format!(
            "Score card #{}: {} ({} points)",
            card.number(),
            card_words(card),
            card_points(card)
        ),
        Action::BottomCard(card) => format!(
            "Put card #{} on the bottom ({})",
            card.number(),
            card_words(card)
        ),
    }
}

fn describe_space(space: SpaceId, obs: &Observation) -> String {
    let at = coord(space);
    let top = top_name(obs, Some(space));
    match obs.phase {
        Phase::Place => format!("Place on {at} ({})", under(space, obs)),
        Phase::RedSource | Phase::NavyFirstSource | Phase::NavySecondSource => {
            format!("Move the {top} on {at}")
        }
        Phase::RedDestination | Phase::NavyFirstDestination | Phase::NavySecondDestination => {
            format!("Move it to {at} ({})", under(space, obs))
        }
        Phase::PurpleFirst => format!("Swap the {top} on {at}"),
        Phase::PurpleSecond => format!("Swap with the {top} on {at}"),
        Phase::GreenTarget => format!("Fire the {top} on {at}"),
        Phase::TurnStart
        | Phase::AfterPlace
        | Phase::SkyPick
        | Phase::GreenAbility
        | Phase::Bottom
        | Phase::Score
        | Phase::LastChance
        | Phase::GameOver => format!("Space {at}"),
    }
}

/// What a token placed on `space` would land on: `empty`, `on Red`, or `on a stack of 2`.
fn under(space: SpaceId, obs: &Observation) -> String {
    match obs.board[space.index()].as_slice() {
        [] => "empty".to_string(),
        [one] => format!("on {}", kind_name(one.kind)),
        more => format!("on a stack of {}", more.len()),
    }
}

/// Turn one typed line into a choice, or say in one line what was wrong with it.
///
/// Accepted: the number of a menu entry; a space as `q,r` (`0,-1`, `0 -1`, `(0,-1)`) when that
/// space is on the menu; `c` for the coin; `?` or `help`; `q` or `quit`; and an empty line when
/// the menu has a default.
pub fn parse(line: &str, menu: &Menu) -> Result<Choice, String> {
    let typed = line.trim();
    let lower = typed.to_lowercase();
    let count = menu.entries.len();
    let how = match menu.entries.iter().find_map(|e| match e.action {
        Action::Space(space) => Some(coord(space)),
        _ => None,
    }) {
        Some(example) => format!(
            "Type a number 1-{count} (spaces show theirs on the board), a coordinate like {example}, or ? for help."
        ),
        None => format!("Type a number 1-{count}, or ? for help."),
    };

    match lower.as_str() {
        "" => {
            return match menu.default {
                Some(i) => Ok(Choice::Action(menu.entries[i].action)),
                None => Err(format!("Nothing is picked for you here. {how}")),
            };
        }
        "?" | "help" | "h" => return Ok(Choice::Help),
        "b" | "board" => return Ok(Choice::Board),
        "q" | "quit" | "exit" => return Ok(Choice::Quit),
        "c" | "coin" => {
            return match menu.position_of(Action::SpendCoin) {
                Some(i) => Ok(Choice::Action(menu.entries[i].action)),
                None => Err(
                    "You cannot spend a coin now (none left, one already spent this turn, or the deck is empty)."
                        .to_string(),
                ),
            };
        }
        _ => {}
    }

    if let Some((q, r)) = coordinates(&lower) {
        let space = board().space_at(Axial { q, r });
        return match space {
            None => Err(format!("{q},{r} is not a space on the board.")),
            Some(space) => match menu.position_of(Action::Space(space)) {
                Some(i) => Ok(Choice::Action(menu.entries[i].action)),
                None => Err(format!("{q},{r} is not one of your choices here. {how}")),
            },
        };
    }

    if let Ok(number) = lower.parse::<i64>() {
        let entry = usize::try_from(number)
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| menu.entries.get(i));
        return match entry {
            Some(entry) => Ok(Choice::Action(entry.action)),
            None => Err(format!("There is no option {number}. Choose 1-{count}.")),
        };
    }

    Err(format!("I don't understand '{typed}'. {how}"))
}

/// `q,r` as two whole numbers, split by a comma or spaces, with optional brackets.
fn coordinates(text: &str) -> Option<(i32, i32)> {
    let inner = text.trim_matches(|c| c == '(' || c == ')');
    let mut parts = inner
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty());
    let q = parts.next()?.parse().ok()?;
    let r = parts.next()?.parse().ok()?;
    parts.next().is_none().then_some((q, r))
}
