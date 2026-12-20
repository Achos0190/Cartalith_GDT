"""The sheets verifier's re-read of the two re-ruled bars, Ruling LA (t) and (u), on mrb_belts dumps (2026-12-20; copied
from the verifier's scratch with only this header and `EV` changed, `EV` now this checkout's evidence folder; its output
on the verifier's dumps is `../results/tu_2026-12-20.jsonl`, which README section 4 quotes). Nothing here is engine code.
(t) forelimb on sheets over 50 m: A = cells with sheet_m > 50 m; B = cells (> 1 m) of 8-connected sheet bodies whose peak > 50 m.
(u) CB-R4 by area: closed basins > 25 km2 touching sheet ground, total area on vs off (km2); also the count, and the area of
    depression cells (any size) lying on sheet ground on vs off.
    py -3.11 -I tu.py <dir> <world>...
"""
import json, os, sys
import numpy as np
from scipy import ndimage as ndi
EV = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..")
sys.path.insert(0, EV + "/causal-belts-sheets-rust-2026-12-20/tools")
sys.path.insert(0, EV + "/causal-belts-cb6-shapes-2026-12-15")
import fast
from fast import p1
import bars

def main(d, w):
    js, ln, on = bars.arm(d, w, "c0+sh")
    _, _, off = bars.arm(d, w, "c0")
    c, wrap = js["frame"][2], bool(js["wrap"])
    E = on("env.f32").astype(float)
    sh = on("sheet.f32").astype(float)
    sg = on("sheetground.u8", np.uint8) == 1
    r = dict(world=w, sheet_cells=int((sh > 0).sum()))
    Es = ndi.gaussian_filter(np.maximum(E, 0.0), bars.FRONT_KM / c, mode=("nearest", "wrap") if wrap else "nearest")
    gy, gx = np.gradient(Es)
    n = np.hypot(gx, gy); fall = n > 1e-9
    ux = np.where(fall, -gx / np.where(fall, n, 1), 0.0); uy = np.where(fall, -gy / np.where(fall, n, 1), 0.0)
    r["fl_all_gt1"] = bars.ratio(sh, ux, uy, (sh > 1.0) & fall)
    # The engine's own front (`front_field`): gauss_blur = 3 box passes of radius round(FRONT_KM / c), edges clamped.
    pr = max(1, int(np.floor(bars.FRONT_KM / c + 0.5)))
    Eb = np.maximum(E, 0.0).astype(np.float32).astype(float)
    for _ in range(3):
        Eb = ndi.uniform_filter1d(Eb, 2 * pr + 1, axis=1, mode="wrap" if wrap else "nearest")
        Eb = ndi.uniform_filter1d(Eb, 2 * pr + 1, axis=0, mode="nearest")
    gy2, gx2 = np.gradient(Eb)
    n2 = np.hypot(gx2, gy2); f2 = n2 > 1e-9
    vx = np.where(f2, -gx2 / np.where(f2, n2, 1), 0.0); vy = np.where(f2, -gy2 / np.where(f2, n2, 1), 0.0)
    r["fl_engine_u_gt1"] = bars.ratio(sh, vx, vy, (sh > 1.0) & f2)
    r["fl_engine_u_gt50"] = bars.ratio(sh, vx, vy, (sh > 50.0) & f2)
    inner = ndi.binary_erosion(sg, structure=np.ones((3, 3)), iterations=2)
    r["fl_C_gt50_off_clip"] = bars.ratio(sh, ux, uy, (sh > 50.0) & fall & inner)
    r["fl_A_gt50"] = bars.ratio(sh, ux, uy, (sh > 50.0) & fall)
    r["cells_gt50"] = int((sh > 50).sum())
    lab, nl = ndi.label(sh > 1.0, structure=np.ones((3, 3)))
    if nl:
        pk = ndi.maximum(sh, lab, index=np.arange(1, nl + 1))
        big = np.zeros(nl + 1, bool); big[1:] = pk > 50.0
        keepB = big[lab] & (sh > 1.0) & fall
        r["fl_B_bodies_gt50"] = bars.ratio(sh, ux, uy, keepB)
        r["bodies"] = [int(nl), int(big.sum())]
    else:
        r["fl_B_bodies_gt50"] = None; r["bodies"] = [0, 0]
    c0 = ln["env_sea"]
    per_m = (1.0 - c0) / (js["mpu"] * (1.0 - js["sea"]))
    m = lambda u: (u.astype(float) - c0) / per_m
    def basins(u):
        S = m(u)
        fill, _, _ = fast.flood(S, S < 0, wrap, c * c)
        dep = (fill - S) > 1e-3
        lab, nl = ndi.label(dep, structure=np.ones((3, 3)))
        on_g = float((dep & sg).sum() * c * c)
        if nl == 0:
            return 0, 0.0, (on_g, 0.0), []
        idx = np.arange(1, nl + 1)
        area = ndi.sum(np.ones_like(S), lab, index=idx) * c * c
        touch = ndi.maximum(sg.astype(float), lab, index=idx) > 0
        k = (area > p1.BASIN_KM2) & touch
        bigl = np.zeros(nl + 1, bool); bigl[1:] = area > p1.BASIN_KM2
        on_g25 = float((bigl[lab] & sg).sum() * c * c)
        return int(k.sum()), float(area[k].sum()), (on_g, on_g25), sorted(round(float(a)) for a in area[k])
    a = basins(on("s5u.f32")); b = basins(off("s5u.f32"))
    r["r4_count_on_off"] = [a[0], b[0]]
    r["r4_area_touch_on_off_km2"] = [round(a[1], 1), round(b[1], 1)]
    r["r4_areas_on"], r["r4_areas_off"] = a[3], b[3]
    r["dep_area_on_ground_on_off_km2"] = [round(a[2][0], 1), round(b[2][0], 1)]
    r["basin25_area_on_ground_on_off_km2"] = [round(a[2][1], 1), round(b[2][1], 1)]
    print(json.dumps(r), flush=True)

if __name__ == "__main__":
    for w in sys.argv[2:]:
        main(sys.argv[1], w)
