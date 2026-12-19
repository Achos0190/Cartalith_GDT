"""The comb on the engine's finished world: does the engine's own erosion and detail gather a smooth flank's water?

    python finished.py <stem>...     # the harness's `.height.f32` of arm `c0+nf` (causal pipeline as built, no folds)

A measurement, not a design change: the finished height, in metres as `dem.port` converts it, read by `read.py`'s
`flank.flanks` and `hov.world_flanks` on the same flanks as the prototype's surfaces. Must never be read as CB-6's
result: these worlds carry no CB-6 folds.
"""
import json
import sys

import numpy as np

import hov
import folds
from fast import sd

for stem in sys.argv[1:]:
    w = folds.stage3(stem)
    g = hov.flank.geometry(w, w.S3)
    js = json.load(open(f"{sd.FIELDS}/{stem}.json"))
    H = ((np.fromfile(f"{sd.FIELDS}/{stem}.height.f32", "<f4").reshape(js["gh"], js["gw"]).astype(float) - js["sea"]) * js["mpu"])
    H = np.where(w.S3 < 0, np.minimum(H, -50.0), np.maximum(H, 0.5))   # the prototype's coast, so the flanks are the same
    fl = hov.flank.flanks(w, w.S3, H, g)[0]
    print(json.dumps(dict(world=stem.replace("_c0+nf", ""), arm="finished", R2={k: [v["n"], v["R2"], v["mean"], v["worst8_mean"]] for k, v in fl.items()},
                          hov=hov.world_flanks(w, g, H))), flush=True)
