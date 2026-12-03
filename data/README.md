# Data files

Everything the rulebook shows only as pictures lives here, so the engine reads it instead of hard-coding it.

| File | What | Status |
|---|---|---|
| `components.toml` | Token counts, colors, hybrid pairings, coins, Fire Up Chart | Confirmed |
| `board.toml` | 19 spaces, radius-2 hexagon | Done; all 19 playable |
| `goal_cards.csv` | All 42 goal cards | Done; all 42 confirmed |

## Hex coordinates

Spaces use **axial coordinates** `(q, r)`, the standard scheme for hex grids. The center space is `(0, 0)`.
Its six neighbours are `(1,0) (1,-1) (0,-1) (-1,0) (-1,1) (0,1)`.
If the board is a hexagon of radius 2, it has 19 spaces; radius 3 has 37. Count the spaces on yours.

## goal_cards.csv format

One row per card, 42 rows.

| Column | Meaning | Example |
|---|---|---|
| `id` | 1–42, any order | `7` |
| `shape` | `line` or `triangle` | `line` |
| `a`, `b`, `c` | Type on each space. Line: in order end to end. Triangle: clockwise from the top | `yellow,yellow,navy` |
| `points` | Points printed on the card | `2` |
| `notes` | Anything odd | |

For a line, `a`, `b`, `c` run end to end, so `b` is the middle space. Every mixed line is `a,a,b`, with the odd color at the end: `yellow,yellow,navy` (R-31).
