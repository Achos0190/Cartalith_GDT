"""BR-3's bar table from the measures (`bars_<run>.json` from br3_measure.py, `belt_<run>.json` from BR-2's
br2_measure.py, `coast_<run>.json` from BR-1's coast_metrics.py), per run (r800, r1600, r3200, planet) and arm (k1 =
BR-2's belts, f1 = with the folds). Prints one line per world and arm and the pooled LB-B4.

Usage: python -I br3_summary.py <meas_dir>"""
import json, os, sys
import numpy as np
d = sys.argv[1]
for run in ("r800", "r1600", "r3200", "planet"):
    try:
        bars = json.load(open(os.path.join(d, f"bars_{run}.json")))
        coast = json.load(open(os.path.join(d, f"coast_{run}.json")))
        belt = json.load(open(os.path.join(d, f"belt_{run}.json")))
    except FileNotFoundError:
        continue
    print(f"## {run}")
    pool = {"k1": [], "f1": []}
    for stem in sorted(bars):
        arm = stem.rsplit("_", 1)[1]
        r = bars[stem]
        f = r.get("fold")
        b = belt.get(stem, {})
        coll = b.get("collision", {})
        w, s = coll.get("width", float("nan")), coll.get("slope", float("nan"))
        c = coast.get(stem, {})
        line = f"{stem}: D {c.get('D', float('nan')):.3f}"
        if f:
            line += (f" | fold B1 {f['coherence_med']:.2f} B2 {f['crests_per_50km_med']:.1f} B3 {f['ridge_len_p90_km']:.0f}"
                     f" B4 {f['ridge_ends_per_100km']:.1f} B5 {f['spacing_med_km']:.1f}")
            segs = [v for v in r["lbb4"].values() if v["n"] >= 5]
            pool[arm] += [(v["ratio_med"], v["n"], v["cells_per_wavelength"]) for v in segs]
            line += f" | LB-B4 {r['lbb4_segments_in_20_35']}/{r['lbb4_segments_judged']} (drawn {r['lbb4_drawn_in_20_35']}/{r['lbb4_drawn_judged']})"
        else:
            line += " | no fold belt on land"
        line += f" | B6 {w:.0f} km B7 {s:.0f} m/km ({coll.get('stations', 0)} stations)"
        print(line)
    for arm, v in pool.items():
        if v:
            n = sum(x[1] for x in v)
            inb = sum(x[1] for x in v if 20 <= x[0] <= 35)
            dr = [x for x in v if x[2] >= 4.0]
            ndr = sum(x[1] for x in dr)
            indr = sum(x[1] for x in dr if 20 <= x[0] <= 35)
            print(f"  {arm} pooled LB-B4: {sum(1 for x in v if 20 <= x[0] <= 35)}/{len(v)} segments, stations in band "
                  f"{inb}/{n}; drawn whole {sum(1 for x in dr if 20 <= x[0] <= 35)}/{len(dr)} segments, stations {indr}/{ndr}; "
                  f"median ratio {np.median([x[0] for x in v]):.1f}")
