"""The owner's variant sheets (Ruling LC item 29): one place per sheet, five columns (today, approved, A, B, C), rows x1, x4, x16.

Reads the frames of `C6_VARIANTS=1 c6b_crater_frames`; adds labels and, at x1, the ring that marks the crater. No other pixel changes.
Run: python -I variant_sheets.py <frames dir> <out dir>"""
import csv, sys
from collections import defaultdict
from pathlib import Path
from PIL import Image, ImageChops, ImageDraw, ImageFont, ImageStat

src, out = Path(sys.argv[1]), Path(sys.argv[2])
out.mkdir(parents=True, exist_ok=True)
F = lambda s, b="": ImageFont.truetype(f"arial{b}.ttf", s)
ARMS = [("today", "TODAY"), ("approved", "APPROVED RULE"), ("A", "A: softest"), ("B", "B: rims last longer"), ("C", "C: slow quiet ground, lasting rims")]
SHEETS = [
    ("1_old_large", "4242_earth_planet", "old", "Old and very wide, quiet ground", "Look at the lake in the x16 row: only A keeps the bowl deep enough to hold it, as today."),
    ("2_old", "12345_earth_3200", "old", "Old, quiet ground", "Look at the x16 row: a faint hollow in A, almost nothing in the others."),
    ("3_belt", "246371_earth_800", "belt", "In the middle of a mountain belt", "Look at whether anything is left; no variant keeps this one."),
    ("3b_belt_edge", "71077345_classic_1600", "flank", "At the edge of a mountain belt", "Look at the x16 row: A keeps a hollow here, the others nearly nothing."),
    ("4_lowland", "483920_classic_800", "lowland", "Quiet lowland", "Look at the x16 row: all variants are much shallower than today, A least."),
    ("5_young", "12345_earth_3200", "young", "Young, quiet ground", "Look at the x16 row: this is about as sharp as a crater on a normal map gets, in every variant."),
    ("6_region", "483920_classic_800", "region", "A whole map, and the part of it with the most craters", "Look at how many craters you notice in the lower row."),
]
rows = defaultdict(dict)
for r in csv.reader(open(src / "frames.tsv", encoding="utf-8"), delimiter="\t"):
    rows[(r[1], r[2])][(r[3], r[4])] = r
for name, world, kind, title, look in SHEETS:
    cells = rows[(world, kind)]
    if not cells:
        print(name, "has no frames")
        continue
    zooms = ["x1", "x4"] if kind == "region" else ["x1", "x4", "x16"]
    w, h = (620, 560) if kind == "region" else (480, 432)
    left, top, gap = 54, 116, 8
    sheet = Image.new("RGB", (left + (w + gap) * 5, top + (h + gap) * len(zooms)), "white")
    d = ImageDraw.Draw(sheet)
    r = cells[(zooms[-1], "today")]
    size = "" if kind == "region" else f": {float(r[6]):.0f} km wide, {float(r[5]):.0f} million years old"
    d.text((left, 8), f"{title}{size}", fill="black", font=F(30, "bd"))
    d.text((left, 48), look, fill="black", font=F(22))
    d.text((sheet.width - 260, 14), f"world {world}", fill=(90, 90, 90), font=F(16))
    base = {z: Image.open(src / cells[(z, "today")][0]).convert("L") for z in zooms}
    stats = []
    for c, (arm, label) in enumerate(ARMS):
        x = left + c * (w + gap)
        d.text((x, 84), label, fill="black", font=F(21, "bd"))
        for z, rung in enumerate(zooms):
            full = Image.open(src / cells[(rung, arm)][0]).convert("RGB")
            stats.append(f"{arm} {rung} {ImageStat.Stat(ImageChops.difference(full.convert('L'), base[rung])).mean[0]:.2f}")
            im = full.resize((w, h), Image.LANCZOS)
            if rung == "x1" and kind != "region":
                q = max(float(cells[(rung, arm)][8]), 6) + 4
                ImageDraw.Draw(im).ellipse([w / 2 - q, h / 2 - q, w / 2 + q, h / 2 + q], outline=(255, 255, 0), width=2)
            sheet.paste(im, (x, top + z * (h + gap)))
            if c == 0:
                d.text((6, top + z * (h + gap) + 4), rung, fill="black", font=F(22, "bd"))
    sheet.save(out / f"{name}.jpg", quality=90)
    print(name, sheet.size, "| mean brightness difference from today:", ", ".join(stats))
