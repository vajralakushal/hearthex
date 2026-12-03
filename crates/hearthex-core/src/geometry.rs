//! Who touches whom on the board: neighbours, straight lines of 3, and triangles.
//!
//! Everything is worked out once from the coordinates in `data/board.toml`.

use crate::data::{board, Axial};
use crate::ids::{SpaceId, SPACE_COUNT};
use std::array;
use std::sync::LazyLock;

/// The six axial offsets to a touching hex (`data/README.md`), in a circle around a hex.
const NEIGHBOUR_OFFSETS: [(i32, i32); 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];

/// One offset per straight axis. The other three offsets are these reversed.
const LINE_DIRECTIONS: [(i32, i32); 3] = [(1, 0), (1, -1), (0, -1)];

struct Geometry {
    neighbours: [Vec<SpaceId>; SPACE_COUNT],
    lines: Vec<[SpaceId; 3]>,
    triangles: Vec<[SpaceId; 3]>,
}

static GEOMETRY: LazyLock<Geometry> = LazyLock::new(Geometry::build);

/// The spaces sharing a side with `space`, lowest id first: 6 for the center, 3 for a corner.
pub fn neighbours(space: SpaceId) -> &'static [SpaceId] {
    &GEOMETRY.neighbours[space.index()]
}

/// Every straight line of 3 consecutive spaces, each listed once as `[end, middle, end]`.
/// A line read the other way round is the same line.
pub fn lines() -> &'static [[SpaceId; 3]] {
    &GEOMETRY.lines
}

/// Every set of 3 spaces that each touch the other two, each listed once.
pub fn triangles() -> &'static [[SpaceId; 3]] {
    &GEOMETRY.triangles
}

impl Geometry {
    fn build() -> Geometry {
        let spaces: Vec<SpaceId> = (0..SPACE_COUNT).filter_map(SpaceId::new).collect();
        let step = |from: SpaceId, (dq, dr): (i32, i32)| {
            let Axial { q, r } = board().axial(from);
            board().space_at(Axial {
                q: q + dq,
                r: r + dr,
            })
        };

        let neighbours: [Vec<SpaceId>; SPACE_COUNT] = array::from_fn(|i| {
            let mut found: Vec<SpaceId> = NEIGHBOUR_OFFSETS
                .iter()
                .filter_map(|&offset| step(spaces[i], offset))
                .collect();
            found.sort();
            found
        });

        let mut lines = Vec::new();
        for &start in &spaces {
            for direction in LINE_DIRECTIONS {
                if let Some(middle) = step(start, direction) {
                    if let Some(end) = step(middle, direction) {
                        lines.push([start, middle, end]);
                    }
                }
            }
        }

        // a < b < c, so each triangle is found once, from its lowest-numbered space.
        let mut triangles = Vec::new();
        for &a in &spaces {
            for &b in neighbours[a.index()].iter().filter(|&&b| b > a) {
                for &c in neighbours[b.index()].iter().filter(|&&c| c > b) {
                    if neighbours[a.index()].contains(&c) {
                        triangles.push([a, b, c]);
                    }
                }
            }
        }

        Geometry {
            neighbours,
            lines,
            triangles,
        }
    }
}
