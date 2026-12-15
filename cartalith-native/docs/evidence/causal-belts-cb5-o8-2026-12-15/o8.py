"""O8's prototype: the folds first, sediment-floored synclines, then the trunks taken from the rivers that form.

    python o8.py <stem> <share>      # share of trunks kept as older rivers that cut across the folds: 0 is arm A

Needs CB5_FIELDS (harness dumps, arm `c0+nf`) and CB5_OUT (scratch). Run `stage3_drain.py <stem>` of run 3's folder
first: this reads its drained stage 3 (`fill_own_basins`). Writes `<out>/o8_<stem>_<share>.npz` for `sheets.py`,
`pattern.py` and `grid.py`, and prints one JSON line. It is a measurement for an open owner question: nothing here is engine code, and
Ruling KK's order (trunks before folds) still stands. Constants are judgements unless a source is named (README
section 2 says which sources were only read as search summaries).

The order it tries:
1. drained stage 3 `S3`;
2. with share > 0: the older rivers, run 3's straight-across courses with their capped floors, pinned on `S3`;
3. whalebacks of varied length, spacing, width and height (`varied_whalebacks`), not faded at any river;
4. the synclines filled with graded sediment up to their lowest way out (`syncline_fill`);
5. plain D8 on that; every river leaving the belt with 1 000 km2 or more becomes a trunk (`emergent`);
6. its course is smoothed and wandered in km, its floor graded and capped, and pinned through the folds (`pin`);
7. the synclines are filled again, now to the level the pinned trunks set. That is the stage-5 surface the bars read.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb5-stage3-2026-12-15"))
import trunks as t3  # noqa: E402  run 3: capped floors, the straight-across courses, the wander
from stage3_drain import LOWLAND_M_KM, OUT, World, graded_fill, math, p1, p2  # noqa: E402

# --- The whalebacks. Lengths are the study's own DEM measurement of the Zagros (section 5.1), not a paper's. ---
LEN_MED_KM, LEN_P90_KM = 20.2, 61.0   # ridge bodies, median and 90th percentile, Zagros window
LEN_SIGMA = math.log(LEN_P90_KM / LEN_MED_KM) / 1.2816  # lognormal sigma that gives that 90th percentile: 0.86
LEN_KM = (6.0, 200.0)   # clip: one fold wide; Kabir Kuh, about 200 km (search summary)
SPACING_SD = 3.0 / 14.0  # spread of fold spacing round its mean: 14 +- 3 km in Fars (search summary)
HEIGHT = (0.5, 1.0)     # height as a share of BR-3's amplitude: Zagros relief "typically reaches 1000 m" (Mouthereau
                        # and Yamato 2011, abstract opened) and runs down to about 500 m (search summary)
FULL_ASPECT = 2.5       # a fold shorter than this many spacings is lower in proportion (the study's median aspect is 2.8)
HALF_WIDTH = (0.18, 0.32)  # anticline half-width, share of the spacing (run 3 used 0.25 everywhere; judgement)
RELAY = (0.2, 0.8)      # gap between whalebacks of one row, in spacings (judgement)
STAGGER_KM = 10.0       # a gap keeps this far from the gaps of the row before: half a median whaleback (section 11.1)
BEND, BEND_KM = 0.15, (30.0, 70.0, 130.0)  # the rows bend by this share of a spacing at each wavelength (judgement)

TRUNK_KM2 = 1000.0      # a trunk leaves the belt with at least this area: CB-R1's and the study's "big river"
HEAD_KM2 = 100.0        # and is followed up to this area: the study's channel threshold
AMPS = (2.5, 3.5, 3.0, 2.0, 4.0, 1.0)  # wander amplitudes tried in turn, km: inside a syncline floor (judgement)
TOE_CAP_M = 15.0        # at the toe a course is the river's own cells where the cap is less than this, too (judgement)
INCISE_M = 30.0         # a river stands this far below its own valley floor: terraces are tens of metres (judgement)
HOLD_M = 5.0            # and at least this far below the ground beside it (judgement)
SPLICE = 5              # cells of the river's own course put in on each side of a place that breaks the cap (judgement)
REDRAWS = 4             # times a trunk's line is drawn again when its river left it or it broke a rule (judgement)
CUT_M = 300.0           # a course cell cut deeper than this below the folded ground counts against a trial (judgement)


def varied_whalebacks(cells, E, lam, seed, shape):
    """Run 3's staggered rows with real spread in them. Run 3 built each row from the middles of the row before, which
    averages two lengths per row and so ends in equal pills; here every row draws its own lengths, and a length is
    drawn again when its gap would line up with a gap of the row before. Never negative, zero where `E` is zero."""
    fold = np.zeros(shape)
    cy, cx, cm, skm, dkm = cells
    lc, e = lam[cy, cx], E[cy, cx]
    h = np.zeros(len(cy))
    for m in np.unique(cm):
        here = np.flatnonzero(cm == m)
        rng = np.random.default_rng([seed & 0xFFFFFFFF, int(m) & 0xFFFFFFFF, 8])
        s, lm = skm[here], float(np.median(lc[here]))
        d = dkm[here] / lc[here]
        for km in BEND_KM:
            d = d + BEND * np.sin(2 * np.pi * (s / km + rng.uniform()))
        n = int(np.abs(d).max()) * 2 + 4
        w = np.clip(rng.normal(1.0, SPACING_SD, 2 * n), 0.5, 1.6)      # row widths in spacings, out both ways from 0
        edge = np.concatenate([-np.cumsum(w[:n])[::-1], [0.0], np.cumsum(w[n:])])
        row = np.searchsorted(edge, d, side="right") - 1
        gaps = np.array([-1e9])
        for r in range(row.min(), row.max() + 1):
            wr = edge[r + 1] - edge[r]
            pos, st, en, cut = s.min() - rng.uniform(0, 60), [], [], []
            while pos < s.max() + 1:
                for _ in range(20):
                    ln = float(np.clip(LEN_MED_KM * math.exp(LEN_SIGMA * rng.standard_normal()), *LEN_KM))
                    gap = lm * rng.uniform(*RELAY)
                    if np.abs(gaps - (pos + ln + gap / 2)).min() > STAGGER_KM:
                        break
                st.append(pos)
                en.append(pos + ln)
                cut.append(pos + ln + gap / 2)
                pos += ln + gap
            gaps = np.array(cut)
            sel = np.flatnonzero(row == r)
            if len(sel) == 0:
                continue
            st, en = np.array(st), np.array(en)
            k = len(st)
            high = rng.uniform(*HEIGHT, k) * np.minimum(1.0, (en - st) / (FULL_ASPECT * lm * wr))
            half, off = rng.uniform(*HALF_WIDTH, k), rng.uniform(-0.12, 0.12, k)
            i = np.clip(np.searchsorted(st, s[sel], side="right") - 1, 0, None)
            t = np.clip((s[sel] - st[i]) / (en[i] - st[i]), 0, 1)
            nose = np.where((s[sel] >= st[i]) & (s[sel] < en[i]), np.sin(np.pi * t) ** 0.7, 0.0)
            u = (d[sel] - 0.5 * (edge[r] + edge[r + 1])) / wr - off[i]
            hw = np.maximum(half[i] * np.sqrt(nose), 1e-6)             # the fold narrows to its noses: a lens, no pill
            prof = np.where(np.abs(u) < hw, np.cos(np.pi * u / (2 * hw)) ** 2, 0.0)
            amp = np.minimum(p1.FOLD_RELIEF_PER_KM * lc[here[sel]] * wr, p1.FOLD_HEIGHT_SHARE * e[here[sel]])
            h[here[sel]] = np.maximum(amp, 0) * high[i] * prof * nose
    fold[cy, cx] = h
    return fold


def syncline_fill(w, S, on):
    """Sediment in the belt's synclines, graded at run 3's 0.5 m/km so that each drains to its lowest way out. Basins
    that lie mostly outside the zones are left alone (run 3's rule). Trunk cells `on` get next to no grade, so a floor
    is raised only over ground that lies below it."""
    grade = np.where(w.zone == 0, LOWLAND_M_KM, t3.SYNCLINE_M_KM)
    grade[on] = LOWLAND_M_KM
    F = graded_fill(S, S < 0, w.wrap, w.c, grade, w.noise)
    lab, n = ndi.label(F > S + 1e-6, structure=np.ones((3, 3)))
    keep = np.bincount(lab[w.zone != 0], minlength=n + 1) > 0.5 * np.bincount(lab.ravel(), minlength=n + 1)
    keep[0] = False
    return np.where(keep[lab], F, S)


def donors(rec, acc):
    """Each cell's upstream neighbour with the most area (-1 at a head)."""
    i = np.flatnonzero(rec >= 0)
    i = i[np.argsort(acc.ravel()[i], kind="stable")]
    up = np.full(len(rec), -1, np.int64)
    up[rec[i]] = i  # ascending area, so the largest donor is written last
    return up


def emergent(w, S, belt, taken):
    """Rivers of 1 000 km2 or more that leave the belt on surface `S`, as cell paths from head to outlet, largest first.
    A river that leaves, returns and leaves again counts once, at its last way out. `taken` cells are older rivers'."""
    rec, acc = p2.d8(S, S < 0, w.wrap, w.c ** 2)
    a, b = acc.ravel(), belt.ravel()
    up = donors(rec, acc)
    out = np.flatnonzero(b & (rec >= 0) & (a >= TRUNK_KM2) & ~taken)
    out = out[~b[rec[out]]]
    used, paths = taken.copy(), []
    for o in sorted(out.tolist(), key=lambda i: -a[i]):
        path, i = [], o
        while i >= 0 and a[i] >= HEAD_KM2 and not used[i]:
            path.append(i)
            i = int(up[i])
        while path and not b[path[-1]]:
            path.pop()                    # the river rose outside the belt: the trunk starts at the belt's edge
        used[path] = True
        if len(path) >= 4:
            paths.append(path[::-1])
    return paths, rec, acc


def lowest_beside(sf, path, gw, wrap):
    """For each course cell, the lowest of its eight neighbours that are not on the course (inf if all are)."""
    p = np.array(path)
    y, x = p // gw, p % gw
    low = np.full(len(p), np.inf)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            yy, xx = y + dy, (x + dx) % gw if wrap else x + dx
            ok = (yy >= 0) & (yy < len(sf) // gw) & (xx >= 0) & (xx < gw)
            j = np.where(ok, yy * gw + xx, 0)
            low = np.where(ok & ~np.isin(j, p), np.minimum(low, sf[j]), low)
    return low


def strays(t, acc):
    """Whether trunk `t` breaks CB-R3a, CB-R5 or CB-R6 on the finished surface, whose drained area is `acc`."""
    f = acc.ravel()[t["path"]]
    return f[-1] < 0.95 * f.max() or t["run"] > 20 or t["over"] > 0


def pin(w, S3, Sf, cap, paths, taken, redraw=0):
    """Each emergent river as a trunk: the smoothed, wandered course in km, and its floor: a little under the filled
    ground at the river it stands for (`INCISE_M`, or the cap where that is less) and under the ground beside it, so
    that the river stays in it; falling all the way, and never below the cap. At the belt's toe, where the cap is less
    than one cell's fall, the course is the river's own cells (run 3's rule); so it is for a few cells round any place
    where the smoothed line would break the cap (`SPLICE`). Takes the first trial that breaks no rule, else the one
    that breaks least. `redraw` changes the wander's seed: `build` asks for a new line where a river left the last."""
    c, gw, gh = w.c, S3.shape[1], S3.shape[0]
    land, s3, sf, cp = (S3 >= 0).ravel(), S3.ravel(), Sf.ravel(), cap.ravel()
    shore = ndi.binary_dilation(S3 < 0, np.ones((3, 3), bool)).ravel()
    used, out = taken.copy(), []

    def lay(poly, guide, G):
        """The line `poly` as a trunk: its cells, floor, and what it breaks (None when it is too short)."""
        path = [i for i in p2.rasterise(poly, gw, gh, w.wrap) if land[i]]
        end = next((k for k in range(3, len(path)) if shore[path[k]]), len(path) - 1)
        path = path[:end + 1]             # a river that touches the sea has arrived
        if len(path) < 4:
            return None
        near = np.argmin(np.hypot(G[None, :, 0] - np.array(path)[:, None] % gw, G[None, :, 1] - np.array(path)[:, None] // gw), 1)
        fl = np.minimum(sf[path], sf[np.array(guide)[near]]) - np.minimum(INCISE_M, cp[path])
        fl = np.minimum(fl, lowest_beside(sf, path, gw, w.wrap) - HOLD_M)
        fall = 0.01 * np.arange(len(path))    # 1 cm a cell, so that plain D8 always finds the next course cell
        fl = np.maximum(fl, np.minimum(t3.cap_ahead(s3[path], cp[path]) + fall[-1], sf[path]))
        fl = np.minimum.accumulate(fl) - fall
        deep = (s3[path] - fl) > cp[path] + 0.5
        run = p2.straight_run_poly(poly) * c
        score = int(deep.sum()) + 50 * (run > 20) + 100 * int(used[path].sum()) + int((sf[path] - fl > CUT_M).sum())
        return dict(score=score, path=path, poly=poly, over=int(deep.sum()), run=run, fl=fl, ante=False, deep=deep, near=near)

    for n, guide in enumerate(paths):
        best = None
        G = np.array([[i % gw, i // gw] for i in guide], float)
        toe = len(guide) - 1
        while toe > 2 and cp[guide[toe]] < max(TOE_CAP_M, sf[guide[toe]] - t3.lowest_neighbour(Sf, guide[toe], w.wrap)):
            toe -= 1
        for trial, amp in enumerate(AMPS * 3 + (None,) * (redraw == REDRAWS)):  # None, last of all: the river's own cells
            if amp is None:
                poly = G
            else:
                poly = t3.course(guide[:toe + 1], gw, c, w.wrap, w.seed, 1 + n + 1000 * redraw, amp, 18 + trial)  # 18: the 3 km smoothing
                poly = np.concatenate([poly, G[toe + 1:]])
            t = lay(poly, guide, G)
            if t and t["over"] and amp is not None:
                path, near = np.array(t["path"]), t["near"]
                lab, k = ndi.label(ndi.binary_dilation(t["deep"], iterations=SPLICE))
                for r in range(k, 0, -1):     # from the outlet up, so that earlier indices stay right
                    q = np.flatnonzero(lab == r)
                    cell = np.stack([path[q[[0, -1]]] % gw, path[q[[0, -1]]] // gw], 1)
                    i, j = (int(np.argmin(np.hypot(*(poly - x).T))) for x in cell)
                    if i < j and near[q[0]] < near[q[-1]]:
                        poly = np.concatenate([poly[:i], G[near[q[0]]:near[q[-1]] + 1], poly[j + 1:]])
                t = min((x for x in (t, lay(poly, guide, G)) if x), key=lambda x: x["score"])
            if t and (best is None or t["score"] < best["score"]):
                best = dict(t, src=n)
            if best and best["score"] == 0:
                break
        if best is None or used[best["path"]].mean() > 0.2:
            continue
        used[best["path"]] = True
        out.append(best)
    return out


def older_rivers(w, S3, want):
    """`want` of run 3's straight-across trunks that keep CB-R5 and CB-R6, spread evenly along the fronts from a seeded start, with run 3's
    floors (100 m deep where the cap allows it). Also returns what the folds need: cells, spacing, cap, all strips."""
    trs, own, cells, lam, cap, _ = t3.route(w, S3)
    strips = [dict(t) for t in trs]
    order = sorted((k for k, t in enumerate(trs) if t["over"] == 0 and t["run"] <= 20), key=lambda k: (trs[k]["margin"], trs[k]["side"], trs[k]["s"]))
    want = min(want, len(order))
    phase = np.random.default_rng([w.seed & 0xFFFFFFFF, 9]).uniform()
    pick = [order[int((k + phase) * len(order) / want)] for k in range(want)]
    out, part = [], np.full(S3.shape, -1, np.int64)
    for k in pick:
        t = trs[k]
        fl, _, over = t3.floor(t["path"], S3, cap.ravel()[t["path"]], w)
        part[own == k] = len(out)
        out.append(dict(path=t["path"], poly=t["poly"], over=int(over.sum()), run=t["run"], fl=fl, ante=True))
    return out, part, cells, lam, cap, strips


def stamp(S, S3, trs):
    """`S` with the trunks' floors cut into it (never below 1 m, so no trunk floods), and the mask of their cells."""
    s, on = S.ravel().copy(), np.zeros(S.size, bool)
    for t in trs:
        s[t["path"]] = np.minimum(s[t["path"]], t["fl"])
        on[t["path"]] = True
    s = np.maximum(s, np.minimum(S3.ravel(), 1.0))
    return np.where(S3 >= 0, s.reshape(S.shape), S3), on.reshape(S.shape)


def front_crossings(w, S3, rec, acc):
    """CB-R1 at the mountain front: distinct rivers of 1 000 km2 or more that step from the fold belt or the internal
    zone onto ground with no belt, the foreland basin or the sea, per 100 km of front (`br4_measure.py`'s front)."""
    inside = np.isin(w.zone, (2, 9)) & (S3 >= 0)
    outside = np.isin(w.zone, (0, 1)) | (S3 < 0)
    front = inside & ndi.binary_dilation(outside)
    i = np.flatnonzero(inside.ravel() & (rec >= 0) & (acc.ravel() >= TRUNK_KM2))
    i = i[outside.ravel()[rec[i]]]
    hit = np.zeros(S3.size, bool)
    hit[i] = True
    n = ndi.label(ndi.binary_dilation(hit.reshape(S3.shape), np.ones((3, 3))), structure=np.ones((3, 3)))[1]
    return n, float(front.sum() * w.c)


def sections(strips, cells, side, m):
    """Front-to-divide distance by arc length on one side of margin `m`, from run 3's strips: (s, W_fd) sorted."""
    v = sorted((t["s"], t["wfd"]) for t in strips if t["margin"] == m and t["side"] == side)
    return np.array(v) if v else None


def hovius(strips, trs, cells, gw, c):
    """CB-R2 as `br4_measure.py` reads it: each trunk's front-to-divide distance over the distance from its outlet to
    the nearest other outlet, on sides of a margin with 8 trunks or more. Run 3's strips give the front-to-divide
    distance; they were spaced by this ratio, these trunks were not. Second list: the same over the mean spacing, since
    outlets that are spaced by chance stand half a mean spacing from their nearest neighbour and so read double."""
    cy, cx, cm, skm, dkm = cells
    at = dict(zip((cy * gw + cx).tolist(), range(len(cy))))
    groups = {}
    for t in trs:
        j = next((at[i] for i in reversed(t["path"]) if i in at), None)
        if j is not None:
            o = t["path"][-1]
            groups.setdefault((int(cm[j]), 1 if dkm[j] >= 0 else -1), []).append((float(skm[j]), o % gw, o // gw))
    out, mean = [], []
    for (m, side), g in groups.items():
        sec = sections(strips, cells, side, m)
        if len(g) < 8 or sec is None:
            continue
        g = np.array(g)
        d = np.hypot(g[:, None, 1] - g[None, :, 1], g[:, None, 2] - g[None, :, 2]) * c
        np.fill_diagonal(d, np.inf)
        wfd = np.interp(g[:, 0], sec[:, 0], sec[:, 1])
        out += list(wfd / np.maximum(d.min(1), c))   # two trunks can share an outlet cell: one cell apart at least
        mean += [float(np.median(wfd) / (np.ptp(g[:, 0]) / (len(g) - 1)))] * len(g)
    return out, mean


def middle_lines(strips, cells):
    """The line halfway from the divide to the front on each side of each margin, as polylines in cells: where the
    study drew its line on the real belts ("the crest or the middle of the folded belt"), for its crossing count."""
    cy, cx, cm, skm, dkm = cells
    out = []
    for m in np.unique(cm):
        for side in (1, -1):
            sec = sections(strips, cells, side, m)
            if sec is None:
                continue
            here = (cm == m) & (side * dkm > 0)
            half = 0.5 * np.interp(skm, sec[:, 0], sec[:, 1])
            near = here & (np.abs(side * dkm - half) < 0.1 * half + 2)
            line = []
            for s0 in np.arange(sec[0, 0], sec[-1, 0] + 1, 25.0):     # a point each 25 km, as coarse as the study's
                q = near & (np.abs(skm - s0) < 12.5)
                if q.any():
                    line.append((float(np.median(cx[q])), float(np.median(cy[q]))))
            if len(line) > 2:
                out.append(line)
    return out


def build(w, S3, share, want):
    """Steps 2 to 7 of the module note. Returns the stage-5 surface, the trunks, their own ground and what they cut."""
    belt = (w.E > p1.E_TOE_M) & (S3 >= 0)
    older, part, cells, lam, cap, strips = older_rivers(w, S3, want if share else 0)
    none = np.zeros(S3.size, bool)
    folds = np.where(S3 >= 0, S3 + varied_whalebacks(cells, w.E, lam, w.seed, S3.shape), S3)
    Sa, on = stamp(folds, S3, older)
    Sf = syncline_fill(w, Sa, on)
    paths, rec, _ = emergent(w, Sf, belt, on.ravel())
    cid = np.full(S3.size, -1, np.int64)
    for k, p in enumerate(paths):
        cid[p] = k
    shed = p2.first_course(rec, cid).reshape(S3.shape)   # each emergent river's own ground, before anything is pinned
    young = pin(w, S3, Sf, cap, paths, on.ravel() if older else none)
    for again in range(1, REDRAWS + 2):
        trs = older + young
        Sb, on = stamp(folds, S3, trs)
        S5 = syncline_fill(w, Sb, on)
        if again > REDRAWS:
            break
        _, acc = p2.d8(S5, S3 < 0, w.wrap, w.c ** 2)
        bad = [t for t in young if strays(t, acc)]
        if not bad:
            break
        keep = [t for t in young if not any(t is x for x in bad)]
        held = none.copy()
        for t in older + keep:
            held[t["path"]] = True
        new = pin(w, S3, Sf, cap, [paths[t["src"]] for t in bad], held, again)
        for t in new:
            t["src"] = bad[t["src"]]["src"]
        young = keep + new
    return dict(S5=S5, Sf=Sf, folds=folds, trs=trs, older=older, part=part, shed=shed, paths=paths, cells=cells, strips=strips, on=on, belt=belt, lam=lam)


def read(w, S3, b):
    """Every bar of section 11.5 that CB-5 is judged on, as written, then the measures that can still fail."""
    S5, trs, n0 = b["S5"], b["trs"], len(b["older"])
    rec, acc = p2.d8(S5, S3 < 0, w.wrap, w.c ** 2)
    a = acc.ravel()
    cid = np.full(S5.size, -1, np.int64)
    for k, t in enumerate(trs):
        cid[t["path"]] = k
    lab = p2.first_course(rec, cid).reshape(S5.shape)
    # an emergent trunk keeps the index of the river it came from: `pin` may have dropped some
    src = {p: k for k, path in enumerate(b["paths"]) for p in path}
    r3a, r3b, r3, kept = [], [], [], []
    for k, t in enumerate(trs):
        f = a[t["path"]]
        if t["ante"]:
            m = b["part"] == k
        else:
            votes = [src[i] for i in t["path"] if i in src]
            m = b["shed"] == max(set(votes), key=votes.count) if votes else np.zeros(S5.shape, bool)
        area = m.sum() * w.c ** 2
        r3a.append(f[-1] / f.max() >= 0.95)
        r3b.append((lab[m] == k).mean() if area else 0.0)
        r3.append(f[-1] >= 0.5 * area if area else False)
    n, front_km = front_crossings(w, S3, rec, acc)
    r2, r2m = hovius(b["strips"], trs, b["cells"], S5.shape[1], w.c)
    away = w.land0 & ~w.zones
    cut = np.concatenate([np.maximum(b["folds"].ravel()[t["path"]] - S5.ravel()[t["path"]], 0) for t in trs]) if trs else np.zeros(1)
    sin = [np.hypot(*np.diff(t["poly"], axis=0).T).sum() / max(math.hypot(*(t["poly"][-1] - t["poly"][0])), 1e-9) for t in trs]
    laid = (S5 - b["folds"])[b["belt"]]
    med = lambda v: round(float(np.median(v)), 2) if len(v) else None  # noqa: E731
    share = lambda v: round(float(np.mean(v)), 2) if len(v) else None  # noqa: E731
    return dict(
        trunks=len(trs), older=n0,
        R4_basins=w.basins(S5)[0], R4_unpinned=w.basins(b["Sf"])[0], R3a=share(r3a), R3b=med(r3b), R3b_older=med(r3b[:n0]), R3b_young=med(r3b[n0:]), R3=share(r3),
        R5_sinuosity=med(sin), R5_straight=sum(t["run"] > 20 for t in trs), R5_longest=round(max([t["run"] for t in trs], default=0)),
        R6_cells=sum(t["over"] for t in trs), R6_trunks=sum(t["over"] > 0 for t in trs),
        rms_outside=round(float(np.sqrt(((S5 - w.S3)[away] ** 2).mean())), 2),
        R1_front=round(100 * n / front_km, 2), R1_rivers=n, front_km=round(front_km), R2=med(r2), R2_mean=med(r2m), R2_outlets=len(r2),
        belt_on_trunks=round(float((lab[b["belt"]] >= 0).mean()), 2),  # share of the whole belt whose water meets a trunk
        cut_p50_p90_max=[round(float(x)) for x in (*np.percentile(cut, (50, 90)), cut.max())],
        sediment_share=round(float((laid > 1).mean()), 2), sediment_p50_p90=[round(float(x)) for x in np.percentile(laid[laid > 1], (50, 90))] if (laid > 1).any() else None,
    ), lab


def main(stem, share):
    """One world, one share. The number of older rivers is the share times the trunks arm A found on that world."""
    share = float(share)
    w = World(stem)
    S3 = np.load(f"{OUT}/st3_{stem}.npz")["fill_own_basins"].astype(float)
    a_file = f"{OUT}/o8n_{stem}.txt"
    want = 0
    if share:
        want = max(1, round(share * int(open(a_file).read())))
    spacing = float(np.median(27.0 * w.tc[w.E > p1.E_TOE_M])) / w.c
    if spacing < 2:  # section 11.2's sampling rule: no fold and no trunk narrower than two cells
        rec, acc = p2.d8(S3, S3 < 0, w.wrap, w.c ** 2)
        n, km = front_crossings(w, S3, rec, acc)
        away = w.land0 & ~w.zones
        print(json.dumps(dict(world=stem.replace("_c0+nf", ""), share=round(share, 2), trunks=0, cells_per_fold=round(spacing, 1), R4_basins=w.basins(S3)[0],
                              rms_outside=round(float(np.sqrt(((S3 - w.S3)[away] ** 2).mean())), 2), R1_front=round(100 * n / km, 2), R1_rivers=n, front_km=round(km))), flush=True)
        return
    b = build(w, S3, share, want)
    res, lab = read(w, S3, b)
    if not share:
        open(a_file, "w").write(str(res["trunks"]))
    print(json.dumps(dict(world=stem.replace("_c0+nf", ""), share=round(share, 2), **res)), flush=True)
    on = np.zeros(S3.size, np.uint8)
    for t in b["trs"]:
        on[t["path"]] = 2 if t["ante"] else 1
    np.savez_compressed(f"{OUT}/o8_{stem}_{share:.2f}.npz", S3=S3, S5=b["S5"], Sf=b["Sf"], folds=b["folds"], on=on.reshape(S3.shape), lab=lab, belt=b["belt"],
                        lines=np.array(json.dumps(middle_lines(b["strips"], b["cells"]))))


if __name__ == "__main__":
    main(*sys.argv[1:3])
