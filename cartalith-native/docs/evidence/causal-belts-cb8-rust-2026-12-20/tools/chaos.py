"""Is the Python-vs-Rust cell difference at 1 600 km a port divergence or the erosion's own sensitivity to rounding
(README section 2)? The Python run twice on the same surface, the second with `eps` metres of independent noise on every
cell, compared over CB-8's ground as cmp8 compares Python with Rust. 5e-5 m read a max of 0.014 m on 1 600 km 12345.

    py -3.11 -I chaos.py <world>_s<seed> <arm> <eps>      # CB5_FIELDS, CB5_OUT as cmp8

Nothing here is engine code.
"""
import os
import sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import cmp8
world, arm, eps = sys.argv[1], sys.argv[2], float(sys.argv[3])
w, S5, S7r, rise_f, r, b = cmp8.arm_surfaces(world, arm)
rel = lambda m: ((m / b["mpu"] + b["sea"]) - r["sea0"]) * r["mpu0"]
Srel = rel(S5); rise = rise_f * r["mpu0"]
h1 = cmp8.cb8.run_erosion(cmp8.Same(w, Srel, rise), Srel, cmp8.SPEC, bare=Srel)
# `eps` metres of independent noise a cell (the f32 rounding of the dumped metres is about 6e-5 m at 1 000 m)
S2 = Srel + eps * (np.random.default_rng(1).random(Srel.shape) * 2 - 1)
h2 = cmp8.cb8.run_erosion(cmp8.Same(w, S2, rise), S2, cmp8.SPEC, bare=S2)
ground = (w.E > 10) & (Srel >= 0)
ground[0, :] = ground[-1, :] = ground[:, 0] = ground[:, -1] = False
d = np.abs(h1 - h2)[ground]
print(world, arm, "eps", eps, "Python against itself, p50/p99/max m:", [round(float(v), 3) for v in np.percentile(d, (50, 99, 100))])
