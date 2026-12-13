"""The rock-map sheet for BR-2 and LB-2: per world, LB-1's foreland column under every cell (what the belt reads, with
the collision and ocean-continent margins drawn), then the app's rock map (`GeologyColumn::rock_top`) with BR-2 off
(`w1`) and on (`k1`), shaded by the finished heights.

Inputs are `mrb_belts.rs`'s `MRB_FIELDS` dumps: `<stem>.col.u8` (2 x detachment + thick; 0 shale, 1 salt, 2 a
craton's cover), `<stem>.rock.u8` (rock index, `geology::Rock`; 255 no layer), `<stem>.height.f32` and `<stem>.json`.
Usage: python -I br2_rock_sheet.py <fields_dir> <out.jpg>"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw

FIELDS, OUT = sys.argv[1], sys.argv[2]
ROWS = [("world40k", 12345, "planet"), ("world40k", 4242, "planet"), ("region800", 4242, "800 km"), ("region800", 12345, "800 km")]
PANEL_W = 640
# `geology::Rock` order (labelled judgement: a cartographic palette, igneous warm, metamorphic violet, cover cool or sandy).
ROCK = np.array([(226, 140, 140), (196, 120, 170), (165, 140, 200), (95, 95, 95), (55, 70, 120), (165, 105, 80),
                 (225, 200, 140), (160, 205, 240), (240, 200, 110), (125, 155, 120), (245, 240, 220)], np.uint8)
ROCK_NAMES = ["granite", "gneiss", "schist", "plateau basalt", "oceanic basalt", "andesite", "tuff", "limestone",
              "sandstone", "shale", "unconsolidated"]
# Column classes 0-5: shale thin / thick, salt thin / thick, craton cover thin / thick.
COL = np.array([(170, 210, 150), (70, 140, 70), (240, 170, 220), (190, 60, 150), (200, 190, 170), (120, 100, 80)], np.uint8)
COL_NAMES = ["shale, thin cover", "shale, thick", "salt, thin", "salt, thick", "craton cover, thin", "craton, thick"]


def load(stem):
    meta = json.load(open(os.path.join(FIELDS, stem + ".json")))
    gw, gh = meta["gw"], meta["gh"]
    rd = lambda ext, dt: np.fromfile(os.path.join(FIELDS, f"{stem}.{ext}"), dt).reshape(gh, gw)
    return meta, rd("height.f32", "<f4"), rd("rock.u8", np.uint8), rd("col.u8", np.uint8)


def shade(h, km, gw):
    """Lambertian hillshade from the north-west, z exaggerated so a 800 km and a planet map both read."""
    cell = km / gw * 1000.0
    gy, gx = np.gradient(h.astype(np.float64) * 8000.0 / cell)
    n = np.sqrt(gx * gx + gy * gy + 1.0)
    s = (-gx * -0.5 - gy * -0.5 + 0.7) / (n * np.sqrt(1.24))
    return np.clip(0.55 + 0.6 * s, 0.35, 1.15)


def panel(rgb, h, meta, sea_dim=True):
    land = h >= meta["sea"]
    img = rgb.astype(np.float64) * shade(h, meta["km"], meta["gw"])[..., None]
    if sea_dim:
        img[~land] = img[~land] * 0.35 + np.array([10, 30, 70]) * 0.65
    im = Image.fromarray(np.clip(img, 0, 255).astype(np.uint8))
    s = PANEL_W / meta["gw"]
    return im.resize((PANEL_W, round(meta["gh"] * s)), Image.LANCZOS), s


def lines(im, meta, s):
    d = ImageDraw.Draw(im)
    for key, colour in (("collision", (0, 0, 0)), ("subduction", (20, 60, 200))):
        for pl in meta[key]:
            pts = [(x * s, y * s) for x, y in pl]
            for a, b in zip(pts, pts[1:]):
                if abs(a[0] - b[0]) < PANEL_W / 2:  # do not draw across a world's x seam
                    d.line([a, b], fill=colour, width=2)
    return im


tiles = []
for world, seed, label in ROWS:
    m1, h1, r1, c1 = load(f"{world}_s{seed}_w1")
    m2, h2, r2, c2 = load(f"{world}_s{seed}_k1")
    assert (c1 == c2).all(), "LB-1's column depends on planet km and the seed only"
    col_im, s = panel(COL[np.minimum(c2, 5)], h2, m2, sea_dim=False)
    col_im = lines(col_im, m2, s)
    rock = lambda r: ROCK[np.where(r < len(ROCK), r, 0)] * (r < len(ROCK))[..., None]
    tiles.append([(f"{label} {seed}: foreland column (LB-1), margins", col_im),
                  (f"{label} {seed}: rock map, BR-2 off", panel(rock(r1), h1, m1)[0]),
                  (f"{label} {seed}: rock map, BR-2 on", panel(rock(r2), h2, m2)[0])])

GAP, LEG = 6, 120
H = sum(row[0][1].height for row in tiles) + GAP * len(tiles) + LEG
sheet = Image.new("RGB", (3 * PANEL_W + 2 * GAP, H), (255, 255, 255))
y = 0
for row in tiles:
    for i, (cap, im) in enumerate(row):
        x = i * (PANEL_W + GAP)
        sheet.paste(im, (x, y))
        d = ImageDraw.Draw(sheet)
        d.rectangle([x, y, x + 8 + 6 * len(cap), y + 14], fill=(255, 255, 255))
        d.text((x + 4, y + 2), cap, fill=(0, 0, 0))
    y += row[0][1].height + GAP
d = ImageDraw.Draw(sheet)
for k, name in enumerate(COL_NAMES):
    x0, y0 = 8 + (k % 3) * 210, y + 6 + (k // 3) * 20
    d.rectangle([x0, y0, x0 + 14, y0 + 14], fill=tuple(int(v) for v in COL[k]))
    d.text((x0 + 20, y0 + 2), name, fill=(0, 0, 0))
d.text((8, y + 50), "black: collision margins; blue: ocean-continent margins", fill=(0, 0, 0))
for k, name in enumerate(ROCK_NAMES):
    x0, y0 = PANEL_W + GAP + 8 + (k % 4) * 300, y + 6 + (k // 4) * 20
    d.rectangle([x0, y0, x0 + 14, y0 + 14], fill=tuple(int(v) for v in ROCK[k]))
    d.text((x0 + 20, y0 + 2), name, fill=(0, 0, 0))
sheet.save(OUT, quality=90)
print(os.path.basename(OUT), sheet.size)
