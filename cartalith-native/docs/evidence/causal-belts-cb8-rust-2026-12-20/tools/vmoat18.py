"""Section 18 (verifier, 2026-12-21): an independent read of `slope_away` (section 17) on one world, from run
directories written by `mrb_belts` with `MRB_FIELDS` and the local hook `VCB8_DUMP` (pre_/post_/sea_ relief-stage
dumps). `base` ran with the local toggle `VMOAT_OFF` (the pass skipped), `fix` without it; same binary.

py -I vmoat18.py <base dir> <fix dir> <stem>

The counter-slope is read differently from `vslope.py` on purpose: for each toe-side cell, the direction away from
its nearest cell of the belt's ground (the EDT's own index, not the gradient of the distance), and the height sampled
bilinearly one cell ahead and one cell behind along it; rising = ahead higher than behind."""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi

bd, fd, stem = sys.argv[1], sys.argv[2], sys.argv[3]
j = json.load(open(f"{fd}/{stem}.json")); gw, gh, km, wrap = j["gw"], j["gh"], j["km"], j["wrap"]; c = km / gw
def rel(d, which):
    f = glob.glob(f"{d}/{which}_*.f32")[0]
    return np.fromfile(f, "<f4").astype(float).reshape(gh, gw)
tag = glob.glob(f"{fd}/sea_*.txt")[0]
sea0, peak = map(float, open(tag).read().split()); m = peak / (1 - sea0)
F = lambda d, n, t="<f4": np.fromfile(f"{d}/{stem}.{n}", t).reshape(gh, gw)
E = F(fd, "env.f32").astype(float); z = F(fd, "zone.u8", np.uint8)
pre_b, pre_f = rel(bd, "pre"), rel(fd, "pre")
assert np.array_equal(pre_b, pre_f), "the two builds' pre-CB-8 fields differ"
pre, base, fix = pre_f, rel(bd, "post"), rel(fd, "post")
belt = E > 10
td, ind = ndi.distance_transform_edt(~belt, return_indices=True); td = td * c
zd = ndi.distance_transform_edt(z == 0) * c
yy, xx = np.mgrid[0:gh, 0:gw].astype(float)
uy, ux = yy - ind[0], xx - ind[1]
nrm = np.maximum(np.hypot(uy, ux), 1e-9); uy, ux = uy / nrm, ux / nrm
def along(Fd):
    a = ndi.map_coordinates(Fd, [yy + uy, xx + ux], order=1, mode="nearest")
    b = ndi.map_coordinates(Fd, [yy - uy, xx - ux], order=1, mode="nearest")
    return (a - b) * m / (2 * c)  # m per km, + = rising away from the belt
toe = (~belt) & (z > 0) & (pre >= sea0)
print(f"== {stem}: cell {c:.4f} km, mpu {m:.1f}")
bands = ((0, 2), (2, 5), (5, 10), (10, 15), (15, 20), (10, 20))
for nm, Fd in (("pre CB-8", pre), ("base", base), ("fix", fix)):
    s = along(Fd)
    row = []
    for lo, hi in bands:
        sel = toe & (td > lo) & (td <= hi)
        x = s[sel]
        row.append(f"{lo}-{hi}: {100*(x>0).mean():4.1f}% ({100*(x>10).mean():4.1f}% >10)")
    print(f"  rising away, {nm:8s} | " + " | ".join(row))
for nm, Fd in (("base", base), ("fix", fix)):
    cut = (pre - Fd) * m
    row = []
    for lo, hi in bands[:5]:
        sel = toe & (td > lo) & (td <= hi)
        row.append(f"{lo}-{hi}: p50 {np.median(cut[sel]):6.1f} p90 {np.percentile(cut[sel], 90):6.1f}")
    print(f"  toe-side cut m, {nm:4s} | " + " | ".join(row))
# Where the fix differs from the base at the relief stage.
dif = base != fix
print(f"  cells fix != base: {dif.sum()}; with E > 10: {(dif & belt).sum()}; under the sea before: {(dif & (pre < sea0)).sum()}; "
      f"td >= 20 km: {(dif & (td >= 20)).sum()}; 20 km+ from every zone: {(dif & (zd >= 20)).sum()}; raised by the fix: {(fix > base).sum()}; "
      f"max td of a moved cell {td[dif].max() if dif.any() else 0:.2f} km")
edge = np.zeros((gh, gw), bool); edge[0, :] = edge[-1, :] = True
if not wrap: edge[:, 0] = edge[:, -1] = True
print(f"    of those on the map's rim: {(dif & edge).sum()}")
print(f"  moved by CB-8 at all (fix): far field (20 km+ from zones) {((pre != fix) & (zd >= 20)).sum()}, sea {((pre != fix) & (pre < sea0)).sum()}")
# 4-neighbour pairs.
idx = np.arange(gw * gh).reshape(gh, gw)
P = np.concatenate([idx[:, :-1].ravel(), idx[:-1, :].ravel()]); Q = np.concatenate([idx[:, 1:].ravel(), idx[1:, :].ravel()])
Ef, tdf, pf = E.ravel(), td.ravel(), pre.ravel()
for nm, Fd in (("base", base), ("fix", fix)):
    cut = ((pre - Fd) * m).ravel()
    acr = ((tdf[P] < 20) != (tdf[Q] < 20)) & (pf[P] >= sea0) & (pf[Q] >= sea0) & (Ef[P] <= 10) & (Ef[Q] <= 10)
    x = np.abs(cut[P] - cut[Q])[acr]
    print(f"  across the 20 km line, |change in cut| ({nm}): pairs {acr.sum()}, p50 {np.median(x):.2f} p90 {np.percentile(x,90):.2f} p99 {np.percentile(x,99):.2f} max {x.max():.2f} m")
s15 = toe & (td > 15) & (td < 20)
x = np.concatenate([np.abs(np.diff(pre, axis=1))[s15[:, :-1] & s15[:, 1:]], np.abs(np.diff(pre, axis=0))[s15[:-1] & s15[1:]]]) * m
print(f"  ground's own |4-neighbour step| 15-20 km past the toe, pre: p50 {np.median(x):.1f} p90 {np.percentile(x,90):.1f} p99 {np.percentile(x,99):.1f} m (cap step 30 m/km x cell {30*c:.1f} m)")
# Toe step, finished world and relief stage: toe side less the E side, pairs whose E side CB-8 moved.
for nm, d, Fd in (("base", bd, base), ("fix", fd, fix)):
    h = F(d, "height.f32").astype(float); hf = h.ravel(); sea = j["sea"]; mpu = j["mpu"]
    zf = z.ravel(); land = hf >= sea
    p = np.concatenate([P, Q]); q = np.concatenate([Q, P])
    sel = (Ef[p] > 10) & (Ef[q] <= 10) & land[p] & land[q] & (zf[p] > 0) & (zf[q] > 0) & (pf[p] != Fd.ravel()[p])
    st = (hf[q] - hf[p])[sel] * mpu
    sr = (Fd.ravel()[q] - Fd.ravel()[p])[sel] * m
    w = F(d, "water.u8", np.uint8)
    lk = w == 2
    print(f"  toe step ({nm}): finished p50 {np.median(st):.1f} p99 {np.percentile(st,99):.1f} over 50 m {100*(st>50).mean():.1f}% | relief p50 {np.median(sr):.1f} over 50 m {100*(sr>50).mean():.1f}% (pairs {sel.sum()})")
    # Rim: each edge cell's step to its inward neighbour, relief stage, where the inward neighbour CB-8 moved.
    rows = [(0, 1), (gh - 1, gh - 2)]
    st_e = []
    for r, ri in rows:
        mv = Fd[ri] != pre[ri]
        st_e.append(((Fd[r] - Fd[ri]) * m)[mv & (pre[r] >= sea0)])
    if not wrap:
        for cc, ci in ((0, 1), (gw - 1, gw - 2)):
            mv = Fd[:, ci] != pre[:, ci]
            st_e.append(((Fd[:, cc] - Fd[:, ci]) * m)[mv & (pre[:, cc] >= sea0)])
    se = np.concatenate(st_e)
    print(f"    rim over inner, relief ({nm}): n {se.size} p50 {np.median(se):.1f} p99 {np.percentile(se,99):.1f} max {se.max():.1f} m | lakes: all {lk.sum()}, belt side {(lk & belt).sum()}, toe 0-20 km {(lk & ~belt & (td <= 20)).sum()}, beyond {(lk & ~belt & (td > 20)).sum()}")
