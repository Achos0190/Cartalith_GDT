"""Verifier reads (2026-12-21) on C:/cw/vcb8_runs dumps: the engine's own relief-stage field before/after CB-8
(VCB8_DUMP, local instrumentation), and the finished world on/off (VCB8_OFF).
py -I vread.py engine <dir>                      # CB-8 alone in the engine: far moved, seam across 20 km, ground-edge step
py -I vread.py far <on dir> <off dir> <stem>     # finished world far (>20 km) land: on vs off, height, rain, flow
"""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi


def eng(d):
    pre = glob.glob(f"{d}/pre_*.f32")[0]
    tag = pre.split("pre_")[1][:-4]
    gw, gh = map(int, tag.split("_")[0].split("x"))
    a = np.fromfile(pre, "<f4").astype(float).reshape(gh, gw)
    b = np.fromfile(f"{d}/post_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
    sea, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split())
    z = np.fromfile(f"{d}/zone_{tag}.u8", np.uint8).reshape(gh, gw)
    return a, b, sea, peak, z, gw, gh


def engine(d, km):
    a, b, sea, peak, z, gw, gh = eng(d)
    c = float(km) / gw
    mpu = peak / (1 - sea)
    dist = ndi.distance_transform_edt(z == 0) * c
    cut = (a - b) * mpu
    moved = a != b
    print(f"{d}: cell {c:.4f} km, fade {20/c:.1f} cells; moved {moved.sum()}; moved at >=20 km {(moved & (dist >= 20)).sum()}; farthest moved {dist[moved].max() if moved.any() else 0:.2f} km")
    print(f"  under-sea cells moved (must be 0): {(moved & (a < sea)).sum()}; below min(input, floor)? min post-pre {(b-a)[moved].min()*mpu if moved.any() else 0:.1f} m")
    land = a >= sea
    print(f"  max raise (post - pre) {(b-a).max()*mpu:.3f} m")
    # 4-neighbour pairs of land cells
    pairs = []
    for (s1, s2) in [((slice(None), slice(1, None)), (slice(None), slice(None, -1))), ((slice(1, None), slice(None)), (slice(None, -1), slice(None)))]:
        both = land[s1] & land[s2]
        pairs.append((dist[s1][both], dist[s2][both], np.abs(cut[s1][both] - cut[s2][both]), moved[s1][both], moved[s2][both], np.abs(a[s1][both]-a[s2][both])*mpu, np.abs(b[s1][both]-b[s2][both])*mpu))
    d1, d2, dc, m1, m2, sa, sb = (np.concatenate(x) for x in zip(*pairs))
    across = (np.minimum(d1, d2) < 20) & (np.maximum(d1, d2) >= 20)
    if across.any():
        print(f"  change in cut across the 20 km line: pairs {across.sum()}, p50 {np.percentile(dc[across],50):.2f} p99 {np.percentile(dc[across],99):.2f} max {dc[across].max():.2f} m")
    edge = (m1 != m2)
    for lo, hi in ((0, 5), (5, 10), (10, 15), (15, 20), (20, 1e9)):
        sel = edge & (np.minimum(d1, d2) >= lo) & (np.minimum(d1, d2) < hi)
        if sel.any():
            print(f"  ground edge (one moved, one not) at {lo}-{hi} km: pairs {sel.sum()}, step before p50 {np.median(sa[sel]):.1f} p99 {np.percentile(sa[sel],99):.1f}; after p50 {np.median(sb[sel]):.1f} p99 {np.percentile(sb[sel],99):.1f} m; cut change p99 {np.percentile(dc[sel],99):.1f} max {dc[sel].max():.1f}")
    for lo, hi in ((0, 0.01), (0.01, 5), (5, 10), (10, 15), (15, 20)):
        sel = land & (dist >= lo) & (dist < hi) & moved
        if sel.any():
            print(f"  cut at {lo}-{hi} km: cells {sel.sum()}, p50 {np.median(cut[sel]):.1f} p99 {np.percentile(cut[sel],99):.1f} m")


def far(on, off, stem):
    j = json.load(open(f"{on}/{stem}.json")); jo = json.load(open(f"{off}/{stem}.json"))
    gw, gh, km = j["gw"], j["gh"], j["km"]
    c = km / gw
    z = np.fromfile(f"{on}/{stem}.zone.u8", np.uint8).reshape(gh, gw)
    dist = ndi.distance_transform_edt(z == 0) * c
    L = lambda d, n: np.fromfile(f"{d}/{stem}.{n}.f32", "<f4").astype(float).reshape(gh, gw)
    h1, h0 = L(on, "height"), L(off, "height")
    land = (h0 >= jo["sea"]) | (h1 >= j["sea"])
    farl = land & (dist > 20)
    m_own = (h1 - j["sea"]) * j["mpu"] - (h0 - jo["sea"]) * jo["mpu"]
    m_fu = (h1 - h0) * jo["mpu"]
    print(f"{stem} on={on} off={off}: sea {j['sea']:.6f} vs {jo['sea']:.6f}, mpu {j['mpu']:.1f} vs {jo['mpu']:.1f}; far land {farl.sum()}")
    for nm, m in (("own sea", m_own), ("field units", m_fu)):
        a = np.abs(m[farl])
        print(f"  far land moved ({nm}): >1 m {100*(a>1).mean():.1f} %, >20 m {100*(a>20).mean():.2f} %, mean signed {m[farl].mean():.2f} m")
    for n in ("rain", "flow"):
        try:
            r1, r0 = L(on, n), L(off, n)
        except FileNotFoundError:
            continue
        rel = np.abs(r1 - r0) / np.maximum(np.abs(r0), 1e-9)
        print(f"  far {n}: cells differing {100*(r1[farl]!=r0[farl]).mean():.1f} %, rel >5 % {100*(rel[farl]>0.05).mean():.1f} %, >25 % {100*(rel[farl]>0.25).mean():.1f} %")
    rv = f"{on}/{stem}.river.u8"
    try:
        r1 = np.fromfile(rv, np.uint8).reshape(gh, gw) > 0; r0 = np.fromfile(f"{off}/{stem}.river.u8", np.uint8).reshape(gh, gw) > 0
        print(f"  far river cells: on {r1[farl].sum()} off {r0[farl].sum()} differ {(r1 != r0)[farl].sum()}")
        # moved far cells near a river that changed
        chg = ndi.binary_dilation(r1 != r0, iterations=3)
        a = np.abs(m_fu) > 20
        print(f"  far cells moved >20 m (field units) within 3 cells of a changed river: {100*(a & chg)[farl].sum()/max(1,(a)[farl].sum()):.0f} %")
    except FileNotFoundError:
        pass


if __name__ == "__main__":
    {"engine": engine, "far": far}[sys.argv[1]](*sys.argv[2:])
