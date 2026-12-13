"""Owner-facing sheets for the BR-1 coast fix (2026-12-13): before BR-1 | BR-1 | the fix, every port heightmap drawn
by the mountain-belt study's one renderer (`../../mountain-belt-study-2026-12-13/tools/dem.py`, `dem.render`), the
real coasts by the same renderer from Terrain Tiles (credit below, and on the sheet), and the app's own tile path at
fit, x4 and x16 from the `mrb_belts` harness's frames.

Usage: python -I coast_sheets.py <pre_fields> <fix_fields> <frames_fix> <frames_br1> <dl_dir> <out_dir>
  <pre_fields>  the coast_detail harness's dumps (COAST_FIELDS) on the BR-1 commit: arms b1 (before) and w1 (BR-1)
  <fix_fields>  the same harness's w1 dumps on the fix
  <frames_fix>  mrb_belts MRB_OUT frames on the fix: b1 (before, byte-identical to before BR-1) and w1 (the fix)
  <frames_br1>  mrb_belts MRB_OUT frames on the BR-1 commit: w1
  <dl_dir>      the Terrain Tiles (z8) folder; real panels are skipped when it is missing
Writes sheet_coast_800km_before_br1_fix.jpg, sheet_coast_3200km_before_br1_fix.jpg, sheet_coast_real_vs_fix.jpg and
sheet_coast_zoom_before_br1_fix.jpg into <out_dir>."""
import json, os, sys
import numpy as np
from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
PRE, FIX, FR_FIX, FR_BR1, DL, OUT = sys.argv[1:7]
os.environ["MBS_DL"] = DL
sys.path.insert(0, os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools"))
sys.path.insert(0, HERE)
import dem
from coast_metrics import REAL

F = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 20)
FS = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 15)
SIZE = (800, 512)
CREDIT = ("Real relief: Terrain Tiles (registry.opendata.aws/terrain-tiles), z8. SRTM, GMTED2010 and 3DEP courtesy of the "
          "U.S. Geological Survey; ETOPO1 courtesy of NOAA; Europe: Copernicus EU-DEM.")
SEEDS = [12345, 31337, 4242, 810621, 71077345]
METRICS = {}

def panel(img, title, km_per_px, sub=""):
    """A titled panel with a scale bar (`br1_sheets.panel`)."""
    img = img.convert("RGB"); w, h = img.size
    o = Image.new("RGB", (w, h + 30), "white"); o.paste(img, (0, 30)); d = ImageDraw.Draw(o)
    d.text((6, 4), title, fill="black", font=F)
    if sub:
        d.text((w - 6 - d.textlength(sub, font=FS), 8), sub, fill=(90, 90, 90), font=FS)
    bar_km = 100 if km_per_px * w <= 1600 else 500
    L = bar_km / km_per_px
    d.rectangle([12, h + 30 - 22, 12 + L, h + 30 - 16], fill="black"); d.rectangle([12, h + 30 - 16, 12 + L, h + 30 - 12], fill="white")
    d.text((18 + L, h + 30 - 28), f"{bar_km} km", fill="black", font=FS)
    return o

def sheet(rows, path, head, foot=""):
    """Rows of equal-height panels, 10 px apart, under a heading and over an optional footnote."""
    W = max(sum(p.size[0] for p in r) + 10 * (len(r) - 1) for r in rows)
    Hh = sum(r[0].size[1] for r in rows) + 10 * (len(rows) - 1) + 40 + (30 if foot else 0)
    s = Image.new("RGB", (W, Hh), "white"); d = ImageDraw.Draw(s); y = 40
    d.text((6, 8), head, fill="black", font=F)
    for r in rows:
        x = 0
        for p in r:
            s.paste(p, (x, y)); x += p.size[0] + 10
        y += r[0].size[1] + 10
    if foot:
        d.text((6, y + 4), foot, fill=(60, 60, 60), font=FS)
    s.save(path, quality=88); print(path, s.size)

def load(d, stem):
    """A dumped world as metres above its sea level, and its sidecar."""
    m = json.load(open(os.path.join(d, stem + ".json")))
    f = np.fromfile(os.path.join(d, stem + ".height.f32"), "<f4").reshape(m["gh"], m["gw"])
    return (f.astype(np.float64) - m["sea"]) * m["mpu"], m

def port(d, stem):
    """A dumped world drawn whole at the sheet's panel size, its km per panel pixel and its coast dimension."""
    h, m = load(d, stem)
    from coast_metrics import dim
    D = dim(h > 0.0)
    return Image.fromarray(dem.render(h, m["km"] / m["gw"], wrap=m["wrap"])).resize(SIZE, Image.LANCZOS), m["km"] / SIZE[0], D

def triple(tag, seed):
    """One row: before BR-1 | BR-1 | the fix, each titled with its coast's box-counting dimension."""
    b, kpp, db = port(PRE, f"{tag}_s{seed}_b1")
    w, _, dw = port(PRE, f"{tag}_s{seed}_w1")
    f, _, df = port(FIX, f"{tag}_s{seed}_w1")
    return [panel(b, f"Before BR-1: s{seed}", kpp, f"coast D {db:.3f}"),
            panel(w, f"BR-1: s{seed}", kpp, f"coast D {dw:.3f}"),
            panel(f, f"Fix: s{seed}", kpp, f"coast D {df:.3f}")]

for tag, km in [("region800", 800), ("region3200", 3200)]:
    sheet([triple(tag, s) for s in SEEDS], os.path.join(OUT, f"sheet_coast_{km}km_before_br1_fix.jpg"),
          f"{km} km regions, five seeds, one renderer: before BR-1 | BR-1 | the fix (coast D: box-counting "
          f"dimension, 2-64 cells; eight real coasts read 1.01-1.27 by the same ruler)")

# Real coasts next to the fix, by the same renderer and ruler: smooth (Namibia), middling (Brittany) and intricate
# (Dalmatia, Kyushu), against the fix's five 800 km seeds.
if os.path.isdir(DL):
    from coast_metrics import dim
    reals = []
    for name in ["namibia", "brittany", "aegean", "dalmatia", "kyushu"]:
        lat, lon = REAL[name]
        h = dem.window(lat, lon)
        if np.isnan(h).any():
            continue
        im = Image.fromarray(dem.render(h, 800.0 / 2048)).resize(SIZE, Image.LANCZOS)
        reals.append(panel(im, f"Real: {name.replace('_', ' ')} ({lat:g}, {lon:g})", 800 / SIZE[0], f"coast D {dim(h > 0.0):.3f}"))
    fixes = []
    for s in SEEDS:
        f, kpp, df = port(FIX, f"region800_s{s}_w1")
        fixes.append(panel(f, f"Fix: 800 km, s{s}", kpp, f"coast D {df:.3f}"))
    rows = [list(p) for p in zip(reals, fixes)]
    sheet(rows, os.path.join(OUT, "sheet_coast_real_vs_fix.jpg"),
          "800 x 512 km, north up, one renderer and one ruler: real coasts | the fix", CREDIT)

# The app's own tile path (Quality, Satellite) at fit, x4 and x16 about a coast, at half size. Before BR-1 is another
# world (other plates), so it frames its own coast; BR-1 and the fix share plates and frame the same point.
rows = []
for seed in [12345, 810621]:
    for d, arm, name in [(FR_FIX, "b1", "Before BR-1"), (FR_BR1, "w1", "BR-1"), (FR_FIX, "w1", "Fix")]:
        r = []
        for view in ("x1", "x4", "x16"):
            im = Image.open(os.path.join(d, f"region800_s{seed}_{arm}_{view}.png")).convert("RGB")
            im = im.resize((im.size[0] // 2, im.size[1] // 2), Image.LANCZOS)
            o = Image.new("RGB", (im.size[0], im.size[1] + 26), "white"); o.paste(im, (0, 26))
            ImageDraw.Draw(o).text((6, 3), f"{name}: 800 km s{seed} {view}", fill="black", font=FS)
            r.append(o)
        rows.append(r)
sheet(rows, os.path.join(OUT, "sheet_coast_zoom_before_br1_fix.jpg"),
      "The app's tile path at fit, x4 and x16 about a coast: before BR-1 | BR-1 | the fix (rows in threes)")
