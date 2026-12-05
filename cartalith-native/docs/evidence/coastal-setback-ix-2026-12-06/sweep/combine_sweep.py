"""Ruling IX point 2, the H_SURGE sweep against frames: one PNG, a row a town of seed 483920 at 2 048 x 1 311, the
map at x4 and the City Viewer's opening frame at H_SURGE 4, 6 and 8 m (`tools/town_bank_drive.gd`'s `on` crops,
urban_sheltered_surge on; the height set by a sweep-only environment override removed before the commit).

  python -I combine_sweep.py FRAMES_DIR OUT_PNG
"""
import pathlib, sys
from PIL import Image, ImageDraw

src, out = pathlib.Path(sys.argv[1]), sys.argv[2]
ROWS = [(27, "#27 hamlet: a cliff edge at 4 m (set back 77 m); surge joins it and the market steps to 99 m at 6, 121 m at 8"),
        (28, "#28 hamlet: at the water at 4 m; set back 104 m for surge at 6 and 8 m"),
        (117, "#117 hamlet: at the water at 4 and 6 m; set back 95 m for surge at 8 m")]
H = 300
tiles = []
for i, label in ROWS:
    ims = []
    for h in (4, 6, 8):
        for c in ("map_x4", "city_x1"):
            f = src / ("h%d" % h) / ("desktop_t%d_on_%s.png" % (i, c))
            im = Image.open(f).convert("RGB") if f.exists() else Image.new("RGB", (H, H), (200, 60, 60))
            ims.append((im.resize((max(1, int(im.width * H / im.height)), H)), "H %d m %s" % (h, c)))
    tiles.append((label, ims))
W = max(sum(im.width + 6 for im, _ in ims) for _, ims in tiles)
sheet = Image.new("RGB", (W, len(tiles) * (H + 40)), (255, 255, 255))
d = ImageDraw.Draw(sheet)
for r, (label, ims) in enumerate(tiles):
    y = r * (H + 40)
    d.text((6, y + 4), label, fill=(0, 0, 0))
    x = 0
    for im, cap in ims:
        sheet.paste(im, (x, y + 36))
        d.text((x + 4, y + 22), cap, fill=(90, 90, 90))
        x += im.width + 6
sheet.save(out)
print(out, sheet.size)
