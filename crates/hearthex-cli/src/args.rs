//! The command line.

/// What `--help` prints.
pub const USAGE: &str = "\
Hearthex: play a game against a random bot in the terminal.

Usage: cargo play [options]

Options:
  --seed N       Replay a game: the same seed deals the same game. Without it a seed is
                 picked for you and printed at the start and the end.
  --bot-seed N   Seed for the bot's choices. By default it follows --seed.
  --no-color     Plain text. Colour is also off when the NO_COLOR variable is set, or when
                 the output is not a terminal.
  --help         Show this text.

In the game, type the number of an option, or ? for help.";

/// What a game is played with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Seeds the game: the deal, the draws and who goes first.
    pub seed: u64,
    /// Seeds the bot's choices.
    pub bot_seed: u64,
    /// Draw with ANSI colour.
    pub color: bool,
    /// Print each typed line back, so a transcript of piped input can be read.
    pub echo: bool,
}

/// Mixed into the game seed to make the bot's seed, so the bot and the game do not draw
/// from the same random stream.
const BOT_SEED_MIX: u64 = 0x9E37_79B9_7F4A_7C15;

impl Options {
    /// A game from `seed`, with colour on and the bot seed that follows from it.
    pub fn new(seed: u64) -> Options {
        Options {
            seed,
            bot_seed: seed ^ BOT_SEED_MIX,
            color: true,
            echo: false,
        }
    }

    /// The command that plays this game again, given the same moves.
    pub fn replay_command(&self) -> String {
        let mut command = format!("cargo play --seed {}", self.seed);
        if self.bot_seed != Options::new(self.seed).bot_seed {
            command.push_str(&format!(" --bot-seed {}", self.bot_seed));
        }
        command
    }
}

/// What the command line asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Help,
    Run {
        seed: Option<u64>,
        bot_seed: Option<u64>,
        no_color: bool,
    },
}

/// Read the arguments after the program name. A mistake comes back as one line that ends by
/// pointing at `--help`.
pub fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut seed = None;
    let mut bot_seed = None;
    let mut no_color = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) => (flag, Some(value.to_string())),
            None => (arg.as_str(), None),
        };
        match flag {
            "--help" | "-h" | "help" => return Ok(Command::Help),
            "--no-color" | "--no-colour" => no_color = true,
            "--seed" | "--bot-seed" => {
                let value = inline.or_else(|| args.next().cloned());
                let number = number_for(flag, value)?;
                if flag == "--seed" {
                    seed = Some(number);
                } else {
                    bot_seed = Some(number);
                }
            }
            _ => return Err(format!("Unknown option '{arg}'. Try --help.")),
        }
    }
    Ok(Command::Run {
        seed,
        bot_seed,
        no_color,
    })
}

fn number_for(flag: &str, value: Option<String>) -> Result<u64, String> {
    let value =
        value.ok_or_else(|| format!("{flag} needs a number, like {flag} 7. Try --help."))?;
    value
        .parse()
        .map_err(|_| format!("{flag} needs a whole number, not '{value}'. Try --help."))
}
