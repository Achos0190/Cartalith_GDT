"""The owner's before/after sheets of the river limit: one PNG a town, left before, right after.

usage: python shellf_sheets.py <before dir> <after dir> <out dir> <seed>
Each dir holds `dock_<seed>/` (`_shellc_dump_probe.tscn -- --boxes --ids ...`: `boxes.txt`, `thumb84_N.png`, `thumb336_N.png`) and
`viewer_<seed>/` (`_viewerframe_probe.tscn -- --quick 1 --shots ... --ids ...`: `viewer_<seed>_N.png`). Top: the dock's picture at its
real 84 px and enlarged; below: the City Viewer. Prints the share of water-coloured pixels, so a sheet can be judged unopened, and
exits 1 when an "after" picture shows less than 3 % water (a labelled judgement: a visible strip, not a line).
"""
import pathlib, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

DIRS, OUT, S = [pathlib.Path(p) for p in sys.argv[1:3]], pathlib.Path(sys.argv[3]), sys.argv[4]
OUT.mkdir(parents=True, exist_ok=True)
FONT = ImageFont.load_default(18)
W = 760


def water(im):
    """Share of pixels clearly bluer than red: ground, roofs and streets are all warmer than that."""
    a = np.asarray(im).astype(int)
    return 100 * float(((a[..., 2] - a[..., 0]) > 15).mean())


bad = 0
for r in (l.split("\t") for l in (DIRS[0] / f"dock_{S}/boxes.txt").read_text(encoding="utf8").split("\n")):
    k, sheet, shares = r[0], None, []
    for i, d in enumerate(DIRS):
        small, large = (Image.open(d / f"dock_{S}/thumb{n}_{k}.png").convert("RGB") for n in (84, 336))
        view = Image.open(d / f"viewer_{S}/viewer_{S}_{k}.png").convert("RGB")
        h = round(view.height * W / view.width)
        if sheet is None:
            sheet = Image.new("RGB", (2 * W + 30, 420 + h), (30, 30, 30))
            dr = ImageDraw.Draw(sheet)
            dr.text((10, 6), f"{r[1]} (no. {k}, seed {S}), {r[2]}", fill="white", font=FONT)
        x = 10 + i * (W + 10)
        dr.text((x, 32), ("BEFORE" if i == 0 else "AFTER") + ": dock picture (real size, and enlarged), City Viewer below", fill="white", font=FONT)
        sheet.paste(small, (x, 62))
        sheet.paste(large, (x + 100, 62))
        sheet.paste(view.resize((W, h), Image.LANCZOS), (x, 410))
        shares += [water(small), water(view)]
    sheet.save(OUT / f"seed{S}_{k}_{r[1].split()[0]}.png")
    bad += min(shares[2:]) < 3
    print("%-5s %-24s water: dock %4.1f -> %4.1f %%, viewer %4.1f -> %4.1f %%" % (k, r[1], shares[0], shares[2], shares[1], shares[3]))
sys.exit(1 if bad else 0)
