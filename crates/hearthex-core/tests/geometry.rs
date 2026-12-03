//! The expected answers here are computed straight from the 19 coordinates, with hex distance
//! and vector arithmetic, and share no code with `src/geometry.rs`.

use hearthex_core::{board, lines, neighbours, triangles, SpaceId, SPACE_COUNT};
use std::collections::BTreeSet;

fn all_spaces() -> Vec<SpaceId> {
    (0..SPACE_COUNT).map(|i| SpaceId::new(i).unwrap()).collect()
}

fn at(space: SpaceId) -> (i32, i32) {
    let a = board().axial(space);
    (a.q, a.r)
}

/// Steps between two hexes: the largest of the three cube-coordinate differences.
fn distance(a: SpaceId, b: SpaceId) -> i32 {
    let (dq, dr) = (at(a).0 - at(b).0, at(a).1 - at(b).1);
    dq.abs().max(dr.abs()).max((dq + dr).abs())
}

fn brute_force_neighbours(space: SpaceId) -> BTreeSet<SpaceId> {
    all_spaces()
        .into_iter()
        .filter(|&other| distance(space, other) == 1)
        .collect()
}

/// Each straight line of 3 once, written `[end, middle, end]` with the lower-numbered end first.
fn brute_force_lines() -> BTreeSet<[SpaceId; 3]> {
    let mut found = BTreeSet::new();
    for &a in &all_spaces() {
        for &b in &all_spaces() {
            for &c in &all_spaces() {
                let step = (at(b).0 - at(a).0, at(b).1 - at(a).1);
                let next = (at(c).0 - at(b).0, at(c).1 - at(b).1);
                if distance(a, b) == 1 && step == next {
                    found.insert(if a < c { [a, b, c] } else { [c, b, a] });
                }
            }
        }
    }
    found
}

/// Each set of 3 spaces that all touch each other once, sorted.
fn brute_force_triangles() -> BTreeSet<[SpaceId; 3]> {
    let mut found = BTreeSet::new();
    for &a in &all_spaces() {
        for &b in &all_spaces() {
            for &c in &all_spaces() {
                if distance(a, b) == 1 && distance(b, c) == 1 && distance(a, c) == 1 {
                    let mut triple = [a, b, c];
                    triple.sort();
                    found.insert(triple);
                }
            }
        }
    }
    found
}

fn corners() -> Vec<SpaceId> {
    // A corner of the hexagon is two steps from the center along one of the six directions.
    all_spaces()
        .into_iter()
        .filter(|&s| [(2, 0), (2, -2), (0, -2), (-2, 0), (-2, 2), (0, 2)].contains(&at(s)))
        .collect()
}

#[test]
fn the_center_has_six_neighbours() {
    assert_eq!(neighbours(board().center).len(), 6);
}

#[test]
fn each_corner_has_three_neighbours() {
    let corners = corners();
    assert_eq!(corners.len(), 6);
    for corner in corners {
        assert_eq!(neighbours(corner).len(), 3, "corner at {:?}", at(corner));
    }
}

#[test]
fn neighbours_are_exactly_the_spaces_one_step_away() {
    for space in all_spaces() {
        let found: BTreeSet<SpaceId> = neighbours(space).iter().copied().collect();
        assert_eq!(
            found.len(),
            neighbours(space).len(),
            "repeats at {:?}",
            at(space)
        );
        assert_eq!(found, brute_force_neighbours(space), "at {:?}", at(space));
    }
}

#[test]
fn adjacency_is_symmetric_and_never_to_itself() {
    for a in all_spaces() {
        assert!(!neighbours(a).contains(&a));
        for &b in neighbours(a) {
            assert!(neighbours(b).contains(&a), "{:?} -> {:?}", at(a), at(b));
        }
    }
}

#[test]
fn there_are_27_straight_lines_of_3() {
    let expected = brute_force_lines();
    assert_eq!(expected.len(), 27);

    assert_eq!(lines().len(), 27);
    let found: BTreeSet<[SpaceId; 3]> = lines()
        .iter()
        .map(|&[a, b, c]| if a < c { [a, b, c] } else { [c, b, a] })
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn there_are_24_triangles() {
    let expected = brute_force_triangles();
    assert_eq!(expected.len(), 24);

    assert_eq!(triangles().len(), 24);
    let found: BTreeSet<[SpaceId; 3]> = triangles()
        .iter()
        .map(|&triple| {
            let mut sorted = triple;
            sorted.sort();
            sorted
        })
        .collect();
    assert_eq!(found, expected);
}
