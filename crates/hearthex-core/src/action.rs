//! The action space: every choice a player can ever make, each with a fixed number.
//!
//! A turn is a sequence of small choices (`RULES.md` §9). One [`Action`] is one choice.
//! What an action means depends on the current [`Phase`](crate::Phase): `Space(s)` is
//! "place here" in `Phase::Place` and "move this token" in `Phase::RedSource`.
//!
//! The numbering is a contract with trained bots. Changing it means retraining, and
//! `tests/action_space.rs` fails if it moves.
//!
//! | Numbers | Action | Count |
//! |---|---|---|
//! | 0–18 | `Space(space)` | 19 |
//! | 19 | `Pull` | 1 |
//! | 20 | `Done` | 1 |
//! | 21 | `SpendCoin` | 1 |
//! | 22–27 | `Fire(color)` | 6 |
//! | 28–39 | `PickToken(kind)` | 12 |
//! | 40–81 | `ScoreCard(card)` | 42 |
//! | 82–123 | `BottomCard(card)` | 42 |

use crate::ids::{
    CardId, Color, SpaceId, TokenKind, CARD_COUNT, COLOR_COUNT, SPACE_COUNT, TOKEN_KIND_COUNT,
};

const SPACE_START: usize = 0;
const PULL: usize = SPACE_START + SPACE_COUNT;
const DONE: usize = PULL + 1;
const SPEND_COIN: usize = DONE + 1;
const FIRE_START: usize = SPEND_COIN + 1;
const PICK_TOKEN_START: usize = FIRE_START + COLOR_COUNT;
const SCORE_CARD_START: usize = PICK_TOKEN_START + TOKEN_KIND_COUNT;
const BOTTOM_CARD_START: usize = SCORE_CARD_START + CARD_COUNT;
const END: usize = BOTTOM_CARD_START + CARD_COUNT;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    /// Choose a board space: where to place, which token to move, where to move it,
    /// which tokens to swap, which token a Green fires.
    Space(SpaceId),
    /// Pull the turn's token from the bag.
    Pull,
    /// Decline or finish the current optional step: don't fire, stop after Navy's
    /// first move, end scoring, end the last chance.
    Done,
    /// Spend a coin (`RULES.md` §4.4).
    SpendCoin,
    /// Fire the current token with this color's ability. A hybrid offers two colors.
    Fire(Color),
    /// After a Sky pulls 3 tokens, choose the kind of token to place.
    PickToken(TokenKind),
    /// Score this goal card from hand. The engine finds where it matches.
    ScoreCard(CardId),
    /// After spending a coin, put this card on the bottom of the deck. Cards chosen
    /// earlier are drawn earlier.
    BottomCard(CardId),
}

/// An [`Action`] without its argument. Used to say which actions a phase can offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActionKind {
    Space,
    Pull,
    Done,
    SpendCoin,
    Fire,
    PickToken,
    ScoreCard,
    BottomCard,
}

impl Action {
    /// The size of the action space. Every action's number is below this.
    pub const COUNT: usize = END;

    /// This action's fixed number, 0 to `COUNT - 1`.
    pub const fn index(self) -> usize {
        match self {
            Action::Space(space) => SPACE_START + space.index(),
            Action::Pull => PULL,
            Action::Done => DONE,
            Action::SpendCoin => SPEND_COIN,
            Action::Fire(color) => FIRE_START + color.index(),
            Action::PickToken(kind) => PICK_TOKEN_START + kind.index(),
            Action::ScoreCard(card) => SCORE_CARD_START + card.number() - 1,
            Action::BottomCard(card) => BOTTOM_CARD_START + card.number() - 1,
        }
    }

    /// The action with this number, or `None` if the number is `COUNT` or more.
    pub fn from_index(index: usize) -> Option<Action> {
        match index {
            SPACE_START..PULL => SpaceId::new(index - SPACE_START).map(Action::Space),
            PULL => Some(Action::Pull),
            DONE => Some(Action::Done),
            SPEND_COIN => Some(Action::SpendCoin),
            FIRE_START..PICK_TOKEN_START => Color::from_index(index - FIRE_START).map(Action::Fire),
            PICK_TOKEN_START..SCORE_CARD_START => {
                TokenKind::from_index(index - PICK_TOKEN_START).map(Action::PickToken)
            }
            SCORE_CARD_START..BOTTOM_CARD_START => {
                CardId::new(index - SCORE_CARD_START + 1).map(Action::ScoreCard)
            }
            BOTTOM_CARD_START..END => {
                CardId::new(index - BOTTOM_CARD_START + 1).map(Action::BottomCard)
            }
            _ => None,
        }
    }

    pub const fn kind(self) -> ActionKind {
        match self {
            Action::Space(_) => ActionKind::Space,
            Action::Pull => ActionKind::Pull,
            Action::Done => ActionKind::Done,
            Action::SpendCoin => ActionKind::SpendCoin,
            Action::Fire(_) => ActionKind::Fire,
            Action::PickToken(_) => ActionKind::PickToken,
            Action::ScoreCard(_) => ActionKind::ScoreCard,
            Action::BottomCard(_) => ActionKind::BottomCard,
        }
    }
}
