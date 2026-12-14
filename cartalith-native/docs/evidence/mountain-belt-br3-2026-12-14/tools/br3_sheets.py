"""BR-3's owner sheets from the `mrb_belts` harness's frames (MRB_OUT; `<world>_s<seed>_<arm>_{x1,x4,x16}.png`; k1 =
BR-2's belts, before; f1 = with the fold field, after) and `br3_real.py`'s real frames (the Zagros and the Valley and
Ridge, Terrain Tiles drawn by the study's renderer at the same scale; not committed).

- `sheet_3200km_s<seed>.jpg`: real Zagros | real Valley and Ridge | before | after, rows x1, x4, x16 (3 200, 800, 200 km).
- `sheet_1600km_s<seed>.jpg`: the same at 1 600 km (1 600, 400, 100 km), the Ruling KF windows that open.
- `sheet_800km_s123456.jpg`: the same at 800 km (800, 200, 50 km), the one 800 km window whose gate opens.
- `sheet_planet_s<seed>.jpg`: before | after at x1, x4, x16 (folds are sub-cell on the planet: the same bytes).
- `sheet_3200km_x1_all_seeds.jpg`: before | after at x1 on all five seeds (coasts, rivers, the land away from the belt).

Usage: python -I br3_sheets.py <real_dir> <runs_dir> <out_dir>   (runs_dir holds r3200/o, r1600/o, r800/o, planet/o)"""
import os, sys
from PIL import Image, ImageDraw

real, runs, out = sys.argv[1:4]
W = 400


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
    s.save(os.path.join(out, name), quality=85)
    print(name, s.size, flush=True)


f = lambda d, w, s, a, v: os.path.join(runs, d, "o", f"{w}_s{s}_{a}_{v}.png")
os.makedirs(out, exist_ok=True)
for d, world, km, widths, seeds in (("r3200", "region3200", 3200, (3200, 800, 200), (12345, 4242)),
                                     ("r1600", "region1600", 1600, (1600, 400, 100), (12345, 810621)),
                                     ("r800", "region800", 800, (800, 200, 50), (123456,))):
    for seed in seeds:
        sheet([[(os.path.join(real, f"real_zagros_{w}.png"), f"real Zagros {w} km"),
                (os.path.join(real, f"real_valley_ridge_{w}.png"), f"real Valley and Ridge {w} km"),
                (f(d, world, seed, "k1", v), f"before (BR-2): {seed}, {km} km {v}"),
                (f(d, world, seed, "f1", v), f"after (BR-3 folds): {seed}, {km} km {v}")]
               for v, w in zip(("x1", "x4", "x16"), widths)], f"sheet_{km}km_s{seed}.jpg")
for seed in (12345, 4242):
    sheet([[(f("planet", "world40k", seed, "k1", v), f"before: {seed}, planet {v}"),
            (f("planet", "world40k", seed, "f1", v), f"after: {seed}, planet {v}")] for v in ("x1", "x4", "x16")],
          f"sheet_planet_s{seed}.jpg")
sheet([[(f("r3200", "region3200", s, "k1", "x1"), f"before: {s}, 3200 km"),
        (f("r3200", "region3200", s, "f1", "x1"), f"after: {s}, 3200 km")] for s in (12345, 31337, 4242, 810621, 71077345)],
      "sheet_3200km_x1_all_seeds.jpg")
