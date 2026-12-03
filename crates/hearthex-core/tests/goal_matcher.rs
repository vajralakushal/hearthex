use hearthex_core::{
    board, find_match, goal_cards, lines, neighbours, triangles, CardId, Color, GoalCard, Shape,
    SpaceId, TokenKind, TopTokens, SPACE_COUNT,
};
use Color::{Green, Navy, Purple, Red, Sky, Yellow};

fn empty() -> TopTokens {
    [None; SPACE_COUNT]
}

fn solid(color: Color) -> Option<TokenKind> {
    Some(TokenKind::solid(color))
}

/// The hybrids by position in `data/components.toml`.
const YELLOW_RED: usize = 0;
const YELLOW_SKY: usize = 1;

fn hybrid(position: usize) -> Option<TokenKind> {
    Some(TokenKind::hybrid(position).unwrap())
}

/// The card whose colors are exactly `colors` in this shape.
fn card(shape: Shape, colors: [Color; 3]) -> CardId {
    goal_cards()
        .iter()
        .find(|c| c.shape == shape && c.colors == colors)
        .unwrap_or_else(|| panic!("no {shape:?} card {colors:?}"))
        .id
}

fn line_card(a: Color, b: Color, c: Color) -> CardId {
    card(Shape::Line, [a, b, c])
}

fn sorted(mut spaces: [SpaceId; 3]) -> [SpaceId; 3] {
    spaces.sort();
    spaces
}

/// Puts `tokens` on the three `spaces` of an otherwise empty board.
fn board_with(spaces: [SpaceId; 3], tokens: [Option<TokenKind>; 3]) -> TopTokens {
    let mut tops = empty();
    for (space, token) in spaces.into_iter().zip(tokens) {
        tops[space.index()] = token;
    }
    tops
}

fn placements(card: &GoalCard) -> &'static [[SpaceId; 3]] {
    match card.shape {
        Shape::Line => lines(),
        Shape::Triangle => triangles(),
    }
}

#[test]
fn every_card_matches_its_pattern_on_every_placement() {
    let mut checked = 0;
    for card in goal_cards() {
        for &placement in placements(card) {
            let [a, b, c] = card.colors;
            // A line can be laid down in either direction. A triangle has no direction.
            let mut layouts = vec![placement];
            if card.shape == Shape::Line {
                let [x, y, z] = placement;
                layouts.push([z, y, x]);
            }
            for [s0, s1, s2] in layouts {
                let tops = board_with([s0, s1, s2], [solid(a), solid(b), solid(c)]);
                let found = find_match(card.id, &tops).unwrap_or_else(|| {
                    panic!(
                        "{:?} missed {placement:?} laid as {s0:?} {s1:?} {s2:?}",
                        card.id
                    )
                });
                assert_eq!(sorted(found), sorted(placement), "{:?}", card.id);
                if card.shape == Shape::Line && a != c {
                    assert_eq!(
                        found,
                        [s0, s1, s2],
                        "a mixed line is reported in card order"
                    );
                }
                checked += 1;
            }
        }
    }
    // 36 line cards on 27 lines x 2 directions, and 6 triangle cards on 24 triangles.
    assert_eq!(checked, 36 * 54 + 6 * 24);
}

#[test]
fn an_empty_board_matches_no_card() {
    for card in goal_cards() {
        assert_eq!(find_match(card.id, &empty()), None, "{:?}", card.id);
    }
}

#[test]
fn an_empty_space_never_matches() {
    for card in goal_cards() {
        for &placement in placements(card) {
            for hole in 0..3 {
                let mut tops = board_with(
                    placement,
                    [
                        solid(card.colors[0]),
                        solid(card.colors[1]),
                        solid(card.colors[2]),
                    ],
                );
                tops[placement[hole].index()] = None;
                assert_eq!(
                    find_match(card.id, &tops),
                    None,
                    "{:?} with space {hole} of {placement:?} empty",
                    card.id
                );
            }
        }
    }
}

#[test]
fn a_single_color_line_card_does_not_match_a_mixed_line() {
    let yellow_line = line_card(Yellow, Yellow, Yellow);
    let mixed = line_card(Yellow, Yellow, Navy);
    for &[x, y, z] in lines() {
        let tops = board_with([x, y, z], [solid(Yellow), solid(Yellow), solid(Navy)]);
        assert_eq!(find_match(yellow_line, &tops), None);
        assert!(find_match(mixed, &tops).is_some());

        let tops = board_with([x, y, z], [solid(Yellow), solid(Yellow), solid(Yellow)]);
        assert_eq!(find_match(mixed, &tops), None);
        assert!(find_match(yellow_line, &tops).is_some());
    }
}

#[test]
fn a_mixed_line_a_a_b_does_not_match_a_b_a() {
    let card = line_card(Yellow, Yellow, Navy);
    for &[x, y, z] in lines() {
        let aba = board_with([x, y, z], [solid(Yellow), solid(Navy), solid(Yellow)]);
        assert_eq!(find_match(card, &aba), None, "{x:?} {y:?} {z:?}");

        let abb = board_with([x, y, z], [solid(Yellow), solid(Navy), solid(Navy)]);
        assert_eq!(find_match(card, &abb), None);
    }
}

#[test]
fn a_mixed_line_matches_in_either_direction() {
    let card = line_card(Yellow, Yellow, Navy);
    for &[x, y, z] in lines() {
        let forward = board_with([x, y, z], [solid(Yellow), solid(Yellow), solid(Navy)]);
        let backward = board_with([x, y, z], [solid(Navy), solid(Yellow), solid(Yellow)]);
        assert_eq!(find_match(card, &forward), Some([x, y, z]));
        assert_eq!(find_match(card, &backward), Some([z, y, x]));
    }
}

#[test]
fn a_line_card_does_not_match_a_bent_path_of_the_same_colors() {
    // Three spaces in a row of touching hexes that are not straight and not a triangle.
    let card = line_card(Yellow, Yellow, Navy);
    let mut bent = 0;
    for a in 0..SPACE_COUNT {
        for &b in neighbours(SpaceId::new(a).unwrap()) {
            for &c in neighbours(b) {
                let a = SpaceId::new(a).unwrap();
                let straight = lines().iter().any(|&l| sorted(l) == sorted([a, b, c]));
                let triangle = c == a || neighbours(a).contains(&c);
                if straight || triangle {
                    continue;
                }
                let tops = board_with([a, b, c], [solid(Yellow), solid(Yellow), solid(Navy)]);
                assert_eq!(find_match(card, &tops), None, "{a:?} {b:?} {c:?}");
                bent += 1;
            }
        }
    }
    assert!(bent > 0);
}

#[test]
fn a_line_does_not_match_a_triangle_card_and_the_reverse() {
    let line = line_card(Yellow, Yellow, Yellow);
    let triangle = card(Shape::Triangle, [Yellow; 3]);
    for &placement in lines() {
        let tops = board_with(placement, [solid(Yellow); 3]);
        assert!(find_match(line, &tops).is_some());
        assert_eq!(find_match(triangle, &tops), None);
    }
    for &placement in triangles() {
        let tops = board_with(placement, [solid(Yellow); 3]);
        assert!(find_match(triangle, &tops).is_some());
        assert_eq!(find_match(line, &tops), None);
    }
}

#[test]
fn a_hybrid_satisfies_a_card_through_either_of_its_colors() {
    let red_red_green = line_card(Red, Red, Green);
    let yellow_yellow_green = line_card(Yellow, Yellow, Green);
    let yellow_yellow_sky = line_card(Yellow, Yellow, Sky);
    let sky_sky_purple = line_card(Sky, Sky, Purple);
    let [x, y, z] = lines()[0];

    // Two yellow/red hybrids and a green: red, red, green, or yellow, yellow, green.
    let tops = board_with(
        [x, y, z],
        [hybrid(YELLOW_RED), hybrid(YELLOW_RED), solid(Green)],
    );
    assert!(find_match(red_red_green, &tops).is_some());
    assert!(find_match(yellow_yellow_green, &tops).is_some());
    // Neither Sky nor Purple is on a yellow/red hybrid.
    assert_eq!(find_match(yellow_yellow_sky, &tops), None);
    assert_eq!(find_match(sky_sky_purple, &tops), None);

    // The odd end can be a hybrid too: yellow/sky is a Sky for the Yellow, Yellow, Sky card.
    let tops = board_with(
        [x, y, z],
        [solid(Yellow), solid(Yellow), hybrid(YELLOW_SKY)],
    );
    assert!(find_match(yellow_yellow_sky, &tops).is_some());
    assert!(find_match(yellow_yellow_green, &tops).is_none());
}

#[test]
fn a_hybrid_counts_as_one_color_per_space_not_both() {
    // A hybrid fills one space with one of its colors. It cannot also stand in for a Navy.
    let [x, y, z] = lines()[0];
    let tops = board_with([x, y, z], [hybrid(YELLOW_RED), solid(Red), solid(Green)]);
    assert!(find_match(line_card(Red, Red, Green), &tops).is_some());
    let tops = board_with([x, y, z], [hybrid(YELLOW_RED), solid(Navy), solid(Green)]);
    assert_eq!(find_match(line_card(Red, Red, Green), &tops), None);
    assert_eq!(find_match(line_card(Yellow, Yellow, Green), &tops), None);
}

#[test]
fn a_triangle_card_accepts_hybrids() {
    let triangle = card(Shape::Triangle, [Red; 3]);
    let tops = board_with(
        triangles()[0],
        [hybrid(YELLOW_RED), solid(Red), hybrid(YELLOW_RED)],
    );
    assert!(find_match(triangle, &tops).is_some());
    let tops = board_with(
        triangles()[0],
        [hybrid(YELLOW_RED), solid(Red), hybrid(YELLOW_SKY)],
    );
    assert_eq!(find_match(triangle, &tops), None);
}

#[test]
fn the_pattern_may_sit_anywhere_among_other_tokens() {
    // A board full of Green still shows a Yellow, Yellow, Navy line, and has every Green card.
    let [x, y, z] = lines()[10];
    let mut tops = [solid(Green); SPACE_COUNT];
    tops[x.index()] = solid(Yellow);
    tops[y.index()] = solid(Yellow);
    tops[z.index()] = solid(Navy);
    assert!(find_match(line_card(Yellow, Yellow, Navy), &tops).is_some());
    assert!(find_match(line_card(Green, Green, Green), &tops).is_some());
    assert!(find_match(card(Shape::Triangle, [Green; 3]), &tops).is_some());
    assert_eq!(find_match(card(Shape::Triangle, [Navy; 3]), &tops), None);
}

// ---- Cross-check against a deliberately naive matcher ----------------------------------------

/// The six steps to a touching hex, written out again here on purpose.
const STEPS: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];

fn naive_position(index: usize) -> (i32, i32) {
    let a = board().axial(SpaceId::new(index).unwrap());
    (a.q, a.r)
}

fn naive_step(from: usize, to: usize) -> (i32, i32) {
    let (f, t) = (naive_position(from), naive_position(to));
    (t.0 - f.0, t.1 - f.1)
}

fn naive_touch(i: usize, j: usize) -> bool {
    STEPS.contains(&naive_step(i, j))
}

fn naive_has(token: Option<TokenKind>, color: Color) -> bool {
    token.is_some_and(|kind| kind.colors().contains(&color))
}

/// Tries every ordered triple of spaces: the card's `a`, `b`, `c` go on them in that order.
/// A triple is dropped as soon as one of its colors is wrong, which only saves time.
fn naive_match(card: &GoalCard, tops: &TopTokens) -> bool {
    let [a, b, c] = card.colors;
    for i in 0..SPACE_COUNT {
        if !naive_has(tops[i], a) {
            continue;
        }
        for j in 0..SPACE_COUNT {
            if i == j || !naive_has(tops[j], b) {
                continue;
            }
            for (k, &top) in tops.iter().enumerate() {
                if k == i || k == j || !naive_has(top, c) {
                    continue;
                }
                let shape_fits = match card.shape {
                    Shape::Line => naive_touch(i, j) && naive_step(i, j) == naive_step(j, k),
                    Shape::Triangle => naive_touch(i, j) && naive_touch(j, k) && naive_touch(i, k),
                };
                if shape_fits {
                    return true;
                }
            }
        }
    }
    false
}

/// A small deterministic generator (a linear congruential generator), so failures replay.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}

/// A board that is mostly two or three colors, so that matches are common enough to test.
fn random_board(rng: &mut Lcg) -> TopTokens {
    let palette: Vec<Color> = (0..2 + rng.below(2))
        .map(|_| Color::ALL[rng.below(6) as usize])
        .collect();
    let mut tops = empty();
    for top in &mut tops {
        let roll = rng.below(100);
        *top = if roll < 20 {
            None
        } else if roll < 70 {
            solid(palette[rng.below(palette.len() as u64) as usize])
        } else if roll < 85 {
            hybrid(rng.below(6) as usize)
        } else {
            solid(Color::ALL[rng.below(6) as usize])
        };
    }
    tops
}

#[test]
fn the_matcher_agrees_with_a_naive_matcher_on_random_boards() {
    let mut rng = Lcg(2026);
    let (mut matched_mixed, mut matched_single_line, mut matched_triangle) = (0, 0, 0);
    let mut missed = 0;
    for _ in 0..3000 {
        let tops = random_board(&mut rng);
        for card in goal_cards() {
            let expected = naive_match(card, &tops);
            let found = find_match(card.id, &tops);
            assert_eq!(found.is_some(), expected, "{:?} on {tops:?}", card.id);
            match found {
                None => missed += 1,
                Some(spaces) => {
                    // The reported spaces must themselves be a valid placement.
                    let [i, j, k] = spaces.map(SpaceId::index);
                    let [a, b, c] = card.colors;
                    assert!(
                        naive_has(tops[i], a) && naive_has(tops[j], b) && naive_has(tops[k], c)
                    );
                    match card.shape {
                        Shape::Line => {
                            assert!(naive_touch(i, j) && naive_step(i, j) == naive_step(j, k))
                        }
                        Shape::Triangle => {
                            assert!(naive_touch(i, j) && naive_touch(j, k) && naive_touch(i, k))
                        }
                    }
                    match (card.shape, a == c) {
                        (Shape::Line, false) => matched_mixed += 1,
                        (Shape::Line, true) => matched_single_line += 1,
                        (Shape::Triangle, _) => matched_triangle += 1,
                    }
                }
            }
        }
    }
    // The test is only worth something if both answers happen a lot.
    assert!(
        matched_mixed > 500,
        "mixed lines matched {matched_mixed} times"
    );
    assert!(
        matched_single_line > 500,
        "single-color lines matched {matched_single_line} times"
    );
    assert!(
        matched_triangle > 500,
        "triangles matched {matched_triangle} times"
    );
    assert!(missed > 10_000, "only {missed} misses");
}
