"""A stand-in for CB-8: the engine's own belt dissection, in Python, on a stage-5 surface.

    python erode.py <stem> <arm> [<arm>...]     # reads f6_<stem>_<arm>.npz, saves the eroded one as arm `<arm>~e`

Why: most of a belt carries no folds (its core, its forearc), and there a stage-5 surface is the smooth envelope, whose
rivers run side by side whatever the folds do. This asks whether that comb lives through the erosion the engine runs
anyway. `cartalith-engine::orogen_dissect` with `OrogenTuning`'s defaults (k 0.03, m 0.5, 24 steps, routing rebuilt each
4, areas and lengths in cells, no rock, no deposition); cells under 10 m of envelope and the sea are pinned. It is not
CB-8: no rock contrast, no rainfall, one pass. Must never be read as a bar's result; README section 6 says what it is for.
"""
import json
import sys

import numpy as np
from numba import njit

import fast
from fast import p1, p2, sd

K, M, STEPS, EVERY = 0.03, 0.5, 24, 4   # OrogenTuning: dissect_k, the kernel's m, dissect_iters, dissect_refresh


@njit(cache=True)
def _incise(h, order, rec, acc, pinned, gw, steps):
    """The kernel's implicit step, downstream first."""
    for _ in range(steps):
        for i in order:
            r = rec[i]
            if r < 0 or pinned[i]:
                continue
            far = 1.0 if (i // gw == r // gw or i % gw == r % gw) else 1.4142135623730951
            c = K * acc[i] ** M / far
            h[i] = (h[i] + c * h[r]) / (1 + c)
    return h


def dissect(w, S):
    """The surface after the stand-in."""
    h, sea = S.ravel().copy(), (w.S3 < 0)
    pinned = ((w.E <= p1.E_TOE_M) | sea).ravel()
    for _ in range(STEPS // EVERY):
        F, acc, (order, rec) = fast.flood(h.reshape(S.shape), sea, w.wrap, 1.0)
        down, _ = p2.d8(F, ~sea, w.wrap, 1.0)            # the steepest fall on the filled surface; the flood's own way on a flat
        rec = np.where(down.ravel() >= 0, down.ravel(), rec)
        h = _incise(h, order, rec, p1_area(order, rec), pinned, S.shape[1], EVERY)
    return h.reshape(S.shape)


@njit(cache=True)
def p1_area(order, rec):
    """Upstream cells of each cell along `rec`, in the flood's order."""
    a = np.ones(len(rec))
    for i in order[::-1]:
        if rec[i] >= 0:
            a[rec[i]] += a[i]
    return a


def main(stem, *arms):
    """Erodes each arm."""
    from folds import stage3
    w = stage3(stem)
    for a in arms:
        z = np.load(f"{sd.OUT}/f6_{stem}_{a}.npz")
        S = z["S"].astype(float)
        out = dissect(w, S)
        np.savez_compressed(f"{sd.OUT}/f6_{stem}_{a}~e.npz", S=out.astype(np.float32), fold=z["fold"], S3=z["S3"])
        cut = (S - out)[(w.E > p1.E_TOE_M) & (w.S3 >= 0)]
        print(json.dumps(dict(world=stem, arm=a, cut_p50_p90=[round(float(v)) for v in np.percentile(cut, (50, 90))])), flush=True)


if __name__ == "__main__":
    main(sys.argv[1], *sys.argv[2:])
