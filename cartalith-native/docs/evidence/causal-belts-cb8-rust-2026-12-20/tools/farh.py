"""The far changes of README section 5 by height band, the largest moved patches (their heights, relief and rim), and the
late flow (`.flow.f32`) in each patch against far land that did not move.

    py -3.11 -I farh.py <cb8 fields> <base fields> <world>_s<seed>

Nothing here is engine code.
"""
import json, sys
import numpy as np
from scipy import ndimage as ndi
on, off, w = sys.argv[1], sys.argv[2], sys.argv[3]
gw, gh, c = 2048, 1311, float(w.split("region")[1].split("_")[0]) / 2048
def m(d):
    j = json.load(open(f"{d}/{w}_c0.json")); h = np.fromfile(f"{d}/{w}_c0.height.f32", "<f4").astype(float)
    return ((h - j["sea"]) * j["mpu"]).reshape(gh, gw)
a, b = m(on), m(off)
z = np.fromfile(f"{on}/{w}_c0.zone.u8", np.uint8).reshape(gh, gw)
far = ndi.distance_transform_edt(z == 0) * c > 20
land = far & (b > 0)
qs = np.percentile(b[land], [0, 50, 75, 90, 95, 99, 100])
for lo, hi in zip(qs[:-1], qs[1:]):
    s = land & (b >= lo) & (b < hi)
    d = (a - b)[s]
    print(f"{w} far land {lo:7.0f}-{hi:7.0f} m: cells {s.sum():7d}, moved >20 m {np.mean(np.abs(d) > 20):.3f}, change p10/p50/p90 {np.percentile(d, [10, 50, 90]).round(1)}")
big = land & (np.abs(a - b) > 20)
lab, n = ndi.label(big)
sizes = np.bincount(lab.ravel())[1:]
print(" patches", n, "largest", sorted(sizes)[-5:])
order = np.argsort(sizes)[::-1][:3] + 1
for k in order:
    s = lab == k
    ys, xs = np.nonzero(s)
    print(f" patch {k}: {s.sum()} cells, y {ys.min()}-{ys.max()} x {xs.min()}-{xs.max()}, base m p10/p50/p90 {np.percentile(b[s], [10, 50, 90]).round(0)}, CB-8 {np.percentile(a[s], [10, 50, 90]).round(0)}, base std {b[s].std():.0f} CB-8 std {a[s].std():.0f}")
    # the patch's rim in the base: the lowest cell on its boundary
    ring = ndi.binary_dilation(s, iterations=1) & ~s
    print(f"   rim base min {b[ring].min():.0f} m, CB-8 rim min {a[ring].min():.0f} m; base patch min {b[s].min():.0f}")
import os
for name in ("flow", "precip", "rain", "moisture"):
    pa, pb = f"{on}/{w}_c0.{name}.f32", f"{off}/{w}_c0.{name}.f32"
    if os.path.exists(pa) and os.path.exists(pb):
        fa = np.fromfile(pa, "<f4").reshape(gh, gw); fb = np.fromfile(pb, "<f4").reshape(gh, gw)
        for k in order:
            s = lab == k
            print(f" {name} in patch {k}: base p50/p90 {np.percentile(fb[s], [50, 90]).round(2)}, CB-8 {np.percentile(fa[s], [50, 90]).round(2)}")
        un = land & ~big
        print(f" {name} on far land that did not move: base p50 {np.median(fb[un]):.2f}, CB-8 {np.median(fa[un]):.2f}")
