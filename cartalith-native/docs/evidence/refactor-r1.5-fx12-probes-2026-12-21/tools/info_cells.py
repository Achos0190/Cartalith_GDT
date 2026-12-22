"""info_cells.py <probe/form> <dir> <dir> ... : over every pair of runs, the largest per-frame difference outside the clock/status text (see pairs.py), and the union's bounding box."""
import sys, pathlib, itertools, numpy as np
from PIL import Image
cell, dirs = sys.argv[1], [pathlib.Path(d) for d in sys.argv[2:]]
form = cell.split("/")[1]; worst = 0; bad = {}
for f in sorted(dirs[0].glob("*.png")):
    A = [np.asarray(Image.open(d / f.name).convert("RGB")).astype(np.int16) for d in dirs]
    u = np.zeros(A[0].shape[:2], bool); top = 0
    for a, b in itertools.combinations(A, 2):
        if a.shape != b.shape: bad[f.name] = "size"; continue
        m = np.abs(a - b).sum(2) > 0
        if form == "phone": m[:50] = False
        else: m[-27:] = False
        u |= m; top = max(top, int(m.sum()))
    if top:
        ys, xs = np.where(u); bad[f.name] = f"max {top} px, x {xs.min()}..{xs.max()} y {ys.min()}..{ys.max()}"
print(f"{cell}: {len(dirs)} runs, {len(bad)} of {len(list(dirs[0].glob('*.png')))} frames differ outside the clock/status text")
for k, v in bad.items(): print("   ", k, v)
