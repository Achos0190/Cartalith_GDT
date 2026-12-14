"""Ruling KI before/after sheets: per world (width, seed) the five views (x1, cold x4/x16, lake x4/x16), before on the
left and after on the right, labelled, at `SCALE` of the 950 x 730 frames. Usage: python -I make_sheets.py <frames> <out>"""
import sys, os
from PIL import Image, ImageDraw
src, out = sys.argv[1], sys.argv[2]
SCALE = 0.6
VIEWS = ["x1", "cold_x4", "cold_x16", "lake_x4", "lake_x16"]
worlds = sorted({tuple(f.split("_")[:2]) for f in os.listdir(src) if f.endswith(".png")}, key=lambda w: (w[1], float(w[0])))
for km, s in worlds:
    fw, fh = int(950 * SCALE), int(730 * SCALE)
    sheet = Image.new("RGB", (2 * fw + 30, len(VIEWS) * (fh + 24) + 30), (255, 255, 255))
    d = ImageDraw.Draw(sheet)
    d.text((10, 8), f"Ruling KI  {km} km  seed {s[1:]}   left: before (hypsometry_ki off)   right: after (on)", fill=(0, 0, 0))
    for r, v in enumerate(VIEWS):
        y = 30 + r * (fh + 24)
        for c, arm in enumerate(["before", "after"]):
            im = Image.open(os.path.join(src, f"{km}_{s}_{arm}_{v}.png")).resize((fw, fh), Image.LANCZOS)
            sheet.paste(im, (10 + c * (fw + 10), y + 14))
            d.text((10 + c * (fw + 10), y), f"{arm} {v}", fill=(0, 0, 0))
    sheet.save(os.path.join(out, f"sheet_{km}km_{s}.png"))
    print("sheet", km, s)
# Full-size pairs of the x16 views, the closest look at coasts, rivers and lakes.
for km, s in worlds:
    for v in ["cold_x16", "lake_x16", "lake_x4"]:
        a, b = (Image.open(os.path.join(src, f"{km}_{s}_{arm}_{v}.png")) for arm in ["before", "after"])
        pair = Image.new("RGB", (1910, 730), (255, 255, 255))
        pair.paste(a, (0, 0)); pair.paste(b, (960, 0))
        pair.save(os.path.join(out, f"pair_{km}km_{s}_{v}.png"))
