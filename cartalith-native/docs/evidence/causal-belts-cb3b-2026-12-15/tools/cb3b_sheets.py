"""CB-3b's before/after sheets from the `mrb_belts` harness's frames (MRB_OUT; `<world>_s<seed>_<arm>_{x1,x4,x16}.png`).
Three columns: f1 (BR-3's belts, the app today), CB-3 (the switch on at `99a25cd1`) and CB-3b (the switch on with the
ground read at the stamped field's scale, Ruling KP (b)). Rows x1, x4, x16. CB-3's `cb3_sheets.py`, re-labelled.

- `sheet_<km>km_s<seed>.jpg`, `sheet_planet_s<seed>.jpg`: one per framed world.
- `sheet_3200km_x1_all_seeds.jpg`: the three at x1 on the five 3 200 km seeds.

Usage: python -I cb3b_sheets.py <before_frames_dir> <after_frames_dir> <out_dir>  (f1 and CB-3 from the before dir;
the switch-off arm is bit-identical between the two trees)."""
import os, sys
from PIL import Image, ImageDraw

before, after, out = sys.argv[1:4]
W = 520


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


def f(root, w, s, a, v):
    return os.path.join(root, f"{w}_s{s}_{a}_{v}.png")


def row(world, seed, km, v):
    return [(f(before, world, seed, "f1", v), f"f1: {seed}, {km} {v}"),
            (f(before, world, seed, "c0", v), f"CB-3: {seed}, {km} {v}"),
            (f(after, world, seed, "c0", v), f"CB-3b: {seed}, {km} {v}")]


os.makedirs(out, exist_ok=True)
for world, km, seeds in (("region3200", "3200 km", (12345, 31337, 4242, 810621, 71077345)),
                         ("region800", "800 km", (123456,)), ("world40k", "planet", (12345, 4242))):
    for seed in seeds:
        name = f"sheet_{km.replace(' ', '')}_s{seed}.jpg" if km != "planet" else f"sheet_planet_s{seed}.jpg"
        sheet([row(world, seed, km, v) for v in ("x1", "x4", "x16")], name)
sheet([row("region3200", s, "3200 km", "x1") for s in (12345, 31337, 4242, 810621, 71077345)], "sheet_3200km_x1_all_seeds.jpg")
