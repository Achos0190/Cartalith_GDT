"""CB-6's fold shapes: each whaleback is its own object, placed in planet km, and the arms that switch one idea at a time.

    python folds.py <stem> <arm> [<arm>...]     # arms: see `arm_of`; saves <out>/f6_<stem>_<arm>.npz, one line each

Needs CB5_FIELDS (harness dumps, arm `c0+nf`) and CB5_OUT (scratch). It reads the drained stage 3 of
`stage3_drain.py` (made here if missing). Nothing here is engine code. The study's section 11.10 names each
constant's source.

The order (Ruling KS): drained stage 3 `S3`, then the folds, then sediment in their synclines. No river is placed.
1. `strike`: the direction the folds run in, one smooth field;
2. `_place`: whalebacks one at a time, the longest first, each traced along the strike from its middle until it has its
   length, meets a neighbour's spacing or leaves the folded ground;
3. `_draw`: each one a lens with its own width and height, dipping at the links of its chain;
4. `o8.syncline_fill`: the committed graded fill, unchanged.
The random draws sit on a lattice in km and the placing on a grid of its own (`PLACE_KM`), not on the map's cells.
"""
import json
import math
import os
import sys

import numpy as np
from numba import njit
from scipy import ndimage as ndi
from scipy.special import ndtri

import fast
import flank
from fast import o8, p1, sd

# --- Where ridges may stand (`belt::zone` codes). A forearc, a trench, a foreland basin and a plateau have none. ---
FOLDED = (2, 9, 6)        # fold belt, internal zone, retro wedge: folds of the cover
SHEETS = (3, 4)           # basement arches, crystalline core: thrust sheets of the basement (idea `sheets`)
# --- The whaleback itself ---
MIN_KM = 6.0              # shortest whaleback: one fold wide (o8.LEN_KM)
ASPECT_MIN = 1.5          # and at least this many spacings long after a neighbour cut it short (judgement)
TURN_DEG = 6.0            # each fold turns off the strike by its own small angle, standard deviation (judgement)
TIP_GAP = 0.45            # two folds in line stand this many spacings apart, tip to tip (middle of o8.RELAY, 0.2-0.8)
PACK = 0.85               # closest approach across strike, share of the spacing: folds placed no closer than this
                          # stand one spacing apart on average (measured here, `fold_room` in the output)
PLACE_KM = 3.125          # cell of the grid the folds are placed on, whatever the map's (two cells of a 3 200 km map;
                          # judgement). Placing is greedy, so it must run once per world and never again on a finer grid
STEP_KM = 0.5             # step along a fold's axis (a third of the finest cell of a 3 200 km map)
LATTICE_KM = 2.0          # one candidate in each square this wide: 45 for each place a median fold takes (judgement)
# --- The ideas kept ---
STRIKE_KM = 40.0          # smoothing of the strike (judgement; README section 4 sweeps it)
LINK = 0.7                # chance that a whaleback is linked to the next one along strike by a saddle (judgement)
MOST = 12                 # whalebacks in a chain at most (0.7^11 = 2 % would go on)
CHAIN_KM = 200.0          # longest chain: Kabir Kuh, about 200 km (search summary, as o8.LEN_KM)
SADDLE = (0.35, 0.65)     # height of such a saddle, share of the crest (judgement)
SADDLE_KM = 3.0           # half-width of a saddle along the axis (judgement: about half a fold's width)
SPREAD = 0.4              # lognormal spread of the spacing (README section 4)
SPREAD_CLIP = (0.4, 2.5)  # and its limits, in spacings (judgement)
SHEET_K = 2.0             # thrust sheets of the basement stand this much farther apart than folds of the cover (judgement;
                          # the crystalline belts' measured spacing bounds it, README section 4)
# --- The ideas tried and dropped (README section 4) ---
CROSS_KM = 9.0            # width of a cross-strike zone: 8-10 km at Parsons and Petersburg (Wheeler 1980, abstract)
CROSS_SHARE = 0.14        # share of the belt's strike length in such zones (Wheeler 1980, abstract): one each 64 km
CROSS_STOP = 0.8          # share of folds that end where they meet one; the rest run through (judgement)
CROSS_LEAN = 0.35         # a zone leans off the dip by up to this slope, so its gaps do not line up straight (judgement)
BURY_M = 150.0            # sediment over the outermost folds, metres (judgement)
BURY_E_M = (150.0, 900.0)  # envelope height over which that cover thins to nothing (judgement)
HEIGHT_SIGMA = 0.6        # lognormal spread of fold heights (judgement)
WEAK_K = 1.5              # folds over a weak (salt) detachment this much farther apart than over shale (judgement)

KEPT = dict(zones=1, strike=1, link=LINK, long=1, sheets=SHEET_K)
DROPPED = dict(spread=SPREAD, cross=CROSS_STOP, bury=1, vary=1, weak=1)


def arm_of(name):
    """The ideas of an arm, with their strengths: `none` (no folds), `before` (the committed prototype's rows),
    `objects` (single whalebacks, no idea), `new` (all that were kept), `new-x` (all but x), `new+x` (and x), a list
    such as `zones,strike`; `_1`, `_2` at the end takes another random draw."""
    name, _, roll = name.partition("_")
    ideas = {**KEPT, **DROPPED}
    if name.startswith("new"):
        k = dict(KEPT)
        for part in name[3:].replace("+", " +").replace("-", " -").split():
            key, _, v = part[1:].partition("=")
            k.pop(key, None)
            if part[0] == "+":
                k[key] = float(v) if v else ideas[key]
    elif name == "objects":
        k = {}
    else:
        k = {p.partition("=")[0]: float(p.partition("=")[2] or ideas[p.partition("=")[0]]) for p in name.split(",")}
    return dict(k, roll=int(roll or 0))


def strike(w, g, front):
    """Unit tangent of the folds at every cell. `front` False: the contour of the distance from the margin, as the
    committed prototype's rows. True: across the fall of the envelope, smoothed over `STRIKE_KM`. A thrust wedge
    moves down its own slope and its folds lie across that, so at a front that runs oblique to the margin the folds
    turn with the front. On the flat crest, where the envelope has no fall of its own, the margin's direction counts."""
    shape = w.E.shape
    nx, ny = np.zeros(shape), np.zeros(shape)
    nx[g["cy"], g["cx"]], ny[g["cy"], g["cx"]] = g["normal"].T
    if front:
        E = np.maximum(ndi.gaussian_filter(np.maximum(w.E, 0), 8.0 / w.c), 0)
        gy, gx = np.gradient(E, w.c)
        flat = np.isin(w.zone, (4, 5))
        ax, ay = np.where(flat, nx, gx / 20.0), np.where(flat, ny, gy / 20.0)  # 20 m/km: a wedge's slope, so both weigh alike
        s = (STRIKE_KM if front == 1 else front) / w.c
    else:
        ax, ay, s = nx, ny, 4.0 / w.c
    mode = ("nearest", "wrap") if w.wrap else "nearest"
    xx, yy, xy = (ndi.gaussian_filter(v, s, mode=mode) for v in (ax * ax, ay * ay, ax * ay))
    th = 0.5 * np.arctan2(2 * xy, xx - yy)       # the direction across the folds
    return -np.sin(th), np.cos(th)


def cross_zones(w, g):
    """Mask of the cross-strike zones: bands about 9 km wide that run up the dip, one each 64 km of margin on average,
    each with its own lean. They are where folds end together (Wheeler 1980), so neighbouring synclines meet there."""
    out = np.zeros(w.E.shape, bool)
    every = CROSS_KM / CROSS_SHARE
    for m in np.unique(g["m"]):
        i = np.flatnonzero(g["m"] == m)
        rng = np.random.default_rng([w.seed & 0xFFFFFFFF, int(m), 6])
        s, r = g["s"][i], g["rel"][i]
        at = np.arange(s.min() - every, s.max() + 2 * every, every)
        at = at + rng.uniform(-0.3, 0.3, len(at)) * every
        lean, ph = rng.uniform(-CROSS_LEAN, CROSS_LEAN, (2, len(at))), rng.uniform(0, 2 * np.pi, len(at))
        k = np.abs(s[:, None] - at[None]).argmin(1)
        hit = np.zeros(len(i), bool)
        for q in (k - 1, k, k + 1):              # a leaning zone can reach past the neighbour's middle
            q = np.clip(q, 0, len(at) - 1)
            line = at[q] + np.where(r > 0, lean[0, q], lean[1, q]) * r + 5.0 * np.sin(2 * np.pi * r / 60.0 + ph[q])
            hit |= np.abs(s - line) < CROSS_KM / 2
        out[g["cy"][i], g["cx"][i]] = hit
    return out


@njit(cache=True)
def _place(px, py, want, sp, turn, stops, tx, ty, ok, cross, c, gw, gh, wrap, shortest, aspect, pack, tip, step, big):
    """Candidates in order. Each is traced both ways from its middle; a point is refused where it stands closer to an
    accepted fold than `pack` of the two spacings' mean across strike, or `tip` of it along strike. Returns the
    accepted axes as points (x, y, share of the length, fold), km."""
    nb_x, nb_y = int(gw * c / big) + 3, int(gh * c / big) + 3
    head = np.full(nb_x * nb_y, -1)
    cap = 4_000_000
    nxt, X, Y, TX, TY = np.empty(cap, np.int64), np.empty(cap), np.empty(cap), np.empty(cap), np.empty(cap)
    T, F, SP = np.empty(cap), np.empty(cap, np.int64), np.empty(cap)
    n, folds = 0, 0
    bx, by = np.empty(20000), np.empty(20000)
    btx, bty = np.empty(20000), np.empty(20000)
    for k in range(len(px)):
        ct, st = math.cos(turn[k]), math.sin(turn[k])
        left = 0
        total = 0
        for way in (1.0, -1.0):
            x, y = px[k], py[k]
            ux, uy = 0.0, 0.0
            for it in range(int(0.5 * want[k] / step) + 1):
                if wrap:
                    x = x % (gw * c)
                i, j = int(x / c), int(y / c)
                if i < 0 or i >= gw or j < 0 or j >= gh or x < 0 or y < 0 or not ok[j, i] or (stops[k] and cross[j, i]):
                    break
                ax, ay = tx[j, i] * ct - ty[j, i] * st, tx[j, i] * st + ty[j, i] * ct
                if it == 0:
                    ax, ay = ax * way, ay * way
                elif ax * ux + ay * uy < 0:
                    ax, ay = -ax, -ay
                free = True
                qx, qy = int(x / big) + 1, int(y / big) + 1
                for b in range(max(qy - 1, 0), min(qy + 2, nb_y)):
                    for a in range(max(qx - 1, 0), min(qx + 2, nb_x)):
                        e = head[b * nb_x + a]
                        while e >= 0 and free:
                            dx, dy = x - X[e], y - Y[e]
                            half = 0.5 * (sp[k] + SP[e])
                            al, ac = (dx * TX[e] + dy * TY[e]) / (tip * half), (dx * TY[e] - dy * TX[e]) / (pack * half)
                            if al * al + ac * ac < 1.0:
                                free = False
                            e = nxt[e]
                        if not free:
                            break
                    if not free:
                        break
                if not free:
                    break
                if not (way < 0 and it == 0):
                    bx[total], by[total], btx[total], bty[total] = x, y, ax, ay
                    total += 1
                    left += way > 0
                ux, uy = ax, ay
                x, y = x + ax * step, y + ay * step
            if total == 0:
                break
        if total * step < max(shortest, aspect * sp[k]) or n + total > cap:
            continue
        for e in range(total):
            t = left + (e - left) if e >= left else left - 1 - e   # order from one tip to the other
            X[n], Y[n], TX[n], TY[n], SP[n], F[n] = bx[e], by[e], btx[e], bty[e], sp[k], k
            T[n] = ((total - 1 - t) + 0.5) / total if e >= left else (t + (total - left) + 0.5) / total
            q = (int(by[e] / big) + 1) * nb_x + int(bx[e] / big) + 1
            nxt[n], head[q] = head[q], n
            n += 1
        folds += 1
    return X[:n], Y[:n], T[:n], F[:n]


@njit(cache=True)
def _draw(X, Y, T, F, half, high, length, many, knot, low, c, gw, gh, wrap):
    """The folds as shares of their full height: every axis point paints a cos^2 ridge as wide as its lens is there.
    `knot` holds each chain's links as distances along it (`many` of them; the last is its tip), `low` their saddles."""
    out = np.zeros((gh, gw))
    for e in range(len(X)):
        nose = math.sin(math.pi * T[e]) ** 0.7       # run 3's plunge
        f = F[e]
        for q in range(many[f] - 1):                 # a linked chain dips at each link but does not open
            nose *= 1 - (1 - low[q, f]) * math.exp(-((T[e] * length[f] - knot[q, f]) / SADDLE_KM) ** 2)
        lens = half[f] * math.sqrt(nose)
        hw = max(lens, c)        # under a cell the ridge is drawn a cell wide and lower, or it breaks into beads
        r = int(hw / c) + 1
        i0, j0 = int(X[e] / c), int(Y[e] / c)
        for j in range(max(j0 - r, 0), min(j0 + r + 1, gh)):
            for i in range(i0 - r, i0 + r + 1):
                ii = i % gw if wrap else i
                if ii < 0 or ii >= gw:
                    continue
                d = math.hypot((i + 0.5) * c - X[e], (j + 0.5) * c - Y[e])
                if d < hw:
                    v = high[f] * nose * lens / hw * math.cos(math.pi * d / (2 * hw)) ** 2
                    if v > out[j, ii]:
                        out[j, ii] = v
    return out


def rings(X, Y, T, F):
    """Folds whose axis turns through more than 270 degrees from tip to tip: bar CB-F2's closed crest loops."""
    o = np.lexsort((T, F))
    f = F[o]
    d = np.unwrap(np.arctan2(np.diff(Y[o]), np.diff(X[o])))
    same = (f[1:] == f[:-1])[1:] & (f[1:] == f[:-1])[:-1]
    turn = np.bincount(f[1:-1][same], weights=np.diff(d)[same], minlength=1)
    return int((np.abs(turn) > np.radians(270)).sum())


def draws(w, ok, c, salt):
    """Every candidate on folded ground: its uniform draws (rows: place x, y, cross, width, links, spacing, turn, height,
    then MOST lengths and MOST saddles) and its place in km. One lattice square, one set of draws, whatever the grid."""
    gh, gw = ok.shape
    nx = int(round(gw * c / LATTICE_KM))
    keep = []
    for j in range(int(math.ceil(gh * c / LATTICE_KM))):
        u = np.random.default_rng([w.seed & 0xFFFFFFFF, salt, j]).uniform(1e-12, 1.0, (8 + 2 * MOST, nx))
        x, y = (np.arange(nx) + u[0]) * LATTICE_KM, (j + u[1]) * LATTICE_KM
        i, k = (x / c).astype(int), (y / c).astype(int)
        on = (i < gw) & (k < gh)
        on[on] = ok[k[on], i[on]]
        keep.append((u[:, on], x[on], y[on]))
    return tuple(np.concatenate([k[q] for k in keep], axis=-1) for q in range(3))


def whalebacks(w, g, zones=0, strike_on=0, link=0, long=0, sheets=0, cross=0, bury=0, vary=0, weak=0, spread=0, roll=0):
    """The fold field in metres: never negative, at most BR-3's amplitude (so at most 0.8 of `E`, bar CB-C2 b). Also
    the lengths placed, the room each took (folded ground over the axes' length, in spacings; about 1), and `rings`."""
    gh, gw = w.E.shape
    cover = 27.0 * w.tc * np.where(w.col // 2 == 1, WEAK_K if weak else 1.15, 1.0)  # 27 times the competent member
    lam = cover                                                                    # (Currie et al. 1962); BR-3's 1.15
    ok = (w.E > p1.E_TOE_M) & (w.S3 >= 0)
    base = w.col // 2 == 2                       # the column under the cell has no cover to slide on
    if zones:
        ok &= (np.isin(w.zone, FOLDED) & ~base) | (bool(sheets) & np.isin(w.zone, FOLDED + SHEETS))
    if sheets:
        lam = np.where(base | np.isin(w.zone, SHEETS), sheets * cover, cover)
    ok &= lam >= 2 * w.c                         # section 11.2's sampling rule: no fold under two cells (none on the planet)
    if not ok.any():
        return np.zeros(ok.shape), np.zeros(0), None, 0
    tx, ty = strike(w, g, strike_on)
    zone = cross_zones(w, g) if cross else np.zeros(ok.shape, bool)
    k = max(1, round(PLACE_KM / w.c))
    cp, pick = k * w.c, (slice(k // 2, None, k), slice(k // 2, None, k))       # the placing grid: every k-th cell
    ok_p = ok[pick]
    u, px, py = draws(w, ok_p, cp, 66 + roll)
    cell = (py / cp).astype(int), (px / cp).astype(int)
    n = len(px)
    # a chain of whalebacks: each length is the study's DEM draw, and each is linked on with chance `link`
    many = np.minimum(1 + (np.log(u[4]) / math.log(link)).astype(int), MOST) if link else np.ones(n, np.int64)
    part = np.clip(o8.LEN_MED_KM * np.exp(o8.LEN_SIGMA * ndtri(u[8:8 + MOST])), *o8.LEN_KM)
    knot = np.cumsum(part, 0)                    # distance along the chain where each link lies
    want = np.minimum(knot[many - 1, np.arange(n)], CHAIN_KM)
    # the longest chains are placed first, so they are not cut short by what already stands
    o = np.argsort(-want, kind="stable") if long else np.argsort(u[6], kind="stable")
    if spread:
        sp = lam[pick][cell][o] * np.clip(np.exp(spread * ndtri(u[5][o]) - 0.5 * spread ** 2), *SPREAD_CLIP)
    else:
        sp = lam[pick][cell][o] * np.clip(1.0 + o8.SPACING_SD * ndtri(u[5][o]), 0.5, 1.6)
    X, Y, T, F = _place(px[o], py[o], want[o], sp, np.radians(TURN_DEG) * ndtri(u[6][o]), u[2][o] < cross, tx[pick], ty[pick], ok_p, zone[pick], cp,
                        ok_p.shape[1], ok_p.shape[0], w.wrap, MIN_KM, ASPECT_MIN, PACK, TIP_GAP, STEP_KM, 1.01 * float(sp.max()))
    got = np.bincount(F, minlength=n) * STEP_KM
    half = (o8.HALF_WIDTH[0] + (o8.HALF_WIDTH[1] - o8.HALF_WIDTH[0]) * u[3][o]) * sp
    if vary:
        high = np.clip(np.exp(HEIGHT_SIGMA * ndtri(u[7][o]) - 0.5), 0.1, 1.0)
    else:
        high = o8.HEIGHT[0] + (o8.HEIGHT[1] - o8.HEIGHT[0]) * u[7][o]
    high *= np.minimum(1.0, got / (o8.FULL_ASPECT * sp))
    low = SADDLE[0] + (SADDLE[1] - SADDLE[0]) * u[8 + MOST:]
    share = _draw(X, Y, T, F, half, high, got, many[o], knot[:, o], low[:, o], w.c, gw, gh, w.wrap)
    fold = share * np.minimum(p1.FOLD_RELIEF_PER_KM * cover, p1.FOLD_HEIGHT_SHARE * np.maximum(w.E, 0))
    if bury:
        fold = np.maximum(fold - BURY_M * (1 - sd.smooth((w.E - BURY_E_M[0]) / (BURY_E_M[1] - BURY_E_M[0]))), 0.0)
    room = float(ok.sum() * w.c ** 2 / max(got.sum(), 1) / np.median(lam[ok]))
    return np.where(w.S3 >= 0, fold, 0.0), got[got > 0], round(room, 2), rings(X, Y, T, F)


def stage3(stem):
    """The world and its drained stage 3 (Ruling KQ a), made once per world. `w.S3` becomes the drained surface."""
    w = sd.World(stem)
    f = f"{sd.OUT}/d3_{stem}.npy"
    if not os.path.exists(f):
        np.save(f, w.stage3(fill=True, own=True))
    w.raw3, w.S3 = w.S3, np.load(f)
    return w


def build(w, g, arm):
    """One arm's finished stage-5 surface, its folds in metres, the lengths placed, the room each took and `rings`."""
    got, room, loops = np.zeros(0), None, None
    if arm == "none":
        fold = np.zeros(w.E.shape)
    elif arm == "before":
        lam = 27.0 * w.tc * np.where(w.col // 2 == 1, 1.15, 1.0)
        fold = o8.varied_whalebacks((g["cy"], g["cx"], g["m"], g["s"], g["d"]), w.E, lam, w.seed, w.E.shape)
    else:
        k = arm_of(arm)
        fold, got, room, loops = whalebacks(w, g, strike_on=k.pop("strike", 0), **k)
    S = np.where(w.S3 >= 0, w.S3 + fold, w.S3)
    return o8.syncline_fill(w, S, np.zeros(S.shape, bool)), fold, got, room, loops


def main(stem, *arms):
    """Builds and saves each arm; `read.py` prints the bars."""
    w = stage3(stem)
    g = flank.geometry(w, w.S3)
    for arm in arms:
        S, fold, got, room, loops = build(w, g, arm)
        np.savez_compressed(f"{sd.OUT}/f6_{stem}_{arm}.npz", S=S.astype(np.float32), fold=fold.astype(np.float32), S3=w.S3.astype(np.float32))
        q = np.percentile(got, (10, 50, 90)) if len(got) else (0, 0, 0)
        print(json.dumps(dict(world=stem, arm=arm, folds=len(got), placed_km=[round(float(v)) for v in q], fold_room=room, rings=loops,
                              over_08E=int((fold > 0.8 * np.maximum(w.E, 0) + 1e-6).sum()), where_E_is_0=int(((w.E <= 0) & (fold > 0)).sum()))), flush=True)


if __name__ == "__main__":
    main(sys.argv[1], *sys.argv[2:])
