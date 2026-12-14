"""CB-2's real-belt constants (MOUNTAIN_BELT_REALISM_STUDY.md section 11.1 stage 3 and bar CB-S2), measured on the
study's six DEM windows (Terrain Tiles, z8, resampled by the study's `make_windows.py` onto its 800 x 512 km grid,
0.390625 km a cell; `real_<name>.npy`), along the study's hand-placed belt lines (`belts.AXES`).

Per window, along every belt line, a station every 10 km (`measure.axis_stations`):
- the crest: the highest point of the 5 km-smoothed height (`measure.g`, a Gaussian of sigma 5 km) on the line's normal
  within +-R km of the line, for R = 25, 50 and 100 km (the crest line);
- the summits: the 99.9th percentile of the unsmoothed heights within R km of the line (every station's normal
  sampled at the cell size, pooled);
- **the crest share** (bar CB-S2's ratio): the crest line's mean over the summits;
- **along strike**: the crest line smoothed by a running mean over 50 km (a station's crest is one massif; a
  culmination is a stretch of them), then its p10 / p90 and the lag at which its autocorrelation first falls under
  zero (the line's mean removed).

Then the model `1 + D (1/2 - n(s))` is fitted to the pooled numbers (mean 1, so the crest share stays the crest's
mean along strike): `n` is value noise with uniform lattice values and the 3t^2 - 2t^3 smoothstep
(`cartalith_noise::vnoise`'s form), sampled along straight lines at random angles, every 10 km, smoothed by the same
50 km running mean; `D` so that the model's median p10 / p90 equals the real median, and the lattice spacing so that
its median first zero of the autocorrelation equals the real median.

Usage: python -I cb2_real.py <dir holding real_<name>.npy> <out.json>"""
import sys, os, json, math
import numpy as np
from scipy import ndimage as ndi
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools"))
import measure, belts

RES = 800.0 / 2048
STEP_KM = 10.0
SMOOTH_KM = 50.0


def crest_line(h, hs, axis, r_km):
    n = int(round(r_km / RES)); t = np.arange(-n, n + 1)
    st, _ = measure.axis_stations(axis, STEP_KM / RES)
    crest, raw = [], []
    for p, nrm in st:
        px, py = p[0] + nrm[0] * t, p[1] + nrm[1] * t
        ok = (px >= 0) & (py >= 0) & (px <= h.shape[1] - 1) & (py <= h.shape[0] - 1)
        if ok.mean() < 0.6:
            crest.append(np.nan)
            continue
        crest.append(float(np.nanmax(ndi.map_coordinates(hs, [py[ok], px[ok]], order=1))))
        raw.extend(ndi.map_coordinates(h, [py[ok], px[ok]], order=1).tolist())
    return np.asarray(crest), raw


def along(c):
    """p10 / p90 of the 50 km running mean of a crest line, and its autocorrelation's first zero lag, km."""
    c = c[~np.isnan(c)]
    k = int(round(SMOOTH_KM / STEP_KM))
    if len(c) < 3 * k:
        return float("nan"), float("nan")
    s = np.convolve(c, np.ones(k) / k, mode="valid")
    ratio = float(np.percentile(s, 10) / np.percentile(s, 90))
    d = s - s.mean()
    ac = np.correlate(d, d, mode="full")[len(d) - 1:] / max(float((d * d).sum()), 1e-12)
    z = np.nonzero(ac < 0)[0]
    return ratio, float(z[0] * STEP_KM) if len(z) else float("nan")


def model(lattice_km, rng, lines=400, length_km=900.0):
    """Value noise along straight lines: per line the p10 / p90 terms (n10, n90 of the smoothed noise) and the first
    zero lag of its autocorrelation, km."""
    out = []
    k = int(round(SMOOTH_KM / STEP_KM))
    for _ in range(lines):
        lat = rng.random((64, 64))
        a = rng.random() * math.pi; x0, y0 = rng.random() * 8, rng.random() * 8
        s = np.arange(0, length_km, STEP_KM) / lattice_km
        x, y = x0 + 2 + s * math.cos(a), y0 + 2 + s * math.sin(a)
        xi, yi = np.floor(x).astype(int) % 64, np.floor(y).astype(int) % 64
        fx, fy = x - np.floor(x), y - np.floor(y)
        u, v = fx * fx * (3 - 2 * fx), fy * fy * (3 - 2 * fy)
        n = (lat[yi, xi] * (1 - u) * (1 - v) + lat[yi, (xi + 1) % 64] * u * (1 - v)
             + lat[(yi + 1) % 64, xi] * (1 - u) * v + lat[(yi + 1) % 64, (xi + 1) % 64] * u * v)
        sm = np.convolve(n, np.ones(k) / k, mode="valid")
        d = sm - sm.mean()
        ac = np.correlate(d, d, mode="full")[len(d) - 1:] / max(float((d * d).sum()), 1e-12)
        z = np.nonzero(ac < 0)[0]
        out.append((float(np.percentile(sm, 10)), float(np.percentile(sm, 90)), float(z[0] * STEP_KM) if len(z) else float("nan")))
    return np.asarray(out)


res = {}
ratios, zeros = [], []
for name in belts.REAL:
    h = np.nan_to_num(np.load(os.path.join(sys.argv[1], f"real_{name}.npy")).astype(np.float64), nan=0.0)
    hs = measure.g(h, 5.0, RES)
    r = {}
    for r_km in (25, 50, 100):
        cs, raws = [], []
        for axis in belts.AXES[name]:
            c, raw = crest_line(h, hs, axis, r_km)
            cs.append(c); raws += raw
        call = np.concatenate(cs)
        summit = float(np.percentile(raws, 99.9))
        mean = float(np.nanmean(call))
        r[f"R{r_km}"] = dict(crest_mean_m=mean, summit_p999_m=summit, share=mean / summit, stations=int((~np.isnan(call)).sum()))
    al = [along(c) for c in (crest_line(h, hs, ax, 50)[0] for ax in belts.AXES[name])]
    al = [a for a in al if not math.isnan(a[0])]
    r["along_R50"] = [dict(p10_over_p90=a[0], first_zero_km=a[1]) for a in al]
    ratios += [a[0] for a in al]; zeros += [a[1] for a in al if not math.isnan(a[1])]
    res[name] = r
    print(f"{name}: " + " | ".join(f"R{k} crest {r[f'R{k}']['crest_mean_m']:.0f} m / p99.9 {r[f'R{k}']['summit_p999_m']:.0f} m = "
                                   f"{r[f'R{k}']['share']:.3f}" for k in (25, 50, 100))
          + " | along " + ", ".join(f"p10/p90 {a[0]:.3f} zero {a[1]:.0f} km" for a in al), flush=True)

shares = {k: [res[n][f"R{k}"]["share"] for n in res] for k in (25, 50, 100)}
for k, v in shares.items():
    print(f"share R{k}: median {np.median(v):.3f}, range {min(v):.3f}-{max(v):.3f}")
r_med, z_med = float(np.median(ratios)), float(np.median(zeros))
print(f"along strike (R50, {len(ratios)} lines): p10/p90 median {r_med:.3f} (range {min(ratios):.3f}-{max(ratios):.3f}); "
      f"first zero median {z_med:.0f} km (range {min(zeros):.0f}-{max(zeros):.0f})")

rng = np.random.default_rng(20261214)
best = None
for lat_km in (100, 125, 150, 175, 200, 225, 250, 300, 350, 400, 500):
    m = model(lat_km, rng)
    z = float(np.nanmedian(m[:, 2]))
    print(f"model lattice {lat_km} km: first zero median {z:.0f} km, n10 {np.median(m[:, 0]):.3f} n90 {np.median(m[:, 1]):.3f}")
    if best is None or abs(z - z_med) < abs(best[1] - z_med):
        best = (lat_km, z, m)
lat_km, _, m = best
# D per model line: c10 / c90 = (1 + D (1/2 - n90)) / (1 + D (1/2 - n10)) = r  =>  D = (1 - r) / ((n90 - 1/2) + r (1/2 - n10)),
# the median over the lines.
ds = (1 - r_med) / ((m[:, 1] - 0.5) + r_med * (0.5 - m[:, 0]))
D = float(np.median(ds))
print(f"fit: lattice {lat_km} km, D {D:.3f}")
res["fit"] = dict(shares={f"R{k}": dict(median=float(np.median(v)), lo=float(min(v)), hi=float(max(v))) for k, v in shares.items()},
                  along_p10_over_p90_median=r_med, along_first_zero_km_median=z_med, lattice_km=lat_km, depth=D)
json.dump(res, open(sys.argv[2], "w"), indent=1)
