"""Sheets for this folder, drawn by the committed renderer (`causal-belts-cb6-shapes-2026-12-15/frames.py`'s `panel`
and `tile`; rivers of 60, 200 and 1 000 km2, pale to dark).

    python sheet.py real <real dir>                      # frames/real_bare_flanks.jpg: the three bare flanks, rivers
    python sheet.py <stem> <arm> <arm> ... [--at y,x]    # frames/<world>.jpg: x1 and x4 with rivers, one column an arm

The x4 window is the quarter-width one with the most fold relief of the last arm unless `--at` gives its corner.
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-shapes-2026-12-15"))
import hov  # noqa: E402
import frames  # noqa: E402
from pattern import CELL_KM, coarse  # noqa: E402


def save(rows, name):
    """Rows of tiles into frames/<name>.jpg."""
    W = max(sum(t.width + 6 for t in r) for r in rows)
    im = Image.new("RGB", (W, sum(max(t.height for t in r) + 6 for r in rows)), "white")
    y = 0
    for r in rows:
        x = 0
        for t in r:
            im.paste(t, (x, y))
            x += t.width + 6
        y += max(t.height for t in r) + 6
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    im.save(f"{HERE}/frames/{name}.jpg", quality=70, optimize=True)


def real(d):
    """The three bare flanks with their front (magenta) and divide (cyan), and their rivers."""
    import json
    bl = json.load(open(f"{d}/bare_lines.json"))
    rows = []
    for name, label in (("peru_pacific", "Peru, Pacific side"), ("sierra_west", "Sierra Nevada, west side"), ("chile_central", "Central Chile, Andean flank")):
        h = coarse(np.nan_to_num(np.load(f"{d}/real_{name}.npy").astype(float)), 4, True)
        win = (0, h.shape[0], 0, h.shape[1])
        a = frames.tile(frames.panel(h, CELL_KM, win), f"{label} (real, 800 x 512 km, sea side up)")
        b = frames.tile(frames.panel(h, CELL_KM, win, True), "the same, rivers")
        k = frames.TILE / h.shape[1]
        for t in (a, b):
            dr = ImageDraw.Draw(t)
            f, v = bl[name]
            dr.line([(x * k, y * k) for x, y in f], fill=(255, 0, 255), width=2)
            dr.line([(x * k, y * k) for x, y in v], fill=(0, 255, 255), width=2)
        rows.append([a, b])
    save(rows, "real_bare_flanks")


def world(stem, *arms):
    """One world's sheet: x1 and x4, with and without rivers, one column an arm."""
    arms = list(arms)
    at = None
    if "--at" in arms:
        i = arms.index("--at")
        at = tuple(int(v) for v in arms[i + 1].split(","))
        del arms[i:i + 2]
    tag = stem.replace("_c0+nf", "")
    c = float(tag[6:].split("_")[0]) / 2048
    S = {a: frames.surface(stem, a) for a in arms}
    gh, gw = S[arms[0]][0].shape
    y, x = at or frames.busiest(S[arms[-1]][1], gh, gw)
    rows = []
    for win, z in (((0, gh, 0, gw), "x1"), ((y, y + gh // 4, x, x + gw // 4), "x4")):
        for riv in (False, True):
            rows.append([frames.tile(frames.panel(v[0], c, win, riv), f"{tag} {a}, {z}" + (", rivers" if riv else "")) for a, v in S.items()])
    save(rows, tag + ("" if at is None else f"_{y}_{x}"))
    print(tag, "x4 at", y, x, flush=True)


if __name__ == "__main__":
    real(sys.argv[2]) if sys.argv[1] == "real" else world(*sys.argv[1:])
