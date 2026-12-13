"""BR-2 and LB-2's belt measures on the `mrb_belts` harness's field dumps (MRB_FIELDS; stems `<world>_s<seed>_<arm>`).

One ruler for every arm: the mountain-belt study's `measure.belt_profile` cross-section (5 km-smoothed heights along
the margin's normal, +-200 km, every 20 km; crest height above the profile's 10th percentile; the width above half
that relief; slope = relief / (width / 2)), restated here only so each station also carries the LB-1 column class of
the nearest collision point (`collision_col`: 2 x detachment (0 shale, 1 salt, 2 a craton's cover) + thick).

Per world and arm it prints and writes:
- B6 / B7 on collision margins of 24 points or more: median width and slope over every station, and over the stations
  of margins at least 3 median widths long (B6's "where the margin is at least 3 belt widths long");
- the same on ocean-continent margins (`subduction`), which the study's bars do not cover (reported, not judged);
- LB-B2: median slope of salt stations over shale stations (thin-skinned only: codes 0-3);
- LB-B3: median width of thick-cover stations over thin-cover ones (shale and salt, codes 0-3);
- station counts per class;
- then, per world and arm, the same pooled over every seed matched (a seed's margin carries few stations of each
  class at 800 km, so LB-B2 and LB-B3 are judged on the pool).

Usage: python -I br2_measure.py <fields_dir> <out_json> [glob]"""
import sys, os, json, glob
import numpy as np
from scipy import ndimage as ndi
HERE = os.path.dirname(os.path.abspath(__file__))
os.environ["MBS_FIELDS"] = sys.argv[1]
sys.path.insert(0, os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools"))
import dem, measure


def stations(h, hs, res, axis, codes, half_km=200.0, step_km=20.0):
    """`measure.belt_profile`'s rows for one polyline, each with the class of the axis point nearest the station."""
    n = int(round(half_km / res)); t = np.arange(-n, n + 1)
    st, Lpx = measure.axis_stations(axis, step_km / res)
    pts = np.asarray(axis, float)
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
        k = int(np.argmin(np.hypot(*(pts - p).T)))
        rows.append(dict(relief=float(top - base), width=float(a + b), slope=float((top - base) / max((a + b) / 2, 1e-9)),
                         cls=(int(codes[k]) if codes is not None else -1)))
    return rows, Lpx * res


def med(v):
    return float(np.median(v)) if len(v) else float("nan")


out = {}
pool = {}
for js in sorted(glob.glob(os.path.join(sys.argv[1], (sys.argv[3] if len(sys.argv) > 3 else "*") + ".json"))):
    stem = os.path.basename(js)[:-5]
    h, meta = dem.port(stem)
    h = np.nan_to_num(h.astype(np.float64), nan=0.0)
    res = meta["km"] / meta["gw"]
    hs = measure.g(h, 5.0, res)
    r = {}
    for kind in ("collision", "subduction"):
        polys = meta.get(kind, [])
        cols = meta.get("collision_col") if kind == "collision" else None
        allrows, longrows = [], []
        for k, pl in enumerate(polys):
            if len(pl) < 24:
                continue
            rows, L = stations(h, hs, res, pl, cols[k] if cols else None)
            allrows += rows
            world, arm = stem.split("_s")[0], stem.split("_", 2)[2]
            pool.setdefault((world, arm, kind), []).extend(rows)
            if rows and L >= 3 * med([x["width"] for x in rows]):
                longrows += rows
        r[kind] = dict(stations=len(allrows), width=med([x["width"] for x in allrows]), slope=med([x["slope"] for x in allrows]),
                       relief=med([x["relief"] for x in allrows]),
                       long_stations=len(longrows), long_width=med([x["width"] for x in longrows]),
                       long_slope=med([x["slope"] for x in longrows]))
        if kind == "collision":
            by = {c: [x for x in allrows if x["cls"] == c] for c in range(6)}
            shale = by[0] + by[1]; salt = by[2] + by[3]; thin = by[0] + by[2]; thick = by[1] + by[3]
            r["classes"] = {str(c): len(v) for c, v in by.items()}
            r["salt_slope"] = med([x["slope"] for x in salt]); r["shale_slope"] = med([x["slope"] for x in shale])
            r["lbb2_salt_over_shale"] = r["salt_slope"] / r["shale_slope"] if shale and salt else float("nan")
            r["thick_width"] = med([x["width"] for x in thick]); r["thin_width"] = med([x["width"] for x in thin])
            r["lbb3_thick_over_thin"] = r["thick_width"] / r["thin_width"] if thick and thin else float("nan")
            r["basement_width"] = med([x["width"] for x in by[4] + by[5]])
    out[stem] = r
    c, s = r["collision"], r["subduction"]
    print(f"{stem}: collision n {c['stations']} width {c['width']:.0f} km slope {c['slope']:.0f} m/km relief {c['relief']:.0f} m"
          f" | long n {c['long_stations']} width {c['long_width']:.0f} slope {c['long_slope']:.0f}"
          f" | O-C n {s['stations']} width {s['width']:.0f} slope {s['slope']:.0f}"
          f" | LB-B2 {r['lbb2_salt_over_shale']:.2f} ({r['salt_slope']:.0f}/{r['shale_slope']:.0f})"
          f" LB-B3 {r['lbb3_thick_over_thin']:.2f} ({r['thick_width']:.0f}/{r['thin_width']:.0f}) classes {r['classes']}", flush=True)
for (world, arm, kind), rows in sorted(pool.items()):
    by = {c: [x for x in rows if x["cls"] == c] for c in range(6)}
    shale, salt = by[0] + by[1], by[2] + by[3]
    thin, thick = by[0] + by[2], by[1] + by[3]
    ratio = lambda a, b, k: med([x[k] for x in a]) / med([x[k] for x in b]) if a and b else float("nan")
    out[f"pooled_{world}_{arm}_{kind}"] = dict(stations=len(rows), width=med([x["width"] for x in rows]),
                                              slope=med([x["slope"] for x in rows]),
                                              lbb2=ratio(salt, shale, "slope"), lbb3=ratio(thick, thin, "width"),
                                              classes={str(c): len(v) for c, v in by.items()})
    print(f"POOLED {world} {arm} {kind}: n {len(rows)} width {med([x['width'] for x in rows]):.0f} slope "
          f"{med([x['slope'] for x in rows]):.0f}" + (f" | LB-B2 {ratio(salt, shale, 'slope'):.2f} (salt n {len(salt)}, "
          f"shale n {len(shale)}) LB-B3 {ratio(thick, thin, 'width'):.2f} (thick n {len(thick)}, thin n {len(thin)})"
          if kind == "collision" else ""))
json.dump(out, open(sys.argv[2], "w"), indent=1)
