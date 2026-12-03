"""Draw each scenario in GOLDEN_SCENARIOS.md as an animated GIF, one move per frame.

Run from the repo root:
    uv run --no-project --with resvg-py --with pillow python tools/golden_gifs.py

Each frame is built as an SVG, rendered to PNG with resvg, and the frames are joined
into docs/golden/G-0N.gif. The scenarios are written out by hand below; if
GOLDEN_SCENARIOS.md changes, change them here too.
"""

import copy
import csv
import io
import math
import pathlib

import resvg_py
from PIL import Image

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "golden"

W, H = 920, 600
S = 54.0
BX, BY = 268.0, 292.0
SQ3 = math.sqrt(3)
FRAME_MS, LAST_MS = 1500, 3500

COLORS = {
    "Y": ("Yellow", "#F4C430"),
    "S": ("Sky", "#74C7EC"),
    "R": ("Red", "#D9412F"),
    "N": ("Navy", "#1E3A7B"),
    "P": ("Purple", "#8B4FC4"),
    "G": ("Green", "#3E9E4C"),
}
CSV_COLOR = {name.lower(): key for key, (name, _) in COLORS.items()}
SPACES = [(q, r) for q in range(-2, 3) for r in range(-2, 3) if abs(q + r) <= 2]
INK, MUTED, ACCENT = "#22201C", "#6F695F", "#E8590C"

CARDS = {}
with open(ROOT / "data" / "goal_cards.csv", newline="") as f:
    for row in csv.DictReader(f):
        CARDS[int(row["id"])] = (
            row["shape"],
            [CSV_COLOR[row[k]] for k in "abc"],
            int(row["points"]),
        )


def hex_center(q, r):
    return BX + S * SQ3 * (q + r / 2), BY + S * 1.5 * r


def token_svg(kind, cx, cy, r, fired=False):
    out = []
    if "/" in kind:
        a, b = (COLORS[k][1] for k in kind.split("/"))
        pts = [(cx + r, cy), (cx, cy + r), (cx - r, cy), (cx, cy - r)]
        for i in range(4):
            (x0, y0), (x1, y1) = pts[i], pts[(i + 1) % 4]
            out.append(
                f'<path d="M{cx:.1f},{cy:.1f} L{x0:.1f},{y0:.1f} A{r:.1f},{r:.1f} 0 0 1 {x1:.1f},{y1:.1f} Z" '
                f'fill="{a if i % 2 == 0 else b}"/>'
            )
        out.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r:.1f}" fill="none" stroke="{INK}" stroke-width="1.6"/>')
    else:
        out.append(
            f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r:.1f}" fill="{COLORS[kind][1]}" stroke="{INK}" stroke-width="1.6"/>'
        )
    if fired:
        out.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r * 0.56:.1f}" fill="none" stroke="{INK}" stroke-width="5"/>')
        out.append(f'<circle cx="{cx:.1f}" cy="{cy:.1f}" r="{r * 0.56:.1f}" fill="none" stroke="#FFFFFF" stroke-width="2.6"/>')
    return "".join(out)


def card_svg(card_id, x, y):
    shape, colors, points = CARDS[card_id]
    out = [f'<rect x="{x}" y="{y}" width="88" height="36" rx="6" fill="#FFFFFF" stroke="#A9A398" stroke-width="1.2"/>']
    if shape == "line":
        spots = [(x + 20, y + 18), (x + 44, y + 18), (x + 68, y + 18)]
        radius = 9
    else:
        spots = [(x + 44, y + 10.5), (x + 53.5, y + 26), (x + 34.5, y + 26)]
        radius = 8
    for kind, (sx, sy) in zip(colors, spots):
        out.append(token_svg(kind, sx, sy, radius))
    out.append(
        f'<text x="{x + 98}" y="{y + 23}" font-size="14" fill="{INK}">card {card_id} · {points} pts</text>'
    )
    return "".join(out)


class Scenario:
    def __init__(self, number, title, board):
        self.number, self.title = number, title
        self.tokens, self.board, self.fired = {}, {}, set()
        self.frames = []
        self.set_board(board)

    def set_board(self, board):
        self.tokens, self.board, self.fired = {}, {}, set()
        for space, kinds in board.items():
            for kind in kinds:
                self.put(space, kind)

    def put(self, space, kind):
        assert space in SPACES, space
        name = f"t{len(self.tokens)}"
        self.tokens[name] = kind
        self.board.setdefault(space, []).append(name)
        assert len(self.board[space]) <= 3
        return name

    def top(self, space):
        return self.board[space][-1]

    def move(self, src, dst):
        assert dst in SPACES and self.board.get(src), (src, dst)
        name = self.board[src].pop()
        if not self.board[src]:
            del self.board[src]
        self.board.setdefault(dst, []).append(name)
        assert len(self.board[dst]) <= 3

    def fire(self, space):
        self.fired.add(self.top(space))

    def frame(self, label, caption, panel=(), highlight=(), arrows=()):
        self.frames.append(
            dict(
                label=label,
                caption=caption,
                panel=list(panel),
                highlight=set(highlight),
                arrows=list(arrows),
                board=copy.deepcopy(self.board),
                tokens=dict(self.tokens),
                fired=set(self.fired),
            )
        )

    def svg(self, f):
        o = [
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" '
            f'font-family="Helvetica, Arial, sans-serif">',
            "<defs>"
            f'<marker id="move" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5.5" markerHeight="5.5" orient="auto"><path d="M0,0 L10,5 L0,10 Z" fill="{INK}"/></marker>'
            f'<marker id="fire" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="5.5" markerHeight="5.5" orient="auto"><path d="M0,0 L10,5 L0,10 Z" fill="{ACCENT}"/></marker>'
            "</defs>",
            f'<rect width="{W}" height="{H}" fill="#FFFFFF"/>',
            f'<text x="28" y="36" font-size="20" font-weight="bold" fill="{INK}">G-0{self.number}: {self.title}</text>',
            f'<text x="{W - 28}" y="36" font-size="15" text-anchor="end" fill="{ACCENT}" font-weight="bold">{f["label"]}</text>',
        ]
        for q, r in SPACES:
            cx, cy = hex_center(q, r)
            pts = " ".join(
                f"{cx + (S - 2.5) * math.cos(math.radians(60 * i - 30)):.1f},{cy + (S - 2.5) * math.sin(math.radians(60 * i - 30)):.1f}"
                for i in range(6)
            )
            lit = (q, r) in f["highlight"]
            o.append(
                f'<polygon points="{pts}" fill="{"#FFF0E3" if lit else "#F6F4EF"}" '
                f'stroke="{ACCENT if lit else "#BDB7AB"}" stroke-width="{3.5 if lit else 1.3}"/>'
            )
        for q, r in SPACES:
            cx, cy = hex_center(q, r)
            stack = f["board"].get((q, r), [])
            height = len(stack)
            for i, name in enumerate(stack):
                ty = cy + 0.10 * S + (height - 1 - i) * 0.18 * S
                o.append(token_svg(f["tokens"][name], cx, ty, 0.40 * S, name in f["fired"]))
        for src, dst, kind in f["arrows"]:
            (x0, y0), (x1, y1) = hex_center(*src), hex_center(*dst)
            y0 += 0.08 * S
            y1 += 0.08 * S
            d = math.hypot(x1 - x0, y1 - y0)
            ux, uy = (x1 - x0) / d, (y1 - y0) / d
            a, b = 0.30 * S, 0.46 * S
            color = INK if kind == "move" else ACCENT
            dash = "" if kind == "move" else ' stroke-dasharray="7 5"'
            for stroke, width, marker in (("#FFFFFF", 7, ""), (color, 3.2, f' marker-end="url(#{kind})"')):
                o.append(
                    f'<line x1="{x0 + ux * a:.1f}" y1="{y0 + uy * a:.1f}" x2="{x1 - ux * b:.1f}" y2="{y1 - uy * b:.1f}" '
                    f'stroke="{stroke}" stroke-width="{width}" stroke-linecap="round"{dash if marker else ""}{marker}/>'
                )
        for q, r in SPACES:
            cx, cy = hex_center(q, r)
            halo = "#FFF0E3" if (q, r) in f["highlight"] else "#F6F4EF"
            o.append(
                f'<text x="{cx - 0.72 * S:.1f}" y="{cy - 0.38 * S:.1f}" font-size="11.5" fill="{MUTED}" '
                f'stroke="{halo}" stroke-width="3.5" stroke-linejoin="round" paint-order="stroke">{q},{r}</text>'
            )
        px, py = 548, 84
        for row in f["panel"]:
            kind, label, items = row
            o.append(f'<text x="{px}" y="{py}" font-size="14" font-weight="bold" fill="{INK}">{label}</text>')
            py += 12
            if kind == "tok":
                if not items:
                    o.append(f'<text x="{px}" y="{py + 14}" font-size="14" fill="{MUTED}">nothing</text>')
                for i, tk in enumerate(items):
                    o.append(token_svg(tk, px + 13 + i * 31, py + 12, 12))
                py += 54
            elif kind == "card":
                if not items:
                    o.append(f'<text x="{px}" y="{py + 14}" font-size="14" fill="{MUTED}">none</text>')
                    py += 34
                for card in items:
                    o.append(card_svg(card, px, py))
                    py += 43
                py += 16
            else:
                for line in items:
                    o.append(f'<text x="{px}" y="{py + 8}" font-size="14" fill="{INK}">{line}</text>')
                    py += 20
                py += 14
        o.append(f'<line x1="28" y1="{H - 88}" x2="{W - 28}" y2="{H - 88}" stroke="#DDD8CE" stroke-width="1"/>')
        for i, line in enumerate(f["caption"]):
            o.append(f'<text x="28" y="{H - 62 + i * 22}" font-size="16" fill="{INK}">{line}</text>')
        o.append(
            f'<text x="28" y="{H - 12}" font-size="11.5" fill="{MUTED}">'
            "Stacks: the top token is drawn highest. Ring = fired this turn. Solid arrow = token moved. Dashed arrow = fires."
            "</text>"
        )
        o.append("</svg>")
        return "\n".join(o)

    def write(self):
        images = []
        for f in self.frames:
            png = bytes(resvg_py.svg_to_bytes(svg_string=self.svg(f)))
            images.append(Image.open(io.BytesIO(png)).convert("RGB"))
        palette_source = Image.new("RGB", (W, H * len(images)))
        for i, im in enumerate(images):
            palette_source.paste(im, (0, i * H))
        palette = palette_source.quantize(colors=255, method=Image.Quantize.MEDIANCUT)
        frames = [im.quantize(palette=palette, dither=Image.Dither.NONE) for im in images]
        durations = [FRAME_MS] * (len(frames) - 1) + [LAST_MS]
        path = OUT / f"G-0{self.number}.gif"
        frames[0].save(path, save_all=True, append_images=frames[1:], duration=durations, loop=0, optimize=False)
        print(f"{path.relative_to(ROOT)}: {len(frames)} frames, {path.stat().st_size // 1024} KB")


def g01():
    s = Scenario(1, "Green chain into a Navy that moves an uncovered token",
                 {(1, 0): ["G"], (2, -1): ["N"], (2, -2): ["Y", "R"]})
    hold = [("tok", "P1 holds", ["G"])]
    none = [("tok", "P1 holds", [])]
    s.frame("Start", ["P1 has pulled a solid Green. (2,-2) is a stack: Yellow underneath, Red on top."], hold)
    s.put((0, 0), "G")
    s.fire((0, 0))
    s.frame("Step 1 of 4", ["P1 places the Green at (0,0) and fires it.", "Target: the Green at (1,0)."],
            none, [(0, 0), (1, 0)], [((0, 0), (1, 0), "fire")])
    s.fire((1, 0))
    s.frame("Step 2 of 4", ["The Green at (1,0) fires. Target: the Navy at (2,-1).",
                            "Not legal here: targeting the Green at (0,0), which has already fired."],
            none, [(1, 0), (2, -1)], [((1, 0), (2, -1), "fire")])
    s.fire((2, -1))
    s.move((2, -2), (1, -1))
    s.frame("Step 3 of 4", ["The Navy moves the Red from (2,-2) to (1,-1).", "This uncovers the Yellow at (2,-2)."],
            none, [(2, -2), (1, -1)], [((2, -2), (1, -1), "move")])
    s.move((2, -2), (2, -1))
    s.frame("Step 4 of 4", ["The Navy moves the uncovered Yellow from (2,-2) to (2,-1), on top of the Navy itself.",
                            "Not legal here: moving the Red again, although it is still next to the Navy."],
            none, [(2, -2), (2, -1)], [((2, -2), (2, -1), "move")])
    s.frame("Expected result", ["Fired this turn: the placed Green, the Green at (1,0), and the Navy (now under the Yellow).",
                                "The Red and the Yellow are not fired."], none)
    return s


def g02():
    s = Scenario(2, "Coin during SCORE, one token used by two cards",
                 {(-1, 0): ["R"], (0, 0): ["R"], (1, 0): ["G"], (0, -1): ["R"], (0, 1): ["N"]})

    def panel(hand, scored, coins, deck, points):
        return [("card", "P1 hand", hand), ("card", "P1 scored pile", scored),
                ("card", "Deck, from the top", deck),
                ("txt", "", [f"P1 points from cards: {points}", f"Coins: P1 {coins}, P2 3"])]

    s.frame("Start", ["P1 has finished PLAY and is in SCORE. P1 has not spent a coin this turn."],
            panel([1, 12], [], 3, [10, 33, 5], 0))
    s.frame("Step 1 of 4", ["P1 scores card 1 (red, red, green) on (-1,0), (0,0), (1,0)."],
            panel([12], [1], 3, [10, 33, 5], 2), [(-1, 0), (0, 0), (1, 0)])
    s.frame("Step 2 of 4 (draw)", ["P1 spends a coin and draws cards 10 and 33. P1 now holds 3 cards."],
            panel([12, 10, 33], [1], 2, [5], 2))
    s.frame("Step 2 of 4 (bottom)", ["P1 holds one card more than 2, so bottoms exactly one: card 33.",
                                     "Not legal here: bottoming 2 cards, or none."],
            panel([12, 10], [1], 2, [5], 2))
    s.frame("Step 3 of 4", ["P1 scores card 10 (red, red, navy) on (0,-1), (0,0), (0,1).",
                            "The Red at (0,0) is used a second time."],
            panel([12], [1, 10], 2, [5], 4), [(0, -1), (0, 0), (0, 1)])
    s.frame("Step 4 of 4", ["P1 ends scoring. REFRESH draws card 5, so P1 holds 2 cards again."],
            panel([12, 5], [1, 10], 2, [], 4))
    s.frame("Expected result", ["P1 scored cards 1 and 10 for 4 points and has 2 coins. Card 33 is the bottom card of the deck.",
                                "The board is unchanged. Card 12 could not be scored at any step."],
            panel([12, 5], [1, 10], 2, [], 4))
    return s


def g03():
    s = Scenario(3, "Sky fired with 2 tokens left in the bag", {})
    extras = ["Y", "S", "R", "N", "P", "G"]

    def panel(holds, bag, ex):
        return [("tok", "P1 holds", holds), ("tok", f"Bag ({len(bag)})", bag), ("tok", f"Extras ({len(ex)})", ex)]

    s.frame("Start", ["The bag holds 3 tokens. The 6 extras are untouched."], panel([], ["S", "R", "P"], extras))
    s.put((2, 0), "S")
    s.frame("Step 1 of 3", ["P1 pulls the Sky and places it at (2,0). The bag now holds 2 tokens."],
            panel([], ["R", "P"], extras), [(2, 0)])
    s.fire((2, 0))
    s.frame("Step 2 of 3", ["P1 fires the Sky. The bag holds fewer than 3, so the 6 extras go in.",
                            "The bag now holds 8 tokens."],
            panel([], ["R", "P", "Y", "S", "R", "N", "P", "G"], []), [(2, 0)])
    s.frame("Step 3 of 3 (pull)", ["P1 pulls 3 tokens: Yellow, Red, Green."],
            panel(["Y", "R", "G"], ["P", "S", "R", "N", "P"], []), [(2, 0)])
    s.put((2, -1), "Y")
    s.frame("Step 3 of 3 (place)", ["P1 places the Yellow at (2,-1) and returns the Red and the Green to the bag.",
                                    "Not legal here: firing the placed Yellow."],
            panel([], ["P", "S", "R", "N", "P", "R", "G"], []), [(2, -1)])
    s.frame("Expected result", ["The bag holds 7 tokens: Red 2, Purple 2, Sky 1, Navy 1, Green 1. The extras are used up.",
                                "The game ends after this turn: P1 does SCORE, then P2 gets the last chance and pulls no token."],
            panel([], ["P", "S", "R", "N", "P", "R", "G"], []))
    return s


def g04():
    s = Scenario(4, "One hybrid counts as two different colors for two cards",
                 {(-2, 0): ["Y"], (-1, 0): ["Y/R"], (0, 0): ["G", "N"], (-1, -1): ["R"], (-1, 1): ["S"]})

    def panel(hand, scored, points):
        return [("card", "P1 hand", hand), ("card", "P1 scored pile", scored),
                ("txt", "", [f"P1 points from cards: {points}"])]

    s.frame("Start", ["P1 is in SCORE. (-1,0) is a Yellow/Red hybrid.", "(0,0) is a stack: Green underneath, Navy on top."],
            panel([2, 8], [], 0))
    s.frame("Step 1 of 2", ["P1 scores card 2 (yellow, yellow, navy) on (-2,0), (-1,0), (0,0).",
                            "The hybrid counts as Yellow. The Navy on top of (0,0) counts; the Green under it does not."],
            panel([8], [2], 2), [(-2, 0), (-1, 0), (0, 0)])
    s.frame("Step 2 of 2", ["P1 scores card 8 (red, red, sky) on (-1,-1), (-1,0), (-1,1).", "The same hybrid now counts as Red."],
            panel([], [2, 8], 4), [(-1, -1), (-1, 0), (-1, 1)])
    s.frame("Expected result", ["P1 scored cards 2 and 8 for 4 points. The board is unchanged.",
                                "If (0,0) were Navy underneath and Green on top, card 2 would not match."],
            panel([], [2, 8], 4))
    return s


def g05():
    s = Scenario(5, "Yellow chain on the final turn", {})
    extras = ["Y", "S", "R", "N", "P", "G"]

    def panel(bag, ex):
        return [("tok", f"Bag ({len(bag)})", bag), ("tok", f"Extras ({len(ex)})", ex)]

    s.frame("Start", ["The bag holds 1 token, a solid Yellow. The 6 extras are untouched."], panel(["Y"], extras))
    s.put((2, 0), "Y")
    s.fire((2, 0))
    s.frame("Step 1 of 3", ["P1 pulls the Yellow. The bag is empty, so the end of the game is triggered.",
                            "P1 places it at (2,0) and fires it."], panel([], extras), [(2, 0)])
    s.put((2, -1), "Y")
    s.fire((2, -1))
    s.frame("Step 2 of 3", ["The 6 extras go in the bag. P1 pulls the Yellow among them,", "places it at (2,-1), and fires it."],
            panel(["S", "R", "N", "P", "G"], []), [(2, -1)])
    s.put((2, -2), "N")
    s.frame("Step 3 of 3", ["P1 pulls a Navy from the same bag, places it at (2,-2),", "and chooses not to fire it."],
            panel(["S", "R", "P", "G"], []), [(2, -2)])
    s.frame("Expected result", ["The bag holds 4 tokens: Sky, Red, Purple, Green. The extras are used up.",
                                "P1 does SCORE. Then P2 gets the last chance (score, spend a coin) and pulls no token. Game over."],
            panel(["S", "R", "P", "G"], []))
    return s


def g06():
    s = Scenario(6, "Fire with nothing to do", {})
    hold = lambda kinds: [("tok", "P1 holds", kinds)]
    s.frame("Part A: start", ["P1 has pulled a solid Red. (2,-2) and the three spaces next to it are empty."], hold(["R"]))
    s.put((2, -2), "R")
    s.frame("Part A: step 1 of 1", ["P1 places the Red at (2,-2). Placing is legal.",
                                    "Expected: Fire is not offered, because no token is next to the Red."],
            hold([]), [(2, -2)])
    s.set_board({(2, -2): ["G"]})
    s.frame("Part B: start", ["A new position. A Green is at (2,-2). P1 has pulled a solid Green."], hold(["G"]))
    s.put((2, -1), "G")
    s.frame("Part B: step 1 of 2", ["P1 places the Green at (2,-1).", "Fire is offered, because the Green at (2,-2) is next to it and unfired."],
            hold([]), [(2, -1)])
    s.fire((2, -1))
    s.fire((2, -2))
    s.frame("Part B: step 2 of 2", ["P1 fires it. Target: the Green at (2,-2).",
                                    "That Green has no unfired neighbour, so nothing happens."],
            hold([]), [(2, -1), (2, -2)], [((2, -1), (2, -2), "fire")])
    s.frame("Part B: expected result", ["The board is unchanged. Both Greens count as fired this turn.", "P1 moves on to SCORE."], hold([]))
    return s


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for build in (g01, g02, g03, g04, g05, g06):
        build().write()
