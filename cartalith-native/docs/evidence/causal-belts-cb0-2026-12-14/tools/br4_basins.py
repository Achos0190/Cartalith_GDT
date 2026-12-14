"""Copied from the parked branch `br4-drainage` (`fc4aa26d`, `docs/evidence/mountain-belt-br4-2026-12-14/tools/`) as
`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.5 asks (bar CB-R4); the code is unchanged. CB-0 reads its closed basins, lakes
and front crossings on arms f1 (before) and c0 (after); the gap measures stay unread (no `.gaps.json`).

BR-4: list the closed basins over 25 km^2 that touch a belt zone on one `mrb_belts` field dump (`MRB_FIELDS`), with
area, depth, spill height, lake and river share, centre and zones, using `br4_measure.py`'s fill and zone list.
Usage: python -I br4_basins.py <fields_dir> <stem>"""
import json, os, sys
import numpy as np
from scipy import ndimage as ndi
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import br4_measure as M
d, stem = sys.argv[1], sys.argv[2]
js = json.load(open(os.path.join(d, stem + ".json")))
gw, gh, km, sea, mpu = js["gw"], js["gh"], js["km"], js["sea"], js["mpu"]
cell = km / gw
h = np.fromfile(os.path.join(d, stem + ".height.f32"), "<f4").reshape(gh, gw).astype(np.float64)
z = np.fromfile(os.path.join(d, stem + ".zone.u8"), np.uint8).reshape(gh, gw)
w = np.fromfile(os.path.join(d, stem + ".water.u8"), np.uint8).reshape(gh, gw)
r = np.fromfile(os.path.join(d, stem + ".river.u8"), np.uint8).reshape(gh, gw)
f = M.fill(h, sea)
dep = (f - h) > 1e-7
lab, n = ndi.label(dep, structure=np.ones((3, 3)))
inb = np.isin(z, M.BELT)
names = {0:"none",1:"fbasin",2:"fold",3:"arch",4:"core",5:"plat",6:"retro",9:"intern"}
rows = []
for k in range(1, n + 1):
    m = lab == k
    a = m.sum() * cell * cell
    if a <= 25 or not (m & inb).any():
        continue
    zs = np.bincount(z[m], minlength=10)
    zt = ",".join(f"{names.get(i,i)}:{c}" for i, c in enumerate(zs) if c)
    depth = ((f - h)[m]).max() * mpu
    lake = (w[m] == 2).mean()
    ys, xs = np.nonzero(m)
    elev = (f[m].max() - sea) * mpu
    rows.append((a, depth, lake, elev, int(ys.mean()), int(xs.mean()), zt, (r[m] > 0).mean()))
rows.sort(reverse=True)
print(f"{stem}: {len(rows)} basins >25 km2 in belt; mpu={mpu:.0f}")
for a, dp, lk, el, y, x, zt, rv in rows:
    print(f"  {a:8.0f} km2 depth {dp:6.0f} m spill {el:6.0f} m lake {lk:.2f} river {rv:.2f} at y{y} x{x}  {zt}")
