"""CB-5's Python prototype (MOUNTAIN_BELT_REALISM_STUDY.md section 11.8, "A day in Python saves a week in Rust"):
trunk rivers routed on the belt envelope `E` (section 11.1, stage 4) on a real CB-4 world, and CB-R3 (capture, read as
the flow at each trunk's outlet cell), closed basins in the belt and the valleys' look read on the result.

What it does, on one `mrb_belts` field dump (`MRB_FIELDS`, arm `c0`, the causal switch on at CB-4):

1. `H`, the finished CB-4 height in metres above the sea; `E`, the envelope in metres (`.env.f32`); the zones; the
   competent member (`.tc.f32`, for the fold wavelength); the margin polylines (the JSON sidecar).
2. Splits `H` inside the belt into `B`, a land-only Gaussian low-pass at about one fold wavelength (the ground the
   trunks are cut into: the envelope as the finished world carries it), and `R = H - B`, the fold-scale relief CB-4's
   later stages put on it (BR-3's folds, the orogen relief, the carve). Outside the corridors `B + R = H` exactly, so the
   no-trunk arm is CB-4's world bit for bit.
3. Stage 4 (section 11.1): per margin and side of the crest, the front-to-divide distance `W_fd` from `E` (the crest is
   `E`'s maximum across strike, the front the belt's outer toe), outlets along the front every `W_fd / 2.1` in arc
   length (Hovius 1996), each owning the strip between its neighbours from the front to the divide; one collision
   outlet in three is antecedent, its head halfway down the back slope beyond the divide. The course is a least-cost
   path (Dijkstra) from head to outlet inside its catchment: cost per km `1 + WANDER_A n(x, y)` (a smooth noise in
   planet km, the wander term) plus `CLIMB_K` per metre climbed on `E`; the course ends at its first toe (E <= E_TOE_M)
   or sea cell, the outlet. The floor is a graded concave profile from the ground at the head to 1 m under the lowest
   ground within two cells of the outlet (slope ~ (x + X0)^(-HACK * THETA) from the head, Hack 1957 and a
   channel concavity of 0.45), held at or under the ground and non-increasing toward the outlet. The valley is the
   floor plus `SIDE_M_PER_KM` times the distance to the course. Each catchment is tilted toward its trunk at
   `TILT_M_PER_KM` (raised with its distance from the course, inside the belt only).
4. Folds grow on that ground (section 11.1, stage 5): `S5 = min(B + tilt, V) + R' (1 - w)`, `w` the corridor weight
   (1 on the course, cosine to 0 at one fold wavelength past the valley's rim), so fold relief plunges into the valley
   from both sides. `R'` is `R` (arm `trunks`) or `R` with its negative part removed inside the belt (arm `flat`:
   section 11's flat synclines and whalebacks that are never negative, the CB-6 shape, as a diagnostic).
5. Routing: priority flood from the sea and the map edge (Barnes et al. 2014's order; a cell drains to the neighbour
   that first reached it, i.e. its lowest, or across its depression's spill), and the drained area accumulated in
   km^2. Read per arm: CB-R3 (share of trunks whose outlet cell carries at least half of their catchment's area),
   closed basins over 25 km^2 touching the belt (`br4_basins.py`'s rule), the move of land where `E` is 0, CB-R5
   (sinuosity, straight runs), and hillshade frames at x1 and x4.

Arms (README section 2 has the table): `cb4` (the dump as is: no trunks); `trunks` and `flat` (trunks on CB-4's own
relief, with and without its negative part); `s3` and `syn0` (the stage-3 stand-in alone, and with synthesised
whalebacks, no trunks); `syn` (the design under test: trunks and whalebacks on the stand-in); diagnostics `syn_t10`,
`syn_graded`, `syn_terrace`, `syn_ng`, `syn_terrace_ng`, `syn_terrace_ng10`, `syn_rim`. Every arm leaves land where E is
0 as H (outside the trunk corridors at the outlets).

Must never write to the dump folder. Prints one JSON line per world and writes frames to `<out>`.
Usage: python -I cb5_proto.py <fields_dir> <stem> <out_dir>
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

# Zones (`belt::Zone` as `belt_zone_map` writes them; the parked `br4_measure.py`'s list): fold belt, internal zone,
# core, retro wedge, plateau, basement arches. 1 (foreland basin) and 0 are not belt.
BELT = [2, 9, 4, 6, 5, 3]
HOVIUS = 2.1            # front-to-divide over outlet spacing, Hovius 1996 (study section 1.2; parked `HOVIUS_RATIO`)
ANTE_EVERY = 3          # one collision trunk in three antecedent (section 11.1 stage 4; parked `ANTECEDENT_EVERY`)
TILT_M_PER_KM = 2.0     # catchment tilt toward its trunk (section 11.1 stage 4; parked `GAP_GRADE_M_PER_KM`), judgement
SIDE_M_PER_KM = 250.0   # valley side slope, about 14 degrees (parked `GAP_SIDE_M_PER_KM`), judgement
THETA = 0.45            # channel concavity, inside 0.4-0.6 (Whipple and Tucker 1999, recalled; section 11.1)
HACK = 1.67             # area ~ length^1.67 (Hack 1957: L ~ A^0.6)
X0_KM = 2.0             # distance from the divide to a channel head, km; judgement (keeps the profile finite)
WANDER_KM = 25.0        # wavelength of the wander noise, km; judgement (about two whaleback lengths)
WANDER_A = 1.5          # wander gain on the cost per km; judgement, tuned on sinuosity (CB-R5's 1.05-1.4)
CLIMB_K = 0.05          # cost per metre climbed on E, in km-equivalents (20 m of climb = 1 km of path); judgement
E_MIN_M = 1.0           # a cell is belt where E is over this, metres
E_TOE_M = 10.0          # a course ends at the first cell whose E is at most this, metres (the belt's toe); judgement
RIM_M = 150.0           # the frontal ridge's height in the `syn_rim` arm, metres; judgement
RIM_E_M = 400.0         # the frontal ridge spans the toe up to this E, metres; judgement
E_FULL_M = 200.0        # tilt and the flat-syncline edit fade in over E 0..this, metres; judgement
STRIKE_KM = 150.0       # strike smoothing length (section 11.1 stage 5: about three long whalebacks), judgement
FOLD_RELIEF_PER_KM = 110.0  # `belt::FOLD_RELIEF_PER_KM` (BR-3), restated
FOLD_HEIGHT_SHARE = 0.8     # `belt::FOLD_HEIGHT_SHARE` (BR-3), restated
WB_MEDIAN_KM = 25.0     # whaleback length median, km (section 11.1 stage 5; bar B3, Ramsey et al. 2008)
WB_SIGMA = 0.541        # lognormal sigma giving a 90th percentile of 50 km: ln(50/25)/1.2816
WB_GAP = (0.15, 0.4)    # relay gap between whalebacks, share of the length before it; judgement
S3_LAMBDAS = 3.0        # the stage-3 stand-in's low-pass, in fold wavelengths (about 28 km at 3 200 km); judgement
CAPTURE = 0.5           # CB-R3: an outlet must carry at least half its catchment
BASIN_KM2 = 25.0        # closed-basin size floor (B8, CB-R4)


def load(d, stem):
    js = json.load(open(os.path.join(d, stem + ".json")))
    gw, gh = js["gw"], js["gh"]

    def raw(ext, dt):
        return np.fromfile(os.path.join(d, f"{stem}.{ext}"), dt).reshape(gh, gw)

    h = raw("height.f32", "<f4").astype(np.float64)
    H = (h - js["sea"]) * js["mpu"]
    E = raw("env.f32", "<f4").astype(np.float64)
    zone = raw("zone.u8", np.uint8)
    tc = raw("tc.f32", "<f4").astype(np.float64)
    col = raw("col.u8", np.uint8)
    return js, H, E, zone, tc, col


def land_lowpass(H, land, sigma, wrap):
    """Normalised convolution over land: the sea never drags the low-pass down at a coast."""
    mode = ("nearest", "wrap") if wrap else "nearest"
    num = ndi.gaussian_filter(np.where(land, H, 0.0), sigma, mode=mode)
    den = ndi.gaussian_filter(land.astype(np.float64), sigma, mode=mode)
    return np.where(land, num / np.maximum(den, 1e-9), H)


def wander_noise(gw, gh, frame, seed):
    """A smooth field in [0, 1] of planet km (three plane waves at WANDER_KM in seeded directions), so the same planet
    km reads the same value in every window."""
    rng = np.random.default_rng(seed & 0xFFFFFFFF)
    x0, y0, c = frame
    xs = x0 + (np.arange(gw) + 0.5) * c
    ys = y0 + (np.arange(gh) + 0.5) * c
    X, Y = np.meshgrid(xs, ys)
    n = np.zeros((gh, gw))
    for _ in range(3):
        a = rng.uniform(0, math.pi)
        ph = rng.uniform(0, 2 * math.pi)
        k = 2 * math.pi / (WANDER_KM * rng.uniform(0.8, 1.25))
        n += np.cos(k * (X * math.cos(a) + Y * math.sin(a)) + ph)
    return (n - n.min()) / max(n.max() - n.min(), 1e-9)


def margins(d, stem, js, wrap):
    """The belt's margins as the engine drew them: the margin cells of `.btype.u8` (collision 1 and ocean-continent 2;
    the sidecar's traced polylines are the graph's, not the belt's), split into 8-connected pieces. Each piece gets an
    arc length in km (geodesic distance from one end, found as the farthest cell from any cell) and a unit normal from a
    principal-axis fit over +-6 cells, oriented so the tangent follows increasing arc length (so "side" is consistent
    along a piece)."""
    gw, gh = js["gw"], js["gh"]
    c = js["frame"][2]
    bt = np.fromfile(os.path.join(d, stem + ".btype.u8"), np.uint8).reshape(gh, gw)
    mask = np.isin(bt, (1, 2))
    lab, nl = ndi.label(mask, structure=np.ones((3, 3)))
    out = []
    for k in range(1, nl + 1):
        ys, xs = np.nonzero(lab == k)
        if len(xs) < 8:
            continue
        idx = {(int(y), int(x)): i for i, (y, x) in enumerate(zip(ys, xs))}

        def geo(src):
            dist = np.full(len(xs), np.inf)
            dist[src] = 0.0
            hp = [(0.0, src)]
            while hp:
                dd, i = heapq.heappop(hp)
                if dd > dist[i]:
                    continue
                for dy in (-1, 0, 1):
                    for dx in (-1, 0, 1):
                        j = idx.get((int(ys[i]) + dy, int(xs[i]) + dx))
                        if j is None:
                            continue
                        nd = dd + (math.sqrt(2.0) if dx and dy else 1.0) * c
                        if nd < dist[j]:
                            dist[j] = nd
                            heapq.heappush(hp, (nd, j))
            return dist

        d0 = geo(0)
        end = int(np.argmax(np.where(np.isfinite(d0), d0, -1)))
        s = geo(end)
        s = np.where(np.isfinite(s), s, 0.0)
        p = np.stack([xs, ys], 1).astype(np.float64)
        tree = cKDTree(p)
        nrm = np.zeros_like(p)
        for i, nb in enumerate(tree.query_ball_point(p, max(6.0, STRIKE_KM / 2 / c))):
            q = p[nb] - p[nb].mean(0)
            if len(nb) < 3:
                nrm[i] = (0.0, 1.0)
                continue
            _, _, vt = np.linalg.svd(q, full_matrices=False)
            t = vt[0]
            if np.dot((s[nb] - s[i]), q @ t) < 0:
                t = -t
            nrm[i] = (-t[1], t[0])
        kind = np.where(bt[ys, xs] == 1, "collision", "subduction")
        out.append(dict(kind=kind, p=p, s=s, n=nrm))
    return out


def dijkstra(cost_km, climb, allowed, start, goal, gw, gh, c, wrap):
    """Least-cost path from `start` to `goal` over `allowed` cells: a step costs its length in km times the mean of the
    two cells' `cost_km`, plus CLIMB_K per metre climbed on `climb`."""
    dist = {start: 0.0}
    prev = {}
    hp = [(0.0, start)]
    diag = math.sqrt(2.0) * c
    while hp:
        d, i = heapq.heappop(hp)
        if i == goal:
            break
        if d > dist.get(i, 1e300):
            continue
        y, x = divmod(i, gw)
        for dy in (-1, 0, 1):
            yy = y + dy
            if yy < 0 or yy >= gh:
                continue
            for dx in (-1, 0, 1):
                if dy == 0 and dx == 0:
                    continue
                xx = x + dx
                if wrap:
                    xx %= gw
                elif xx < 0 or xx >= gw:
                    continue
                j = yy * gw + xx
                if not allowed[j]:
                    continue
                step = diag if (dx and dy) else c
                nd = d + step * 0.5 * (cost_km[i] + cost_km[j]) + CLIMB_K * max(0.0, climb[j] - climb[i])
                if nd < dist.get(j, 1e300):
                    dist[j] = nd
                    prev[j] = i
                    heapq.heappush(hp, (nd, j))
    if goal not in dist:
        return None
    path = [goal]
    while path[-1] != start:
        path.append(prev[path[-1]])
    return path[::-1]


def trunks(d, stem, js, H, E, zone, B, land, wrap, seed):
    """Stage 4: outlets, catchments and courses. Returns a list of trunk dicts and the catchment-owner raster."""
    gh, gw = H.shape
    c = js["frame"][2]
    belt = (E > E_MIN_M) & land
    ms = margins(d, stem, js, wrap)
    if not ms:
        return [], np.full(H.shape, -1), None
    pts = np.concatenate([m["p"] for m in ms])
    mid = np.concatenate([np.full(len(m["p"]), k) for k, m in enumerate(ms)])
    pix = np.concatenate([np.arange(len(m["p"])) for m in ms])
    tree = cKDTree(pts, boxsize=[gw, 1e9] if wrap else None)
    cy, cx = np.nonzero(belt)
    _, nn = tree.query(np.stack([cx + 0.0, cy + 0.0], axis=1))
    cm, ci = mid[nn], pix[nn]
    dx = cx - pts[nn, 0]
    dy = cy - pts[nn, 1]
    if wrap:
        dx = (dx + gw / 2) % gw - gw / 2
    nrm = np.concatenate([m["n"] for m in ms])[nn]
    dkm = (dx * nrm[:, 0] + dy * nrm[:, 1]) * c          # signed km across strike from the margin line
    skm = np.array([ms[a]["s"][b] for a, b in zip(cm, ci)])  # arc length of the nearest margin point
    ev = E[cy, cx]
    flat_idx = cy * gw + cx
    # The belt's outer edge: belt cells with a neighbour that is not belt (lowland or sea) or on the map's edge. An
    # outlet is the edge cell of its strip farthest from the divide, so a trunk ends where the belt meets lowland or sea.
    edge = belt & ~ndi.binary_erosion(belt, np.ones((3, 3), bool), border_value=0)
    at_edge = edge[cy, cx]
    owner = np.full(gh * gw, -1, np.int64)
    noise = wander_noise(gw, gh, js["frame"], seed).ravel()
    near_sea = (ndi.binary_dilation(~land, np.ones((3, 3), bool)) & land).ravel()
    cost_km = 1.0 + WANDER_A * noise
    climb = E.ravel()
    out = []
    for k, m in enumerate(ms):
        sel = cm == k
        if sel.sum() < 50:
            continue
        s, d, e, fi = skm[sel], dkm[sel], ev[sel], flat_idx[sel]
        L = float(m["s"].max())
        # The crest across strike per 50 km of arc: the mean offset of the cells within 10 % of the bin's top E.
        nb = max(1, int(L // 50) + 1)
        b = np.minimum((s // 50).astype(int), nb - 1)
        dc = np.full(nb, np.nan)
        for q in range(nb):
            w = b == q
            if w.sum() < 5:
                continue
            top = w & (e >= 0.9 * e[w].max())
            dc[q] = np.median(d[top])
        ok = ~np.isnan(dc)
        if ok.sum() == 0:
            continue
        dc = np.interp(np.arange(nb), np.flatnonzero(ok), dc[ok])
        rel = d - dc[b]                                   # km from the divide, signed
        for side in (1, -1):
            sd = side * rel >= 0
            # W_fd per bin: the 98th percentile of the distance from the divide on this side (the toe).
            wfd = np.full(nb, np.nan)
            for q in range(nb):
                w = sd & (b == q)
                if w.sum() >= 5:
                    wfd[q] = np.percentile(side * rel[w], 98)
            okw = ~np.isnan(wfd) & (np.nan_to_num(wfd) > 2 * c)
            if okw.sum() == 0:
                continue
            wfd = np.interp(np.arange(nb), np.flatnonzero(okw), wfd[okw])
            other = -side
            pos = []
            sk = 0.5 * wfd[0] / HOVIUS          # phase: half a spacing (Rust: seeded in planet km)
            while sk < L:
                q = min(int(sk // 50), nb - 1)
                pos.append((sk, wfd[q]))
                sk += max(wfd[q] / HOVIUS, 2 * c)
            for n_k, (sk, wf) in enumerate(pos):
                sp = wf / HOVIUS
                strip = sd & (np.abs(s - sk) <= sp / 2)
                if strip.sum() < 4:
                    continue
                narrow = strip & (np.abs(s - sk) <= max(sp / 6, c))
                ne = narrow & at_edge[sel]
                if ne.sum() == 0 or narrow.sum() == 0:
                    continue
                nidx = np.flatnonzero(narrow)
                eidx = np.flatnonzero(ne)
                outlet = fi[eidx[np.argmax(side * rel[eidx])]]
                head = fi[nidx[np.argmax(e[nidx])]]
                if E.ravel()[head] <= E.ravel()[outlet]:
                    continue
                # Antecedent: one collision trunk in three, on one side of the crest (the side's choice is arbitrary
                # in this prototype; Rust reads the lower plate's side from the section).
                near_pt = np.argmin(np.abs(m["s"] - sk))
                ante = m["kind"][near_pt] == "collision" and n_k % ANTE_EVERY == 0 and side == 1
                catch = strip.copy()
                if ante:
                    back = (other * rel >= 0) & (np.abs(s - sk) <= sp / 2)
                    if back.sum() > 0:
                        wb = np.percentile(other * rel[back], 98)
                        half = back & (other * rel <= 0.5 * wb)
                        bn = half & (np.abs(s - sk) <= max(sp / 6, c))
                        if bn.sum():
                            bi = np.flatnonzero(bn)
                            head = fi[bi[np.argmin(np.abs(other * rel[bi] - 0.5 * wb))]]
                            catch |= half
                cidx = fi[catch]
                cidx = cidx[owner[cidx] < 0]
                if len(cidx) < 4:
                    continue
                tid = len(out)
                owner[cidx] = tid
                allowed = np.zeros(gh * gw, bool)
                allowed[cidx] = True
                allowed[[outlet, head]] = True
                a2 = ndi.binary_dilation(allowed.reshape(gh, gw), np.ones((3, 3), bool)).ravel() & land.ravel()
                path = dijkstra(cost_km, climb, a2, int(head), int(outlet), gw, gh, c, wrap)
                if path is None or len(path) < 3:
                    owner[cidx] = -1
                    continue
                # The outlet is where the course first meets the lowland (E at most E_TOE_M) or the sea: the course
                # ends there. Run 2 lost the river where a course ran on along the toe or past a sea inlet.
                for q, cell in enumerate(path):
                    if q > 1 and (E.ravel()[cell] <= E_TOE_M or near_sea[cell]):
                        path = path[:q + 1]
                        outlet = cell
                        break
                out.append(dict(margin=k, kind=str(m["kind"][near_pt]), side=side, s=float(sk), wfd=float(wf), spacing=float(sp),
                                ante=bool(ante), outlet=int(outlet), head=int(head), path=path,
                                area=float((owner == tid).sum() * c * c)))
    return out, owner.reshape(gh, gw), (cy, cx, cm, skm, dkm)


def whalebacks(cells, E, lam, seed, shape, median_km=None, gap=None):
    """Stage 5 as section 11.1 states it, synthesised: fold trains one wavelength apart across strike (the offset from
    the nearest margin cell on its smoothed normal), each a seeded row of whalebacks (lognormal lengths, median 25 km,
    90th percentile 50 km; relay gaps between them; each train its own row, so neighbours are offset). A whaleback is
    an anticline over half the wavelength (cos^2), plunging to nothing at both noses (sin^0.7 along its length); the
    other half of the wavelength is a flat syncline (0). Amplitude min(FOLD_RELIEF_PER_KM x wavelength,
    FOLD_HEIGHT_SHARE x E). Never negative, zero where E is zero."""
    fold = np.zeros(shape)
    if cells is None:
        return fold
    cy, cx, cm, skm, dkm = cells
    lc = lam[cy, cx]
    j = np.floor(dkm / lc + 0.5).astype(np.int64)
    u = dkm / lc - j
    prof = np.where(np.abs(u) < 0.25, np.cos(2 * np.pi * u) ** 2, 0.0)
    key = cm.astype(np.int64) * 100003 + j + 50000
    nose = np.zeros(len(cy))
    for kk in np.unique(key):
        sel = np.flatnonzero(key == kk)
        rng = np.random.default_rng([seed & 0xFFFFFFFF, int(kk) & 0xFFFFFFFF])
        sv = skm[sel]
        pos = sv.min() - rng.uniform(0, WB_MEDIAN_KM * 1.5)
        st, en = [], []
        while pos < sv.max() + 1:
            L = math.exp(math.log(median_km or WB_MEDIAN_KM) + WB_SIGMA * rng.standard_normal())
            st.append(pos)
            en.append(pos + L)
            pos += L * (1 + rng.uniform(*(gap or WB_GAP)))
        st, en = np.array(st), np.array(en)
        i = np.clip(np.searchsorted(st, sv, side="right") - 1, 0, None)
        inside = (sv >= st[i]) & (sv < en[i])
        t = (sv - st[i]) / (en[i] - st[i])
        nose[sel] = np.where(inside, np.sin(np.pi * np.clip(t, 0, 1)) ** 0.7, 0.0)
    amp = np.minimum(FOLD_RELIEF_PER_KM * lc, FOLD_HEIGHT_SHARE * E[cy, cx])
    fold[cy, cx] = amp * prof * nose
    return fold


def graded_floor(path, B, H, gw, c, wrap):
    # `H` is the surface the arm leaves outside the belt (the finished height, or the envelope's blend): the outlet is
    # graded under it, or the outlet becomes a pit its own arm's lowland walls in (found on the first envelope run).
    """The trunk's floor along its course: a concave profile from the ground at the head to the lowland at the outlet,
    held at or under the ground and non-increasing toward the outlet. The outlet's floor is 1 m under the lowest
    finished ground within two cells of it, so the outlet is the local base level and the trunk's water leaves the belt
    through the outlet cell, not through a lower lowland cell beside it (the stage-4 rule "graded to the lowland at the
    outlet"; the first run, graded to the low-pass ground, lost the river one cell short of the outlet)."""
    ys = np.array([i // gw for i in path])
    xs = np.array([i % gw for i in path])
    dx = np.diff(xs).astype(float)
    if wrap:
        dx = (dx + gw / 2) % gw - gw / 2
    step = np.hypot(dx, np.diff(ys)) * c
    x = np.concatenate([[0.0], np.cumsum(step)])          # km from the head
    D = x[-1]
    g = B[ys, xs]
    gh = H.shape[0]
    oy, ox = ys[-1], xs[-1]
    win = H[max(oy - 2, 0):min(oy + 3, gh), max(ox - 2, 0):ox + 3]
    zh, zo = g[0], min(g[-1], float(win[win >= 0].min()) if (win >= 0).any() else g[-1]) - 1.0
    # slope ~ (x + X0)^(-HACK*THETA); z(x) = zo + (zh - zo) * (F(D) - F(x)) / (F(D) - F(0)), F the integral.
    p = 1.0 - HACK * THETA
    F = ((x + X0_KM) ** p) / p
    prof = zo + (zh - zo) * (F[-1] - F) / max(F[-1] - F[0], 1e-9)
    fl = np.minimum(prof, g)
    fl[-1] = zo
    fl = np.minimum.accumulate(fl)
    return ys, xs, fl, x


def flood(S, sea, wrap, cell_km2):
    """Priority flood from the sea and the map edge. Returns the filled surface, the receiver of each land cell (-2 at a
    drain), and the drained area in km^2."""
    gh, gw = S.shape
    n = gh * gw
    Sf = S.ravel().tolist()
    fill = list(Sf)
    rec = [-1] * n
    done = bytearray(sea.ravel().astype(np.uint8).tobytes())
    land = ~sea
    edge = np.zeros_like(sea)
    edge[0, :] = edge[-1, :] = True
    if not wrap:
        edge[:, 0] = edge[:, -1] = True
    near = ndi.binary_dilation(sea, np.ones((3, 3), bool))
    seeds = np.flatnonzero(((near | edge) & land).ravel())
    hp = []
    cnt = 0
    for i in seeds.tolist():
        done[i] = 1
        rec[i] = -2
        hp.append((Sf[i], cnt, i))
        cnt += 1
    heapq.heapify(hp)
    order = []
    push, pop = heapq.heappush, heapq.heappop
    offs = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
    while hp:
        f, _, i = pop(hp)
        order.append(i)
        y, x = divmod(i, gw)
        for dy, dx in offs:
            yy = y + dy
            if yy < 0 or yy >= gh:
                continue
            xx = x + dx
            if wrap:
                xx %= gw
            elif xx < 0 or xx >= gw:
                continue
            j = yy * gw + xx
            if done[j]:
                continue
            done[j] = 1
            v = Sf[j]
            fj = v if v > f else f
            fill[j] = fj
            rec[j] = i
            push(hp, (fj, cnt, j))
            cnt += 1
    acc = [0.0] * n
    for i in order:
        acc[i] = cell_km2
    for i in reversed(order):
        r = rec[i]
        if r >= 0:
            acc[r] += acc[i]
    return np.array(fill).reshape(gh, gw), np.array(acc).reshape(gh, gw), (order, rec)


def basins(S, fill, zone, cell_km2):
    dep = (fill - S) > 1e-3
    lab, nl = ndi.label(dep, structure=np.ones((3, 3)))
    if nl == 0:
        return 0, 0.0
    area = ndi.sum(np.ones_like(S), lab, index=np.arange(1, nl + 1)) * cell_km2
    inb = ndi.maximum(np.isin(zone, BELT).astype(float), lab, index=np.arange(1, nl + 1)) > 0
    big = (area > BASIN_KM2) & inb
    return int(big.sum()), float(area[big].sum())


def straight_run_km(ys, xs, c):
    """The longest stretch of the course that stays within one cell of the chord between its ends, km."""
    best = 0.0
    n = len(xs)
    P = np.stack([xs, ys], 1).astype(float)
    i = 0
    while i < n - 1:
        j = i + 1
        while j + 1 < n:
            a, b = P[i], P[j + 1]
            ab = b - a
            L = math.hypot(*ab)
            seg = P[i:j + 2] - a
            dev = np.abs(seg[:, 0] * ab[1] - seg[:, 1] * ab[0]) / max(L, 1e-9)
            if dev.max() > 1.0:
                break
            j += 1
        best = max(best, math.hypot(*(P[j] - P[i])) * c)
        i = j
    return best


def hillshade(S, cell_m, sea, exag=3.0):
    gy, gx = np.gradient(S * exag, cell_m)
    slope = np.arctan(np.hypot(gx, gy))
    asp = np.arctan2(-gx, gy)
    az, alt = math.radians(315), math.radians(45)
    sh = np.sin(alt) * np.cos(slope) + np.cos(alt) * np.sin(slope) * np.cos(az - asp)
    sh = np.clip(sh, 0, 1)
    t = np.clip(S / 4000.0, 0, 1)
    base = np.stack([150 + 80 * t, 160 + 60 * t, 120 + 100 * t], -1)
    rgb = base * (0.25 + 0.75 * sh)[..., None]
    rgb[sea] = (60, 90, 140)
    return rgb


def frame_pair(arms, keys, sea, cell_m, view, crop, outpath, rivers=None, courses=None, outlets=None):
    """Side-by-side hillshades of the named arms (same view), with optional river, course and outlet overlays."""
    tiles = []
    y0, y1, x0, x1 = crop
    for k in keys:
        rgb = hillshade(arms[k], cell_m, sea)[y0:y1, x0:x1].copy()
        if rivers is not None:
            rv = rivers[k][y0:y1, x0:x1]
            rgb[rv] = (40, 110, 230)
        if courses is not None:
            cc = courses[y0:y1, x0:x1]
            rgb[cc] = rgb[cc] * 0.3 + np.array([230, 40, 40]) * 0.7
        if outlets is not None:
            for (oy, ox) in outlets:
                if y0 <= oy < y1 and x0 <= ox < x1:
                    rgb[max(oy - 1 - y0, 0):oy + 2 - y0, max(ox - 1 - x0, 0):ox + 2 - x0] = (255, 220, 0)
        im = Image.fromarray(rgb.clip(0, 255).astype(np.uint8))
        W = 1000
        im = im.resize((W, int(im.height * W / im.width)), Image.LANCZOS if view == "x1" else Image.BILINEAR)
        tiles.append(im)
    gap = 8
    out = Image.new("RGB", (sum(t.width for t in tiles) + gap * (len(tiles) - 1), tiles[0].height), (255, 255, 255))
    xo = 0
    for t in tiles:
        out.paste(t, (xo, 0))
        xo += t.width + gap
    out.save(outpath)


def main():
    d, stem, outd = sys.argv[1], sys.argv[2], sys.argv[3]
    os.makedirs(outd, exist_ok=True)
    js, H, E, zone, tc, col = load(d, stem)
    gh, gw = H.shape
    c = js["frame"][2]
    wrap = bool(js["wrap"])
    seed = int(stem.split("_s")[1].split("_")[0])
    sea = H < 0
    land = ~sea
    belt = (E > E_MIN_M) & land
    # Fold wavelength per cell: 27 x the competent member, 1.15 x over salt (BR-3; section 11.1 stage 5).
    lam = 27.0 * tc * np.where(col // 2 == 1, 1.15, 1.0)
    lam_med = float(np.median(lam[belt])) if belt.any() else 10.0
    sig = max(1.0, lam_med / c)
    B = land_lowpass(H, land, sig, wrap)
    R = H - B
    tr, owner, cells = trunks(d, stem, js, H, E, zone, B, land, wrap, seed)
    wE = np.clip(E / E_FULL_M, 0.0, 1.0) * land
    # S3, the stage-3 surface the trunks are cut into, stood in for by the finished CB-4 world low-passed at
    # S3_LAMBDAS fold wavelengths (over land), blended to H over E 0..E_FULL_M so land outside the belt is H itself.
    # The first stand-in, L + E with L a 40 km low-pass of the belt-free land, held 121 closed basins over 25 km^2 in
    # the belt of 3 200 km seed 12345 by itself (L dips under a belt toward its coasts, E is negative over the foreland
    # moat), and its trunks ended in pits: it tested the stand-in, not the design (README section 3).
    Bw = land_lowpass(H, land, S3_LAMBDAS * sig, wrap)
    S3 = np.where(land, wE * Bw + (1 - wE) * H, H)
    sinu, straight = [], []
    course = np.zeros(gh * gw, bool)
    for t in tr:
        p_ = np.array(t["path"])
        course[p_] = True
    course = course.reshape(gh, gw)
    if course.any():
        dist, (iy, ix) = ndi.distance_transform_edt(~course, return_indices=True)
    else:
        dist = np.full(H.shape, np.inf)
        iy, ix = np.indices(H.shape)
    dkm = dist * c
    half_sp = np.median([t["spacing"] for t in tr]) / 2 if tr else 0.0

    def carve(base, tilt_k, graded=False, note=None, outside=None):
        """Stage 4 on `base`: each trunk's graded floor, the valley V, the tilt and the corridor weight w.
        `graded`: the catchment's ground is the base at its nearest course cell plus the tilt (the base's own
        along-strike fall inside a catchment is replaced by a fall toward the trunk; a diagnostic variant)."""
        floor_at = np.full(gh * gw, np.nan)
        for t in tr:
            ys, xs, fl, xkm = graded_floor(t["path"], base, H if outside is None else outside, gw, c, wrap)
            idx = ys * gw + xs
            floor_at[idx] = np.fmin(floor_at[idx], fl)
            if note is not None:
                dxe = xs[-1] - xs[0]
                if wrap:
                    dxe = (dxe + gw / 2) % gw - gw / 2
                chord = math.hypot(dxe, ys[-1] - ys[0]) * c
                t["len_km"] = float(xkm[-1])
                t["sinuosity"] = float(xkm[-1] / max(chord, 1e-9))
                t["straight_km"] = straight_run_km(ys, xs, c)
                t["max_depth_m"] = float((base[ys, xs] - fl).max())
                sinu.append(t["sinuosity"])
                straight.append(t["straight_km"])
        floor_at = floor_at.reshape(gh, gw)
        floorN = floor_at[iy, ix]
        floorN = np.where(np.isnan(floorN), np.inf, floorN)
        V = floorN + SIDE_M_PER_KM * dkm
        tilt = tilt_k * np.minimum(dkm, half_sp) * wE
        ground = base
        if graded == "graded":
            ground = np.where(belt, wE * base[iy, ix] + (1 - wE) * base, base)
        elif graded == "terrace":
            # Section 11's flat synclines taken literally: in each catchment, every syncline (the strip between two
            # anticline crests, floor(offset / wavelength)) is flat at the ground where its trunk crosses it, so the
            # wedge's rise across strike is carried by steps under the crests, and each floor falls along strike to
            # the trunk by the tilt alone.
            ground = base.copy()
            if cells is not None:
                cy_, cx_, cm_, skm_, dkm_ = cells
                fi_ = cy_ * gw + cx_
                js_ = np.floor(dkm_ / lam[cy_, cx_]).astype(np.int64)
                own_ = owner.ravel()[fi_]
                key_ = own_ * 100003 + cm_ * 1009 + js_ + 500
                pos_ = np.full(gh * gw, -1, np.int64)
                pos_[fi_] = np.arange(len(fi_))
                lev = {}
                for tid, t in enumerate(tr):
                    pth = np.array(t["path"])
                    q = pos_[pth]
                    q = q[q >= 0]
                    for kk in np.unique(key_[q]):
                        sel_ = q[key_[q] == kk]
                        lev[int(kk)] = float(np.median(base.ravel()[fi_[sel_]]))
                lv = np.array([lev.get(int(kk), np.nan) for kk in key_])
                ok_ = (own_ >= 0) & ~np.isnan(lv)
                g = ground.ravel()
                wl = wE.ravel()[fi_[ok_]]
                g[fi_[ok_]] = wl * lv[ok_] + (1 - wl) * g[fi_[ok_]]
                ground = g.reshape(gh, gw)
        rim_km = np.clip((ground - floorN) / SIDE_M_PER_KM, 0.0, None)
        rim_km = np.where(np.isfinite(rim_km), rim_km, 0.0)
        wc_km = rim_km + lam
        w = np.where(dkm < wc_km, 0.5 * (1 + np.cos(np.pi * np.clip(dkm / np.maximum(wc_km, 1e-9), 0, 1))), 0.0)
        w = np.where(course, 1.0, w * belt)   # fold relief is suppressed only inside the belt; the course always
        return np.minimum(ground + tilt, V), w, floorN

    def keep_coast(S, w, floorN):
        # The trunk is the corridor's base level: no corridor cell lies under its nearest trunk floor (CB-4's own
        # dissection valleys beside a course would otherwise steal its water sideways); land stays land.
        S = np.where((w > 0) & ~course, np.maximum(S, floorN + 1.0 + dist), S)   # 1 m per cell above the floor
        return np.where(land, np.maximum(S, np.minimum(H, 1.0)), H)

    def land_only(S):
        return np.where(land, np.maximum(S, np.minimum(H, 1.0)), H)

    fold = whalebacks(cells, E, lam, seed, H.shape)
    S4b, wb, fb = carve(B, TILT_M_PER_KM, note=True)
    S4s, ws_, fs = carve(S3, TILT_M_PER_KM, outside=S3)
    S4s10, ws10, fs10 = carve(S3, 10.0, outside=S3)
    S4g, wg, fg = carve(S3, TILT_M_PER_KM, graded="graded", outside=S3)
    S4t, wt, ft = carve(S3, TILT_M_PER_KM, graded="terrace", outside=S3)
    S4t10, wt10, ft10 = carve(S3, 10.0, graded="terrace", outside=S3)
    # Whalebacks long enough that the trunk corridors, not relay gaps, end most of them (median 80 km, gaps 2-8 %):
    # each syncline is then closed down-dip between two trunks and drains along strike (the "what would change" arm).
    # The frontal ridge: RIM_M high over E in E_TOE_M..RIM_E_M (a sine bump across the toe), so every stream that
    # leaves the belt between outlets must first turn along strike to a trunk. Labelled judgement for the prototype.
    eb = np.clip((E - E_TOE_M) / (RIM_E_M - E_TOE_M), 0.0, 1.0)
    rim = np.where((E > E_TOE_M) & (E < RIM_E_M) & belt, RIM_M * np.sin(np.pi * eb), 0.0)
    fold_ng = whalebacks(cells, E, lam, seed, H.shape, median_km=80.0, gap=(0.02, 0.08))
    Rflat = R - wE * np.minimum(R, 0.0)
    arms = {
        # CB-4's finished world, no trunks.
        "cb4": H,
        # Trunks cut into CB-4's relief: valley on the low-pass ground B, fold-scale relief R suppressed in the corridor.
        "trunks": keep_coast(S4b + R * (1 - wb), wb, fb),
        # The same with R's negative part (synclines and CB-4's valleys) removed in the belt.
        "flat": keep_coast(S4b + Rflat * (1 - wb), wb, fb),
        # Section 11's stages 3-5 synthesised on the envelope: S3 + whalebacks, no trunks (CB-6 without CB-5).
        "s3": land_only(S3),
        "syn0": land_only(S3 + fold),
        # ... with trunks as section 11 states them (tilt 2 m/km): the design under test.
        "syn": keep_coast(S4s + fold * (1 - ws_), ws_, fs),
        # Diagnostics: a 10 m/km tilt; and each catchment graded to its trunk (the envelope's along-strike fall
        # inside a catchment replaced by the trunk's).
        "syn_t10": keep_coast(S4s10 + fold * (1 - ws10), ws10, fs10),
        "syn_graded": keep_coast(S4g + fold * (1 - wg), wg, fg),
        # ... and each syncline flat across strike at its trunk's crossing level (section 11's "flat across strike
        # and falls along strike to the trunk", built literally): the variant that tests what would change.
        "syn_terrace": keep_coast(S4t + fold * (1 - wt), wt, ft),
        "syn_ng": keep_coast(S4s + fold_ng * (1 - ws_), ws_, fs),
        # A continuous frontal ridge (the mountain-front anticline) between outlets, opened only by the trunk
        # corridors: the "what would change" arm for the strips that drain straight down-dip past every outlet.
        "syn_rim": keep_coast(S4s + (fold + rim) * (1 - ws_), ws_, fs),
        "syn_terrace_ng": keep_coast(S4t + fold_ng * (1 - wt), wt, ft),
        "syn_terrace_ng10": keep_coast(S4t10 + fold_ng * (1 - wt10), wt10, ft10),
    }
    course_mask = course
    ca = c * c
    res = dict(stem=stem, cell_km=c, trunks=len(tr), antecedent=sum(t["ante"] for t in tr),
               lam_med_km=lam_med, belt_land_km2=float(belt.sum() * ca))
    if tr:
        res["hovius_ratio_median"] = float(np.median([t["wfd"] / t["spacing"] for t in tr]))
        res["sinuosity_median"] = float(np.median(sinu))
        res["sinuosity_p10_p90"] = [float(np.percentile(sinu, 10)), float(np.percentile(sinu, 90))]
        res["straight_runs_over_20km"] = int(sum(s > 20 for s in straight))
        res["straight_run_max_km"] = float(max(straight))
        res["valley_depth_median_m"] = float(np.median([t["max_depth_m"] for t in tr]))
        res["catch_area_median_km2"] = float(np.median([t["area"] for t in tr]))
    noE = land & (E <= 0)
    cid = np.full(gh * gw, -1, np.int64)
    for tid, t in enumerate(tr):
        cid[np.array(t["path"])] = tid
    rivers = {}
    per = {}
    for k, S in arms.items():
        fill, acc, (order, rec) = flood(S, sea, wrap, ca)
        # Where a catchment's water goes: the first course cell on each cell's way down (its trunk's id), so a trunk
        # that misses CB-R3 is told apart as "the catchment drains past the course" (into_course) or "the course's
        # river leaves it before the outlet" (course_to_outlet).
        cid_l = cid.tolist()
        lab = [-1] * (gh * gw)
        for i in order:
            if cid_l[i] >= 0:
                lab[i] = cid_l[i]
            else:
                r = rec[i]
                lab[i] = lab[r] if r >= 0 else -1
        lab = np.array(lab).reshape(gh, gw)
        own = owner >= 0
        into = []
        anyc = []
        c2o = []
        for tid, t in enumerate(tr):
            m = owner == tid
            into.append(float((lab[m] == tid).mean()) if m.any() else 0.0)
            anyc.append(float((lab[m] >= 0).mean()) if m.any() else 0.0)
            t.setdefault("into", {})[k] = into[-1]
            pth = np.array(t["path"])
            a_c = acc.ravel()[pth]
            c2o.append(float(a_c[-1] / max(a_c.max(), 1e-9)))
        nb, ab = basins(S, fill, zone, ca)
        cap = []
        cap2 = []
        for t in tr:
            oy, ox = divmod(t["outlet"], gw)
            a0 = acc[oy, ox]
            win = acc[max(oy - 2, 0):oy + 3, max(ox - 2, 0):ox + 3]
            cap.append(a0 / t["area"])
            cap2.append(win.max() / t["area"])
        mv = (S - H)[noE]
        per[k] = dict(
            capture_share=float(np.mean([x >= CAPTURE for x in cap])) if cap else None,
            into_course_median=float(np.median(into)) if into else None,
            into_course_share_half=float(np.mean([x >= 0.5 for x in into])) if into else None,
            into_any_course_median=float(np.median(anyc)) if anyc else None,
            course_to_outlet_median=float(np.median(c2o)) if c2o else None,
            capture_median=float(np.median(cap)) if cap else None,
            capture_share_r2=float(np.mean([x >= CAPTURE for x in cap2])) if cap2 else None,
            basins_belt=nb, basins_belt_km2=ab,
            rms_move_noE_m=float(np.sqrt(np.mean(mv ** 2))) if mv.size else 0.0,
            moved_noE_share=float(np.mean(np.abs(mv) > 1.0)) if mv.size else 0.0,
            rms_move_belt_m=float(np.sqrt(np.mean(((S - H)[belt]) ** 2))) if belt.any() else 0.0,
        )
        for t, x in zip(tr, cap):
            t.setdefault("cap", {})[k] = float(x)
        rivers[k] = acc >= max(200.0, 4 * ca)
        np.save(os.path.join(outd, f"{stem}_{k}.npy"), S.astype(np.float32)) if os.environ.get("CB5_SAVE") else None
    res["arms"] = per
    # Antecedent and ordinary trunks' capture on the trunks arm.
    if tr:
        for k in ("trunks", "flat", "syn", "syn_graded", "syn_terrace", "syn_terrace_ng", "syn_rim"):
            a = [t["cap"][k] >= CAPTURE for t in tr if t["ante"]]
            o = [t["cap"][k] >= CAPTURE for t in tr if not t["ante"]]
            res[f"capture_{k}_ante_vs_ordinary"] = [float(np.mean(a)) if a else None, float(np.mean(o)) if o else None]
    print(json.dumps(res))
    json.dump(dict(res=res, trunks=[{k: v for k, v in t.items() if k != "path"} for t in tr]),
              open(os.path.join(outd, f"{stem}_cb5.json"), "w"), indent=1)
    # Frames: x1 (whole window) and x4 (a quarter of the width about the middle trunk's outlet).
    cell_m = c * 1000.0
    outl = [divmod(t["outlet"], gw) for t in tr]
    full = (0, gh, 0, gw)
    if tr:
        # x4 about the densest cluster of outlets: the outlet with most outlets within a quarter width.
        P = np.array(outl, float)
        cnt = [(np.hypot(*(P - p).T) < gw / 8).sum() for p in P]
        oy, ox = outl[int(np.argmax(cnt))]
    else:
        oy, ox = gh // 2, gw // 2
    wq, hq = gw // 4, gh // 4
    ys0 = int(np.clip(oy - hq // 2, 0, gh - hq))
    xs0 = int(np.clip(ox - wq // 2, 0, gw - wq))
    x4 = (ys0, ys0 + hq, xs0, xs0 + wq)
    for view, crop in (("x1", full), ("x4", x4)):
        frame_pair(arms, ["cb4", "trunks", "syn", "syn_rim"], sea, cell_m, view, crop, os.path.join(outd, f"{stem}_{view}_hs.png"))
        frame_pair(arms, ["cb4", "trunks", "syn", "syn_rim"], sea, cell_m, view, crop, os.path.join(outd, f"{stem}_{view}_rivers.png"),
                   rivers=rivers, courses=course_mask, outlets=outl)


if __name__ == "__main__":
    main()
