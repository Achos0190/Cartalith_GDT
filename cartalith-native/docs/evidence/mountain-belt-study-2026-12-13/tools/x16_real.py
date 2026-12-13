"""x16 (50 km) texture of the real belts at z11: crest spacing of the 1.5 km residual (valleys and spurs)."""
import sys, os, json, numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dem, measure
res = 50.0 / 950
for name, la, lo in (("zagros_whaleback", 28.7473, 53.3021), ("himalaya_ganesh", 28.3324, 84.9062)):
    h = dem.window(la, lo, w_km=50.0, h_km=50.0 * 730 / 950, res=res, z=11).astype(float)
    r = measure.residual(h, res, 1.5)
    th, coh = measure.orientation(r, res, 2.0)
    mask = np.ones_like(h, bool)
    sp, counts = measure.cross_strike(r, th, coh, mask, res, half_km=5.0, grid_km=1.0)
    print(name, json.dumps(dict(spacing_med_km=float(np.median(sp)), p25=float(np.percentile(sp, 25)), p75=float(np.percentile(sp, 75)),
                                 coherence_med=float(np.median(coh)), stations=len(counts))))
