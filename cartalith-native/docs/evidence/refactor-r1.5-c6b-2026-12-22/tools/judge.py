"""Judges C-6b's frames by numbers: is the change where the crater is, and is any detail lost elsewhere?

Per frame pair: the share of pixels that changed by more than 3 of 255 inside the crater (1.3 radii) and outside, the largest change
inside, and the detail (mean luma step to the right neighbour) outside, before and after. Run: python -I judge.py <frames dir>"""
import csv, sys
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageStat
src = Path(sys.argv[1])
rows = {(r[1], r[2], r[3], r[4]): r for r in csv.reader(open(src / "frames.tsv", encoding="utf-8"), delimiter="\t")}
print("world crater rung | changed inside | changed outside | largest change inside | detail outside before -> after")
for (w, k, z, arm), r in sorted(rows.items()):
    if arm != "before" or (w, k, z, "after") not in rows:
        continue
    a, b = (Image.open(src / x[0]).convert("L") for x in (r, rows[(w, k, z, "after")]))
    W, H = a.size
    d = ImageChops.difference(a, b)
    step = lambda im: ImageChops.difference(im.crop((0, 0, W - 1, H)), im.crop((1, 0, W, H)))
    if k == "region":
        print(f"{w} {k} {z} | whole map: {sum(d.histogram()[4:]) / (W * H):.2%} changed | detail {ImageStat.Stat(step(a)).mean[0]:.3f} -> {ImageStat.Stat(step(b)).mean[0]:.3f}")
        continue
    q = 1.3 * float(r[8])
    cx = W / 2 - (float(r[8]) if z == "x64" and float(r[8]) / 29.7 > 7.0 else 0)
    m = Image.new("L", (W, H), 0)
    ImageDraw.Draw(m).ellipse([cx - q, H / 2 - q, cx + q, H / 2 + q], fill=255)
    o = ImageChops.invert(m)
    share = lambda mask: (lambda h: sum(h[4:]) / sum(h) if sum(h) else float("nan"))(d.histogram(mask))
    big = max([i for i, n in enumerate(d.histogram(m)) if n] or [0])
    oc = o.crop((0, 0, W - 1, H))
    out = lambda im: ImageStat.Stat(step(im), oc).mean[0] if sum(oc.histogram()[1:]) else float("nan")
    print(f"{w} {k} {z} | {share(m):.0%} | {share(o):.1%} | {big} | {out(a):.3f} -> {out(b):.3f}")
