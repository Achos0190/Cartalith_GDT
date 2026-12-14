"""Land medians of real belt-centred windows at a given size, for bar B13c (MOUNTAIN_BELT_REALISM_STUDY.md section 11.5:
"B13c's 800 km span is an open number ... CB-3 re-derives it with kf_real_medians.py before it is a bar"). The KF
evidence's `kf_real_medians.py` (3 200 x 2 048 km at zoom 6), with the window and the zoom as arguments: the six belts
of the study's `belts.REAL`, each window centred on the belt, north up, land = relief above 0 m in Terrain Tiles
(terrarium), fetched with the study's `fetch.py` into <dl_dir> (not committed). The 800 km window is the port's region
(800 x 512 km on 2 048 cells, zoom 8 as the study's own real windows).
Usage: python -I cb3_real_medians.py <dl_dir> <w_km> <h_km> <zoom>"""
import os, subprocess, sys, math
HERE = os.path.dirname(os.path.abspath(__file__))
STUDY = os.path.join(HERE, "..", "..", "mountain-belt-study-2026-12-13", "tools")
os.environ["MBS_DL"] = sys.argv[1]
sys.path.insert(0, STUDY)
import numpy as np
import dem, belts
W, H, Z = float(sys.argv[2]), float(sys.argv[3]), int(sys.argv[4])
meds = []
for name, (la, lo, _) in belts.REAL.items():
    dlat = H / 2 / 111.32
    dlon = W / 2 / (111.32 * math.cos(math.radians(min(abs(la) + dlat, 80))))
    subprocess.run([sys.executable, "-I", os.path.join(STUDY, "fetch.py"), sys.argv[1], str(Z), str(la - dlat), str(la + dlat),
                    str(lo - dlon), str(lo + dlon)], check=True, capture_output=True)
    a = dem.window(la, lo, w_km=W, h_km=H, res=W / 2048, z=Z)
    land = a[np.isfinite(a) & (a > 0)]
    q = np.percentile(land, [10, 50, 90, 99])
    meds.append(q[1])
    print(f"{name}: land {land.size / a.size:.3f}, land m p10 {q[0]:.0f} p50 {q[1]:.0f} p90 {q[2]:.0f} p99 {q[3]:.0f}")
print(f"span {W:.0f} x {H:.0f} km z{Z}: land median {min(meds):.0f}-{max(meds):.0f} m")
