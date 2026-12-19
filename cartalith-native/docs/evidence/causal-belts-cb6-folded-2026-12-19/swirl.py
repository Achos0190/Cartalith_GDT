"""python swirl.py <stem>    # frames/swirl_<world>.jpg

Where 71077345's S-swirl (round 3's held-out sheet, `new+wide+lic`) comes from: the fold field with and without `lic`,
and the angle between the strike computed on `E` and on `lic`'s `E`. No bar is read here (the seed is held out).
Must never: be run on a design before it is frozen with a bar in mind."""
import os, sys
import numpy as np
from PIL import Image
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hk, folds, cb6f, frames
stem = sys.argv[1]
w = folds.stage3(stem)
g = hk.hov.flank.geometry(w, w.S3)
gh, gw = w.E.shape
S0, f0, _ = cb6f.build(w, g, "new+wide")
S1, f1, _ = cb6f.build(w, g, "new+wide+lic")
y, x = frames.busiest(f1, gh, gw)
win = (y, y + gh // 4, x, x + gw // 4)
v = cb6f.with_env(w, g, "lic")
t0 = folds.strike(w, g, 1)
t1 = folds.strike(v, g, 1)
d = np.degrees(np.arccos(np.clip(np.abs(t0[0] * t1[0] + t0[1] * t1[1]), 0, 1)))
on = np.zeros(w.E.shape, bool); on[g["cy"], g["cx"]] = True
sl = (slice(y, y + gh // 4), slice(x, x + gw // 4))
print("x4 at", y, x, "; strike turned by lic, degrees, belt cells in the window p50/p90/max:", np.percentile(d[sl][on[sl]], [50, 90, 100]).round(1))
a = frames.tile(frames.panel(np.where(w.S3 < 0, -50, np.maximum(S0, .5)), w.c, win), "new+wide")
b = frames.tile(frames.panel(np.where(w.S3 < 0, -50, np.maximum(S1, .5)), w.c, win), "new+wide+lic")
c = frames.tile(np.stack([np.clip(d[sl] * 255 / 60, 0, 255)] * 3, -1), "strike turned by lic, 0-60 deg")
im = Image.new("RGB", (a.width * 3 + 12, a.height), "white")
for i, t in enumerate((a, b, c)):
    im.paste(t, (i * (a.width + 6), 0))
im.save(f"{HERE}/frames/swirl_{stem.replace('_c0+nf', '')}.jpg", quality=80)
