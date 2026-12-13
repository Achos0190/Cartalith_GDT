"""Ablation A (MOUNTAIN_BELT_REALISM_STUDY.md section 5): the port's v2.36 collision cross-section
(`build_orogeny_field`'s thrust-sheet branch, its constants copied) stamped along a REAL belt planform -- a
Himalaya-like arc of radius 1 700 km (Bendick & Bilham 2001: 1 696 km) crossing an 800 x 512 km window, one long
margin, no junctions -- so the profile is judged without the port's plate network. A1: the 800 km default
half-belt (13.4 km); A2: the half-belt anchored at a real orogen's 125 km (the anchoring RC_ENGINE_CHANGES.md
section 6b.2 tried and reverted). Value-noise fbm stands in for the engine's `fbm` (same role, not the same bits)."""
import sys, os, math, numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem
from PIL import Image

def fbm(x, y, seed, oct=5):
    rng = np.random.default_rng(seed); out = np.zeros_like(x); amp = 0.5; tot = 0
    for o in range(oct):
        g = rng.random((64, 64))
        fx, fy = (x * 2 ** o) % 63, (y * 2 ** o) % 63
        out += amp * ndi.map_coordinates(g, [fy, fx], order=3, mode="wrap"); tot += amp; amp *= 0.5
    return out / tot

def stack(de, x, y, hb, blur_r, wk, seed, fold_k=0.192):
    sp = 1.55 * hb / 3; sig = 0.34 * sp
    G = lambda u, c, s: np.exp(-((u - c) ** 2) / (s * s))
    bend = (fbm(x / (blur_r * 6 * wk), y / (blur_r * 6 * wk), seed + 1) - 0.5) * 0.45 * hb
    prof = 0
    for k in range(4):
        f = k / 3
        dev = (fbm(x / (blur_r * 3 * wk), y / (blur_r * 3 * wk), seed + 10 + k) - 0.5) * 0.38 * sp
        vig = 0.55 + 0.9 * fbm(x / (blur_r * 3.4 * wk), y / (blur_r * 3.4 * wk), seed + 20 + k)
        prof = prof + (1 - 0.42 * f) * vig * G(de, (f * 1.55 - 0.55) * hb + bend + dev, sig)
    return prof * (1 + fold_k * np.cos(2 * math.pi * de / (0.8 * sp))) + 0.30 * G(de, -0.85 * hb, 0.6 * hb) - 0.40 * G(de, 1.35 * hb, 0.42 * hb)

out = sys.argv[1]
res = 800 / 2048; W, H = 2048, 1311
yy, xx = np.mgrid[0:H, 0:W].astype(float)
# arc: centre 1 700 km north of the window's top-middle; the front runs across the window at ~300 km from the top
R = 1700 / res; cx, cy = W / 2, -R + 300 / res
dist = np.hypot(xx - cx, yy - cy) - R          # + toward the foreland (south), cells
blur_r = 18.0
base = 300 + 150 * fbm(xx / 300, yy / 300, 7)
for tag, hb_km in (("A1_port800", 34.2 * res), ("A2_hb125km", 125.0)):
    hb = hb_km / res; wk = 1.0
    de = -dist + (fbm(xx / (blur_r * 2.2), yy / (blur_r * 2.2), 3) - 0.5) * 0.5 * blur_r * 2  # hinterland positive
    p = stack(de, xx, yy, hb, blur_r, wk if tag == "A1_port800" else hb / (blur_r * 1.9), 11)
    p = ndi.uniform_filter(p, 2 * round(blur_r * 0.16) + 1)
    h = base + 5200 * p / np.percentile(p, 99.9)
    np.save(os.path.join(out, f"abl_{tag}.npy"), h.astype(np.float32))
    Image.fromarray(dem.render(h, res)).save(os.path.join(out, f"abl_{tag}.png"))
    print(tag, hb_km, float(h.max()))
