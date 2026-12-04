//! The command line: `cargo play --seed 7 --bot-seed 3 --no-color`.

use hearthex_cli::{parse_args, Command, Options, USAGE};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_arguments_means_a_random_game_with_colour() {
    assert_eq!(
        parse_args(&[]),
        Ok(Command::Run {
            seed: None,
            bot_seed: None,
            no_color: false
        })
    );
}

#[test]
fn seeds_and_no_color_are_read() {
    assert_eq!(
        parse_args(&args(&["--seed", "7", "--bot-seed", "3", "--no-color"])),
        Ok(Command::Run {
            seed: Some(7),
            bot_seed: Some(3),
            no_color: true
        })
    );
    assert_eq!(
        parse_args(&args(&["--seed=42"])),
        Ok(Command::Run {
            seed: Some(42),
            bot_seed: None,
            no_color: false
        })
    );
}

#[test]
fn help_wins_over_everything() {
    for flag in ["--help", "-h", "help"] {
        assert_eq!(parse_args(&args(&["--seed", "7", flag])), Ok(Command::Help));
    }
}

#[test]
fn mistakes_are_reported_in_one_line() {
    for bad in [
        &["--seed"][..],
        &["--seed", "abc"],
        &["--seed", "-1"],
        &["--bot-seed=x"],
        &["--colour"],
        &["7"],
    ] {
        let error = parse_args(&args(bad)).unwrap_err();
        assert!(!error.contains('\n'), "{bad:?}: {error}");
        assert!(error.contains("--help"), "{bad:?}: {error}");
    }
}

#[test]
fn the_usage_text_names_every_option() {
    for part in [
        "cargo play",
        "--seed",
        "--bot-seed",
        "--no-color",
        "--help",
        "NO_COLOR",
    ] {
        assert!(USAGE.contains(part), "{part}");
    }
}

#[test]
fn the_bot_seed_follows_the_game_seed_unless_given() {
    let a = Options::new(7);
    assert_eq!(a.seed, 7);
    assert_ne!(
        a.bot_seed, a.seed,
        "the bot must not share the game's random stream"
    );
    assert_eq!(Options::new(7), a);
    assert_ne!(Options::new(8).bot_seed, a.bot_seed);
    assert!(a.color);
}
