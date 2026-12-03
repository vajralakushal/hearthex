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
    use hearthex_core::{Color, CARD_COUNT, COLOR_COUNT, HYBRID_COUNT, SPACE_COUNT};

    let cards = data_file("goal_cards.csv");
    assert_eq!(
        cards
            .lines()
            .skip(1)
            .filter(|l| !l.trim().is_empty())
            .count(),
        CARD_COUNT
    );

    let board = data_file("board.toml");
    let spaces = board.lines().find(|l| l.starts_with("spaces = ")).unwrap();
    assert_eq!(spaces.matches("], [").count() + 1, SPACE_COUNT);

    let components = data_file("components.toml");
    assert_eq!(
        components.matches("[[hybrid_tokens]]").count(),
        HYBRID_COUNT
    );

    let chart = components
        .lines()
        .find(|l| l.starts_with("order = "))
        .unwrap();
    let names: Vec<String> = Color::ALL
        .iter()
        .map(|c| format!("\"{}\"", c.name()))
        .collect();
    assert_eq!(chart, format!("order = [{}]", names.join(", ")));
    assert_eq!(names.len(), COLOR_COUNT);
}
