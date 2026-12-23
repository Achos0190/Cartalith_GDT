"""dlcmp.py: base against new, from dl2.gd's pictures and hash lines. Planets: where do the differing pixels lie (columns)? Regions: equal hashes?
Then in the new library: do the whole-map raster and the whole map from tiles agree in the outer columns as they do in the middle?"""
import re, sys, numpy as np
from PIL import Image
R = "C:/cw/lk2v/out/"
def hashes(lbl):
    d = {}
    for l in open(R + f"dl_{lbl}.log", errors="replace"):
        m = re.match(r"H\|(raster|tiles)\|(\w+)\|(\S+)\|(\w+)", l)
        if m: d[(m[1], m[2])] = (m[3], m[4])
    return d
hb, hn = hashes("base"), hashes("new")
print("pictures base", len(hb), "new", len(hn))
def load(lbl, kind, nm): return np.asarray(Image.open(R + f"dl_{lbl}/{nm}_{kind}.png").convert("RGB")).astype(int)
tot_rows = []
for (kind, nm) in sorted(hn):
    world, arm = nm.split("_", 1)
    same = hb.get((kind, nm)) == hn[(kind, nm)]
    if world.startswith("r"):
        tot_rows.append((nm, kind, "region", "IDENTICAL" if same else "DIFFERS"))
        continue
    a, b = load("base", kind, nm), load("new", kind, nm)
    d = (np.abs(a - b).max(axis=2) > 0)
    w = d.shape[1]
    cols = np.where(d.any(axis=0))[0]
    if len(cols) == 0:
        tot_rows.append((nm, kind, "planet", "no pixel moved")); continue
    left = cols[cols < w // 2]; right = cols[cols >= w // 2]
    inner = d[:, 24:w - 24].sum()
    tot_rows.append((nm, kind, "planet", f"{d.sum()} px moved ({100*d.mean():.3f} %); columns left 0..{left.max() if len(left) else '-'} right {right.min() if len(right) else '-'}..{w-1} of {w}; inside columns 24..{w-25}: {inner} px; max change {np.abs(a-b).max()}"))
for r in tot_rows: print(*r, sep=" | ")
print("\n== new library: raster against tiles (tiles averaged down to the raster's size), mean abs RGB difference per column band")
for (kind, nm) in sorted(hn):
    if kind != "raster": continue
    world, arm = nm.split("_", 1)
    if world.startswith("r"): continue
    ra = load("new", "raster", nm).astype(float); ti = load("new", "tiles", nm).astype(float)
    h, w = ra.shape[:2]
    th = ti.reshape(h, ti.shape[0] // h, w, ti.shape[1] // w, 3).mean(axis=(1, 3)) if ti.shape[0] % h == 0 and ti.shape[1] % w == 0 else None
    if th is None: print(nm, "sizes", ra.shape, ti.shape); continue
    col = np.abs(ra - th).mean(axis=(0, 2))
    mid = col[w // 4: 3 * w // 4].mean()
    print(f"{nm}: raster-vs-tiles mean |d| outer 4 left {col[:4].mean():.2f}, outer 4 right {col[-4:].mean():.2f}, middle {mid:.2f}")
    sb = {}
    for lbl in ("base", "new"):
        im = load(lbl, "raster", nm).astype(float)
        seam = np.abs(im[:, 0] - im[:, -1]).mean(); adj = np.abs(np.diff(im, axis=1)).mean(axis=(0, 2))
        sb[lbl] = (seam, np.median(adj))
    print(f"      seam col0 vs colW-1 |d|: base {sb['base'][0]:.2f} new {sb['new'][0]:.2f}; typical neighbour step {sb['new'][1]:.2f}")
