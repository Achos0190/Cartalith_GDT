"""The frames: one world's arms, and its x4 window beside two real fold belts at the same scale.

    python sheets.py <stem> y0,x0 <real dir>   # y0,x0: top-left cell of the x4 window, in cells of the full map

Same renderer, same river thresholds and (on the second sheet) same 800 km window everywhere. Pale to dark blue: plain
D8 rivers over 60, 200 and 1 000 km2 (the streams that join the trunks); navy: trunks the rivers chose; red: older
rivers kept across the folds. Real rivers are routed by the same D8 on the same 1.5625 km cells.
"""
import importlib.util
import sys

import numpy as np

from o8 import HERE, OUT, graded_fill, os, p1, p2
from pattern import CELL_KM, coarse

spec = importlib.util.spec_from_file_location("sheets3", os.path.join(HERE, "..", "causal-belts-cb5-stage3-2026-12-15", "sheets.py"))
s3 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s3)  # run 3's panel layout
RIVERS = ((60, (120, 175, 240)), (200, (60, 120, 230)), (1000, (20, 60, 200)))


def panel(S, c, window, rivers=False, on=None):
    """One hillshade at x3 relief, with or without its rivers; `on` marks trunk cells (1 river's choice, 2 older)."""
    y0, y1, x0, x1 = window
    sea = S < 0
    rgb = p1.hillshade(S, c * 1000, sea, 3.0)[y0:y1, x0:x1].astype(float)
    if rivers:
        F = graded_fill(S, sea, False, c, np.full(S.shape, 0.02), np.zeros(S.shape))
        _, acc = p2.d8(F, sea, False, c * c)
        a = acc[y0:y1, x0:x1]
        for km2, col in RIVERS:
            rgb[(a >= km2) & ~sea[y0:y1, x0:x1]] = col
    if on is not None:
        rgb[on[y0:y1, x0:x1] == 1] = (0, 0, 110)
        rgb[on[y0:y1, x0:x1] == 2] = (215, 35, 35)
    return rgb


def main(stem, corner, real):
    """Two sheets for one world."""
    y0, x0 = (int(v) for v in corner.split(","))
    tag = stem.replace("_c0+nf", "")
    c = 3200 / 2048 if "3200" in stem else 1600 / 2048
    z = {a: np.load(f"{OUT}/o8_{stem}_{a}.npz") for a in ("0.00", "0.33")}
    S = {a: np.where(v["S3"] < 0, -50.0, np.maximum(v["S5"], 0.5)) for a, v in z.items()}
    gh, gw = S["0.00"].shape
    full, near = (0, gh, 0, gw), (y0, y0 + gh // 4, x0, x0 + gw // 4)
    names = {"0.00": "arm A, the rivers choose", "0.33": "arm B, about one in three older"}
    s3.sheet([[(f"{names[a]}, x1", panel(S[a], c, full, True, z[a]["on"])) for a in z],
              [(f"{names[a]}, x4", panel(S[a], c, near)) for a in z],
              [(f"{names[a]}, x4, rivers", panel(S[a], c, near, True, z[a]["on"])) for a in z]], f"{HERE}/frames/arms_{tag}.jpg")
    if c != CELL_KM:
        return
    rows = [[(f"{names['0.00']}, 800 km", panel(S["0.00"], c, near)), ("the same, rivers", panel(S["0.00"], c, near, True, z["0.00"]["on"]))]]
    for name, label in (("zagros", "Zagros"), ("valley_ridge", "Valley and Ridge")):
        h = coarse(np.nan_to_num(np.load(f"{real}/real_{name}.npy").astype(float)), 4, True)
        w = (0, h.shape[0], 0, h.shape[1])
        rows.append([(f"{label} (real), 800 km", panel(h, CELL_KM, w)), ("the same, rivers", panel(h, CELL_KM, w, True))])
    s3.sheet(rows, f"{HERE}/frames/real_{tag}.jpg")


if __name__ == "__main__":
    main(*sys.argv[1:4])
