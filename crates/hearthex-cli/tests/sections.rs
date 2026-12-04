//! Which parts of the screen are printed again: only those that changed, plus the board whenever
//! the choices are spaces (it carries their numbers). The legend is printed once.

use hearthex_cli::{parse, render, render_step, Choice, Menu, Options, Session, Shown, HUMAN};
use hearthex_core::{
    board, Action, Axial, CardId, Color, GameState, Phase, Player, Position, SpaceId, TokenKind,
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

fn show(state: &GameState, shown: &mut Shown) -> String {
    let obs = state.observation(HUMAN);
    render_step(&obs, &state.legal_actions(), false, shown)
}

fn has_board(text: &str) -> bool {
    text.lines().any(|l| l.contains("-2,2"))
}

fn has_status(text: &str) -> bool {
    text.contains("Points ") && text.contains("Bag ")
}

fn has_cards(text: &str) -> bool {
    text.contains("Your goal cards:") && text.contains("Scored ")
}

fn has_legend(text: &str) -> bool {
    text.contains("Legend:")
}

fn apply(state: &GameState, action: Action) -> GameState {
    let mut next = state.clone();
    next.apply(action).unwrap();
    next
}

/// SCORE with cards 1 (matches) and 2 (does not) in hand.
fn scoring() -> GameState {
    Position::new()
        .phase(Phase::Score)
        .stack(at(-1, 0), &[solid(Color::Red)])
        .stack(at(0, 0), &[solid(Color::Red)])
        .stack(at(1, 0), &[solid(Color::Green)])
        .hand(Player::One, &[card(1), card(2)])
        .build()
        .unwrap()
}

fn placing() -> GameState {
    Position::new()
        .phase(Phase::Place)
        .held(solid(Color::Red))
        .stack(at(0, 0), &[solid(Color::Green)])
        .hand(Player::One, &[card(37), card(11)])
        .build()
        .unwrap()
}

#[test]
fn the_first_screen_is_the_whole_screen() {
    let state = scoring();
    let obs = state.observation(HUMAN);
    let full = render(&obs, &state.legal_actions(), false);
    let first = show(&state, &mut Shown::default());
    assert_eq!(first, full);
    assert!(has_board(&first) && has_status(&first) && has_cards(&first) && has_legend(&first));
}

#[test]
fn an_unchanged_screen_prints_only_the_question_and_the_menu() {
    let state = scoring();
    let mut shown = Shown::default();
    show(&state, &mut shown);
    let again = show(&state, &mut shown);
    assert!(!has_board(&again), "{again}");
    assert!(!has_status(&again), "{again}");
    assert!(!has_cards(&again), "{again}");
    assert!(!has_legend(&again), "{again}");
    assert!(again.contains("Score a goal card"), "{again}");
    assert!(again.contains("Score card #1:"), "{again}");
    assert!(again.contains("Type a number"), "{again}");
    assert!(again.lines().count() <= 10, "{again}");
}

#[test]
fn the_legend_is_printed_once() {
    let state = scoring();
    let mut shown = Shown::default();
    assert!(has_legend(&show(&state, &mut shown)));
    for _ in 0..3 {
        assert!(!has_legend(&show(&state, &mut shown)));
    }
    shown.reprint_all();
    assert!(
        !has_legend(&show(&state, &mut shown)),
        "not even after a reprint"
    );
}

#[test]
fn reprint_all_prints_the_sections_again_without_the_legend() {
    let state = scoring();
    let mut shown = Shown::default();
    show(&state, &mut shown);
    shown.reprint_all();
    let again = show(&state, &mut shown);
    assert!(
        has_board(&again) && has_status(&again) && has_cards(&again),
        "{again}"
    );
    assert!(!has_legend(&again));
}

#[test]
fn a_space_choice_always_prints_the_numbered_board_and_nothing_else_unchanged() {
    let state = placing();
    let mut shown = Shown::default();
    show(&state, &mut shown);
    let again = show(&state, &mut shown);
    assert!(has_board(&again), "{again}");
    assert!(
        again.contains("1:0,-2"),
        "spaces carry their numbers:\n{again}"
    );
    assert!(!has_status(&again), "{again}");
    assert!(!has_cards(&again), "{again}");
    assert!(again.contains("Holding: Red"), "{again}");
}

#[test]
fn only_the_section_that_changed_is_printed_again() {
    // Placing the Red changes the board and nothing else on the screen.
    let before = placing();
    let mut shown = Shown::default();
    show(&before, &mut shown);
    let placed = apply(&before, Action::Space(at(1, 0)));
    assert_eq!(placed.phase(), Phase::AfterPlace);
    let text = show(&placed, &mut shown);
    assert!(has_board(&text), "{text}");
    assert!(!has_status(&text), "{text}");
    assert!(!has_cards(&text), "{text}");
    assert!(text.contains("Fire the Red you placed on 1,0?"), "{text}");
    assert!(!text.contains("Holding:"), "nothing is held now:\n{text}");
    // The numbers are only for space choices.
    assert!(!text.contains("1:"), "{text}");
}

#[test]
fn a_changed_score_and_hand_are_printed_again_without_the_board() {
    let state = scoring();
    let mut shown = Shown::default();
    show(&state, &mut shown);
    let scored = apply(&state, Action::ScoreCard(card(1)));
    let text = show(&scored, &mut shown);
    assert!(!has_board(&text), "{text}");
    assert!(has_status(&text), "the points changed:\n{text}");
    assert!(
        has_cards(&text),
        "the hand and the scored pile changed:\n{text}"
    );
}

#[test]
fn tokens_held_are_named_on_a_screen_that_is_not_about_spaces() {
    // A Sky pulls 3: a choice that is not about spaces, with tokens held.
    let place = Position::new()
        .seed(3)
        .phase(Phase::Place)
        .held(solid(Color::Sky))
        .hand(Player::One, &[card(37), card(11)])
        .build()
        .unwrap();
    let placed = apply(&place, Action::Space(at(0, 0)));
    let mut shown = Shown::default();
    show(&place, &mut shown);
    show(&placed, &mut shown);
    let picking = apply(&placed, Action::Fire(Color::Sky));
    assert_eq!(picking.phase(), Phase::SkyPick);
    let text = show(&picking, &mut shown);
    // The Sky's `*` (fired) is new on the board, so the board is printed again. Nothing else is.
    assert!(has_board(&text), "{text}");
    assert!(text.contains("S*"), "{text}");
    assert!(!has_cards(&text), "{text}");
    assert!(text.contains("Holding: "), "{text}");
    assert!(text.contains("Keep the "), "{text}");
}

#[test]
fn the_board_shows_each_choosable_space_with_its_number_and_the_menu_does_not_list_them() {
    let state = placing();
    let obs = state.observation(HUMAN);
    let legal = state.legal_actions();
    let text = render(&obs, &legal, false);
    let menu = Menu::new(&obs, &legal);
    let spaces = menu
        .entries()
        .iter()
        .filter(|e| matches!(e.action, Action::Space(_)))
        .count();
    assert_eq!(spaces, 19);
    // The coin is the only line in the list, and its number follows the spaces.
    let listed: Vec<&str> = text
        .lines()
        .filter(|l| l.trim_start().split(')').next().is_some_and(is_number) && l.contains(") "))
        .collect();
    assert_eq!(listed.len(), 1, "{text}");
    assert!(
        listed[0].trim_start().starts_with("20) Spend a coin"),
        "{text}"
    );
    for entry in menu.entries() {
        let Action::Space(space) = entry.action else {
            continue;
        };
        let Axial { q, r } = board().axial(space);
        let number = menu
            .entries()
            .iter()
            .position(|e| e.action == entry.action)
            .unwrap()
            + 1;
        assert!(
            text.contains(&format!("{number}:{q},{r}")),
            "{number}:{q},{r} is missing:\n{text}"
        );
        assert_eq!(
            parse(&number.to_string(), &menu),
            Ok(Choice::Action(entry.action))
        );
    }
    assert!(text.contains("Type the number"), "{text}");
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.chars().all(|c| c.is_ascii_digit())
}

#[test]
fn b_asks_for_the_whole_screen_again() {
    let state = placing();
    let menu = Menu::new(&state.observation(HUMAN), &state.legal_actions());
    for typed in ["b", "B", "board", " Board "] {
        assert_eq!(parse(typed, &menu), Ok(Choice::Board), "{typed:?}");
    }
}

#[test]
fn typing_b_in_a_game_reprints_the_screen_but_not_the_legend() {
    let mut session = Session::with_state(scoring(), Options::new(7));
    let mut out = Vec::new();
    session
        .step(&mut Cursor::new(b"b\nb\n".to_vec()), &mut out)
        .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(text.matches("Your goal cards:").count(), 3, "{text}");
    assert_eq!(text.matches("Legend:").count(), 1, "{text}");
    assert_eq!(text.matches("\n> ").count(), 3, "{text}");
}

#[test]
fn help_and_the_hint_mention_the_board_command_and_help_has_the_legend() {
    let mut session = Session::with_state(scoring(), Options::new(7));
    let mut out = Vec::new();
    session
        .step(&mut Cursor::new(b"?\n".to_vec()), &mut out)
        .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.contains("b board"), "{text}");
    assert!(
        text.matches("Legend:").count() == 2,
        "first screen and help:\n{text}"
    );
    assert!(text.contains("b shows the whole screen again"), "{text}");
}

#[test]
fn a_hint_fits_a_hundred_columns_in_every_form() {
    for state in [placing(), scoring()] {
        let obs = state.observation(HUMAN);
        let text = render(&obs, &state.legal_actions(), false);
        assert!(text.lines().all(|l| l.chars().count() <= 100), "{text}");
    }
}
