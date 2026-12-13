"""Belt-scale cross-sections (5 km-smoothed height, +-200 km along the belt-line normal at the line's middle
station), real against the port at the same km scale; foreland drawn on the left (the lower side)."""
import sys, os, json, numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem, belts, measure
from PIL import Image, ImageDraw, ImageFont
OUT, EV = sys.argv[1], sys.argv[2]
F = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 18); FS = ImageFont.truetype("C:/Windows/Fonts/arial.ttf", 14)
RES = 800 / 2048
def prof(h, axis, frac=0.5, half=200.0):
    hs = ndi.gaussian_filter(h.astype(float), 5 / RES)
    st, L = measure.axis_stations(axis, 5 / RES)
    p, nrm = st[int(len(st) * frac)]
    t = np.arange(-int(half / RES), int(half / RES) + 1)
    px, py = p[0] + nrm[0] * t, p[1] + nrm[1] * t
    ok = (px >= 0) & (py >= 0) & (px <= h.shape[1] - 1) & (py <= h.shape[0] - 1)
    v = np.full(len(t), np.nan); v[ok] = ndi.map_coordinates(hs, [py[ok], px[ok]], order=1)
    n = len(t) // 2
    if np.nanmean(v[:n]) > np.nanmean(v[n + 1:]):
        v = v[::-1]
    return t * RES, v
def longest(stem):
    m = json.load(open(os.path.join(dem.FIELDS, stem + ".json")))
    return max(m["collision"], key=lambda p: np.hypot(*np.diff(np.array(p, float), axis=0).T).sum())
W, H = 760, 300
def plot(title, series):
    im = Image.new("RGB", (W, H + 40), "white"); d = ImageDraw.Draw(im)
    d.text((8, 6), title, fill="black", font=F)
    x0, y0, x1, y1 = 50, 40, W - 10, H + 10
    zmax = 8000
    for z in range(0, zmax + 1, 2000):
        y = y1 - (y1 - y0) * z / zmax; d.line([x0, y, x1, y], fill=(225, 225, 225)); d.text((4, y - 8), f"{z//1000} km", fill="gray", font=FS)
    for k in range(-200, 201, 50):
        x = x0 + (x1 - x0) * (k + 200) / 400; d.line([x, y0, x, y1], fill=(235, 235, 235)); d.text((x - 12, y1 + 4), f"{k}", fill="gray", font=FS)
    ly = 40
    for name, (t, v), col in series:
        pts = [(x0 + (x1 - x0) * (a + 200) / 400, y1 - (y1 - y0) * max(min(b, zmax), -500) / zmax) for a, b in zip(t, v) if not np.isnan(b)]
        d.line(pts, fill=col, width=3); d.text((x1 - 260, ly), name, fill=col, font=FS); ly += 18
    return im
p12b1, p12b2 = dem.port("region800_s12345_b1")[0], dem.port("region800_s12345_b2")[0]
p71b1, p71b2 = dem.port("region800_s71077345_b1")[0], dem.port("region800_s71077345_b2")[0]
ax12, ax71 = longest("region800_s12345_b1"), longest("region800_s71077345_b1")
real = {n: np.load(os.path.join(OUT, f"real_{n}.npy")) for n in ("zagros", "himalaya", "andes_bolivia", "alps_jura")}
panels = [
    plot("Zagros (real) against the port, seed 12345", [("Zagros, real", prof(real["zagros"], belts.AXES["zagros"][0]), (120, 80, 30)),
         ("port MRB-1", prof(p12b1, ax12), (40, 90, 200)), ("port MRB-2", prof(p12b2, ax12), (210, 40, 40))]),
    plot("Himalaya (real) against the port, seed 71077345", [("Himalaya, real", prof(real["himalaya"], belts.AXES["himalaya"][0]), (120, 80, 30)),
         ("port MRB-1", prof(p71b1, ax71), (40, 90, 200)), ("port MRB-2", prof(p71b2, ax71), (210, 40, 40))]),
    plot("Bolivian Andes and the Alps (real)", [("Andes, real", prof(real["andes_bolivia"], belts.AXES["andes_bolivia"][0]), (120, 80, 30)),
         ("Alps, real", prof(real["alps_jura"], belts.AXES["alps_jura"][0], 0.6), (20, 140, 60))]),
    plot("Prototype and ablation A1 (study artefacts)", [("prototype, Zagros type", prof(np.load(os.path.join(OUT, "proto_zagros_type.npy")), [[(400 / RES + 1630 * np.sin(a) / RES, (-1700 + 360 + 1630 * np.cos(a)) / RES) for a in np.linspace(-0.2, 0.2, 50)]][0]), (120, 80, 30)),
         ("ablation A1 (port profile, real arc)", prof(np.load(os.path.join(OUT, "abl_A1_port800.npy")), [[(400 / RES + 1700 * np.sin(a) / RES, (-1700 + 300 + 1700 * np.cos(a)) / RES) for a in np.linspace(-0.2, 0.2, 50)]][0]), (210, 40, 40))]),
]
s = Image.new("RGB", (2 * W + 10, 2 * (H + 40) + 10 + 36), "white"); d = ImageDraw.Draw(s)
d.text((6, 8), "Belt cross-sections, 5 km-smoothed height, km from the belt line (foreland left), same scale for all", fill="black", font=F)
for i, p in enumerate(panels):
    s.paste(p, ((i % 2) * (W + 10), 36 + (i // 2) * (H + 50)))
s.save(os.path.join(EV, "sheet_profiles_real_vs_port.png")); print("ok", s.size)
