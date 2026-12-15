"""The river comb, read flank by flank (bar CB-R2, Ruling KS (e)), on the prototype's worlds and on real belts by one code.

    python flank.py real <dir>                 # the real belts (real_<name>.npy: the study's fetch.py and dem.window)
    python flank.py <stem> <npz> [<array>]     # one saved surface; the array defaults to `S`

A flank is one side of the drainage divide along one margin. CB-R2 (section 11.5, unchanged): the front-to-divide
distance over the distance from an outlet to the nearest other outlet of the same flank, median, where at least 8
rivers of 1 000 km2 or more leave the flank. Two readings are printed beside it:
- `worst8`: the same median over the worst eight neighbouring outlets, because a long flank can hide a local comb;
- `mean`: the front-to-divide distance over the MEAN spacing of those eight (and of the flank), which chance cannot
  double: outlets spaced by pure chance stand half a mean spacing from their nearest neighbour.

The committed prototype's reader (`o8.hovius`) took the side of the MARGIN, not of the divide. On an ocean-continent
margin the divide stands 160 km inland, so both flanks fell in one group and the comb of seed 31337 had no row.
"""
import json
import sys

import numpy as np
from scipy import ndimage as ndi
from scipy.spatial import cKDTree

import fast
from fast import o8, p1, p2, sd
from pattern import CELL_KM, coarse

BIN_KM = 50.0     # arc length of one station along a margin: run 1's (cb5_proto.trunks)
MIN_OUTLETS = 8   # CB-R2's own rule
GAP_KM = 10.0     # rivers that leave within this of a larger one use the same gap (`grid.py`'s NEAR_KM): the Susquehanna
                  # takes two side streams right at Blue Mountain, and read as three outlets it alone puts the Valley
                  # and Ridge at 12.5. A comb's teeth stand 15-30 km apart, so this rule cannot hide one
LIMIT = (1.91, 2.23)  # CB-R2's band, Hovius 1996

# Real belts: the mountain front and the main divide of one flank, hand-placed on the 800 x 512 km windows' hillshade
# with rivers (cells of 1.5625 km, x then y), as the study placed its belt lines (`belts.AXES`).
REAL = {
    "zagros": ([(100, 72), (125, 100), (150, 150), (172, 215), (222, 243), (270, 284), (310, 306), (372, 318), (420, 312)],
               [(215, 0), (262, 60), (300, 92), (340, 128), (392, 168), (470, 190), (511, 196)]),
    "valley_ridge": ([(385, 70), (348, 118), (318, 160), (290, 196), (262, 232), (232, 262), (205, 300), (195, 326)],
                     [(330, 40), (262, 92), (205, 110), (165, 160), (140, 215), (112, 262), (80, 326)]),
    "himalaya": ([(0, 100), (60, 130), (140, 172), (215, 196), (300, 205), (355, 228), (400, 246), (511, 252)],
                 [(0, 2), (100, 25), (200, 48), (290, 95), (330, 130), (420, 150), (511, 168)]),
    "alps_south": ([(195, 262), (205, 235), (240, 208), (290, 205), (350, 222), (385, 205), (430, 190), (475, 180)],
                   [(140, 262), (150, 220), (215, 185), (270, 165), (330, 150), (400, 120), (470, 100)]),
    "andes_bolivia": ([(330, 0), (395, 60), (412, 120), (414, 200), (412, 326)],
                      [(165, 0), (185, 60), (190, 140), (200, 220), (185, 326)]),
    "rockies_canada": ([(185, 0), (240, 60), (262, 110), (300, 160), (322, 220), (330, 326)],
                       [(105, 0), (150, 45), (185, 95), (215, 150), (250, 215), (290, 326)]),
}


def geometry(w, S3):
    """The belt's cells against their nearest margin: piece, arc length `s`, distance from the divide `rel` (signed),
    the flank's front-to-divide distance `wfd`, all in km. Run 1's own rules (`cb5_proto.trunks`): the divide is where
    the envelope's top tenth lies in a 50 km station, the front the 98th percentile of the distance from it."""
    c, gw = w.c, S3.shape[1]
    ms = p1.margins(w.d, w.stem, w.js, w.wrap)
    belt = (w.E > p1.E_MIN_M) & (S3 >= 0)
    if not ms or not belt.any():
        return None
    P, N = np.concatenate([m["p"] for m in ms]), np.concatenate([m["n"] for m in ms])
    piece, arc = np.concatenate([np.full(len(m["p"]), k) for k, m in enumerate(ms)]), np.concatenate([m["s"] for m in ms])
    cy, cx = np.nonzero(belt)
    _, q = cKDTree(P, boxsize=[gw, 1e9] if w.wrap else None).query(np.stack([cx, cy], 1).astype(float))
    dx = cx - P[q, 0]
    if w.wrap:
        dx = (dx + gw / 2) % gw - gw / 2
    d, s, m, e = (dx * N[q, 0] + (cy - P[q, 1]) * N[q, 1]) * c, arc[q], piece[q], w.E[cy, cx]
    rel, wfd = np.zeros(len(cy)), np.full(len(cy), np.nan)
    for k in np.unique(m):
        here = np.flatnonzero(m == k)
        b = (s[here] // BIN_KM).astype(int)
        n = b.max() + 1
        top = np.full(n, np.nan)
        for i in range(n):
            v = here[b == i]
            if len(v) >= 5:
                top[i] = np.median(d[v[e[v] >= 0.9 * e[v].max()]])
        ok = np.flatnonzero(~np.isnan(top))
        if len(ok) == 0:
            continue
        rel[here] = d[here] - np.interp(b, ok, top[ok])
        for side in (1, -1):
            far = np.full(n, np.nan)
            for i in range(n):
                v = here[(b == i) & (side * rel[here] > 0)]
                if len(v) >= 5:
                    far[i] = np.percentile(side * rel[v], 98)
            ok = np.flatnonzero(far > 2 * c)
            v = here[side * rel[here] > 0]
            if len(ok) and len(v):
                wfd[v] = np.interp(s[v] / BIN_KM - 0.5, ok, far[ok])
    return dict(cy=cy, cx=cx, m=m, s=s, d=d, rel=rel, wfd=wfd, normal=N[q])


def ratios(xy, along, wfd):
    """CB-R2's parts for one flank: `xy` outlets in km, largest river first, `along` their position along it, `wfd` each
    one's front-to-divide distance. Returns the median over the nearest neighbour, the worst eight in a row, and over the
    mean spacing; None under three gaps."""
    keep = []
    for i in range(len(xy)):
        if not keep or np.hypot(*(xy[keep] - xy[i]).T).min() > GAP_KM:
            keep.append(i)
    if len(keep) < 3:
        return None
    o = np.array(keep)[np.argsort(along[keep])]
    xy, wfd = xy[o], wfd[o]
    d = np.hypot(*(xy[:, None] - xy[None]).transpose(2, 0, 1))
    np.fill_diagonal(d, np.inf)
    near = wfd / np.maximum(d.min(1), CELL_KM)
    run = np.hypot(*np.diff(xy, axis=0).T)
    k = min(MIN_OUTLETS, len(xy))
    part = [(float(np.median(near[i:i + k])), float(np.median(wfd[i:i + k]) / max(run[i:i + k - 1].mean(), CELL_KM))) for i in range(len(xy) - k + 1)]
    return dict(n=len(xy), R2=round(float(np.median(near)), 2), worst8=round(max(p[0] for p in part), 2), mean=round(float(np.median(wfd) / run.mean()), 2),
                worst8_mean=round(max(p[1] for p in part), 2), wfd=round(float(np.median(wfd))), front=round(float(run.sum())))


def outlets(w, S, belt):
    """Rivers of 1 000 km2 or more that leave the belt on surface `S` (`o8.emergent`: at their last way out), no trunk
    pinned; with the routing they were read on."""
    return o8.emergent(w, S, belt, np.zeros(S.size, bool))


def flanks(w, S3, S, g):
    """CB-R2 on every flank of a world: {"<margin piece><side>": ratios}. The side is + away from the margin's normal
    side of the divide; a river whose last belt cell lies by no margin is left out (there is none on these worlds)."""
    belt = (w.E > p1.E_TOE_M) & (S3 >= 0)
    paths, rec, acc = outlets(w, S, belt)
    gw = S.shape[1]
    at = dict(zip((g["cy"] * gw + g["cx"]).tolist(), range(len(g["cy"]))))
    groups = {}
    for p in paths:
        j = at.get(p[-1])
        if j is None or np.isnan(g["wfd"][j]):
            continue
        groups.setdefault(f"{g['m'][j]}{'+' if g['rel'][j] > 0 else '-'}", []).append(((p[-1] % gw) * w.c, (p[-1] // gw) * w.c, g["s"][j], g["wfd"][j]))
    out = {}
    for k, v in sorted(groups.items()):
        v = np.array(v)
        r = ratios(v[:, :2], v[:, 2], v[:, 3])
        if r:
            out[k] = r
    return out, paths, rec, acc


def line_at(line, xy):
    """Distance from each point to a polyline, the arc length of its foot and the side it lies on (+1 left), in the
    polyline's own units."""
    a, b = np.array(line[:-1], float), np.array(line[1:], float)
    u = b - a
    L = np.hypot(*u.T)
    start = np.concatenate([[0], np.cumsum(L)[:-1]])
    v = xy[:, None] - a[None]
    t = np.clip((v * u).sum(2) / L ** 2, 0, 1)
    d = np.hypot(*(v - t[..., None] * u).transpose(2, 0, 1))
    i = d.argmin(1)
    r = np.arange(len(xy))
    return d[r, i], (start + t * L)[r, i], np.sign(u[i, 0] * v[r, i, 1] - u[i, 1] * v[r, i, 0])


def real(d):
    """The same reading on the real belts: the flank is the ground between the hand-placed divide and front."""
    for name, (front, divide) in REAL.items():
        h = coarse(np.nan_to_num(np.load(f"{d}/real_{name.replace('alps_south', 'alps_jura')}.npy").astype(float)), 4, True)
        yy, xx = np.indices(h.shape)
        P = np.stack([xx.ravel(), yy.ravel()], 1).astype(float)
        df, _, sf = line_at(front, P)
        dd, _, s2 = line_at(divide, P)
        inner = np.sign(np.median(sf[dd < 2]))   # which side of the front the divide lies on
        outer = np.sign(np.median(s2[df < 2]))
        belt = ((sf == inner) & (s2 == outer)).reshape(h.shape) & (h > 0)
        F = fast.graded_fill(h, h < 0, False, CELL_KM, np.full(h.shape, 0.02), np.zeros(h.shape))
        w = type("W", (), dict(wrap=False, c=CELL_KM))
        paths, _, _ = outlets(w, np.where(h < 0, -50.0, F), belt)
        o = np.array([(p[-1] % h.shape[1], p[-1] // h.shape[1]) for p in paths], float)
        keep = line_at(front, o)[0] < 12         # leaves by the front, not by the window's edge or back over the divide
        o = o[keep & (o[:, 0] > 1) & (o[:, 0] < h.shape[1] - 2) & (o[:, 1] > 1) & (o[:, 1] < h.shape[0] - 2)]
        print(json.dumps(dict(name=name, **ratios(o * CELL_KM, line_at(front, o)[1], line_at(divide, o)[0] * CELL_KM))), flush=True)


def main(stem, npz, key="S"):
    """One saved surface."""
    w = sd.World(stem)
    z = np.load(npz)
    res = flanks(w, z["S3"].astype(float), z[key].astype(float), geometry(w, z["S3"]))[0]
    for k, v in res.items():
        print(json.dumps(dict(world=stem.replace("_c0+nf", ""), flank=k, **v)), flush=True)


if __name__ == "__main__":
    real(sys.argv[2]) if sys.argv[1] == "real" else main(*sys.argv[1:])
