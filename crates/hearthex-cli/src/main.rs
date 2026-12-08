//! `cargo play`: read the command line, wire stdin and stdout to a game, exit.

use hearthex_cli::{parse_args, play, Command, Options, USAGE};
use std::io::{self, IsTerminal};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (seed, bot_seed, no_color) = match parse_args(&args) {
        Ok(Command::Help) => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Ok(Command::Run {
            seed,
            bot_seed,
            no_color,
        }) => (seed, bot_seed, no_color),
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };

    let mut options = Options::new(seed.unwrap_or_else(seed_from_clock));
    if let Some(bot_seed) = bot_seed {
        options.bot_seed = bot_seed;
    }
    let no_color_variable = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
    options.color = !no_color && !no_color_variable && io::stdout().is_terminal();
    options.echo = !io::stdin().is_terminal();

    let stdin = io::stdin();
    let stdout = io::stdout();
    match play(options, &mut stdin.lock(), &mut stdout.lock()) {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("hearthex: {error}");
            ExitCode::FAILURE
        }
    }
}

/// A short seed that is easy to retype: the microseconds of the current second.
/// The clock is read here and never in the engine, which must stay deterministic.
fn seed_from_clock() -> u64 {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    u64::from(since_epoch.subsec_micros())
}
