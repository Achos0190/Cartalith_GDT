"""Every bar this lane is judged on, for our surfaces and for real belts, by one code on one grid (1.5625 km cells).

    python read.py real <dir>                 # the six real windows
    python read.py <stem> <arm> [<arm>...]    # arrays `folds.py` saved

One JSON line per surface. Bars: CB-R2 per flank (`flank.py`), CB-R1 (the study's crossing count on the belt's middle
line, and the count at the front), CB-R4, RMS outside the belts. Pattern: `pattern.py`'s share of streams along strike,
junction angles and gathered water. Folds: the study's ridge bodies (`measure.ridges`) with their width and height, crest
spacing and coherence. `pattern.py` and `measure.py` are the committed ones; only the height is new here.
"""
import contextlib
import io
import json
import sys

import numpy as np
from scipy import ndimage as ndi

import fast
import flank
from fast import o8, p1, sd
from pattern import CELL_KM, belts, coarse, measure, pattern

Q = (10, 50, 90)
FOLDED = (2, 9, 6)   # fold belt, internal zone, retro wedge: where folds may stand (`folds.py`)
BUILT = FOLDED + (3, 4)   # and the zones whose ridges are thrust sheets of the basement
STUDY_MASK = measure.belt_mask


def on_fold_ground(ground):
    """Section 11.5 reads B1 to B5 "on fold-belt segments". On our worlds the study's mask (where the fold-scale relief
    is strong) would pick the belt's edge at the coast as soon as the arc carries no folds, so it is taken inside the
    folded zones only, and 15 km (the residual's own smoothing) off the sea, where the envelope's cliff would set the
    scale. `None` puts the study's own mask back (the real windows)."""
    if ground is None:
        measure.belt_mask = STUDY_MASK
        return

    def mask(r, h, res, rel=0.35):
        _, rms = STUDY_MASK(r, h, res, rel)
        on = ground & (ndi.distance_transform_edt(h > 0) * res > 15.0)
        return on & (rms >= rel * (np.percentile(rms[on], 99) if on.any() else np.inf)), rms
    measure.belt_mask = mask


def middle(g, c):
    """The line halfway from the divide to the front on each side of each margin, a point each 25 km: `o8.middle_lines`
    on `flank.geometry`'s numbers. In cells of the world's own grid."""
    out = []
    for m in np.unique(g["m"]):
        for side in (1, -1):
            v = (g["m"] == m) & (side * g["rel"] > 0) & ~np.isnan(g["wfd"])
            near = v & (np.abs(np.abs(g["rel"]) - 0.5 * g["wfd"]) < 0.05 * g["wfd"] + 2 * c)
            line = []
            for s in np.arange(0, g["s"][v].max() + 1 if v.any() else 0, 25.0):
                q = near & (np.abs(g["s"] - s) < 12.5)
                if q.any():
                    line.append((float(np.median(g["cx"][q])), float(np.median(g["cy"][q]))))
            if len(line) > 2:
                out.append(line)
    return out


def ridge_sizes(h):
    """Ridge bodies in the study's belt mask: length, width and height (the 95th percentile of the body's residual over
    the mask's own median), each as 10th, 50th and 90th percentiles."""
    r = measure.residual(h, CELL_KM)
    _, coh = measure.orientation(r, CELL_KM)
    mask, rms = measure.belt_mask(r, h, CELL_KM)
    L, W, _ = measure.ridges(r, mask, rms, CELL_KM)
    lab, n = ndi.label((r > 0.5 * rms) & mask, structure=np.ones((3, 3)))
    idx = np.arange(1, n + 1)
    big = ndi.sum(np.ones_like(r), lab, idx) * CELL_KM ** 2 >= 4.0
    H = ndi.maximum(r, lab, idx)[big]
    q = lambda v: [round(float(x), 1) for x in np.percentile(v, Q)] if len(v) else None  # noqa: E731
    return dict(len=q(L), wid=q(W), hgt=[round(x) for x in q(H)] if len(H) else None, coh=round(float(np.median(coh[mask])), 2), n=int(len(L)), belt_km2=round(float(mask.sum() * CELL_KM ** 2)))


def drains(h, axis, name):
    """`pattern.pattern`, caught instead of printed."""
    try:
        with contextlib.redirect_stdout(io.StringIO()):
            p = pattern(h, axis, name)
    except (ValueError, IndexError):     # no junction or no fold in the mask: nothing to read, so nothing is printed
        return {}
    keep = dict(R1=p["crossings_per_100km"], along=p["along"], across=p["across"], angle=p["angle_med"], over60=p["over_60"], junctions=p["junctions"],
                gathered=p["gathered"], spacing=p["spacing_p25_50_75"], ends=p["ends_per_100km"])
    return {k: (v if not isinstance(v, float) or v == v else None) for k, v in keep.items()}


def real(d):
    """The six real windows of the study."""
    for name in belts.REAL:
        h = coarse(np.nan_to_num(np.load(f"{d}/real_{name}.npy").astype(float)), 4, True)
        axis = [[(x / 4, y / 4) for x, y in line] for line in belts.AXES[name]]
        print(json.dumps(dict(name=name, **drains(h, axis, name), **ridge_sizes(h))), flush=True)


def world(w, g, S, short=False):
    """One surface of one world: every number as a dict."""
    k = max(1, round(CELL_KM / w.c))
    fl, paths, rec, acc = flank.flanks(w, w.S3, S, g)
    n, km = o8.front_crossings(w, w.S3, rec, acc)
    folded = np.isin(w.zone[g["cy"], g["cx"]], BUILT)
    tag = {a: round(float(folded[(g["m"] == int(a[:-1])) & ((g["rel"] > 0) == (a[-1] == "+"))].mean()), 2) for a in fl}
    judged = {a: v for a, v in fl.items() if v["n"] >= flank.MIN_OUTLETS}
    away = w.land0 & ~w.zones
    out = dict(R2={a: [v["n"], v["R2"], v["mean"], v["worst8_mean"], tag[a]] for a, v in fl.items()},
               R2_world=round(float(np.median([v["R2"] for v in judged.values() for _ in range(v["n"])])), 2) if judged else None,
               R2_over=sum(v["R2"] > flank.LIMIT[1] for v in judged.values()), judged=len(judged),
               R4=w.basins(S)[0], R1_front=round(100 * n / max(km, 1), 2), rms_out=round(float(np.sqrt(((S - w.raw3)[away] ** 2).mean())), 1))
    if short:
        return out
    h = coarse(np.where(w.S3 < 0, -50.0, np.maximum(S, 0.5)), k, False)
    on_fold_ground(coarse((np.isin(w.zone, FOLDED) & (w.E > p1.E_TOE_M) & (w.S3 >= 0)).astype(float), k, False) > 0.5)
    if len(g["m"]):
        out.update(drains(h, [[(x / k, y / k) for x, y in line] for line in middle(g, w.c)], "x"))
    out.update(ridge_sizes(h))
    return out


def main(stem, *arms):
    """The arms of one world."""
    from folds import stage3
    w = stage3(stem)
    g = flank.geometry(w, w.S3)
    for a in arms:
        S = np.load(f"{sd.OUT}/f6_{stem}_{a}.npz")["S"].astype(float)
        print(json.dumps(dict(world=stem.replace("_c0+nf", ""), arm=a, **world(w, g, S))), flush=True)


if __name__ == "__main__":
    real(sys.argv[2]) if sys.argv[1] == "real" else main(*sys.argv[1:])
