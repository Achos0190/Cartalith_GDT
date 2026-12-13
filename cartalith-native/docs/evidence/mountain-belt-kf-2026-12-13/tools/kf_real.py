"""Real relief for Ruling KF's owner sheets, at the same scale as the `mrb_belts` harness's 950 x 730 frames: a window
centred on the Himalaya and Tibet (the study's `himalaya` window's centre, 28.0 N 84.6 E, moved 2.5 deg north at the
widest scales so Tibet is in view) as wide as the port's frame at x1, x4 and x16 of a 3 200 km region (3 200, 800 and
200 km) and of the planet (the whole planet, 10 019 and 2 505 km). Terrain Tiles (Mapzen / AWS Open Data, terrarium
PNG; fetched with the mountain-belt study's `fetch.py`, not committed), resampled and drawn with the study's one
renderer (`dem.render`: hillshade and hypsometric tint), so every real picture is drawn alike.

Usage: python -I kf_real.py <dl_dir> <out_dir>   (fetches what is missing, then writes real_<scale>.png)"""
import os, subprocess, sys, math
HERE = os.path.dirname(os.path.abspath(__file__))
STUDY = os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools")
dl, out = sys.argv[1], sys.argv[2]
os.environ["MBS_DL"] = dl
sys.path.insert(0, STUDY)
import numpy as np
from PIL import Image
import dem

W, H = 950, 730
# name -> (width km, centre lat, centre lon, zoom)
VIEWS = {
    "r3200_x1": (3200.0, 30.5, 84.6, 6),
    "r3200_x4": (800.0, 28.0, 84.6, 8),
    "r3200_x16": (200.0, 28.3, 84.9, 10),
    "planet_x4": (40075.0 / 4, 30.5, 84.6, 4),
    "planet_x16": (40075.0 / 16, 30.5, 84.6, 6),
}
os.makedirs(out, exist_ok=True)
for name, (w, la, lo, z) in VIEWS.items():
    h = w * H / W
    dlat = h / 2 / 111.32
    dlon = w / 2 / (111.32 * math.cos(math.radians(min(abs(la) + dlat, 80))))
    subprocess.run([sys.executable, "-I", os.path.join(STUDY, "fetch.py"), dl, str(z), str(la - dlat), str(la + dlat),
                    str(lo - dlon), str(lo + dlon)], check=True)
    a = dem.window(la, lo, w_km=w, h_km=h, res=w / W, z=z)
    Image.fromarray(dem.render(a, w / W)).save(os.path.join(out, f"real_{name}.png"))
    print(name, a.shape, float(np.nanmin(a)), float(np.nanmax(a)))
subprocess.run([sys.executable, "-I", os.path.join(STUDY, "fetch.py"), dl, "3", "-85", "85", "-180", "179.9"], check=True)
p = dem.planet()
img = Image.fromarray(dem.render(p, 40075 / 2048, wrap=True)).resize((W, W // 2))
frame = Image.new("RGB", (W, H), (255, 255, 255))
frame.paste(img, (0, (H - W // 2) // 2))
frame.save(os.path.join(out, "real_planet_x1.png"))
print("planet", p.shape)
