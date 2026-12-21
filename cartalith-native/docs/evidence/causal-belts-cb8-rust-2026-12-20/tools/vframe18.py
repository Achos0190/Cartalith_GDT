"""Section 18 frames: hillshade crops, base | fix, relief stage (after CB-8) and finished world, plus the extra cut
the fix adds (white 0 m, black 300 m or more) with the toe (red) and the toe fall's 20 km line (blue) traced.
py -I vframe18.py <base dir> <fix dir> <stem> <y0> <y1> <x0> <x1> <scale> <out.png>"""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi
from PIL import Image, ImageDraw
bd, fd, stem = sys.argv[1:4]; y0, y1, x0, x1, sc = map(int, sys.argv[4:9]); out = sys.argv[9]
j = json.load(open(f"{fd}/{stem}.json")); gw, gh, km = j["gw"], j["gh"], j["km"]; c = km / gw
rel = lambda d, w: np.fromfile(glob.glob(f"{d}/{w}_*.f32")[0], "<f4").astype(float).reshape(gh, gw)
sea0, peak = map(float, open(glob.glob(f"{fd}/sea_*.txt")[0]).read().split()); m = peak / (1 - sea0)
E = np.fromfile(f"{fd}/{stem}.env.f32", "<f4").reshape(gh, gw)
td = ndi.distance_transform_edt(E <= 10) * c
def shade(F, sea, mpu):
    hm = (np.maximum(F, sea) - sea) * mpu
    gy, gx = np.gradient(hm, c * 1000)
    az, al = np.radians(315), np.radians(45)
    sl = np.arctan(np.hypot(gx, gy)); asp = np.arctan2(-gx, gy)
    s = np.sin(al) * np.cos(sl) + np.cos(al) * np.sin(sl) * np.cos(az - asp)
    g = np.clip(s, 0, 1) * 255
    rgb = np.stack([g, g, g], -1)
    rgb[F < sea] = (40, 60, 110)
    return rgb[y0:y1, x0:x1].astype(np.uint8)
panels = []
for d, F, sea, mpu in ((bd, rel(bd, "post"), sea0, m), (fd, rel(fd, "post"), sea0, m)):
    panels.append(shade(F, sea, mpu))
for d in (bd, fd):
    h = np.fromfile(f"{d}/{stem}.height.f32", "<f4").astype(float).reshape(gh, gw)
    panels.append(shade(h, j["sea"], j["mpu"]))
dc = (rel(bd, "post") - rel(fd, "post")) * m
g = (255 - np.clip(dc / 300, 0, 1) * 255)
rgb = np.stack([g, g, g], -1)
toe = (E > 10) & ~ndi.binary_erosion(E > 10)
line = (td >= 20) & ndi.binary_dilation(td < 20) & ~(E > 10)
rgb[toe] = (220, 30, 30); rgb[line] = (30, 80, 230)
panels.append(rgb[y0:y1, x0:x1].astype(np.uint8))
H, W = (y1 - y0) * sc, (x1 - x0) * sc
img = Image.new("RGB", (W * 3 + 20, H * 2 + 50), (255, 255, 255)); dr = ImageDraw.Draw(img)
names = ["relief, base (no slope_away)", "relief, fix", "extra cut 0..300 m; toe red, 20 km blue", "finished, base", "finished, fix"]
pos = [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1)]
for p, nm, (cx, cy) in zip([panels[0], panels[1], panels[4], panels[2], panels[3]], names, pos):
    im = Image.fromarray(p).resize((W, H), Image.NEAREST)
    img.paste(im, (cx * (W + 10), cy * (H + 25) + 20)); dr.text((cx * (W + 10) + 4, cy * (H + 25) + 4), nm, fill=(0, 0, 0))
dr.text((2 * (W + 10) + 4, H + 45), f"{stem}\nrows {y0}-{y1}, cols {x0}-{x1}\ncell {c:.3f} km, x{sc}", fill=(0, 0, 0))
img.save(out); print(out, img.size)
