//! A builder for hand-made positions, for tests and tools.
//!
//! ```
//! use hearthex_core::{Color, Phase, Player, Position, SpaceId, TokenKind};
//!
//! let state = Position::new()
//!     .stack(SpaceId::new(9).unwrap(), &[TokenKind::solid(Color::Green)])
//!     .phase(Phase::Score)
//!     .to_move(Player::Two)
//!     .build()
//!     .unwrap();
//! assert_eq!(state.phase(), Phase::Score);
//! ```
//!
//! A position can also start in [`Phase::Place`] with a pulled token in hand, for tests of what
//! happens after placing it:
//!
//! ```
//! use hearthex_core::{Color, Phase, Position, TokenKind};
//!
//! let state = Position::new()
//!     .phase(Phase::Place)
//!     .held(TokenKind::solid(Color::Red))
//!     .build()
//!     .unwrap();
//! assert_eq!(state.held()[0].kind(), TokenKind::solid(Color::Red));
//! ```
//!
//! The builder names tokens by kind and assigns real [`TokenId`]s itself, lowest id first.
//! A position it builds always obeys laws L1 to L4, or `build` returns the reason it cannot.

use super::{GameState, Stack};
use crate::data::components;
use crate::ids::{
    CardId, Color, Player, SpaceId, TokenKind, CARD_COUNT, PLAYER_COUNT, SPACE_COUNT,
    TOKEN_KIND_COUNT,
};
use crate::phase::Phase;
use crate::rng::seeded;
use crate::token::TokenId;
use std::array;
use std::collections::VecDeque;

/// A position being described. Start with [`Position::new`], call the setters you need, then
/// [`Position::build`]. Anything you do not set takes the default below.
///
/// | Part | Default |
/// |---|---|
/// | Board, hands, scored piles | empty |
/// | Deck | every card not in a hand or scored pile, in id order |
/// | Extras | one solid token of each color that has one left |
/// | Bag | every token not on the board or in the extras |
/// | Held token | none |
/// | Coins | all of them, as at setup |
/// | Player to move, phase | Player One, [`Phase::TurnStart`] |
/// | Seed | 0 |
///
/// The player who moves first is always Player One.
#[derive(Debug, Clone)]
pub struct Position {
    stacks: [Vec<TokenKind>; SPACE_COUNT],
    hands: [Vec<CardId>; PLAYER_COUNT],
    scored: [Vec<CardId>; PLAYER_COUNT],
    deck_top: Vec<CardId>,
    bag: Option<Vec<TokenKind>>,
    extras: Option<Vec<TokenKind>>,
    held: Option<TokenKind>,
    coins: [usize; PLAYER_COUNT],
    to_move: Player,
    phase: Phase,
    seed: u64,
}

/// Why a [`Position`] cannot be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PositionError {
    /// More tokens of one kind were asked for than exist.
    TooManyTokens {
        kind: TokenKind,
        wanted: usize,
        available: usize,
    },
    /// A stack above `max_stack_height`.
    StackTooHigh { space: SpaceId, height: usize },
    /// A card was put in two places, or twice in one.
    CardInTwoPlaces(CardId),
    /// The bag and extras were given, but this many tokens are on neither them nor the board.
    TokensLeftOver(usize),
    /// A player cannot hold more coins than they start with.
    TooManyCoins { player: Player, coins: usize },
    /// Only `TurnStart`, `Place`, `Score` and `LastChance` can be built.
    UnsupportedPhase(Phase),
    /// `Place` was asked for, but no token is in hand to place.
    NoHeldToken,
    /// A token in hand was given, but the phase is not `Place`.
    HeldTokenOutsidePlace,
    /// `TurnStart` was asked for, but the bag or the deck is empty. The end of the game would
    /// already have been triggered, so no new turn could start.
    NewTurnAfterEnd,
}

/// Where every real token ended up.
struct Tokens {
    board: [Stack; SPACE_COUNT],
    bag: Vec<TokenId>,
    extras: Vec<TokenId>,
    held: Vec<TokenId>,
}

impl Default for Position {
    fn default() -> Position {
        Position::new()
    }
}

impl Position {
    pub fn new() -> Position {
        Position {
            stacks: array::from_fn(|_| Vec::new()),
            hands: array::from_fn(|_| Vec::new()),
            scored: array::from_fn(|_| Vec::new()),
            deck_top: Vec::new(),
            bag: None,
            extras: None,
            held: None,
            coins: [components().coins_per_player; PLAYER_COUNT],
            to_move: Player::One,
            phase: Phase::TurnStart,
            seed: 0,
        }
    }

    /// The tokens on `space`, bottom to top. Replaces anything given for that space before.
    pub fn stack(mut self, space: SpaceId, tokens: &[TokenKind]) -> Position {
        self.stacks[space.index()] = tokens.to_vec();
        self
    }

    pub fn hand(mut self, player: Player, cards: &[CardId]) -> Position {
        self.hands[player.index()] = cards.to_vec();
        self
    }

    pub fn scored(mut self, player: Player, cards: &[CardId]) -> Position {
        self.scored[player.index()] = cards.to_vec();
        self
    }

    /// The top of the deck, first card on top. The cards not mentioned anywhere go underneath
    /// in id order.
    pub fn deck(mut self, top: &[CardId]) -> Position {
        self.deck_top = top.to_vec();
        self
    }

    /// The bag, by kind. Every token must then be on the board, in the bag or in the extras.
    pub fn bag(mut self, kinds: &[TokenKind]) -> Position {
        self.bag = Some(kinds.to_vec());
        self
    }

    pub fn extras(mut self, kinds: &[TokenKind]) -> Position {
        self.extras = Some(kinds.to_vec());
        self
    }

    /// Coins the player still holds. The rest count as spent.
    pub fn coins(mut self, player: Player, coins: usize) -> Position {
        self.coins[player.index()] = coins;
        self
    }

    pub fn to_move(mut self, player: Player) -> Position {
        self.to_move = player;
        self
    }

    pub fn phase(mut self, phase: Phase) -> Position {
        self.phase = phase;
        self
    }

    /// The token pulled and waiting to be placed. Needed for `Phase::Place`, and only allowed there.
    pub fn held(mut self, kind: TokenKind) -> Position {
        self.held = Some(kind);
        self
    }

    /// Seeds the random number generator, so the same position and seed pull the same tokens.
    pub fn seed(mut self, seed: u64) -> Position {
        self.seed = seed;
        self
    }

    pub fn build(self) -> Result<GameState, PositionError> {
        let components = components();
        if !matches!(
            self.phase,
            Phase::TurnStart | Phase::Place | Phase::Score | Phase::LastChance
        ) {
            return Err(PositionError::UnsupportedPhase(self.phase));
        }
        match (self.phase, self.held) {
            (Phase::Place, None) => return Err(PositionError::NoHeldToken),
            (Phase::Place, Some(_)) | (_, None) => {}
            (_, Some(_)) => return Err(PositionError::HeldTokenOutsidePlace),
        }
        for player in Player::ALL {
            let coins = self.coins[player.index()];
            if coins > components.coins_per_player {
                return Err(PositionError::TooManyCoins { player, coins });
            }
        }
        for (index, stack) in self.stacks.iter().enumerate() {
            if stack.len() > components.max_stack_height {
                let space = SpaceId::new(index).expect("the stacks array has one entry per space");
                let height = stack.len();
                return Err(PositionError::StackTooHigh { space, height });
            }
        }

        let deck = self.full_deck()?;
        let Tokens {
            board,
            bag,
            extras,
            held,
        } = self.assign_tokens()?;

        let end_triggered = self.phase == Phase::LastChance || bag.is_empty() || deck.is_empty();
        if self.phase == Phase::TurnStart && end_triggered {
            return Err(PositionError::NewTurnAfterEnd);
        }

        Ok(GameState {
            board,
            bag,
            extras,
            held,
            deck,
            hands: self.hands,
            scored: self.scored,
            coins: self.coins,
            coins_spent: self.coins.map(|held| components.coins_per_player - held),
            bottomed: array::from_fn(|_| Vec::new()),
            first_player: Player::One,
            to_move: self.to_move,
            phase: self.phase,
            fired: Vec::new(),
            firing: None,
            source: None,
            navy_moved: None,
            sky_placing: false,
            coin_spent: false,
            bottom_return: None,
            end_triggered,
            rng: seeded(self.seed),
        })
    }

    /// The whole deck: the named top cards, then every other free card in id order.
    fn full_deck(&self) -> Result<Vec<CardId>, PositionError> {
        let mut placed = [false; CARD_COUNT + 1];
        let named = self
            .hands
            .iter()
            .chain(&self.scored)
            .chain([&self.deck_top]);
        for card in named.flatten() {
            if std::mem::replace(&mut placed[card.number()], true) {
                return Err(PositionError::CardInTwoPlaces(*card));
            }
        }
        let underneath = (1..=CARD_COUNT)
            .filter(|&number| !placed[number])
            .filter_map(CardId::new);
        Ok(self.deck_top.iter().copied().chain(underneath).collect())
    }

    /// Gives every requested kind a real token, then fills in the default extras and bag.
    fn assign_tokens(&self) -> Result<Tokens, PositionError> {
        let mut free: [VecDeque<TokenId>; TOKEN_KIND_COUNT] = array::from_fn(|_| VecDeque::new());
        for token in TokenId::all() {
            free[token.kind().index()].push_back(token);
        }

        let mut wanted = [0; TOKEN_KIND_COUNT];
        let requested = self
            .stacks
            .iter()
            .flatten()
            .chain(self.bag.iter().flatten())
            .chain(self.extras.iter().flatten())
            .chain(&self.held);
        for kind in requested {
            wanted[kind.index()] += 1;
        }
        for (index, &wanted) in wanted.iter().enumerate() {
            if wanted > free[index].len() {
                let kind = TokenKind::from_index(index).expect("one entry per kind");
                let available = free[index].len();
                return Err(PositionError::TooManyTokens {
                    kind,
                    wanted,
                    available,
                });
            }
        }

        let mut take = |kind: &TokenKind| {
            free[kind.index()]
                .pop_front()
                .expect("the counts above were checked")
        };
        let mut board: [Stack; SPACE_COUNT] = array::from_fn(|_| Stack::new());
        for (stack, kinds) in board.iter_mut().zip(&self.stacks) {
            for kind in kinds {
                stack.push(take(kind)).expect("the heights were checked");
            }
        }
        let held: Vec<TokenId> = self.held.iter().map(&mut take).collect();
        let bag: Option<Vec<TokenId>> =
            self.bag.as_ref().map(|k| k.iter().map(&mut take).collect());
        let extras: Option<Vec<TokenId>> = self
            .extras
            .as_ref()
            .map(|k| k.iter().map(&mut take).collect());

        let extras = extras.unwrap_or_else(|| {
            Color::ALL
                .map(|color| TokenKind::solid(color).index())
                .into_iter()
                .filter_map(|kind| free[kind].pop_front())
                .collect()
        });
        let bag = match bag {
            Some(bag) => {
                let left: usize = free.iter().map(VecDeque::len).sum();
                if left > 0 {
                    return Err(PositionError::TokensLeftOver(left));
                }
                bag
            }
            None => {
                let mut rest: Vec<TokenId> = free.into_iter().flatten().collect();
                rest.sort();
                rest
            }
        };
        Ok(Tokens {
            board,
            bag,
            extras,
            held,
        })
    }
}
