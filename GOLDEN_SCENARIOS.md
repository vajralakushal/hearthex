# Hearthex — GOLDEN_SCENARIOS.md — written by Kushal

Hand-written situations with known outcomes. They catch rule mistakes that random-game property tests miss,
because you decide the right answer, not the code. Agents turn each one into a test and never change the
expected outcome.

Aim for 3–5 to start, focused on the trickiest rulings: Green chains, Navy uncovering a token, coin timing,
Sky emptying the bag, hybrid scoring.

## Format

Board positions use axial coordinates `(q, r)`, center `(0, 0)` (see data/README.md). Stacks list bottom →
top.

```
### G-01: <short name>
Rulings tested: R-xx, R-yy
Start:
  Board: (0,0)=[Green]  (1,0)=[Green]  (2,0)=[Navy]  (2,-1)=[Red]
  P1 has just placed the Green at (0,0) this turn.
  Hand: <cards or "any">   Coins: P1=3, P2=3
Actions:
  1. Fire Green at (0,0) → target (1,0)
  2. Green at (1,0) fires → target (2,0)
  3. Navy at (2,0) moves (2,-1) → (2,-2), then stops
Expected:
  Board: (0,0)=[Green] (1,0)=[Green] (2,0)=[Navy] (2,-2)=[Red]
  Fired this turn: (0,0), (1,0), (2,0)
  Not legal at step 3: moving any token not adjacent to (2,0)
```

The block above is an example of the format written by Claude. Check it or replace it; once it's in this file
below, it counts as yours.

## Scenarios

Each scenario has a `Status:` line. `DRAFT` means Claude wrote it and Kushal has not checked it; agents do not
turn drafts into tests. Kushal changes the line to `CONFIRMED` (after fixing anything wrong), and from then on
the expected outcome is his and agents never change it.

In every scenario, spaces not listed are empty, and the test builds the position directly and arranges the
pulls and the deck order named in it.
The positions are not taken from real games: the 6 starting tokens are absent unless a scenario
lists them.
G-03 and G-05 are the exception to "spaces not listed are empty". Their bags are nearly empty and all 42
tokens must be somewhere (law L1), so the tokens those two scenarios do not mention sit on spaces they do
not name.

### G-01: Green chain into a Navy that moves an uncovered token
Status: CONFIRMED
Rulings tested: R-14, R-15, R-17
Start:
  Board: (1,0)=[Green]  (2,-1)=[Navy]  (2,-2)=[Yellow, Red]
  P1 has pulled a solid Green and holds it.
Actions:
  1. P1 places the Green at (0,0) and fires it → target the Green at (1,0)
  2. The Green at (1,0) fires → target the Navy at (2,-1)
  3. The Navy moves the Red from (2,-2) to (1,-1). This uncovers the Yellow at (2,-2).
  4. The Navy moves the Yellow from (2,-2) to (2,-1), on top of the Navy itself.
Expected:
  Board: (0,0)=[Green]  (1,0)=[Green]  (2,-1)=[Navy, Yellow]  (1,-1)=[Red]  (2,-2) empty
  Fired this turn: the placed Green, the Green at (1,0), the Navy. The Red and the Yellow are not fired.
  Not legal at step 2: targeting the Green at (0,0) (already fired)
  Not legal at step 4: moving the Red again, although it is still adjacent to the Navy

### G-02: Coin during SCORE, one token used by two cards
Status: CONFIRMED
Rulings tested: R-11 (case 4), R-24, R-27
Start:
  Board: (-1,0)=[Red]  (0,0)=[Red]  (1,0)=[Green]  (0,-1)=[Red]  (0,1)=[Navy]
  P1 has finished PLAY and is in SCORE. P1 has not spent a coin this turn.
  P1 hand: card 1 (red,red,green) and card 12 (navy,navy,sky)
  Deck, from the top: card 10 (red,red,navy), card 33 (sky,sky,sky), card 5 (purple,purple,sky), ...
  Coins: P1=3, P2=3. Both scored piles are empty.
Actions:
  1. P1 scores card 1 on (-1,0), (0,0), (1,0)
  2. P1 spends a coin: draws cards 10 and 33, now holds 12, 10, 33, and bottoms card 33
  3. P1 scores card 10 on (0,-1), (0,0), (0,1). The Red at (0,0) is used a second time.
  4. P1 ends scoring. REFRESH draws card 5.
Expected:
  P1 scored pile: cards 1 and 10, 4 points. Coins: P1=2, P2=3.
  P1 hand: cards 12 and 5. Card 33 is the bottom card of the deck.
  Board unchanged.
  Not legal at step 2: bottoming 2 cards, or bottoming none
  Not legal after step 2: spending another coin this turn
  Not legal at any step: scoring card 12

### G-03: Sky fired with 2 tokens left in the bag
Status: CONFIRMED
Rulings tested: R-16, R-29
Start:
  Bag: Sky, Red, Purple (3 tokens). Extras: all 6, untouched. Spaces (2,0) and (2,-1) are empty.
Actions:
  1. P1 pulls the Sky (bag now Red, Purple) and places it at (2,0)
  2. P1 fires the Sky. The bag holds fewer than 3, so the 6 extras go in: the bag now holds 8.
  3. P1 pulls Yellow, Red, Green, places the Yellow at (2,-1), and returns the Red and the Green
Expected:
  Board: (2,0)=[Sky]  (2,-1)=[Yellow]
  Bag: 7 tokens: Red 2, Purple 2, Sky 1, Navy 1, Green 1. Extras: empty.
  The game ends after this turn: P1 does SCORE, then P2 gets the last chance only and pulls no token.
  Not legal after step 3: firing the placed Yellow

### G-04: One hybrid counts as two different colors for two cards
Status: CONFIRMED
Rulings tested: R-08, R-24, hybrid scoring (§6)
Start:
  Board: (-2,0)=[Yellow]  (-1,0)=[Yellow/Red hybrid]  (0,0)=[Green, Navy]  (-1,-1)=[Red]  (-1,1)=[Sky]
  P1 is in SCORE. P1 hand: card 2 (yellow,yellow,navy) and card 8 (red,red,sky)
Actions:
  1. P1 scores card 2 on (-2,0), (-1,0), (0,0): the hybrid counts as Yellow, and the Navy on top of (0,0) counts
  2. P1 scores card 8 on (-1,-1), (-1,0), (-1,1): the same hybrid counts as Red
Expected:
  P1 scored pile: cards 2 and 8, 4 points. Board unchanged.
  If (0,0) were [Navy, Green] instead, card 2 would not match: the Navy is covered.

### G-05: Yellow chain on the final turn
Status: CONFIRMED
Rulings tested: R-23, R-32
Start:
  Bag: 1 token, a solid Yellow. Extras: all 6, untouched. Spaces (2,0), (2,-1), (2,-2) are empty.
Actions:
  1. P1 pulls the Yellow. The bag is empty, so the game end is triggered. P1 places it at (2,0) and fires it.
  2. The 6 extras go in the bag. P1 pulls the Yellow among them, places it at (2,-1), and fires it.
  3. P1 pulls a Navy from the same bag, places it at (2,-2), and chooses not to fire it.
Expected:
  Board: (2,0)=[Yellow]  (2,-1)=[Yellow]  (2,-2)=[Navy]
  Bag: 4 tokens: Sky, Red, Purple, Green. Extras: empty.
  P1 does SCORE. Then P2 gets the last chance (score, spend a coin, in either order) and pulls no token.
  The game is over after P2's last chance.

### G-06: Fire with nothing to do
Status: CONFIRMED
Rulings tested: R-14, R-20, R-30
Part A
  Start: (2,-2), (1,-2), (1,-1), (2,-1) are all empty. P1 has pulled a solid Red.
  Action: P1 places the Red at (2,-2).
  Expected: placing is legal. Fire is not offered, because no token is adjacent to the Red.
Part B
  Start: Board: (2,-2)=[Green]. (1,-1), (1,0), (2,0) are empty. P1 has pulled a solid Green.
  Actions:
    1. P1 places the Green at (2,-1). Fire is offered, because the Green at (2,-2) is adjacent and unfired.
    2. P1 fires → target the Green at (2,-2). That Green has no unfired neighbour, so nothing happens.
  Expected: board unchanged. Both Greens count as fired this turn. P1 moves on to SCORE.
