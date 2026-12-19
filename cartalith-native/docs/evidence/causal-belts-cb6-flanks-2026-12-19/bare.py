"""Real flanks without folds, read by `flank.py`'s code (study section 11.9, O9; Ruling KS (e)).

    python bare.py fetch            # Terrain Tiles z8 for the six belts of `belts.REAL` and the bare flanks below
    python bare.py make <dir>       # resample each to the 800 x 512 km grid (0.390625 km), save real_<name>.npy and a sheet

The six belts are the study's windows (north up). The bare flanks are new windows turned so x runs along strike and the
rows run from the sea side inland, so one window holds a long stretch of one flank. `dem.window`'s `rot` turns the
x axis to bearing 90 - rot degrees: 125 puts x on 325 degrees (north-west) and the rows on 55 degrees (inland).
Nothing here sends anything but tile requests to the public Terrain Tiles bucket.
"""
import math
import os
import subprocess
import sys

import numpy as np
from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
TOOLS = os.path.join(HERE, "..", "mountain-belt-study-2026-12-13", "tools")
sys.path.insert(0, TOOLS)
import belts  # noqa: E402
import dem  # noqa: E402

# name: (lat, lon, rot). Centres placed near the main divide from memory and checked on the sheets.
BARE = {
    # Peru's Pacific side, Huacho to Nazca: the Western Cordillera's coastal batholith and volcanics, no fold train
    # on the Pacific slope (the Maranon fold belt lies east of the divide).
    "peru_pacific": (-12.6, -75.8, 125.0),
    # The Sierra Nevada's west side, Kern to Feather: a tilted granite block, no folds.
    "sierra_west": (37.75, -119.25, 125.0),
    # Central Chile's Andean flank, Aconcagua to Biobio: a volcanic arc facing the Central Valley (rows run east).
    "chile_central": (-34.8, -70.3, 90.0),
}
W_KM, H_KM, RES = 800.0, 512.0, 800.0 / 2048


def corners(lat0, lon0, rot):
    """The window's four corners as (lat, lon), `dem.window`'s own arithmetic."""
    c, s = math.cos(math.radians(rot)), math.sin(math.radians(rot))
    out = []
    for X in (-W_KM / 2, W_KM / 2):
        for Y in (-H_KM / 2, H_KM / 2):
            E, N = X * c + Y * s, X * s - Y * c
            la = lat0 + N / 111.32
            out.append((la, lon0 + E / (111.32 * math.cos(math.radians(la)))))
    return out


def windows():
    """Every window: the six study belts north up, then the bare flanks."""
    for name, (la, lo, z) in belts.REAL.items():
        yield name, la, lo, 0.0
    for name, (la, lo, rot) in BARE.items():
        yield name, la, lo, rot


def fetch():
    for name, la, lo, rot in windows():
        cs = corners(la, lo, rot)
        lats, lons = [p[0] for p in cs], [p[1] for p in cs]
        subprocess.run([sys.executable, "-I", os.path.join(TOOLS, "fetch.py"), dem.DL, "8", str(min(lats) - 0.3), str(max(lats) + 0.3),
                        str(min(lons) - 0.3), str(max(lons) + 0.3)], check=True)


def make(out):
    """Each window as real_<name>.npy (the name `flank.real` reads) and a sheet with a 32-cell grid of the 1.5625 km
    cells `flank.py` reads, for placing the front and the divide by hand."""
    for name, la, lo, rot in windows():
        h = dem.window(la, lo, z=8, rot=rot)
        np.save(os.path.join(out, f"real_{name}.npy"), h)
        img = Image.fromarray(dem.render(h, RES)).resize((1024, 655))
        d = ImageDraw.Draw(img)
        for k in range(0, 512, 32):      # coarse cells: 4 fine cells each, so 2 sheet px each
            d.line([(k * 2, 0), (k * 2, 655)], fill=(255, 0, 0) if k % 128 == 0 else (90, 90, 90))
            d.text((k * 2 + 2, 2), str(k), fill=(255, 255, 0))
        for k in range(0, 328, 32):
            d.line([(0, k * 2), (1024, k * 2)], fill=(255, 0, 0) if k % 128 == 0 else (90, 90, 90))
            d.text((2, k * 2 + 2), str(k), fill=(255, 255, 0))
        img.save(os.path.join(out, f"grid_{name}.png"))
        print(name, h.shape, float(np.nanmin(h)), float(np.nanmax(h)), float(np.isnan(h).mean()), flush=True)


if __name__ == "__main__":
    fetch() if sys.argv[1] == "fetch" else make(sys.argv[2])
