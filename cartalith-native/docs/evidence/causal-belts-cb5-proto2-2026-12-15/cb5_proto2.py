"""CB-5's second Python prototype (MOUNTAIN_BELT_REALISM_STUDY.md section 11.8, "The next prototype run"): the revised
stages 4 and 5 of section 11.1 (commit 6efafe60) on the engine's own stage-3 surface `S3 = L + E`.

What it does, on one `mrb_belts` field dump (`MRB_FIELDS`, arm `c0`), with the harness's `.s3.f32` and `.ground.f32`:

1. `S3`, stage 3's surface exactly as `belt::join_envelope` forms it (metres above the sea, the sidecar's `sea` and
   `mpu`); `E` (`.env.f32`); the zones; the fold wavelength (27 x `.tc.f32`, x1.15 over salt).
2. Stage 4 (revised): outlets every `W_fd / 2.1` along the front, catchments between neighbours, one collision trunk in
   three antecedent (all as the first prototype, `cb5_proto.py`). The guide is a least-cost path on `S3` with the
   25 km wander term; **the course is that guide as a polyline in km, Gaussian-smoothed (`SMOOTH_KM`) and given
   curvature noise (`CURV_A_KM` at `CURV_KM`)**, rasterised at a quarter cell. **The floor** is the first prototype's
   concave graded profile, **capped** at a share of the local fold amplitude below `S3` (an eighth, a quarter, a half;
   `unc` is the uncapped comparator), then held non-increasing toward the outlet. **No valley sides, no tilt.** A
   trunk whose corridor (twice the local wavelength, the corridor weight's reach each side) is under two cells is
   dropped, and counted.
3. Stage 5 (revised): whalebacks as `cb5_proto.py` (trains one wavelength apart across strike, lognormal lengths,
   cos^2 over half the wavelength, flat synclines, amplitude min(110 m/km x lambda, 0.8 E)), times one minus the
   corridor weight. Arms: `rand` (random relay gaps, the baseline), `stag` (staggered: train k+1's gaps sit at the
   middle of train k's whalebacks, so every gap is covered on both sides across strike and no gap lines up over two
   trains), `stag_fall` (`stag` with each catchment's syncline floors raised by an explicit fall along strike to its
   trunk, at the culmination term's mean slope 0.35 x E / 150 km per km).
4. Measures: on a **plain D8** of each stage-5 surface (steepest descent, no fill; a pit ends a path): CB-R3 (outlet
   cell carries at least half its catchment), CB-R3a (outlet flow at least 0.95 of the most flow on the course),
   CB-R3b (median share of a catchment whose water first meets its own course), the share meeting any course;
   CB-R4 (closed basins over 25 km^2 touching the belt, priority-flood fill as `br4_basins.py`); CB-R5 on the
   polylines (sinuosity, straight runs within one cell over 20 km); CB-R6 (course cells whose floor is deeper than
   the cap); the RMS move where `E` is 0; the share of syncline-floor cells whose fall along strike reaches their
   trunk monotonically. Frames at x1 and x4 with drainage, courses and outlets.

Must never write to the dump folder. Prints one JSON line per world, writes `<stem>_cb5b.json` and frames to `<out>`.
Usage: python -I cb5_proto2.py <fields_dir> <stem> <out_dir>
"""
import heapq
import json
import math
import os
import sys

import numpy as np
from PIL import Image
from scipy import ndimage as ndi
from scipy.spatial import cKDTree

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "causal-belts-cb5-proto-2026-12-15"))
import cb5_proto as p1  # noqa: E402  the first prototype: margins, outlets, Dijkstra, whalebacks, flood, hillshade

BELT = p1.BELT
CAPS = {"c8": 0.125, "c4": 0.25, "c2": 0.5, "unc": None}   # floor depth cap, share of the local fold amplitude
SMOOTH_KM = 5.0        # Gaussian smoothing of the guide, km (about three 1.56 km cells: removes the grid's jogs); judgement
CURV_KM = (11.0, 29.0)  # curvature-noise wavelengths along the course, km; judgement
CURV_A_KM = 1.2        # curvature-noise amplitude (lateral offset), km; judgement
CULM_DEPTH, CULM_HALF_KM = 0.35, 150.0  # section 11.1 stage 3's culmination term: 0.35 over 300 km (mean slope over half)
NOSE_SHARE = 0.2       # a whaleback's nose, share of its length (the stagger covers a gap plus a nose); judgement
CAPTURE = 0.5
DELIVER = 0.95


def load(d, stem):
    js = json.load(open(os.path.join(d, stem + ".json")))
    gw, gh = js["gw"], js["gh"]

    def raw(ext, dt):
        return np.fromfile(os.path.join(d, f"{stem}.{ext}"), dt).reshape(gh, gw)

    S3 = raw("s3.f32", "<f4").astype(np.float64)
    L = raw("ground.f32", "<f4").astype(np.float64)
    E = raw("env.f32", "<f4").astype(np.float64)
    zone = raw("zone.u8", np.uint8)
    tc = raw("tc.f32", "<f4").astype(np.float64)
    col = raw("col.u8", np.uint8)
    return js, S3, L, E, zone, tc, col


def smooth_course(path, gw, c, wrap, seed, s_key):
    """The guide (grid path) as a polyline in km: resampled at half a cell, Gaussian-smoothed over SMOOTH_KM with both
    ends pinned, then offset sideways by a seeded curvature noise (two sines at CURV_KM, amplitude CURV_A_KM, tapered
    to zero over 5 km at each end). Returns the polyline in cell units (float x, y)."""
    ys = np.array([i // gw for i in path], float)
    xs = np.array([i % gw for i in path], float)
    if wrap:
        xs = xs[0] + np.concatenate([[0.0], np.cumsum((np.diff(xs) + gw / 2) % gw - gw / 2)])
    P = np.stack([xs, ys], 1) * c
    seg = np.hypot(*np.diff(P, axis=0).T)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    n = max(int(s[-1] / (c / 2)), 2)
    t = np.linspace(0, s[-1], n + 1)
    Q = np.stack([np.interp(t, s, P[:, 0]), np.interp(t, s, P[:, 1])], 1)
    sig = SMOOTH_KM / (c / 2)
    Qs = np.stack([ndi.gaussian_filter1d(Q[:, k], sig, mode="nearest") for k in (0, 1)], 1)
    # pin the ends: remove the smoothing's end drift linearly
    f = t / max(t[-1], 1e-9)
    Qs += (1 - f)[:, None] * (Q[0] - Qs[0]) + f[:, None] * (Q[-1] - Qs[-1])
    d = np.gradient(Qs, axis=0)
    nrm = np.stack([-d[:, 1], d[:, 0]], 1) / np.maximum(np.hypot(d[:, 0], d[:, 1]), 1e-9)[:, None]
    rng = np.random.default_rng([seed & 0xFFFFFFFF, int(s_key * 1000) & 0xFFFFFFFF])
    off = np.zeros(len(t))
    for lam in CURV_KM:
        off += np.sin(2 * np.pi * t / (lam * rng.uniform(0.85, 1.15)) + rng.uniform(0, 2 * np.pi))
    off *= CURV_A_KM / len(CURV_KM)
    taper = np.clip(np.minimum(t, t[-1] - t) / 5.0, 0, 1)
    Qs += nrm * (off * taper)[:, None]
    return Qs / c


def rasterise(poly, gw, gh, wrap):
    """Cells under the polyline (cell units), sampled at a quarter cell, consecutive duplicates removed."""
    seg = np.hypot(*np.diff(poly, axis=0).T)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    t = np.linspace(0, s[-1], max(int(s[-1] * 4), 2) + 1)
    x = np.rint(np.interp(t, s, poly[:, 0])).astype(np.int64)
    y = np.clip(np.rint(np.interp(t, s, poly[:, 1])).astype(np.int64), 0, gh - 1)
    x = x % gw if wrap else np.clip(x, 0, gw - 1)
    idx = y * gw + x
    keep = np.concatenate([[True], idx[1:] != idx[:-1]])
    out = []
    seen = set()
    for i in idx[keep].tolist():
        if i not in seen:
            seen.add(i)
            out.append(i)
    return out


def straight_run_poly(P):
    """The longest stretch of a polyline (cell units) within one cell of the chord between its ends, in cells."""
    best, n, i = 0.0, len(P), 0
    while i < n - 1:
        j = i + 1
        while j + 1 < n:
            a = P[i]
            ab = P[j + 1] - a
            L = math.hypot(*ab)
            sg = P[i:j + 2] - a
            if (np.abs(sg[:, 0] * ab[1] - sg[:, 1] * ab[0]) / max(L, 1e-9)).max() > 1.0:
                break
            j += 1
        best = max(best, math.hypot(*(P[j] - P[i])))
        i = j
    return best


def stag_whalebacks(cells, E, lam, seed, shape):
    """Stage 5 with staggered relay gaps (section 11.1, revised): per margin, the trains in across-strike order; the
    first is a seeded lognormal row (as `cb5_proto.whalebacks`); each next train's gaps sit at the middle of the previous
    train's whalebacks (jittered by +-10 % of that whaleback), with widths 15-40 % of it, kept under its length less
    two noses, so a gap is covered by a whaleback in each neighbouring train with a nose's length to spare, and gap
    phases of neighbouring trains differ by half a whaleback."""
    fold = np.zeros(shape)
    if cells is None:
        return fold
    cy, cx, cm, skm, dkm = cells
    lc = lam[cy, cx]
    j = np.floor(dkm / lc + 0.5).astype(np.int64)
    u = dkm / lc - j
    prof = np.where(np.abs(u) < 0.25, np.cos(2 * np.pi * u) ** 2, 0.0)
    nose = np.zeros(len(cy))
    for m in np.unique(cm):
        sm = cm == m
        lo, hi = skm[sm].min() - 80.0, skm[sm].max() + 80.0
        rng = np.random.default_rng([seed & 0xFFFFFFFF, int(m) & 0xFFFFFFFF, 7])
        prev = None
        for jj in range(int(j[sm].min()), int(j[sm].max()) + 1):
            if prev is None:
                st, en, pos = [], [], lo - rng.uniform(0, p1.WB_MEDIAN_KM * 1.5)
                while pos < hi:
                    Lw = math.exp(math.log(p1.WB_MEDIAN_KM) + p1.WB_SIGMA * rng.standard_normal())
                    st.append(pos)
                    en.append(pos + Lw)
                    pos += Lw * (1 + rng.uniform(*p1.WB_GAP))
            else:
                ps, pe = prev
                lens = pe - ps
                mids = 0.5 * (ps + pe) + rng.uniform(-0.1, 0.1, len(ps)) * lens
                gw_ = np.minimum(rng.uniform(*p1.WB_GAP, len(ps)) * lens, (1 - 2 * NOSE_SHARE) * lens)
                gs, ge = mids - gw_ / 2, mids + gw_ / 2
                st = list(ge[:-1])
                en = list(gs[1:])
            st, en = np.array(st), np.array(en)
            prev = (st, en)
            sel = np.flatnonzero(sm & (j == jj))
            if len(sel) == 0 or len(st) == 0:
                continue
            sv = skm[sel]
            i = np.clip(np.searchsorted(st, sv, side="right") - 1, 0, None)
            inside = (sv >= st[i]) & (sv < en[i])
            t = (sv - st[i]) / np.maximum(en[i] - st[i], 1e-9)
            nose[sel] = np.where(inside, np.sin(np.pi * np.clip(t, 0, 1)) ** 0.7, 0.0)
    amp = np.minimum(p1.FOLD_RELIEF_PER_KM * lc, p1.FOLD_HEIGHT_SHARE * E[cy, cx])
    fold[cy, cx] = amp * prof * nose
    return fold


def d8(S, sea, wrap, cell_km2):
    """Plain D8: each land cell drains to its steepest-descent neighbour (drop over distance), a cell with no lower
    neighbour is a pit; no filling. Returns the receiver (-1 pit or sea) and the drained area in km^2."""
    gh, gw = S.shape
    best = np.zeros((gh, gw))
    rec = np.full((gh, gw), -1, np.int64)
    idx = np.arange(gh * gw).reshape(gh, gw)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            if dy == 0 and dx == 0:
                continue
            Sn = np.roll(S, (-dy, -dx), axis=(0, 1))
            In = np.roll(idx, (-dy, -dx), axis=(0, 1))
            valid = np.ones((gh, gw), bool)
            if dy == -1:
                valid[0, :] = False
            if dy == 1:
                valid[-1, :] = False
            if not wrap:
                if dx == -1:
                    valid[:, 0] = False
                if dx == 1:
                    valid[:, -1] = False
            slope = (S - Sn) / (math.sqrt(2.0) if dx and dy else 1.0)
            better = valid & (slope > best)
            best = np.where(better, slope, best)
            rec = np.where(better, In, rec)
    rec[sea] = -1
    r = rec.ravel()
    order = np.argsort(-S.ravel(), kind="stable")
    order = order[~sea.ravel()[order]]
    acc = np.where(sea.ravel(), 0.0, cell_km2)
    accl = acc.tolist()
    rl = r.tolist()
    for i in order.tolist():
        q = rl[i]
        if q >= 0:
            accl[q] += accl[i]
    return r, np.array(accl).reshape(gh, gw)


def first_course(rec, cid):
    """Each cell's first course cell on its D8 way down (the trunk id), or -1, by pointer doubling."""
    n = len(rec)
    J = np.where((rec < 0) | (cid >= 0), np.arange(n), rec)
    for _ in range(40):
        J2 = J[J]
        if np.array_equal(J2, J):
            break
        J = J2
    return cid[J]


def fill_eps(S, sea, wrap, eps=0.01):
    """Diagnostic only (not the design): `S` with every depression filled by priority flood (Barnes et al. 2014) and
    an `eps` metre rise per step, so plain D8 drains every land cell to the sea or the map edge. Used to ask whether
    the revised stages 4 and 5 would pass on a stage-3 surface that has no closed basin."""
    gh, gw = S.shape
    Sf = S.ravel().tolist()
    done = bytearray(sea.ravel().astype(np.uint8).tobytes())
    edge = np.zeros_like(sea)
    edge[0, :] = edge[-1, :] = True
    if not wrap:
        edge[:, 0] = edge[:, -1] = True
    near = ndi.binary_dilation(sea, np.ones((3, 3), bool))
    hp = []
    for i in np.flatnonzero(((near | edge) & ~sea).ravel()).tolist():
        done[i] = 1
        hp.append((Sf[i], i))
    heapq.heapify(hp)
    while hp:
        f, i = heapq.heappop(hp)
        y, x = divmod(i, gw)
        for dy in (-1, 0, 1):
            yy = y + dy
            if yy < 0 or yy >= gh:
                continue
            for dx in (-1, 0, 1):
                xx = x + dx
                if wrap:
                    xx %= gw
                elif xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                if done[j]:
                    continue
                done[j] = 1
                if Sf[j] <= f + eps:
                    Sf[j] = f + eps
                heapq.heappush(hp, (Sf[j], j))
    return np.array(Sf).reshape(gh, gw)


def main():
    d, stem, outd = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(outd, exist_ok=True)
    js, S3, L, E, zone, tc, col = load(d, stem)
    gh, gw = S3.shape
    c = js["frame"][2]
    wrap = bool(js["wrap"])
    seed = int(stem.split("_s")[1].split("_")[0])
    sea = S3 < 0
    land = ~sea
    belt = (E > p1.E_MIN_M) & land
    ca = c * c
    lam = 27.0 * tc * np.where(col // 2 == 1, 1.15, 1.0)
    lam_med = float(np.median(lam[belt])) if belt.any() else 10.0
    # S3 against L + E (the exact join adds E in the field's units and floors the coast; a sanity reading only)
    chk = float(np.median(np.abs(S3 - (L + E))[belt])) if belt.any() else 0.0
    # Stage 4: outlets and guides as the first prototype, the guide's climb read on S3 (section 11.1: a least-cost
    # descent on S3 plus the wander term).
    E_save = E
    tr, owner, cells = p1.trunks(d, stem, js, S3, E, zone, S3, land, wrap, seed) if belt.any() else ([], np.full(S3.shape, -1), None)
    # the first prototype's `trunks` climbs on E; re-route each guide on S3 inside the same catchment
    noise = p1.wander_noise(gw, gh, js["frame"], seed).ravel()
    cost_km = 1.0 + p1.WANDER_A * noise
    near_sea = (ndi.binary_dilation(sea, np.ones((3, 3), bool)) & land).ravel()
    Ef = E_save.ravel()
    kept, dropped = [], 0
    for tid, t in enumerate(tr):
        allowed = np.zeros(gh * gw, bool)
        allowed[(owner == tid).ravel()] = True
        allowed[[t["outlet"], t["head"]]] = True
        a2 = ndi.binary_dilation(allowed.reshape(gh, gw), np.ones((3, 3), bool)).ravel() & land.ravel()
        g = p1.dijkstra(cost_km, S3.ravel(), a2, int(t["head"]), int(t["outlet"]), gw, gh, c, wrap) or t["path"]
        poly = smooth_course(g, gw, c, wrap, seed, t["s"])
        path = rasterise(poly, gw, gh, wrap)
        path = [i for i in path if land.ravel()[i]] or g
        for q, cell in enumerate(path):
            if q > 1 and (Ef[cell] <= p1.E_TOE_M or near_sea[cell]):
                path = path[:q + 1]
                break
        lam_c = float(np.median(lam.ravel()[path]))
        t["corridor_cells"] = 2 * lam_c / c
        if t["corridor_cells"] < 2.0 or len(path) < 3:
            dropped += 1
            continue
        t["outlet"] = int(path[-1])
        t["guide"] = g
        t["path"] = path
        t["poly"] = poly
        t["tid0"] = tid
        kept.append(t)
    own_map = np.full(gh * gw, -1, np.int64)
    for k, t in enumerate(kept):
        own_map[(owner == t["tid0"]).ravel()] = k
    owner = own_map.reshape(gh, gw)
    tr = kept
    course = np.zeros(gh * gw, bool)
    cid = np.full(gh * gw, -1, np.int64)
    for k, t in enumerate(tr):
        course[t["path"]] = True
        cid[t["path"]] = k
    course = course.reshape(gh, gw)
    if course.any():
        dist = ndi.distance_transform_edt(~course)
    else:
        dist = np.full(S3.shape, np.inf)
    dkm = dist * c
    w = np.where(dkm < lam, 0.5 * (1 + np.cos(np.pi * np.clip(dkm / lam, 0, 1))), 0.0) * belt
    w = np.where(course, 1.0, w)
    amp = np.minimum(p1.FOLD_RELIEF_PER_KM * lam, p1.FOLD_HEIGHT_SHARE * np.maximum(E, 0.0))
    # CB-R5 on the polylines
    sinu, straight = [], []
    for t in tr:
        P = t["poly"]
        ln = float(np.hypot(*np.diff(P, axis=0).T).sum() * c)
        ch = float(np.hypot(*(P[-1] - P[0])) * c)
        t["len_km"], t["sinuosity"], t["straight_km"] = ln, ln / max(ch, 1e-9), straight_run_poly(P) * c
        sinu.append(t["sinuosity"])
        straight.append(t["straight_km"])

    def pinned(capk, S3=S3):
        """S4: S3 with each course's floor pinned (graded concave profile from the head to under the outlet's lowest
        neighbour, capped at capk x the local fold amplitude below S3, non-increasing toward the outlet)."""
        S = S3.copy().ravel()
        viol, depth = 0, []
        for t in tr:
            ys, xs, fl, _ = p1.graded_floor(t["path"], S3, S3, gw, c, wrap)
            s3c = S3[ys, xs]
            if capk is not None:
                cap = capk * amp[ys, xs]
                fl = np.clip(fl, s3c - cap, s3c)
                fl = np.minimum.accumulate(fl)
                v = (s3c - fl) > cap + 0.5
                viol += int(v.sum())
                t.setdefault("viol", {})[capk] = int(v.sum())
            # a strict fall of 0.01 m per course cell, so a held (flat) stretch of the floor is not a D8 flat whose
            # cells have no lower neighbour along the course (pass 2 found delivery lost on such flats)
            fl = fl - 0.01 * np.arange(len(fl))
            depth.append(float(np.median(s3c - fl)))
            idx = ys * gw + xs
            S[idx] = np.minimum(S[idx], fl)
        S = S.reshape(gh, gw)
        return np.where(land, np.maximum(S, np.minimum(S3, 1.0)), S3), viol, (float(np.median(depth)) if depth else 0.0)

    fold_r = p1.whalebacks(cells, E, lam, seed, S3.shape)
    fold_s = stag_whalebacks(cells, E, lam, seed, S3.shape)
    # stag_fall: each catchment's ground raised by its along-strike distance from its trunk times the culmination
    # term's mean slope (0.35 x E over 150 km), so every syncline floor falls along strike to its trunk.
    fall = np.zeros(S3.shape)
    sync = np.zeros(S3.shape, bool)
    if cells is not None and tr:
        cy, cx, cm, skm, dkm_c = cells
        own_c = owner[cy, cx]
        ok = own_c >= 0
        s_t = np.array([t["s"] for t in tr])
        rate = CULM_DEPTH * np.maximum(E[cy, cx], 0) / CULM_HALF_KM
        fall[cy[ok], cx[ok]] = rate[ok] * np.abs(skm[ok] - s_t[own_c[ok]])
        lc = lam[cy, cx]
        u = dkm_c / lc - np.floor(dkm_c / lc + 0.5)
        sync[cy, cx] = (np.abs(u) >= 0.25) & ok
    sync &= w == 0
    arms = {"s3": S3, "rand0": np.where(land, S3 + fold_r, S3), "stag0": np.where(land, S3 + fold_s, S3)}
    meta = {}
    for ck, capk in CAPS.items():
        S4, viol, dmed = pinned(capk)
        arms[f"rand_{ck}"] = S4 + fold_r * (1 - w)
        arms[f"stag_{ck}"] = S4 + fold_s * (1 - w)
        arms[f"stag_fall_{ck}"] = S4 + (fold_s + fall) * (1 - w)
        meta[ck] = dict(cb_r6_cells_over_cap=viol, floor_depth_median_m=dmed,
                        cb_r6_trunks_over_cap=int(sum(t.get("viol", {}).get(capk, 0) > 0 for t in tr)) if capk else None)
    # Diagnostic (not the design): the same arms at the half cap on S3 with its closed basins filled.
    S3f = fill_eps(S3, sea, wrap)
    arms["s3f"] = S3f
    S4f, violf, dmedf = pinned(0.5, S3f)
    arms["rand_c2_f"] = S4f + fold_r * (1 - w)
    arms["stag_c2_f"] = S4f + fold_s * (1 - w)
    arms["stag_fall_c2_f"] = S4f + (fold_s + fall) * (1 - w)
    # Diagnostic (not the design): the first prototype's corridor hold on the filled arm (corridor cells held 1 m per
    # cell above their nearest course's floor; `cb5_proto.py`'s `keep_coast`), to ask whether delivery (CB-R3a) needs
    # what the revised stage 4 removed with the valley sides.
    if course.any():
        _, (iy, ix) = ndi.distance_transform_edt(~course, return_indices=True)
        floorN = S4f[iy, ix]
        hold = (w > 0) & ~course
        arms["stag_c2_fh"] = np.where(hold, np.maximum(arms["stag_c2_f"], floorN + 1.0 + dist), arms["stag_c2_f"])
    meta["c2_f"] = dict(cb_r6_cells_over_cap=violf, floor_depth_median_m=dmedf,
                        s3_fill_rms_belt_m=float(np.sqrt(np.mean(((S3f - S3)[belt]) ** 2))) if belt.any() else 0.0,
                        s3_fill_share_belt=float(np.mean(((S3f - S3) > 0.5)[belt])) if belt.any() else 0.0)
    res = dict(stem=stem, cell_km=c, trunks=len(tr), dropped_under_2_cells=dropped, antecedent=int(sum(t["ante"] for t in tr)),
               lam_med_km=lam_med, s3_minus_L_plus_E_median_abs_m=chk, caps=meta)
    if tr:
        res["sinuosity_median"] = float(np.median(sinu))
        res["sinuosity_p10_p90"] = [float(np.percentile(sinu, 10)), float(np.percentile(sinu, 90))]
        res["straight_runs_over_20km"] = int(sum(s > 20 for s in straight))
        res["straight_run_max_km"] = float(max(straight))
        res["catch_area_median_km2"] = float(np.median([float((owner == k).sum() * ca) for k in range(len(tr))]))
    noE = land & (E <= 0)
    rivers, per = {}, {}
    sync_groups = None
    if cells is not None and tr:
        cy, cx, cm, skm, dkm_c = cells
        lc = lam[cy, cx]
        jtr = np.floor(dkm_c / lc).astype(np.int64)
        sel = sync[cy, cx]
        sync_groups = (cy[sel], cx[sel], cm[sel], jtr[sel], skm[sel], owner[cy[sel], cx[sel]])
    for k, S in arms.items():
        rec, acc = d8(S, sea, wrap, ca)
        lab = first_course(rec, cid).reshape(gh, gw)
        cap, c2o, into, anyc = [], [], [], []
        for tid, t in enumerate(tr):
            m = owner == tid
            area = float(m.sum() * ca)
            oy, ox = divmod(t["outlet"], gw)
            cap.append(acc[oy, ox] / max(area, 1e-9))
            a_c = acc.ravel()[t["path"]]
            c2o.append(float(a_c[-1] / max(a_c.max(), 1e-9)))
            into.append(float((lab[m] == tid).mean()) if m.any() else 0.0)
            anyc.append(float((lab[m] >= 0).mean()) if m.any() else 0.0)
        fill, _, _ = p1.flood(S, sea, wrap, ca)
        nb, ab = p1.basins(S, fill, zone, ca)
        mv = (S - S3)[noE]
        mono = None
        if sync_groups is not None and len(sync_groups[0]):
            gy, gx, gm, gj, gs, go = sync_groups
            v = S[gy, gx]
            key = (go * 1009 + gm) * 4001 + (gj + 2000)
            okc, tot = 0, 0
            for kk in np.unique(key):
                q = np.flatnonzero(key == kk)
                st = tr[int(go[q[0]])]["s"]
                b = np.floor((gs[q] - st) / c).astype(np.int64)
                for sgn in (1, -1):
                    qq = sgn * b >= 0
                    if not qq.any():
                        continue
                    bb = sgn * b[qq]
                    ub, inv = np.unique(bb, return_inverse=True)
                    prof = np.bincount(inv, weights=v[q][qq]) / np.bincount(inv)
                    good = np.logical_and.accumulate(np.concatenate([[True], np.diff(prof) >= 0]))
                    okc += int(good[inv].sum())
                    tot += int(qq.sum())
            mono = okc / max(tot, 1)
        per[k] = dict(
            cb_r3=float(np.mean([x >= CAPTURE for x in cap])) if cap else None,
            cb_r3a=float(np.mean([x >= DELIVER for x in c2o])) if c2o else None,
            cb_r3b=float(np.median(into)) if into else None,
            into_any_median=float(np.median(anyc)) if anyc else None,
            basins_belt=nb, basins_belt_km2=ab,
            rms_move_noE_m=float(np.sqrt(np.mean(mv ** 2))) if mv.size else 0.0,
            moved_noE_share=float(np.mean(np.abs(mv) > 1.0)) if mv.size else 0.0,
            syncline_monotone_share=mono,
        )
        rivers[k] = acc >= max(200.0, 4 * ca)
    res["arms"] = per
    print(json.dumps(res))
    json.dump(dict(res=res, trunks=[{k: v for k, v in t.items() if k not in ("path", "guide", "poly")} for t in tr]),
              open(os.path.join(outd, f"{stem}_cb5b.json"), "w"), indent=1, default=float)
    # Frames
    fc = os.environ.get("CB5_FRAME_CAP", "c2")
    keys = ["stag0", f"rand_{fc}", f"stag_{fc}", f"stag_fall_{fc}"]
    cell_m = c * 1000.0
    outl = [divmod(t["outlet"], gw) for t in tr]
    if tr:
        P = np.array(outl, float)
        cnt = [(np.hypot(*(P - p).T) < gw / 8).sum() for p in P]
        oy, ox = outl[int(np.argmax(cnt))]
    else:
        oy, ox = gh // 2, gw // 2
    wq, hq = gw // 4, gh // 4
    ys0 = int(np.clip(oy - hq // 2, 0, gh - hq))
    xs0 = int(np.clip(ox - wq // 2, 0, gw - wq))
    for view, crop in (("x1", (0, gh, 0, gw)), ("x4", (ys0, ys0 + hq, xs0, xs0 + wq))):
        p1.frame_pair(arms, keys, sea, cell_m, view, crop, os.path.join(outd, f"{stem}_{view}_hs.jpg"))
        p1.frame_pair(arms, keys, sea, cell_m, view, crop, os.path.join(outd, f"{stem}_{view}_rivers.jpg"),
                      rivers=rivers, courses=course, outlets=outl)


if __name__ == "__main__":
    main()
