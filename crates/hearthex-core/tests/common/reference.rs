//! Reference replays (law L16): whole games recorded to a file, so a later build, or a later
//! version of the engine, can be checked against them.
//!
//! `tests/fixtures/reference_replays.txt` holds one block per game, blocks separated by a blank
//! line. Lines starting with `#` are comments. Each block is a list of `key value` lines:
//!
//! - `seed`: the game's seed, for `new_game`.
//! - `bots`: the seeds of the two `RandomBot`s that played it, Player One first.
//! - `actions`: every action taken, in order, as its number in the fixed action space
//!   (`Action::index`).
//! - The rest describe the finished game, read through the engine's public accessors. See
//!   [`summary`].
//!
//! Declared with `#[path = "common/reference.rs"] mod reference;` by `tests/reference_replays.rs`
//! and with `#[path = "../tests/common/reference.rs"] mod reference;` by
//! `examples/record_replays.rs`, which writes the file.

use hearthex_core::{
    play_game, Action, Bot, CardId, GameState, Observation, Outcome, Player, RandomBot, SpaceId,
    TokenId, SPACE_COUNT,
};
use std::cell::RefCell;

/// How many games the file holds: seeds `0..GAMES`.
pub const GAMES: u64 = 32;

/// Where the file lives, from the crate's folder.
pub const FILE: &str = "tests/fixtures/reference_replays.txt";

/// The comment at the top of the file.
const HEADER: &str = "\
# Reference replays (law L16). Written by `cargo run -p hearthex-core --example record_replays`.
# Do not edit by hand. The format is described in crates/hearthex-core/tests/common/reference.rs.
# If a change to the engine changes these games, rewrite this file in the same pull request and
# say why in its description.
";

/// One recorded game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Record {
    pub seed: u64,
    /// Player One's bot seed, then Player Two's.
    pub bots: [u64; 2],
    /// Every action taken, in order, by number.
    pub actions: Vec<usize>,
    /// The finished game, as `(key, value)` lines in file order. See [`summary`].
    pub end: Vec<(String, String)>,
}

/// The bot seeds for game `seed`. Each bot in the file gets its own seed, so no two share a
/// random stream.
pub fn bot_seeds(seed: u64) -> [u64; 2] {
    [2 * seed, 2 * seed + 1]
}

/// A `RandomBot` that also writes each choice into a list it shares with the other player's bot.
struct Logged<'a> {
    bot: RandomBot,
    log: &'a RefCell<Vec<usize>>,
}

impl Bot for Logged<'_> {
    fn choose(&mut self, observation: &Observation, legal: &[Action]) -> Action {
        let action = self.bot.choose(observation, legal);
        self.log.borrow_mut().push(action.index());
        action
    }
}

/// Play game `seed` with its two `RandomBot`s through `play_game`, and record it.
pub fn record(seed: u64) -> Record {
    let bots = bot_seeds(seed);
    let log = RefCell::new(Vec::new());
    let mut one = Logged {
        bot: RandomBot::new(bots[0]),
        log: &log,
    };
    let mut two = Logged {
        bot: RandomBot::new(bots[1]),
        log: &log,
    };
    let end = play_game(seed, &mut one, &mut two);
    Record {
        seed,
        bots,
        actions: log.into_inner(),
        end: summary(&end),
    }
}

/// A finished game as `(key, value)` lines: the scores, the outcome, then where every card,
/// coin and token ended up. Tokens and cards are written by their ids, so a token that ends in
/// a different place, even one of the same kind, shows up as a difference.
pub fn summary(state: &GameState) -> Vec<(String, String)> {
    let mut lines = Vec::new();
    let mut line = |key: &str, value: String| lines.push((key.to_string(), value));
    line("scores", join(state.scores()));
    line("card-points", join(state.card_points()));
    line(
        "outcome",
        match state.outcome() {
            None => "none",
            Some(Outcome::Win(Player::One)) => "one",
            Some(Outcome::Win(Player::Two)) => "two",
            Some(Outcome::SharedWin) => "shared",
        }
        .to_string(),
    );
    line("coins", join(Player::ALL.map(|p| state.coins(p))));
    for (player, name) in [(Player::One, "one"), (Player::Two, "two")] {
        line(&format!("hand-{name}"), cards(state.hand(player)));
        line(&format!("scored-{name}"), cards(state.scored(player)));
        line(&format!("bottomed-{name}"), cards(state.bottomed(player)));
    }
    line("deck", cards(state.deck()));
    line("bag", tokens(state.bag()));
    line("extras", tokens(state.extras()));
    let board = (0..SPACE_COUNT)
        .map(|index| {
            let space = SpaceId::new(index).expect("index is below SPACE_COUNT");
            match state.stack(space).tokens() {
                [] => "-".to_string(),
                stack => stack
                    .iter()
                    .map(|t| t.index().to_string())
                    .collect::<Vec<_>>()
                    .join(","),
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    line("board", board);
    lines
}

fn join(values: impl IntoIterator<Item = usize>) -> String {
    values
        .into_iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Card numbers in order, or `-` for none.
fn cards(cards: &[CardId]) -> String {
    if cards.is_empty() {
        "-".to_string()
    } else {
        join(cards.iter().map(|c| c.number()))
    }
}

/// Token ids in order, or `-` for none.
fn tokens(tokens: &[TokenId]) -> String {
    if tokens.is_empty() {
        "-".to_string()
    } else {
        join(tokens.iter().map(|t| t.index()))
    }
}

/// The whole file for `records`.
pub fn render(records: &[Record]) -> String {
    let mut text = HEADER.to_string();
    for record in records {
        text.push('\n');
        text.push_str(&format!("seed {}\n", record.seed));
        text.push_str(&format!("bots {} {}\n", record.bots[0], record.bots[1]));
        text.push_str(&format!(
            "actions {}\n",
            join(record.actions.iter().copied())
        ));
        for (key, value) in &record.end {
            text.push_str(&format!("{key} {value}\n"));
        }
    }
    text
}

/// Read the file back. Panics, naming the line, on anything it cannot read.
pub fn parse(text: &str) -> Vec<Record> {
    let mut records = Vec::new();
    let mut block: Vec<(usize, &str, &str)> = Vec::new();
    let lines = text.lines().enumerate().map(|(i, line)| (i + 1, line));
    for (number, line) in lines.chain([(0, "")]) {
        if line.starts_with('#') {
            continue;
        }
        if line.is_empty() {
            if !block.is_empty() {
                records.push(parse_block(&block));
                block.clear();
            }
            continue;
        }
        let (key, value) = line
            .split_once(' ')
            .unwrap_or_else(|| panic!("{FILE} line {number}: expected `key value`"));
        block.push((number, key, value));
    }
    records
}

fn parse_block(block: &[(usize, &str, &str)]) -> Record {
    let field = |at: usize, want: &str| -> &str {
        let (number, key, value) = block
            .get(at)
            .unwrap_or_else(|| panic!("{FILE}: a game ends before its `{want}` line"));
        assert_eq!(*key, want, "{FILE} line {number}: expected `{want}`");
        value
    };
    let numbers = |at: usize, want: &str| -> Vec<u64> {
        let value = field(at, want);
        value
            .split(' ')
            .map(|n| {
                n.parse()
                    .unwrap_or_else(|_| panic!("{FILE}: `{want}` has `{n}`, not a number"))
            })
            .collect()
    };
    let seed = numbers(0, "seed");
    let bots = numbers(1, "bots");
    assert!(
        seed.len() == 1 && bots.len() == 2,
        "{FILE}: bad `seed` or `bots` line"
    );
    let actions = numbers(2, "actions")
        .into_iter()
        .map(|n| n as usize)
        .collect();
    let end = block[3..]
        .iter()
        .map(|&(_, key, value)| (key.to_string(), value.to_string()))
        .collect();
    Record {
        seed: seed[0],
        bots: [bots[0], bots[1]],
        actions,
        end,
    }
}
