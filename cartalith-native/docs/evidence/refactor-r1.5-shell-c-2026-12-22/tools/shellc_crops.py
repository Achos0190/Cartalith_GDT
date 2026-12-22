"""Before/after sheets of the dock's town thumbnail (S-04, OG-10) from two `_shellc_dump_probe.tscn --boxes --ids` runs.

usage: python shellc_crops.py <before frames dir> <after frames dir> <out dir> <prefix>
Writes one PNG a town: left before, right after; the 84 px picture the dock shows, then the same drawing at 336 px. Prints per
town the share of water-coloured pixels before and after, so the pictures can be judged without opening them.
"""
import pathlib, sys
import numpy as np
from PIL import Image, ImageDraw

A, B, O, P = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3]), sys.argv[4]
O.mkdir(parents=True, exist_ok=True)
rows = lambda d: {l.split("\t")[0]: l.split("\t") for l in (d / "boxes.txt").read_text(encoding="utf8").split("\n")}


def water(im):
    """Share of pixels clearly bluer than red: the plan's ground, roofs and streets are all warmer than that."""
    a = np.asarray(im.convert("RGB")).astype(int)
    return float(((a[..., 2] - a[..., 0]) > 15).mean())


ra, rb = rows(A), rows(B)
for k, r in ra.items():
    im = [[Image.open(d / f"thumb{s}_{k}.png").convert("RGB") for s in (84, 336)] for d in (A, B)]
    side = lambda x: max(float(x[7]), float(x[8]))
    sheet = Image.new("RGB", (2 * 440, 360), (30, 30, 30))
    dr = ImageDraw.Draw(sheet)
    for i, name in enumerate(("before", "after")):
        dr.text((i * 440 + 6, 5), "%s  #%s %s, %s, site %s, frame %.0f m" % (name, k, r[1], r[2], r[3], side((ra, rb)[i][k])), fill=(230, 230, 230))
        sheet.paste(im[i][0], (i * 440 + 4, 20))
        sheet.paste(im[i][1], (i * 440 + 96, 20))
    out = O / ("%s_%s_%s_%s.png" % (P, k, r[2], r[3]))
    sheet.save(out)
    same = all(im[0][j].tobytes() == im[1][j].tobytes() for j in (0, 1))
    print("%-5s %-24s %-8s %-13s frame %5.0f -> %5.0f m  water84 %4.1f %% -> %4.1f %%  %s  %s" % (k, r[1], r[2], r[3], side(ra[k]), side(rb[k]),
        100 * water(im[0][0]), 100 * water(im[1][0]), "pixels equal" if same else "changed", out.name))
