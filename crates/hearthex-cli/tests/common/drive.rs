//! Plays whole games through `Session::step`, typing the way a script says to.
//!
//! Declared with `#[path = "common/drive.rs"] mod drive;` next to `mod lcg;`.

use super::lcg::Lcg;
use hearthex_cli::{Menu, Options, Session, Status, HUMAN};
use hearthex_core::GameState;
use std::io::Cursor;

/// How the scripted player chooses from each menu.
pub enum Script {
    /// Always option 1.
    First,
    /// Always the last option.
    Last,
    /// A pseudo-random option, from this seed.
    Random(u64),
}

/// One call of `Session::step`.
pub struct Step {
    pub before: GameState,
    pub after: GameState,
    /// What this step printed.
    pub text: String,
    /// The menu the human was shown, if this step asked them to choose.
    pub menu: Option<Menu>,
    /// The number typed, if this step asked.
    pub typed: Option<usize>,
}

pub struct Run {
    /// Everything printed, from the intro on.
    pub output: String,
    pub status: Status,
    pub steps: usize,
}

/// No game takes more steps than this. A game that does is stuck.
const STEP_CAP: usize = 5_000;

pub fn drive(seed: u64, script: &Script, color: bool, mut on_step: impl FnMut(&Step)) -> Run {
    let options = Options {
        color,
        ..Options::new(seed)
    };
    let mut session = Session::new(options);
    let mut output = Vec::new();
    session.intro(&mut output).unwrap();
    let mut rng = Lcg(match script {
        Script::Random(s) => *s,
        _ => 0,
    });
    let mut steps = 0;
    loop {
        assert!(steps < STEP_CAP, "seed {seed}: the game never ended");
        steps += 1;
        let before = session.state().clone();
        let legal = before.legal_actions();
        let (menu, typed) = if before.to_move() == HUMAN && legal.len() > 1 {
            let menu = Menu::new(&before.observation(HUMAN), &legal);
            let count = menu.entries().len();
            let pick = match script {
                Script::First => 0,
                Script::Last => count - 1,
                Script::Random(_) => rng.below(count as u64) as usize,
            };
            (Some(menu), Some(pick + 1))
        } else {
            (None, None)
        };
        let line = typed.map(|n| format!("{n}\n")).unwrap_or_default();
        let mut input = Cursor::new(line.into_bytes());
        let mut text = Vec::new();
        let status = session.step(&mut input, &mut text).unwrap();
        let text = String::from_utf8(text).unwrap();
        on_step(&Step {
            before,
            after: session.state().clone(),
            text: text.clone(),
            menu,
            typed,
        });
        output.extend_from_slice(text.as_bytes());
        if status != Status::Running {
            return Run {
                output: String::from_utf8(output).unwrap(),
                status,
                steps,
            };
        }
    }
}
