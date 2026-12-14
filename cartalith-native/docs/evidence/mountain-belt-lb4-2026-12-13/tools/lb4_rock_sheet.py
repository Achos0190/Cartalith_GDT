"""LB-4's rock-map sheet: per world, BR-2's zones as the engine drew them (`<stem>.zone.u8`, with the collision and
ocean-continent margins), then the rock exposed at the finished surface (`<stem>.exposed.u8`, `geology::Rock`; 255
none) with BR-2 on and GF-1's cell band ("before", the build without LB-4) and with LB-4 ("after"), shaded by each
build's own finished heights. Inputs are `mrb_belts.rs`'s `MRB_FIELDS` dumps of the `k1` arm from the two builds.
Usage: python -I lb4_rock_sheet.py <before_fields> <after_fields> <out.jpg> [world:seed:label ...]"""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw

BEFORE, AFTER, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
ROWS = [tuple(a.split(":")) for a in sys.argv[4:]] or [
    ("region3200", "12345", "3 200 km"), ("region3200", "4242", "3 200 km"), ("world40k", "12345", "planet"),
    ("region1600", "810621", "1 600 km")]
PANEL_W = 640
# BR-2's rock-map palette (`br2_rock_sheet.py`): igneous warm, metamorphic violet, cover cool or sandy.
ROCK = np.array([(226, 140, 140), (196, 120, 170), (165, 140, 200), (95, 95, 95), (55, 70, 120), (165, 105, 80),
                 (225, 200, 140), (160, 205, 240), (240, 200, 110), (125, 155, 120), (245, 240, 220)], np.uint8)
ROCK_NAMES = ["granite", "gneiss", "schist", "plateau basalt", "oceanic basalt", "andesite", "tuff", "limestone",
              "sandstone", "shale", "unconsolidated"]
# `belt::zone` 0-9 (labelled judgement: basin and fold belt in the cover's colours, core and internal zone violet).
ZONE = np.array([(235, 235, 235), (240, 215, 150), (150, 200, 235), (200, 190, 170), (150, 90, 170), (230, 120, 90),
                 (120, 170, 120), (180, 180, 120), (80, 110, 170), (200, 160, 220)], np.uint8)
ZONE_NAMES = ["no belt", "foreland basin", "fold belt", "basement arches", "core / arc", "plateau", "retro",
              "forearc", "trench", "internal zone"]


def shade(h, km, gw):
    """Lambertian hillshade from the north-west (as `br2_rock_sheet.py`)."""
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
                if abs(a[0] - b[0]) < PANEL_W / 2:
                    d.line([a, b], fill=colour, width=2)
    return im


def load(d, stem):
    meta = json.load(open(os.path.join(d, stem + ".json")))
    gw, gh = meta["gw"], meta["gh"]
    rd = lambda ext, dt: np.fromfile(os.path.join(d, f"{stem}.{ext}"), dt).reshape(gh, gw)
    return meta, rd("height.f32", "<f4"), rd("exposed.u8", np.uint8), rd("zone.u8", np.uint8)


rock = lambda r: ROCK[np.where(r < len(ROCK), r, 0)] * (r < len(ROCK))[..., None]
tiles = []
for world, seed, label in ROWS:
    stem = f"{world}_s{seed}_k1"
    m0, h0, r0, z0 = load(BEFORE, stem)
    m1, h1, r1, z1 = load(AFTER, stem)
    assert (z0 == z1).all(), "LB-4 must not move BR-2's zones"
    zim, s = panel(ZONE[np.minimum(z1, 9)], h1, m1, sea_dim=False)
    tiles.append([(f"{label} {seed}: BR-2's zones, margins", lines(zim, m1, s)),
                  (f"{label} {seed}: exposed rock, GF-1's band (before)", panel(rock(r0), h0, m0)[0]),
                  (f"{label} {seed}: exposed rock, LB-4 (after)", panel(rock(r1), h1, m1)[0])])

GAP, LEG = 6, 110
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
for k, name in enumerate(ZONE_NAMES):
    x0, y0 = 8 + (k % 3) * 210, y + 6 + (k // 3) * 20
    d.rectangle([x0, y0, x0 + 14, y0 + 14], fill=tuple(int(v) for v in ZONE[k]))
    d.text((x0 + 20, y0 + 2), name, fill=(0, 0, 0))
d.text((8, y + 92), "black: collision margins; blue: ocean-continent margins", fill=(0, 0, 0))
for k, name in enumerate(ROCK_NAMES):
    x0, y0 = PANEL_W + GAP + 8 + (k % 4) * 300, y + 6 + (k // 4) * 20
    d.rectangle([x0, y0, x0 + 14, y0 + 14], fill=tuple(int(v) for v in ROCK[k]))
    d.text((x0 + 20, y0 + 2), name, fill=(0, 0, 0))
sheet.save(OUT, quality=90)
print(os.path.basename(OUT), sheet.size)
