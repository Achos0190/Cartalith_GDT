"""Small before/after frames of the toe and the map edge (2026-12-21). Two run directories (before, after) as vtoe.py
reads them. Top row: relief stage after CB-8, hillshade, before | after; middle: CB-8's cut (white 0, black 500 m or
more), before | after; bottom: finished world hillshade, before | after. Red: the envelope's toe inside the zones
(E <= 10 m beside E > 10 m); blue: 20 km from every zone. Sea in blue-grey.
py -I vtoe_frame.py <before dir> <after dir> <stem> <y0> <y1> <x0> <x1> <png> [scale]"""
import glob, json, sys
import numpy as np
from PIL import Image
from scipy import ndimage as ndi

bd, ad, stem = sys.argv[1:4]
y0, y1, x0, x1 = map(int, sys.argv[4:8])
png = sys.argv[8]
k = int(sys.argv[9]) if len(sys.argv) > 9 else 2
j = json.load(open(f"{ad}/{stem}.json"))
gw, gh, km = j["gw"], j["gh"], j["km"]
c = km / gw * 1000


def load(d):
    tag = glob.glob(f"{d}/pre_*.f32")[0].split("pre_")[1][:-4]
    a = np.fromfile(f"{d}/pre_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
    b = np.fromfile(f"{d}/post_{tag}.f32", "<f4").astype(float).reshape(gh, gw)
    sea0, peak = map(float, open(f"{d}/sea_{tag}.txt").read().split())
    jj = json.load(open(f"{d}/{stem}.json"))
    h = np.fromfile(f"{d}/{stem}.height.f32", "<f4").astype(float).reshape(gh, gw)
    return a, b, sea0, peak / (1 - sea0), h, jj["sea"], jj["mpu"]


E = np.fromfile(f"{ad}/{stem}.env.f32", "<f4").reshape(gh, gw)
z = np.fromfile(f"{ad}/{stem}.zone.u8", np.uint8).reshape(gh, gw)
toe = (E <= 10) & (z > 0) & ndi.binary_dilation(E > 10)
far = ndi.distance_transform_edt(z == 0) * c / 1000 >= 20
line20 = far & ~ndi.binary_erosion(far)
sl = (slice(y0, y1), slice(x0, x1))


def shade(h, mpu, sea):
    g = h * mpu * 3
    gy, gx = np.gradient(g, c)
    s_ = np.arctan(np.hypot(gx, gy)); asp = np.arctan2(-gx, gy)
    az, alt = np.radians(315), np.radians(45)
    s = np.clip(np.sin(alt) * np.cos(s_) + np.cos(alt) * np.sin(s_) * np.cos(az - asp), 0, 1)
    rgb = np.stack([s * 230, s * 220, s * 200], -1)
    rgb[h < sea] = [60, 90, 140]
    return rgb


def mark(rgb):
    rgb = rgb.copy()
    rgb[toe[sl]] = [220, 0, 0]
    rgb[line20[sl]] = [0, 90, 255]
    return rgb.astype(np.uint8)


rows = [[], [], []]
for d in (bd, ad):
    a, b, sea0, mpu0, h, sea, mpu = load(d)
    rows[0].append(mark(shade(b, mpu0, sea0)[sl]))
    cut = np.clip((a - b)[sl] * mpu0 / 500, 0, 1)
    cm = np.stack([255 - cut * 255] * 3, -1)
    cm[a[sl] < sea0] = [60, 90, 140]
    rows[1].append(mark(cm))
    rows[2].append(mark(shade(h, mpu, sea)[sl]))
gap = np.full((y1 - y0, 6, 3), 255, np.uint8)
lines = [np.concatenate([r[0], gap, r[1]], 1) for r in rows]
hg = np.full((6, lines[0].shape[1], 3), 255, np.uint8)
im = np.concatenate([lines[0], hg, lines[1], hg, lines[2]], 0)
Image.fromarray(im).resize((im.shape[1] * k, im.shape[0] * k), Image.NEAREST).save(png)
print(png, im.shape)
