//! Write `tests/fixtures/reference_replays.txt`: the reference games that
//! `tests/reference_replays.rs` checks (law L16).
//!
//! Run from anywhere in the repo:
//!
//! ```text
//! cargo run -p hearthex-core --example record_replays
//! ```
//!
//! Only rewrite the file when a change is meant to change how games play out, and say why in
//! the pull request.

#[path = "../tests/common/reference.rs"]
mod reference;

use std::path::Path;

fn main() {
    let records: Vec<_> = (0..reference::GAMES).map(reference::record).collect();
    let text = reference::render(&records);
    assert_eq!(
        reference::parse(&text),
        records,
        "the file would not read back as written"
    );
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(reference::FILE);
    std::fs::create_dir_all(path.parent().expect("the file is in a folder"))
        .expect("could not create the fixtures folder");
    std::fs::write(&path, &text).expect("could not write the file");
    let actions: usize = records.iter().map(|r| r.actions.len()).sum();
    println!(
        "wrote {} games, {actions} actions, to {}",
        records.len(),
        path.display()
    );
}
