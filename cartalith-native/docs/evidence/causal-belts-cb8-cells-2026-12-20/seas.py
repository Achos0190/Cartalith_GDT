"""One flank drawn with the seas its outlets drain to (for the owner: 3 200 km 12345 `2+`, which reads over 1.86 on every
erosion and `pre` tried, with 10-12 of its 15-17 transverse outlets on seas enclosed by land).

    python seas.py <name> <stem> <flank> <saved>...    # frames/<name>.png, one panel a saved surface, side by side

Each panel, on the flank's box (its own ground plus `PAD_KM`): relief shaded; open sea (a sea body of stage 3 that
touches the map's edge) dark blue; **enclosed sea** (one that does not) teal, outlined; the flank's own ground tinted
yellow; its transverse catchments (`hk.world_flanks`' selection: outlets at the front whose catchment reaches within
`REACH` of the divide) in colours; each transverse outlet ringed by where its water ends: white on magenta for the open
sea, black on orange for an enclosed sea, grey for none; other outlets at the front red rings; the divide white; rivers
over 200 km2 blue. The title gives the counts and CB-R2's reading. `fronts.py`'s classification, drawn; reads only.
"""
import os
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "causal-belts-cb8-erosion-2026-12-20"))
import cb8  # noqa: E402

hk = cb8.hk
from fast import p2, sd  # noqa: E402

PAD_KM = 40.0   # the box: the flank's ground plus this on every side (judgement: shows the shore beyond its front)
SCALE = 2       # pixels per cell


def panel(w, g, stem, saved, fk):
    """One surface's picture of flank `fk`, cropped to its box, and its counts."""
    h = np.load(f"{sd.OUT}/f6_{stem}_{saved}.npz")["S"].astype(float)
    gh, gw = h.shape
    sea = w.S3 < 0
    lab, _ = ndi.label(sea, structure=np.ones((3, 3)))
    edge = np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))
    open_sea = np.isin(lab, edge[edge > 0])
    enclosed = sea & ~open_sea
    belt = (w.E > cb8.E_TOE_M) & (w.S3 >= 0)
    rec, acc = p2.d8(h, h < 0, w.wrap, w.c ** 2)
    out_cell, ex = hk.hov.exits(belt, rec)
    at = np.full(h.size, -1)
    at[g["cy"] * gw + g["cx"]] = np.arange(len(g["cy"]))
    on = (ex >= 0) & (at >= 0)
    reach_rel = ndi.minimum(np.abs(g["rel"][at[on]]), ex[on], out_cell)
    jo = at[out_cell]
    k, sg = int(fk[:-1]), (1 if fk[-1] == "+" else -1)
    ok = jo >= 0
    ok[ok] = (g["m"][jo[ok]] == k) & (sg * g["rel"][jo[ok]] > 0) & ~np.isnan(g["wfd"][jo[ok]])
    ok[ok] &= np.abs(g["rel"][jo[ok]]) >= hk.AT_FRONT * g["wfd"][jo[ok]]
    tr = ok.copy()
    tr[ok] = reach_rel[ok] <= hk.hov.REACH * g["wfd"][jo[ok]]
    ends = []
    for c in out_cell[tr]:
        i, steps = int(c), 0
        while not sea.ravel()[i] and rec[i] >= 0 and steps < gh * gw:
            i, steps = int(rec[i]), steps + 1
        ends.append("open" if sea.ravel()[i] and open_sea.ravel()[i] else "enclosed" if sea.ravel()[i] else "none")
    gy, gx = np.gradient(np.maximum(h, 0))
    img = np.stack([np.clip(128 + (gx - gy) * 0.5, 0, 255)] * 3, -1)
    img[open_sea] = (30, 45, 100)
    img[enclosed] = (40, 150, 150)
    rim = enclosed & ~ndi.binary_erosion(enclosed)
    img[rim] = (180, 255, 255)
    cells = np.flatnonzero((g["m"] == k) & (sg * g["rel"] > 0) & ~np.isnan(g["wfd"]))
    flat = img.reshape(-1, 3)
    fl = np.zeros(h.size, bool)
    fl[g["cy"][cells] * gw + g["cx"][cells]] = True
    flat[fl] = 0.75 * flat[fl] + 0.25 * np.array((255, 255, 0))
    idx, e = np.flatnonzero(on), ex[on]
    cols = np.random.default_rng(1).integers(60, 255, (max(tr.sum(), 1), 3))
    for n, c in enumerate(out_cell[tr]):
        flat[idx[e == c]] = 0.5 * flat[idx[e == c]] + 0.5 * cols[n]
    flat[(acc.ravel() > 200) & ~sea.ravel()] = (20, 40, 200)
    dv = np.abs(g["rel"]) < w.c
    img[g["cy"][dv], g["cx"][dv]] = (255, 255, 255)
    pad = int(PAD_KM / w.c)
    y0, y1 = max(g["cy"][cells].min() - pad, 0), min(g["cy"][cells].max() + pad, gh)
    x0, x1 = max(g["cx"][cells].min() - pad, 0), min(g["cx"][cells].max() + pad, gw)
    im = Image.fromarray(img[y0:y1, x0:x1].astype(np.uint8)).resize(((x1 - x0) * SCALE, (y1 - y0) * SCALE), Image.NEAREST)
    d = ImageDraw.Draw(im)
    for c in out_cell[ok & ~tr]:
        y, x = divmod(int(c), gw)
        d.ellipse(((x - x0) * SCALE - 3, (y - y0) * SCALE - 3, (x - x0) * SCALE + 3, (y - y0) * SCALE + 3), outline=(255, 0, 0))
    for c, end in zip(out_cell[tr], ends):
        y, x = divmod(int(c), gw)
        fill, ring = {"open": ((255, 0, 255), (255, 255, 255)), "enclosed": ((255, 140, 0), (0, 0, 0)), "none": ((150, 150, 150), (0, 0, 0))}[end]
        d.ellipse(((x - x0) * SCALE - 6, (y - y0) * SCALE - 6, (x - x0) * SCALE + 6, (y - y0) * SCALE + 6), fill=fill, outline=ring, width=2)
    r = hk.world_flanks(w, g, h).get(fk)
    lines = [f"{stem.replace('_c0+nf', '')} {fk}: {saved.replace('new+wide+wob=15+stiff=40', 'folds')}"[:110],
             f"transverse outlets {len(ends)}: open sea {ends.count('open')} (magenta), enclosed sea {ends.count('enclosed')} (orange), "
             f"none {ends.count('none')}; CB-R2 {r[1] if r else None} on {r[0] if r else 0} kept",
             "teal outlined: sea enclosed by land; dark blue: open sea; yellow: the flank; white: divide; red rings: other front outlets"]
    d.rectangle((0, 0, 7 * max(len(t) for t in lines) + 8, 44), fill=(0, 0, 0))
    for i, t in enumerate(lines):
        d.text((4, 2 + 14 * i), t, fill=(255, 255, 255))
    return im


def main(name, stem, fk, *saved):
    w = cb8.folds.stage3(stem)
    g = hk.geometry(w, w.S3)
    ims = [panel(w, g, stem, s, fk) for s in saved]
    W = sum(i.width + 8 for i in ims)
    out = Image.new("RGB", (W, max(i.height for i in ims)), "white")
    x = 0
    for i in ims:
        out.paste(i, (x, 0))
        x += i.width + 8
    os.makedirs(f"{HERE}/frames", exist_ok=True)
    out.save(f"{HERE}/frames/{name}.png", optimize=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
