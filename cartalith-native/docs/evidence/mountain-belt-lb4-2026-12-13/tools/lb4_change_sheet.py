"""Where LB-4 moved the terrain: per world, a crop of the finished heights (hillshade, the river mask over it) with
BR-2 on and GF-1's rock band ("before") and with LB-4 ("after"), and the height change in metres (blue lowered, red
raised, clamped at 200 m). The crop is centred on the densest patch of changes over 50 m. Inputs are the `mrb_belts`
`k1` dumps (`<stem>.height.f32`, `.river.u8`, `.json`) of the two builds.
Usage: python -I lb4_change_sheet.py <before_fields> <after_fields> <out.jpg> world:seed:label ..."""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw
from scipy import ndimage as ndi

BEFORE, AFTER, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
ROWS = [tuple(a.split(":")) for a in sys.argv[4:]]
CROP, PANEL = 400, 600


def load(d, stem):
    m = json.load(open(os.path.join(d, stem + ".json")))
    sh = (m["gh"], m["gw"])
    h = np.fromfile(os.path.join(d, stem + ".height.f32"), "<f4").reshape(sh).astype(np.float64)
    r = np.fromfile(os.path.join(d, stem + ".river.u8"), np.uint8).reshape(sh)
    return m, h, r


def shade(h, m):
    cell = m["km"] / m["gw"] * 1000.0
    gy, gx = np.gradient(h * m["mpu"] / cell)
    n = np.sqrt(gx * gx + gy * gy + 1.0)
    s = np.clip(0.55 + 0.6 * (gx * 0.5 + gy * 0.5 + 0.7) / (n * np.sqrt(1.24)), 0.3, 1.15)
    land = h > m["sea"]
    base = np.where(land[..., None], np.array([200, 190, 160]), np.array([60, 90, 140]))
    img = base * s[..., None]
    return img


tiles = []
for world, seed, label in ROWS:
    stem = f"{world}_s{seed}_k1"
    m, h0, r0 = load(BEFORE, stem)
    _, h1, r1 = load(AFTER, stem)
    d = (h1 - h0) * m["mpu"]
    dens = ndi.uniform_filter((np.abs(d) > 50).astype(np.float64), 101)
    cy, cx = np.unravel_index(np.argmax(dens), dens.shape)
    y0 = int(np.clip(cy - CROP // 2, 0, m["gh"] - CROP)); x0 = int(np.clip(cx - CROP // 2, 0, m["gw"] - CROP))
    sl = (slice(y0, y0 + CROP), slice(x0, x0 + CROP))
    ims = []
    for h, r in ((h0, r0), (h1, r1)):
        img = shade(h, m)[sl]
        img[r[sl] > 0] = (30, 80, 220)
        ims.append(Image.fromarray(np.clip(img, 0, 255).astype(np.uint8)).resize((PANEL, PANEL), Image.NEAREST))
    t = np.clip(d[sl] / 200.0, -1, 1)
    dimg = np.full((CROP, CROP, 3), 245.0)
    dimg[t < 0] = (245 * (1 + t[t < 0, None]) + np.array([30, 60, 200]) * -t[t < 0, None])
    dimg[t > 0] = (245 * (1 - t[t > 0, None]) + np.array([210, 40, 40]) * t[t > 0, None])
    ims.append(Image.fromarray(dimg.astype(np.uint8)).resize((PANEL, PANEL), Image.NEAREST))
    km = m["km"] / m["gw"] * CROP
    caps = [f"{label} {seed}: before (GF-1's band), {km:.0f} km crop", f"{label} {seed}: after (LB-4)",
            f"change, m (blue lower, red higher, +-200): max {np.abs(d).max():.0f}"]
    tiles.append(list(zip(caps, ims)))

GAP = 6
sheet = Image.new("RGB", (3 * PANEL + 2 * GAP, len(tiles) * (PANEL + GAP)), (255, 255, 255))
for k, row in enumerate(tiles):
    for i, (cap, im) in enumerate(row):
        x, y = i * (PANEL + GAP), k * (PANEL + GAP)
        sheet.paste(im, (x, y))
        dr = ImageDraw.Draw(sheet)
        dr.rectangle([x, y, x + 8 + 6 * len(cap), y + 14], fill=(255, 255, 255))
        dr.text((x + 4, y + 2), cap, fill=(0, 0, 0))
sheet.save(OUT, quality=90)
print(os.path.basename(OUT), sheet.size)
