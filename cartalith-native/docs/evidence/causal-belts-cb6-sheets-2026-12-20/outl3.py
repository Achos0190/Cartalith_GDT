"""Outlet maps (round 4's `outl.py`, written to this folder's `frames`) for several saved surfaces of one flank, side by
side in one picture: `frames/<name>.png`.

    python outl3.py <name> <stem> <flank> <y0,y1,x0,x1> <saved>...
"""
import os
import sys

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-folded-2026-12-19"))
import outl  # noqa: E402

outl.HERE = HERE


def main(name, stem, fk, box, *saved):
    tag = stem.replace("_c0+nf", "")
    ims = []
    for s in saved:
        outl.main(stem, s, fk, box)
        f = f"{HERE}/frames/outlets_{tag}_{s}_{fk}.png"
        ims.append(Image.open(f).convert("RGB"))
        os.remove(f)
    W = sum(i.width + 6 for i in ims)
    out = Image.new("RGB", (W, max(i.height for i in ims)), "white")
    x = 0
    for i in ims:
        out.paste(i, (x, 0))
        x += i.width + 6
    out.save(f"{HERE}/frames/{name}.png", optimize=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
