//! Hearthex rules engine. The rules live in `RULES.md` at the repo root.

mod action;
mod bot;
mod data;
mod fire_up;
mod geometry;
mod ids;
mod matcher;
mod phase;
mod rng;
mod state;
mod token;

pub use action::{Action, ActionKind};
pub use bot::{play_game, Bot, RandomBot};
pub use data::{
    board, components, goal_card, goal_cards, Axial, Board, Components, GoalCard, Shape,
};
pub use fire_up::fire_up_cmp;
pub use geometry::{lines, neighbours, triangles};
pub use ids::{
    CardId, Color, Player, SpaceId, TokenKind, CARD_COUNT, COLOR_COUNT, HYBRID_COUNT, PLAYER_COUNT,
    SPACE_COUNT, TOKEN_KIND_COUNT,
};
pub use matcher::{find_match, TopTokens};
pub use phase::Phase;
pub use state::{
    new_game, GameState, HeldTokens, IllegalAction, Observation, Outcome, Position, PositionError,
    SeenToken, Stack, StackFull,
};
pub use token::{TokenId, TOKEN_COUNT};
