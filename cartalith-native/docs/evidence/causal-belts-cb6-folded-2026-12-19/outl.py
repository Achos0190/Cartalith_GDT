"""One flank of one saved surface, drawn with the outlets a reader counts: the flank's ground (yellow), its transverse
catchments (colours), every outlet of the flank (red ring) and the transverse ones (magenta), the divide (white), rivers
over 200 km2 (blue), ground in the folded zones (green tint).

    python outl.py <stem> <arm> <flank> <y0,y1,x0,x1> [old]    # writes frames/outlets_<world>_<arm>_<flank>[_old].png

`old` draws round 3's reader (`flank.geometry`, every outlet); otherwise the fixed one (`hk.geometry`, outlets at the
front only, `hk.AT_FRONT`).
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hk  # noqa: E402
import folds  # noqa: E402
import read  # noqa: E402
from fast import p2, sd  # noqa: E402


def main(stem, arm, fk, box, old=None):
    w = folds.stage3(stem)
    g = hk.flank.geometry(w, w.S3) if old else hk.geometry(w, w.S3)
    S = np.load(f"{sd.OUT}/f6_{stem}_{arm}.npz")["S"].astype(float)
    gw = S.shape[1]
    belt = (w.E > hk.flank.p1.E_TOE_M) & (w.S3 >= 0)
    rec, acc = p2.d8(S, S < 0, w.wrap, w.c ** 2)
    out_cell, ex = hk.hov.exits(belt, rec)
    at = np.full(S.size, -1)
    at[g["cy"] * gw + g["cx"]] = np.arange(len(g["cy"]))
    on = (ex >= 0) & (at >= 0)
    reach_rel = ndi.minimum(np.abs(g["rel"][at[on]]), ex[on], out_cell)
    jo = at[out_cell]
    k, sg = int(fk[:-1]), (1 if fk[-1] == "+" else -1)
    ok = jo >= 0
    ok[ok] = (g["m"][jo[ok]] == k) & (sg * g["rel"][jo[ok]] > 0) & ~np.isnan(g["wfd"][jo[ok]])
    if not old:
        ok[ok] &= np.abs(g["rel"][jo[ok]]) >= hk.AT_FRONT * g["wfd"][jo[ok]]
    tr = ok.copy()
    tr[ok] = reach_rel[ok] <= hk.hov.REACH * g["wfd"][jo[ok]]
    gy, gx = np.gradient(np.maximum(S, 0))
    img = np.stack([np.clip(128 + (gx - gy) * 0.5, 0, 255)] * 3, -1)
    img[S < 0] = (40, 60, 110)
    fz = np.isin(w.zone, read.BUILT) & belt
    img[fz] = 0.8 * img[fz] + 0.2 * np.array((0, 255, 0))
    cells = np.flatnonzero((g["m"] == k) & (sg * g["rel"] > 0) & ~np.isnan(g["wfd"]))
    fl = np.zeros(S.size, bool)
    fl[g["cy"][cells] * gw + g["cx"][cells]] = True
    flat = img.reshape(-1, 3)
    flat[fl] = 0.75 * flat[fl] + 0.25 * np.array((255, 255, 0))
    idx, e = np.flatnonzero(on), ex[on]
    cols = np.random.default_rng(1).integers(60, 255, (max(tr.sum(), 1), 3))
    for n, c in enumerate(out_cell[tr]):
        flat[idx[e == c]] = 0.5 * flat[idx[e == c]] + 0.5 * cols[n]
    flat[acc.ravel() > 200] = (20, 40, 200)
    dv = np.abs(g["rel"]) < w.c
    img[g["cy"][dv], g["cx"][dv]] = (255, 255, 255)
    im = Image.fromarray(img.astype(np.uint8))
    d = ImageDraw.Draw(im)
    for c in out_cell[ok]:
        y, x = divmod(int(c), gw)
        d.ellipse((x - 2, y - 2, x + 2, y + 2), outline=(255, 0, 0))
    for c in out_cell[tr]:
        y, x = divmod(int(c), gw)
        d.ellipse((x - 4, y - 4, x + 4, y + 4), fill=(255, 0, 255))
    y0, y1, x0, x1 = (int(v) for v in box.split(","))
    im = im.crop((x0, y0, x1, y1))
    d = ImageDraw.Draw(im)
    label = f"{stem.replace('_c0+nf', '')} {arm} flank {fk}, {'round 3' if old else 'fixed'} reader: {tr.sum()} transverse outlets of {ok.sum()}"
    d.rectangle((0, 0, 7 * len(label) + 8, 16), fill=(0, 0, 0))
    d.text((4, 2), label, fill=(255, 255, 255))
    im.save(f"{HERE}/frames/outlets_{stem.replace('_c0+nf', '')}_{arm}_{fk}{'_old' if old else ''}.png")


if __name__ == "__main__":
    main(*sys.argv[1:])
