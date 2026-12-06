"""Ruling IX point 3 frames: one PNG, a row a town of seed 483920 at 384 x 288, with urban_coarse_terrace off (left
four) and on (right four): the map at x1, x4 and x16 round the marker and the City Viewer's opening frame
(`tools/town_bank_drive.gd`'s `on` crops; desktop 1600 x 900).

  python -I combine_m2.py FRAMES_DIR OUT_PNG
"""
import pathlib, sys
from PIL import Image, ImageDraw
src, out = pathlib.Path(sys.argv[1]), sys.argv[2]
ROWS = [(70, "#70 hamlet: no terrace in reach -> set back 698 m from its river's centreline (housed 348 -> 499 of 400)"),
        (90, "#90 hamlet: no terrace in reach -> set back 250 m (housed 317 -> 390 of 400)"),
        (41, "#41 hamlet: no terrace in reach -> set back 782 m (housed 400 -> 395 of 400)")]
H = 260
tiles = []
for i, label in ROWS:
    ims = []
    for st in ("off", "on"):
        for c in ("map_x1", "map_x4", "map_x16", "city_x1"):
            f = src / st / ("desktop_t%d_on_%s.png" % (i, c))
            im = Image.open(f).convert("RGB") if f.exists() else Image.new("RGB", (H, H), (200, 60, 60))
            ims.append((im.resize((max(1, int(im.width * H / im.height)), H)), "walk %s %s" % (st, c)))
    tiles.append((label, ims))
W = max(sum(im.width + 6 for im, _ in ims) for _, ims in tiles)
sheet = Image.new("RGB", (W, len(tiles) * (H + 40)), (255, 255, 255))
d = ImageDraw.Draw(sheet)
for r, (label, ims) in enumerate(tiles):
    y = r * (H + 40); d.text((6, y + 4), label, fill=(0, 0, 0)); x = 0
    for im, cap in ims:
        sheet.paste(im, (x, y + 36)); d.text((x + 4, y + 22), cap, fill=(90, 90, 90)); x += im.width + 6
sheet.save(out); print(out, sheet.size)
