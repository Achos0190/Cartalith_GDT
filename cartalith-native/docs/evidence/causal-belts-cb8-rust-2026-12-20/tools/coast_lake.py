"""Measurements for this lane (README section 13), on mrb_belts dumps (MRB_STAGES): stage 5 (`s5`) against CB-8 (`s7`),
metres over the relief stage's sea. Not engine code.
  m.py coast <dir> <stem> [y x]   land 15-20 km from a zone cut over 50 m; coastal ground at the floor; a cell pair's step
  m.py lake <dir> <stem>          finished-world lake cells and the largest lake (8-connected)
  shade3(stem, y0, y1, x0, x1, png, 'dir:field', ...)   hillshade columns with the zone edge (cyan) and the 20 km line
                                  (red); `height` columns tint the finished world's lakes (import the module to call it)
`coast` counts: `d15_20_cut50`, land 15-20 km from every zone cut over 50 m; `coast_moved_by_deep_sea`, moved land
8-adjacent to an ocean cell deeper than 200 m (the ocean: below-sea components touching the map edge), and its cut's
p50 and p99; `pair`, the step between (y, x) and (y + 1, x) on stage 5 and on CB-8's surface.
"""
import json, sys
import numpy as np
from scipy import ndimage as ndi
GH, GW = 1311, 2048
def ld(d, s, n, t="<f4"): return np.fromfile(f"{d}/{s}.{n}", t).reshape(GH, GW)
def km(s): return float(s.split("region")[1].split("_")[0]) / GW
def coast(d, s, y=None, x=None):
    c = km(s)
    z = ld(d, s, "zone.u8", np.uint8)
    D = ndi.distance_transform_edt(z == 0) * c
    s5, s7 = ld(d, s, "s5.f32").astype(float), ld(d, s, "s7.f32").astype(float)
    cut = s5 - s7
    land = s5 >= 0
    sea = s5 < 0
    lab, n = ndi.label(sea)
    edge_ids = set(np.unique(np.concatenate([lab[0], lab[-1], lab[:, 0], lab[:, -1]]))) - {0}
    ocean = np.isin(lab, list(edge_ids))
    beside = ndi.binary_dilation(ocean, np.ones((3, 3))) & land & (cut != 0)
    deep = ndi.minimum_filter(np.where(ocean, s5, 0.0), 3) < -200
    out = dict(stem=s, d15_20_cut50=int((land & (D >= 15) & (D < 20) & (cut > 50)).sum()),
               coast_moved=int(beside.sum()), coast_moved_by_deep_sea=int((beside & deep).sum()),
               coast_cut_p50_p99_by_deep=[round(float(v), 1) for v in np.percentile(cut[beside & deep], (50, 99))] if (beside & deep).any() else None,
               coast_at_floor=int((beside & (np.abs(s7 - 10.0) < 0.05)).sum()))
    if y is not None:
        y, x = int(y), int(x)
        out["pair"] = dict(at=[y, x], s5=[round(float(s5[y, x]), 1), round(float(s5[y + 1, x]), 1)], s7=[round(float(s7[y, x]), 1), round(float(s7[y + 1, x]), 1)],
                           step=round(float(abs(s7[y, x] - s7[y + 1, x])), 1), s5_step=round(float(abs(s5[y, x] - s5[y + 1, x])), 1), D=round(float(D[y, x]), 1))
    print(json.dumps(out), flush=True)
def lake(d, s):
    c = km(s)
    w = ld(d, s, "water.u8", np.uint8)
    lab, n = ndi.label(w == 2, structure=np.ones((3, 3)))
    sizes = ndi.sum(np.ones(w.shape), lab, range(1, n + 1)) if n else np.array([0])
    k = int(np.argmax(sizes)) + 1
    ys, xs = np.nonzero(lab == k)
    print(json.dumps(dict(stem=s, dir=d, lake_cells=int((w == 2).sum()), lakes=int(n), largest_cells=int(sizes.max()), largest_km2=round(float(sizes.max() * c * c)),
                          largest_rows=[int(ys.min()), int(ys.max())] if n else None, largest_cols=[int(xs.min()), int(xs.max())] if n else None)), flush=True)
if __name__ == "__main__":
    {"coast": coast, "lake": lake}[sys.argv[1]](*sys.argv[2:])
def shade3(stem, y0, y1, x0, x1, png, *cols):
    """Hillshade columns `dir:field` (field `s5.f32`, `s7.f32` or `height` for the finished world), zone edge cyan,
    20 km line red, sea blue."""
    from PIL import Image
    y0, y1, x0, x1 = int(y0), int(y1), int(x0), int(x1)
    c = km(stem)
    out = []
    for spec in cols:
        d, f = spec.rsplit(":", 1)
        z = ld(d, stem, "zone.u8", np.uint8)
        D = ndi.distance_transform_edt(z == 0) * c
        if f == "height":
            j = json.load(open(f"{d}/{stem}.json"))
            h = (ld(d, stem, "height.f32").astype(float) - j["sea"]) * j["mpu"]
        else:
            h = ld(d, stem, f).astype(float)
        gy, gx = np.gradient(h, c * 1000)
        slope = np.arctan(np.hypot(gx, gy) * 3)
        asp = np.arctan2(-gx, gy)
        az, alt = np.radians(315), np.radians(45)
        v = np.clip(np.sin(alt) * np.cos(slope) + np.cos(alt) * np.sin(slope) * np.cos(az - asp), 0, 1)[y0:y1, x0:x1]
        rgb = np.stack([v * 235, v * 225, v * 205], -1)
        sm = (h <= 0)[y0:y1, x0:x1]
        rgb[sm] = rgb[sm] * 0.45 + np.array([40, 70, 120]) * 0.55
        if f == "height":   # the finished world's lakes (build_water_bodies class 2), bright blue
            lk = (ld(d, stem, "water.u8", np.uint8) == 2)[y0:y1, x0:x1]
            rgb[lk] = rgb[lk] * 0.3 + np.array([60, 140, 235]) * 0.7
        Dc = D[y0:y1, x0:x1]
        rgb[(Dc >= 20) & (ndi.minimum_filter(Dc, 3) < 20)] = (230, 40, 40)
        rgb[(Dc > 0) & (ndi.minimum_filter(Dc, 3) == 0)] = (40, 220, 230)
        out += [rgb, np.full((y1 - y0, 6, 3), 255.0)]
    Image.fromarray(np.concatenate(out[:-1], 1).astype(np.uint8)).save(png, quality=92)
    print("wrote", png)
