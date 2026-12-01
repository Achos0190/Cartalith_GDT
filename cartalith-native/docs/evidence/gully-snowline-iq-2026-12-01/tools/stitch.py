"""Stitch the Ruling IQ harness frames: one sheet per world, rows fit / x3.3 / x7.4, columns before (both switches
off, today before the ruling) and after (the app, both on). Usage: python stitch.py <frames dir> <out dir>.
Also writes one sheet per single switch (`ela_off`, `gully_off`) against the app at x3.3 and x7.4."""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

src, dst = Path(sys.argv[1]), Path(sys.argv[2])
dst.mkdir(parents=True, exist_ok=True)
VIEWS = ["fit", "x3p3", "x7p4"]


def sheet(world, left, right, views, name):
    imgs = [[Image.open(src / f"{world}_{arm}_{v}.png") for arm in (left, right)] for v in views]
    w, h = imgs[0][0].size
    gap, top = 8, 24
    out = Image.new("RGB", (2 * w + gap, len(views) * (h + top)), "white")
    d = ImageDraw.Draw(out)
    for r, (v, pair) in enumerate(zip(views, imgs)):
        y = r * (h + top)
        for c, im in enumerate(pair):
            x = c * (w + gap)
            d.text((x + 4, y + 6), f"{world} {(left, right)[c]} {v}", fill="black")
            out.paste(im, (x, y + top))
    out.save(dst / f"{name}.jpg", quality=88)


for world in ("world40k", "region800"):
    if not (src / f"{world}_app_fit.png").exists():
        continue
    sheet(world, "both_off", "app", VIEWS, f"before_after_{world}")
    for arm in ("ela_off", "gully_off"):
        if (src / f"{world}_{arm}_fit.png").exists():
            sheet(world, arm, "app", VIEWS[1:], f"single_{arm}_{world}")
