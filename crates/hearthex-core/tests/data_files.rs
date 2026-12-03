use hearthex_core::{
    board, components, goal_card, goal_cards, Axial, CardId, Color, Shape, SpaceId, TokenKind,
    CARD_COUNT, COLOR_COUNT, HYBRID_COUNT, SPACE_COUNT, TOKEN_KIND_COUNT,
};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn data_file(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

#[test]
fn goal_cards_csv_has_42_cards_with_ids_1_to_42() {
    let csv = data_file("goal_cards.csv");
    let ids: BTreeSet<u32> = csv
        .lines()
        .skip(1)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let id = line.split(',').next().unwrap();
            id.parse()
                .unwrap_or_else(|_| panic!("bad id in row: {line}"))
        })
        .collect();
    assert_eq!(ids, (1..=42).collect::<BTreeSet<u32>>());
}

#[test]
fn counts_in_the_code_match_the_data_files() {
    // The parsed data is checked against the constants that size the action space.
    assert_eq!(board().spaces.len(), SPACE_COUNT);
    assert_eq!(board().starting_spaces.len(), COLOR_COUNT);
    assert_eq!(goal_cards().len(), CARD_COUNT);
    assert_eq!(components().hybrids.len(), HYBRID_COUNT);
    assert_eq!(COLOR_COUNT + HYBRID_COUNT, TOKEN_KIND_COUNT);
    assert_eq!(components().fire_up_order, Color::ALL);
}

fn ax(q: i32, r: i32) -> Axial {
    Axial { q, r }
}

#[test]
fn the_board_is_the_19_spaces_of_a_radius_2_hexagon() {
    let expected: BTreeSet<(i32, i32)> = (-2..=2_i32)
        .flat_map(|q| (-2..=2).map(move |r| (q, r)))
        .filter(|(q, r)| (q + r).abs() <= 2)
        .collect();
    assert_eq!(expected.len(), 19);

    let parsed: BTreeSet<(i32, i32)> = board().spaces.iter().map(|a| (a.q, a.r)).collect();
    assert_eq!(parsed, expected);
}

#[test]
fn space_ids_follow_the_order_of_the_spaces_list() {
    let id = |i| SpaceId::new(i).unwrap();
    assert_eq!(board().axial(id(0)), ax(-2, 0));
    assert_eq!(board().axial(id(1)), ax(-2, 1));
    assert_eq!(board().axial(id(9)), ax(0, 0));
    assert_eq!(board().axial(id(18)), ax(2, 0));
    for i in 0..SPACE_COUNT {
        assert_eq!(board().space_at(board().axial(id(i))), Some(id(i)));
    }
    assert_eq!(board().space_at(ax(3, 0)), None);
    assert_eq!(board().space_at(ax(2, 1)), None);
}

#[test]
fn the_center_is_at_the_origin_and_the_starting_spaces_ring_it() {
    assert_eq!(board().axial(board().center), ax(0, 0));

    let ring: BTreeSet<(i32, i32)> = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)].into();
    let starting: BTreeSet<(i32, i32)> = board()
        .starting_spaces
        .iter()
        .map(|&s| board().axial(s))
        .map(|a| (a.q, a.r))
        .collect();
    assert_eq!(starting, ring);
}

#[test]
fn components_match_rules_section_2() {
    let c = components();
    assert_eq!(c.solids_per_color, 6);
    assert_eq!(c.coins_per_player, 3);
    assert_eq!(c.hand_size, 2);
    assert_eq!(c.max_stack_height, 3);
    assert_eq!(c.fire_up_order[0], Color::Yellow);
    assert_eq!(c.fire_up_order[5], Color::Green);
}

#[test]
fn the_six_hybrids_are_the_pairings_in_rules_section_2() {
    use Color::{Green, Navy, Purple, Red, Sky, Yellow};
    let expected = [
        [Yellow, Red],
        [Yellow, Sky],
        [Red, Green],
        [Navy, Purple],
        [Sky, Navy],
        [Purple, Green],
    ];
    assert_eq!(components().hybrids, expected);
    for (position, pair) in expected.iter().enumerate() {
        let kind = TokenKind::hybrid(position).unwrap();
        assert_eq!(kind.colors(), pair);
    }
}

#[test]
fn a_solid_token_has_one_color_and_a_hybrid_has_two() {
    for color in Color::ALL {
        assert_eq!(TokenKind::solid(color).colors(), [color]);
    }
    for index in 0..TOKEN_KIND_COUNT {
        let kind = TokenKind::from_index(index).unwrap();
        let expected = if index < COLOR_COUNT { 1 } else { 2 };
        assert_eq!(kind.colors().len(), expected, "kind {index}");
    }
    assert!(components().hybrids.iter().all(|[a, b]| a != b));
}

#[test]
fn goal_cards_are_indexed_by_their_id() {
    for (i, card) in goal_cards().iter().enumerate() {
        assert_eq!(card.id.number(), i + 1);
        assert_eq!(goal_card(card.id), card);
    }
}

#[test]
fn a_few_goal_cards_match_the_csv_rows() {
    let card = |n| goal_card(CardId::new(n).unwrap());

    let c1 = card(1);
    assert_eq!(c1.shape, Shape::Line);
    assert_eq!(c1.colors, [Color::Red, Color::Red, Color::Green]);
    assert_eq!(c1.points, 2);

    let c30 = card(30);
    assert_eq!(c30.colors, [Color::Yellow, Color::Yellow, Color::Sky]);

    let c36 = card(36);
    assert_eq!(c36.shape, Shape::Line);
    assert_eq!(c36.colors, [Color::Green; 3]);
    assert_eq!(c36.points, 3);

    let c42 = card(42);
    assert_eq!(c42.shape, Shape::Triangle);
    assert_eq!(c42.colors, [Color::Green; 3]);
    assert_eq!(c42.points, 3);
}

#[test]
fn the_42_goal_cards_are_the_mix_in_rules_section_2() {
    let mut mixed_lines = BTreeSet::new();
    let mut single_lines = BTreeSet::new();
    let mut triangles = BTreeSet::new();
    for card in goal_cards() {
        let [a, b, c] = card.colors;
        match (card.shape, a == b && b == c) {
            (Shape::Line, false) => {
                assert_eq!(a, b, "mixed line {:?} is not a,a,b", card.id);
                assert_eq!(card.points, 2);
                assert!(
                    mixed_lines.insert((a, c)),
                    "duplicate pair on {:?}",
                    card.id
                );
            }
            (Shape::Line, true) => {
                assert_eq!(card.points, 3);
                assert!(single_lines.insert(a));
            }
            (Shape::Triangle, same) => {
                assert!(same, "triangle {:?} is not single-color", card.id);
                assert_eq!(card.points, 3);
                assert!(triangles.insert(a));
            }
        }
    }
    assert_eq!(mixed_lines.len(), 30);
    assert_eq!(single_lines.len(), 6);
    assert_eq!(triangles.len(), 6);
}
