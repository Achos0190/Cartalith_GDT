"""Owner-facing comparison sheets (MOUNTAIN_BELT_REALISM_STUDY.md section 3): real relief | port before (MRB-1) |
port MRB-2, at the same km scale, every heightmap drawn by dem.render (one renderer for real and port), except the
50 km sheet's port panels, which are the shipped renderer's own x16 frames (the port's detail at that zoom is made
by the tile path, not the heightmap)."""
import sys, os, json, math, numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem, belts, measure
from PIL import Image, ImageDraw, ImageFont

OUT = sys.argv[1]; EV = sys.argv[2]; FR = sys.argv[3]
F = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 20); FS = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 15)
RES = 800 / 2048

def panel(img, title, km_per_px, sub=""):
    img = img.convert("RGB"); w, h = img.size
    o = Image.new("RGB", (w, h + 30), "white"); o.paste(img, (0, 30)); d = ImageDraw.Draw(o)
    d.text((6, 4), title, fill="black", font=F)
    if sub:
        d.text((w - 6 - d.textlength(sub, font=FS), 8), sub, fill=(90, 90, 90), font=FS)
    bar_km = 100 if km_per_px * w > 400 else (20 if km_per_px * w > 80 else 10)
    if km_per_px * w > 4000:
        bar_km = 2000
    L = bar_km / km_per_px
    d.rectangle([12, h + 30 - 22, 12 + L, h + 30 - 16], fill="black"); d.rectangle([12, h + 30 - 16, 12 + L, h + 30 - 12], fill="white")
    d.text((18 + L, h + 30 - 28), f"{bar_km} km", fill="black", font=FS)
    return o

def sheet(rows, path, head=""):
    W = sum(p.size[0] for p in rows[0]) + 10 * (len(rows[0]) - 1); Hh = sum(r[0].size[1] for r in rows) + 10 * (len(rows) - 1) + (40 if head else 0)
    s = Image.new("RGB", (W, Hh), "white"); d = ImageDraw.Draw(s); y = 0
    if head:
        d.text((6, 8), head, fill="black", font=F); y = 40
    for r in rows:
        x = 0
        for p in r:
            s.paste(p, (x, y)); x += p.size[0] + 10
        y += r[0].size[1] + 10
    s.save(path, quality=88); print(path, s.size)

def full(h, wrap=False, res=RES, size=(800, 512)):
    return Image.fromarray(dem.render(h, res, wrap=wrap)).resize(size, Image.LANCZOS)

def crop(h, cx, cy, wkm, hkm, res=RES, size=(800, 512)):
    w, hh = int(round(wkm / res)), int(round(hkm / res))
    x0, y0 = int(cx - w / 2), int(cy - hh / 2)
    x0 = max(0, min(h.shape[1] - w, x0)); y0 = max(0, min(h.shape[0] - hh, y0))
    sub = h[y0:y0 + hh, x0:x0 + w]
    return Image.fromarray(dem.render(sub, res)).resize(size, Image.BICUBIC)

real = {n: np.load(os.path.join(OUT, f"real_{n}.npy")) for n in belts.REAL}
port = {s: dem.port(s)[0] for s in ("region800_s12345_b1", "region800_s12345_b2", "region800_s71077345_b1", "region800_s71077345_b2")}
# 1. 800 km
sheet([[panel(full(real["zagros"]), "Real: Zagros, Fars arc (folded belt)", 1, "Terrain Tiles z8"),
        panel(full(port["region800_s12345_b1"]), "Port before: MRB-1, seed 12345", 1, "shipped World Structure"),
        panel(full(port["region800_s12345_b2"]), "Port MRB-2 (switch on), seed 12345", 1, "tect.thrust_sheet_belt")],
       [panel(full(real["himalaya"]), "Real: central Himalaya, Nepal", 1, "Terrain Tiles z8"),
        panel(full(port["region800_s71077345_b1"]), "Port before: MRB-1, seed 71077345", 1),
        panel(full(port["region800_s71077345_b2"]), "Port MRB-2 (switch on), seed 71077345", 1)]],
      os.path.join(EV, "sheet_800km_real_vs_port.jpg"), "800 x 512 km, north up, one renderer for all six (hillshade + the same height tint)")
sheet([[panel(full(real["andes_bolivia"]), "Real: Bolivian Andes (Altiplano, Subandes)", 1),
        panel(full(real["valley_ridge"]), "Real: Appalachian Valley and Ridge", 1),
        panel(full(real["alps_jura"]), "Real: Alps and Jura", 1)],
       [panel(full(real["rockies_canada"]), "Real: Canadian Rockies", 1),
        panel(full(np.load(os.path.join(OUT, "abl_A1_port800.npy"))), "Ablation A1: port's MRB-2 profile on a real arc", 1, "no plate network"),
        panel(full(np.load(os.path.join(OUT, "proto_zagros_type.npy"))), "Prototype: proposed belt, Zagros type", 1, "structure only, no erosion")]],
      os.path.join(EV, "sheet_800km_more_belts.jpg"), "800 x 512 km, north up, same renderer; bottom middle and right are study artefacts, not the engine")
# 2. 200 km (x4)
cz, ch = (449 / RES, 273 / RES), (430 / RES, 219 / RES)
c12, c71 = (231, 681), (1681, 290)
sheet([[panel(crop(real["zagros"], *cz, 200, 128), "Real: Zagros folds, 200 km", 0.25),
        panel(crop(port["region800_s12345_b1"], *c12, 200, 128), "Port before (MRB-1), 200 km", 0.25),
        panel(crop(port["region800_s12345_b2"], *c12, 200, 128), "Port MRB-2, 200 km", 0.25)],
       [panel(crop(real["himalaya"], *ch, 200, 128), "Real: Himalaya, 200 km", 0.25),
        panel(crop(port["region800_s71077345_b1"], *c71, 200, 128), "Port before (MRB-1), 200 km", 0.25),
        panel(crop(port["region800_s71077345_b2"], *c71, 200, 128), "Port MRB-2, 200 km", 0.25)]],
      os.path.join(EV, "sheet_200km_real_vs_port.jpg"), "x4: 200 x 128 km about the longest collision margin's middle (port) and inside the belt (real); same renderer")
# 3. 50 km (x16): real at z11, port = the shipped renderer's x16 frames
def real50(la, lo):
    hh = dem.window(la, lo, w_km=50.0, h_km=50.0 * 730 / 950, res=50.0 / 950, z=11)
    return Image.fromarray(dem.render(hh, 50.0 / 950))
def fr(name):
    return Image.open(os.path.join(FR, name)).convert("RGB")
sheet([[panel(real50(28.7473, 53.3021), "Real: Zagros whalebacks, 50 km", 50 / 950, "z11, study renderer"),
        panel(fr("region800_s12345_b1_x16.png"), "Port before (MRB-1), x16", 50 / 950, "shipped renderer"),
        panel(fr("region800_s12345_b2_x16.png"), "Port MRB-2, x16", 50 / 950, "shipped renderer")],
       [panel(real50(28.3324, 84.9062), "Real: Himalaya (Ganesh Himal), 50 km", 50 / 950, "z11, study renderer"),
        panel(fr("region800_s71077345_b1_x16.png"), "Port before (MRB-1), x16", 50 / 950, "shipped renderer"),
        panel(fr("region800_s71077345_b2_x16.png"), "Port MRB-2, x16", 50 / 950, "shipped renderer")]],
      os.path.join(EV, "sheet_50km_real_vs_port.jpg"), "x16: 50 km across; the port's panels are the app's own frames (its detail at this zoom comes from the tile path)")
# 4. planet
pl = np.load(os.path.join(OUT, "real_planet.npy"))
w1, w2 = dem.port("world40k_s12345_b1")[0], dem.port("world40k_s12345_b2")[0]
w3, w4 = dem.port("world40k_s71077345_b1")[0], dem.port("world40k_s71077345_b2")[0]
R40 = 40075 / 2048
def masks(h):
    lat = 90 - (np.arange(h.shape[0]) + 0.5) * 180 / h.shape[0]
    hb = np.where((np.abs(lat) < 60)[:, None], h, -1)
    img = np.full(h.shape + (3,), 235, np.uint8); img[h <= 0] = (200, 215, 235)
    img[(hb > 1000)] = (190, 170, 120)
    lab, n = ndi.label(hb > 2000, structure=np.ones((3, 3)))
    if n:
        sz = ndi.sum(np.ones_like(h), lab, np.arange(1, n + 1)); order = np.argsort(-sz)
        cols = [(200, 30, 30), (30, 90, 200), (20, 150, 60), (170, 60, 170), (230, 140, 0)]
        for k, i in enumerate(order[:5]):
            img[lab == i + 1] = cols[k]
        img[(hb > 2000) & np.isin(lab, order[5:] + 1)] = (90, 90, 90)
    return Image.fromarray(img).resize((800, 400), Image.NEAREST)
sheet([[panel(full(pl, True, R40, (800, 400)), "Real: Earth (ETOPO1 via Terrain Tiles z3)", 40075 / 800),
        panel(full(w1, True, R40, (800, 400)), "Port before (MRB-1), 40 075 km, seed 12345", 40075 / 800),
        panel(full(w2, True, R40, (800, 400)), "Port MRB-2, 40 075 km, seed 12345", 40075 / 800)],
       [panel(masks(pl), "Earth: land > 1 km tan; > 2 km bodies, top five coloured", 40075 / 800, "|lat| < 60"),
        panel(masks(w1), "Port before: same masks", 40075 / 800),
        panel(masks(w2), "Port MRB-2: same masks", 40075 / 800)],
       [panel(full(w3, True, R40, (800, 400)), "(another seed) Port before, seed 71077345", 40075 / 800),
        panel(full(w4, True, R40, (800, 400)), "Port MRB-2, seed 71077345", 40075 / 800),
        panel(masks(w4), "Port MRB-2 seed 71077345: masks", 40075 / 800)]],
      os.path.join(EV, "sheet_planet_real_vs_port.jpg"), "Planet scale, equirectangular 40 075 km; same renderer; the largest > 2 km body is red")
