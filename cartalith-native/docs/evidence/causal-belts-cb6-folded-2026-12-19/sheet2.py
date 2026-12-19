"""Sheets for this folder (the committed renderer, `causal-belts-cb6-shapes-2026-12-15/frames.py`; rivers of 60, 200 and
1 000 km2, pale to dark): x1 and an x4 window, with and without rivers, one column an arm.

    python sheet2.py <name> <stem> <y,x> <arm> [<arm>...]     # writes frames/<name>.jpg
"""
import os
import sys

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hk  # noqa: E402,F401  (puts the earlier folders on the path)
import frames  # noqa: E402


def main(name, stem, at, *arms):
    """One world's sheet."""
    tag = stem.replace("_c0+nf", "")
    c = float(tag[6:].split("_")[0]) / 2048
    S = {a: frames.surface(stem, a) for a in arms}
    gh, gw = S[arms[0]][0].shape
    y, x = (int(v) for v in at.split(","))
    rows = []
    for win, z in (((0, gh, 0, gw), "x1"), ((y, y + gh // 4, x, x + gw // 4), "x4")):
        for riv in (False, True):
            rows.append([frames.tile(frames.panel(v[0], c, win, riv), f"{tag} {a}, {z}" + (", rivers" if riv else "")) for a, v in S.items()])
    W = sum(t.width + 6 for t in rows[0])
    im = Image.new("RGB", (W, sum(r[0].height + 6 for r in rows)), "white")
    yy = 0
    for r in rows:
        for i, t in enumerate(r):
            im.paste(t, (i * (t.width + 6), yy))
        yy += r[0].height + 6
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    im.save(f"{HERE}/frames/{name}.jpg", quality=70, optimize=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
