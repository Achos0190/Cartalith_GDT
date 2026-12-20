"""What water a flank's outlets reach: for each flank of one saved (drained) surface, the transverse outlets CB-R2 counts
(`hk.world_flanks`' selection) split by where their water ends: the open sea (a sea body that touches the map's edge), an
enclosed sea (a body of stage 3's sea that does not: an inland sea or a lake below sea level), or no sea (the map's edge,
or a pit off the belt).

    python fronts.py <stem> <saved> [<flank>...]     # one JSON line per flank

Why: 3 200 km 12345 `2+` reads 2.47 after CB-8's candidate and the sheets do not move it; its frame shows its outlets
on the shores of seas inside the land. A reading of where water goes, never a bar. Nothing here is engine code.
"""
import json
import os
import sys

import numpy as np
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from sheets import cb8, hk  # noqa: E402
from fast import p2, sd  # noqa: E402


def main(stem, saved, *want):
    w = cb8.folds.stage3(stem)
    g = hk.geometry(w, w.S3)
    h = np.load(f"{sd.OUT}/f6_{stem}_{saved}.npz")["S"].astype(float)
    gh, gw = h.shape
    sea = w.S3 < 0
    lab, n = ndi.label(sea, structure=np.ones((3, 3)))
    edge = np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))
    open_sea = np.isin(lab, edge[edge > 0])
    belt = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    rec, _ = p2.d8(h, h < 0, w.wrap, w.c ** 2)
    out_cell, ex = hk.hov.exits(belt, rec)
    at = np.full(h.size, -1)
    at[g["cy"] * gw + g["cx"]] = np.arange(len(g["cy"]))
    on = (ex >= 0) & (at >= 0)
    reach_rel = ndi.minimum(np.abs(g["rel"][at[on]]), ex[on], out_cell)
    jo = at[out_cell]
    sea_f, open_f = sea.ravel(), open_sea.ravel()
    for k in np.unique(g["m"]):
        for sg, sign in ((1, "+"), (-1, "-")):
            fk = f"{k}{sign}"
            if want and fk not in want:
                continue
            ok = jo >= 0
            ok[ok] = (g["m"][jo[ok]] == k) & (sg * g["rel"][jo[ok]] > 0) & ~np.isnan(g["wfd"][jo[ok]])
            ok[ok] &= np.abs(g["rel"][jo[ok]]) >= hk.AT_FRONT * g["wfd"][jo[ok]]
            if not ok.any():
                continue
            tr = ok.copy()
            tr[ok] = reach_rel[ok] <= hk.hov.REACH * g["wfd"][jo[ok]]
            ends = []
            for c in out_cell[tr]:
                i, steps = int(c), 0
                while not sea_f[i] and rec[i] >= 0 and steps < gh * gw:
                    i, steps = int(rec[i]), steps + 1
                ends.append("open" if sea_f[i] and open_f[i] else "enclosed" if sea_f[i] else "none")
            print(json.dumps(dict(world=stem.replace("_c0+nf", ""), surface=saved, flank=fk, front_outlets=int(ok.sum()),
                                  transverse=len(ends), to_open_sea=ends.count("open"), to_enclosed_sea=ends.count("enclosed"),
                                  to_no_sea=ends.count("none"), hk=hk.world_flanks(w, g, h).get(fk))), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
