"""BR-1's owner-facing sheets (owner Ruling KC D1, "Window onto a planet"), in the mountain-belt study's format:
real relief | port before (b1: the shipped plates, laid out in the map's own rectangle) | port after (w1: the
region is a window onto a planet's plates). Every port heightmap is drawn by the study's one renderer
(`../../mountain-belt-study-2026-12-13/tools/dem.py`, `dem.render`); the real panels are cropped from the study's
own committed sheets (the Terrain Tiles were not kept), so they carry its JPEG and its credit.

Usage: python -I br1_sheets.py <fields_dir> <out_dir> [<frames_dir>]
Writes sheet_br1_800km_real_before_after.jpg, sheet_br1_800km_seeds_before_after.jpg and
sheet_br1_scale_before_after.jpg into <out_dir>; with the harness's frames (`MRB_OUT`) also
sheet_br1_zoom_before_after.jpg, the app's own tile path at x1, x4 and x16 (half size)."""
import sys, os
HERE = os.path.dirname(os.path.abspath(__file__))
STUDY = os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13")
os.environ["MBS_FIELDS"] = sys.argv[1]
sys.path.insert(0, os.path.join(STUDY, "tools"))
import dem
from PIL import Image, ImageDraw, ImageFont

OUT = sys.argv[2]
F = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 20)
FS = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 15)
SIZE = (800, 512)

def panel(img, title, km_per_px, sub=""):
    """A titled panel with a scale bar (the study's `sheets.panel`)."""
    img = img.convert("RGB"); w, h = img.size
    o = Image.new("RGB", (w, h + 30), "white"); o.paste(img, (0, 30)); d = ImageDraw.Draw(o)
    d.text((6, 4), title, fill="black", font=F)
    if sub:
        d.text((w - 6 - d.textlength(sub, font=FS), 8), sub, fill=(90, 90, 90), font=FS)
    bar_km = 100 if km_per_px * w <= 1600 else (500 if km_per_px * w <= 8000 else 2000)
    L = bar_km / km_per_px
    d.rectangle([12, h + 30 - 22, 12 + L, h + 30 - 16], fill="black"); d.rectangle([12, h + 30 - 16, 12 + L, h + 30 - 12], fill="white")
    d.text((18 + L, h + 30 - 28), f"{bar_km} km", fill="black", font=FS)
    return o

def sheet(rows, path, head):
    """Rows of equal-height panels, 10 px apart, under a heading (the study's `sheets.sheet`)."""
    W = max(sum(p.size[0] for p in r) + 10 * (len(r) - 1) for r in rows)
    Hh = sum(r[0].size[1] for r in rows) + 10 * (len(rows) - 1) + 40
    s = Image.new("RGB", (W, Hh), "white"); d = ImageDraw.Draw(s); y = 40
    d.text((6, 8), head, fill="black", font=F)
    for r in rows:
        x = 0
        for p in r:
            s.paste(p, (x, y)); x += p.size[0] + 10
        y += r[0].size[1] + 10
    s.save(path, quality=88); print(path, s.size)

def port(stem):
    """A dumped world drawn whole by the study's renderer, at the sheet's panel size, and its km per panel pixel."""
    h, meta = dem.port(stem)
    res = meta["km"] / meta["gw"]
    return Image.fromarray(dem.render(h, res, wrap=meta["wrap"])).resize(SIZE, Image.LANCZOS), meta["km"] / SIZE[0]

def real(row):
    """Row 0 (Zagros) or 1 (Himalaya) of the study's 800 km sheet: its real panel, title bar dropped."""
    im = Image.open(os.path.join(STUDY, "sheet_800km_real_vs_port.jpg"))
    y0 = 70 + row * 552
    return im.crop((0, y0, 800, y0 + 512))

# 1. The study's own pairing: Zagros with seed 12345, the Himalaya with seed 71077345.
rows = []
for r, (name, seed) in enumerate([("Zagros, Fars arc", 12345), ("central Himalaya, Nepal", 71077345)]):
    b, kpp = port(f"region800_s{seed}_b1")
    a, _ = port(f"region800_s{seed}_w1")
    rows.append([panel(real(r), f"Real: {name}", 800 / SIZE[0], "Terrain Tiles z8, from the study's sheet"),
                 panel(b, f"Before: seed {seed}", kpp, "plates in the map's rectangle"),
                 panel(a, f"After BR-1: seed {seed}", kpp, "a window onto a planet's plates")])
sheet(rows, os.path.join(OUT, "sheet_br1_800km_real_before_after.jpg"),
      "800 x 512 km, north up, one renderer (hillshade + the same height tint): real | before | after BR-1")

# 2. All five seeds, before and after.
seeds = [12345, 31337, 4242, 810621, 71077345]
rows = []
for seed in seeds:
    b, kpp = port(f"region800_s{seed}_b1")
    a, _ = port(f"region800_s{seed}_w1")
    rows.append([panel(b, f"Before: seed {seed}", kpp), panel(a, f"After BR-1: seed {seed}", kpp)])
sheet(rows, os.path.join(OUT, "sheet_br1_800km_seeds_before_after.jpg"), "800 km regions, five seeds: before | after BR-1")

# 3. Map width: the plates a window holds grow with its area; the planet itself is unchanged.
rows = []
for tag in ["region800", "region3200", "region12800", "world40k"]:
    stem_b, stem_a = f"{tag}_s12345_b1", f"{tag}_s12345_w1"
    if not os.path.exists(os.path.join(sys.argv[1], stem_a + ".json")):
        continue
    b, kpp = port(stem_b)
    a, _ = port(stem_a)
    rows.append([panel(b, f"Before: {tag}, seed 12345", kpp), panel(a, f"After BR-1: {tag}, seed 12345", kpp,
                 "the planet is not a window: unchanged" if tag == "world40k" else "")])
sheet(rows, os.path.join(OUT, "sheet_br1_scale_before_after.jpg"), "Map width, seed 12345: before | after BR-1")

# 4. The app's own renderer at fit, x4 and x16 (the `mrb_belts` harness's frames, Quality under Satellite), before
# and after, at half size. Before frames the first arm's longest collision margin; after frames the window's own
# convergent margin (`mrb_belts.rs`, `framed`), so the two columns look at different ground by design.
if len(sys.argv) > 3:
    rows = []
    for tag, seed in [("region800", 71077345), ("region800", 12345), ("world40k", 12345)]:
        for arm, name in [("b1", "Before"), ("w1", "After BR-1")]:
            r = []
            for view in ("x1", "x4", "x16"):
                im = Image.open(os.path.join(sys.argv[3], f"{tag}_s{seed}_{arm}_{view}.png")).convert("RGB")
                im = im.resize((im.size[0] // 2, im.size[1] // 2), Image.LANCZOS)
                o = Image.new("RGB", (im.size[0], im.size[1] + 26), "white"); o.paste(im, (0, 26))
                ImageDraw.Draw(o).text((6, 3), f"{name}: {tag} s{seed} {view}", fill="black", font=FS)
                r.append(o)
            rows.append(r)
    sheet(rows, os.path.join(OUT, "sheet_br1_zoom_before_after.jpg"),
          "The app's tile path at fit, x4 and x16: before | after BR-1 (rows in pairs)")
