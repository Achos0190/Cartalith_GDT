"""The owner's three before/after sheets, and the numbers they are judged by. python -I sheets.py <frames root> <out dir>
<frames root> holds desktop_before/ and desktop_after/ (legs A and P) and desktop_mbefore/ and desktop_mafter/ (leg M)."""
import sys, pathlib
import numpy as np
from PIL import Image, ImageDraw, ImageFont
F, O = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
FT = lambda s: ImageFont.truetype("C:/Windows/Fonts/segoeui.ttf", s)
# Atlas biome index -> a colour to look at (labelled judgement; the file itself is an index image). 0 ocean, 13 lake.
COL = {0: (30, 70, 120), 1: (235, 240, 245), 2: (170, 180, 165), 3: (60, 95, 70), 4: (80, 120, 80), 5: (90, 145, 75), 6: (50, 125, 85), 7: (200, 200, 110),
       8: (165, 190, 90), 9: (190, 170, 90), 10: (225, 200, 140), 11: (110, 160, 60), 12: (30, 110, 50), 13: (60, 140, 220)}
def sheet(name, title, note, panels):
    w = max(p[1].width for p in panels); h = panels[0][1].height
    im = Image.new("RGB", (w * len(panels) + 20 * (len(panels) + 1), h + 150), (250, 250, 250)); d = ImageDraw.Draw(im)
    d.text((20, 12), title, font=FT(26), fill=(20, 20, 20)); d.text((20, h + 112), note, font=FT(17), fill=(60, 60, 60))
    for k, (lab, p) in enumerate(panels):
        x = 20 + k * (w + 20); d.text((x, 62), lab, font=FT(22), fill=(150, 30, 30) if k == 0 else (20, 110, 40)); im.paste(p, (x, 100))
    im.save(O / name); print(name, im.size)
up = lambda a, k: Image.fromarray(a).resize((a.shape[1] * k, a.shape[0] * k), Image.NEAREST)
rgb = lambda p: np.array(Image.open(p).convert("RGB"))

# L-05: the biome channel round the stamped lake; its cell comes from the probe's own A0 line.
c = [int(v) for v in sys.argv[3].split(",")]
box = (slice(c[1] - 32, c[1] + 32), slice(c[0] - 32, c[0] + 32))
idx = [rgb(F / f"desktop_{t}/atlas_export/atlas/classes.png")[..., 0] for t in ("before", "after")]
print("L-05 lake cells in the whole atlas", [(i == 13).sum() for i in idx], "cells that differ", (idx[0] != idx[1]).sum(), "of them now lake", ((idx[0] != idx[1]) & (idx[1] == 13)).sum())
for f in sorted((F / "desktop_before/atlas_export/atlas").glob("*.png")):
    a, b = rgb(f), rgb(F / "desktop_after/atlas_export/atlas" / f.name); print("   ", f.name, "changed cells per channel", (a != b).sum(axis=(0, 1)).tolist())
col = [np.array([[COL[int(v)] for v in r] for r in i[box]], np.uint8) for i in idx]
sheet("1_atlas_forced_lake.png", "1. Atlas export: a lake you painted and counted as water", "The biome picture of the exported atlas, 64 x 64 cells round the lake. Blue is lake.",
      [("Before: land", up(col[0], 9)), ("After: lake", up(col[1], 9))])
# L-06
p = [rgb(F / f"desktop_{t}/P_paint.png") for t in ("before", "after")]
print("L-06 pixels that differ", (p[0] != p[1]).any(-1).sum())
sheet("2_paint_on_forced_lake.png", "2. Paint, after opening a project without a civilisation layer", "One round dab of land-only biome paint over a painted lake, 64 x 64 cells.",
      [("Before: paint covers the lake", up(p[0], 9)), ("After: the lake stays clear", up(p[1], 9))])
# L-07: the window round the largest cluster of moved pixels, over the maar worlds given.
best = None
for q in sorted((F / "desktop_mbefore").glob("maar_*.png")):
    a, b = rgb(q).astype(int), rgb(F / "desktop_mafter" / q.name).astype(int); d = np.abs(a - b).sum(-1); ys, xs = np.nonzero(d)
    print("L-07", q.name, d.shape, "moved pixels", len(xs), "largest move", d.max())
    if not len(xs): continue
    k = 24; near = [((np.abs(xs - x) < k) & (np.abs(ys - y) < k)).sum() for x, y in zip(xs, ys)]; m = int(np.argmax(near)); s = near[m]
    if best is None or s > best[0]:
        sel = (np.abs(xs - xs[m]) < k) & (np.abs(ys - ys[m]) < k); best = (s, q.name, int(xs[sel].mean()), int(ys[sel].mean()), a, b, d)
if best:
    s, n, x, y, a, b, d = best; h, w = d.shape; x, y = min(max(x, 32), w - 32), min(max(y, 32), h - 32); bx = (slice(y - 32, y + 32), slice(x - 32, x + 32))
    print("L-07 shown:", n, "at", (x, y), "moved pixels in window", (d[bx] > 0).sum(), "mean move of those", round(d[bx][d[bx] > 0].mean(), 1), "of 765")
    g = np.where(d[bx][..., None] > 0, np.array([200, 30, 30]), np.array([235, 235, 235])).astype(np.uint8)
    sheet("3_maar_lake_biome_band.png", "3. The blended edge round a small volcano lake (Biome blend at full)", "The whole map's own picture, 64 x 64 cells. Third panel: the cells that changed, in red. Biome blend is off by default.",
          [("Before", up(a[bx].astype(np.uint8), 9)), ("After", up(b[bx].astype(np.uint8), 9)), ("What changed", up(g, 9))])
