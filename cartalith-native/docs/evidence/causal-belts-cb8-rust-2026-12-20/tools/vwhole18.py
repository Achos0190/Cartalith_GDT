"""Section 18: the whole map's extra cut by `slope_away` (white 0 m, black 300 m or more), toe red, 20 km line blue,
the sea blue-grey; every second cell. py -I vwhole18.py <base dir> <fix dir> <stem> <out.png>"""
import glob, json, sys
import numpy as np
from scipy import ndimage as ndi
from PIL import Image
bd, fd, stem, out = sys.argv[1:5]
j = json.load(open(f"{fd}/{stem}.json")); gw, gh, km = j["gw"], j["gh"], j["km"]; c = km / gw
rel = lambda d, w: np.fromfile(glob.glob(f"{d}/{w}_*.f32")[0], "<f4").astype(float).reshape(gh, gw)
sea0, peak = map(float, open(glob.glob(f"{fd}/sea_*.txt")[0]).read().split()); m = peak / (1 - sea0)
E = np.fromfile(f"{fd}/{stem}.env.f32", "<f4").reshape(gh, gw)
pre = rel(fd, "pre"); dc = (rel(bd, "post") - rel(fd, "post")) * m
td = ndi.distance_transform_edt(E <= 10) * c
g = 255 - np.clip(dc / 300, 0, 1) * 255
rgb = np.stack([g, g, g], -1)
rgb[pre < sea0] = (150, 165, 190)
rgb[(E > 10) & ~ndi.binary_erosion(E > 10)] = (220, 30, 30)
rgb[(td >= 20) & ndi.binary_dilation(td < 20) & ~(E > 10)] = (30, 80, 230)
Image.fromarray(rgb[::2, ::2].astype(np.uint8)).save(out); print(out)
