"""Coast detail metrics for the BR-1 coast fix (2026-12-13): ONE ruler for the port's dumped worlds
(`crates/cartalith-godot/tests/coast_detail.rs`, `COAST_FIELDS`) and for real DEM windows (Terrain Tiles, read through
the mountain-belt study's `dem.py`), so the port and the Earth are measured by the same code.

Per map: land is height above the sea level (port) or above 0 m (real). Coast cells are land cells with a sea cell
among their four neighbours inside the map (the map edge is not coast).
- D: box-counting dimension of the coast cells over boxes of 2 to 64 cells (0.78 to 25 km on an 800 km map at
  2048 cells, 3.1 to 100 km at 3 200 km): minus the least-squares slope of log N(box) on log box.
- L(r): coast length at ruler r km, N(r) * r with boxes r km across; L(r_fine) / L(r_coarse) is how much longer the
  coast reads at the fine ruler (1 and 25 km on an 800 km map; 5 and 100 km at 3 200 km, as 1 km is under a cell).
- islands: land components (8-connected) of 4 cells or more.
- D_shelf: D of the -1 000 m isobath (SHELF_M), the edge of the continental crust.
- inlets(r): sea components that a morphological closing of the land with a disc of r cells fills (concavities
  narrower than 2 r), of r^2 cells or more: r = 4 and 16 cells (1.6 and 6.3 km at 800 km).

Usage: python -I coast_metrics.py port <fields_dir> <out.json>
       python -I coast_metrics.py real <dl_dir> <out.json>      (fetch the tiles first: see the README)"""
import json, math, os, sys
import numpy as np
from scipy import ndimage

BOX_CELLS = [2, 4, 8, 16, 32, 64]
# The shelf edge: the -1 000 m isobath, past the port's shelf (0 to about -700 m, then a step to -3 000 m and deeper)
# and on Earth's continental slope (the shelf break is near -130 to -200 m), so on both it outlines continental crust.
SHELF_M = -1000.0

def coast_mask(land):
    sea = ~land
    c = np.zeros_like(land)
    c[:, :-1] |= land[:, :-1] & sea[:, 1:]
    c[:, 1:] |= land[:, 1:] & sea[:, :-1]
    c[:-1, :] |= land[:-1, :] & sea[1:, :]
    c[1:, :] |= land[1:, :] & sea[:-1, :]
    return c

def boxes(c, size_cells):
    """Boxes `size_cells` across (a float) that hold a coast cell."""
    ys, xs = np.nonzero(c)
    if len(ys) == 0:
        return 0
    k = np.floor(ys / size_cells).astype(np.int64) * 1_000_000 + np.floor(xs / size_cells).astype(np.int64)
    return len(np.unique(k))

def inlets(land, r):
    pad = r + 2
    L = np.pad(land, pad, constant_values=False)
    dil = ndimage.distance_transform_edt(~L) <= r
    closed = ndimage.distance_transform_edt(dil) > r
    fill = (closed & ~L)[pad:-pad, pad:-pad]
    lab, n = ndimage.label(fill)
    if n == 0:
        return 0
    sizes = ndimage.sum(fill, lab, range(1, n + 1))
    return int((sizes >= r * r).sum())

def dim(land):
    c = coast_mask(land)
    n = [boxes(c, s) for s in BOX_CELLS]
    ok = [(s, k) for s, k in zip(BOX_CELLS, n) if k > 0]
    return float(-np.polyfit(np.log([s for s, _ in ok]), np.log([k for _, k in ok]), 1)[0]) if len(ok) >= 3 else float("nan")

def metrics(land, cell_km, rulers, shelf):
    c = coast_mask(land)
    n = [boxes(c, s) for s in BOX_CELLS]
    ok = [(s, k) for s, k in zip(BOX_CELLS, n) if k > 0]
    d = -np.polyfit(np.log([s for s, _ in ok]), np.log([k for _, k in ok]), 1)[0] if len(ok) >= 3 else float("nan")
    lr = {f"{r:g}": boxes(c, r / cell_km) * r for r in rulers}
    lab, ncomp = ndimage.label(land, structure=np.ones((3, 3)))
    sizes = ndimage.sum(land, lab, range(1, ncomp + 1)) if ncomp else np.array([])
    return {
        "land": float(land.mean()),
        "coast_cells": int(c.sum()),
        "boxes": n,
        "D": float(d),
        "L_km": lr,
        "L_ratio": lr[f"{rulers[0]:g}"] / max(lr[f"{rulers[-1]:g}"], 1e-9),
        "islands": int((sizes >= 4).sum()),
        "inlets4": inlets(land, 4),
        "inlets16": inlets(land, 16),
        "D_shelf": dim(shelf),
    }

def rulers_for(km):
    return [1.0, 5.0, 25.0] if km <= 1000 else [5.0, 25.0, 100.0]

# Real coastal windows, 800 x 512 km at 0.390625 km a cell (the port's region800 grid), Terrain Tiles z8, north up:
# name -> (lat, lon). Chosen to span smooth to intricate coasts; the Zagros window is the study's own.
REAL = {
    "zagros_gulf": (28.9, 52.8),
    "texas_gulf": (28.6, -96.0),
    "namibia": (-23.0, 15.5),
    "brittany": (48.2, -3.6),
    "aegean": (38.3, 24.5),
    "dalmatia": (43.6, 15.8),
    "kyushu": (32.8, 130.6),
    "west_scotland": (57.0, -5.6),
}

def main():
    mode, src, out = sys.argv[1], sys.argv[2], sys.argv[3]
    res = {}
    if mode == "port":
        for f in sorted(os.listdir(src)):
            if not f.endswith(".json"):
                continue
            stem = f[:-5]
            meta = json.load(open(os.path.join(src, f)))
            h = np.fromfile(os.path.join(src, stem + ".height.f32"), "<f4").reshape(meta["gh"], meta["gw"])
            cell_km = meta["km"] / meta["gw"]
            m = (h.astype(np.float64) - meta["sea"]) * meta["mpu"]
            res[stem] = metrics(m > 0.0, cell_km, rulers_for(meta["km"]), m > SHELF_M)
    else:
        os.environ["MBS_DL"] = src
        sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "mountain-belt-study-2026-12-13", "tools"))
        import dem
        for name, (lat, lon) in REAL.items():
            h = dem.window(lat, lon)
            if np.isnan(h).any():
                print(name, "missing tiles:", int(np.isnan(h).sum()), "cells")
                continue
            res[name] = metrics(h > 0.0, 800.0 / 2048, rulers_for(800.0), h > SHELF_M)
    for k, m in res.items():
        print(f"{k:32s} land {m['land']:.3f} D {m['D']:.3f} L {m['L_km']} ratio {m['L_ratio']:.2f} islands {m['islands']} inlets4 {m['inlets4']} inlets16 {m['inlets16']} D_shelf {m['D_shelf']:.3f}")
    json.dump(res, open(out, "w"), indent=1)

if __name__ == "__main__":
    main()
