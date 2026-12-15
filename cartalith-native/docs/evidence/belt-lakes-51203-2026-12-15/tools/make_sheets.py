"""Ruling KQ (d) before/after sheets: per world the whole map and the x4 and x16 zooms on the lakes, `hypsometry_kq` off on
the left and on on the right, the same camera. Usage: python -I make_sheets.py <frames dir> <out dir>"""
import os, sys
from PIL import Image, ImageDraw
src, out = sys.argv[1], sys.argv[2]
for km, s in sorted({tuple(f.split("_")[:2]) for f in os.listdir(src) if f.endswith(".png")}):
    views = ["x1", "lake_x4", "lake_x16"]
    sheet = Image.new("RGB", (1930, 30 + 3 * 754), "white")
    d = ImageDraw.Draw(sheet)
    d.text((10, 8), f"Ruling KQ (d)  {km} km  seed {s[1:]}  Earth-like   left: before (hypsometry_kq off)   right: after (on)", fill="black")
    for r, v in enumerate(views):
        for c, arm in enumerate(["before", "after"]):
            x, y = 10 + c * 960, 30 + r * 754
            d.text((x, y), f"{arm} {v}", fill="black")
            sheet.paste(Image.open(os.path.join(src, f"{km}_{s}_{arm}_{v}.png")), (x, y + 14))
    sheet.save(os.path.join(out, f"sheet_{km}km_{s}.jpg"), quality=82)
    print(km, s)
