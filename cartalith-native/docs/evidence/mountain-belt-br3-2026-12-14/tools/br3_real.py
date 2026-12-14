"""Real relief for BR-3's owner sheets, at the scale of the `mrb_belts` harness's 950 x 730 frames: the Zagros (Fars)
and the Appalachian Valley and Ridge, the two fold belts the brief names, centred on the mountain-belt study's own
windows (`belts.py`: Zagros 28.9 N 52.8 E, Valley and Ridge 40.4 N 77.6 W), as wide as the port's frames at x1, x4 and
x16 of a 3 200 km window (3 200, 800, 200 km), of a 1 600 km window (1 600, 400, 100 km) and of an 800 km window
(800, 200, 50 km). Terrain Tiles (Mapzen / AWS
Open Data, terrarium PNG; fetched with the study's `fetch.py`, not committed), resampled and drawn with the study's one
renderer (`dem.render`: hillshade and hypsometric tint), so every real picture is drawn alike (Ruling KF's
`kf_real.py`, re-pointed).

Usage: python -I br3_real.py <dl_dir> <out_dir>   (fetches what is missing, then writes real_<belt>_<width>.png)"""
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
BELTS = {"zagros": (28.9, 52.8), "valley_ridge": (40.4, -77.6)}
# width km -> zoom
WIDTHS = {3200: 6, 1600: 7, 800: 8, 400: 9, 200: 10, 100: 10, 50: 11}
os.makedirs(out, exist_ok=True)
for belt, (la, lo) in BELTS.items():
    for w, z in WIDTHS.items():
        h = w * H / W
        dlat = h / 2 / 111.32
        dlon = w / 2 / (111.32 * math.cos(math.radians(min(abs(la) + dlat, 80))))
        subprocess.run([sys.executable, "-I", os.path.join(STUDY, "fetch.py"), dl, str(z), str(la - dlat), str(la + dlat),
                        str(lo - dlon), str(lo + dlon)], check=True)
        a = dem.window(la, lo, w_km=w, h_km=h, res=w / W, z=z)
        Image.fromarray(dem.render(a, w / W)).save(os.path.join(out, f"real_{belt}_{w}.png"))
        print(belt, w, a.shape, float(np.nanmin(a)), float(np.nanmax(a)), flush=True)
