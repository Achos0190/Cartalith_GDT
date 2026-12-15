"""One sheet per world: the committed prototype, the new folds, and the new folds after the dissection stand-in.

    python frames.py <stem> <real dir> <before arm> <after arm> [y0,x0]     # writes frames/<world>.jpg

Rows: the two real belts at the x4 window's width; the whole map (x1); the x4 window. The x4 window is the quarter-width
one that holds the most fold relief of the new arm, so no one chose it, unless its top-left cell is given (3 200 km
31337: 150,820, the flank the owner's comb is on). Renderer and river colours are
`../causal-belts-cb5-o8-2026-12-15/sheets.py`'s (60, 200 and 1 000 km2, pale to dark).
"""
import importlib.util
import os
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi

import fast
from fast import sd
from pattern import CELL_KM, coarse

_s = importlib.util.spec_from_file_location("o8sheets", os.path.join(fast.HERE, "..", "causal-belts-cb5-o8-2026-12-15", "sheets.py"))
_m = importlib.util.module_from_spec(_s)
_s.loader.exec_module(_m)   # by path: the study's tools folder has a `sheets.py` too
panel = _m.panel
TILE = 900                  # pixels across one tile


def tile(rgb, label):
    """One picture, TILE wide, with its label."""
    im = Image.fromarray(np.asarray(rgb).clip(0, 255).astype(np.uint8))
    k = TILE / im.width
    im = im.resize((TILE, round(im.height * k)), Image.LANCZOS if k < 1 else Image.NEAREST)
    d = ImageDraw.Draw(im)
    d.rectangle((0, 0, 7 * len(label) + 8, 16), fill=(0, 0, 0))
    d.text((4, 2), label, fill=(255, 255, 255))
    return im


def surface(stem, arm):
    """(height with the sea at -50 m, fold metres) of one saved arm."""
    z = np.load(f"{sd.OUT}/f6_{stem}_{arm}.npz")
    return np.where(z["S3"] < 0, -50.0, np.maximum(z["S"], 0.5)).astype(float), z["fold"]


def busiest(fold, gh, gw):
    """Top-left cell of the quarter-width window with the most fold relief."""
    h, w = gh // 4, gw // 4
    s = ndi.uniform_filter(np.maximum(fold, 0).astype(float), (h, w), mode="constant")
    y, x = np.unravel_index(int(s.argmax()), s.shape)
    return int(np.clip(y - h // 2, 0, gh - h)), int(np.clip(x - w // 2, 0, gw - w))


def main(stem, real, before, after, corner=None, out="frames"):
    """The sheet."""
    tag = stem.replace("_c0+nf", "")
    km = float(tag[6:].split("_")[0])
    c = km / 2048
    S = {k: surface(stem, a) for k, a in (("before", before), ("new folds", after), ("new folds, dissected (stand-in)", after + "~e"))}
    gh, gw = S["before"][0].shape
    y, x = (int(v) for v in corner.split(",")) if corner else busiest(S["new folds"][1], gh, gw)
    near = (y, y + gh // 4, x, x + gw // 4)
    rows = [[]]
    n = min(512, round(km / 4 / CELL_KM))
    for name, label in (("zagros", "Zagros"), ("valley_ridge", "Valley and Ridge")):
        h = coarse(np.nan_to_num(np.load(f"{real}/real_{name}.npy").astype(float)), 4, True)
        j, i = (h.shape[0] - n * gh // gw) // 2, (h.shape[1] - n) // 2
        w = (max(j, 0), min(max(j, 0) + n * gh // gw, h.shape[0]), i, i + n)
        rows[0] += [tile(panel(h, CELL_KM, w), f"{label} (real), {n * CELL_KM:.0f} km"), tile(panel(h, CELL_KM, w, True), "the same, rivers")]
    for win, z in (((0, gh, 0, gw), "x1"), (near, "x4")):
        for riv in (False, True):
            rows.append([tile(panel(v[0], c, win, riv), f"{tag} {k}, {z}" + (", rivers" if riv else "")) for k, v in S.items()])
    W = TILE * max(len(r) for r in rows) + 6 * max(len(r) for r in rows)
    im = Image.new("RGB", (W, sum(max(t.height for t in r) + 6 for r in rows)), "white")
    yy = 0
    for r in rows:
        for i, t in enumerate(r):
            im.paste(t, (i * (TILE + 6), yy))
        yy += max(t.height for t in r) + 6
    os.makedirs(f"{fast.HERE}/{out}", exist_ok=True)
    im.save(f"{fast.HERE}/{out}/{tag}.jpg", quality=68, optimize=True)
    print(tag, "x4 window at", y, x, flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
