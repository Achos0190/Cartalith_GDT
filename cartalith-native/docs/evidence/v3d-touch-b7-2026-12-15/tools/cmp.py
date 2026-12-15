"""Main vs fix relit frames: mean |diff| per channel, share of pixels moved > 8, and a side-by-side PNG (main left)."""
import sys, pathlib
from PIL import Image
import numpy as np
a_dir, b_dir, out = map(pathlib.Path, sys.argv[1:4])
out.mkdir(parents=True, exist_ok=True)
for f in sorted(a_dir.glob("c_*.png")):
    g = b_dir / f.name
    if not g.exists():
        continue
    A = np.asarray(Image.open(f).convert("RGB")).astype(int); B = np.asarray(Image.open(g).convert("RGB")).astype(int)
    if A.shape != B.shape:
        print(f.name, "size differs"); continue
    d = np.abs(A - B)
    print(f"{f.name}: mean |d| {d.mean():.3f}, max {d.max()}, px moved >8 {(d.max(axis=2) > 8).mean()*100:.2f} %")
    if "_az" in f.name:
        h, w, _ = A.shape
        Image.fromarray(np.concatenate([A, np.full((h, 8, 3), 255), B], axis=1).astype(np.uint8)).save(out / ("pair_" + f.name))
