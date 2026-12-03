# CLAUDE.md

Instructions for agents working in this repo. Read this first, every session.

## What this is
Hearthex: an open-source engine for a two-player hex token-stacking game (base game only), bots trained on it, and a
web page where visitors play those bots. Kushal reads every PR.

## Sources of truth (in this order)
1. `RULES.md` — the rules. Never invent a rule. If something is unclear or missing, stop and ask Kushal; add
   the answer as a new dated ruling in §10.
2. `LAWS.md` — invariants. Each law is a property test. **Never edit a law to make a test pass.** If a law
   looks wrong, open a question instead.
3. `data/` — board, components, and the 42 goal cards. The engine reads these; never hard-code them.
4. `GOLDEN_SCENARIOS.md` — hand-written situations with known outcomes, written by Kushal. Agents turn them
   into tests but never change the expected outcome.

Names: use the glossary in RULES.md §1 (colors, "token", "hybrid", "goal card", "coin", "points", "fire").
Never use the original board game's names, art or branding anywhere in code, UI or docs.

## Architecture (agreed)
- Package names: Rust crates `hearthex-core` (engine), `hearthex-wasm` (browser build), `hearthex-py`
  (PyO3 bindings, imported in Python as `hearthex`). Repo: `hearthex`.
- Engine core in Rust: pure and deterministic. No I/O, no global state, no system clock.
- Builds: native (tests, benchmarks), WebAssembly (the play page), Python bindings via PyO3 (training).
- Randomness: one explicitly seeded RNG (ChaCha8 via `rand_chacha`), owned by the game state, so
  seed + actions replays identically on every build (law L16).
- API shape: `new_game(seed)`, `legal_actions(state)`, `apply(state, action)`, `observation(state, player)`,
  `is_terminal(state)`, `scores(state)`.
- Actions: a fixed-size numbered action space plus a legal-action mask (the RL algorithms need this). Design
  it in the first engine PR and get Kushal's okay before building on it; changing it later means retraining.

## Working rules
- Small PRs: one rule area or one feature each.
- Every PR description has:
  1. **What changed** — plain words.
  2. **How it was verified** — the exact commands run and their output (tests, property tests, benchmarks).
  3. **Rust notes** — explain any Rust syntax or pattern a Rust beginner wouldn't know (ownership and
     borrowing, `match`, traits, lifetimes, iterators, macros), in a few plain sentences each.
- Tests first for rules: write the failing test from RULES.md or GOLDEN_SCENARIOS.md, then the code.
- Don't silence tests, widen tolerances, or mark tests ignored to get green. Ask instead.
- If you correct the same mistake twice, propose a lint rule, type, or test that prevents it.
