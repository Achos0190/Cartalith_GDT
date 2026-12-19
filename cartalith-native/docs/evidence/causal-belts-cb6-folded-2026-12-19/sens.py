"""How CB-R2 by the fixed reader moves with the front rule (`hk.AT_FRONT`) on saved surfaces: 0, 0.3, 0.5 and 0.7 of the
half-width. Answers whether the folds' pass depends on the judgement 0.5 (README section 1).

    python sens.py <stem> <arm> [<arm>...]     # results/at_front_sweep.txt

Must never: change `hk.AT_FRONT` for any other script (it passes the value, it does not set it).
"""
import os, sys, json
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hk, folds
from fast import sd
stem = sys.argv[1]
w = folds.stage3(stem)
g = hk.geometry(w, w.S3)
for arm in sys.argv[2:]:
    S = np.load(f"{sd.OUT}/f6_{stem}_{arm}.npz")["S"].astype(float)
    for af in (0.0, 0.3, 0.5, 0.7):
        r = hk.world_flanks(w, g, S, af)
        print(stem[:18], arm, af, {k: v[:2] for k, v in r.items()})
