"""Lays C-6b's frames out as the owner's sheets (OG-10). Before on the left, after on the right; rows are the zooms.

Reads c6b_crater_frames' crops and frames.tsv; writes one JPEG per world and crater, one per world's whole map, and with
the slider arms three columns. It draws labels and, at x1, the ring that marks the crater; it changes no other pixel.
Run: python -I sheets.py <frames dir> <out dir>"""
import csv
import sys
from collections import defaultdict
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

src, out = Path(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
font, small = ImageFont.truetype("arial.ttf", 18), ImageFont.truetype("arial.ttf", 15)
W, H = 480, 432
TITLE = {"old": "An old, wide crater on quiet ground", "young": "The youngest crater on the map", "lowland": "A crater in quiet lowland", "belt": "A crater in a mountain belt"}
ARMS = [["before", "after"], ["left", "middle", "right"]]
LABEL = {"left": "slider left: slowest wear", "middle": "slider middle: as measured", "right": "slider right: fastest wear"}


def age(myr):
    m = float(myr)
    return f"{m:.1f} million years old" if m >= 1 else f"{m * 1000:.0f} 000 years old"


rows = defaultdict(dict)
for r in csv.reader(open(src / "frames.tsv", encoding="utf-8"), delimiter="\t"):
    rows[(r[1], r[2])][(r[3], r[4])] = r
for (world, kind), cells in sorted(rows.items()):
    arms = next(a for a in ARMS if any((z, a[0]) in cells for z in ("x1", "x4")))
    region = kind == "region"
    zooms = ["x1"] if region else ["x1", "x4", "x16", "x64"]
    any_row = next(iter(cells.values()))
    w, h = Image.open(src / any_row[0]).size
    sheet = Image.new("RGB", (46 + (w + 8) * len(arms), 62 + (h + 8) * len(zooms)), "white")
    d = ImageDraw.Draw(sheet)
    text = "The whole map" if region else f"{TITLE[kind]}: {float(any_row[6]):.0f} km wide, {age(any_row[5])}, belt weight {any_row[7]}"
    d.text((46, 8), f"{text}  -  world {world}", fill="black", font=font)
    for k, arm in enumerate(arms):
        x = 46 + k * (w + 8)
        d.text((x, 36), LABEL.get(arm, arm), fill="black", font=small)
        for z, rung in enumerate(zooms):
            r = cells[(rung, arm)]
            im = Image.open(src / r[0]).convert("RGB")
            if rung == "x1" and not region:
                q = max(float(r[8]), 5) + 3
                ImageDraw.Draw(im).ellipse([w / 2 - q, h / 2 - q, w / 2 + q, h / 2 + q], outline=(255, 255, 0))
            sheet.paste(im, (x, 62 + z * (h + 8)))
            if k == 0:
                d.text((8, 68 + z * (h + 8)), rung, fill="black", font=font)
    name = f"{'slider_' if len(arms) == 3 else ''}{kind}_{world}.jpg"
    sheet.save(out / name, quality=88)
    print(name, sheet.size, "| detail (mean luma step)", " ".join(f"{rung}:" + "/".join(cells[(rung, a)][9] for a in arms) for rung in zooms) if not region else "")
