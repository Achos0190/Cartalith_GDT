"""Why CB-8's candidate breaks 1 600 km 71077345 `1+` (0.91 at stage 5, 2.41 after): where does the water of the flank's
crest strip go, on the belt-free ground the candidate starts from, at stage 5, and after the candidate?

    python why1.py <stem> <surface> <flank> <saved>...     # one JSON line per saved surface (`base` = the ground it rises from)

For the flank's own cells within `hov.REACH` (0.15) of the half-width of the divide (the strip a transverse catchment must
reach), the share whose D8 path, on the drained surface, leaves the belt through: this flank's front (|rel| at least
`hk.AT_FRONT` of the half-width), this flank short of its front, another flank, or no exit. Plus, for the flank's
transverse outlets, the spread of their arc length `s` (km): clustered outlets read a small mean spacing. A reading of
where water goes, never a bar; nothing here is engine code.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import sheets  # noqa: E402
from sheets import cb8, hk  # noqa: E402
from fast import p2, sd  # noqa: E402


def main(stem, surface, fk, *saved):
    w, S, _ = cb8.load(stem, surface)
    g = hk.geometry(w, w.S3)
    gw = S.shape[1]
    belt = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    k, sg = int(fk[:-1]), (1 if fk[-1] == "+" else -1)
    mine = (g["m"] == k) & (sg * g["rel"] > 0) & ~np.isnan(g["wfd"])
    crest = mine & (np.abs(g["rel"]) <= hk.hov.REACH * np.where(mine, g["wfd"], 0))
    at = np.full(S.size, -1)
    at[g["cy"] * gw + g["cx"]] = np.arange(len(g["cy"]))
    for name in saved:
        if name == "base":   # the ground the candidate's `grow` starts from (`keep`: the bare belt's envelope taken off),
            # held at the floor (`min(S, 10 m)`) as its first step holds it; saved as `<surface>@base` for `outl.py`
            bare = np.load(f"{sd.OUT}/f6_{stem}_none.npz")["S"].astype(float)
            h0 = np.where(cb8.free_mask(w), S - np.maximum(bare - cb8.base_of(w, bare), 0), S)
            h = cb8.drain(w, np.maximum(h0, np.where(cb8.free_mask(w), np.minimum(S, cb8.FLOOR_M), -np.inf)))[0]
            np.savez_compressed(f"{sd.OUT}/f6_{stem}_{surface}@base.npz", S=h.astype(np.float32), fold=np.zeros(h.shape, np.float32), S3=w.S3.astype(np.float32))
        else:
            h = np.load(f"{sd.OUT}/f6_{stem}_{name}.npz")["S"].astype(float)
        rec, _ = p2.d8(h, h < 0, w.wrap, w.c ** 2)
        out_cell, ex = hk.hov.exits(belt, rec)
        e = ex[g["cy"][crest] * gw + g["cx"][crest]]
        jo = np.where(e >= 0, at[np.maximum(e, 0)], -1)
        own = (jo >= 0) & (g["m"][np.maximum(jo, 0)] == k) & (sg * g["rel"][np.maximum(jo, 0)] > 0)
        front = own & (np.abs(g["rel"][np.maximum(jo, 0)]) >= hk.AT_FRONT * np.nan_to_num(g["wfd"][np.maximum(jo, 0)]))
        n = max(len(e), 1)
        res = hk.world_flanks(w, g, h).get(fk)
        # the transverse outlets' arc length: rebuild hk's selection for this flank
        ok_cells = np.unique(e[front])
        s_out = np.sort(g["s"][at[ok_cells]]) if len(ok_cells) else np.zeros(0)
        print(json.dumps(dict(world=stem.replace("_c0+nf", ""), flank=fk, surface=name, crest_cells=int(crest.sum()),
                              to_front=round(float(front.sum() / n), 3), to_own_short=round(float((own & ~front).sum() / n), 3),
                              to_other_flank=round(float(((jo >= 0) & ~own).sum() / n), 3), no_exit=round(float((e < 0).sum() / n), 3),
                              crest_outlets=int(len(ok_cells)), crest_outlet_s_km=[round(float(v)) for v in s_out],
                              flank_arc_km=round(float(np.ptp(g["s"][mine]))), hk=res)), flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
