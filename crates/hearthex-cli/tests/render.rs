//! What the decision screen shows, for positions built by hand.

use hearthex_cli::render;
use hearthex_core::{
    board, find_match, Action, Axial, CardId, Color, GameState, Observation, Phase, Player,
    Position, SpaceId, TokenKind, SPACE_COUNT,
};

fn at(q: i32, r: i32) -> SpaceId {
    board().space_at(Axial { q, r }).unwrap()
}

fn solid(color: Color) -> TokenKind {
    TokenKind::solid(color)
}

fn card(number: usize) -> CardId {
    CardId::new(number).unwrap()
}

fn label(space: SpaceId) -> String {
    let Axial { q, r } = board().axial(space);
    format!("{q},{r}")
}

fn screen(state: &GameState) -> String {
    let obs = state.observation(Player::One);
    render(&obs, &state.legal_actions(), false)
}

/// Where a space's label sits on the screen: its line and its centre column.
fn locate(screen: &str, space: SpaceId) -> (usize, usize) {
    let want = label(space);
    for (row, line) in screen.lines().enumerate() {
        let mut column = 0;
        for word in line.split(' ') {
            let bare = bare_label(word);
            // A coordinate line holds only labels, so a stack line cannot match.
            if bare == want && line.trim().split(' ').all(looks_like_label) {
                return (row, column + word.len() / 2);
            }
            column += word.len() + 1;
        }
    }
    panic!("no label {want} on the screen:\n{screen}");
}

/// A label as written on the board: `q,r`, or `n:q,r` when the space can be chosen as option n.
fn bare_label(word: &str) -> &str {
    word.split_once(':')
        .map_or(word, |(_, coordinates)| coordinates)
}

fn looks_like_label(word: &str) -> bool {
    let bare = bare_label(word);
    bare.is_empty()
        || (bare.contains(',')
            && bare
                .chars()
                .all(|c| c.is_ascii_digit() || c == ',' || c == '-'))
}

/// The text of the stack under a label, trimmed.
fn stack_text(screen: &str, space: SpaceId) -> String {
    let (row, centre) = locate(screen, space);
    let line = screen.lines().nth(row + 1).unwrap();
    let from = centre.saturating_sub(8);
    let to = (centre + 8).min(line.len());
    line.get(from..to).unwrap_or("").trim().to_string()
}

/// A position in the SCORE phase where cards 1 and 32 match and card 2 does not.
fn scoring_position() -> GameState {
    Position::new()
        .phase(Phase::Score)
        // Card 1: red, red, green along r = 0.
        .stack(at(-1, 0), &[solid(Color::Red)])
        .stack(at(0, 0), &[solid(Color::Red)])
        .stack(at(1, 0), &[solid(Color::Green)])
        // Card 32: red, red, red down q = 0.
        .stack(at(0, -1), &[solid(Color::Red)])
        .stack(at(0, 1), &[solid(Color::Red)])
        // A stack of three, covered tokens lowercase, a hybrid on top (Yellow/Red is hybrid 0).
        .stack(
            at(2, 0),
            &[
                solid(Color::Navy),
                solid(Color::Sky),
                TokenKind::hybrid(0).unwrap(),
            ],
        )
        .hand(Player::One, &[card(1), card(32), card(2)])
        .scored(Player::One, &[card(3), card(33)])
        .scored(Player::Two, &[card(4)])
        .coins(Player::Two, 1)
        .build()
        .unwrap()
}

#[test]
fn each_stack_is_on_its_coordinate_with_the_right_letters() {
    let state = scoring_position();
    let text = screen(&state);
    assert_eq!(stack_text(&text, at(0, 0)), "R");
    assert_eq!(stack_text(&text, at(-1, 0)), "R");
    assert_eq!(stack_text(&text, at(1, 0)), "G");
    assert_eq!(
        stack_text(&text, at(2, 0)),
        "n s Y/R",
        "bottom to top; covered lowercase"
    );
    assert_eq!(stack_text(&text, at(-2, 2)), ".", "an empty space");
}

#[test]
fn the_layout_matches_the_board_diagram() {
    // docs/board.svg: rows of 3, 4, 5, 4, 3 from the top, each row shifted half a cell, so a
    // space sits halfway between the two above it.
    let text = screen(&scoring_position());
    let (row_top, col_top) = locate(&text, at(0, -2));
    let (row_mid, col_mid) = locate(&text, at(-2, 0));
    let (row_bottom, _) = locate(&text, at(-2, 2));
    assert!(row_top < row_mid && row_mid < row_bottom);
    assert!(
        col_top > col_mid,
        "the top row is indented from the middle row"
    );
    assert_eq!(locate(&text, at(1, -2)).0, row_top);
    let (_, a) = locate(&text, at(0, -1));
    let (_, b) = locate(&text, at(1, -1));
    let (_, centre) = locate(&text, at(0, 0));
    assert!(
        (centre as i64 - (a + b) as i64 / 2).abs() <= 1,
        "(0,0) is between (0,-1) and (1,-1)"
    );
    let step = locate(&text, at(1, 0)).1 as i64 - centre as i64;
    assert_eq!(
        locate(&text, at(2, 0)).1 as i64 - locate(&text, at(1, 0)).1 as i64,
        step
    );
    assert!(
        step > 8,
        "cells are wide enough for a stack of three hybrids"
    );
    for index in 0..SPACE_COUNT {
        locate(&text, SpaceId::new(index).unwrap());
    }
}

#[test]
fn scores_show_card_points_and_the_total_with_coins() {
    let text = screen(&scoring_position());
    // Player One: cards 3 and 33 are 2 + 3 = 5 points, with 3 coins 8.
    assert!(text.contains("You 5(8)"), "{text}");
    // Player Two: card 4 is 2 points, with 1 coin 3.
    assert!(text.contains("Bot 2(3)"), "{text}");
}

#[test]
fn the_matches_now_mark_is_on_exactly_the_cards_that_match() {
    let state = scoring_position();
    let obs = state.observation(Player::One);
    let tops: Vec<Option<TokenKind>> = obs
        .board
        .iter()
        .map(|stack| stack.last().map(|t| t.kind))
        .collect();
    let tops: [Option<TokenKind>; SPACE_COUNT] = tops.try_into().unwrap();
    let text = screen(&state);
    let mut marked = 0;
    for &id in &obs.hand {
        let line = text
            .lines()
            .find(|l| l.contains(&format!("#{} ", id.number())) && l.contains("pts"))
            .unwrap_or_else(|| panic!("card #{} is not listed:\n{text}", id.number()));
        let matches = find_match(id, &tops).is_some();
        assert_eq!(
            line.contains("MATCHES NOW"),
            matches,
            "card #{}: {line}",
            id.number()
        );
        marked += usize::from(matches);
    }
    assert_eq!(marked, 2, "cards 1 and 32 match, card 2 does not");
}

#[test]
fn goal_cards_are_written_in_plain_words_with_points() {
    let text = screen(&scoring_position());
    assert!(
        text.contains("#1  2 pts  Red Red Green in a line"),
        "{text}"
    );
    assert!(text.contains("#32  3 pts  3 Red in a line"), "{text}");
    assert!(
        text.contains("#2  2 pts  Yellow Yellow Navy in a line"),
        "{text}"
    );
    let triangle = Position::new()
        .hand(Player::One, &[card(37)])
        .build()
        .unwrap();
    assert!(screen(&triangle).contains("#37  3 pts  3 Yellow in a triangle"));
}

#[test]
fn both_scored_piles_are_listed() {
    let text = screen(&scoring_position());
    let line: String = text.lines().filter(|l| l.starts_with("Scored")).collect();
    for part in ["#3", "#33", "#4"] {
        assert!(line.contains(part), "{line}");
    }
}

#[test]
fn the_screen_has_a_status_prompt_menu_and_legend() {
    let text = screen(&scoring_position());
    for part in [
        "Coins",
        "Hand",
        "Deck",
        "Bag",
        "Game end: not triggered",
        "Legend",
        "Score a goal card",
        "Score card #1:",
        "Done scoring",
        "Spend a coin",
    ] {
        assert!(text.contains(part), "missing {part:?}:\n{text}");
    }
    assert!(
        text.lines().count() <= 36,
        "{} lines:\n{text}",
        text.lines().count()
    );
    assert!(text.lines().all(|l| l.chars().count() <= 100), "{text}");
}

#[test]
fn spaces_you_can_choose_carry_their_menu_number() {
    let state = Position::new()
        .phase(Phase::Place)
        .held(solid(Color::Red))
        .stack(
            at(1, 0),
            &[solid(Color::Navy), solid(Color::Navy), solid(Color::Sky)],
        )
        .build()
        .unwrap();
    let text = screen(&state);
    assert!(
        text.contains("10:0,0"),
        "(0,0) is the 10th choice in reading order:\n{text}"
    );
    assert!(!text.contains(":1,0 "), "a full stack is not offered");
    assert!(
        text.contains(" 1,0 "),
        "but it is still on the board:\n{text}"
    );
}

#[test]
fn a_token_that_fired_this_turn_is_marked() {
    let mut state = Position::new()
        .phase(Phase::Place)
        .held(solid(Color::Red))
        .stack(at(0, 0), &[solid(Color::Green)])
        .build()
        .unwrap();
    state.apply(Action::Space(at(1, 0))).unwrap();
    state.apply(Action::Fire(Color::Red)).unwrap();
    assert_eq!(state.phase(), Phase::RedSource);
    let text = screen(&state);
    assert_eq!(stack_text(&text, at(1, 0)), "R*", "{text}");
    assert_eq!(stack_text(&text, at(0, 0)), "G");
}

#[test]
fn the_end_of_the_game_being_triggered_is_said() {
    let state = Position::new().phase(Phase::LastChance).build().unwrap();
    let text = screen(&state);
    assert!(text.contains("Game end: TRIGGERED"), "{text}");
}

#[test]
fn render_is_a_pure_function_of_the_observation() {
    let state = scoring_position();
    let obs: Observation = state.observation(Player::One);
    let legal = state.legal_actions();
    assert_eq!(render(&obs, &legal, false), render(&obs, &legal, false));
}
