"""One flank's transverse catchments by the fixed reader: outlet place, half-width, area, and the share of each catchment
on ground that carries folds (`read.BUILT`) and under the fold field (fold > 0).

    python why.py <stem> <arm> <flank>

Why: the one folded flank over 1.86 (README section 5) had to be shown to be the flank's ground, not the folds. Same rules as
`hk.world_flanks`, repeated so each catchment can be printed. Must never: be read as a CB-R2 result (use `hk.py`).
"""
import os, sys
import numpy as np
from scipy import ndimage as ndi
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hk, folds, read
from fast import p2, sd
stem, arm, fk = sys.argv[1:4]
w = folds.stage3(stem)
g = hk.geometry(w, w.S3)
z = np.load(f"{sd.OUT}/f6_{stem}_{arm}.npz")
S, fold = z["S"].astype(float), z["fold"].astype(float)
gh, gw = S.shape
belt = (w.E > hk.flank.p1.E_TOE_M) & (w.S3 >= 0)
rec, _ = p2.d8(S, S < 0, w.wrap, w.c ** 2)
out_cell, ex = hk.hov.exits(belt, rec)
at = np.full(S.size, -1); at[g["cy"] * gw + g["cx"]] = np.arange(len(g["cy"]))
on = (ex >= 0) & (at >= 0); j = at[on]
reach_rel = ndi.minimum(np.abs(g["rel"][j]), ex[on], out_cell)
jo = at[out_cell]
k, sg = int(fk[:-1]), (1 if fk[-1] == "+" else -1)
ok = jo >= 0
ok[ok] = (g["m"][jo[ok]] == k) & (sg * g["rel"][jo[ok]] > 0) & ~np.isnan(g["wfd"][jo[ok]])
ok[ok] &= np.abs(g["rel"][jo[ok]]) >= hk.AT_FRONT * g["wfd"][jo[ok]]
tr = ok.copy(); tr[ok] = reach_rel[ok] <= hk.hov.REACH * g["wfd"][jo[ok]]
built = np.isin(w.zone, read.BUILT).ravel()
idx = np.flatnonzero(on); e = ex[on]
for c in out_cell[tr]:
    cells = idx[e == c]
    y, x = divmod(int(c), gw)
    print(f"outlet at y {y} x {x}: half-width {g['wfd'][at[c]]:.0f} km, area {len(cells) * w.c ** 2:.0f} km2, on fold ground {built[cells].mean():.2f}, under folds {(fold.ravel()[cells] > 1).mean():.2f}")
