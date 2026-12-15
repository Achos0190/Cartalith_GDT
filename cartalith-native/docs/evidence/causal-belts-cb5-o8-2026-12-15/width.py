"""Is the belt's water gathered less where the belt is narrow? `pattern.py`'s "gathered" share, split by the belt's
front-to-divide distance.

    python width.py <stem>      # reads the arrays `o8.py <stem> 0` saved

Prints, for each width class in km: the belt area in it (km2, only where run 3's strips give a width) and the share of
that area whose water reaches a river over 1 000 km2 before it leaves the belt.
"""
import json
import sys

import numpy as np

from o8 import OUT, World, graded_fill, p1, p2
from pattern import CELL_KM, RIVER_KM2, measure

CLASSES = ((0, 50), (50, 100), (100, 150), (150, 1000))


def main(stem):
    """One 3 200 km world (already on the common 1.5625 km grid)."""
    w = World(stem)
    z = np.load(f"{OUT}/o8_{stem}_0.00.npz")
    S3, sea = z["S3"], z["S3"] < 0
    h = np.where(sea, -50.0, np.maximum(z["S5"], 0.5))
    mask, _ = measure.belt_mask(measure.residual(h, CELL_KM), h, CELL_KM)
    trs, own, _ = p1.trunks(w.d, w.stem, w.js, S3, w.E, w.zone, S3, ~sea, w.wrap, w.seed)
    wide = np.where(own >= 0, np.array([t["wfd"] for t in trs])[np.maximum(own, 0)], np.nan)
    rec, acc = p2.d8(graded_fill(h, sea, False, CELL_KM, np.full(h.shape, 0.02), np.zeros(h.shape)), sea, False, CELL_KM ** 2)
    hit = np.where((acc.ravel() >= RIVER_KM2) & mask.ravel(), 1, -1)
    got = p2.first_course(np.where(mask.ravel(), rec, -1), hit).reshape(h.shape) == 1
    out = {}
    for lo, hi in CLASSES:
        q = mask & (wide >= lo) & (wide < hi)
        if q.any():
            out[f"{lo}-{hi}"] = [round(q.sum() * CELL_KM ** 2), round(float(got[q].mean()), 2)]
    print(json.dumps(dict(world=stem.replace("_c0+nf", ""), **out)), flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
