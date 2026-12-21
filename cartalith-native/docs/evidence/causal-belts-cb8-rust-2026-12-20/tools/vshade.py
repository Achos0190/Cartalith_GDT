"""hillshade crops of the engine's relief-stage field before and after CB-8 (pre | post), with optional off dir post.
py -I vshade.py <dir> <km> <y0> <y1> <x0> <x1> <png> [mark E-toe]"""
import sys, glob, numpy as np
from PIL import Image
d, km, y0, y1, x0, x1, png = sys.argv[1], float(sys.argv[2]), *map(int, sys.argv[3:7]), sys.argv[7]
pre = glob.glob(f"{d}/pre_*.f32")[0]; tag = pre.split("pre_")[1][:-4]
gw, gh = map(int, tag.split("_")[0].split("x"))
sea, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split()); mpu = peak / (1 - sea)
c = km / gw * 1000
def shade(h):
    h = h * mpu * 4
    gy, gx = np.gradient(h, c)
    sl = np.arctan(np.hypot(gx, gy)); asp = np.arctan2(-gx, gy)
    az, alt = np.radians(315), np.radians(45)
    s = np.sin(alt) * np.cos(sl) + np.cos(alt) * np.sin(sl) * np.cos(az - asp)
    return s
ims = []
for f in (pre, f"{d}/post_{tag}.f32"):
    h = np.fromfile(f, "<f4").astype(float).reshape(gh, gw)[y0:y1, x0:x1]
    s = np.clip(shade(h), 0, 1)
    rgb = np.stack([s * 230, s * 220, s * 200], -1)
    rgb[h < sea] = [60, 90, 140]
    if len(sys.argv) > 8:
        E = np.fromfile(glob.glob(f"{d}/*.env.f32")[0], "<f4").reshape(gh, gw)[y0:y1, x0:x1]
        z = np.fromfile(f"{d}/zone_{tag}.u8", np.uint8).reshape(gh, gw)[y0:y1, x0:x1]
        t = (E <= 10) & (z > 0)
        from scipy import ndimage as ndi
        o = t & ~ndi.binary_erosion(t)
        rgb[o] = [220, 0, 0]
    ims.append(rgb.astype(np.uint8))
a = np.fromfile(pre, "<f4").astype(float).reshape(gh, gw)[y0:y1, x0:x1]
b = np.fromfile(f"{d}/post_{tag}.f32", "<f4").astype(float).reshape(gh, gw)[y0:y1, x0:x1]
cut = np.clip((a - b) * mpu / 500, 0, 1)
cm = np.stack([255 - cut * 255] * 3, -1).astype(np.uint8)
cm[a < sea] = [60, 90, 140]
gap = np.full((y1 - y0, 6, 3), 255, np.uint8)
Image.fromarray(np.concatenate([ims[0], gap, ims[1], gap, cm], 1)).save(png)
