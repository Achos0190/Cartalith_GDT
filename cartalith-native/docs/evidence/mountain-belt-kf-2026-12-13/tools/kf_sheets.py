"""Ruling KF's owner sheets from the `mrb_belts` harness's frames (MRB_OUT; `<world>_s<seed>_<arm>_{x1,x4,x16}.png`,
w1 = BR-2 off, k1 = BR-2 on through the KF gate) and `kf_real.py`'s real frames (Terrain Tiles, the same renderer at
the same scale; not committed).

- `sheet_3200km_s<seed>.jpg` and `sheet_planet_s<seed>.jpg`: real | before | after, rows x1, x4, x16.
- `sheet_3200km_x1_all_seeds.jpg`: before | after at x1 on all five seeds (the land away from the belt).
- `sheet_800km_flip_and_not.jpg`: 123456 (the gate opens) before | after at x1, x4, x16; 810621 (it stays shut) before
  | after (the same bytes) | forced on (calibration only: a temporary hook that opened the gate, never shipped).
- `sheet_1600km_flips.jpg`: two windows that flip, before | after; two that do not, before | forced on (calibration).

Usage: python -I kf_sheets.py <real_dir> <ev_dir> <cal_dir> <out_dir>"""
import os, sys
from PIL import Image, ImageDraw

real, ev, cal, out = sys.argv[1:5]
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


f = lambda d, w, s, a, v: os.path.join(d, "o", f"{w}_s{s}_{a}_{v}.png")
for seed in (12345, 4242):
    sheet([[(os.path.join(real, f"real_r3200_{v}.png"), f"real: Himalaya-Tibet, {v} of 3200 km"),
            (f(os.path.join(ev, "r3200"), "region3200", seed, "w1", v), f"before (stamps): {seed}, 3200 km {v}"),
            (f(os.path.join(ev, "r3200"), "region3200", seed, "k1", v), f"after (BR-2 on, KF): {seed}, 3200 km {v}")]
           for v in ("x1", "x4", "x16")], f"sheet_3200km_s{seed}.jpg")
    sheet([[(os.path.join(real, f"real_planet_{v}.png"), f"real: Earth, {v}"),
            (f(os.path.join(ev, "planet"), "world40k", seed, "w1", v), f"before: {seed}, planet {v}"),
            (f(os.path.join(ev, "planet"), "world40k", seed, "k1", v), f"after: {seed}, planet {v}")]
           for v in ("x1", "x4", "x16")], f"sheet_planet_s{seed}.jpg")
sheet([[(f(os.path.join(ev, "r3200"), "region3200", s, "w1", "x1"), f"before: {s}, 3200 km"),
        (f(os.path.join(ev, "r3200"), "region3200", s, "k1", "x1"), f"after: {s}, 3200 km")]
       for s in (12345, 31337, 4242, 810621, 71077345)], "sheet_3200km_x1_all_seeds.jpg")
r8, g8, f8 = os.path.join(ev, "r800"), os.path.join(cal, "g800"), os.path.join(cal, "f800")
sheet([[(f(r8, "region800", 123456, "w1", v), f"123456 before, 800 km {v}"),
        (f(r8, "region800", 123456, "k1", v), f"123456 after: gate OPEN (532 km, 0.30) {v}")] for v in ("x1", "x4", "x16")]
      + [[(f(r8, "region800", 810621, "w1", "x1"), "810621 before, 800 km x1"),
          (f(r8, "region800", 810621, "k1", "x1"), "810621 after: gate SHUT (368 km), same bytes"),
          (f(f8, "region800", 810621, "k1", "x1"), "810621 forced on (calibration, not shipped)")]],
      "sheet_800km_flip_and_not.jpg")
r16, g16, f16 = os.path.join(ev, "r1600"), os.path.join(cal, "g1600"), os.path.join(cal, "f1600")
sheet([[(f(r16, "region1600", 12345, "w1", "x1"), "12345 before, 1600 km"), (f(r16, "region1600", 12345, "k1", "x1"), "12345 after: OPEN (651 km, 0.25)")],
       [(f(r16, "region1600", 810621, "w1", "x1"), "810621 before, 1600 km"), (f(r16, "region1600", 810621, "k1", "x1"), "810621 after: OPEN (1094 km, 0.20)")],
       [(f(g16, "region1600", 1, "w1", "x1"), "1 before = after: SHUT (387 km)"), (f(f16, "region1600", 1, "k1", "x1"), "1 forced on (calibration, not shipped)")],
       [(f(g16, "region1600", 31337, "w1", "x1"), "31337 before = after: SHUT (0.44)"), (f(f16, "region1600", 31337, "k1", "x1"), "31337 forced on (calibration, not shipped)")]],
      "sheet_1600km_flips.jpg")
