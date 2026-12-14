"""LB-4's rendered sheets from the `mrb_belts` harness's frames (MRB_OUT; `<world>_s<seed>_k1_{x1,x4,x16}.png`, BR-2 on
through Ruling KF's gate): "before" is the KF build (`b1d3a714`: BR-2 on, GF-1's rock band), "after" is LB-4. The
real frames are `../mountain-belt-kf-2026-12-13/tools/kf_real.py`'s (Terrain Tiles through the same renderer at the
same scale; not committed). The renderer tints rock by the exposed lithology (`litho_strength` 0.62 in the app), so
LB-4's change shows as colour on the belts' flanks and as the few valleys whose course the rock moved.

- `sheet_lb4_3200km_s<seed>.jpg` and `sheet_lb4_planet_s12345.jpg`: real | before | after, rows x1, x4, x16.
- `sheet_lb4_800_1600km.jpg`: before | after at x1 and x4 on the windows whose gate opens (800 km 123456; 1 600 km
  12345 and 810621).

Usage: python -I lb4_sheets.py <real_dir> <before_dir> <after_dir> <out_dir>"""
import os, sys
from PIL import Image, ImageDraw

real, bef, aft, out = sys.argv[1:5]
W = 420


def tile(path, label):
    im = Image.open(path).convert("RGB")
    im = im.resize((W, int(W * im.height / im.width)))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 8 + 6 * len(label), 16], fill=(255, 255, 255))
    d.text((4, 2), label, fill=(0, 0, 0))
    return im


def sheet(rows, name):
    """`rows`: lists of (path, label); every row is laid left to right, rows top to bottom."""
    tiles = [[tile(p, l) for p, l in r] for r in rows]
    cols = max(len(r) for r in tiles)
    h = sum(max(t.height for t in r) + 6 for r in tiles)
    s = Image.new("RGB", (cols * (W + 6), h), (255, 255, 255))
    y = 0
    for r in tiles:
        for k, t in enumerate(r):
            s.paste(t, (k * (W + 6), y))
        y += max(t.height for t in r) + 6
    s.save(os.path.join(out, name), quality=85)
    print(name, s.size)


f = lambda d, w, s, v: os.path.join(d, "o", f"{w}_s{s}_k1_{v}.png")
for seed in (12345, 4242, 31337):
    sheet([[(os.path.join(real, f"real_r3200_{v}.png"), f"real: Himalaya-Tibet, {v} of 3200 km"),
            (f(bef, "region3200", seed, v), f"before (GF-1's band): {seed}, 3200 km {v}"),
            (f(aft, "region3200", seed, v), f"after (LB-4): {seed}, 3200 km {v}")]
           for v in ("x1", "x4", "x16")], f"sheet_lb4_3200km_s{seed}.jpg")
for seed in (12345, 4242):
    sheet([[(os.path.join(real, f"real_planet_{v}.png"), f"real: Earth, {v}"),
            (f(bef, "world40k", seed, v), f"before: {seed}, planet {v}"),
            (f(aft, "world40k", seed, v), f"after (LB-4): {seed}, planet {v}")]
           for v in ("x1", "x4", "x16")], f"sheet_lb4_planet_s{seed}.jpg")
sheet([[(f(bef, w, s, v), f"before: {s}, {km} km {v}"), (f(aft, w, s, v), f"after (LB-4): {s}, {km} km {v}")]
       for w, s, km in (("region800", 123456, 800), ("region1600", 12345, 1600), ("region1600", 810621, 1600))
       for v in ("x1", "x4")], "sheet_lb4_800_1600km.jpg")
