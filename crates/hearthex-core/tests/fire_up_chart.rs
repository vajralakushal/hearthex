//! The Fire Up Chart (`RULES.md` §3 step 6, R-07).
//!
//! `fire_up_cmp(a, b)` is `Greater` when `a` goes first, `Less` when `b` does, and `Equal` for a tie.

use hearthex_core::{fire_up_cmp, Color, TokenKind, TOKEN_KIND_COUNT};
use std::cmp::Ordering;

fn solid(color: Color) -> TokenKind {
    TokenKind::solid(color)
}

/// The hybrids in `data/components.toml` order: yellow/red, yellow/sky, red/green, navy/purple,
/// sky/navy, purple/green.
fn hybrid(position: usize) -> TokenKind {
    TokenKind::hybrid(position).unwrap()
}
const YELLOW_RED: usize = 0;
const YELLOW_SKY: usize = 1;
const RED_GREEN: usize = 2;
const NAVY_PURPLE: usize = 3;
const SKY_NAVY: usize = 4;
const PURPLE_GREEN: usize = 5;

#[test]
fn solids_follow_the_chart_yellow_sky_red_navy_purple_green() {
    let chart = [
        Color::Yellow,
        Color::Sky,
        Color::Red,
        Color::Navy,
        Color::Purple,
        Color::Green,
    ];
    for (i, &higher) in chart.iter().enumerate() {
        for &lower in &chart[i + 1..] {
            assert_eq!(fire_up_cmp(solid(higher), solid(lower)), Ordering::Greater);
            assert_eq!(fire_up_cmp(solid(lower), solid(higher)), Ordering::Less);
        }
    }
}

#[test]
fn a_hybrid_counts_as_its_higher_color() {
    // Yellow/red counts as yellow: it beats a sky and loses to nothing but a better yellow.
    assert_eq!(
        fire_up_cmp(hybrid(YELLOW_RED), solid(Color::Sky)),
        Ordering::Greater
    );
    // Red/green counts as red: it beats navy and loses to sky.
    assert_eq!(
        fire_up_cmp(hybrid(RED_GREEN), solid(Color::Navy)),
        Ordering::Greater
    );
    assert_eq!(
        fire_up_cmp(hybrid(RED_GREEN), solid(Color::Sky)),
        Ordering::Less
    );
    // Purple/green counts as purple, the higher of its two: it loses to navy and beats green.
    assert_eq!(
        fire_up_cmp(hybrid(PURPLE_GREEN), solid(Color::Navy)),
        Ordering::Less
    );
    assert_eq!(
        fire_up_cmp(hybrid(PURPLE_GREEN), solid(Color::Green)),
        Ordering::Greater
    );
    // A hybrid's lower color never lifts it: sky/navy counts as sky, so yellow/red beats it.
    assert_eq!(
        fire_up_cmp(hybrid(YELLOW_RED), hybrid(SKY_NAVY)),
        Ordering::Greater
    );
}

#[test]
fn the_same_color_hybrid_beats_solid() {
    assert_eq!(
        fire_up_cmp(hybrid(YELLOW_RED), solid(Color::Yellow)),
        Ordering::Greater
    );
    assert_eq!(
        fire_up_cmp(solid(Color::Yellow), hybrid(YELLOW_SKY)),
        Ordering::Less
    );
    assert_eq!(
        fire_up_cmp(hybrid(SKY_NAVY), solid(Color::Sky)),
        Ordering::Greater
    );
    assert_eq!(
        fire_up_cmp(hybrid(NAVY_PURPLE), solid(Color::Navy)),
        Ordering::Greater
    );
}

#[test]
fn two_hybrids_with_the_same_higher_color_compare_the_other_color() {
    // Both count as yellow. Sky is higher than red, so yellow/sky wins.
    assert_eq!(
        fire_up_cmp(hybrid(YELLOW_SKY), hybrid(YELLOW_RED)),
        Ordering::Greater
    );
    assert_eq!(
        fire_up_cmp(hybrid(YELLOW_RED), hybrid(YELLOW_SKY)),
        Ordering::Less
    );
}

#[test]
fn two_solids_of_one_color_tie() {
    for color in Color::ALL {
        assert_eq!(fire_up_cmp(solid(color), solid(color)), Ordering::Equal);
    }
}

#[test]
fn two_different_kinds_never_tie_and_swapping_the_tokens_reverses_the_result() {
    let kinds: Vec<TokenKind> = (0..TOKEN_KIND_COUNT)
        .map(|i| TokenKind::from_index(i).unwrap())
        .collect();
    for &a in &kinds {
        for &b in kinds.iter().filter(|&&b| b != a) {
            assert_ne!(fire_up_cmp(a, b), Ordering::Equal, "{a:?} against {b:?}");
            assert_eq!(fire_up_cmp(a, b), fire_up_cmp(b, a).reverse());
        }
    }
}

#[test]
fn the_chart_is_a_consistent_order() {
    let kinds: Vec<TokenKind> = (0..TOKEN_KIND_COUNT)
        .map(|i| TokenKind::from_index(i).unwrap())
        .collect();
    for &a in &kinds {
        for &b in &kinds {
            for &c in &kinds {
                if fire_up_cmp(a, b) == Ordering::Greater && fire_up_cmp(b, c) == Ordering::Greater
                {
                    assert_eq!(fire_up_cmp(a, c), Ordering::Greater, "{a:?} {b:?} {c:?}");
                }
            }
        }
    }
}
