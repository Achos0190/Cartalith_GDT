import sys, os, json, numpy as np
"""Where stage 3's closed basins lie (CB-5 prototype 2, README section 4): `S3`'s closed basins over 25 km^2 touching the belt,
the share of their cells over the foreland moat (E < 0), their depth and E, their zones, and the levelled ground L's own
count. Measurement only. Usage: python -I s3diag.py <fields_dir> <stem>"""
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "causal-belts-cb5-proto-2026-12-15"))
import cb5_proto as p1
from scipy import ndimage as ndi
d, stem = sys.argv[1], sys.argv[2]
js = json.load(open(os.path.join(d, stem + ".json"))); gw, gh = js["gw"], js["gh"]
r = lambda e, t: np.fromfile(os.path.join(d, f"{stem}.{e}"), t).reshape(gh, gw).astype(np.float64)
S3, L, E, zone = r("s3.f32", "<f4"), r("ground.f32", "<f4"), r("env.f32", "<f4"), r("zone.u8", np.uint8)
c = js["frame"][2]; sea = S3 < 0
fill, _, _ = p1.flood(S3, sea, bool(js["wrap"]), c * c)
dep = (fill - S3) > 1e-3
lab, nl = ndi.label(dep, structure=np.ones((3, 3)))
idx = np.arange(1, nl + 1)
area = ndi.sum(np.ones_like(S3), lab, idx) * c * c
inb = ndi.maximum(np.isin(zone, p1.BELT).astype(float), lab, idx) > 0
big = np.flatnonzero((area > 25) & inb) + 1
m = np.isin(lab, big)
emin = ndi.minimum(E, lab, big); emax = ndi.maximum(E, lab, big); depth = ndi.maximum(fill - S3, lab, big)
Lb = ndi.mean(L, lab, big)
print(stem, "basins", len(big), "cells", int(m.sum()), "share of basin cells with E<0: %.2f, E<=10: %.2f, E>200: %.2f" % ((E[m] < 0).mean(), (E[m] <= 10).mean(), (E[m] > 200).mean()))
print("basin max depth m: median %.0f p90 %.0f; basin E min median %.0f, E max median %.0f" % (np.median(depth), np.percentile(depth, 90), np.median(emin), np.median(emax)))
print("zones of basin cells:", {int(z): int((zone[m] == z).sum()) for z in np.unique(zone[m])})
# L alone: basins of the levelled ground in the belt
fl, _, _ = p1.flood(L, L < 0, bool(js["wrap"]), c * c)
dl = (fl - L) > 1e-3
lab2, n2 = ndi.label(dl, structure=np.ones((3, 3))); i2 = np.arange(1, n2 + 1)
a2 = ndi.sum(np.ones_like(L), lab2, i2) * c * c; b2 = ndi.maximum(np.isin(zone, p1.BELT).astype(float), lab2, i2) > 0
print("L alone: basins over 25 km2 touching the belt", int(((a2 > 25) & b2).sum()))
