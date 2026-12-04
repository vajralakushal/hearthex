# Hearthex — RULES.md (base game, v1.3)

**Status:** final. Rulings R-01 to R-26 decided by Kushal on 2026-12-02; R-27 to R-34 added 2026-12-03; R-35 added 2026-12-04. This file is now the source of truth; the
review doc it came from is archived. Change rules only by adding a dated entry to §10 and bumping
`rules_version` in `data/components.toml`.

**Scope:** base game only. No Buddy token, fancy cards, fountain, or solo mode.

Rules come from the official rulebook and the physical components, written in our own words and names.
Rulings are tagged `[R-xx]` and collected in §10.

---

## 1. Glossary

The engine, UI and docs use these names and no others. Tokens and abilities are named by color, never by the
rulebook's food and object names. [R-01]

| Term | Meaning |
|---|---|
| Token | A round piece pulled from the bag and placed on the board |
| Solid token | A token with one color |
| Hybrid token | A token with two colors |
| Color | One of six: Yellow, Sky, Red, Navy, Purple, Green |
| Coin | A metal coin a player spends or keeps for points |
| Goal card | A card showing a 3-space pattern to match |
| Hand | A player's secret goal cards (normally 2) |
| Scored pile | Goal cards a player has scored |
| Points | What a scored goal card or an unspent coin is worth |
| Stack | 1–3 tokens on one space; only the top token is active |
| Fire | Use a token's ability |
| Pull | Draw a token from the bag without looking |
| Extras | The 6 tokens set aside at setup, used only if the bag runs out |

| Color | Ability (§5) | Icon on the physical cards |
|---|---|---|
| Yellow | Pull another token, place it, may fire it | Toast |
| Sky | Pull 3, place 1, return 2 | Gem |
| Red | Move 1 adjacent token anywhere | Steak |
| Navy | Move 1 or 2 adjacent tokens 1 space each | Anvil |
| Purple | Swap any 2 tokens | Flask |
| Green | Fire 1 adjacent token | Leaf |

The icon column only helps when reading the physical cards; the engine and UI never use those names.

---

## 2. Components

| Component | Count | Notes |
|---|---|---|
| Solid tokens | 36 | 6 of each color |
| Hybrid tokens | 6 | Pairings below |
| Goal cards | 42 | 30 mixed lines + 6 single-color lines + 6 single-color triangles |
| Coins | 6 | 3 per player |
| Board | 1 | 19 hex spaces: a center, a ring of 6, a ring of 12. All playable. (`data/board.toml`) |
| Bag | 1 | |

Hybrid pairings: Yellow/Red, Yellow/Sky, Red/Green, Navy/Purple, Sky/Navy, Purple/Green.

| Goal card kind | Pattern | Count | Points |
|---|---|---|---|
| Mixed line | 3 in a line: 2 of one color, then 1 of another at the end | 30 (every ordered pair of colors once) | 2 |
| Single-color line | 3 of one color in a line | 6 | 3 |
| Single-color triangle | 3 of one color, each touching the other two | 6 | 3 |

Full list in `data/goal_cards.csv`. All 42 confirmed by Kushal.

---

## 3. Setup

1. Each player takes 3 coins.
2. Shuffle the 42 goal cards into a face-down deck. Each player draws 2 as a secret hand.
3. Take one solid token of each color (6) and place them in random order on the 6 spaces around the center.
   The center starts empty. No hybrids here.
4. Take another solid token of each color (6) and set them aside as the extras. No hybrids here either.
5. Put the remaining 30 tokens (24 solid + 6 hybrid) in the bag.
6. First player: each player pulls a token and the one higher on the Fire Up Chart goes first. Return both
   tokens to the bag afterward.
   - Chart, highest first: Yellow, Sky, Red, Navy, Purple, Green.
   - A hybrid counts as its higher color.
   - Same color: a hybrid beats a solid token. [R-07]
   - Two hybrids with the same higher color: compare their other color (always decisive, since no two hybrids
     share a pair).
   - Two solid tokens of the same color: both pull again.

Token count check: 6 on board + 6 extras + 30 in bag = 42.

---

## 4. A turn

A turn has three phases in order: PLAY → SCORE → REFRESH.

### 4.1 PLAY
1. Pull 1 token from the bag.
2. Place it on an empty space, or on top of a stack of 1 or 2 tokens (never more than 3 in a stack).
3. Optionally fire it (§5).

### 4.2 SCORE
- The only time a player can score, after their whole PLAY phase (plus the end-of-game last chance, §7).
- The player may score any number of goal cards in hand whose pattern is on the board right now (§6).
  Scoring is optional. [R-26]
- Scored cards go to the player's scored pile.

### 4.3 REFRESH
- Draw goal cards until the hand holds 2. A hand that already holds 2 draws nothing.
- REFRESH draws whatever is on top of the deck, including a card the player put on the bottom with a coin
  earlier. [R-35]
- The turn passes to the opponent.

### 4.4 Spending a coin
- Once per turn, at any moment before REFRESH. [R-11]
- Effect: discard the coin, draw 2 goal cards (or as many as the deck has), then put every card above 2 in
  hand on the bottom of the deck, choosing which cards and in what order. No reshuffle. [R-12, R-27]
- Nothing else can happen until the hand is back to 2 cards or fewer. In particular the player cannot score a
  card while holding more than 2. [R-34]
- A player holding 2 cards draws 2 and bottoms 2. A player who has already scored this turn holds fewer and
  bottoms fewer: holding 1, draw 2 and bottom 1; holding 0, draw 2 and bottom none. [R-27]
- A coin cannot be spent while the deck is empty: there is nothing to draw. [R-28]
- Each unspent coin is worth 1 point at game end. Coins are not part of a player's score during the game.
  [R-33]
- There is no other way to discard goal cards. [R-13]

When a coin can be spent (R-11 walkthrough):
1. Before pulling.
2. Mid-ability: after a Sky pulls 3 or a Yellow pulls its extra token, before placing.
3. Between steps of an ability: between Navy's two moves, or between links of a Green chain.
4. During SCORE: score card A, spend the coin, then score a newly drawn card that already matches.
   (Hold 1 → draw 2 → hold 3 → bottom 1 → hold 2.) [R-27]
5. If the coin draws the last card in the deck, the game end triggers; the player finishes the turn. REFRESH
   draws nothing unless the player bottomed a card and then scored: the deck then holds the bottomed cards,
   and REFRESH may draw one back. [R-35]
6. If the deck has only 1 card: draw 1, bottom 1, keep 2.
7. Never on the opponent's turn.
8. Never with an empty deck. This can only come up on the last chance, after a REFRESH drew the last card. [R-28]

---

## 5. Abilities (fire)

General:
- Firing is always optional, and is only offered when it would have an effect (§5.3). [R-20]
- Only the top token of a stack can be fired or affected by abilities. The top token can change during a turn
  (for example after Navy moves a token off a stack).
- "Adjacent" means the hexes share a side. Tokens never leave the board.
- A hybrid token uses one of its two abilities, never both.
- No move may leave a space with more than 3 tokens.
- A token may be fired at most once per turn. [R-14]
- "This token" below means the token being fired, whether it was just placed or fired by a Green. [R-15]

| Color | Ability |
|---|---|
| Yellow: play another | Pull a token, place it on a permissible space, then optionally fire it. |
| Sky: pull 3, place 1 | Pull 3 tokens, place one of them, return the other 2 to the bag. The placed token is not fired. Always exactly 3. [R-16] If the bag holds fewer than 3, the extras go in first (§7). A Sky that pulls the last 3 tokens triggers the end of the game even though 2 go back. [R-29] |
| Red: move 1 adjacent anywhere | Choose 1 top token adjacent to this token and move it to any other permissible space on the board, including on top of this token. [R-18] |
| Navy: move up to 2 adjacent, 1 space each | Choose 1 or 2 different top tokens adjacent to this token and move each one space to an adjacent hex on the board. They may land on this token. If the first moved token uncovers a token underneath, that token may be the second one moved. [R-17] |
| Purple: swap any 2 | Swap the top tokens of any two occupied spaces. This token may be one of them. Never with an empty space. [R-19] |
| Green: fire 1 adjacent | Choose 1 unfired top token adjacent to this Green and fire it. If that token is a Green, it fires one of its neighbours, and so on. The chain ends when a non-Green ability resolves. |

### 5.1 Green chains
The ability at the end of the chain works from that token's position, not the first Green's.
Example: Green A → Green B → Navy C. Navy C moves 1 or 2 tokens adjacent to C.

A chain cannot fire a token already fired this turn, so it cannot loop forever (A → B → A). If the current
Green has no unfired adjacent token, the chain ends with no effect. [R-14]

### 5.2 Partial use [R-16]
| Case | Allowed? |
|---|---|
| Not firing at all | Yes |
| Navy moving only 1 token | Yes |
| Red, Green, Purple with fewer targets | No: each picks exactly what it says; partial means not firing |
| Sky pulling only 2 (or 1) | No: always 3 |
| Yellow pulling but not placing | No |

### 5.3 When Fire is offered [R-20, R-30]
| Color | Fire is offered when |
|---|---|
| Yellow | Always |
| Sky | Always |
| Red | At least 1 top token is adjacent |
| Navy | At least 1 adjacent top token has a permissible adjacent space to move to |
| Purple | Always. Swapping two tokens of the same color is allowed. |
| Green | At least 1 unfired top token is adjacent, whatever that token could do |

A Green may fire a neighbour whose ability has no legal target. That token does nothing and counts as fired
this turn. [R-30]

---

## 6. Scoring goal cards

- A card matches when 3 board spaces in its shape (line or triangle, §2) have top tokens of the required
  colors. Covered tokens never count. [R-08]
- The card may be turned to any rotation. Mirroring is not a separate option, and with these patterns it never
  changes anything. [R-09]
- Every mixed line is AAB: the odd color sits at an end, never in the middle. [R-31]
- A hybrid token counts as either of its colors, chosen separately for each card.
- Tokens belong to no one: both players score from the same board, including patterns the opponent made. [R-25]
- Tokens stay on the board after scoring, so one arrangement can score several cards in the same turn, for
  either player. [R-24]
- Single-color cards are worth 3 points, mixed cards 2, whatever the shape.

---

## 7. End of game

- Trigger: the last token is pulled from the bag, or the last goal card is drawn from the deck. [R-23]
- The current player finishes their whole turn.
- If a pull is needed while the bag is empty, put the 6 extras in the bag first. The game still ends after this
  turn, even if tokens remain.
- If a Sky fires while the bag holds fewer than 3 tokens, put the 6 extras in the bag first, then pull 3 from
  the combined bag. The game still ends after this turn. [R-29]
- A Sky that pulls the last 3 tokens in the bag triggers the end, even though 2 of them go back. [R-29]
- Chains continue on the final turn. A Yellow pulled as the last token may fire: the extras go in the bag, the
  player pulls and places one, and if that token is a Yellow it may fire and pull again from the same bag. The
  same holds for a Sky. The game ends after this turn's SCORE and the opponent's last chance. [R-32]
- Last chance: after the final turn, the opponent may score and may spend a coin (if they have one), in either
  order. [R-22]
- Final score: points on scored cards + 1 per unspent coin.
- During the game a player's score is the points on their scored cards only. The game shows each score as
  `6(7)`: 6 points on scored cards, and 7 if the game ended now with the coins the player still holds. Spending
  a coin lowers the number in brackets and never the score. [R-33]
- Tiebreak: more scored cards wins; if still tied, it's a shared win.

---

## 8. Information: what each player knows

The game shows everything a careful player could track at the table, so humans are not at a disadvantage
against bots that remember perfectly. [R-10]

| Information | Visible to | UI |
|---|---|---|
| Board, every stack's full contents | Both | Board; hover a stack to see what's under the top |
| Both scored piles (every card) | Both | Expandable "Scored cards" panel per player |
| Coins left, coin spent this turn | Both | |
| Each player's score and what it would be with their unspent coins | Both | Shown as `6(7)` [R-33] |
| Opponent's hand size | Both | |
| Bag contents (color counts) | Both | Deducible from setup + all placements, so shown directly |
| Goal cards not yet seen | Both | "Cards remaining" = 42 − own hand − both scored piles − cards this player bottomed |
| Own hand | Owner only | |
| Cards a player put on the bottom with a coin | That player only | Shown in their own panel |
| Opponent's hand, deck order | No one | |
| The 2 tokens a Sky returns | Firing player sees them; both know bag counts are unchanged | |

The engine provides `observation(player)`, which returns exactly the "Visible to" column. Bots and the UI both
use it.

---

## 9. Decision points (engine action model)

Each turn is a sequence of decisions. At every decision point before REFRESH, Spend coin is also legal if the
player has a coin and has not spent one this turn.

| Decision point | Choices |
|---|---|
| Start of turn | Pull a token · Spend coin |
| Token in hand | Place it on space S |
| After placing | Fire (choose ability if hybrid; only offered with an effect) · Don't fire |
| Yellow fired | (Pull happens) → place → fire or not |
| Sky fired | Choose which of the 3 to place, then where |
| Red fired | Choose adjacent token, then destination |
| Navy fired | Choose first token + destination; then a second token + destination, or stop |
| Purple fired | Choose two occupied spaces to swap |
| Green fired | Choose adjacent unfired token (choose ability if hybrid) |
| Coin spent | Choose which 2 of the 4 cards go to the bottom, and their order |
| SCORE | Score card X (rotation and hybrid choices are found by the engine) · End scoring |
| End of game, opponent | Score · Spend coin · Done, in any order |

Not choices: REFRESH draws, pulls from the bag, and the end-of-game trigger.

---

## 10. Rulings

R-01 to R-26 were decided 2026-12-02. Later rulings carry their own date. "House rule" marks a choice the rulebook doesn't make. Kushal's notes are kept as
written in the review.

| ID | Question | Final ruling | Kushal's notes |
|---|---|---|---|
| R-01 | Terminology | Colors and plain words only (§1): token, solid, hybrid, goal card, coin, points, fire. Light blue is "Sky". | Let's not use rulebook terminology at all. Let's say "tokens" instead of "dragon tokens", and so on for the rest of the terminology. Colors instead of the food/object, etc. |
| R-02 | Hybrid pairings | Yellow/Red, Yellow/Sky, Red/Green, Navy/Purple, Sky/Navy, Purple/Green | All 6 confirmed by Kushal (§2) |
| R-03 | Color and ability | As in §1; Red moves, Purple swaps | See R-01 |
| R-04 | Board | 19 spaces (center + 6 + 12), all playable. Center starts empty; the 6 starting tokens and the 6 extras are one of each color, never hybrids. | 6 tokens in the center with an empty middle token for the starting ones, but ensure that none of these nor none of the tokens that are discarded initially are dual/hybrid tokens |
| R-05 | The 42 goal cards | 30 mixed lines (2 of one color, odd color at the end) worth 2; 6 single-color lines and 6 single-color triangles worth 3. All 42 confirmed. | yes Let's do all of the 42 cards. Are you able to get all of them? From teh set I have in front of me, I can see that there are three types of scoring cards: 1. three in a line of the same kind 2. three of the same kind but in a contiguous "triangle" shape 3. three in a line of two of one type of token and one of the other type. I'd like you to double check these please, i know that not all of them are included within the 42 cards |
| R-06 | Fire Up Chart | Highest first: Yellow, Sky, Red, Navy, Purple, Green (the rulebook's chart) | Can you go ahead and clarify this automatically for me please? IIRC it's yellow, red, purple, light blue, navy blue, green |
| R-07 | First player ties | Rulebook: a hybrid counts as its higher color and beats a solid of that color. Two hybrids tied: compare their other color. Two solids tied: pull again. | If both players have a yellow but one of them draws a yellow with a dual, then it's valid for a redraw. However, if both players have red but one of them has it with a yellow/red dual, then the dual holding player goes first |
| R-08 | Covered tokens in scoring | Top tokens only | top tokens only of course, my dear watson |
| R-09 | Mirroring cards | Rotation only; mirroring never matters with these patterns | if things follow the 3rd type of scoring card I addressed in R-05, then it shouldn't matter about mirroring right, considering no matter what direction you look at it, you'll have the relevant one in the middle. But rotation of course. |
| R-10 | Public information | §8 table | Yes I like this |
| R-11 | Coin timing | Once per turn, any time before REFRESH, including mid-ability; edge cases in §4.4 | As written I presume, but walk me through the edge cases on this topic please, we'll explore together |
| R-12 | Coin effect | Draw 2, put any 2 of the 4 on the bottom in the player's chosen order. No reshuffle (rulebook). | yes i like this. Should it be bottomed, or should it be reshuffled into the deck (and have the whole deck shuffled again) so there's no pure discarding? What do the rules say? |
| R-13 | Free discard | None; a coin is the only way to change cards | yes , the coin is the only way to change cards |
| R-14 | Green loops | A token can be fired at most once per turn (house rule) | yes i agree |
| R-15 | "This token" when fired by a Green | The token being fired (house rule) | Yes |
| R-16 | Partial abilities | §5.2 table | yes |
| R-17 | Navy edge cases | Never off the board; never the same token twice | No and no indeed |
| R-18 | Red destination | Anywhere permissible on the board | anywhere permissible on the board |
| R-19 | Purple and empty spaces | Both must be tokens | both must be tokens |
| R-20 | Firing with no effect | Placing is always allowed; "Fire" is only offered when it would do something (house rule) | I think it should be allowed to place the red token down with it possibly having no neighbors. Being able to fire things is a privilege in the game too, not just a must do. Plus, with how the game will go, I don't think a "rational" player will create this opportunity anyways. |
| R-21 | No space for a pulled token | Impossible with 19 spaces × 3 high; the engine asserts it | Yes I like this |
| R-22 | Last chance | Opponent may score and spend a coin, in either order | Score and spend a coin |
| R-23 | Last card drawn by a coin | Triggers the end; the player finishes the turn | Yes triggers end |
| R-24 | One token, two cards | Yes, tokens are never consumed | Of course, it can def double dip |
| R-25 | Scoring a pattern the opponent made | Yes, in your own SCORE phase after your whole PLAY phase | If it's not the end of the game, the player must play their whoel turn before scoring any cards |
| R-26 | Mandatory scoring | Optional | Yes, but I'm unsure why a rational player would want to |
| R-27 | How many cards a coin bottoms (2026-12-03) | Draw 2 (or what the deck has), then bottom every card above 2 in hand. Holding 2: bottom 2. Holding 1: bottom 1. Holding 0: bottom none. Deck of 1, holding 2: draw 1, bottom 1. | Bottom two cards always, so no matter what, when a player finishes a turn, they have two cards. At the end of the game when everything is being scored, however, this requirement does not stick. / If there is one card left in the deck, then it makes sense to discard one card. The point is that there should always be 2 cards in the player's hands if possible, and you bottom out everything that exceeds this 2 in the hand |
| R-28 | Coin with an empty deck (2026-12-03) | Not legal: there is nothing to draw | If the deck ran out the game is over, so this wouldn't be relevant. / Not legal, since there is nothing to draw. The coin will just be counted as a singular point like usual if there's nothing |
| R-29 | Sky with 3 or fewer tokens in the bag (2026-12-03) | Fewer than 3: put the 6 extras in the bag, then pull 3 from the combined bag. Exactly 3: pull them; the game end triggers even though 2 go back. Either way the placed token is not fired and the game ends after this turn. | If a sky is fired with <3 coins in the bag, then the 6 initial coins (one of each color) that have been discarded get put back into the bag, and then the player pulls 3 to choose one from without firing from this new bag. The game is still over, though. |
| R-30 | What "would have an effect" means (2026-12-03) | §5.3 table. Green may fire a neighbour whose ability has no legal target. Purple may swap two tokens of the same color. | Green can choose to do that if that is the player's prerogative. Purple can indeed swap two tokens of the same color, but I see no reason a "rational" player would do so. |
| R-31 | Shape of mixed lines (2026-12-03) | Always AAB, odd color at an end. Replaces the "in the middle" wording in the R-09 note; the R-09 ruling itself stands. | R-09 is wrong then; scoring cards are always in an AAB pattern |
| R-32 | Chains on the final turn (2026-12-03) | Permitted. After the last token is pulled, a fired Yellow or Sky pulls from the bag refilled with the 6 extras, and a Yellow pulled from there may fire and pull again from the same bag. The game ends after this turn. | The chain should be permitted. The player can fire a yellow if it is the last token drawn from the bag; it will end the game but only AFTER the player can place the 6 initial discarded tokens (one of each color) into the bag to pick one to play (if they pick a yellow again, permit them to draw again from the same bag, otherwise, the game is over after placing and scoring and possibly using a coin). Same with the sky |
| R-33 | When coins count as points (2026-12-03) | Only at game end. During the game a player's score is the points on their scored cards. Both players see each score as `6(7)`: card points, then in brackets the total with unspent coins. | How about we don't "count" the coins as points until the end? We can leave it as a 6(7) notation like catan does when players have victory points as development cards. Let both players see this though. |
| R-34 | Scoring after a coin (2026-12-03) | Only after the player has bottomed down to 2 cards or fewer. | Players can only score after a coin if they have discarded relevant cards and have at most two cards in their hand. |
| R-35 | REFRESH and bottomed cards (2026-12-04) | REFRESH may draw back a card the player bottomed. This arises when a coin draws the last card, the player bottoms a card, then scores, so the hand is below 2 and the deck holds only bottomed cards. The game end has already triggered. | Yes, a refresh may draw a bottomed card back. |
