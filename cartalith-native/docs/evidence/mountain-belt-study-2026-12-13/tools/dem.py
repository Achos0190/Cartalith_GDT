"""Shared helpers for the mountain-belt study (MOUNTAIN_BELT_REALISM_STUDY.md): read Terrain Tiles (terrarium),
resample real relief onto a km grid the size of the port's region (800 x 512 km at 0.390625 km/cell) or the
port's planet grid (2048 x 1024 equirectangular), read the port's dumped fields, and draw every heightmap with ONE
renderer (hillshade + hypsometric tint), so real and port are judged in the same picture."""
import json, math, os
import numpy as np
from PIL import Image

DL = os.environ.get("MBS_DL", "C:/cw/mbs_scratch/dl")
FIELDS = os.environ.get("MBS_FIELDS", "C:/cw/mbs_scratch/fields")
_cache = {}

def tile(z, x, y):
    k = (z, x, y)
    if k not in _cache:
        p = os.path.join(DL, str(z), f"{x}_{y}.png")
        if not os.path.exists(p):
            _cache[k] = None
        else:
            a = np.asarray(Image.open(p).convert("RGB")).astype(np.float64)
            _cache[k] = (a[..., 0] * 256 + a[..., 1] + a[..., 2] / 256 - 32768).astype(np.float32)
    return _cache[k]

def sample_latlon(lat, lon, z):
    """Bilinear elevation (m) at arrays of lat/lon from zoom-z tiles (Web Mercator)."""
    n = 2 ** z
    lat = np.clip(lat, -85.0, 85.0)
    gx = (lon + 180.0) / 360.0 * n * 256 - 0.5
    r = np.radians(lat)
    gy = (1 - np.log(np.tan(r) + 1 / np.cos(r)) / np.pi) / 2 * n * 256 - 0.5
    x0 = np.floor(gx).astype(np.int64); y0 = np.floor(gy).astype(np.int64)
    tx = gx - x0; ty = gy - y0
    out = np.zeros(lat.shape, np.float64)
    for dx, dy, wgt in ((0, 0, (1 - tx) * (1 - ty)), (1, 0, tx * (1 - ty)), (0, 1, (1 - tx) * ty), (1, 1, tx * ty)):
        px = (x0 + dx) % (n * 256); py = np.clip(y0 + dy, 0, n * 256 - 1)
        tX = px // 256; tY = py // 256
        v = np.full(lat.shape, np.nan)
        for (a, b) in set(zip(tX.ravel().tolist(), tY.ravel().tolist())):
            t = tile(z, a, b)
            m = (tX == a) & (tY == b)
            if t is not None:
                v[m] = t[py[m] % 256, px[m] % 256]
        out += wgt * v
    return out

def window(lat0, lon0, w_km=800.0, h_km=512.0, res=800.0 / 2048, z=8, rot=0.0):
    """A north-up (rot=0) km grid centred on lat0/lon0; rot (deg, clockwise) turns the grid's x axis from east."""
    nx, ny = int(round(w_km / res)), int(round(h_km / res))
    xs = (np.arange(nx) + 0.5) * res - w_km / 2
    ys = (np.arange(ny) + 0.5) * res - h_km / 2
    X, Y = np.meshgrid(xs, ys)
    c, s = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    E = X * c + Y * s          # east km
    N = X * s - Y * c          # north km (row 0 at the top)
    lat = lat0 + N / 111.32
    lon = lon0 + E / (111.32 * np.cos(np.radians(lat)))
    return sample_latlon(lat, lon, z).astype(np.float32)

def planet(nx=2048, ny=1024, z=3):
    lat = 90 - (np.arange(ny) + 0.5) * 180 / ny
    lon = -180 + (np.arange(nx) + 0.5) * 360 / nx
    LO, LA = np.meshgrid(lon, lat)
    return sample_latlon(LA, LO, z).astype(np.float32)

def port(stem):
    """The port's dumped world: (metres grid, meta). Land is (field - sea) * mpu, sea negative the same way."""
    meta = json.load(open(os.path.join(FIELDS, stem + ".json")))
    f = np.fromfile(os.path.join(FIELDS, stem + ".height.f32"), "<f4").reshape(meta["gh"], meta["gw"])
    m = ((f.astype(np.float64) - meta["sea"]) * meta["mpu"]).astype(np.float32)
    return m, meta

def port_field(stem, kind):
    meta = json.load(open(os.path.join(FIELDS, stem + ".json")))
    return np.fromfile(os.path.join(FIELDS, f"{stem}.{kind}.f32"), "<f4").reshape(meta["gh"], meta["gw"])

def render(h, res_km, wrap=False, exag=None, sea=0.0):
    """One renderer for real and port: hypsometric tint by metres + hillshade (sun az 315, alt 40). `exag`
    defaults so a 500 m-per-km slope reads the same at every res."""
    hh = np.nan_to_num(h, nan=-100.0).astype(np.float64)
    pad = "wrap" if wrap else "edge"
    p = np.pad(hh, 1, mode=pad)
    dzdx = (p[1:-1, 2:] - p[1:-1, :-2]) / (2 * res_km * 1000)
    dzdy = (p[2:, 1:-1] - p[:-2, 1:-1]) / (2 * res_km * 1000)
    k = 2.0 if exag is None else exag
    az, alt = math.radians(315), math.radians(40)
    sx, sy, sz = math.sin(az) * math.cos(alt), -math.cos(az) * math.cos(alt), math.sin(alt)
    nxv, nyv, nz = -dzdx * k, dzdy * k, np.ones_like(hh)
    shade = (nxv * sx + nyv * (-sy) + nz * sz) / np.sqrt(nxv ** 2 + nyv ** 2 + 1)
    shade = np.clip(shade, 0, 1)
    stops = [(-6000, (10, 30, 70)), (-200, (40, 80, 140)), (-0.01, (70, 120, 170)), (0, (110, 140, 90)), (300, (140, 165, 100)),
             (1000, (200, 190, 130)), (2000, (170, 130, 90)), (3500, (150, 120, 110)), (4500, (230, 230, 230)), (9000, (255, 255, 255))]
    xs = np.array([s[0] for s in stops], float)
    col = np.stack([np.interp(hh, xs, [s[1][i] for s in stops]) for i in range(3)], -1)
    land = hh > sea
    lum = np.where(land, 0.35 + 0.85 * shade, 0.85 + 0.15 * shade)
    img = np.clip(col * lum[..., None], 0, 255).astype(np.uint8)
    return img
