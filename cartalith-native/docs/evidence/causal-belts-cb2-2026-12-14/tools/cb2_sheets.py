"""CB-2's before/after sheets from the `mrb_belts` harness's frames (MRB_OUT; `<world>_s<seed>_<arm>_{x1,x4,x16}.png`).
Three columns: f1 (BR-3's belts, the app today), c0 before CB-2 (CB-0's relief stage, from the tree at `df7a8d8c`) and
c0 with CB-2 (the envelope in metres). Rows x1, x4, x16.

- `sheet_<km>km_s<seed>.jpg`, `sheet_planet_s<seed>.jpg`: one per framed world.
- `sheet_3200km_x1_all_seeds.jpg`: the three at x1 on the five 3 200 km seeds.

Usage: python -I cb2_sheets.py <before_frames_root> <after_frames_root> <out_dir> (each root holding fr3200, fr800,
frpl as the run script writes them)"""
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


def f(root, sub, w, s, a, v):
    return os.path.join(root, sub, f"{w}_s{s}_{a}_{v}.png")


def row(sub, world, seed, km, v):
    # f1 from the before root: the switch-off arm is bit-identical between the two trees (checked on every dump).
    return [(f(before, sub, world, seed, "f1", v), f"f1: {seed}, {km} {v}"),
            (f(before, sub, world, seed, "c0", v), f"c0 before CB-2: {seed}, {km} {v}"),
            (f(after, sub, world, seed, "c0", v), f"c0 with CB-2: {seed}, {km} {v}")]


os.makedirs(out, exist_ok=True)
for sub, world, km, seeds in (("fr3200", "region3200", "3200 km", (12345, 31337, 4242, 810621, 71077345)),
                              ("fr800", "region800", "800 km", (123456,)), ("frpl", "world40k", "planet", (12345, 4242))):
    for seed in seeds:
        name = f"sheet_{km.replace(' ', '')}_s{seed}.jpg" if km != "planet" else f"sheet_planet_s{seed}.jpg"
        sheet([row(sub, world, seed, km, v) for v in ("x1", "x4", "x16")], name)
sheet([row("fr3200", "region3200", s, "3200 km", "x1") for s in (12345, 31337, 4242, 810621, 71077345)], "sheet_3200km_x1_all_seeds.jpg")
