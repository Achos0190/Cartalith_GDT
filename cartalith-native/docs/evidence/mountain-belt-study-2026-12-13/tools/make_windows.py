"""Resample every real belt window (belts.REAL) from the fetched tiles onto the port's 800 x 512 km region grid
(0.390625 km/cell) and save it as real_<name>.npy plus its hillshade PNG. Usage: python -I make_windows.py <out_dir>"""
import sys, os, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem, belts
from PIL import Image
out = sys.argv[1]
for name, (la, lo, z) in belts.REAL.items():
    h = dem.window(la, lo, z=z)
    np.save(os.path.join(out, f"real_{name}.npy"), h)
    Image.fromarray(dem.render(h, 800 / 2048)).save(os.path.join(out, f"real_{name}.png"))
    print(name, h.shape, np.nanmin(h), np.nanmax(h), np.isnan(h).mean())
p = dem.planet()
np.save(os.path.join(out, "real_planet.npy"), p)
Image.fromarray(dem.render(p, 40075 / 2048, wrap=True)).save(os.path.join(out, "real_planet.png"))
print("planet", p.shape, np.nanmin(p), np.nanmax(p), np.isnan(p).mean())
