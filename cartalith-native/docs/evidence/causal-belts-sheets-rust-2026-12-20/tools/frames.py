"""The thrust sheets' frames: the engine's stage 5 with the sheets off and on, x1 and x4, with and without rivers, written
to this evidence folder's `frames/` by the committed renderer (`cb8.sheet`, `../../causal-belts-cb6-shapes-2026-12-15/frames.py`).

    py -3.11 -I frames.py <world>_s<seed>...     # CB5_FIELDS = the mrb_belts dumps, CB5_OUT = scratch

Per world: `drv.rust` turns the `c0` (sheets off) and `c0+sh` (sheets on) arms' stage 5 into surfaces in the folds-off arm's
metres, the x4 window is the quarter-width window with the most sheet relief (`frames.busiest` on `<stem>.sheet.f32`), and
`frames/sheets_<world>_s<seed>.jpg` has two columns (off, on) and four rows (x1, x1 with rivers, x4, x4 with rivers).
The window's corner is printed. Must never: write anywhere but this folder's `frames/` and CB5_OUT, or be read as engine code.
"""
import json
import os
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
EV = os.path.normpath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(EV, "causal-belts-cb6-rust-2026-12-20", "tools"))
import drv  # noqa: E402  (puts cb8, k6, folds and the renderer's folder on the path)
import frames as fr  # noqa: E402  (the committed renderer, `causal-belts-cb6-shapes-2026-12-15/frames.py`)


def main(world):
    d = os.environ["CB5_FIELDS"]
    stem = f"{world}_c0+nf"
    drv.rust(stem, f"{world}_c0", "rsoff")
    drv.rust(stem, f"{world}_c0+sh", "rson")
    js = json.load(open(f"{d}/{world}_c0+sh.json"))
    sh = np.fromfile(f"{d}/{world}_c0+sh.sheet.f32", "<f4").reshape(js["gh"], js["gw"])
    y, x = fr.busiest(sh, js["gh"], js["gw"])
    here = drv.cb8.HERE
    drv.cb8.HERE = os.path.join(HERE, "..")
    try:
        drv.cb8.sheet(f"sheets_{world}", stem, f"{y},{x}", "rsoff", "rson")
    finally:
        drv.cb8.HERE = here
    print(f"frames/sheets_{world}.jpg: columns sheets off, sheets on; x4 window at row {y}, column {x}", flush=True)


if __name__ == "__main__":
    for w in sys.argv[1:]:
        main(w)
