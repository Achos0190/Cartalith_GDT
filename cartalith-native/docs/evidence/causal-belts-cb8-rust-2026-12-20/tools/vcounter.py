"""Verifier 2026-12-21: dh/d(distance from the toe) on the toe side (E <= 10 m, in a zone, land) by distance band, pre-CB-8 / before the fix / after it: the share of cells that rise away from the belt (a counter-slope). Run dirs as vledge.py."""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi
R = "C:/cw/v81_an/runs"
for w, stem in (("region800_71077345", "region800_s71077345_c0+sh+rk"), ("region3200_12345", "region3200_s12345_c0+sh+rk")):
    d = f"{R}/after_{w}"
    j = json.load(open(f"{d}/{stem}.json")); gw, gh, km = j["gw"], j["gh"], j["km"]; c = km / gw
    tag = glob.glob(f"{d}/pre_*.f32")[0].split("pre_")[1][:-4]
    a = np.fromfile(f"{d}/pre_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
    b = np.fromfile(f"{d}/post_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
    sea0, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split()); m = peak / (1 - sea0)
    bb = np.fromfile(glob.glob(f"{R}/before_{w}/post_*.f32")[0], "<f4").astype(float).reshape(gh, gw)
    E = np.fromfile(f"{d}/{stem}.env.f32", "<f4").reshape(gh, gw); z = np.fromfile(f"{d}/{stem}.zone.u8", np.uint8).reshape(gh, gw)
    td = ndi.distance_transform_edt(E <= 10) * c
    gy, gx = np.gradient(td)
    print(w)
    for nm, F in (("pre CB-8", a), ("before fix", bb), ("after fix", b)):
        hy, hx = np.gradient(F * m, c * 1000)
        slope = (hx * gx + hy * gy) / np.maximum(np.hypot(gx, gy), 1e-9)  # dh/d(distance from toe), m per m
        for lo, hi in ((0, 2), (2, 5), (5, 10), (10, 20)):
            s = (E <= 10) & (z > 0) & (a >= sea0) & (td > lo) & (td <= hi)
            x = slope[s] * 1000
            print(f"  {nm:10s} {lo:2d}-{hi:2d} km: dh/d(dist) p50 {np.median(x):6.2f} m/km, rising away (counter-slope) {100*(x>0).mean():5.1f} %, >10 m/km {100*(x>10).mean():5.1f} %")
