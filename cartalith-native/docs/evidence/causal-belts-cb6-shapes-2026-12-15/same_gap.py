"""Do the rivers hold still between map resolutions (Ruling KS (c))? Two questions, kept apart.

    python same_gap.py <stem> <arm>

1. `flow`: the same folds put on cells twice as wide, their synclines filled again: the share of the rivers of
   1 000 km2 or more that leave within 10 km of where they leave on the fine grid. `../causal-belts-cb5-o8-2026-12-15/grid.py`'s
   question and numbers.
2. `folds`: the folds PLACED again from the coarse grid's own envelope: the share of fold cells both fields agree on
   (intersection over union of the cells over a fifth of the fold field's top), and the same share for the rivers.
"""
import json
import sys
from types import SimpleNamespace

import numpy as np

import fast
import flank
from fast import o8, p1
from folds import build, stage3
from pattern import coarse

NEAR_KM = 10.0  # grid.py's


def ways_out(w, S, belt):
    """(x km, y km, area) of every river over 1 000 km2 that leaves the belt."""
    paths, _, acc = o8.emergent(w, S, belt, np.zeros(S.size, bool))
    gw = S.shape[1]
    return np.array([((p[-1] % gw + 0.5) * w.c, (p[-1] // gw + 0.5) * w.c, acc.ravel()[p[-1]]) for p in paths])


def half(w):
    """The world on cells twice as wide."""
    f = {k: coarse(getattr(w, k).astype(float), 2, False) for k in ("E", "tc", "noise")}
    pick = {k: getattr(w, k)[: 2 * f["E"].shape[0]: 2, : 2 * f["E"].shape[1]: 2] for k in ("zone", "col", "zones")}
    sea = coarse((w.S3 < 0).astype(float), 2, False) > 0.5
    S3 = np.where(sea, -50.0, np.maximum(coarse(np.where(w.S3 < 0, 0.0, w.S3), 2, False), 0.5))
    return SimpleNamespace(c=2 * w.c, wrap=w.wrap, seed=w.seed, S3=S3, d=w.d, stem=w.stem, js=w.js, **f, **pick)


def same(a, b):
    """Share of rivers `a` with one of `b` within NEAR_KM, by count and by area."""
    hit = np.hypot(a[:, None, 0] - b[None, :, 0], a[:, None, 1] - b[None, :, 1]).min(1) <= NEAR_KM
    return [len(a), len(b), round(float(hit.mean()), 2), round(float(a[hit, 2].sum() / a[:, 2].sum()), 2)]


def main(stem, arm):
    """One world."""
    w = stage3(stem)
    g = flank.geometry(w, w.S3)
    S, fold, *_ = build(w, g, arm)
    w2 = half(w)
    gf = {k: g[k] for k in ("m", "s", "d", "rel", "wfd", "normal")}
    # the margins are the same lines on both grids: each coarse cell takes its fine cell's reading
    keep = (g["cy"] % 2 == 0) & (g["cx"] % 2 == 0) & (g["cy"] // 2 < w2.E.shape[0]) & (g["cx"] // 2 < w2.E.shape[1])
    g2 = dict(cy=g["cy"][keep] // 2, cx=g["cx"][keep] // 2, **{k: v[keep] for k, v in gf.items()})
    none = np.zeros(w2.E.shape, bool)
    f1 = coarse(fold, 2, False)
    Sa = o8.syncline_fill(w2, np.where(w2.S3 < 0, w2.S3, w2.S3 + f1), none)
    Sb, f2, *_ = build(w2, g2, arm)
    r = ways_out(w, S, (w.E > p1.E_TOE_M) & (w.S3 >= 0))
    b2 = (w2.E > p1.E_TOE_M) & (w2.S3 >= 0)
    t = 0.2 * np.percentile(f1[f1 > 0], 99)
    print(json.dumps(dict(world=stem.replace("_c0+nf", ""), arm=arm, flow=same(r, ways_out(w2, Sa, b2)), folds=same(r, ways_out(w2, Sb, b2)),
                          fold_cells=round(float(((f1 > t) & (f2 > t)).sum() / ((f1 > t) | (f2 > t)).sum()), 2))), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:3])
