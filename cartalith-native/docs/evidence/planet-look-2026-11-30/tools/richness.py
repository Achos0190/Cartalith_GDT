"""Colour richness of a map frame's land (planet-look findings, 2026-11-30). Usage: python -I richness.py <png>...

Reads the desktop shell's map area (x 372..1318, y 118..848 of a 1600x900 frame, the viewport between the docks),
drops water (blue above red by more than 20) and the 2 px rim of any water pixel, and prints per frame:
  land%      share of the map area that is land
  colours    distinct colours on land after a 4-bit-per-channel quantisation, per 10 000 land px
  tex        texture energy: mean |Laplacian| of luma on land (0..255 scale)
  locsd      mean of the 9x9 window luma standard deviation on land
  flat%      share of land px whose 9x9 window luma sd is under 1.5 (a flat single-colour fill)
  hue_sd     mean 9x9 window standard deviation of the chroma (r-g, g-b), i.e. colour (not light) variation
  jump%      share of horizontal+vertical neighbour steps on land with any channel jumping more than 24
Prints `name land% colours tex locsd flat% hue_sd jump%`. Asserts nothing; a positive control is a frame that differs.
"""
import sys
import numpy as np
from PIL import Image
from scipy import ndimage

X0, X1, Y0, Y1 = 372, 1318, 118, 848


def measure(path):
    a = np.asarray(Image.open(path).convert("RGB"), dtype=np.float64)[Y0:Y1, X0:X1]
    r, g, b = a[..., 0], a[..., 1], a[..., 2]
    water = (b - r) > 20
    land = ~ndimage.binary_dilation(water, iterations=2)
    n = land.sum()
    if n < 1000:
        return None
    luma = 0.299 * r + 0.587 * g + 0.114 * b
    q = (a // 16).astype(np.int32)
    key = q[..., 0] * 256 + q[..., 1] * 16 + q[..., 2]
    colours = len(np.unique(key[land])) / n * 10000
    lap = np.abs(ndimage.laplace(luma))
    inner = ndimage.binary_erosion(land, iterations=1)
    tex = lap[inner].mean()
    def wsd(x):
        m = ndimage.uniform_filter(x, 9)
        m2 = ndimage.uniform_filter(x * x, 9)
        return np.sqrt(np.maximum(m2 - m * m, 0))
    sd = wsd(luma)
    inner4 = ndimage.binary_erosion(land, iterations=4)
    locsd = sd[inner4].mean()
    flat = (sd[inner4] < 1.5).mean() * 100
    hue = (wsd(r - g) + wsd(g - b)) * 0.5
    hue_sd = hue[inner4].mean()
    dx = np.abs(np.diff(a, axis=1)).max(axis=2) > 24
    dy = np.abs(np.diff(a, axis=0)).max(axis=2) > 24
    lx = land[:, 1:] & land[:, :-1]
    ly = land[1:, :] & land[:-1, :]
    jump = (dx[lx].sum() + dy[ly].sum()) / max(lx.sum() + ly.sum(), 1) * 100
    return land.mean() * 100, colours, tex, locsd, flat, hue_sd, jump


if __name__ == "__main__":
    print("name land% colours/10k tex locsd flat% hue_sd jump%")
    for p in sys.argv[1:]:
        m = measure(p)
        name = p.replace("\\", "/").split("/")[-1].rsplit(".", 1)[0]
        print(name, "too little land" if m is None else " ".join(f"{v:.2f}" for v in m))
