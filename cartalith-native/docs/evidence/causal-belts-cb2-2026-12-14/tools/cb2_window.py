"""CB-C4 (a), kilometres only: the same 3 200 km window at 1 024 and 2 048 cells (`mrb_belts`' `region3200h` and
`region3200`, the c0 arm's `.env.f32` dumps and their `frame` [x0_km, y0_km, cell_km]). The 2 048-cell envelope is
read at each 1 024-cell centre's planet km (bilinear on the cell centres); bar: RMS of the difference at most 25 m,
over the cells where either grid draws a belt. Also printed: the envelope's land-share and mean where drawn, both grids.

Usage: python -I cb2_window.py <fields_2048> <fields_1024> <seed> [<seed> ...]"""
import json, sys
import numpy as np
from scipy import ndimage as ndi


def load(d, stem):
    m = json.load(open(f"{d}/{stem}.json"))
    e = np.fromfile(f"{d}/{stem}.env.f32", np.float32).reshape(m["gh"], m["gw"]).astype(float)
    return m, e


for seed in sys.argv[3:]:
    mf, ef = load(sys.argv[1], f"region3200_s{seed}_c0")
    mh, eh = load(sys.argv[2], f"region3200h_s{seed}_c0")
    (fx, fy, fc), (hx, hy, hc) = mf["frame"], mh["frame"]
    ys, xs = np.mgrid[0:mh["gh"], 0:mh["gw"]]
    kx, ky = hx + (xs + 0.5) * hc, hy + (ys + 0.5) * hc
    # The 2 048 grid's cell coordinates of those km (cell centres at integers).
    cx, cy = (kx - fx) / fc - 0.5, (ky - fy) / fc - 0.5
    inside = (cx >= 0) & (cy >= 0) & (cx <= mf["gw"] - 1) & (cy <= mf["gh"] - 1)
    at = ndi.map_coordinates(ef, [cy[inside], cx[inside]], order=1)
    own = eh[inside]
    drawn = (at > 0) | (own > 0)
    d = own[drawn] - at[drawn]
    print(f"s{seed}: frames {mf['frame']} / {mh['frame']}; cells compared {drawn.sum()}; "
          f"RMS {np.sqrt((d ** 2).mean()):.1f} m, mean {d.mean():+.1f} m; "
          f"drawn share {np.mean(ef > 0):.4f} / {np.mean(eh > 0):.4f}; max {ef.max():.0f} / {eh.max():.0f} m")
