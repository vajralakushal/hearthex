# Hearthex

An open-source engine for a two-player hex token-stacking game, bots trained on it, and a web page where
visitors play those bots.

- `RULES.md`: the rules and every ruling.
- `LAWS.md`: 18 invariants the engine must never break.
- `GOLDEN_SCENARIOS.md`: hand-checked situations with known outcomes.
- `data/`: the board, the components and the 42 goal cards.
- `crates/hearthex-core`: the engine (Rust).
- `crates/hearthex-cli`: play against a bot in the terminal.

## Play in the terminal

```
cargo play
```

You play Player One against a random bot. Each screen shows the question and a numbered menu. The board,
scores and goal cards are printed at the start of your turn and again when they change. When the choices
are spaces, each one shows its number on the board (`3:2,-2`): type that number, or the coordinate
(`2,-2`). Enter alone picks the option marked `[Enter]`, `c` spends a coin, `b` shows the whole screen
again, `?` shows help, `q` quits.

`cargo play --seed 7` replays a seed, `--bot-seed N` sets the bot's choices, `--no-color` turns colour off
(`NO_COLOR` and piped output do too). Without `--seed` one is picked and printed at the start and the end.

## Board coordinates

Spaces use axial coordinates `(q, r)`. Moving right adds 1 to `q`. Moving down a row adds 1 to `r`.

![The 19 board spaces labelled with their coordinates](docs/board.svg)

Each space touches up to six others: `(q+1, r)`, `(q-1, r)`, `(q, r+1)`, `(q, r-1)`, `(q+1, r-1)`, `(q-1, r+1)`.

## Run the checks

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Spec files

`RULES.md`, `LAWS.md`, `GOLDEN_SCENARIOS.md` and `data/` are the spec. CI fails any pull request that changes
them unless Kushal has added the `spec-change` label.
