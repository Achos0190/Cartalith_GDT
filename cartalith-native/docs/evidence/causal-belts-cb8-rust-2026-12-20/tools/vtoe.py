"""The toe and the map edge (2026-12-21, the fix of section 14's two defects): reads one run directory of
`mrb_belts` with `MRB_FIELDS` (finished world: height, env, zone, water, json) and the verifier's local hook
`VCB8_DUMP` (relief stage before and after CB-8: pre_*, post_*, sea_*), both written into the same directory.

py -I vtoe.py <dir> <stem>

Prints, in metres:
- toe pairs (finished world): 4-neighbour land pairs inside the drawn zones, one cell with E over 10 m (D1's old
  ground) and one with E at most 10 m (the toe side); step = toe-side height less the E side's. Median, p99, share
  over 50 m, of the pairs whose E-side cell CB-8 moved at the relief stage ("uncut toe cell over its cut neighbour").
- the same pairs at the relief stage (post), and the step before CB-8 (pre).
- edge rim (relief stage post and finished): each map-edge cell (first/last row, and first/last column when the map
  does not wrap) whose inward neighbour CB-8 moved; step = edge less inner. count, p50, p99, max.
- far field moved (cells 20 km or more from every zone that CB-8 moved; must be 0) and sea cells moved (must be 0).
- lake cells in the finished world (water class 2).
"""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi

d, stem = sys.argv[1], sys.argv[2]
j = json.load(open(f"{d}/{stem}.json"))
gw, gh, km, sea, mpu, wrap = j["gw"], j["gh"], j["km"], j["sea"], j["mpu"], j["wrap"]
c = km / gw
F = lambda n, t="<f4": np.fromfile(f"{d}/{stem}.{n}", t).reshape(gh, gw)
h = F("height.f32").astype(float)
E = F("env.f32").astype(float)
z = F("zone.u8", np.uint8)
water = F("water.u8", np.uint8)
pre = glob.glob(f"{d}/pre_*.f32")
if pre:
    tag = pre[0].split("pre_")[1][:-4]
    a = np.fromfile(pre[0], "<f4").astype(float).reshape(gh, gw)
    b = np.fromfile(f"{d}/post_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
    sea0, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split())
    mpu0 = peak / (1 - sea0)
    moved = a != b
else:
    a = b = None
    moved = np.zeros((gh, gw), bool)
dist = ndi.distance_transform_edt(z == 0) * c
land = h >= sea


def pairs():
    """(p, q) index pairs of 4-neighbours, both orders."""
    idx = np.arange(gw * gh).reshape(gh, gw)
    ps = [(idx[:, :-1], idx[:, 1:]), (idx[:-1, :], idx[1:, :])]
    p = np.concatenate([x.ravel() for x, _ in ps] + [y.ravel() for _, y in ps])
    q = np.concatenate([y.ravel() for _, y in ps] + [x.ravel() for x, _ in ps])
    return p, q


p, q = pairs()
hf, Ef, zf, lf, mf = h.ravel(), E.ravel(), z.ravel(), land.ravel(), moved.ravel()
# p: the E side (E > 10 m), q: the toe side (E <= 10 m), both land, both in a drawn zone.
sel = (Ef[p] > 10) & (Ef[q] <= 10) & lf[p] & lf[q] & (zf[p] > 0) & (zf[q] > 0)
cutp = sel & mf[p]


def st(x, name):
    if x.size == 0:
        print(f"  {name}: no pairs")
        return
    print(f"  {name}: pairs {x.size}, p50 {np.median(x):.1f}, p99 {np.percentile(x, 99):.1f}, max {x.max():.1f}, over 50 m {100 * (x > 50).mean():.1f} %")


print(f"{stem} in {d}: cell {c:.4f} km, sea {sea:.6f}, mpu {mpu:.1f}")
st((hf[q] - hf[p])[cutp] * mpu, "toe step, finished world (E side moved by CB-8)")
st((hf[q] - hf[p])[sel] * mpu, "toe step, finished world (all toe pairs)")
if a is not None:
    af, bf = a.ravel(), b.ravel()
    st((bf[q] - bf[p])[cutp] * mpu0, "toe step, relief stage after CB-8 (E side moved)")
    st((af[q] - af[p])[cutp] * mpu0, "toe step, relief stage before CB-8 (same pairs)")
    st(np.abs(bf[q] - bf[p])[sel & (mf[p] | mf[q])] * mpu0, "|step| across the toe, relief stage after, either moved")
    # Yardstick: |step| between neighbours on the same side within 5 km of the toe line, relief stage after (what
    # the ground's own relief is beside the toe), against |step| across the toe.
    te = (ndi.distance_transform_edt(E > 10) * c).ravel()
    tt = (ndi.distance_transform_edt(E <= 10) * c).ravel()
    inE = (Ef[p] > 10) & (Ef[q] > 10) & lf[p] & lf[q] & (zf[p] > 0) & (zf[q] > 0) & (tt[p] < 5) & (tt[q] < 5)
    inT = (Ef[p] <= 10) & (Ef[q] <= 10) & lf[p] & lf[q] & (zf[p] > 0) & (zf[q] > 0) & (te[p] < 5) & (te[q] < 5)
    st(np.abs(bf[q] - bf[p])[sel] * mpu0, "yardstick: |step| across the toe, relief stage after")
    st(np.abs(bf[q] - bf[p])[inE] * mpu0, "yardstick: |step| E side to E side within 5 km of the toe, relief stage after")
    st(np.abs(bf[q] - bf[p])[inT] * mpu0, "yardstick: |step| toe side to toe side within 5 km of the toe, relief stage after")
    st(np.abs(hf[q] - hf[p])[sel] * mpu, "yardstick: |step| across the toe, finished")
    st(np.abs(hf[q] - hf[p])[inE] * mpu, "yardstick: |step| E side to E side within 5 km of the toe, finished")
    # The toe side's own cut, by distance from the toe line (E side), relief stage.
    toe_d = ndi.distance_transform_edt(E <= 10) * c
    cut = (a - b) * mpu0
    for lo, hi in ((0, 2), (2, 5), (5, 10), (10, 15), (15, 20), (20, 1e9)):
        s = (E <= 10) & (z > 0) & (a >= sea0) & (toe_d >= lo) & (toe_d < hi) & (dist < 20)
        if s.any():
            print(f"  toe-side cut at {lo}-{hi} km past the toe (in zones): cells {s.sum()}, moved {100 * moved[s].mean():.0f} %, p50 {np.median(cut[s]):.1f} p99 {np.percentile(cut[s], 99):.1f} m")
    far = moved & (dist >= 20)
    print(f"  far field (>= 20 km from every zone) moved: {far.sum()}; farthest moved {dist[moved].max() if moved.any() else 0:.2f} km")
    print(f"  sea cells moved (relief stage, under sea0): {(moved & (a < sea0)).sum()}")
    # Edge rim: the edge cell less its inward neighbour.
    rims = []
    for (ey, ex, iy, ix) in (
        (0, slice(None), 1, slice(None)),
        (gh - 1, slice(None), gh - 2, slice(None)),
    ) + (() if wrap else ((slice(None), 0, slice(None), 1), (slice(None), gw - 1, slice(None), gw - 2))):
        rims.append((b[ey, ex] - b[iy, ix], h[ey, ex] - h[iy, ix], moved[iy, ix], a[ey, ex] >= sea0, moved[ey, ex], a[ey, ex] - a[iy, ix]))
    rb, rh, mi, el, me, ra = (np.concatenate([np.ravel(x) for x in t]) for t in zip(*rims))
    s = mi & el
    print(f"  edge rim (inner moved, edge land): pairs {s.sum()}, edge moved {me[s].sum()}")
    if s.any():
        for nm, v, m in (("relief after", rb, mpu0), ("relief before", ra, mpu0), ("finished", rh, mpu)):
            x = v[s] * m
            print(f"    {nm}: edge over inner p50 {np.median(x):.1f}, p99 {np.percentile(x, 99):.1f}, max {x.max():.1f} m; over 50 m {(x > 50).sum()}")
print(f"  lake cells (finished, class 2): {(water == 2).sum()}")
