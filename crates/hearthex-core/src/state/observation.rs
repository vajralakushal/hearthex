//! What one player can see of a game: exactly the "Visible to" column of `RULES.md` §8 (R-10).
//!
//! An [`Observation`] is a plain snapshot. It owns all its data and holds nothing of the
//! [`GameState`] it came from, so a bot that is given one cannot reach the hidden parts: the
//! opponent's hand, the order of the deck, the order of the bag, and the random number generator.
//! Its fields are public because it is only a bundle of facts with nothing to protect.

use super::GameState;
use crate::ids::{
    CardId, Player, SpaceId, TokenKind, CARD_COUNT, PLAYER_COUNT, SPACE_COUNT, TOKEN_KIND_COUNT,
};
use crate::phase::Phase;
use crate::token::TokenId;
use std::array;

/// A token on the board as the players see it. Which of the 42 physical tokens it is does not
/// matter to a player, so only its kind is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeenToken {
    pub kind: TokenKind,
    /// It has fired in the turn in progress (R-14), so a Green cannot fire it again.
    pub fired_this_turn: bool,
}

/// The tokens pulled and waiting to be placed (or, for a Sky, to be picked from).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeldTokens {
    /// Tokens the viewer can see, sorted by kind. Empty when nothing is in hand.
    Seen(Vec<TokenKind>),
    /// A Sky's pulled tokens, shown to the opponent of the firing player as a count only
    /// (`RULES.md` §8).
    Hidden(usize),
}

/// Everything `viewer` may know about the game (`RULES.md` §8), and nothing else.
///
/// Arrays indexed by player use [`Player::index`]. Arrays indexed by kind use
/// [`TokenKind::index`], and the board is indexed by [`SpaceId::index`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub viewer: Player,
    pub to_move: Player,
    pub first_player: Player,
    pub phase: Phase,
    pub end_triggered: bool,
    /// The player to move has spent a coin in this turn (R-11).
    pub coin_spent_this_turn: bool,
    /// While cards are being put on the bottom (`Phase::Bottom`), the phase the coin interrupted.
    pub bottom_return: Option<Phase>,
    /// The token in hand is the one a Sky kept. Placing it goes straight to scoring (R-16).
    pub placing_kept_sky_token: bool,
    /// Every stack in full, bottom to top.
    pub board: [Vec<SeenToken>; SPACE_COUNT],
    /// The space of the token whose ability is on offer or in use.
    pub firing_space: Option<SpaceId>,
    /// The space chosen first by an ability that takes two choices: a Red's or a Navy's token
    /// waiting for a destination, or Purple's first space.
    pub source: Option<SpaceId>,
    /// The space where a Navy's first-moved token now sits. The second move may not take it
    /// again (R-17).
    pub navy_moved: Option<SpaceId>,
    /// The 6 tokens set aside at setup, counted by kind.
    pub extras: [usize; TOKEN_KIND_COUNT],
    /// The bag, counted by kind and never in order. While the other player's Sky is to pick, its
    /// pulled tokens are still counted here, so the counts say nothing about them.
    pub bag: [usize; TOKEN_KIND_COUNT],
    pub held: HeldTokens,
    pub coins: [usize; PLAYER_COUNT],
    pub coins_spent: [usize; PLAYER_COUNT],
    pub hand_sizes: [usize; PLAYER_COUNT],
    pub deck_size: usize,
    /// The viewer's own hand.
    pub hand: Vec<CardId>,
    /// Both scored piles, every card.
    pub scored: [Vec<CardId>; PLAYER_COUNT],
    /// The running score: points on scored cards, coins left out (R-33).
    pub card_points: [usize; PLAYER_COUNT],
    /// Card points plus unspent coins: the final score, and the bracketed number during play
    /// (R-33).
    pub scores: [usize; PLAYER_COUNT],
    /// The cards the viewer has put on the bottom with a coin, in order. A history that is never
    /// pruned, so it does not show who later drew them (`RULES.md` §8).
    pub bottomed: Vec<CardId>,
}

impl Observation {
    /// The score as both players see it written (R-33): card points, then in brackets the total
    /// with unspent coins, such as `"6(7)"`. Both numbers are always written.
    pub fn score_text(&self, player: Player) -> String {
        let index = player.index();
        format!("{}({})", self.card_points[index], self.scores[index])
    }

    /// Goal cards not yet seen: all 42 less the viewer's hand, both scored piles and the cards
    /// the viewer bottomed (`RULES.md` §8), lowest number first.
    pub fn unseen_cards(&self) -> Vec<CardId> {
        let mut seen = [false; CARD_COUNT + 1];
        let known = self.hand.iter().chain(self.scored.iter().flatten());
        for card in known.chain(&self.bottomed) {
            seen[card.number()] = true;
        }
        (1..=CARD_COUNT)
            .filter(|&number| !seen[number])
            .filter_map(CardId::new)
            .collect()
    }
}

/// How many of `tokens` there are of each kind.
fn counts_by_kind<'a>(tokens: impl IntoIterator<Item = &'a TokenId>) -> [usize; TOKEN_KIND_COUNT] {
    let mut counts = [0; TOKEN_KIND_COUNT];
    for token in tokens {
        counts[token.kind().index()] += 1;
    }
    counts
}

impl GameState {
    /// A Sky's pulled tokens are in hand and not yet picked from. A coin spent in the middle of
    /// the pick moves the game to `Phase::Bottom`, but the three are still waiting.
    pub(super) fn sky_pick_pending(&self) -> bool {
        self.phase == Phase::SkyPick
            || (self.phase == Phase::Bottom && self.bottom_return == Some(Phase::SkyPick))
    }

    /// What `viewer` can see (`RULES.md` §8, law L17). Two states that differ only in the
    /// opponent's hand, the deck order, the bag order, or a Sky's pulled tokens that `viewer`
    /// cannot see give equal observations.
    pub fn observation(&self, viewer: Player) -> Observation {
        // Only the player to move sees the tokens their own Sky pulled.
        let held_hidden = self.sky_pick_pending() && viewer != self.to_move;
        let mut bag = counts_by_kind(&self.bag);
        let held = if held_hidden {
            for (count, held) in bag.iter_mut().zip(counts_by_kind(&self.held)) {
                *count += held;
            }
            HeldTokens::Hidden(self.held.len())
        } else {
            let mut kinds: Vec<TokenKind> = self.held.iter().map(|t| t.kind()).collect();
            kinds.sort();
            HeldTokens::Seen(kinds)
        };
        let card_points = self.card_points();
        Observation {
            viewer,
            to_move: self.to_move,
            first_player: self.first_player,
            phase: self.phase,
            end_triggered: self.end_triggered,
            coin_spent_this_turn: self.coin_spent,
            bottom_return: self.bottom_return,
            placing_kept_sky_token: self.sky_placing,
            board: array::from_fn(|space| {
                self.board[space]
                    .tokens()
                    .iter()
                    .map(|token| SeenToken {
                        kind: token.kind(),
                        fired_this_turn: self.fired.contains(token),
                    })
                    .collect()
            }),
            firing_space: self.firing_space(),
            source: self.source,
            navy_moved: self.navy_moved.and_then(|token| self.space_of(token)),
            extras: counts_by_kind(&self.extras),
            bag,
            held,
            coins: self.coins,
            coins_spent: self.coins_spent,
            hand_sizes: array::from_fn(|player| self.hands[player].len()),
            deck_size: self.deck.len(),
            hand: self.hands[viewer.index()].clone(),
            scored: self.scored.clone(),
            card_points,
            scores: self.scores(),
            bottomed: self.bottomed[viewer.index()].clone(),
        }
    }
}
