"""CB-7's bars read in Python on the Rust's dumps (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11, "Bars"), for the
rock-blind arm `c0+sh` and the CB-7 arm `c0+sh+rk` of `mrb_belts` (`MRB_FIELDS`, `MRB_STAGES`).

    py -3.11 -I cb7bars.py <fields> <world>_s<seed>...     # one JSON line per world

Needs `CB5_OUT` (scratch; the prototype's loader caches each arm's drained stage 3 there). Per world, each arm read on
its own zones, `E` and stage 3 (`folds.stage3`, the loader every CB-8 round used), the harness's stage 7 (`.s7.f32`,
CB-8 on stage 5 itself) drained (`cb8.drain`, as the study's saved surfaces were); every height read below is that
drained surface, and "carved" (G15) is the undrained stage 7 against stage 5:
- G7: `coh` (coherence, `cb8.read.world`), `hk` (CB-R2 per flank: `[outlets, Hovius, transverse share, half-width]`),
  `fail` (flanks with 6 or more outlets over 1.86), `stuck`; `b13a` (land share of the finished world, rock minus blind)
  and `b13b` (median height of the plains, `E` under 1 m and land in both, rock over blind, minus 1);
- G3 (on 800 and 1 600 km): the forelimb ratio of the folds (`.fold.f32`) by the cell's own column (`.col.u8`: shale,
  salt, basement), mean(-dh/du | < 0) / mean(dh/du | > 0) on cells over 1 m, `u` the unit fall of `E` smoothed by a
  Gaussian of 10 km (the sheets' `bars.ratio`), each arm on its own folds;
- G6 `lift`: on the intersect ground (`.ig.u8`), the competent member's share (`.rk7.u8` limestone or sandstone) of
  ridge-top cells (the 5 x 5 maximum of stage 7, over 1 m above the 5 x 5 minimum) over its share of all cells;
- G10 `valley`: the strike valley at the core's edge (`cb7r.valley`'s text, copied below), rock and blind;
- G11 `speckle`: on fold ground after stage 7, member cells in 8-connected bodies of 3 cells or fewer;
- G13 `forearc`: median 9 x 9 relief on forearc land (zone 7) after stage 7, rock and blind, with the cell count;
- G14 `etch`: p95 of |h - 3 x 3 mean| after stage 7 over the blind arm's on the same cells, on cover land within one
  cell of the band's outer edge and on fold ground, each cell's 3 x 3 land in both arms (the warp moves the coast);
- G15 `carve`: on the edge cells of CB-8's carved ground (`.s7` != `.s5`, land, with an uncarved land neighbour in the
  3 x 3), the p50 step up to the highest uncarved neighbour, rock and blind;
- G8 (a) `contacts`: 4-neighbour pairs across the intersect ground's edge whose stage-6 rock differs where the ridge
  (`.fold` and `.sheet`) is under 1 m on both sides.

    py -3.11 -I cb7bars.py <fields> lbb6 <small world> <large world> [margin km]   # LB-B6, one JSON line

LB-B6: each cell of the larger window whose centre lies inside the smaller window by more than `margin` km (default
100, over a fold's half-length and the warp's reach) is matched to the smaller window's cell at that planet km (nearest);
over the matched land cells, the share whose stage-6 rock (`.rk6.u8`) agrees, the share on the intersect ground in both
(`.ig.u8`) and the rock's agreement there, and the same for the column code (`.col.u8`, a pure function of planet km).
Must never: assert, write into an evidence folder, or be read as engine code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.normpath(os.path.join(HERE, "..", ".."))
os.environ.setdefault("CB5_FIELDS", sys.argv[1] if len(sys.argv) > 1 else ".")
sys.path.insert(0, os.path.join(EV, "causal-belts-cb8-erosion-2026-12-20"))
import cb8  # noqa: E402  (puts every earlier folder on the path: hk, folds, read, fast)
from fast import p2  # noqa: E402

BLIND, ROCK = "c0+sh", "c0+sh+rk"
LIMESTONE, SANDSTONE, SHALE, SCHIST = 7, 8, 9, 2
COVER = (2, 9, 6)


def rd(stem, ext, shape, dt="<f4"):
    p = f"{os.environ['CB5_FIELDS']}/{stem}.{ext}"
    return np.fromfile(p, dt).reshape(shape) if os.path.exists(p) else None


def ratio(h, ux, uy, keep):
    """The sheets' `bars.ratio`: mean(-dh/du | < 0) / mean(dh/du | > 0) over `keep`."""
    gy, gx = np.gradient(h)
    du = (gx * ux + gy * uy)[keep]
    neg, pos = du[du < 0], du[du > 0]
    return round(float(-neg.mean() / pos.mean()), 3) if len(neg) > 50 and len(pos) > 50 else None


def valley(w, h):
    """`cb7r.valley` (the study's fault 1 reader), its text copied: cover against the core (zone 4) binned by distance
    from the core's edge (1 km bins, -10..+30 km) in 100 km pieces along the margin; the strike valley the lowest bin
    within 0-15 km, its depth the lower of the two highest bins either side within 15 km less it; medians over pieces."""
    core = w.zone == 4
    if not core.any():
        return {}
    cov = np.isin(w.zone, COVER)
    land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    dz = np.where(core, -ndi.distance_transform_edt(core), ndi.distance_transform_edt(~core)) * w.c
    g = cb8.hk.geometry(w, w.S3)
    sarc = np.full(w.E.shape, np.nan)
    sarc[g["cy"], g["cx"]] = g["s"] + 1e5 * g["m"]
    sel = land & (core | cov) & (dz > -10) & (dz < 30) & ~np.isnan(sarc)
    piece = (sarc[sel] // 100).astype(int)
    b = np.floor(dz[sel]).astype(int) + 10
    hv = h[sel]
    depths = []
    for p in np.unique(piece):
        k = piece == p
        prof = np.full(40, np.nan)
        for i in range(40):
            v = hv[k & (b == i)]
            if len(v) >= 10:
                prof[i] = np.median(v)
        if np.isnan(prof[10:26]).all() or np.isnan(prof).sum() > 10:
            continue
        i0 = 10 + int(np.nanargmin(prof[10:26]))
        left, right = np.nanmax(prof[max(i0 - 15, 0):i0 + 1]), np.nanmax(prof[i0:i0 + 16])
        dep = min(left, right) - prof[i0]
        if np.isfinite(dep) and dep > 0:
            depths.append(dep)
    return dict(pieces=len(depths), depth_p50=round(float(np.median(depths))) if len(depths) >= 3 else None)


def arm(world, a):
    stem = f"{world}_{a}"
    w = cb8.folds.stage3(stem)
    sh = w.E.shape
    js = json.load(open(f"{os.environ['CB5_FIELDS']}/{stem}.json"))
    S5, S7 = rd(stem, "s5.f32", sh).astype(float), rd(stem, "s7.f32", sh).astype(float)
    H = (rd(stem, "height.f32", sh).astype(float) - js["sea"]) * js["mpu"]
    return dict(w=w, stem=stem, S5=S5, S7=S7, H=H, js=js, sh=sh)


def g7(a):
    w = a["w"]
    g = cb8.hk.geometry(w, w.S3)
    hd, stuck = cb8.drain(w, a["S7"])
    rdw = cb8.read.world(w, g, hd)
    hk = cb8.hk.world_flanks(w, g, hd)
    fail = sorted(k for k, v in hk.items() if v[0] >= 6 and v[1] is not None and v[1] > 1.86)
    return dict(coh=rdw.get("coh"), hk=hk, fail=fail, stuck=stuck), hd


def relief(h, k):
    return ndi.maximum_filter(h, size=k, mode="nearest") - ndi.minimum_filter(h, size=k, mode="nearest")


def world(world):
    km = float(world.split("region")[1].split("_")[0]) if "region" in world else 40075.0
    out = dict(world=world)
    A = {t: arm(world, a) for t, a in (("blind", BLIND), ("rock", ROCK))}
    for t, a in A.items():
        r, hd = g7(a)
        a["hd"] = hd
        out[t] = r
    # B13: the finished worlds.
    E = A["rock"]["w"].E
    land_r, land_b = A["rock"]["H"] >= 0, A["blind"]["H"] >= 0
    out["b13a"] = round(float(land_r.mean() - land_b.mean()), 5)
    plains = (E < 1.0) & (A["blind"]["w"].E < 1.0) & land_r & land_b
    out["b13b"] = round(float(np.median(A["rock"]["H"][plains]) / np.median(A["blind"]["H"][plains]) - 1), 4)
    sh = A["rock"]["sh"]
    st = A["rock"]["stem"]
    ig = rd(st, "ig.u8", sh, np.uint8) == 1
    band = rd(st, "band.u8", sh, np.uint8) == 1
    rk6, rk7 = rd(st, "rk6.u8", sh, np.uint8), rd(st, "rk7.u8", sh, np.uint8)
    member = np.isin(rk7, (LIMESTONE, SANDSTONE))
    w = A["rock"]["w"]
    land = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    h = A["rock"]["hd"]
    # G3, by the cell's own column, each arm on its own folds.
    if km <= 1600:
        g3 = {}
        for t, a in A.items():
            f = rd(a["stem"], "fold.f32", sh)
            col = rd(a["stem"], "col.u8", sh, np.uint8) // 2
            Es = ndi.gaussian_filter(a["w"].E, 10.0 / a["w"].c, mode="nearest")
            gy, gx = np.gradient(Es)
            n = np.hypot(gx, gy)
            ux, uy = np.where(n > 0, -gx / np.maximum(n, 1e-12), 0), np.where(n > 0, -gy / np.maximum(n, 1e-12), 0)
            for k, name in ((0, "shale"), (1, "salt"), (2, "basement")):
                keep = (f > 1.0) & (col == k) & (n > 0)
                g3[f"{t}_{name}"] = [ratio(f, ux, uy, keep), int(keep.sum())]
        out["g3"] = g3
    # G6 lift on the intersect ground after stage 7.
    top = (ndi.maximum_filter(h, 5, mode="nearest") == h) & (h - ndi.minimum_filter(h, 5, mode="nearest") > 1.0) & ig
    out["g6_lift"] = round(float(member[top].mean() / max(member[ig].mean(), 1e-9)), 3) if top.any() and member[ig].any() else None
    # G10 strike valley.
    out["g10"] = {t: valley(a["w"], a["hd"]) for t, a in A.items()}
    vr, vb = out["g10"]["rock"].get("depth_p50"), out["g10"]["blind"].get("depth_p50")
    out["g10_ratio"] = round(vr / vb, 3) if vr is not None and vb else None
    # G11 speckle on fold ground.
    fg = np.isin(w.zone, COVER) & land
    comp = member & fg
    lab, nb = ndi.label(comp, structure=np.ones((3, 3)))
    if nb:
        size = np.bincount(lab.ravel())[1:]
        out["g11_speckle"] = round(float(size[size <= 3].sum() / size.sum()), 4)
    # G13 forearc relief.
    g13 = {}
    for t, a in A.items():
        fa = (a["w"].zone == 7) & (a["S7"] >= 0)
        g13[t] = [round(float(np.median(relief(a["hd"], 9)[fa]))) if fa.any() else None, int(fa.sum())]
    out["g13"] = g13
    if g13["rock"][0] and g13["blind"][0]:
        out["g13_ratio"] = round(g13["rock"][0] / g13["blind"][0], 3)
    # G14 etched lines: on cover land within one cell of the band's outer edge, and on fold ground.
    cov_land = np.isin(w.zone, COVER) & land
    edge = cov_land & ndi.maximum_filter(band, 3) & ndi.maximum_filter(cov_land & ~band, 3)
    dev = lambda s: np.abs(s - ndi.uniform_filter(s, 3, mode="nearest"))  # noqa: E731
    dr, db = dev(A["rock"]["hd"]), dev(A["blind"]["hd"])
    # The two arms' coasts differ (CB-7's warp moves the zones and `E`, Ruling LA (ai)): a cell is read only where its
    # 3 x 3 is land in both, so a coast in one arm alone is not read as roughness.
    both = ndi.minimum_filter((A["rock"]["hd"] >= 0) & (A["blind"]["hd"] >= 0), 3, mode="nearest")
    edge, fg14 = edge & both, fg & both
    out["g14"] = {k: [round(float(np.percentile(dr[m], 95) / np.percentile(db[m], 95)), 3), int(m.sum())] if m.sum() > 100 else None
                  for k, m in (("band_edge", edge), ("fold_ground", fg14))}
    # G15 the carve's edge.
    g15 = {}
    for t, a in A.items():
        carved = (a["S7"] != a["S5"]) & (a["S5"] >= 0)
        unc = ~carved & (a["S7"] >= 0)
        hi = ndi.maximum_filter(np.where(unc, a["hd"], -np.inf), 3, mode="nearest")
        e = carved & np.isfinite(hi)
        g15[t] = [round(float(np.median((hi - a["hd"])[e])), 1) if e.any() else None, int(e.sum())]
    out["g15"] = g15
    if g15["rock"][0] is not None and g15["blind"][0]:
        out["g15_ratio"] = round(g15["rock"][0] / g15["blind"][0], 3)
    # G8 (a): stage-6 contacts across the intersect ground's edge where no ridge stands.
    ridge = rd(st, "fold.f32", sh).astype(float)
    sheet = rd(st, "sheet.f32", sh)
    if sheet is not None:
        ridge = np.maximum(ridge, sheet)
    flat = ridge < 1.0
    n_c = 0
    for ax in (0, 1):
        a_, b_ = [slice(None)] * 2, [slice(None)] * 2
        a_[ax], b_[ax] = slice(0, -1), slice(1, None)
        a_, b_ = tuple(a_), tuple(b_)
        across = (ig[a_] != ig[b_]) & flat[a_] & flat[b_] & land[a_] & land[b_]
        n_c += int((across & (rk6[a_] != rk6[b_])).sum())
    out["g8a_contacts"] = n_c
    out["band_cells"], out["ig_cells"] = int(band.sum()), int(ig.sum())
    return out


def lbb6(small, large, margin="100"):
    d = os.environ["CB5_FIELDS"]
    S, L = (json.load(open(f"{d}/{w}_{ROCK}.json")) for w in (small, large))
    rdw = lambda w, j, e, dt: np.fromfile(f"{d}/{w}_{ROCK}.{e}", dt).reshape(j["gh"], j["gw"])  # noqa: E731
    (sx0, sy0, sc), (lx0, ly0, lc) = S["frame"], L["frame"]
    m = float(margin)
    yy, xx = np.mgrid[0:L["gh"], 0:L["gw"]]
    px, py = lx0 + (xx + 0.5) * lc, ly0 + (yy + 0.5) * lc
    inside = (px > sx0 + m) & (px < sx0 + S["gw"] * sc - m) & (py > sy0 + m) & (py < sy0 + S["gh"] * sc - m)
    ix, iy = ((px[inside] - sx0) / sc).astype(int), ((py[inside] - sy0) / sc).astype(int)
    out = dict(small=small, large=large, margin_km=m, matched=int(inside.sum()))
    hl = (rdw(large, L, "height.f32", "<f4")[inside] >= L["sea"]) & (rdw(small, S, "height.f32", "<f4")[iy, ix] >= S["sea"])
    for e, dt in (("rk6.u8", np.uint8), ("col.u8", np.uint8), ("ig.u8", np.uint8)):
        a, b = rdw(large, L, e, dt)[inside], rdw(small, S, e, dt)[iy, ix]
        out[e.split(".")[0]] = round(float((a == b)[hl].mean()), 4)
    a_ig, b_ig = rdw(large, L, "ig.u8", np.uint8)[inside] == 1, rdw(small, S, "ig.u8", np.uint8)[iy, ix] == 1
    both = a_ig & b_ig & hl
    a, b = rdw(large, L, "rk6.u8", np.uint8)[inside], rdw(small, S, "rk6.u8", np.uint8)[iy, ix]
    out["ig_both"], out["rk6_on_ig_both"] = int(both.sum()), round(float((a == b)[both].mean()), 4) if both.any() else None
    print(json.dumps(out), flush=True)


if __name__ == "__main__":
    if sys.argv[2] == "lbb6":
        lbb6(*sys.argv[3:])
        sys.exit(0)
    for wd in sys.argv[2:]:
        print(json.dumps(world(wd), default=str), flush=True)
