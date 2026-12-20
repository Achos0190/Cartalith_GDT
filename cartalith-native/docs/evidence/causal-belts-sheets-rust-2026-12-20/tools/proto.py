"""The thrust sheets' prototype on the engine's own stage-3 dump: the oracle of bar S1 and the counts of "The sheets
exist" (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "Thrust sheets on wide bare flanks: the build specification").

    py -3.11 -I proto.py <stem>...        # CB5_FIELDS = the mrb_belts dumps (MRB_FIELDS), CB5_OUT = scratch

Per stem (any arm's dump: stage 3, `E`, the zones and the margins do not depend on stage 5): the prototype's design
`sh=110+in=0.5+long=1+fl=0.35` exactly as `../../causal-belts-cb8-cells-2026-12-20/col4.py` runs it, the sheets numbered
tip to tip (`drv.fixed_place2`, the CB-6 Rust lane's fix): `sheets.ground` on `hk.geometry` of Python's drained stage 3
with `cb8.shares`, then `sheets.sheet_field`. Saves `CB5_OUT/proto_<stem>.npz` (`on`: the sheet ground; `sheet`: the
sheets in metres, clipped as S9; `got`: each placed sheet's length, km) and prints one JSON line: the ground's cells, the
sheets placed, their lengths, each flank's folded share and median half-width.

Must never: write into an evidence folder, change the prototype (it is imported as committed, one function swapped as
`col4.py` swaps it), or be read as engine code.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(EV, "causal-belts-cb6-rust-2026-12-20", "tools"))
sys.path.insert(0, os.path.join(EV, "causal-belts-cb6-sheets-2026-12-20"))
import sheets  # noqa: E402  (puts cb8, k6, folds, hk and the earlier folders on the path)
import drv  # noqa: E402

ARM = "sh=110+in=0.5+long=1+fl=0.35"   # the design (study section 11.10)


def main(stem):
    sheets.k6._place2 = drv.fixed_place2()   # tip to tip, as col4.py
    w = sheets.folds.stage3(stem)
    g = sheets.hk.geometry(w, w.S3)
    share = sheets.cb8.shares(w, g)
    p = sheets.parse(ARM)
    on = sheets.ground(w, g, share, p)
    box = {}
    orig = sheets.folds.whalebacks

    def keep(*a, **k):
        r = orig(*a, **k)
        box["got"] = r[1]
        return r

    sheets.folds.whalebacks = keep
    try:
        sh, n, _ = sheets.sheet_field(w, g, on, p.get("k", sheets.folds.SHEET_K), 0, p.get("long", 0) > 0, p.get("fl"))
    finally:
        sheets.folds.whalebacks = orig
    got = np.asarray(box.get("got", np.zeros(0)), float)
    np.savez_compressed(f"{os.environ['CB5_OUT']}/proto_{stem}.npz", on=on, sheet=np.asarray(sh, np.float32), got=got)
    key = np.array([f"{m}{'+' if r > 0 else '-'}" for m, r in zip(g["m"], g["rel"])])
    wfd = {k: round(float(np.nanmedian(np.where(key == k, g["wfd"], np.nan)))) for k in share}
    print(json.dumps(dict(stem=stem, ground=int(on.sum()), placed=int(n), len_km=[round(float(v), 1) for v in np.percentile(got, (50, 90))] if len(got) else None,
                          shares=share, wfd_p50=wfd)), flush=True)


if __name__ == "__main__":
    for s in sys.argv[1:]:
        main(s)
