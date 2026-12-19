"""Where round 3's dashed seam comes from (31337 at 3 200 km, `new+wide+lic`; README section 4).

    python seam.py      # prints the numbers, writes frames/seam_region3200_s31337.png

Panels, top to bottom, 4x on a 160 x 80 cell window inside the x4 frame at (150, 820): the `new+wide+lic` surface; its
stage 3 alone (refilled on `lic`'s `E`); `lic`'s share field; `new+wide` (no `lic`); the stage-3 change `lic` made.
The numbers compare the crease cells (the top 1 % of `lic`'s share gradient in the window) with the window: the
strike's turn and anisotropy, `lic`'s amplitude ramp, `flank.geometry`'s `rel`, and the margin arc length `s`.
"""
import os
import sys

import numpy as np
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hk  # noqa: E402
import cb6f  # noqa: E402
import folds  # noqa: E402

stem = "region3200_s31337_c0+nf"
w = folds.stage3(stem)
g = hk.hov.flank.geometry(w, w.S3)
m = cb6f.lic_field(w, g, False)
v = cb6f.with_env(w, g, "lic")
S1, _, _ = cb6f.build(w, g, "new+wide+lic")
S0, _, _ = cb6f.build(w, g, "new+wide")
win = (slice(320, 400), slice(1000, 1160))


def sh(h, k=1.0):
    gy, gx = np.gradient(h)
    return np.clip(128 + (gx - gy) * k, 0, 255)


tiles = [sh(S1[win]), sh(v.S3[win]), np.clip(128 + m[win] * 400, 0, 255), sh(S0[win]), sh((v.S3 - w.S3)[win], 3)]
im = np.concatenate([np.stack([t] * 3, -1) for t in tiles], 0).astype(np.uint8)
os.makedirs(f"{HERE}/frames", exist_ok=True)
Image.fromarray(im).resize((im.shape[1] * 4, im.shape[0] * 4), Image.NEAREST).save(f"{HERE}/frames/seam_region3200_s31337.png")


def grid(vals):
    """A per-belt-cell array as a map (NaN off the belt)."""
    out = np.full(w.E.shape, np.nan)
    out[g["cy"], g["cx"]] = vals
    return out


def grad(a):
    return np.hypot(*np.gradient(np.nan_to_num(a, nan=0.0)))


cr = grad(m)[win] > np.percentile(grad(m)[win], 99)
tx, ty = folds.strike(w, g, 1)
turn = (grad(tx * tx - ty * ty) + grad(2 * tx * ty)) / 2
far = np.nan_to_num(np.abs(g["rel"]) / (0.5 * g["wfd"]), nan=1.0)
ramp = grid(cb6f.ENV_CREST + (cb6f.ENV_HALF - cb6f.ENV_CREST) * np.clip(far, 0, 1))
M = grid(g["m"].astype(float))
on0 = M[win] == 0
for name, f in (("strike turn per cell (double angle)", turn), ("lic's amplitude ramp, |grad| per cell", grad(ramp)),
                ("|grad rel|, km per cell", grad(grid(g["rel"]))), ("|grad s|, km of margin per cell", grad(grid(g["s"])))):
    a = f[win]
    print(f"{name}: crease p50 {np.nanmedian(a[cr & on0]):.3f}, window p50 {np.nanmedian(a[on0]):.3f}")
