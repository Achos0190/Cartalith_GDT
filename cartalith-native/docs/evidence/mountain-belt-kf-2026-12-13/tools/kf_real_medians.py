"""Land heights of real 3 200 x 2 048 km windows centred on the study's six belts (`belts.REAL`'s centres), for bar
B13's land median at 3 200 km: the port's windows are centred on a converging margin (BR-1's `window_centre`), so
their real counterparts are windows centred on a belt. Land is relief above 0 m (Terrain Tiles at z6, fetched with
the study's `fetch.py`, not committed). Usage: python -I kf_real_medians.py <dl_dir>"""
import os, subprocess, sys, math
HERE = os.path.dirname(os.path.abspath(__file__))
STUDY = os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools")
os.environ["MBS_DL"] = sys.argv[1]
sys.path.insert(0, STUDY)
import numpy as np
import dem, belts
W, H, Z = 3200.0, 2048.0, 6
for name, (la, lo, _) in belts.REAL.items():
    dlat = H / 2 / 111.32
    dlon = W / 2 / (111.32 * math.cos(math.radians(min(abs(la) + dlat, 80))))
    subprocess.run([sys.executable, "-I", os.path.join(STUDY, "fetch.py"), sys.argv[1], str(Z), str(la - dlat), str(la + dlat),
                    str(lo - dlon), str(lo + dlon)], check=True, capture_output=True)
    a = dem.window(la, lo, w_km=W, h_km=H, res=W / 2048, z=Z)
    land = a[np.isfinite(a) & (a > 0)]
    q = np.percentile(land, [10, 50, 90, 99])
    print(f"{name}: land {land.size / a.size:.3f}, land m p10 {q[0]:.0f} p50 {q[1]:.0f} p90 {q[2]:.0f} p99 {q[3]:.0f}")
