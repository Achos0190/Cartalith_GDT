"""Best vertical shift of a row band between two frames (row-mean signature), to tell a moved layout from changed content."""
import sys, numpy as np
from PIL import Image
a = np.asarray(Image.open(sys.argv[1]).convert("L")).astype(float)
b = np.asarray(Image.open(sys.argv[2]).convert("L")).astype(float)
y0, y1, x0, x1 = [int(v) for v in sys.argv[3].split(",")]
best = []
for s in range(-60, 61):
    if y0 + s < 0 or y1 + s > b.shape[0]: continue
    d = np.abs(a[y0:y1, x0:x1] - b[y0+s:y1+s, x0:x1]).mean()
    best.append((round(d, 3), s))
best.sort()
print(sys.argv[1].split("/")[-1], "best shifts (mean abs diff, b offset):", best[:3], "at shift 0:", [x for x in best if x[1] == 0])
