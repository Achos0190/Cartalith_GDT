"""The Rust sheet ground per flank, labelled by the prototype's flank geometry: which flank each sheet-ground cell lies on
(bar "Sheet ground" of `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10: 800 km 12345 `1+`, median half-width 91 km, has
sheet ground at W0 90 and none at 110).

    py -3.11 -I flanks.py <rust dump dir> <stem>...     # CB5_FIELDS (the stage-3 dumps) and CB5_OUT as `proto.py`

Per stem (`<world>_s<seed>_c0+sh`): the flanks as `hk.geometry` keys them on the dump in CB5_FIELDS (`<margin><side>`),
each flank's folded share (`cb8.shares`) and median half-width (km), and the cells of `<rust dump dir>/<stem>.sheetground.u8`
on each. One JSON line per stem. Must never: write into an evidence folder or be read as engine code.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(EV, "causal-belts-cb6-sheets-2026-12-20"))
import sheets  # noqa: E402


def main(rust, stem):
    w = sheets.folds.stage3(stem)
    g = sheets.hk.geometry(w, w.S3)
    share = sheets.cb8.shares(w, g)
    key = np.array([f"{m}{'+' if r > 0 else '-'}" for m, r in zip(g["m"], g["rel"])])
    js = json.load(open(f"{rust}/{stem}.json"))
    sg = np.fromfile(f"{rust}/{stem}.sheetground.u8", np.uint8).reshape(js["gh"], js["gw"]) == 1
    on = sg[g["cy"], g["cx"]]
    out = {}
    for k in share:
        sel = key == k
        out[k] = dict(share=share[k], wfd_p50=round(float(np.nanmedian(np.where(sel, g["wfd"], np.nan)))), cells=int((on & sel).sum()))
    print(json.dumps(dict(stem=stem, dir=rust, total=int(sg.sum()), off_flanks=int(sg.sum() - on.sum()), flanks=out)), flush=True)


if __name__ == "__main__":
    for s in sys.argv[2:]:
        main(sys.argv[1], s)
