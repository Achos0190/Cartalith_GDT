"""CB-6's fold shapes, round 3 (study section 11.10's open items 1 and 2): highs and lows of the envelope along strike,
and fewer, wider ridges, on top of `folds.py`'s design (`new`).

    python cb6f.py <stem> <arm> [<arm>...]    # builds, erodes (erode.py's stand-in) and reads each arm and its eroded twin

An arm is `none`, `before` or `new`, then `+env` (highs and lows of `E`), `+wide` (fewer, wider ridges), and `_<k>` for
another random draw of the folds; e.g. `new+env+wide_1`. One JSON line per surface: `read.py`'s numbers plus `hov`,
the Hovius reading per flank (`hov.world_flanks`). Needs CB5_FIELDS and CB5_OUT as `folds.py`. Nothing here is engine code.

Must never: read a river; change the sea (land stays land, sea stays sea); move a fold off the ground `folds.py` allows.
"""
import copy
import json
import math
import os
import sys

import numpy as np
from numba import njit
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb6-shapes-2026-12-15"))
import hov  # noqa: E402  (puts the earlier folders on the path)
import erode  # noqa: E402
import folds  # noqa: E402
import read  # noqa: E402
from fast import o8, p1, sd  # noqa: E402

# --- `env`: the envelope rises and falls along strike (real windows, `crest.py`, results/real_crests.jsonl) ---
ENV_KM = 64.0        # one low each this far along the margin: lows at half-flank lie a median 62 km apart on the nine
                     # real windows (30-93 km); Wheeler 1980's cross-strike zones one each 57-71 km (section 11.10)
ENV_CREST = 0.10     # relative amplitude at the divide: median of the nine real crests 0.10 (0.05-0.20)
ENV_HALF = 0.29      # and from half-way to the front on: median of the nine 0.29 (0.13-0.34)
ENV_JITTER = 0.25    # each high or low stands up to this share of a half-spacing off its even place (judgement)
# --- `wide`: fewer, wider ridges (section 11.10 row 6: ours 2.5-3.1 km wide at the median, real 2.9-7.5; spacing ours
# 7.8-10.9 km, real 10.9-14.1, the cb6-shapes README's table) ---
WIDE_K = 1.3         # spacing times this: brings our 7.8-10.9 km into the real 10.9-14.1
WIDE_HALF = (0.30, 0.45)  # anticline half-width, share of the spacing (was 0.18-0.32): about twice as wide with WIDE_K


def env_field(w, g):
    """The share by which `E` rises (+) or falls (-) at each cell of the belt: an alternation of highs and lows along
    each margin's arc length, each of random size, its amplitude growing from the divide to half-way to the front as on
    real flanks. Zero off the belt. Seeded by (seed, margin piece), so a margin keeps its lows on every grid."""
    m = np.zeros(w.E.shape)
    a = np.zeros(len(g["cy"]))
    for k in np.unique(g["m"]):
        i = np.flatnonzero(g["m"] == k)
        rng = np.random.default_rng([w.seed & 0xFFFFFFFF, int(k), 77])
        s = g["s"][i]
        n = int(s.max() / (ENV_KM / 2)) + 4
        at = (np.arange(n) - 1 + rng.uniform(-ENV_JITTER, ENV_JITTER, n)) * ENV_KM / 2
        v = np.where(np.arange(n) % 2 == 0, -1.0, 1.0) * rng.uniform(0.5, 1.0, n)
        q = np.clip(np.searchsorted(at, s) - 1, 0, n - 2)
        t = np.clip((s - at[q]) / (at[q + 1] - at[q]), 0, 1)
        f = v[q] + (v[q + 1] - v[q]) * (1 - np.cos(np.pi * t)) / 2
        far = np.nan_to_num(np.abs(g["rel"][i]) / (0.5 * g["wfd"][i]), nan=1.0)
        a[i] = (ENV_CREST + (ENV_HALF - ENV_CREST) * np.clip(far, 0, 1)) * f
    m[g["cy"], g["cx"]] = a
    return m


# --- `lic` and `licw` (round 2): the same highs and lows without `env`'s creases. `env` read the margin's arc length
# at each cell's nearest margin point, which jumps at a concave bend and drew straight creases across the flank (sheet
# `frames/region3200_s31337_150_820.jpg`, round 1). Here the lows are noise in km drawn out along the fall of `E`
# (a line integral convolution), so they run down the flank as real valleys do and have no seam. ---
LIC_KM = 40.0        # a low runs this far up and down the fall line from any cell: 80 km, under the 120-370 km our flanks
                     # are wide (`flank.geometry`), so lows join and part along a flank (judgement)
LOW_PER_LATTICE = 2.5  # lows stand about this many lattice spacings apart across the fall (judgement; not verified, `lows_along`)
SCALES_KM = (24.0, 36.0, 54.0, 81.0)  # lattice spacings blended for `licw`; `lic` takes 64 / LOW_PER_LATTICE
HOVIUS = 2.0         # `licw`: lows one each half-width / HOVIUS, the major transverse rivers' spacing in linear belts
                     # (Hovius 1996, 1.91-2.23; the three bare real flanks read 1.45-1.86 by `hov.py`)


@njit(cache=True)
def _lic(N, dx, dy, on, c, half_km):
    """Mean of `N` along the line through each `on` cell that follows (dx, dy), `half_km` each way, in half-cell steps."""
    gh, gw = N.shape
    out = np.zeros((gh, gw))
    step = 0.5 * c
    n = int(half_km / step)
    for j in range(gh):
        for i in range(gw):
            if not on[j, i]:
                continue
            tot, cnt = 0.0, 0
            for way in (1.0, -1.0):
                x, y = i + 0.5, j + 0.5
                ux, uy = dx[j, i] * way, dy[j, i] * way
                for _ in range(n):
                    a, b = int(x), int(y)
                    if a < 0 or a >= gw or b < 0 or b >= gh:
                        break
                    tot += N[b, a]
                    cnt += 1
                    vx, vy = dx[b, a], dy[b, a]
                    if vx * ux + vy * uy < 0:
                        vx, vy = -vx, -vy
                    ux, uy = vx, vy
                    x += ux * 0.5
                    y += uy * 0.5
            out[j, i] = tot / max(cnt, 1)
    return out


def value_noise(w, lattice_km, salt):
    """Smooth noise in km: unit normal values on a lattice `lattice_km` wide, eased between. Seeded by the world and the
    lattice, so every grid of the same map draws the same field."""
    gh, gw = w.E.shape
    ny, nx = int(gh * w.c / lattice_km) + 3, int(gw * w.c / lattice_km) + 3
    L = np.random.default_rng([w.seed & 0xFFFFFFFF, salt, int(lattice_km * 10)]).standard_normal((ny, nx))
    y, x = (np.arange(gh) + 0.5) * w.c / lattice_km, (np.arange(gw) + 0.5) * w.c / lattice_km
    i, j = x.astype(int), y.astype(int)
    ease = lambda t: t * t * (3 - 2 * t)  # noqa: E731
    tx, ty = ease(x - i)[None, :], ease(y - j)[:, None]
    J, I = j[:, None], i[None, :]
    top = L[J, I] * (1 - tx) + L[J, I + 1] * tx
    bot = L[J + 1, I] * (1 - tx) + L[J + 1, I + 1] * tx
    return top * (1 - ty) + bot * ty


def lic_field(w, g, scaled):
    """`env_field`'s share without its seams: noise drawn out along the fall of `E`, its lows one each 64 km (`lic`) or
    one each half-width / HOVIUS (`licw`, two lattice scales blended by the log of the wanted one)."""
    tx, ty = folds.strike(w, g, 1)
    on = np.zeros(w.E.shape, bool)
    on[g["cy"], g["cx"]] = True
    dil = ndi.binary_dilation(on, iterations=int(LIC_KM / w.c))
    fields = []
    for lat in (SCALES_KM if scaled else (64.0 / LOW_PER_LATTICE,)):
        f = _lic(value_noise(w, lat, 91), ty, -tx, dil, w.c, LIC_KM)
        fields.append(f / max(float(f[on].std()), 1e-9))
    if scaled:
        W = np.full(w.E.shape, np.nan)
        W[g["cy"], g["cx"]] = g["wfd"]
        near = ndi.distance_transform_edt(np.isnan(W), return_distances=False, return_indices=True)
        W = ndi.gaussian_filter(W[tuple(near)], 30.0 / w.c)
        want = np.log(np.clip(W / HOVIUS / LOW_PER_LATTICE, SCALES_KM[0], SCALES_KM[-1]))
        k = np.interp(want, np.log(SCALES_KM), np.arange(len(SCALES_KM)))
        lo = np.floor(k).astype(int).clip(0, len(SCALES_KM) - 2)
        t = k - lo
        F = np.stack(fields)
        f = np.take_along_axis(F, lo[None], 0)[0] * (1 - t) + np.take_along_axis(F, lo[None] + 1, 0)[0] * t
        f = f / max(float(f[on].std()), 1e-9)
    else:
        f = fields[0]
    f = np.clip(f / np.sqrt(2), -1.5, 1.5)            # std 1/sqrt 2: `crest.py`'s amplitude is then the share itself
    far = np.nan_to_num(np.abs(g["rel"]) / (0.5 * g["wfd"]), nan=1.0)
    m = np.zeros(w.E.shape)
    m[g["cy"], g["cx"]] = (ENV_CREST + (ENV_HALF - ENV_CREST) * np.clip(far, 0, 1)) * f[g["cy"], g["cx"]]
    return m


def lows_along(m, g):
    """Per flank, the mean spacing (km) of the lows of `m` along the line half-way from the divide to the front:
    `crest.lows` on the share binned each 1.5 km of arc length. Meant as the check on LOW_PER_LATTICE, but unreliable: it bins
    by the same margin arc length that drew `env`'s creases, and printed 4-18 km (README section 3). Not used for any result."""
    import crest
    out = {}
    for k in np.unique(g["m"]):
        for sg in (1, -1):
            v = (g["m"] == k) & (sg * g["rel"] > 0) & (np.abs(np.abs(g["rel"]) - 0.5 * g["wfd"]) < 0.05 * g["wfd"] + 2)
            if v.sum() < 50:
                continue
            b = (g["s"][v] / 1.5).astype(int)
            prof = np.bincount(b - b.min(), m[g["cy"][v], g["cx"][v]]) / np.maximum(np.bincount(b - b.min()), 1)
            got = np.bincount(b - b.min()) > 0
            sp = crest.lows(prof[got], prof[got].std())
            out[f"{k}{'+' if sg > 0 else '-'}"] = None if sp is None else round(sp * 1.5, 1)
    return out


def with_env(w, g, kind="env"):
    """A copy of the world whose `E` carries the highs and lows, with its own drained stage 3 (cached). Land stays land
    and sea stays sea: a cell the lows would take under the sea keeps half a metre."""
    v = copy.copy(w)
    m = env_field(w, g) if kind == "env" else lic_field(w, g, kind == "licw")
    v.E, v.lows = w.E * (1 + m), lows_along(m, g)
    f = f"{sd.OUT}/d3{kind}_{w.stem}.npy"
    if not os.path.exists(f):
        raw = v.join(v.L, v.E)
        land = w.raw3 >= 0
        clamp = lambda S: np.where(land, np.maximum(S, np.minimum(w.raw3, 0.5)), S)  # noqa: E731
        join = v.join
        v.join = lambda L, E: clamp(join(L, E))
        np.save(f, v.stage3(fill=True, own=True))
        assert ((clamp(raw) >= 0) == land).all()
    v.S3 = np.load(f)
    return v


def parse(arm):
    """An arm's base (`none`, `before`, `new`), its ideas and its draw."""
    name, _, roll = arm.partition("_")
    base, *extra = name.split("+")
    return base, set(extra), int(roll or 0)


def build(w, g, arm):
    """One arm's stage-5 surface and its folds."""
    base, extra, roll = parse(arm)
    kind = next((k for k in ("env", "lic", "licw") if k in extra), None)
    v = with_env(w, g, kind) if kind else w
    if base == "none":
        fold = np.zeros(w.E.shape)
    elif base == "before":
        lam = 27.0 * v.tc * np.where(v.col // 2 == 1, 1.15, 1.0)
        fold = o8.varied_whalebacks((g["cy"], g["cx"], g["m"], g["s"], g["d"]), v.E, lam, v.seed, v.E.shape)
    else:
        k = folds.arm_of("new" + (f"_{roll}" if roll else ""))
        u = copy.copy(v)
        saved = (o8.HALF_WIDTH, p1.FOLD_RELIEF_PER_KM)
        if "wide" in extra:       # wider spacing through the competent member's thickness, the amplitude cap kept
            u.tc = v.tc * WIDE_K
            o8.HALF_WIDTH, p1.FOLD_RELIEF_PER_KM = WIDE_HALF, p1.FOLD_RELIEF_PER_KM / WIDE_K
        try:
            fold = folds.whalebacks(u, g, strike_on=k.pop("strike", 0), **k)[0]
        finally:
            o8.HALF_WIDTH, p1.FOLD_RELIEF_PER_KM = saved
    S = np.where(v.S3 >= 0, v.S3 + fold, v.S3)
    return o8.syncline_fill(v, S, np.zeros(S.shape, bool)), fold, getattr(v, "lows", None)


def main(stem, *arms):
    """Builds, erodes and reads each arm; one JSON line per surface."""
    w = folds.stage3(stem)
    g = hov.flank.geometry(w, w.S3)
    for arm in arms:
        S, fold, lows = build(w, g, arm)
        for tag, surf in ((arm, S), (arm + "~e", erode.dissect(w, S))):
            np.savez_compressed(f"{sd.OUT}/f6_{stem}_{tag}.npz", S=surf.astype(np.float32), fold=fold.astype(np.float32), S3=w.S3.astype(np.float32))
            out = dict(world=stem.replace("_c0+nf", ""), arm=tag, **read.world(w, g, surf), hov=hov.world_flanks(w, g, surf), lows=lows)
            print(json.dumps(out), flush=True)


if __name__ == "__main__":
    main(sys.argv[1], *sys.argv[2:])
