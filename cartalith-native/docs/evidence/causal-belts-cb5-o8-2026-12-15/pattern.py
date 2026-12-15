"""The drainage pattern of the prototype's belts against two real fold belts, read by one code on one grid.

    python pattern.py real <dir>                  # the Zagros and the Valley and Ridge (real_<name>.npy, section 4)
    python pattern.py <stem> <arm> [<arm>...]      # the arrays `o8.py` saved: a share, or `none` for arm A before any
                                                  # trunk is pinned (folds and filled synclines only)

Every surface is put on 1.5625 km cells (the grid of a 3 200 km map), because junction angles and rivers depend on the
cell. The belt is the study's own mask (`measure.belt_mask`), so "in the belt" means the same thing on both sides.
Printed per surface, all inside the belt:
- crossings: the study's count of rivers over 1 000 km2 on the belt's middle line, per 100 km (`measure.drainage`);
- along / across: share of channel cells (over 100 km2) within 30 degrees of strike / of the normal (the same function);
- junction angles: at every meeting of two channels over 100 km2, the angle between the two upstream reaches, each
  taken over 8 km (five cells, so that D8's 45 degree steps average out). A trellis meets near 90 degrees;
- gathered: the share of the belt whose water reaches a river over 1 000 km2 before it leaves the belt;
- spacing, ridges: crest spacing across strike and ridge-body lengths, the study's own (bar B3's definition);
- nearest: the form of CB-R3b that can still fail (`nearest_share`);
- straight: how many of its 1 000 km2 rivers run straighter than one cell for more than 20 km (what CB-R5 forbids).
"""
import json
import sys

import numpy as np
from scipy import ndimage as ndi

from o8 import HERE, OUT, graded_fill, os, p2

sys.path.insert(0, os.path.join(HERE, "..", "mountain-belt-study-2026-12-13", "tools"))
import belts  # noqa: E402
import measure  # noqa: E402

CELL_KM = 1.5625
REACH = 5        # cells, 8 km
CHANNEL_KM2, RIVER_KM2 = 100.0, 1000.0  # the study's thresholds


def coarse(h, k, floor):
    """Blocks of `k` cells: their mean, or for a real DEM (`floor`) their lower quartile, so that a gorge narrower than
    a cell still lets its river through, as a pinned floor does on ours."""
    if k == 1:
        return h
    gh, gw = h.shape[0] // k, h.shape[1] // k
    b = h[:gh * k, :gw * k].reshape(gh, k, gw, k).swapaxes(1, 2).reshape(gh, gw, k * k)
    return np.percentile(b, 25, axis=2) if floor else b.mean(2)


def junctions(rec, acc, mask):
    """Angles in degrees at which channels over 100 km2 meet inside the mask."""
    gw = acc.shape[1]
    a, m = acc.ravel(), mask.ravel()
    ch = np.flatnonzero((a >= CHANNEL_KM2) & (rec >= 0))
    ups = {}
    for i in ch.tolist():
        ups.setdefault(int(rec[i]), []).append(i)
    big = {j: max(v, key=lambda i: a[i]) for j, v in ups.items()}

    def back(i):
        """Unit vector from the meeting point up this branch, `REACH` cells along its main stem (None if shorter)."""
        j = i
        for _ in range(REACH - 1):
            if j not in big:
                return None
            j = big[j]
        return j
    out = []
    for j, v in ups.items():
        if len(v) < 2 or not m[j]:
            continue
        v = sorted(v, key=lambda i: -a[i])
        main = back(v[0])
        for t in v[1:]:
            e = back(t)
            if main is None or e is None:
                continue
            p = np.array([main % gw - j % gw, main // gw - j // gw], float)
            q = np.array([e % gw - j % gw, e // gw - j // gw], float)
            c = p @ q / max(np.hypot(*p) * np.hypot(*q), 1e-9)
            out.append(np.degrees(np.arccos(np.clip(c, -1, 1))))
    return np.array(out)


def rivers(rec, acc, mask):
    """The rivers over 1 000 km2 in the mask, each a list of cells from its way out (or its meeting with a river twice
    its size) up to 100 km2: the same rule on every surface."""
    gw = acc.shape[1]
    a, m = acc.ravel(), mask.ravel()
    i = np.flatnonzero((rec >= 0) & (a >= CHANNEL_KM2))
    i = i[np.argsort(a[i], kind="stable")]
    up = np.full(len(rec), -1, np.int64)
    up[rec[i]] = i
    ends = [k for k in np.flatnonzero(m & (rec >= 0) & (a >= RIVER_KM2)) if not m[rec[k]] or a[rec[k]] > 2 * a[k]]
    out = []
    for k in ends:
        path = []
        while k >= 0 and m[k]:
            path.append(int(k))
            k = int(up[k])
        if len(path) * CELL_KM > 20:
            out.append(path)
    return out


def nearest_share(rec, courses, mask):
    """CB-R3b's could-still-fail form: a river's own ground is the belt nearest to it, which no flow decides. Median
    over the rivers of the share of that ground whose water meets this river before any other."""
    cid = np.full(len(rec), -1, np.int64)
    for k, p in enumerate(courses):
        cid[p] = k
    if not courses:
        return float("nan")
    at = ndi.distance_transform_edt((cid < 0).reshape(mask.shape), return_distances=False, return_indices=True)
    near = cid.reshape(mask.shape)[tuple(at)]
    met = p2.first_course(rec, cid).reshape(mask.shape)
    return float(np.median([(met[mask & (near == k)] == k).mean() for k in range(len(courses)) if (mask & (near == k)).any()]))


def pattern(h, axis, name):
    """One surface on the common grid, sea below 0: prints its line and returns it."""
    sea = h < 0
    r = measure.residual(h, CELL_KM)
    theta, coh = measure.orientation(r, CELL_KM)
    mask, rms = measure.belt_mask(r, h, CELL_KM)
    sp, _ = measure.cross_strike(r, theta, coh, mask, CELL_KM)
    d = measure.drainage(h, CELL_KM, theta, mask, axis, down=1)
    L, W, _ = measure.ridges(r, mask, rms, CELL_KM)
    F = graded_fill(h, sea, False, CELL_KM, np.full(h.shape, 0.02), np.zeros(h.shape))
    rec, acc = p2.d8(F, sea, False, CELL_KM ** 2)
    ang = junctions(rec, acc, mask)
    n = len(rec)
    hit = np.where((acc.ravel() >= RIVER_KM2) & mask.ravel(), 1, -1)
    first = p2.first_course(np.where(mask.ravel(), rec, -1), hit).reshape(h.shape)  # the way down stops at the belt's edge
    courses = rivers(rec, acc, mask)
    runs = [p2.straight_run_poly(np.array([(i % h.shape[1], i // h.shape[1]) for i in p], float)) * CELL_KM for p in courses]
    q = np.percentile(ang, (25, 50, 75)) if len(ang) else (np.nan,) * 3
    out = dict(name=name, crossings_per_100km=round(d["crossings_per_100km"], 2), line_km=round(d["axis_km"]), along=round(d["longi"], 2), across=round(d["trans"], 2),
               angle_med=round(float(q[1])), angle_p25_p75=[round(float(q[0])), round(float(q[2]))], over_60=round(float((ang > 60).mean()), 2) if len(ang) else None,
               junctions=len(ang), gathered=round(float((first[mask] == 1).mean()), 2), nearest=round(nearest_share(rec, courses, mask), 2),
               straight=f"{sum(x > 20 for x in runs)} of {len(runs)}", longest_km=round(max(runs, default=0)),
               spacing_p25_50_75=[round(float(x), 1) for x in np.percentile(sp, (25, 50, 75))], ridge_med_p90=[round(float(x), 1) for x in np.percentile(L, (50, 90))], aspect_med=round(float(np.median(L / W)), 1), ends_per_100km=round(200 * len(L) / L.sum(), 1))
    assert n == h.size
    print(json.dumps(out), flush=True)
    return out


def main(stem, *shares):
    """Real belts or one world's arms."""
    if stem == "real":
        for name in ("zagros", "valley_ridge"):
            h = np.nan_to_num(np.load(f"{shares[0]}/real_{name}.npy").astype(float))
            pattern(coarse(h, 4, True), [[(x / 4, y / 4) for x, y in line] for line in belts.AXES[name]], name)
        return
    k = 2 if "1600" in stem else 1
    for share in shares:
        z = np.load(f"{OUT}/o8_{stem}_{0.0 if share == 'none' else float(share):.2f}.npz")
        S, sea = z["Sf" if share == "none" else "S5"], z["S3"] < 0
        pattern(coarse(np.where(sea, -50.0, np.maximum(S, 0.5)), k, False), [[(x / k, y / k) for x, y in line] for line in json.loads(str(z["lines"]))],
                f"{stem.replace('_c0+nf', '')} {share}")


if __name__ == "__main__":
    main(*sys.argv[1:])
