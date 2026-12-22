"""Lays C-5's frames out as the owner's sheets (OG-2): one sheet per world and kind.

Rows are the zooms x1, x4, x16, x64. Columns: the young volcano before and after, then the old one before and after.
Reads `c5_age_frames`' crops and `frames.tsv` (volcano_appearance.rs), writes JPEG sheets. It draws labels and the ring that
marks the volcano at x1; it never changes a pixel of a frame otherwise.

Run: python -I sheets.py <frames dir> <out dir> [scale]
"""
import csv
import sys
from collections import defaultdict
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

src, out = Path(sys.argv[1]), Path(sys.argv[2])
scale = float(sys.argv[3]) if len(sys.argv) > 3 else 0.75
out.mkdir(parents=True, exist_ok=True)
W, H = 480, 432
w, h = round(W * scale), round(H * scale)
font = ImageFont.truetype("arial.ttf", 17)
small = ImageFont.truetype("arial.ttf", 14)
ZOOMS = ["x1", "x4", "x16", "x64"]
TITLE = {"cinder": "Scoria cone", "strato": "Stratovolcano", "caldera": "Stratovolcano with a caldera", "shield": "Shield volcano",
         "dome": "Lava dome", "maar": "Maar", "supervolcano": "Supervolcano", "seam": "At the map's left and right edge (planet)"}


def age(years):
    y = float(years)
    return f"{y / 1e6:.1f} million years" if y >= 1e6 else f"{round(y, -3 if y >= 1e4 else -1):,.0f} years"


rows = defaultdict(dict)
for r in csv.reader(open(src / "frames.tsv", encoding="utf-8"), delimiter="\t"):
    file, world, name, rung, on, years, r_km, r_px, grad = r
    kind, who = name.rsplit("_", 1)
    rows[(world, kind)][(who, rung, on == "true")] = (file, years, float(r_km), float(r_px), float(grad))

for (world, kind), cells in sorted(rows.items()):
    whos = sorted({k[0] for k in cells}, key=lambda s: {"young": 0, "old": 1}.get(s, 2))
    left, top, gap = 46, 74, 6
    sheet = Image.new("RGB", (left + (2 * w + gap + 14) * len(whos), top + (h + gap) * 4), "white")
    d = ImageDraw.Draw(sheet)
    d.text((left, 6), f"{TITLE[kind]}  -  world {world}", fill="black", font=font)
    for c, who in enumerate(whos):
        x0 = left + c * (2 * w + gap + 14)
        any_cell = cells[(who, "x4", True)]
        d.text((x0, 30), f"{who.capitalize()}: {age(any_cell[1])}, {2 * any_cell[2]:.0f} km wide", fill="black", font=font)
        for k, on in enumerate([False, True]):
            d.text((x0 + k * (w + gap), 53), "after" if on else "before", fill="black", font=small)
            for z, rung in enumerate(ZOOMS):
                cell = cells.get((who, rung, on))
                if cell is None:
                    continue
                im = Image.open(src / cell[0]).convert("RGB").resize((w, h), Image.LANCZOS)
                if rung == "x1":
                    q = max(cell[3] * scale, 5) + 3
                    ImageDraw.Draw(im).ellipse([w / 2 - q, h / 2 - q, w / 2 + q, h / 2 + q], outline=(255, 255, 0))
                sheet.paste(im, (x0 + k * (w + gap), top + z * (h + gap)))
    for z, rung in enumerate(ZOOMS):
        d.text((8, top + z * (h + gap) + 6), rung, fill="black", font=font)
    sheet.save(out / f"{kind}_{world}.jpg", quality=88)
    print(f"{kind}_{world}.jpg", sheet.size)
