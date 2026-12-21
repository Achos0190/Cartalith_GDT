"""Section 17 (2026-12-21): the verifier's counter-slope read (`vcounter.py`) on any run directory that holds the
relief stage before and after CB-8 (`VCB8_DUMP`) and the harness's env/zone/json/water dumps.
py -I vslope.py <dir> <stem>
Prints, per band past the envelope's toe (toe side: E <= 10 m, in a zone, land at the relief stage): dh/d(distance
from the toe) p50 and the share of cells rising away from the belt (a counter-slope), for the field before CB-8 (pre)
and after it (post); and the finished world's lake cells within 20 km past the toe."""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi
d, stem = sys.argv[1], sys.argv[2]
j = json.load(open(f"{d}/{stem}.json")); gw, gh, km = j["gw"], j["gh"], j["km"]; c = km / gw
tag = glob.glob(f"{d}/pre_*.f32")[0].split("pre_")[1][:-4]
a = np.fromfile(f"{d}/pre_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
b = np.fromfile(f"{d}/post_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
sea0, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split()); m = peak / (1 - sea0)
E = np.fromfile(f"{d}/{stem}.env.f32", "<f4").reshape(gh, gw); z = np.fromfile(f"{d}/{stem}.zone.u8", np.uint8).reshape(gh, gw)
water = np.fromfile(f"{d}/{stem}.water.u8", np.uint8).reshape(gh, gw)
td = ndi.distance_transform_edt(E <= 10) * c
gy, gx = np.gradient(td)
print(f"{stem} in {d}")
for nm, F in (("pre CB-8", a), ("post", b)):
    hy, hx = np.gradient(F * m, c * 1000)
    slope = (hx * gx + hy * gy) / np.maximum(np.hypot(gx, gy), 1e-9)
    for lo, hi in ((0, 2), (2, 5), (5, 10), (10, 20)):
        s = (E <= 10) & (z > 0) & (a >= sea0) & (td > lo) & (td <= hi)
        x = slope[s] * 1000
        print(f"  {nm:8s} {lo:2d}-{hi:2d} km: dh/d(dist) p50 {np.median(x):6.2f} m/km, rising away {100*(x>0).mean():5.1f} %, >10 m/km {100*(x>10).mean():5.1f} %")
print(f"  lake cells within 20 km past the toe (finished): {((water == 2) & (E <= 10) & (td <= 20)).sum()}; all lake cells {(water == 2).sum()}")
# The toe fall's outer line: |change in cut| between a cell under 20 km past the toe and its neighbour at 20 km or more.
cut = (a - b) * m
toe20 = td < 20
idx = np.arange(gw * gh).reshape(gh, gw)
P = np.concatenate([idx[:, :-1].ravel(), idx[:-1, :].ravel()]); Q = np.concatenate([idx[:, 1:].ravel(), idx[1:, :].ravel()])
T, C, A = toe20.ravel(), cut.ravel(), a.ravel()
acr = (T[P] != T[Q]) & (A[P] >= sea0) & (A[Q] >= sea0) & (E.ravel()[P] <= 10) & (E.ravel()[Q] <= 10)
x = np.abs(C[P] - C[Q])[acr]
print(f"  across the toe fall's 20 km line: pairs {acr.sum()}, |change in cut| p99 {np.percentile(x, 99):.2f} m, max {x.max():.1f} m")
