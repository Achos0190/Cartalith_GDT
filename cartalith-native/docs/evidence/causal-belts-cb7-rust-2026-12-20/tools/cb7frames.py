"""CB-7's frames on the Rust's dumps (`mrb_belts`, `MRB_FIELDS`, `MRB_STAGES`): the finished world of the rock-blind arm
(`c0+sh`) and the CB-7 arm (`c0+sh+rk`), side by side, written to this evidence folder's `frames/`.

    py -3.11 -I cb7frames.py <fields> rock <world>_s<seed> [y,x]   # frames/rock_<world>_s<seed>.jpg
    py -3.11 -I cb7frames.py <fields> zones <world>_s<seed> y0,y1,x0,x1   # frames/zones_<world>_s<seed>.jpg
    py -3.11 -I cb7frames.py <fields> crop <world>_s<seed> y0,y1,x0,x1 <name>   # frames/<name>.jpg

`rock`: four columns (rock-blind hillshade, CB-7 hillshade, rock-blind rock, CB-7 rock) and two rows: the whole map
(every 2nd cell) and a quarter-width window (x4) at `y,x` (default: the window with the most fold relief on the CB-7
arm, `frames.busiest`). Hillshade of the finished height (`.height.f32`, metres over the world's sea), lit from the
north-west; the rock is the finished world's rock map (`.rock.u8`, `geology::Rock` codes) over it on land: granite red,
gneiss grey, schist green, limestone cream, sandstone tan, shale purple, the rest pale. `zones`: the zone map of each
arm in the box, at 3x (zone 3 red, the fold belt purple, the internal zone green, the basin blue-grey, the core grey,
the forearc pink, the foreland tan, sea blue): the warp's edge (Ruling LA (ai)) against the rock-blind arm's. `crop`:
the box at 3x, three columns (rock-blind hillshade, CB-7 hillshade, CB-7 rock), the CB-7 arm's core edge (zone 4) and
schist band's outer edge drawn in black on its rock.
Must never: write anywhere but this folder's `frames/`, or be read as engine code.
"""
import json
import os
import sys

import numpy as np
from PIL import Image
from scipy import ndimage as ndi

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, "..", "frames"))
ARMS = ("c0+sh", "c0+sh+rk")
PAL = {0: (205, 120, 120), 1: (110, 110, 110), 2: (120, 150, 125), 7: (225, 225, 190), 8: (225, 175, 105), 9: (110, 95, 140)}
ZPAL = {0: (235, 235, 225), 1: (215, 190, 140), 2: (150, 120, 190), 3: (210, 80, 70), 4: (120, 120, 120), 6: (150, 165, 185),
        7: (240, 170, 200), 8: (60, 60, 110), 9: (120, 170, 120)}
SEA = (40, 70, 140)


def load(d, stem):
    js = json.load(open(f"{d}/{stem}.json"))
    sh = (js["gh"], js["gw"])
    h = (np.fromfile(f"{d}/{stem}.height.f32", "<f4").reshape(sh).astype(float) - js["sea"]) * js["mpu"]
    rk = np.fromfile(f"{d}/{stem}.rock.u8", np.uint8).reshape(sh)
    return js, h, rk


def shade(h, c_km):
    dy, dx = np.gradient(h, c_km * 1000)
    s = np.clip(0.55 + 3.0 * (-dx * 0.7071 - dy * 0.7071) / np.sqrt(1 + dx * dx + dy * dy), 0, 1)
    g = np.stack([s] * 3, -1) * 255
    return g


def tiles(h, rk, c_km, sub):
    g = shade(h[sub], c_km)
    t = g.copy()
    land = h[sub] >= 0
    for code, col in PAL.items():
        m = land & (rk[sub] == code)
        t[m] = 0.45 * t[m] + 0.55 * np.array(col, float)
    other = land & ~np.isin(rk[sub], list(PAL))
    t[other] = 0.6 * t[other] + 0.4 * 235
    g[~land] = t[~land] = SEA
    return g, t


def pad(a):
    return np.pad(a, ((3, 3), (3, 3), (0, 0)), constant_values=255)


def rock(d, world, at=None):
    A = {a: load(d, f"{world}_{a}") for a in ARMS}
    js = A[ARMS[1]][0]
    gh, gw, c = js["gh"], js["gw"], js["frame"][2]
    if at:
        y, x = (int(v) for v in at.split(","))
    else:
        fold = np.fromfile(f"{d}/{world}_{ARMS[1]}.fold.f32", "<f4").reshape(gh, gw)
        hh, ww = gh // 4, gw // 4
        s = ndi.uniform_filter(np.maximum(fold, 0).astype(float), (hh, ww), mode="constant")
        y, x = np.unravel_index(int(s.argmax()), s.shape)
        y, x = int(np.clip(y - hh // 2, 0, gh - hh)), int(np.clip(x - ww // 2, 0, gw - ww))
    rows = []
    for sub, k in (((slice(None, None, 2), slice(None, None, 2)), 2), ((slice(y, y + gh // 4), slice(x, x + gw // 4)), 1)):
        cols = [tiles(A[a][1], A[a][2], c * k, sub) for a in ARMS]
        row = np.concatenate([pad(cols[0][0]), pad(cols[1][0]), pad(cols[0][1]), pad(cols[1][1])], 1)
        if k == 1:
            row = np.asarray(Image.fromarray(row.astype(np.uint8)).resize((row.shape[1] * 2, row.shape[0] * 2), Image.BILINEAR))
        rows.append(row.astype(np.uint8))
    wmax = max(r.shape[1] for r in rows)
    rows = [np.pad(r, ((0, 0), (0, wmax - r.shape[1]), (0, 0)), constant_values=255) for r in rows]
    name = f"rock_{world}.jpg"
    Image.fromarray(np.concatenate(rows, 0)).save(f"{OUT}/{name}", quality=82)
    print(f"frames/{name}: columns blind, CB-7 (hillshade), blind, CB-7 (rock); x4 window at row {y}, column {x}", flush=True)


def zones(d, world, box):
    y0, y1, x0, x1 = (int(v) for v in box.split(","))
    out = []
    for a in ARMS:
        js = json.load(open(f"{d}/{world}_{a}.json"))
        sh = (js["gh"], js["gw"])
        z = np.fromfile(f"{d}/{world}_{a}.zone.u8", np.uint8).reshape(sh)[y0:y1, x0:x1]
        s3 = np.fromfile(f"{d}/{world}_{a}.s3.f32", "<f4").reshape(sh)[y0:y1, x0:x1]
        rgb = np.full(z.shape + (3,), 255, np.uint8)
        for k, col in ZPAL.items():
            rgb[z == k] = col
        rgb[s3 < 0] = SEA
        out.append(pad(rgb))
    im = np.concatenate(out, 1)
    name = f"zones_{world}.jpg"
    Image.fromarray(im).resize((im.shape[1] * 3, im.shape[0] * 3), Image.NEAREST).save(f"{OUT}/{name}", quality=85)
    print(f"frames/{name}: zones, rock-blind then CB-7, box {box}", flush=True)


def crop(d, world, box, name):
    y0, y1, x0, x1 = (int(v) for v in box.split(","))
    sub = (slice(y0, y1), slice(x0, x1))
    A = {a: load(d, f"{world}_{a}") for a in ARMS}
    c = A[ARMS[1]][0]["frame"][2]
    gb, _ = tiles(A[ARMS[0]][1], A[ARMS[0]][2], c, sub)
    gr, tr = tiles(A[ARMS[1]][1], A[ARMS[1]][2], c, sub)
    js = A[ARMS[1]][0]
    rd = lambda e: np.fromfile(f"{d}/{world}_{ARMS[1]}.{e}", np.uint8).reshape(js["gh"], js["gw"])[sub]  # noqa: E731
    for m in (rd("zone.u8") == 4, rd("band.u8") == 1):
        tr[m ^ ndi.binary_erosion(m)] = 0
    im = np.concatenate([pad(gb), pad(gr), pad(tr)], 1).astype(np.uint8)
    Image.fromarray(im).resize((im.shape[1] * 3, im.shape[0] * 3), Image.BILINEAR).save(f"{OUT}/{name}.jpg", quality=85)
    print(f"frames/{name}.jpg: rock-blind, CB-7 hillshade, CB-7 rock with the core and band edges, box {box}", flush=True)


if __name__ == "__main__":
    d, cmd, world, *rest = sys.argv[1:]
    {"rock": rock, "zones": zones, "crop": crop}[cmd](d, world, *rest)
