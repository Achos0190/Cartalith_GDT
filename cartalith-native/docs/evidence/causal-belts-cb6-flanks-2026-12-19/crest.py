"""How much real crests and flanks rise and fall along strike, for the envelope's highs and lows (study section 11.10,
open item 1).

    python crest.py <dir>        # the nine real windows of hov.py; one JSON line each

Along the hand-placed or automatic divide of each window (`hov.py`), and along lines a quarter and a half of the way
to the front, the 1.5625 km heights smoothed at `SMOOTH_KM` (the envelope's own scale in the prototype, `folds.strike`'s
8 km) are sampled each cell. Each profile is detrended by a `TREND_KM` running mean. Printed: the relative amplitude
(the standard deviation over the trend, times the square root of 2, the amplitude of a sine with that spread), and the
spacing of the lows (the mean distance between minima that stand lower than both neighbouring maxima by half a standard
deviation). Measurement only: nothing here is a constant until section 11.10 takes it, with this file as its source.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

import hov
from hov import CELL_KM, coarse, flank

SMOOTH_KM = 8.0
TREND_KM = 250.0
CREST_KM = 8.0      # the crest is the highest smoothed ground within this of the divide


def along(line, step=1.0):
    """Points every `step` cells along a polyline, with the unit normal at each."""
    p = np.array(line, float)
    seg = np.diff(p, axis=0)
    L = np.hypot(*seg.T)
    s = np.concatenate([[0], np.cumsum(L)])
    t = np.arange(0, s[-1], step)
    x, y = np.interp(t, s, p[:, 0]), np.interp(t, s, p[:, 1])
    k = np.clip(np.searchsorted(s, t, side="right") - 1, 0, len(seg) - 1)
    u = seg[k] / L[k, None]
    return np.stack([x, y], 1), np.stack([-u[:, 1], u[:, 0]], 1)


def lows(v, sd):
    """Mean spacing in samples of minima at least `sd / 2` below the maxima either side; None under three."""
    mins = []
    for i in range(1, len(v) - 1):
        if v[i] <= v[i - 1] and v[i] < v[i + 1]:
            left, right = v[:i].max(initial=-np.inf), v[i + 1:].max(initial=-np.inf)
            lo = max(0, i - 60)
            hi = min(len(v), i + 61)
            if v[lo:i].max(initial=-np.inf) - v[i] > sd / 2 and v[i + 1:hi].max(initial=-np.inf) - v[i] > sd / 2:
                mins.append(i)
    return float(np.diff(mins).mean()) if len(mins) >= 3 else None


def profile(hs, pts):
    """Smoothed height at points (bilinear)."""
    return ndi.map_coordinates(hs, [pts[:, 1], pts[:, 0]], order=1, mode="nearest")


def main(d):
    bl = json.load(open(f"{d}/bare_lines.json"))
    todo = dict(flank.REAL, **{k: tuple(v) for k, v in bl.items()})
    for name, (front, divide) in todo.items():
        h = coarse(np.nan_to_num(np.load(f"{d}/real_{name.replace('alps_south', 'alps_jura')}.npy").astype(float)), 4, True)
        hs = ndi.gaussian_filter(np.maximum(h, 0), SMOOTH_KM / CELL_KM)
        top = ndi.maximum_filter(hs, size=2 * int(CREST_KM / CELL_KM) + 1)
        pts, nrm = along(divide)
        fd = np.array(front, float)
        out = dict(name=name)
        for label, share in (("crest", 0.0), ("quarter", 0.25), ("half", 0.5)):
            dist, _, _ = flank.line_at(front, pts)
            side = np.sign(((fd.mean(0) - pts) * nrm).sum(1).mean())
            q = pts + side * nrm * (share * dist)[:, None]
            ok = (q[:, 0] >= 0) & (q[:, 0] < h.shape[1] - 1) & (q[:, 1] >= 0) & (q[:, 1] < h.shape[0] - 1)
            v = profile(top if share == 0 else hs, q[ok])
            trend = ndi.uniform_filter1d(v, int(TREND_KM / CELL_KM), mode="nearest")
            r = v - trend
            out[label] = dict(amp=round(float(np.sqrt(2) * r.std() / max(trend.mean(), 1)), 3), metres=round(float(np.sqrt(2) * r.std())),
                              mean_m=round(float(trend.mean())), lows_km=None if (s := lows(v, r.std())) is None else round(s * CELL_KM, 1))
        print(json.dumps(out), flush=True)


if __name__ == "__main__":
    main(sys.argv[1])
