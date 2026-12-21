"""Section 18: steps `slope_away` adds between neighbours. For toe-side 4-neighbour pairs (both E <= 10 m, both land
at the relief stage, both under 20 km past the toe): |change in the extra cut| across the pair, and the pair's
|height step| in the finished world, fix against base. py -I vcliff18.py <base dir> <fix dir> <stem>"""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi
bd, fd, stem = sys.argv[1:4]
j = json.load(open(f"{fd}/{stem}.json")); gw, gh, km = j["gw"], j["gh"], j["km"]; c = km / gw
rel = lambda d, w: np.fromfile(glob.glob(f"{d}/{w}_*.f32")[0], "<f4").astype(float).reshape(gh, gw)
sea0, peak = map(float, open(glob.glob(f"{fd}/sea_*.txt")[0]).read().split()); m = peak / (1 - sea0)
E = np.fromfile(f"{fd}/{stem}.env.f32", "<f4").reshape(gh, gw)
pre, b, f = rel(fd, "pre"), rel(bd, "post"), rel(fd, "post")
hb = np.fromfile(f"{bd}/{stem}.height.f32", "<f4").astype(float).reshape(gh, gw)
hf = np.fromfile(f"{fd}/{stem}.height.f32", "<f4").astype(float).reshape(gh, gw)
td = ndi.distance_transform_edt(E <= 10) * c
ok = (E <= 10) & (pre >= sea0) & (td > 0) & (td < 20)
ex = (b - f) * m
def pairs(A):
    return np.concatenate([np.abs(np.diff(A, axis=1))[ok[:, :-1] & ok[:, 1:]], np.abs(np.diff(A, axis=0))[ok[:-1] & ok[1:]]])
de = pairs(ex); sb = pairs((b) * m); sf = pairs(f * m); fb = pairs(hb * j["mpu"]); ff = pairs(hf * j["mpu"])
print(f"{stem}: toe-side pairs {de.size}")
print(f"  |change in extra cut|: p99 {np.percentile(de,99):.1f} max {de.max():.1f} m; over 50 m {int((de>50).sum())}, over 100 m {int((de>100).sum())}, over 200 m {int((de>200).sum())}")
for nm, x, y in (("relief", sb, sf), ("finished", fb, ff)):
    print(f"  |step| {nm}: base p99 {np.percentile(x,99):.1f} max {x.max():.1f}, over 100 m {int((x>100).sum())} | fix p99 {np.percentile(y,99):.1f} max {y.max():.1f}, over 100 m {int((y>100).sum())}")
