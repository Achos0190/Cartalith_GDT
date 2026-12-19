"""Bar CB-F2 on an arm's fold axes: the share of axis points within 35 degrees of the smoothed strike (`folds.strike`, the
design's own field before any `wob` turn), and closed crest loops (`folds.rings`). Also CB-F1 (folds where `E` is 0) and
CB-C2 (b) (folds over 0.8 of `E`).

    python f2.py <stem> <arm> [<arm>...]
"""
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import k6  # noqa: E402
import folds  # noqa: E402

got = {}


def recorder(f):
    """`f` with its return value kept in `got`."""
    def run(*a):
        got["axes"] = f(*a)
        return got["axes"]
    return run


folds._place = k6._ORIG_PLACE = recorder(folds._place)
k6._place2 = recorder(k6._place2)


def main(stem, *arms):
    w = folds.stage3(stem)
    g0 = k6.hov.flank.geometry(w, w.S3)
    tx, ty = k6._ORIG_STRIKE(w, g0, 1)
    for arm in arms:
        got.clear()
        S, fold, _ = k6.build(w, g0, arm)
        X, Y, T, F = got["axes"]
        o = np.lexsort((T, F))
        X, Y, T, F = X[o], Y[o], T[o], F[o]
        same = F[1:] == F[:-1]
        dx, dy = np.diff(X)[same], np.diff(Y)[same]
        n = np.hypot(dx, dy)
        i, j = (X[1:][same] / w.c).astype(int).clip(0, w.E.shape[1] - 1), (Y[1:][same] / w.c).astype(int).clip(0, w.E.shape[0] - 1)
        cos = np.abs(dx * tx[j, i] + dy * ty[j, i]) / np.maximum(n, 1e-9)
        share = float((cos >= np.cos(np.radians(35))).mean())
        print(stem.replace("_c0+nf", ""), arm, "CB-F2 within 35 deg:", round(share, 3), "rings:", folds.rings(*got["axes"]),
              "CB-F1 cells:", int(((w.E <= 0) & (fold > 0)).sum()), "over 0.8 E:", int((fold > 0.8 * np.maximum(w.E, 0) + 1e-6).sum()), flush=True)


if __name__ == "__main__":
    main(sys.argv[1], *sys.argv[2:])
