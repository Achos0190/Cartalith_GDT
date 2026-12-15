"""Crop main and fix frames around the densest changed block, x3 nearest, side by side (main left), plus diff mask."""
import sys, pathlib
from PIL import Image
import numpy as np
a, b, out = sys.argv[1:4]
A = np.asarray(Image.open(a).convert("RGB")).astype(int); B = np.asarray(Image.open(b).convert("RGB")).astype(int)
d = np.abs(A - B).max(axis=2) > 8
h, w = d.shape; s = 120
best = (0, 0, 0)
for y in range(0, h - s, 20):
    for x in range(0, w - s, 20):
        n = d[y:y+s, x:x+s].sum()
        if n > best[0]: best = (n, y, x)
n, y, x = best
ca = Image.fromarray(A[y:y+s, x:x+s].astype(np.uint8)).resize((s*3, s*3), Image.NEAREST)
cb = Image.fromarray(B[y:y+s, x:x+s].astype(np.uint8)).resize((s*3, s*3), Image.NEAREST)
cd = Image.fromarray((d[y:y+s, x:x+s]*255).astype(np.uint8)).convert("RGB").resize((s*3, s*3), Image.NEAREST)
o = Image.new("RGB", (s*9 + 16, s*3), (255, 255, 255)); o.paste(ca, (0, 0)); o.paste(cb, (s*3 + 8, 0)); o.paste(cd, (s*6 + 16, 0)); o.save(out)
print(out, "block at", (x, y), "changed px", n)
