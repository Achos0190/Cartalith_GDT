"""The frames of this folder, from the arrays `stage3_drain.py` and `trunks.py ... save` left in CB5_OUT.

    python sheets.py <stem> y0,x0      # y0,x0: top-left cell of the x4 window (a quarter of the map each way)
"""
import sys

import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi

from stage3_drain import OUT, World, p1, p2

W = 760  # width of one panel, px


def shade(w, S, window, rivers=0.0, on=None, filled=None):
    """One panel: hillshade at x3 relief, plain-D8 rivers draining over `rivers` km2 (darker over 8x), trunk courses in
    red, and the outline of the filled ground in orange."""
    y0, y1, x0, x1 = window
    rgb = p1.hillshade(S, w.c * 1000, S < 0, 3.0)[y0:y1, x0:x1].astype(float)
    if rivers:
        _, acc = p2.d8(S, S < 0, w.wrap, w.c ** 2)
        a, land = acc.reshape(S.shape)[y0:y1, x0:x1], S[y0:y1, x0:x1] >= 0
        rgb[(a >= rivers) & land] = (90, 150, 235)
        rgb[(a >= 8 * rivers) & land] = (20, 70, 220)
    if filled is not None:
        rgb[(filled & ~ndi.binary_erosion(filled))[y0:y1, x0:x1]] = (240, 140, 30)
    if on is not None:
        rgb[on[y0:y1, x0:x1]] = (225, 40, 40)
    return rgb


def catchments(w, z, window):
    """Where each trunk's own ground drains: green to its trunk, orange to another one, grey to none."""
    y0, y1, x0, x1 = window
    own, lab = z["own"], z["lab"]
    rgb = np.full(own.shape + (3,), 60.0)
    rgb[own >= 0] = (150, 150, 150)
    rgb[(own >= 0) & (lab == own)] = (80, 190, 90)
    rgb[(own >= 0) & (lab >= 0) & (lab != own)] = (230, 170, 60)
    rgb[z["S3"] < 0] = (40, 70, 120)
    rgb[(own != np.roll(own, 1, 0)) | (own != np.roll(own, 1, 1))] = 0
    rgb[z["on"]] = (225, 40, 40)
    return rgb[y0:y1, x0:x1]


def sheet(rows, path):
    """Rows of (caption, image) panels, every panel `W` wide."""
    ims = []
    for row in rows:
        r = []
        for cap, a in row:
            im = Image.fromarray(a.clip(0, 255).astype(np.uint8))
            im = im.resize((W, round(im.height * W / im.width)), Image.NEAREST if im.width < W else Image.LANCZOS)
            ImageDraw.Draw(im).rectangle((0, 0, 8 + 6.2 * len(cap), 15), fill="black")
            ImageDraw.Draw(im).text((4, 2), cap, fill="white")
            r.append(im)
        ims.append(r)
    out = Image.new("RGB", (max(len(r) for r in ims) * (W + 6) - 6, sum(r[0].height + 6 for r in ims) - 6), "white")
    y = 0
    for r in ims:
        for k, im in enumerate(r):
            out.paste(im, (k * (W + 6), y))
        y += r[0].height + 6
    out.save(path, quality=86)


def main(stem, corner):
    """Two sheets: stage 3 before and after the fill, and the trunks on the filled stage 3."""
    w = World(stem)
    z = np.load(f"{OUT}/st3_{stem}.npz")
    a, b = z["s3"].astype(float), z["fill_own_basins"].astype(float)
    gh, gw = a.shape
    y0, x0 = (int(v) for v in corner.split(","))
    full, near = (0, gh, 0, gw), (y0, y0 + gh // 4, x0, x0 + gw // 4)
    filled = b > a + 1e-3
    tag = stem.replace("_c0+nf", "")
    sheet([[("today, x1", shade(w, a, full)), ("filled (outlined), x1", shade(w, b, full, filled=filled))],
           [("today, x4", shade(w, a, near)), ("filled, x4", shade(w, b, near))],
           [("today, x4, rivers over 200 km2", shade(w, a, near, 200)), ("filled, x4, rivers over 200 km2", shade(w, b, near, 200, filled=filled))]],
          f"frames/stage3_{tag}.jpg")
    f = np.load(f"{OUT}/fr_{stem}_fill_own_basins.npz")
    sheet([[("stage 5 + trunks, x1", shade(w, f["S5"], full, 400, f["on"])), ("where each trunk's ground drains, x1", catchments(w, f, full))],
           [("stage 5 + trunks, x4", shade(w, f["S5"], near, 100, f["on"])), ("the same + graded synclines (diagnostic), x4", shade(w, f["Sf"], near, 100, f["on"]))]],
          f"frames/trunks_{tag}.jpg")


if __name__ == "__main__":
    main(*sys.argv[1:3])
