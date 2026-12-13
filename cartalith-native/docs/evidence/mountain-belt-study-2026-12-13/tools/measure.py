"""One measurement for real relief and the port's heightmaps (MOUNTAIN_BELT_REALISM_STUDY.md section 4).
Every metric is in km or metres, never in cells, so an 800 km port region and a real 800 km window compare.

measure(h, res, axis) -> dict
  h    : metres, NaN-free, sea <= 0
  res  : km per cell
  axis : a list of polylines, each a list of (x, y) cells along the belt (the port's collision margin, or the hand-placed real belt line)
"""
import heapq, math
import numpy as np
from scipy import ndimage as ndi

def g(h, sig_km, res):
    return ndi.gaussian_filter(h, sig_km / res, mode="nearest")

def residual(h, res, sig_km=15.0):
    """Relief at fold/range scale: height minus its 15 km Gaussian (keeps wavelengths up to ~60 km)."""
    return h - g(h, sig_km, res)

def orientation(r, res, sig_km=10.0):
    """Structure tensor of the residual's gradient: (theta of the gradient = across-strike direction,
    coherence (l1-l2)/(l1+l2) in 0..1; 1 = perfectly linear ridges)."""
    gy, gx = np.gradient(r)
    s = sig_km / res
    jxx = ndi.gaussian_filter(gx * gx, s); jyy = ndi.gaussian_filter(gy * gy, s); jxy = ndi.gaussian_filter(gx * gy, s)
    tr = jxx + jyy; d = np.sqrt((jxx - jyy) ** 2 + 4 * jxy ** 2)
    coh = np.where(tr > 1e-9, d / np.maximum(tr, 1e-9), 0)
    theta = 0.5 * np.arctan2(2 * jxy, jxx - jyy)
    return theta, coh

def belt_mask(r, h, res, rel=0.35):
    """Where the fold-scale relief is strong: the 10 km rms of the residual at least `rel` of its p99, on land."""
    rms = np.sqrt(np.maximum(ndi.uniform_filter(r * r, int(round(10 / res)) | 1), 0))
    return (rms >= rel * np.percentile(rms[h > 0], 99)) & (h > 0), rms

def crests(p, prom):
    out = []
    for i in range(1, len(p) - 1):
        v = p[i]
        if not (v >= p[i - 1] and v > p[i + 1]):
            continue
        def side(d):
            lo = v; j = i + d
            while 0 <= j < len(p) and p[j] <= v:
                lo = min(lo, p[j]); j += d
            return lo
        if v - max(side(-1), side(1)) >= prom:
            out.append(i)
    return out

def cross_strike(r, theta, coh, mask, res, half_km=25.0, grid_km=10.0):
    """Stations on a 10 km grid inside the belt mask (coherence >= 0.25): the residual sampled across strike
    (+-25 km); crests with prominence >= max(40 m, 0.2 x the profile's p95-p5). Returns spacing list (km) and
    crest counts per 50 km of profile."""
    st = int(round(grid_km / res)); n = int(round(half_km / res))
    ys, xs = np.mgrid[st // 2:r.shape[0]:st, st // 2:r.shape[1]:st]
    sp, counts = [], []
    t = np.arange(-n, n + 1)
    for y, x in zip(ys.ravel(), xs.ravel()):
        if not mask[y, x] or coh[y, x] < 0.25:
            continue
        c, s = math.cos(theta[y, x]), math.sin(theta[y, x])
        px, py = x + c * t, y + s * t
        if px.min() < 0 or py.min() < 0 or px.max() > r.shape[1] - 1 or py.max() > r.shape[0] - 1:
            continue
        p = ndi.map_coordinates(r, [py, px], order=1)
        rng = np.percentile(p, 95) - np.percentile(p, 5)
        k = crests(p, max(40.0, 0.2 * rng))
        counts.append((len(k), len(crests(p, max(40.0, 0.1 * rng)))))
        sp.extend(np.diff(k) * res)
    return np.array(sp), np.array(counts).reshape(-1, 2)

def ridges(r, mask, rms, res, min_km2=4.0):
    """Ridge bodies: residual above half its local rms, 8-connected; per body inside the belt (half its cells in
    the mask) the PCA length (4 sqrt l1) and width (4 sqrt l2) in km. Returns arrays length, width, area."""
    lab, n = ndi.label((r > 0.5 * rms) & mask, structure=np.ones((3, 3)))
    if n == 0:
        return np.zeros(0), np.zeros(0), np.zeros(0)
    idx = np.arange(1, n + 1)
    area = ndi.sum(np.ones_like(r), lab, idx)
    inm = ndi.sum(mask.astype(float), lab, idx)
    yy, xx = np.indices(r.shape)
    sx = ndi.sum(xx, lab, idx); sy = ndi.sum(yy, lab, idx)
    sxx = ndi.sum(xx * xx * 1.0, lab, idx); syy = ndi.sum(yy * yy * 1.0, lab, idx); sxy = ndi.sum(xx * yy * 1.0, lab, idx)
    mx, my = sx / area, sy / area
    cxx = sxx / area - mx * mx; cyy = syy / area - my * my; cxy = sxy / area - mx * my
    tr = cxx + cyy; d = np.sqrt(np.maximum((cxx - cyy) ** 2 + 4 * cxy ** 2, 0))
    l1 = (tr + d) / 2; l2 = np.maximum((tr - d) / 2, 0.25 / 12)
    keep = (area * res * res >= min_km2) & (inm >= 0.5 * area)
    return 4 * np.sqrt(l1[keep]) * res, 4 * np.sqrt(l2[keep]) * res, area[keep] * res * res

def wmed(v, w):
    if len(v) == 0:
        return float("nan")
    o = np.argsort(v); c = np.cumsum(w[o]); return float(v[o][np.searchsorted(c, c[-1] / 2)])

def axis_stations(axis, step_px):
    pts = np.asarray(axis, float)
    seg = np.hypot(*np.diff(pts, axis=0).T); L = np.concatenate([[0], np.cumsum(seg)])
    out = []
    for s in np.arange(step_px, L[-1] - step_px, step_px):
        i = min(np.searchsorted(L, s) - 1, len(seg) - 1); f = (s - L[i]) / max(seg[i], 1e-9)
        p = pts[i] + f * (pts[i + 1] - pts[i]); tng = (pts[i + 1] - pts[i]) / max(seg[i], 1e-9)
        out.append((p, np.array([-tng[1], tng[0]])))
    return out, L[-1]

def belt_profile(h, res, axis, half_km=200.0, step_km=20.0):
    """Belt-scale cross-sections of the 5 km-smoothed height along the axis normal: per station the crest
    height above the lower 10 %, the width above half that relief, and the foreland/hinterland half-widths
    (foreland = the lower side). Returns a list of dicts."""
    hs = g(h, 5.0, res); n = int(round(half_km / res)); t = np.arange(-n, n + 1)
    st, Lpx = axis_stations(axis, step_km / res)
    rows = []
    for p, nrm in st:
        px, py = p[0] + nrm[0] * t, p[1] + nrm[1] * t
        ok = (px >= 0) & (py >= 0) & (px <= h.shape[1] - 1) & (py <= h.shape[0] - 1)
        if ok.mean() < 0.6:
            continue
        prof = np.full(len(t), np.nan)
        prof[ok] = ndi.map_coordinates(hs, [py[ok], px[ok]], order=1)
        base = np.nanpercentile(prof, 10); top = np.nanmax(prof); i = int(np.nanargmax(prof))
        half = base + 0.5 * (top - base)
        def run(d):
            j = i
            while 0 <= j + d < len(prof) and not np.isnan(prof[j + d]) and prof[j + d] > half:
                j += d
            return abs(j - i) * res
        a, b = run(-1), run(1)
        la = np.nanmean(prof[:n]); lb = np.nanmean(prof[n + 1:])
        fore, hint = (a, b) if la < lb else (b, a)
        rows.append(dict(relief=top - base, width=a + b, fore=fore, hint=hint, top=top))
    return rows, Lpx * res

def priority_flood_d8(h):
    """Fill depressions (priority flood) and route D8 on the filled surface; sea (<= 0) and the window edge drain.
    Returns (receiver index or -1, accumulation in cells)."""
    H, W = h.shape; z = h.ravel().astype(np.float64); N = z.size
    filled = np.full(N, np.inf); done = np.zeros(N, bool); pq = []
    edge = np.zeros((H, W), bool); edge[0, :] = edge[-1, :] = edge[:, 0] = edge[:, -1] = True
    seeds = np.flatnonzero(edge.ravel() | (z <= 0))
    for i in seeds:
        filled[i] = z[i]; done[i] = True; heapq.heappush(pq, (z[i], i))
    order = []
    nb = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)]
    rec = np.full(N, -1, np.int64)
    eps = 1e-4
    while pq:
        e, i = heapq.heappop(pq); order.append(i); y, x = divmod(i, W)
        for dy, dx in nb:
            yy, xx = y + dy, x + dx
            if 0 <= yy < H and 0 <= xx < W:
                j = yy * W + xx
                if not done[j]:
                    done[j] = True; filled[j] = max(z[j], e + eps); rec[j] = i
                    heapq.heappush(pq, (filled[j], j))
    acc = np.ones(N)
    for i in reversed(order):
        r = rec[i]
        if r >= 0:
            acc[r] += acc[i]
    return rec.reshape(H, W), acc.reshape(H, W)

def drainage(h, res, theta, mask, axis, a_min_km2=100.0, big_km2=1000.0, down=2):
    """Channel orientation inside the belt (share of channel cells, A >= 100 km2, whose flow runs within 30 deg
    of strike = longitudinal, or of the normal = transverse) and the big rivers (A >= 1000 km2) that cross the
    belt axis, per 100 km of axis. Computed on a `down`-times coarser grid."""
    hd = h[::down, ::down]; rd = res * down
    rec, acc = priority_flood_d8(hd)
    A = acc * rd * rd
    th = theta[::down, ::down]; m = mask[::down, ::down]
    H, W = hd.shape
    ry, rx = np.divmod(np.where(rec >= 0, rec, 0), W)
    yy, xx = np.indices(hd.shape)
    fx, fy = (rx - xx).astype(float), (ry - yy).astype(float)
    ch = (A >= a_min_km2) & m & (rec >= 0) & (hd > 0)
    ang = np.arctan2(fy, fx) - th  # th = across-strike direction
    c = np.abs(np.cos(ang))  # 1 = along the normal (transverse), 0 = along strike
    trans = float(((c >= math.cos(math.radians(30))) & ch).sum() / max(ch.sum(), 1))
    longi = float(((c <= math.sin(math.radians(30))) & ch).sum() / max(ch.sum(), 1))
    big = (A >= big_km2) & (hd > 0)
    lab, n = ndi.label(big, structure=np.ones((3, 3)))
    ax = np.zeros_like(big); L = 0.0
    for poly in axis:
        pts = np.asarray(poly, float) / down
        L += float(np.sum(np.hypot(*np.diff(pts, axis=0).T))) * rd
        for a, b in zip(pts[:-1], pts[1:]):
            k = int(max(abs(b - a)) * 2) + 1
            for f in np.linspace(0, 1, k):
                q = a + f * (b - a); X, Y = int(round(q[0])), int(round(q[1]))
                if 0 <= X < W and 0 <= Y < H:
                    ax[max(Y - 1, 0):Y + 2, max(X - 1, 0):X + 2] = True
    # A crossing: a big-river cell on the axis whose receiver is on the other side (sign of the cross product).
    cross = 0; seen = set()
    for (y, x) in zip(*np.nonzero(big & ax)):
        lid = lab[y, x]
        if lid in seen:
            continue
        seen.add(lid); cross += 1
    return dict(trans=trans, longi=longi, ch_cells=int(ch.sum()), crossings=cross, axis_km=L,
                crossings_per_100km=100.0 * cross / max(L, 1e-9))

def measure(h, res, axis, label=""):
    h = np.nan_to_num(h.astype(np.float64), nan=0.0)
    r = residual(h, res)
    theta, coh = orientation(r, res)
    mask, rms = belt_mask(r, h, res)
    sp, counts = cross_strike(r, theta, coh, mask, res)
    L, Wd, A = ridges(r, mask, rms, res)
    rows = []
    for poly in axis:
        rows += belt_profile(h, res, poly)[0]
    dr = drainage(h, res, theta, mask, axis)
    def q(v, p):
        return float(np.percentile(v, p)) if len(v) else float("nan")
    land = h > 0
    out = dict(label=label,
               belt_area_share=float(mask.sum() / max(land.sum(), 1)),
               coherence_med=float(np.median(coh[mask])) if mask.any() else float("nan"),
               spacing_med_km=q(sp, 50), spacing_p25=q(sp, 25), spacing_p75=q(sp, 75), stations=int(len(counts)),
               crests_per_50km_med=q(counts[:, 0], 50), crests_per_50km_mean=float(counts[:, 0].mean()) if len(counts) else float("nan"),
               crests10_per_50km_mean=float(counts[:, 1].mean()) if len(counts) else float("nan"),
               ridge_n=int(len(L)), ridge_len_wmed_km=wmed(L, A), ridge_len_p90_km=q(L, 90),
               ridge_w_wmed_km=wmed(Wd, A), ridge_aspect_wmed=wmed(L / np.maximum(Wd, 1e-9), A),
               ridge_aspect_p90=q(L / np.maximum(Wd, 1e-9), 90),
               ridge_len_med_km=q(L, 50), ridge_w_med_km=q(Wd, 50), ridge_aspect_med=q(L / np.maximum(Wd, 1e-9), 50),
               ridge_ends_per_100km=200.0 * len(L) / max(L.sum(), 1e-9),
               belt_rows=len(rows),
               belt_relief_med_m=q([x["relief"] for x in rows], 50),
               belt_width_med_km=q([x["width"] for x in rows], 50),
               belt_fore_med_km=q([x["fore"] for x in rows], 50), belt_hint_med_km=q([x["hint"] for x in rows], 50),
               belt_slope_med_m_per_km=q([x["relief"] / max(x["width"] / 2, 1e-9) for x in rows], 50),
               rms_p99_m=float(np.percentile(rms[land], 99)) if land.any() else float("nan"),
               **{f"dr_{k}": v for k, v in dr.items()})
    return out, dict(r=r, theta=theta, coh=coh, mask=mask, rms=rms)
