//! The state of a game, and how a game is set up (`RULES.md` §3).
//!
//! The turn itself lives in `turn`, the end-of-game results in `result`, and a builder for
//! hand-made positions in `position`. They are child modules so they can reach the private
//! fields below, which nothing outside this module can change directly.

mod observation;
mod position;
mod reshuffle;
mod result;
mod turn;

pub use observation::{HeldTokens, Observation, SeenToken};
pub use position::{Position, PositionError};
pub use result::Outcome;
pub use turn::IllegalAction;

use crate::data::{board, components};
use crate::fire_up::fire_up_cmp;
use crate::ids::{CardId, Color, Player, SpaceId, CARD_COUNT, PLAYER_COUNT, SPACE_COUNT};
use crate::matcher::TopTokens;
use crate::phase::Phase;
use crate::rng::{index_below, seeded, shuffle};
use crate::token::TokenId;
use rand_chacha::ChaCha8Rng;
use std::array;
use std::cmp::Ordering;

/// The tokens on one space, bottom to top. It never holds more than
/// `max_stack_height` tokens from `data/components.toml` (law L5).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Stack {
    tokens: Vec<TokenId>,
}

/// A token was pushed onto a stack that is already at its maximum height.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackFull;

impl Stack {
    pub fn new() -> Stack {
        Stack::default()
    }

    /// Put `token` on top, or refuse and leave the stack as it was.
    pub fn push(&mut self, token: TokenId) -> Result<(), StackFull> {
        if self.tokens.len() >= components().max_stack_height {
            return Err(StackFull);
        }
        self.tokens.push(token);
        Ok(())
    }

    /// Bottom to top.
    pub fn tokens(&self) -> &[TokenId] {
        &self.tokens
    }

    pub fn top(&self) -> Option<TokenId> {
        self.tokens.last().copied()
    }

    /// Take the top token off. Only an ability that puts it straight back on another stack
    /// calls this, so no token is ever lost (law L1).
    fn pop(&mut self) -> Option<TokenId> {
        self.tokens.pop()
    }

    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }
}

/// Everything about a game in progress, hidden information included.
///
/// Every token is in exactly one of the board, the bag, the extras or `held` (L1). Every goal
/// card is in exactly one of the deck, a hand or a scored pile (L3). Two states are equal only
/// if they would play out identically, random number generator included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameState {
    /// Indexed by [`SpaceId::index`].
    board: [Stack; SPACE_COUNT],
    bag: Vec<TokenId>,
    /// Set aside at setup, used only if the bag runs out (`RULES.md` §7). A pull that finds the
    /// bag empty, or a Sky that finds fewer than 3 in the bag, moves all of them into the bag at
    /// once, so this is either 6 tokens or none.
    extras: Vec<TokenId>,
    /// Pulled but not yet placed: the turn's pull, a Yellow's, a Sky's three while it is to
    /// pick, or the one token a Sky kept.
    held: Vec<TokenId>,
    /// Top card first.
    deck: Vec<CardId>,
    /// Indexed by [`Player::index`], as are the next four fields.
    hands: [Vec<CardId>; PLAYER_COUNT],
    scored: [Vec<CardId>; PLAYER_COUNT],
    coins: [usize; PLAYER_COUNT],
    coins_spent: [usize; PLAYER_COUNT],
    /// Every card each player has put on the bottom of the deck with a coin, in the order they
    /// were bottomed. Never pruned, even after the card is drawn again, so it does not tell
    /// anyone who drew it (`RULES.md` §8). Only its owner may see it.
    bottomed: [Vec<CardId>; PLAYER_COUNT],
    first_player: Player,
    to_move: Player,
    phase: Phase,
    /// The tokens fired so far this turn, in order (R-14). Emptied when the turn passes.
    fired: Vec<TokenId>,
    /// The token whose ability is on offer or being used: the token just placed until a
    /// `Fire` is chosen, then the token that fired. It stays this token even if another token
    /// lands on it. `None` outside the part of a turn between placing and scoring.
    firing: Option<TokenId>,
    /// The space chosen first by an ability that takes two choices to finish: a Red's or a Navy's
    /// source, between choosing it and choosing where the token goes, and Purple's first space.
    source: Option<SpaceId>,
    /// The token a Navy moved first, from its first destination until the turn goes to scoring.
    /// The second move may not take it again (R-17).
    navy_moved: Option<TokenId>,
    /// A Sky kept a token and it is still to be placed. Placing it goes straight to scoring: it is
    /// not fired and not on offer to fire (R-16).
    sky_placing: bool,
    /// The player to move has spent a coin in the turn in progress (R-11, law L8). Cleared when the
    /// turn passes, so the opponent's last chance is a turn of its own (R-22).
    coin_spent: bool,
    /// The phase a coin interrupted, while the player is putting cards on the bottom of the deck
    /// (`Phase::Bottom`). `None` in every other phase. Everything else the interrupted ability
    /// holds (`held`, `firing`, `source`, `navy_moved`, `sky_placing`) stays as it was.
    bottom_return: Option<Phase>,
    /// The last token was pulled or the last goal card was drawn (`RULES.md` §7, R-23). The
    /// player to move finishes their turn, then the opponent gets the last chance.
    end_triggered: bool,
    rng: ChaCha8Rng,
}

/// Start a game. The same seed gives the same game on every build (law L16).
pub fn new_game(seed: u64) -> GameState {
    GameState::new(seed)
}

impl GameState {
    /// Set up a game by the steps of `RULES.md` §3, in order. The random draws happen in that
    /// order too, so changing the order changes every game.
    pub fn new(seed: u64) -> GameState {
        let components = components();
        let mut rng = seeded(seed);

        // 1. Each player takes their coins.
        let coins = [components.coins_per_player; PLAYER_COUNT];

        // 2. Shuffle the deck. Player One draws their hand from the top, then Player Two.
        let mut deck: Vec<CardId> = (1..=CARD_COUNT).filter_map(CardId::new).collect();
        shuffle(&mut rng, &mut deck);
        let hands: [Vec<CardId>; PLAYER_COUNT] =
            array::from_fn(|_| deck.drain(..components.hand_size).collect());

        // 3. One solid of each color on the starting spaces, in random order.
        let mut ring_colors = Color::ALL;
        shuffle(&mut rng, &mut ring_colors);
        let mut board_stacks: [Stack; SPACE_COUNT] = array::from_fn(|_| Stack::new());
        let mut ring_tokens = Vec::new();
        for (&space, color) in board().starting_spaces.iter().zip(ring_colors) {
            let token = first_solid(color, 0);
            board_stacks[space.index()]
                .push(token)
                .expect("a starting space is empty");
            ring_tokens.push(token);
        }

        // 4. The next solid of each color is set aside as the extras.
        let extras: Vec<TokenId> = Color::ALL.map(|color| first_solid(color, 1)).to_vec();

        // 5. Everything else goes in the bag: the other solids, then the hybrids, by id.
        let mut bag: Vec<TokenId> = TokenId::all()
            .filter(|t| !ring_tokens.contains(t) && !extras.contains(t))
            .collect();

        // 6. Each player pulls a token. Both go back, and the higher goes first.
        let first_player = loop {
            let one = pull(&mut rng, &mut bag);
            let two = pull(&mut rng, &mut bag);
            let result = fire_up_cmp(one.kind(), two.kind());
            bag.push(one);
            bag.push(two);
            match result {
                Ordering::Greater => break Player::One,
                Ordering::Less => break Player::Two,
                Ordering::Equal => {}
            }
        };

        GameState {
            board: board_stacks,
            bag,
            extras,
            held: Vec::new(),
            deck,
            hands,
            scored: array::from_fn(|_| Vec::new()),
            coins,
            coins_spent: [0; PLAYER_COUNT],
            bottomed: array::from_fn(|_| Vec::new()),
            first_player,
            to_move: first_player,
            phase: Phase::TurnStart,
            fired: Vec::new(),
            firing: None,
            source: None,
            navy_moved: None,
            sky_placing: false,
            coin_spent: false,
            bottom_return: None,
            end_triggered: false,
            rng,
        }
    }

    pub fn stack(&self, space: SpaceId) -> &Stack {
        &self.board[space.index()]
    }

    pub fn bag(&self) -> &[TokenId] {
        &self.bag
    }

    pub fn extras(&self) -> &[TokenId] {
        &self.extras
    }

    /// Tokens pulled but not yet placed.
    pub fn held(&self) -> &[TokenId] {
        &self.held
    }

    /// The deck, top card first.
    pub fn deck(&self) -> &[CardId] {
        &self.deck
    }

    pub fn hand(&self, player: Player) -> &[CardId] {
        &self.hands[player.index()]
    }

    pub fn scored(&self, player: Player) -> &[CardId] {
        &self.scored[player.index()]
    }

    /// Coins the player still holds.
    pub fn coins(&self, player: Player) -> usize {
        self.coins[player.index()]
    }

    /// Coins the player has spent.
    pub fn coins_spent(&self, player: Player) -> usize {
        self.coins_spent[player.index()]
    }

    /// The cards the player has put on the bottom of the deck with a coin, in order. This is a
    /// history that is never pruned (see the field). Hidden from the opponent (`RULES.md` §8).
    pub fn bottomed(&self, player: Player) -> &[CardId] {
        &self.bottomed[player.index()]
    }

    pub fn first_player(&self) -> Player {
        self.first_player
    }

    pub fn to_move(&self) -> Player {
        self.to_move
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Whether the end of the game has been triggered. Once true, it stays true.
    pub fn end_triggered(&self) -> bool {
        self.end_triggered
    }

    /// The tokens fired so far this turn, in order (R-14). Empty when a turn starts.
    pub fn fired_this_turn(&self) -> &[TokenId] {
        &self.fired
    }

    /// The token whose ability is on offer or being used. After placing it is the token just
    /// placed. Once `Fire` is chosen it is the token that fired, even if a Red later covers it.
    /// `None` before placing and from scoring on.
    pub fn firing(&self) -> Option<TokenId> {
        self.firing
    }

    /// The space an ability has chosen and is waiting to finish with: the token a Red or a Navy
    /// moves, while it waits for a destination, or the first space Purple swaps.
    pub fn source(&self) -> Option<SpaceId> {
        self.source
    }

    /// The top token of every space. Covered tokens are left out, as scoring ignores them.
    fn top_tokens(&self) -> TopTokens {
        array::from_fn(|space| self.board[space].top().map(TokenId::kind))
    }
}

/// The `copy`-th solid of `color`. The data files give every color at least two.
fn first_solid(color: Color, copy: usize) -> TokenId {
    TokenId::solid(color, copy).expect("every color has at least 2 solid tokens")
}

/// Pull a uniformly random token out of the bag.
fn pull(rng: &mut ChaCha8Rng, bag: &mut Vec<TokenId>) -> TokenId {
    let pick = index_below(rng, bag.len());
    bag.remove(pick)
}
