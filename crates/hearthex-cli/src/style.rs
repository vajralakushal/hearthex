//! ANSI colour, written by hand. With colour off every function returns its text unchanged, so
//! the plain text carries all the information and the colour only helps the eye.

use hearthex_core::Color;

#[derive(Debug, Clone, Copy)]
pub struct Style {
    on: bool,
}

const BOLD: &str = "1";
const DIM: &str = "2";

impl Style {
    pub fn new(on: bool) -> Style {
        Style { on }
    }

    fn wrap(self, text: &str, codes: &[&str]) -> String {
        if self.on && !text.is_empty() {
            format!("\x1b[{}m{text}\x1b[0m", codes.join(";"))
        } else {
            text.to_string()
        }
    }

    pub fn bold(self, text: &str) -> String {
        self.wrap(text, &[BOLD])
    }

    pub fn dim(self, text: &str) -> String {
        self.wrap(text, &[DIM])
    }

    /// `text` in the token color. The top token of a stack is bold, a covered one is dim.
    pub fn token(self, text: &str, color: Color, top: bool) -> String {
        let code = match color {
            Color::Yellow => "33",
            Color::Sky => "96",
            Color::Red => "31",
            Color::Navy => "94",
            Color::Purple => "35",
            Color::Green => "32",
        };
        self.wrap(text, &[if top { BOLD } else { DIM }, code])
    }

    /// A line to catch the eye: a card that matches, the end of the game.
    pub fn alert(self, text: &str) -> String {
        self.wrap(text, &[BOLD, "92"])
    }
}
