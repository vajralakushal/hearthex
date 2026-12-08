//! What happens when the player types something odd, asks for help, quits, or the input ends.

use hearthex_cli::{parse, Choice, Menu, Options, Session, Status, HUMAN};
use hearthex_core::{
    board, Action, Axial, CardId, Color, GameState, Phase, Position, SpaceId, TokenKind,
};
use std::io::Cursor;

fn at(q: i32, r: i32) -> SpaceId {
    board().space_at(Axial { q, r }).unwrap()
}

fn solid(color: Color) -> TokenKind {
    TokenKind::solid(color)
}

fn card(number: usize) -> CardId {
    CardId::new(number).unwrap()
}

/// The human holds a Red to place. The stack on (1,0) is full, so it is not on the menu.
fn placing() -> GameState {
    Position::new()
        .phase(Phase::Place)
        .held(solid(Color::Red))
        .stack(at(0, 0), &[solid(Color::Green)])
        .stack(
            at(1, 0),
            &[solid(Color::Navy), solid(Color::Navy), solid(Color::Sky)],
        )
        .build()
        .unwrap()
}

/// Run one step of a session over `state` with `typed` as the input. Returns what it printed.
fn step(state: GameState, typed: &str) -> (Session, Status, String) {
    let mut session = Session::with_state(state, Options::new(7));
    let mut out = Vec::new();
    let status = session
        .step(&mut Cursor::new(typed.as_bytes().to_vec()), &mut out)
        .unwrap();
    (session, status, String::from_utf8(out).unwrap())
}

fn menu_of(state: &GameState) -> Menu {
    Menu::new(&state.observation(HUMAN), &state.legal_actions())
}

#[test]
fn bad_input_gets_a_message_and_another_prompt_and_costs_no_move() {
    let state = placing();
    let cases = [
        ("", "Type a number"),
        ("abc", "don't understand 'abc'"),
        ("99", "no option 99"),
        ("0", "no option 0"),
        ("-3", "no option -3"),
        ("7,7", "7,7 is not a space on the board"),
        ("1,0", "1,0 is not one of your choices"),
        ("0,0,0", "don't understand"),
    ];
    for (typed, message) in cases {
        let input = format!("{typed}\n");
        let (session, status, out) = step(state.clone(), &input);
        assert_eq!(status, Status::EndOfInput, "{typed:?}");
        assert_eq!(session.state(), &state, "{typed:?} changed the game");
        assert!(
            out.contains(message),
            "{typed:?}: expected {message:?} in\n{out}"
        );
        // The prompt appears again after the message, where the input then ended.
        assert_eq!(out.matches("\n> ").count(), 2, "{typed:?}:\n{out}");
    }
}

#[test]
fn a_valid_answer_after_bad_ones_is_taken_once() {
    let state = placing();
    let menu = menu_of(&state);
    let corner = menu
        .entries()
        .iter()
        .position(|e| e.action == Action::Space(at(-2, 0)))
        .unwrap();
    let input = format!("\nabc\n99\n{}\n", corner + 1);
    let (session, status, out) = step(state.clone(), &input);
    assert_eq!(status, Status::Running);
    let mut expected = state;
    expected.apply(Action::Space(at(-2, 0))).unwrap();
    assert_eq!(session.state(), &expected);
    assert_eq!(out.matches("\n> ").count(), 4, "{out}");
}

#[test]
fn a_coordinate_picks_the_same_action_as_its_number() {
    let state = placing();
    let menu = menu_of(&state);
    for (number, entry) in menu.entries().iter().enumerate() {
        let Action::Space(space) = entry.action else {
            continue;
        };
        let Axial { q, r } = board().axial(space);
        let by_coordinate = parse(&format!("{q},{r}"), &menu);
        let by_number = parse(&(number + 1).to_string(), &menu);
        assert_eq!(by_coordinate, by_number);
        assert_eq!(by_number, Ok(Choice::Action(entry.action)));
    }
}

#[test]
fn input_is_case_and_space_tolerant() {
    let state = placing();
    let menu = menu_of(&state);
    let want = Ok(Choice::Action(Action::Space(at(2, -1))));
    for typed in ["2,-1", " 2 , -1 ", "(2,-1)", "2 -1", "\t2,-1\t"] {
        assert_eq!(parse(typed, &menu), want, "{typed:?}");
    }
    for typed in ["?", "help", "HELP", " Help "] {
        assert_eq!(parse(typed, &menu), Ok(Choice::Help));
    }
    for typed in ["q", "Q", "quit", "QUIT"] {
        assert_eq!(parse(typed, &menu), Ok(Choice::Quit));
    }
}

#[test]
fn end_of_input_exits_cleanly_with_a_message_and_the_seed() {
    let state = placing();
    let (session, status, out) = step(state.clone(), "");
    assert_eq!(status, Status::EndOfInput);
    assert_eq!(session.state(), &state);
    assert!(out.contains("End of input"), "{out}");
    assert!(out.contains("--seed 7"), "{out}");
}

#[test]
fn end_of_input_part_way_through_a_line_is_still_clean() {
    let (_, status, out) = step(placing(), "abc");
    assert_eq!(status, Status::EndOfInput);
    assert!(out.contains("End of input"));
}

#[test]
fn help_explains_the_input_and_asks_again() {
    let state = placing();
    let (session, status, out) = step(state.clone(), "?\n");
    assert_eq!(status, Status::EndOfInput);
    assert_eq!(session.state(), &state);
    assert!(out.contains("Type the number"), "{out}");
    assert!(out.contains("Legend"), "{out}");
    assert_eq!(out.matches("\n> ").count(), 2);
}

#[test]
fn quit_asks_first_and_no_goes_back_to_the_question() {
    let state = placing();
    let (session, status, out) = step(state.clone(), "q\nn\n");
    assert_eq!(
        status,
        Status::EndOfInput,
        "the input ended at the next prompt"
    );
    assert_eq!(session.state(), &state);
    assert!(out.contains("Quit the game?"), "{out}");
}

#[test]
fn quit_confirmed_exits_and_prints_the_seed() {
    for answer in ["y", "Y", "yes"] {
        let (session, status, out) = step(placing(), &format!("q\n{answer}\n"));
        assert_eq!(status, Status::Quit);
        assert_eq!(session.state(), &placing());
        assert!(out.contains("--seed 7"), "{out}");
    }
}

#[test]
fn enter_alone_pulls_at_the_start_of_a_turn() {
    // The only default that is always safe: nothing is skipped by pulling.
    let state = Position::new().build().unwrap();
    let menu = menu_of(&state);
    assert_eq!(menu.entries().len(), 2, "Pull and Spend a coin");
    assert_eq!(menu.default_index(), Some(0));
    assert_eq!(menu.entries()[0].action, Action::Pull);
    let (session, status, _) = step(state, "\n");
    assert_eq!(status, Status::Running);
    assert_eq!(session.state().phase(), Phase::Place);
}

#[test]
fn enter_never_skips_a_card_that_scores() {
    // Card 1 (red, red, green) is on the board and in hand.
    let board = |p: Position| {
        p.stack(at(-1, 0), &[solid(Color::Red)])
            .stack(at(0, 0), &[solid(Color::Red)])
            .stack(at(1, 0), &[solid(Color::Green)])
    };
    let scoring = board(Position::new().phase(Phase::Score))
        .hand(hearthex_core::Player::One, &[card(1), card(2)])
        .build()
        .unwrap();
    let menu = menu_of(&scoring);
    assert_eq!(menu.default_index(), None, "Done would skip card 1");
    let (_, status, out) = step(scoring, "\n");
    assert_eq!(status, Status::EndOfInput);
    assert!(out.contains("Type a number"));

    // Nothing in hand matches, so Done skips nothing and Enter may end the turn.
    let nothing = board(Position::new().phase(Phase::Score))
        .hand(hearthex_core::Player::One, &[card(2), card(12)])
        .build()
        .unwrap();
    let menu = menu_of(&nothing);
    let default = menu.default_index().expect("Done is the default here");
    assert_eq!(menu.entries()[default].action, Action::Done);
}

#[test]
fn enter_never_skips_a_fire() {
    // Done would skip the Red's ability.
    let state = Position::new()
        .phase(Phase::Place)
        .held(solid(Color::Red))
        .stack(at(0, 0), &[solid(Color::Green)])
        .build()
        .unwrap();
    let mut state = state;
    state.apply(Action::Space(at(1, 0))).unwrap();
    assert_eq!(state.phase(), Phase::AfterPlace);
    let menu = menu_of(&state);
    assert!(menu
        .entries()
        .iter()
        .any(|e| matches!(e.action, Action::Fire(_))));
    assert_eq!(menu.default_index(), None);
}

#[test]
fn choices_that_need_a_space_never_have_a_default() {
    let state = placing();
    assert_eq!(menu_of(&state).default_index(), None);
}
