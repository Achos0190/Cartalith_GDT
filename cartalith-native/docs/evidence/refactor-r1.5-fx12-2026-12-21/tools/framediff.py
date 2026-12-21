"""Pairwise frame diffs for one probe cell across runs: changed-pixel count, bbox, row bands. No image is opened by a human."""
import sys, pathlib, numpy as np
from PIL import Image
def load(p):
    return np.asarray(Image.open(p).convert("RGB")).astype(np.int16)
def bands(mask, gap=3):
    rows = np.where(mask.any(1))[0]
    out = []
    for r in rows:
        if out and r - out[-1][1] <= gap: out[-1][1] = r
        else: out.append([r, r])
    res = []
    for a, b in out:
        cols = np.where(mask[a:b+1].any(0))[0]
        res.append((a, b, int(cols.min()), int(cols.max()), int(mask[a:b+1].sum())))
    return res
dirs = [pathlib.Path(d) for d in sys.argv[1:]]
ref = dirs[0]
for f in sorted(ref.glob("*.png")):
    if f.stat().st_size < 100: continue
    a = load(f)
    for d in dirs[1:]:
        g = d / f.name
        if not g.exists():
            print(f"{f.name} vs {d.name}: missing"); continue
        b = load(g)
        if a.shape != b.shape:
            print(f"{f.name} vs {d.name}: shape {a.shape} vs {b.shape}"); continue
        m = (np.abs(a - b).sum(2) > 0)
        n = int(m.sum())
        bs = bands(m)
        big = sorted(bs, key=lambda x: -x[4])[:6]
        print(f"{f.name} vs {d.parent.name}/{d.name}: {n} px ({100*n/m.size:.2f}%) bands(y0,y1,x0,x1,n) top={big}")
