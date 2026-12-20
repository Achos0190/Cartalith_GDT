"""The thrust sheets' bars on the engine's stage-5 dumps (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "Thrust sheets
on wide bare flanks: the build specification", "What the Rust must meet").

    py -3.11 -I bars.py <dir> <proto_dir> <world>_s<seed>...    # one JSON line per world

`<dir>` holds `mrb_belts`' dumps (`MRB_FIELDS`, `MRB_STAGES`) of three arms per world: `c0+sh` (the sheets on), `c0`
(the sheets off, the folds on) and `c0+nf` (the folds off: stage 5 is stage 3 filled, step 2 alone); with `BARS_OFF_DIR`
set, `c0` and `c0+nf` are read from there (a mutant's run writes `c0+sh` alone). `<proto_dir>` holds
`proto.py`'s `proto_<world>_s<seed>_c0+sh.npz` (the prototype on the same dump), or is `-`.

Per world:
- `s1`: the Rust sheet ground against the prototype's `sheets.ground`: cells in each, and agreement over their union
  (bar S1, at least 0.99);
- `ground`, `sheets`, `len_km` (p50, p90 of the placed lengths), `cbf2` is the harness's print (not read here);
- `on_ridge`, `on_toe`, `on_sea`, `off_ground`: sheet cells in a ridge zone (`FOLDED` + `SHEETS`), at `E` <= 10 m, under
  the sea, off the sheet ground (bar "No sheet on fold ground"; each 0);
- `cbf1`: sheet or fold cells where `E` <= 0; `cbc2b`: sheet or fold cells over 0.8 `E` (+1 mm);
- `forelimb`: on the sheet field, cells over 1 m with a fall: mean(-dh/du | < 0) / mean(dh/du | > 0), `u` the unit fall of
  `E` smoothed by a Gaussian of 10 km (S8; scipy's filter stands in for the engine's three box passes), `h` and `E` read
  by `np.gradient` per cell (at least 1.25); `forelimb_proto` the same on the prototype's field;
- `low_ground`: sheet cells over 20 m where `E` < 100 m (reported);
- `cbc3`: cells where stage 5 (field units, `.s5u.f32`, bit for bit) differs between the sheets on and off that lie
  outside the sheet ground, the fold cells (`.fold.f32` > 0) and step 7's basins in either arm (a cell off every ridge
  raised at all over the folds-off arm, or a ridge cell over its ridge by more than 2 mm); 0. Stage 5 never lowers a
  cell, so a changed cell off every ridge is a fill raise by construction: the bar's teeth are the sheet cells off their
  ground (S9's clip);
- `r4`: closed basins over 25 km2 touching the sheet ground, sheets on and off (`p1.flood` on stage 5, metres over the
  structure's own coast); `r4_belt`: the belt-zone count (zones 2, 9, 4, 6, 5, 3) with the sheets on (at most 30);
- `clip`: 4-neighbour land pairs across the sheet ground's edge where the sheet stands over 100 m: count, p99 m;
- `b13a`: land share (finished world) on minus off; `b13b`: median height of the plains (`E` < 1 m, land in both) on over
  off, minus 1.

Must never: assert (it reads and prints), write into an evidence folder, or be read as engine code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(EV, "causal-belts-cb6-shapes-2026-12-15"))
import fast  # noqa: E402  (numba twins of `cb5_proto`'s flood: `fast.flood` is `p1.flood`, compiled)
from fast import p1  # noqa: E402  (`cb5_proto`: `BASIN_KM2`, `BELT`)

RIDGES = (2, 9, 6, 3, 4)   # `belt::structure::FOLDED` + `SHEETS`
FRONT_KM = 10.0            # S8


def arm(d, w, a):
    """One arm's dumps: (sidecar, lines, reader)."""
    st = f"{w}_{a}"
    js = json.load(open(f"{d}/{st}.json"))
    ln = json.load(open(f"{d}/{st}.lines.json"))

    def rd(ext, dt="<f4"):
        p = f"{d}/{st}.{ext}"
        return np.fromfile(p, dt).reshape(js["gh"], js["gw"]) if os.path.exists(p) else None
    return js, ln, rd


def ratio(h, ux, uy, keep):
    """mean(-dh/du | < 0) / mean(dh/du | > 0) over `keep`."""
    gy, gx = np.gradient(h)
    du = (gx * ux + gy * uy)[keep]
    neg, pos = du[du < 0], du[du > 0]
    return round(float(-neg.mean() / pos.mean()), 3) if len(neg) and len(pos) else None


def world(d, pdir, w):
    js, ln, on = arm(d, w, "c0+sh")
    od = os.environ.get("BARS_OFF_DIR", d)   # a mutant's run reads the unmutated sheets-off arms from here
    js0, _, off = arm(od, w, "c0")
    _, _, nf = arm(od, w, "c0+nf")
    c, wrap = js["frame"][2], bool(js["wrap"])
    E = on("env.f32").astype(float)
    zone = on("zone.u8", np.uint8)
    sh = on("sheet.f32").astype(float)
    sg = on("sheetground.u8", np.uint8) == 1
    fold = on("fold.f32").astype(float)
    s3 = on("s3.f32").astype(float)   # metres over the finished sea; only its sign is read (land)
    r = dict(world=w)
    # S1 against the prototype.
    pf = f"{pdir}/proto_{w}_c0+sh.npz" if pdir != "-" else None
    if pf and os.path.exists(pf):
        z = np.load(pf)
        po = z["on"]
        r["s1"] = dict(rust=int(sg.sum()), proto=int(po.sum()), both=int((sg & po).sum()),
                       agree=round(float((sg & po).sum() / (sg | po).sum()), 4) if (sg | po).any() else "both empty")
        r["proto_sheets"] = int(len(z["got"]))
        r["proto_len_km"] = [round(float(v), 1) for v in np.percentile(z["got"], (50, 90))] if len(z["got"]) else None
        psh = z["sheet"].astype(float)
    else:
        psh = None
    lens = json.load(open(f"{d}/{w}_c0+sh.sheetlen.json"))
    r["ground"], r["sheets"] = int(sg.sum()), len(lens)
    r["len_km"] = [round(float(v), 1) for v in np.percentile(lens, (50, 90))] if lens else None
    r["sheet_cells"] = int((sh > 0).sum())
    r["sheet_m"] = [round(float(v)) for v in np.percentile(sh[sh > 0], (50, 90))] if (sh > 0).any() else None
    # No sheet on fold ground; CB-F1; CB-C2 (b).
    r["on_ridge"] = int(((sh > 0) & np.isin(zone, RIDGES)).sum())
    r["on_toe"] = int(((sh > 0) & (E <= 10.0)).sum())
    r["on_sea"] = int(((sh > 0) & (s3 < 0)).sum())
    r["off_ground"] = int(((sh > 0) & ~sg).sum())
    r["cbf1"] = int((((sh > 0) | (fold > 0)) & (E <= 0)).sum())
    r["cbc2b"] = int(((np.maximum(sh, fold) > 0.8 * np.maximum(E, 0) + 1e-3)).sum())
    # Forelimb (S8's `u`).
    Es = ndi.gaussian_filter(np.maximum(E, 0.0), FRONT_KM / c, mode=("nearest", "wrap") if wrap else "nearest")
    gy, gx = np.gradient(Es)
    n = np.hypot(gx, gy)
    fall = n > 1e-9
    ux, uy = np.where(fall, -gx / np.where(fall, n, 1), 0.0), np.where(fall, -gy / np.where(fall, n, 1), 0.0)
    r["forelimb"] = ratio(sh, ux, uy, (sh > 1.0) & fall)
    if psh is not None:
        r["forelimb_proto"] = ratio(psh, ux, uy, (psh > 1.0) & fall)
    r["low_ground"] = int(((sh > 20.0) & (E < 100.0)).sum())
    # CB-C3: stage 5 in field units, on against off, outside the sheet ground, the folds and step 7's basins.
    u_on, u_off, u_nf = on("s5u.f32"), off("s5u.f32"), nf("s5u.f32")
    c0 = ln["env_sea"]
    per_m = (1.0 - c0) / (js["mpu"] * (1.0 - js["sea"]))   # `join_envelope`'s `per_m`: (1 - c0) / peak_m
    m = lambda u: (u.astype(float) - c0) / per_m   # noqa: E731
    base = m(u_nf)
    bits = lambda u: u.view(np.uint32)   # noqa: E731
    bare = (fold == 0) & (sh == 0)
    # A fill raise: a cell off every ridge raised at all over the folds-off arm (bit for bit: step 7's lift can be a few
    # mm, 2.6 mm on 1 600 km 71077345), or a ridge cell standing over its ridge by more than the f32 round trip (2 mm).
    fill_on = (bare & (bits(u_on) != bits(u_nf))) | (m(u_on) > base + np.maximum(fold, sh) + 0.002)
    fill_off = ((fold == 0) & (bits(u_off) != bits(u_nf))) | (m(u_off) > base + fold + 0.002)
    changed = u_on.view(np.uint32) != u_off.view(np.uint32)
    r["changed"] = int(changed.sum())
    r["cbc3"] = int((changed & ~sg & ~(fold > 0) & ~fill_on & ~fill_off).sum())
    # CB-R4 on stage 5 (metres over the structure's coast; its sea never moves).
    def basins(u, mask):
        S = m(u)
        fill, _, _ = fast.flood(S, S < 0, wrap, c * c)
        dep = (fill - S) > 1e-3
        lab, nl = ndi.label(dep, structure=np.ones((3, 3)))
        if nl == 0:
            return 0
        idx = np.arange(1, nl + 1)
        area = ndi.sum(np.ones_like(S), lab, index=idx) * c * c
        touch = ndi.maximum(mask.astype(float), lab, index=idx) > 0
        return int(((area > p1.BASIN_KM2) & touch).sum())
    r["r4"] = [basins(u_on, sg), basins(u_off, sg)]
    r["r4_belt"] = basins(u_on, np.isin(zone, p1.BELT))
    # Clip edges: a land pair across the ground's edge where the sheet stands over 100 m.
    land = s3 >= 0
    hs, es = [], 0
    for ax in (0, 1):
        a, b = (slice(None, -1), slice(None)) if ax == 0 else (slice(None), slice(None, -1))
        a2, b2 = (slice(1, None), slice(None)) if ax == 0 else (slice(None), slice(1, None))
        for (p, q) in (((a, b), (a2, b2)), ((a2, b2), (a, b))):
            cut = sg[p] & ~sg[q] & land[p] & land[q] & (sh[p] > 100.0)
            es += int(cut.sum())
            hs.append(sh[p][cut])
    hs = np.concatenate(hs)
    r["clip"] = [es, round(float(np.percentile(hs, 99))) if len(hs) else None]
    # B13 on the finished world: on against the sheets-off arm with the folds on.
    def finished(rd, jj):
        return (rd("height.f32").astype(float) - jj["sea"]) * jj["mpu"]
    h1, h0 = finished(on, js), finished(off, js0)
    r["b13a"] = round(float((h1 > 0).mean() - (h0 > 0).mean()), 5)
    plains = (E < 1.0) & (h1 > 0) & (h0 > 0)
    r["b13b"] = round(float(np.median(h1[plains]) / np.median(h0[plains]) - 1), 4) if plains.any() else None
    print(json.dumps(r), flush=True)


if __name__ == "__main__":
    for w in sys.argv[3:]:
        world(sys.argv[1], sys.argv[2], w)
