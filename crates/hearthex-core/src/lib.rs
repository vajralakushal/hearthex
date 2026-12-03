//! Hearthex rules engine. The rules live in `RULES.md` at the repo root.

mod action;
mod data;
mod geometry;
mod ids;
mod matcher;
mod phase;

pub use action::{Action, ActionKind};
pub use data::{
    board, components, goal_card, goal_cards, Axial, Board, Components, GoalCard, Shape,
};
pub use geometry::{lines, neighbours, triangles};
pub use ids::{
    CardId, Color, SpaceId, TokenKind, CARD_COUNT, COLOR_COUNT, HYBRID_COUNT, SPACE_COUNT,
    TOKEN_KIND_COUNT,
};
pub use matcher::{find_match, TopTokens};
pub use phase::Phase;
