"""Every hub frame of run A against run B: how many pixels differ, by how much, where. usage: fhcmp.py <A> <B>"""
import sys, pathlib, numpy as np
from PIL import Image
a, b = (pathlib.Path("C:/cw/s3v_scr/fh")/x/"shots" for x in sys.argv[1:3])
for f in sorted(a.glob("*.png")):
    x, y = (np.asarray(Image.open(q/f.name).convert("RGB")).astype(int) for q in (a, b))
    if x.shape != y.shape: print(f.name, "size", x.shape, y.shape); continue
    d = np.abs(x - y).max(2); ys, xs = np.nonzero(d)
    if len(xs): print(f"{f.stem[17:]}: {len(xs)} px, max {d.max()}, x {xs.min()}..{xs.max()} y {ys.min()}..{ys.max()}", [(int(i), int(j), tuple(map(int, x[j, i])), tuple(map(int, y[j, i]))) for i, j in zip(xs[:3], ys[:3])] if len(xs) < 9 else "")
