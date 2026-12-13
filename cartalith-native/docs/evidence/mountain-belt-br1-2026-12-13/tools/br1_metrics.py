"""BR-1's terrain numbers from the `mrb_belts` harness's field dumps (MRB_FIELDS): per world and arm, the land share,
land heights at p10 / p50 / p90 / p99 and the maximum (metres above the sea), the share of land above 1, 2, 3 and
4 km, and the high ground above 2 km after a 5 km smoothing (the study's `planet.py` body rule: connected, at least
5 cells): how many bodies of 1 000 km^2 or more, and the largest one's area. Reads the study's `dem.port`.

Usage: python -I br1_metrics.py <fields_dir> <out_json>"""
import sys, os, json, glob
import numpy as np
from scipy import ndimage as ndi
HERE = os.path.dirname(os.path.abspath(__file__))
os.environ["MBS_FIELDS"] = sys.argv[1]
sys.path.insert(0, os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools"))
import dem

rows = {}
for js in sorted(glob.glob(os.path.join(sys.argv[1], "*.json"))):
    stem = os.path.basename(js)[:-5]
    h, meta = dem.port(stem)
    h = h.astype(np.float64)
    res = meta["km"] / meta["gw"]
    land = h[h > 0]
    r = {"land": float(land.size / h.size)}
    for q in (10, 50, 90, 99):
        r[f"p{q}"] = float(np.percentile(land, q))
    r["max"] = float(land.max())
    for k in (1, 2, 3, 4):
        r[f">{k}km"] = float((land > 1000 * k).mean())
    hs = ndi.gaussian_filter(h, 5.0 / res, mode="wrap" if meta["wrap"] else "nearest")
    lab, n = ndi.label(hs > 2000, structure=np.ones((3, 3)))
    areas = np.bincount(lab.ravel())[1:] * res * res
    big = areas[areas >= 1000.0]
    r["bodies2km"] = int(big.size)
    r["largest2km_km2"] = float(areas.max()) if areas.size else 0.0
    rows[stem] = r
    print(stem, json.dumps({k: round(v, 3) if isinstance(v, float) else v for k, v in r.items()}), flush=True)
json.dump(rows, open(sys.argv[2], "w"), indent=1)
