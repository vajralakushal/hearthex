# Hearthex — LAWS.md: invariants the engine must never break (v1.1)

Each law becomes a property test, run over many random games (target: 100,000 per CI run once the engine is
fast enough). Kushal approves the wording; agents write the tests. If an agent thinks a law is wrong, it raises
a question and never edits a law to make a test pass.

## Conservation
- **L1 Tokens:** board + bag + extras + tokens held mid-ability = 42, always. Each token id appears in exactly one place.
- **L2 Color counts:** each color has 6 solid tokens, and the 6 hybrids are the 6 pairings in RULES.md §2.
- **L3 Cards:** deck + both hands + both scored piles = 42. Each card id appears exactly once.
- **L4 Coins:** coins held by both players + coins spent = 6.

## Board
- **L5 Stack limit:** no space ever holds more than 3 tokens, including mid-ability.
- **L6 Top only:** an ability only ever moves, swaps or fires a top token.
- **L7 Adjacency:** Navy moves each token exactly 1 hex; Red and Green targets are adjacent to the firing token.

## Turn
- **L8 One coin per turn:** a player spends at most 1 coin per turn.
- **L9 Fire once:** no token is fired twice in one turn, so every Green chain ends.
- **L10 Hand size:** after REFRESH, a hand holds 2 cards unless the deck ran out.
- **L11 Legal moves only:** every action the move generator lists is accepted, and every action it doesn't list is rejected.
- **L12 Termination:** every game ends within 30 turns. Every turn pulls at least one token, and the turn that empties the 30-token bag is the last.

## Scoring
- **L13 Score = sum:** each final score equals points on scored cards + unspent coins.
- **L14 Score is earned:** a card enters a scored pile only if its pattern matched the board at that moment, re-verified by a checker independent of the scorer.
- **L15 Score never decreases** during a game. The score during a game is the points on scored cards; unspent coins are added only at game end (RULES.md R-33), so spending a coin does not lower it.

## Determinism and information
- **L16 Replay:** a seed plus the list of actions reproduces the exact same game on every build (native, WASM, Python).
- **L17 No peeking:** `observation(p)` never contains the opponent's hand or the deck order. Two states that differ only in hidden information give identical observations.
- **L18 Bot honesty:** bots receive only `observation(p)` and the legal-action list, never the full state.
