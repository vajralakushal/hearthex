//! Play Hearthex against a bot in the terminal.
//!
//! The pieces are plain functions of an [`hearthex_core::Observation`] so they can be tested
//! without a terminal: [`render`] draws a decision, [`describe`] and [`prompt`] say what is
//! being asked, [`parse`] reads what was typed, [`narrate`] tells what happened, and
//! [`Session`] ties them to a game over any `BufRead` and `Write`.

mod args;
mod board_view;
mod menu;
mod narrate;
mod prompt;
mod screen;
mod session;
mod style;
mod text;

pub use args::{parse_args, Command, Options, USAGE};
pub use menu::{describe, parse, Choice, Menu, MenuEntry};
pub use narrate::narrate;
pub use prompt::prompt;
pub use screen::{render, render_game_over, render_step, Shown};
pub use session::{play, Session, Status, BOT, HUMAN};
