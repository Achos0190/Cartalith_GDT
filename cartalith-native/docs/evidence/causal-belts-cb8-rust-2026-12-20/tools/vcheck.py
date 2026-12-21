"""Verifier's own reads for 81b2c2c3 (toe fall, map edge). Not landed tooling.
py -I vcheck.py <before dir> <after dir> <stem>
Both dirs from mrb_belts with MRB_FIELDS + VCB8_DUMP (pre_/post_ relief stage around CB-8)."""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi

bd, ad, stem = sys.argv[1:4]
j = json.load(open(f"{ad}/{stem}.json"))
gw, gh, km, wrap = j["gw"], j["gh"], j["km"], j["wrap"]
c = km / gw


def load(d):
    tag = glob.glob(f"{d}/pre_*.f32")[0].split("pre_")[1][:-4]
    a = np.fromfile(f"{d}/pre_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
    b = np.fromfile(f"{d}/post_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
    sea0, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split())
    jj = json.load(open(f"{d}/{stem}.json"))
    h = np.fromfile(f"{d}/{stem}.height.f32", "<f4").astype(float).reshape(gh, gw)
    rv = glob.glob(f"{d}/{stem}.river.u8")
    riv = np.fromfile(rv[0], np.uint8).reshape(gh, gw) if rv else None
    fl = np.fromfile(f"{d}/{stem}.flow.f32", "<f4").astype(float).reshape(gh, gw)
    wt = np.fromfile(f"{d}/{stem}.water.u8", np.uint8).reshape(gh, gw)
    return dict(a=a, b=b, sea0=sea0, m0=peak / (1 - sea0), h=h, sea=jj["sea"], m=jj["mpu"], riv=riv, flow=fl, water=wt)


B, A = load(bd), load(ad)
E = np.fromfile(f"{ad}/{stem}.env.f32", "<f4").astype(float).reshape(gh, gw)
z = np.fromfile(f"{ad}/{stem}.zone.u8", np.uint8).reshape(gh, gw)
print(f"{stem}: {gw}x{gh}, cell {c:.4f} km, wrap {wrap}")
print("  pre fields identical before/after:", np.array_equal(A["a"], B["a"]))
a = A["a"]
dz = ndi.distance_transform_edt(z == 0) * c
dE = ndi.distance_transform_edt(~(E > 10)) * c  # distance to belt ground (E > 10)
for nm, R in (("before", B), ("after", A)):
    mv = R["a"] != R["b"]
    raised = (R["b"] - R["a"]) * R["m0"]
    print(f"  {nm}: moved {mv.sum()}, raised >1 m {(raised > 1).sum()}, max raise {raised.max():.1f} m; "
          f"moved >=20 km from zones {(mv & (dz >= 20)).sum()}; moved >=20 km from E>10 (non-edge) "
          f"{(mv & (dE >= 20))[1:-1, (0 if wrap else 1):(gw if wrap else gw - 1)].sum()}; sea moved {(mv & (a < R['sea0'])).sum()}")
# Raise on the newly moved toe side
tside = (E <= 10) & (a >= A["sea0"])
r_af = (A["b"] - A["a"]) * A["m0"]
print(f"  after, toe side (E<=10, land) raised >1 m: {(r_af[tside] > 1).sum()}, max {r_af[tside].max():.1f} m, p99.9 {np.percentile(r_af[tside], 99.9):.2f}")

# Step at the toe fall's outer edge: pairs straddling dE = 20 km (both land, inside zones or not), relief-stage cut difference
cutA = (A["a"] - A["b"]) * A["m0"]
def straddle(d, lim):
    out = []
    for (p, q) in (((slice(None), slice(0, -1)), (slice(None), slice(1, None))), ((slice(0, -1), slice(None)), (slice(1, None), slice(None)))):
        dp, dq = d[p], d[q]
        s = ((dp < lim) & (dq >= lim)) | ((dq < lim) & (dp >= lim))
        s &= (a[p] >= A["sea0"]) & (a[q] >= A["sea0"])
        out.append(np.abs(cutA[p] - cutA[q])[s])
    return np.concatenate(out)
def interior(d, lo, hi):
    out = []
    for (p, q) in (((slice(None), slice(0, -1)), (slice(None), slice(1, None))), ((slice(0, -1), slice(None)), (slice(1, None), slice(None)))):
        s = (d[p] >= lo) & (d[p] < hi) & (d[q] >= lo) & (d[q] < hi) & (a[p] >= A["sea0"]) & (a[q] >= A["sea0"])
        out.append(np.abs(cutA[p] - cutA[q])[s])
    return np.concatenate(out)
for nm, d in (("toe fall 20 km line (dist to E>10)", dE), ("zone 20 km line", dz)):
    x = straddle(d, 20.0)
    y = interior(d, 15.0, 20.0)
    if x.size:
        print(f"  |cut change| across {nm}: pairs {x.size}, p50 {np.median(x):.2f}, p99 {np.percentile(x, 99):.2f}, max {x.max():.1f} m; "
              f"inside 15-20 km yardstick p99 {np.percentile(y, 99) if y.size else float('nan'):.2f} m")

# Edge checks (non-wrap: four sides; wrap: top/bottom only)
def rimpairs(F):
    rows = [(F[0, :], F[1, :], F[2, :]), (F[-1, :], F[-2, :], F[-3, :])]
    if not wrap:
        rows += [(F[1:-1, 0], F[1:-1, 1], F[1:-1, 2]), (F[1:-1, -1], F[1:-1, -2], F[1:-1, -3])]
    return [np.concatenate(t) for t in zip(*rows)]
e_pre, i1_pre, i2_pre = rimpairs(A["a"])
for nm, R in (("before", B), ("after", A)):
    e, i1, i2 = rimpairs(R["b"])
    s = (e_pre >= A["sea0"]) & (i1 != i1_pre)
    if s.any():
        st = (e - i1)[s] * A["m0"]; st0 = (e_pre - i1_pre)[s] * A["m0"]
        l = (i1 - i2)[s] * A["m0"]; l0 = (i1_pre - i2_pre)[s] * A["m0"]
        print(f"  {nm} rim (edge land, inner moved) n={s.sum()}: rim-inner p50 {np.median(st):.1f} p99 {np.percentile(st, 99):.1f} max {st.max():.1f} | pre-CB-8 p99 {np.percentile(st0, 99):.1f}; "
              f"row1-row2 p50 {np.median(l):.1f} p99 {np.percentile(l, 99):.1f} | pre p50 {np.median(l0):.1f} p99 {np.percentile(l0, 99):.1f}; "
              f"rim below inner (drains out) {(st < 0).mean() * 100:.1f}% vs pre {(st0 < 0).mean() * 100:.1f}%")
    # finished-world edge: rivers and discharge leaving the map
    eh = np.concatenate([np.ravel(x) for x in rimpairs(R["h"])[0:1]])
    msk = np.zeros((gh, gw), bool); msk[0, :] = msk[-1, :] = True
    if not wrap:
        msk[:, 0] = msk[:, -1] = True
    land_e = msk & (R["h"] >= R["sea"])
    rv = R["riv"]
    print(f"  {nm} finished edge: land edge cells {land_e.sum()}, river cells on edge {(rv[msk] > 0).sum() if rv is not None else 'n/a'}, "
          f"discharge on land edge sum {R['flow'][land_e].sum():.4g}, lake cells {(R['water'] == 2).sum()}")
# Seam on wrap maps: column 0 vs gw-1 step against interior column pairs
if wrap:
    for nm, R in (("before", B), ("after", A)):
        seam = np.abs(R["b"][:, 0] - R["b"][:, -1]) * A["m0"]
        inner = np.abs(R["b"][:, 1:] - R["b"][:, :-1]) * A["m0"]
        mv = (R["a"] != R["b"])
        sm = mv[:, 0] | mv[:, -1]
        print(f"  {nm} seam: rows moved at seam {sm.sum()}, |step| at seam p99 {np.percentile(seam[sm], 99) if sm.any() else 0:.1f}, "
              f"interior moved pairs p99 {np.percentile(inner[mv[:, 1:] | mv[:, :-1]], 99):.1f} m")
