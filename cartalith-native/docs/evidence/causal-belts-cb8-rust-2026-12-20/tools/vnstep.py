"""Section 17 (2026-12-21): the ground's own |step| between 4-neighbours 15-20 km past the toe before CB-8, against the
step the let-down cap (30 m/km) can leave at the 20 km line. py -I vnstep.py <dir> <stem>"""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi
d, stem = sys.argv[1], sys.argv[2]
j = json.load(open(f"{d}/{stem}.json")); gw, gh, km = j["gw"], j["gh"], j["km"]; c = km / gw
tag = glob.glob(f"{d}/pre_*.f32")[0].split("pre_")[1][:-4]
a = np.fromfile(f"{d}/pre_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
sea0, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split()); m = peak / (1 - sea0)
E = np.fromfile(f"{d}/{stem}.env.f32", "<f4").reshape(gh, gw)
td = ndi.distance_transform_edt(E <= 10) * c
s = (E <= 10) & (td > 15) & (td < 20) & (a >= sea0)
x = np.concatenate([np.abs(np.diff(a, axis=1))[s[:, :-1] & s[:, 1:]], np.abs(np.diff(a, axis=0))[s[:-1] & s[1:]]]) * m
print(stem, f"cell {c:.4f} km, cap step {30*c:.1f} m, natural |neighbour step| 15-20 km past toe p50 {np.median(x):.1f} p90 {np.percentile(x,90):.1f} p99 {np.percentile(x,99):.1f}")
