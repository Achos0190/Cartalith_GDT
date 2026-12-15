"""Does a coarser grid choose the same gaps? The rivers of arm A are found by plain D8, which section 11's placed trunks
never needed: those are lines in kilometres and any grid draws the same ones. Here the same folded ground is put on
cells twice as wide, its synclines are filled and its rivers found again.

    python grid.py <stem>      # reads the arrays `o8.py <stem> 0` saved

Prints how many of the rivers that leave the belt with 1 000 km2 or more on the fine grid have one within 10 km on the
coarse grid, by count and by area. The folds are the same field on both, so only the flow's own dependence is read.
"""
import json
import sys
from types import SimpleNamespace

import numpy as np

from o8 import OUT, TRUNK_KM2, World, emergent, syncline_fill
from pattern import coarse

NEAR_KM = 10.0  # about one fold spacing: the same gap, not the next one (judgement)


def ways_out(w, folds, belt):
    """(x km, y km, area) of every river over 1 000 km2 that leaves the belt on the filled folds."""
    S = syncline_fill(w, folds, np.zeros(folds.shape, bool))
    paths, _, acc = emergent(w, S, belt, np.zeros(S.size, bool))
    gw = S.shape[1]
    return np.array([((p[-1] % gw + 0.5) * w.c, (p[-1] // gw + 0.5) * w.c, acc.ravel()[p[-1]]) for p in paths])


def main(stem):
    """One world: the fine grid's rivers against the coarse grid's."""
    w = World(stem)
    z = np.load(f"{OUT}/o8_{stem}_0.00.npz")
    folds, belt = z["folds"], z["belt"]
    sea = coarse((z["S3"] < 0).astype(float), 2, False) > 0.5
    f2 = np.where(sea, -50.0, np.maximum(coarse(np.where(z["S3"] < 0, 0.0, folds), 2, False), 0.5))
    w2 = SimpleNamespace(c=2 * w.c, wrap=w.wrap, noise=coarse(w.noise, 2, False), zone=w.zone[: 2 * f2.shape[0]: 2, : 2 * f2.shape[1]: 2])
    a, b = ways_out(w, folds, belt), ways_out(w2, f2, (coarse(belt.astype(float), 2, False) > 0.5) & ~sea)
    hit = np.hypot(a[:, None, 0] - b[None, :, 0], a[:, None, 1] - b[None, :, 1]).min(1) <= NEAR_KM
    print(json.dumps(dict(world=stem.replace("_c0+nf", ""), rivers=len(a), rivers_coarse=len(b), same_gap=round(float(hit.mean()), 2),
                          same_gap_by_area=round(float(a[hit, 2].sum() / a[:, 2].sum()), 2), over_km2=TRUNK_KM2)), flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
