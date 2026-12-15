"""CB-5's trunks (stage 4) and stand-in whalebacks (stage 5) on a drainable stage 3: every section 11.5 bar, and where
the belt's water goes when it misses its trunk. Run `stage3_drain.py <stem>` first; it saves the stage-3 arms.

    python trunks.py <stem> <arm>            # arm: s3 | fill_own_basins | all_three
    python trunks.py <stem> <arm> save      # also saves the arrays `sheets.py` draws

What differs from run 2's `cb5_proto2.py`, each for a bar run 2 missed, and none of them a held corridor or O7:
- the wander is wider (amplitude to 4 km at 17 and 31 km) and re-drawn when a course runs straight (CB-R5);
- the floor never goes below its cap: the head moves down to where the cap can hold a falling floor (CB-R6);
- at the toe, where the cap is less than one cell's fall, the course is the ground's own stream (CB-R3a);
- whaleback rows no longer run out (run 2 lost one whaleback per train; README section 3).
"""
import sys

import numpy as np
from scipy import ndimage as ndi

from stage3_drain import OUT, World, graded_fill, math, p1, p2

CAP = 0.5               # the cap: half the local fold amplitude, run 2's `c2`
HOLD_M = 100.0          # least incision asked for where the cap allows it (judgement)
WANDER_KM = (17.0, 31.0)  # wavelengths of the lateral wander (judgement; run 2 used 11 and 29)
AMPS = (3.0, 2.0, 4.0, 1.2, 0.5, 0.0)  # amplitudes tried in turn, km (judgement)
CLIMB = 0.5             # km of detour per metre climbed on `S3`, ten times run 2's, so the guide goes round hills
SYNCLINE_M_KM = 0.5     # grade of the diagnostic syncline fill (judgement)
TILT_M_KM_E = 0.35 / 150.0  # run 1's lengthwise fall toward the trunk, per km along strike and metre of `E`


def course(guide, gw, c, wrap, seed, key, amp, trial):
    """The guide smoothed (5 km, then 3 km after 18 tries) and pushed sideways by two sines; a polyline in cells."""
    ys = np.array([i // gw for i in guide], float)
    xs = np.array([i % gw for i in guide], float)
    if wrap:
        xs = xs[0] + np.concatenate([[0.0], np.cumsum((np.diff(xs) + gw / 2) % gw - gw / 2)])
    P = np.stack([xs, ys], 1) * c
    s = np.concatenate([[0.0], np.cumsum(np.hypot(*np.diff(P, axis=0).T))])
    t = np.linspace(0, s[-1], max(int(s[-1] / (c / 2)), 2) + 1)
    Q = np.stack([np.interp(t, s, P[:, k]) for k in (0, 1)], 1)
    R = np.stack([ndi.gaussian_filter1d(Q[:, k], (5.0, 3.0)[trial // 18] / (c / 2), mode="nearest") for k in (0, 1)], 1)
    f = (t / max(t[-1], 1e-9))[:, None]
    R += (1 - f) * (Q[0] - R[0]) + f * (Q[-1] - R[-1])  # both ends stay where the guide put them
    d = np.gradient(R, axis=0)
    n = np.stack([-d[:, 1], d[:, 0]], 1) / np.maximum(np.hypot(d[:, 0], d[:, 1]), 1e-9)[:, None]
    rng = np.random.default_rng([seed & 0xFFFFFFFF, int(key * 1000) & 0xFFFFFFFF, trial])
    off = sum(np.sin(2 * np.pi * t / (lam * rng.uniform(0.85, 1.15)) + rng.uniform(0, 2 * np.pi)) for lam in WANDER_KM)
    R += n * (off * amp / len(WANDER_KM) * np.clip(np.minimum(t, t[-1] - t) / 5.0, 0, 1))[:, None]
    return R / c


def lowest_neighbour(S, i, wrap, skip=()):
    """Height of the lowest of cell `i`'s eight neighbours that is not in `skip`."""
    gh, gw = S.shape
    y, x = divmod(i, gw)
    m = math.inf
    for yy in (y - 1, y, y + 1):
        for xx in (x - 1, x, x + 1):
            if wrap:
                xx %= gw
            if 0 <= yy < gh and 0 <= xx < gw and (yy, xx) != (y, x) and yy * gw + xx not in skip:
                m = min(m, S[yy, xx])
    return m


def cap_ahead(s3, cap):
    """The highest cap line from each cell to the outlet: a floor above it never has to dig below a cap later."""
    return np.maximum.accumulate((s3 - cap)[::-1])[::-1]


def floor(path, S3, cap, w):
    """Run 1's graded profile held between `HOLD_M` and the cap, and falling to the outlet. Returns the floor, the
    depth below `S3`, and the cells deeper than their cap (CB-R6, with 0.5 m of rounding)."""
    ys, xs, fl, _ = p1.graded_floor(path, S3, S3, S3.shape[1], w.c, w.wrap)
    s3 = S3[ys, xs]
    fl = np.maximum(np.minimum(fl, s3 - np.minimum(cap, HOLD_M)), np.minimum(cap_ahead(s3, cap), s3))
    fl = np.minimum.accumulate(fl)
    return fl - 0.01 * np.arange(len(fl)), s3 - fl, (s3 - fl) > cap + 0.5


def route(w, S3):
    """The trunks on `S3`: run 1's outlets and catchments, a least-cost guide, then the first wander that keeps
    CB-R5 and CB-R6. Returns (trunks, owner map, margin cells, fold spacing in km, cap in m, how many were dropped)."""
    c, wrap, (gh, gw) = w.c, w.wrap, S3.shape
    land = (S3 >= 0).ravel()
    lam = 27.0 * w.tc * np.where(w.col // 2 == 1, 1.15, 1.0)  # run 2's fold spacing from crust thickness and facies
    cap = (CAP * np.minimum(p1.FOLD_RELIEF_PER_KM * lam, p1.FOLD_HEIGHT_SHARE * np.maximum(w.E, 0))).ravel()
    trs, owner, cells = p1.trunks(w.d, w.stem, w.js, S3, w.E, w.zone, S3, S3 >= 0, wrap, w.seed)
    cost = 1.0 + p1.WANDER_A * p1.wander_noise(gw, gh, w.js["frame"], w.seed).ravel()
    shore = (ndi.binary_dilation(S3 < 0, np.ones((3, 3), bool))).ravel() & land
    E, H = w.E.ravel(), S3.ravel()
    rec, _ = p2.d8(S3, S3 < 0, wrap, c * c)
    old, p1.CLIMB_K = p1.CLIMB_K, CLIMB
    kept = []
    for tid, t in enumerate(trs):
        ok = (owner == tid).ravel().copy()
        ok[[t["outlet"], t["head"]]] = True
        ok = ndi.binary_dilation(ok.reshape(gh, gw), np.ones((3, 3), bool)).ravel() & land
        guide = p1.dijkstra(cost, H, ok, int(t["head"]), int(t["outlet"]), gw, gh, c, wrap) or t["path"]
        best = None
        for trial, amp in enumerate(AMPS * 6):
            poly = course(guide, gw, c, wrap, w.seed, t["s"], amp, trial)
            path = [i for i in p2.rasterise(poly, gw, gh, wrap) if land[i]] or list(guide)
            k = next((k for k in range(max(len(path) - 3, 0)) if H[path[k]] >= cap_ahead(H[path[k:]], cap[path[k:]])[0] - 1e-6),
                     max(len(path) - 3, 0))  # the head: the first cell from which the floor can fall within its cap
            path = path[k:]
            q = next((q for q in range(2, len(path)) if E[path[q]] <= p1.E_TOE_M or shore[path[q]]), len(path) - 1)
            while q > 2 and cap[path[q]] < H[path[q]] - lowest_neighbour(S3, path[q], wrap):
                q -= 1  # the cap cannot hold one cell's fall here, so the pins end and the ground's stream takes over
            path = path[:q + 1]
            seen, i = set(path), path[-1]
            while E[i] > p1.E_TOE_M and not shore[i] and (j := int(rec[i])) >= 0 and j not in seen:
                path.append(j)
                seen.add(j)
                i = j
            if len(path) < 3:
                continue
            fl, _, over = floor(path, S3, cap[path], w)
            # cells where a neighbour off the course is lower than the next course cell: the river would leave there
            leak = sum(lowest_neighbour(S3, path[k], wrap, seen) < fl[k + 1] for k in range(len(path) - 1) if cap[path[k]] >= 1 and fl[k] > 0)
            at = lambda i: np.array([i % gw, i // gw], float)  # noqa: E731
            P = poly[np.argmin(np.hypot(*(poly - at(path[0])).T)):]
            e = np.argmin(np.hypot(*(P - at(path[min(q, len(path) - 1)])).T))
            P = np.concatenate([P[:e + 1], np.array([at(i) for i in path[q + 1:]]).reshape(-1, 2)])
            run = p2.straight_run_poly(P) * c
            score = int(over.sum()) + 5 * (run > 20) + leak
            if best is None or score < best[0]:
                best = (score, path, P, int(over.sum()), run)
            if score == 0:
                break
        if best is None or 2 * float(np.median(lam.ravel()[best[1]])) / c < 2.0:
            continue  # CB-R6: no trunk narrower than two cells
        t.update(path=best[1], poly=best[2], over=best[3], run=best[4], outlet=best[1][-1], tid0=tid)
        kept.append(t)
    p1.CLIMB_K = old
    own = np.full(S3.shape, -1, np.int64)
    for k, t in enumerate(kept):
        own[owner == t["tid0"]] = k
    return kept, own, cells, lam, cap.reshape(gh, gw), len(trs) - len(kept)


def whalebacks(cells, E, lam, seed, shape):
    """`p2.stag_whalebacks` with each row long enough that no train runs out: staggered whalebacks, each row's gaps
    against the middles of the row before. The assert is the check run 2's version would have failed."""
    fold = np.zeros(shape)
    if cells is None:
        return fold
    cy, cx, cm, skm, dkm = cells
    lc = lam[cy, cx]
    row = np.floor(dkm / lc + 0.5).astype(np.int64)
    u = dkm / lc - row
    prof = np.where(np.abs(u) < 0.25, np.cos(2 * np.pi * u) ** 2, 0.0)
    nose = np.zeros(len(cy))
    for m in np.unique(cm):
        here = cm == m
        rows = range(int(row[here].min()), int(row[here].max()) + 1)
        pad = 80.0 + 40.0 * len(rows)  # each row is shorter by one whaleback, about 40 km
        lo, hi = skm[here].min() - pad, skm[here].max() + pad
        rng = np.random.default_rng([seed & 0xFFFFFFFF, int(m) & 0xFFFFFFFF, 7])
        prev = None
        for r in rows:
            if prev is None:
                st, en, pos = [], [], lo
                while pos < hi:
                    ln = math.exp(math.log(p1.WB_MEDIAN_KM) + p1.WB_SIGMA * rng.standard_normal())
                    st.append(pos)
                    en.append(pos + ln)
                    pos += ln * (1 + rng.uniform(*p1.WB_GAP))
            else:
                a, b = prev
                ln = b - a
                mid = 0.5 * (a + b) + rng.uniform(-0.1, 0.1, len(a)) * ln
                gap = np.minimum(rng.uniform(*p1.WB_GAP, len(a)) * ln, (1 - 2 * p2.NOSE_SHARE) * ln)
                st, en = (mid + gap / 2)[:-1], (mid - gap / 2)[1:]
            st, en = np.array(st), np.array(en)
            prev = (st, en)
            sel = np.flatnonzero(here & (row == r))
            if len(sel) == 0:
                continue
            v = skm[sel]
            assert st[0] < v.min() and en[-1] > v.max(), "a whaleback row ran out before the belt did"
            i = np.searchsorted(st, v, side="right") - 1
            tt = np.clip((v - st[i]) / np.maximum(en[i] - st[i], 1e-9), 0, 1)
            nose[sel] = np.where(v < en[i], np.sin(np.pi * tt) ** 0.7, 0.0)
    fold[cy, cx] = np.minimum(p1.FOLD_RELIEF_PER_KM * lc, p1.FOLD_HEIGHT_SHARE * E[cy, cx]) * prof * nose
    return fold


def bars(w, S, S3, trs, own, cid, name):
    """CB-R3, R3a, R3b and CB-R4 on surface `S` with plain D8, and where the owned water ends up."""
    rec, acc = p2.d8(S, S3 < 0, w.wrap, w.c ** 2)
    lab = p2.first_course(rec, cid).reshape(S.shape)
    r3, r3a, r3b, any_ = [], [], [], []
    for k, t in enumerate(trs):
        m, a = own == k, acc.ravel()[t["path"]]
        r3.append(a[-1] / (m.sum() * w.c ** 2) >= 0.5)
        r3a.append(a[-1] / a.max() >= 0.95)
        r3b.append((lab[m] == k).mean())
        any_.append((lab[m] >= 0).mean())
    end = np.where((rec < 0) | (cid >= 0), np.arange(len(rec)), rec)
    for _ in range(40):  # pointer doubling: 2^40 steps downstream, or the first course cell or pit
        end = end[end]
    o, belt = own.ravel(), (np.isin(w.zone, p1.BELT) & (S3 >= 0)).ravel()  # reaching the sea is leaving the belt
    m = o >= 0
    mine, hit = cid[end] == o, cid[end] >= 0
    print(f"  {name}: CB-R3a {np.mean(r3a):.2f}  CB-R3b {np.median(r3b):.2f}  CB-R3 {np.mean(r3):.2f}  any course {np.median(any_):.2f}"
          f"  CB-R4 {w.basins(S)[0]}  | water ends: own {mine[m].mean():.2f} other {(hit & ~mine)[m].mean():.2f}"
          f" pit in belt {(~hit & belt[end])[m].mean():.2f} leaves belt {(~hit & ~belt[end])[m].mean():.2f}", flush=True)
    return acc, lab


def outlets(w, S, S3, n):
    """How the belt's water leaves it when nothing is placed: outlets carrying half and 80 % of the belt's area."""
    rec, acc = p2.d8(S, S3 < 0, w.wrap, w.c ** 2)
    b = ((w.E > p1.E_TOE_M) & (S3 >= 0)).ravel()
    i = np.flatnonzero(b & (rec >= 0))
    i = i[~b[rec[i]]]
    share = np.cumsum(np.sort(acc.ravel()[i])[::-1]) / (b.sum() * w.c ** 2)
    print(f"  no trunks, whalebacks + graded synclines: {np.searchsorted(share, 0.5) + 1} outlets carry 50 % of the belt, "
          f"{np.searchsorted(share, 0.8) + 1} carry 80 %; {n} trunks were placed", flush=True)


def main(stem, arm, save=None):
    """Prints one arm's bars, then the diagnostics that say why CB-R3b fails."""
    w = World(stem)
    S3 = np.load(f"{OUT}/st3_{stem}.npz")[arm].astype(float)
    land = S3 >= 0
    trs, own, cells, lam, cap, dropped = route(w, S3)
    if not trs:
        print(f"{stem} {arm}: no trunk kept, {dropped} dropped by the two-cell rule (CB-R6)")
        return
    S4 = S3.ravel().copy()
    cid = np.full(S4.size, -1, np.int64)
    depth = []
    for k, t in enumerate(trs):
        fl, d, _ = floor(t["path"], S3, cap.ravel()[t["path"]], w)
        S4[t["path"]] = np.minimum(S4[t["path"]], fl)
        cid[t["path"]] = k
        depth.append(np.median(d))
    S4 = np.where(land, np.maximum(S4.reshape(S3.shape), np.minimum(S3, 1.0)), S3)
    on = (cid >= 0).reshape(S3.shape)
    # whalebacks fade to nothing at the course over one fold spacing, as run 2's did
    km = ndi.distance_transform_edt(~on) * w.c
    fade = 1 - np.where(on, 1.0, np.where(km < lam, 0.5 * (1 + np.cos(np.pi * np.clip(km / lam, 0, 1))), 0.0) * (w.E > p1.E_MIN_M))
    sin = [np.hypot(*np.diff(t["poly"], axis=0).T).sum() / max(math.hypot(*(t["poly"][-1] - t["poly"][0])), 1e-9) for t in trs]
    run = [t["run"] for t in trs]
    print(f"{stem} {arm}: {len(trs)} trunks, {dropped} dropped; CB-R5 sinuosity {np.median(sin):.2f}, {sum(r > 20 for r in run)} straight over 20 km "
          f"(longest {max(run):.0f}); CB-R6 {sum(t['over'] for t in trs)} cells below the cap on {sum(t['over'] > 0 for t in trs)} trunks; median incision {np.median(depth):.0f} m", flush=True)
    fold = whalebacks(cells, w.E, lam, w.seed, S3.shape)
    S5 = np.where(land, S4 + fold * fade, S3)
    acc5, _ = bars(w, S5, S3, trs, own, cid, "stage 5")
    # from here on, diagnostics that are not the design
    even = np.full(S3.shape, SYNCLINE_M_KM)
    fillet = lambda S: graded_fill(S, S < 0, w.wrap, w.c, even, w.noise)  # noqa: E731
    Sf = fillet(S5)
    accf, labf = bars(w, Sf, S3, trs, own, cid, "stage 5 + graded synclines (diagnostic)")
    cy, cx, _, skm, _ = cells
    o = own[cy, cx]
    far = np.zeros(S3.shape)
    far[cy, cx] = np.where(o >= 0, np.abs(skm - np.array([t["s"] for t in trs])[o]), 0.0)
    for x in (1, 4):
        S = np.where(land, S4 + (fold + x * TILT_M_KM_E * np.maximum(w.E, 0) * far) * fade, S3)
        bars(w, fillet(S), S3, trs, own, cid, f"  the same with the synclines tilted to the trunk x{x} (diagnostic)")
    outlets(w, fillet(np.where(land, S3 + fold, S3)), S3, len(trs))
    q = np.percentile(far[cy, cx][o >= 0], [50, 75, 90])
    print(f"  ground to its own trunk along strike: {q[0]:.0f} / {q[1]:.0f} / {q[2]:.0f} km at the 50th / 75th / 90th percentile", flush=True)
    if save:
        np.savez_compressed(f"{OUT}/fr_{stem}_{arm}.npz", S3=S3, S5=S5, Sf=Sf, acc5=acc5, accf=accf, own=own, lab=labf, on=on)


if __name__ == "__main__":
    main(*sys.argv[1:4])
