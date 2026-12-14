"""CB-0's before/after sheets from the `mrb_belts` harness's frames (MRB_OUT; `<world>_s<seed>_<arm>_{x1,x4,x16}.png`;
f1 = BR-3's belts, the app today, before; c0 = f1 with `tect.belt_causal`, CB-0's relief stage, after). The real Zagros
and Valley and Ridge at the same widths are the first two columns of BR-3's committed sheets
(`../mountain-belt-br3-2026-12-14/sheet_*.jpg`), which these were opened beside.

- `sheet_<km>km_s<seed>.jpg`: before | after, rows x1, x4, x16 (one per framed world: 3 200 km 12345, 4242, 71077345;
  800 km 123456; the planet 12345).
- `sheet_3200km_x1_all_seeds.jpg`: before | after at x1 on the five 3 200 km seeds (coasts, rivers, the land away from
  the belts; seeds 31337 and 810621 were not framed at x4 and x16).

Usage: python -I cb0_sheets.py <frames_dir> <out_dir>"""
import os, sys
from PIL import Image, ImageDraw

src, out = sys.argv[1:3]
W = 600


def tile(path, label):
    im = Image.open(path).convert("RGB")
    im = im.resize((W, int(W * im.height / im.width)))
    d = ImageDraw.Draw(im)
    d.rectangle([0, 0, 8 + 6 * len(label), 16], fill=(255, 255, 255))
    d.text((4, 2), label, fill=(0, 0, 0))
    return im


def sheet(rows, name):
    tiles = [[tile(p, l) for p, l in r] for r in rows]
    cols = max(len(r) for r in tiles)
    h = sum(max(t.height for t in r) + 6 for r in tiles)
    s = Image.new("RGB", (cols * (W + 6), h), (255, 255, 255))
    y = 0
    for r in tiles:
        for k, t in enumerate(r):
            s.paste(t, (k * (W + 6), y))
        y += max(t.height for t in r) + 6
    s.save(os.path.join(out, name), quality=88)
    print(name, s.size, flush=True)


f = lambda w, s, a, v: os.path.join(src, f"{w}_s{s}_{a}_{v}.png")
os.makedirs(out, exist_ok=True)
for world, km, seeds in (("region3200", "3200", (12345, 4242, 71077345)), ("region800", "800", (123456,)),
                         ("world40k", "planet", (12345,))):
    for seed in seeds:
        sheet([[(f(world, seed, "f1", v), f"before (f1): {seed}, {km} {v}"),
                (f(world, seed, "c0", v), f"after (c0, CB-0): {seed}, {km} {v}")] for v in ("x1", "x4", "x16")],
              f"sheet_{km}{'km' if km != 'planet' else ''}_s{seed}.jpg")
sheet([[(f("region3200", s, "f1", "x1"), f"before (f1): {s}, 3200 km"), (f("region3200", s, "c0", "x1"), f"after (c0): {s}, 3200 km")]
       for s in (12345, 31337, 4242, 810621, 71077345)], "sheet_3200km_x1_all_seeds.jpg")
