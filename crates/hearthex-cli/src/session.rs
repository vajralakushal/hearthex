//! A game between the person at the keyboard and a bot.
//!
//! The session reads and writes through `BufRead` and `Write`, so a test can type for the player.
//! For display it uses only `observation(HUMAN)` and `legal_actions()`. The bot gets
//! `observation(BOT)` and the legal actions through the [`Bot`] trait, as in law L18.

use crate::args::Options;
use crate::menu::{parse, Choice, Menu};
use crate::narrate::narrate;
use crate::screen::{help_text, render_game_over, render_step, Shown};
use crate::style::Style;
use hearthex_core::{Action, Bot, GameState, Player, RandomBot};
use std::io::{self, BufRead, Write};

/// The person playing is always Player One.
pub const HUMAN: Player = Player::One;
/// The bot is always Player Two.
pub const BOT: Player = Player::Two;

/// Where a game stands after a step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Running,
    GameOver,
    /// The player quit and confirmed.
    Quit,
    /// The input ran out while a question was open.
    EndOfInput,
}

pub struct Session {
    state: GameState,
    bot: RandomBot,
    options: Options,
    /// Who acted last, to print a heading when the turn passes.
    last_mover: Option<Player>,
    /// What the screen last showed, so unchanged parts are left out.
    shown: Shown,
}

/// How a question to the player ended.
enum Answer {
    Action(Action),
    Quit,
    EndOfInput,
}

impl Session {
    /// A new game from `options.seed`.
    pub fn new(options: Options) -> Session {
        Session::with_state(GameState::new(options.seed), options)
    }

    /// A session over a game already in progress, for tests and hand-built positions.
    pub fn with_state(state: GameState, options: Options) -> Session {
        Session {
            state,
            bot: RandomBot::new(options.bot_seed),
            options,
            last_mover: None,
            shown: Shown::default(),
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// The opening lines: who plays whom, who goes first, the seed.
    pub fn intro(&self, out: &mut impl Write) -> io::Result<()> {
        let style = Style::new(self.options.color);
        let first = if self.state.first_player() == HUMAN {
            "You go first."
        } else {
            "Bot goes first."
        };
        writeln!(out, "{}", style.bold("HEARTHEX: you against a random bot."))?;
        writeln!(out, "Seed: {}. {first}", self.options.seed)?;
        writeln!(
            out,
            "Replay this game: {}. Type ? at any question for help.",
            self.options.replay_command()
        )?;
        writeln!(
            out,
            "Points read 6(7): 6 on scored cards, 7 if the game ended now with your unspent coins."
        )
    }

    /// Do one action: the bot's, a forced move of the player's, or the one the player chooses.
    /// Prints what happened. A decision for the player prints the screen and asks until the
    /// answer is valid, so a bad line costs nothing.
    pub fn step(&mut self, input: &mut impl BufRead, out: &mut impl Write) -> io::Result<Status> {
        let mover = self.state.to_move();
        let legal = self.state.legal_actions();
        if legal.is_empty() {
            self.game_over(out)?;
            return Ok(Status::GameOver);
        }
        self.heading(mover, out)?;

        let before = self.state.observation(HUMAN);
        let mut forced = false;
        let action = if mover == BOT {
            let own_view = self.state.observation(BOT);
            self.bot.choose(&own_view, &legal)
        } else if let [only] = legal.as_slice() {
            forced = true;
            *only
        } else {
            match self.ask(&before, &legal, input, out)? {
                Answer::Action(action) => action,
                Answer::Quit => return Ok(Status::Quit),
                Answer::EndOfInput => return Ok(Status::EndOfInput),
            }
        };

        self.state
            .apply(action)
            .unwrap_or_else(|_| panic!("{action:?} was offered as legal but refused"));
        let after = self.state.observation(HUMAN);
        if let Some(line) = narrate(mover, action, &before, &after) {
            if forced {
                let line = line.trim_end_matches('.');
                writeln!(out, "  {line} (only move).")?;
            } else {
                writeln!(out, "  {line}")?;
            }
        }
        if self.state.is_terminal() {
            self.game_over(out)?;
            return Ok(Status::GameOver);
        }
        Ok(Status::Running)
    }

    /// `=== Your turn ===` when the turn passes to someone new. A human turn also resets what the
    /// screen remembers, so the next screen is whole.
    fn heading(&mut self, mover: Player, out: &mut impl Write) -> io::Result<()> {
        if self.last_mover == Some(mover) {
            return Ok(());
        }
        self.last_mover = Some(mover);
        if mover == HUMAN {
            // Every human turn starts with the whole screen.
            self.shown.reprint_all();
        }
        let last_chance = self.state.phase() == hearthex_core::Phase::LastChance;
        let text = match (mover == HUMAN, last_chance) {
            (true, false) => "=== Your turn ===",
            (true, true) => "=== Your last chance ===",
            (false, false) => "=== Bot's turn ===",
            (false, true) => "=== Bot's last chance ===",
        };
        writeln!(out, "\n{}", Style::new(self.options.color).bold(text))
    }

    /// Show the decision screen and read until the player gives a usable answer.
    fn ask(
        &mut self,
        obs: &hearthex_core::Observation,
        legal: &[Action],
        input: &mut impl BufRead,
        out: &mut impl Write,
    ) -> io::Result<Answer> {
        let menu = Menu::new(obs, legal);
        let color = self.options.color;
        write!(out, "{}", render_step(obs, legal, color, &mut self.shown))?;
        loop {
            let Some(line) = self.read_line("> ", input, out)? else {
                return self.end_of_input(out);
            };
            match parse(&line, &menu) {
                Ok(Choice::Action(action)) => return Ok(Answer::Action(action)),
                Ok(Choice::Help) => writeln!(out, "{}", help_text())?,
                Ok(Choice::Board) => {
                    self.shown.reprint_all();
                    write!(out, "{}", render_step(obs, legal, color, &mut self.shown))?;
                }
                Ok(Choice::Quit) => {
                    let Some(answer) = self.read_line("Quit the game? (y/N) ", input, out)? else {
                        return self.end_of_input(out);
                    };
                    if matches!(answer.trim().to_lowercase().as_str(), "y" | "yes") {
                        writeln!(
                            out,
                            "Quit. Replay this game: {}",
                            self.options.replay_command()
                        )?;
                        return Ok(Answer::Quit);
                    }
                }
                Err(message) => writeln!(out, "{message}")?,
            }
        }
    }

    /// Print `prompt`, read one line. `None` when the input has ended.
    fn read_line(
        &self,
        prompt: &str,
        input: &mut impl BufRead,
        out: &mut impl Write,
    ) -> io::Result<Option<String>> {
        write!(out, "{prompt}")?;
        out.flush()?;
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        if self.options.echo {
            writeln!(out, "{}", line.trim_end())?;
        }
        Ok(Some(line))
    }

    fn end_of_input(&self, out: &mut impl Write) -> io::Result<Answer> {
        writeln!(
            out,
            "\nEnd of input, so the game stops here. Replay this game: {}",
            self.options.replay_command()
        )?;
        Ok(Answer::EndOfInput)
    }

    fn game_over(&self, out: &mut impl Write) -> io::Result<()> {
        let outcome = self
            .state
            .outcome()
            .expect("a finished game has an outcome");
        let obs = self.state.observation(HUMAN);
        let replay = self.options.replay_command();
        write!(
            out,
            "{}",
            render_game_over(&obs, outcome, &replay, self.options.color)
        )
    }
}

/// Play a whole game: the intro, then steps until the game ends, the player quits, or the
/// input ends.
pub fn play(
    options: Options,
    input: &mut impl BufRead,
    out: &mut impl Write,
) -> io::Result<Status> {
    let mut session = Session::new(options);
    session.intro(out)?;
    loop {
        let status = session.step(input, out)?;
        if status != Status::Running {
            return Ok(status);
        }
    }
}
