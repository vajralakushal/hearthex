# Golden scenarios, animated

One GIF per scenario in [`GOLDEN_SCENARIOS.md`](../../GOLDEN_SCENARIOS.md). Each frame is one move and
stays for 1.5 seconds; the last frame is the expected result and stays for 3.5 seconds.

How to read a frame:

- The coordinate of each space is in its top-left corner.
- A solid token has one color. A hybrid token has four quarters in its two colors.
- In a stack, the top token is drawn highest and the tokens under it show below it.
- A ring on a token means the token has fired this turn.
- A solid arrow shows a token that moved. A dashed arrow shows one token firing another.
- An orange outline marks the spaces the move uses.

The GIFs are drawn by `tools/golden_gifs.py`, where each scenario is written out by hand. When a scenario
changes in `GOLDEN_SCENARIOS.md`, change it in the script too and run:

```
uv run --no-project --with resvg-py --with pillow python tools/golden_gifs.py
```

## G-01: Green chain into a Navy that moves an uncovered token
![G-01](G-01.gif)

## G-02: Coin during SCORE, one token used by two cards
![G-02](G-02.gif)

## G-03: Sky fired with 2 tokens left in the bag
![G-03](G-03.gif)

## G-04: One hybrid counts as two different colors for two cards
![G-04](G-04.gif)

## G-05: Yellow chain on the final turn
![G-05](G-05.gif)

## G-06: Fire with nothing to do
![G-06](G-06.gif)
