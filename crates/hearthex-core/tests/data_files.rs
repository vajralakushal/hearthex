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
