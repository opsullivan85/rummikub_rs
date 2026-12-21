# /// script
# dependencies = ["matplotlib"]
# ///
"""Draws the example turn in website/turn.txt (from `cargo run --release --example website`) as tiles.

    uv run website/render_turn.py    # writes website/out/turn.png
"""

from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt
from matplotlib.patches import FancyArrowPatch, FancyBboxPatch

HERE = Path(__file__).resolve().parent
INK = {"Blue": "#2f6fd6", "Red": "#d33b3b", "Yellow": "#d99a00", "Black": "#222228"}
MUTED, HAND = "#6b6b78", "#4b45d6"
W, H, GAP, ROW = 0.8, 1.05, 0.12, 1.45


def parse() -> dict[str, list[list[tuple[str, int]]]]:
    out, cur = {}, None
    for line in (HERE / "turn.txt").read_text().splitlines():
        if line.startswith("# "):
            cur = out.setdefault(line[2:], [])
        elif line.strip():
            cur.append([(t.rstrip("0123456789"), int(t[len(t.rstrip("0123456789")):])) for t in line.split()])
    return out


def tile(ax, x, y, color, num, edge="#c9c2ad", lw=1.2):
    ax.add_patch(FancyBboxPatch((x, y), W, H, boxstyle="round,pad=0,rounding_size=0.12", fc="#fbf6e9", ec=edge, lw=lw))
    ax.text(x + W / 2, y + H * 0.56, str(num), ha="center", va="center", fontsize=17, fontweight="bold", color=INK[color])
    ax.add_patch(plt.Circle((x + W / 2, y + H * 0.2), 0.06, color=INK[color]))


def main() -> None:
    turn = parse()
    hand = {t for play in turn["hand"] for t in play}
    before_tiles = {t for play in turn["before"] for t in play}
    after = sorted(turn["after"], key=lambda p: (len(p) < 4, p))  # stable, readable order
    fig, ax = plt.subplots(figsize=(12, 6.2))
    col2 = 7.6

    def column(x0, plays, title, mark):
        ax.text(x0, 0.75, title, fontsize=13, color=MUTED, fontweight="bold")
        for r, play in enumerate(plays):
            y = -r * ROW - H
            for c, t in enumerate(play):
                tile(ax, x0 + c * (W + GAP), y, *t, **mark(play, t))

    column(0, turn["before"], "Board", lambda p, t: {})
    for c, t in enumerate(turn["hand"][0]):
        tile(ax, 0 + c * (W + GAP), -len(turn["before"]) * ROW - H - 0.55, *t, edge=HAND, lw=2.4)
    ax.text(2 * (W + GAP) + 0.1, -len(turn["before"]) * ROW - H / 2 - 0.55, "in hand", va="center", color=HAND, fontsize=12)


    def mark_after(play, t):
        if t in hand:
            return {"edge": HAND, "lw": 2.4}
        if any(x in hand for x in play):  # a board tile pulled into the new run
            return {"edge": "#e8a33d", "lw": 2.4}
        return {}

    column(col2, after, "After the solver rearranges", mark_after)
    ax.add_patch(FancyArrowPatch((5.3, -2.6), (7.2, -2.6), arrowstyle="-|>", mutation_scale=22, color=MUTED, lw=1.6))
    ax.set_xlim(-0.3, col2 + 5 * (W + GAP) + 0.2)
    ax.set_ylim(-len(after) * ROW - 0.4, 1.3)
    ax.set_aspect("equal")
    ax.axis("off")
    fig.tight_layout()
    (HERE / "out").mkdir(exist_ok=True)
    fig.savefig(HERE / "out" / "turn.png", dpi=150, facecolor="white")


if __name__ == "__main__":
    plt.rcParams["font.family"] = "DejaVu Sans"
    main()
